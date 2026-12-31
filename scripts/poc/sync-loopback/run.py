#!/usr/bin/env python3
"""Exercise ArP Pull/Push against disposable loopback SSH and smart HTTPS remotes."""
import argparse
import base64
import contextlib
import http.server
import os
from pathlib import Path
import pwd
import shutil
import signal
import socket
import ssl
import subprocess
import sys
import tempfile
import threading
import time
from urllib.parse import urlsplit

ROOT = Path(__file__).resolve().parents[3]
PASSWORD = 'ArP-Sync-Secret-Not-Real'
WRONG = 'ArP-Sync-Wrong-Not-Real'


def network_gate(args):
    mode = '--check-isolation' if args.check_isolation else '--run-authorized'
    if not args.inside and not args.ready:
        original = os.readlink('/proc/self/ns/net')
        os.execv('/usr/bin/unshare', ['/usr/bin/unshare', '--user', '--map-current-user',
                 '--keep-caps', '--net', '--fork', '--kill-child', sys.executable,
                 str(Path(__file__).resolve()), mode, '--inside', '--original-net', original])
    if not args.original_net or os.readlink('/proc/self/ns/net') == args.original_net:
        raise RuntimeError('A private network namespace is required.')
    if {name for _, name in socket.if_nameindex()} != {'lo'}:
        raise RuntimeError('The network must contain only loopback.')
    if args.inside:
        subprocess.run(['/usr/bin/ip', 'link', 'set', 'lo', 'up'], check=True, timeout=5)
        os.execv('/usr/bin/setpriv', ['/usr/bin/setpriv', '--bounding-set=-all',
                 '--inh-caps=-all', '--ambient-caps=-all', sys.executable,
                 str(Path(__file__).resolve()), mode, '--ready', '--original-net', args.original_net])


@contextlib.contextmanager
def daemon(command, env):
    with tempfile.TemporaryFile() as errors:
        process = subprocess.Popen(command, env=env, stdin=subprocess.DEVNULL,
                                   stdout=subprocess.DEVNULL, stderr=errors, start_new_session=True)
        try:
            yield process
        finally:
            try:
                os.killpg(process.pid, signal.SIGTERM)
            except ProcessLookupError:
                pass
            try:
                process.wait(timeout=5)
            except subprocess.TimeoutExpired:
                os.killpg(process.pid, signal.SIGKILL)
                process.wait(timeout=5)
            # Reap any remaining members of this fixture-owned group as well.
            try:
                os.killpg(process.pid, signal.SIGKILL)
            except ProcessLookupError:
                pass
            if process.returncode not in (0, -signal.SIGTERM, -signal.SIGKILL):
                errors.seek(0)
                raise RuntimeError(f'Fixture daemon failed: {errors.read(8192).decode(errors="replace")}')


def wait_port(process, port):
    for _ in range(100):
        if process.poll() is not None:
            raise RuntimeError('Fixture sshd exited before becoming ready.')
        try:
            with socket.create_connection(('127.0.0.1', port), timeout=0.1):
                return
        except OSError:
            time.sleep(0.05)
    raise RuntimeError('Fixture sshd startup timeout.')


def audit_processes():
    namespace = os.readlink('/proc/self/ns/net')
    ancestors = {os.getpid()}
    parent = os.getppid()
    while parent > 1 and parent not in ancestors:
        ancestors.add(parent)
        try:
            status = Path(f'/proc/{parent}/status').read_text()
            parent = int(next(line.split()[1] for line in status.splitlines() if line.startswith('PPid:')))
        except (FileNotFoundError, ProcessLookupError):
            break
    remaining = []
    for entry in Path('/proc').iterdir():
        if not entry.name.isdecimal() or int(entry.name) in ancestors:
            continue
        try:
            if os.readlink(entry / 'ns/net') == namespace:
                remaining.append(int(entry.name))
        except (FileNotFoundError, PermissionError, ProcessLookupError):
            continue
    if remaining:
        raise RuntimeError(f'Processes remain in fixture network namespace: {remaining}')
    print('Cleanup: no visible processes besides the fixture and its supervisors remain in the private network namespace.', flush=True)


def execute(args):
    required = ['cargo', 'git', 'ssh', 'sshd', 'ssh-keygen', 'openssl']
    tools = {name: shutil.which(name) for name in required}
    if not all(tools.values()):
        raise RuntimeError('Missing fixture prerequisite.')
    account = pwd.getpwuid(os.getuid()).pw_name
    if not account.isascii() or not account.replace('_', '').replace('-', '').isalnum():
        raise RuntimeError('Unsupported SSH fixture account name.')
    saved_umask = os.umask(0o077)
    temporary = None
    try:
        with tempfile.TemporaryDirectory(prefix='arp-sync-loopback-') as temporary:
            work = Path(temporary)
            home = work / 'home'
            home.mkdir(mode=0o700)
            (work / 'fixture-id').write_text('arp-sync-fixture-v1\n')
            env = {
                'PATH': f'/usr/bin:/bin:{Path(tools["cargo"]).parent}', 'HOME': str(home),
                'LANG': 'C.UTF-8', 'CARGO_NET_OFFLINE': 'true',
                'CARGO_HOME': os.environ.get('CARGO_HOME', str(Path.home() / '.cargo')),
                'RUSTUP_HOME': os.environ.get('RUSTUP_HOME', str(Path.home() / '.rustup')),
                'GIT_CONFIG_NOSYSTEM': '1', 'GIT_TERMINAL_PROMPT': '0', 'NO_PROXY': '127.0.0.1',
                'XDG_CONFIG_HOME': str(home / 'config'), 'XDG_CACHE_HOME': str(home / 'cache'),
                'XDG_DATA_HOME': str(home / 'data'), 'XDG_STATE_HOME': str(home / 'state'),
                'ARP_SYNC_APPROVED': '1', 'ARP_SYNC_ROOT': str(work),
                'ARP_SYNC_ORIGINAL_NET': args.original_net,
            }

            def run(*command, timeout=30):
                result = subprocess.run(command, env=env, cwd=ROOT, text=True,
                                        stdout=subprocess.PIPE, stderr=subprocess.PIPE, timeout=timeout)
                if result.returncode:
                    raise RuntimeError(f'{Path(command[0]).name} failed: {result.stderr[:8192]}')
                return result.stdout.strip()

            def config(key, value):
                run(tools['git'], 'config', '--global', '--replace-all', key, value)

            config('credential.helper', '')
            config('core.askPass', '/bin/false')
            config('http.extraHeader', '')
            config('http.proxy', '')
            config('http.sslVerify', 'true')
            cases = []
            for protocol, failures in [('ssh', ['unknown-host', 'auth-denied']),
                                       ('https', ['missing-credential', 'auth-denied', 'tls-invalid'])]:
                for operation in ['pull', 'push']:
                    for expected in ['ok', 'conflict' if operation == 'pull' else 'rejected', *failures]:
                        name = f'{protocol}-{operation}-{expected}'
                        remote = work / name / 'remote.git'
                        remote.parent.mkdir()
                        run(tools['git'], 'init', '--bare', '--initial-branch=main', str(remote))
                        run(tools['git'], '--git-dir', str(remote), 'config', 'http.receivepack', 'true')
                        cases.append((protocol, operation, expected, remote))

            def cargo_case(case, url):
                protocol, operation, expected, remote = case
                print(f'CASE {protocol} {operation} {expected}', flush=True)
                child_env = dict(env, ARP_SYNC_REMOTE=str(remote), ARP_SYNC_URL=url,
                                 ARP_SYNC_OPERATION=operation,
                                 ARP_SYNC_EXPECT='auth-denied' if expected == 'missing-credential' else expected)
                subprocess.run([tools['cargo'], 'test', '--offline', '--locked', '--manifest-path',
                                str(ROOT / 'src-tauri/Cargo.toml'), '--test', 'git', '--', '--ignored',
                                '--exact', 'sync_upstream_authorized_loopback_transport'],
                               cwd=ROOT, env=child_env, check=True, timeout=180)

            for name in ['host', 'client', 'wrong']:
                run(tools['ssh-keygen'], '-q', '-t', 'ed25519', '-N', '', '-f', str(work / name))
            # Exact command -> argv allowlist, generated only from disposable remotes.
            allowed = {}
            for protocol, _, _, remote in cases:
                if protocol == 'ssh':
                    for tool in ['git-upload-pack', 'git-receive-pack']:
                        allowed[f"{tool} '{remote}'"] = [f'/usr/bin/{tool}', str(remote)]
            dispatcher = work / 'ssh_dispatch.py'
            dispatcher.write_text('import os, sys\nallowed = ' + repr(allowed) + '\n'
                                  'argv = allowed.get(os.environ.get("SSH_ORIGINAL_COMMAND"))\n'
                                  'if argv is None: sys.exit(126)\n'
                                  'os.execve(argv[0], argv, {"PATH":"/usr/bin:/bin", '
                                  '"HOME":' + repr(str(home)) + ', "LANG":"C.UTF-8", '
                                  '"GIT_CONFIG_NOSYSTEM":"1", "GIT_CONFIG_GLOBAL":"/dev/null"})\n')
            authorized = work / 'authorized_keys'
            authorized.write_text(f'restrict,command="/usr/bin/python3 -I {dispatcher}" ' + (work / 'client.pub').read_text())
            with socket.socket() as reservation:
                reservation.bind(('127.0.0.1', 0))
                port = reservation.getsockname()[1]
            sshd_config = work / 'sshd_config'
            sshd_config.write_text(f'''Port {port}
ListenAddress 127.0.0.1
HostKey {work / 'host'}
PidFile {work / 'sshd.pid'}
AuthorizedKeysFile {authorized}
StrictModes no
UsePAM no
PasswordAuthentication no
KbdInteractiveAuthentication no
PubkeyAuthentication yes
AllowTcpForwarding no
AllowAgentForwarding no
X11Forwarding no
PermitTunnel no
PermitTTY no
PermitUserRC no
PermitUserEnvironment no
AllowUsers {account}
LogLevel ERROR
''')
            known = work / 'known_hosts'
            ssh_config = work / 'ssh_config'
            config('core.sshCommand', f'{tools["ssh"]} -F {ssh_config}')
            public = (work / 'host.pub').read_text().split()
            with daemon([tools['sshd'], '-D', '-e', '-f', str(sshd_config)], env) as server:
                wait_port(server, port)
                for case in cases:
                    protocol, _, expected, remote = case
                    if protocol != 'ssh':
                        continue
                    known.write_text('' if expected == 'unknown-host' else f'[127.0.0.1]:{port} {public[0]} {public[1]}\n')
                    key = work / ('wrong' if expected == 'auth-denied' else 'client')
                    ssh_config.write_text(f'''Host 127.0.0.1
  IdentityFile {key}
  IdentitiesOnly yes
  IdentityAgent none
  UserKnownHostsFile {known}
  GlobalKnownHostsFile /dev/null
  StrictHostKeyChecking yes
  BatchMode yes
  PasswordAuthentication no
  KbdInteractiveAuthentication no
  ProxyCommand none
  ProxyJump none
''')
                    cargo_case(case, f'ssh://{account}@127.0.0.1:{port}{remote}')

            cert, key = work / 'cert.pem', work / 'cert-key.pem'
            run(tools['openssl'], 'req', '-x509', '-newkey', 'rsa:2048', '-nodes', '-batch',
                '-keyout', str(key), '-out', str(cert), '-days', '1', '-subj', '/CN=127.0.0.1',
                '-addext', 'subjectAltName=IP:127.0.0.1')
            trusted_cert = work / 'trusted.pem'
            run(tools['openssl'], 'req', '-x509', '-newkey', 'rsa:2048', '-nodes', '-batch',
                '-keyout', str(work / 'other-key.pem'), '-out', str(trusted_cert), '-days', '1',
                '-subj', '/CN=Unrelated-Fixture-CA')
            backend = Path(run(tools['git'], '--exec-path')) / 'git-http-backend'
            if not backend.is_file():
                raise RuntimeError('git-http-backend is unavailable.')
            allowed_paths = {}
            for protocol, _, _, remote in cases:
                if protocol == 'https':
                    prefix = '/' + str(remote.relative_to(work))
                    allowed_paths.update({prefix + '/info/refs': 'GET',
                                          prefix + '/git-upload-pack': 'POST',
                                          prefix + '/git-receive-pack': 'POST'})
            header = 'Basic ' + base64.b64encode(f'arp-demo:{PASSWORD}'.encode()).decode()
            server_errors = []
            expected_disconnects = []
            active_case = [None]

            class FixtureHttpServer(http.server.ThreadingHTTPServer):
                def handle_error(self, _request, _client_address):
                    error = sys.exception()
                    if active_case[0] == 'tls-invalid' and isinstance(
                            error, (BrokenPipeError, ConnectionResetError, ssl.SSLError)):
                        expected_disconnects.append(type(error).__name__)
                    else:
                        server_errors.append(type(error).__name__)

            class GitHandler(http.server.BaseHTTPRequestHandler):
                def handle_git(self):
                    self.connection.settimeout(15)
                    parsed = urlsplit(self.path)
                    if allowed_paths.get(parsed.path) != self.command:
                        self.send_error(404)
                        return
                    valid_query = parsed.query in ('service=git-upload-pack', 'service=git-receive-pack') if self.command == 'GET' else not parsed.query
                    if not valid_query:
                        self.send_error(400)
                        return
                    if self.headers.get('Authorization') != header:
                        self.send_response(401)
                        self.send_header('WWW-Authenticate', 'Basic realm="ArP synthetic Git"')
                        self.send_header('Content-Length', '0')
                        self.end_headers()
                        return
                    try:
                        size = int(self.headers.get('Content-Length', '0'))
                        if not 0 <= size <= 8 * 1024 * 1024 or self.headers.get('Transfer-Encoding') or self.headers.get('Content-Encoding'):
                            raise ValueError('Unsupported request body')
                        body = self.rfile.read(size)
                        if len(body) != size:
                            raise ValueError('Truncated request body')
                        cgi_env = {'PATH': '/usr/bin:/bin', 'HOME': str(home),
                                   'GIT_CONFIG_NOSYSTEM': '1', 'GIT_CONFIG_GLOBAL': '/dev/null',
                                   'GIT_PROJECT_ROOT': str(work), 'GIT_HTTP_EXPORT_ALL': '1',
                                   'PATH_INFO': parsed.path, 'QUERY_STRING': parsed.query,
                                   'REQUEST_METHOD': self.command, 'REMOTE_USER': 'arp-demo',
                                   'REMOTE_ADDR': '127.0.0.1', 'SERVER_PROTOCOL': 'HTTP/1.1',
                                   'CONTENT_TYPE': self.headers.get('Content-Type', ''),
                                   'CONTENT_LENGTH': str(size)}
                        output = subprocess.run([str(backend)], input=body, env=cgi_env,
                                                stdout=subprocess.PIPE, stderr=subprocess.PIPE,
                                                timeout=20, check=True).stdout
                        headers, payload = output.split(b'\r\n\r\n', 1)
                        fields = [line.decode('ascii').split(':', 1) for line in headers.split(b'\r\n')]
                        status = next((int(value.strip().split()[0]) for name, value in fields if name.lower() == 'status'), 200)
                        self.send_response(status)
                        for name, value in fields:
                            if name.lower() not in ('status', 'content-length'):
                                self.send_header(name, value.strip())
                        self.send_header('Content-Length', str(len(payload)))
                        self.end_headers()
                        self.wfile.write(payload)
                    except Exception as error:
                        server_errors.append(type(error).__name__)
                        self.send_error(500)

                do_GET = handle_git
                do_POST = handle_git

                def log_message(self, *_args):
                    pass

            server = FixtureHttpServer(('127.0.0.1', 0), GitHandler)
            tls = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
            tls.load_cert_chain(cert, key)
            server.socket = tls.wrap_socket(server.socket, server_side=True)
            thread = threading.Thread(target=server.serve_forever)
            thread.start()
            helper = work / 'credential-helper'
            try:
                for case in cases:
                    protocol, _, expected, remote = case
                    if protocol != 'https':
                        continue
                    active_case[0] = expected
                    config('http.sslCAInfo', str(trusted_cert if expected == 'tls-invalid' else cert))
                    secret = WRONG if expected == 'auth-denied' else PASSWORD
                    helper.write_text(f'#!/bin/sh\nif [ "$1" = get ]; then\nprintf "username=arp-demo\\npassword={secret}\\n"\nfi\n')
                    helper.chmod(0o700)
                    config('credential.helper', '' if expected == 'missing-credential' else str(helper))
                    cargo_case(case, f'https://127.0.0.1:{server.server_port}/{remote.relative_to(work)}')
            finally:
                server.shutdown()
                server.server_close()
                thread.join(timeout=5)
                if thread.is_alive():
                    raise RuntimeError('HTTPS server thread remained alive.')
            if server_errors:
                raise RuntimeError(f'HTTPS fixture errors: {server_errors}')
            print(f'HTTPS: {len(expected_disconnects)} expected TLS refusal disconnects; no unexpected server errors.', flush=True)
            print(f'PASS: {len(cases)} independent Pull/Push transport scenarios.', flush=True)
    finally:
        os.umask(saved_umask)
        audit_processes()
        if temporary and Path(temporary).exists():
            raise RuntimeError('Fixture temporary directory remained after cleanup.')
        print('Cleanup: temporary fixture directory removed.', flush=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--run-authorized', action='store_true')
    parser.add_argument('--check-isolation', action='store_true')
    parser.add_argument('--inside', action='store_true', help=argparse.SUPPRESS)
    parser.add_argument('--ready', action='store_true', help=argparse.SUPPRESS)
    parser.add_argument('--original-net', help=argparse.SUPPRESS)
    args = parser.parse_args()
    if not args.run_authorized and not args.check_isolation:
        print('Dry run: 18 independent Pull/Push cases, private loopback SSH/HTTPS, synthetic data only; no services started.')
        return
    network_gate(args)
    if args.check_isolation:
        print('Private network namespace verified: only loopback; no fixture services started.')
        return
    execute(args)


if __name__ == '__main__':
    main()
