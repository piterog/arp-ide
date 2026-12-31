#!/usr/bin/env python3
"""Prepare isolated loopback SSH/HTTPS Git fixtures only when explicitly requested."""
import argparse
import base64
import functools
import http.server
import os
from pathlib import Path
import posixpath
import pwd
import shutil
import socket
import ssl
import subprocess
import sys
import tempfile
import threading
import time
from urllib.parse import unquote, urlsplit

ROOT = Path(__file__).resolve().parents[3]
FAKE_USER = 'arp-demo'
FAKE_PASSWORD = 'ArP-Demo-Secret-Not-Real'


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--run-authorized', action='store_true', help='start temporary loopback services and test credentials')
    parser.add_argument('--check-isolation', action='store_true', help='check the private network without creating credentials or services')
    parser.add_argument('--probe-mounted-config', action='store_true', help='test a mounted fixture config instead of the ArP service')
    parser.add_argument('--probe-pinned-config', action='store_true', help='also replace the Git directory during the mounted-config probe')
    parser.add_argument('--probe-reflink-config', action='store_true', help='capture fixture config using an anonymous reflink')
    parser.add_argument('--ssh-only', action='store_true', help='run only the isolated SSH fixture cases')
    parser.add_argument('--inside-network-namespace', action='store_true', help=argparse.SUPPRESS)
    parser.add_argument('--namespace-ready', action='store_true', help=argparse.SUPPRESS)
    parser.add_argument('--original-network-inode', type=int, help=argparse.SUPPRESS)
    args = parser.parse_args()
    if args.probe_mounted_config and not args.run_authorized:
        parser.error('--probe-mounted-config requires --run-authorized')
    if args.probe_pinned_config and not args.probe_mounted_config:
        parser.error('--probe-pinned-config requires --probe-mounted-config')
    if args.probe_reflink_config and not args.probe_pinned_config:
        parser.error('--probe-reflink-config requires --probe-pinned-config')
    if not args.run_authorized and not args.check_isolation:
        print('Dry run: fixtures temporárias, SSH/HTTPS apenas em 127.0.0.1, credenciais fictícias e cargo offline; nenhum serviço iniciado.')
        return
    mode = '--check-isolation' if args.check_isolation else '--run-authorized'
    probe_args = (['--probe-mounted-config'] if args.probe_mounted_config else []) + (['--probe-pinned-config'] if args.probe_pinned_config else []) + (['--probe-reflink-config'] if args.probe_reflink_config else []) + (['--ssh-only'] if args.ssh_only else [])
    if not args.inside_network_namespace and not args.namespace_ready:
        original_inode = os.stat('/proc/self/ns/net').st_ino
        os.execv('/usr/bin/unshare', ['/usr/bin/unshare', '--user', '--map-current-user',
                 '--keep-caps', '--net', '--fork', '--kill-child', sys.executable,
                 str(Path(__file__).resolve()), mode, *probe_args, '--inside-network-namespace',
                 '--original-network-inode', str(original_inode)])
    if args.original_network_inode is None or os.stat('/proc/self/ns/net').st_ino == args.original_network_inode:
        raise SystemExit('A fixture exige um namespace de rede privado.')
    if {name for _, name in socket.if_nameindex()} != {'lo'}:
        raise SystemExit('O namespace deve conter somente loopback.')
    if args.inside_network_namespace:
        subprocess.run(['/usr/bin/ip', 'link', 'set', 'lo', 'up'], check=True, timeout=5)
        os.execv('/usr/bin/setpriv', ['/usr/bin/setpriv', '--bounding-set=-all',
                 '--inh-caps=-all', '--ambient-caps=-all', sys.executable,
                 str(Path(__file__).resolve()), mode, *probe_args, '--namespace-ready',
                 '--original-network-inode', str(args.original_network_inode)])
    if args.check_isolation:
        print('Namespace de rede privado: somente loopback; sem credenciais ou serviços.')
        return
    required = ['cargo', 'git', 'ssh', 'ssh-keygen', 'sshd', 'ssh-agent', 'ssh-add']
    if not args.ssh_only:
        required.append('openssl')
    tools = {name: shutil.which(name) for name in required}
    missing = [name for name, value in tools.items() if not value]
    if missing:
        raise SystemExit(f'Ferramentas ausentes: {", ".join(missing)}')
    account = pwd.getpwuid(os.getuid()).pw_name
    if not account.isascii() or not account.replace('_', '').replace('-', '').isalnum():
        raise SystemExit('Nome de conta não suportado para fixture SSH.')
    old_umask = os.umask(0o077)
    try:
        with tempfile.TemporaryDirectory(prefix='arp-fetch-loopback-') as temporary:
            work = Path(temporary)
            home = work / 'home'
            home.mkdir(mode=0o700)
            runtime = {
                'PATH': f'/usr/bin:/bin:{Path(tools["cargo"]).parent}',
                'HOME': str(home),
                'LANG': 'C.UTF-8',
                'CARGO_HOME': os.environ.get('CARGO_HOME', str(Path.home() / '.cargo')),
                'RUSTUP_HOME': os.environ.get('RUSTUP_HOME', str(Path.home() / '.rustup')),
                'CARGO_NET_OFFLINE': 'true',
                'GIT_CONFIG_NOSYSTEM': '1',
                'GIT_TERMINAL_PROMPT': '0',
                'NO_PROXY': '127.0.0.1',
            }

            def run(*command, cwd=ROOT, capture=False, timeout=120):
                result = subprocess.run(command, cwd=cwd, env=runtime, check=False, text=True,
                                        stdout=subprocess.PIPE if capture else subprocess.DEVNULL,
                                        stderr=subprocess.PIPE, timeout=timeout)
                if result.returncode:
                    raise RuntimeError(f'{Path(command[0]).name} falhou ({result.returncode}): {result.stderr[:8192]}')
                return result.stdout

            remote = work / 'remote.git'
            seed = work / 'seed'
            run(tools['git'], 'init', '--bare', '--initial-branch=main', str(remote))
            run(tools['git'], 'init', '--initial-branch=main', str(seed))
            run(tools['git'], '-C', str(seed), 'config', 'user.name', 'ArP Fixture')
            run(tools['git'], '-C', str(seed), 'config', 'user.email', 'fixture@example.invalid')
            (seed / 'example.txt').write_text('conteúdo sintético\n')
            run(tools['git'], '-C', str(seed), 'add', 'example.txt')
            run(tools['git'], '-C', str(seed), 'commit', '-m', 'fixture sintética')
            run(tools['git'], '-C', str(seed), 'push', str(remote), 'main')
            run(tools['git'], '--git-dir', str(remote), 'update-server-info')
            oid = run(tools['git'], '-C', str(seed), 'rev-parse', 'HEAD', capture=True).strip()
            assert len(oid) in (40, 64) and all(c in '0123456789abcdef' for c in oid)

            def cargo_case(label, url, expected):
                env = dict(runtime, ARP_FETCH_LOOPBACK_APPROVED='1', ARP_FETCH_LOOPBACK_URL=url,
                           ARP_FETCH_LOOPBACK_EXPECT=expected, ARP_FETCH_LOOPBACK_EXPECT_OID=oid)
                print(f'Executando: {label}', flush=True)
                if args.probe_mounted_config:
                    if args.probe_pinned_config:
                        env['ARP_FETCH_PINNED_PROBE'] = '1'
                    if args.probe_reflink_config:
                        env['ARP_FETCH_REFLINK_PROBE'] = '1'
                    subprocess.run(['/usr/bin/unshare', '--user', '--map-current-user', '--keep-caps',
                                    '--mount', '--propagation', 'private', '--fork', sys.executable,
                                    str(ROOT / 'scripts/poc/fetch-loopback/mount_probe.py')],
                                   cwd=ROOT, env=env, check=True, timeout=60)
                else:
                    subprocess.run([tools['cargo'], 'test', '--offline', '--locked', '--manifest-path',
                                    str(ROOT / 'src-tauri/Cargo.toml'), '--test', 'git', '--', '--ignored',
                                    '--exact', 'fetch_upstream_authorized_loopback_transport'],
                                   cwd=ROOT, env=env, check=True, timeout=180)

            # Reset any system-level helper/header before adding only fixture data.
            run(tools['git'], 'config', '--global', '--add', 'credential.helper', '')
            run(tools['git'], 'config', '--global', '--add', 'http.extraHeader', '')
            run(tools['git'], 'config', '--global', 'http.proxy', '')
            run(tools['git'], 'config', '--global', 'http.sslVerify', 'true')
            for name in ('host', 'client', 'wrong'):
                run(tools['ssh-keygen'], '-q', '-t', 'ed25519', '-N', '', '-f', str(work / name))
            authorized = work / 'authorized_keys'
            authorized.write_text(f'restrict,command="/usr/bin/git-upload-pack {remote}" ' + (work / 'client.pub').read_text())
            with socket.socket() as reservation:
                reservation.bind(('127.0.0.1', 0))
                ssh_port = reservation.getsockname()[1]
            config = work / 'sshd_config'
            config.write_text(f'''Port {ssh_port}\nListenAddress 127.0.0.1\nHostKey {work / 'host'}\nPidFile {work / 'sshd.pid'}\nAuthorizedKeysFile {authorized}\nStrictModes no\nUsePAM no\nPasswordAuthentication no\nKbdInteractiveAuthentication no\nPubkeyAuthentication yes\nAllowTcpForwarding no\nAllowAgentForwarding no\nX11Forwarding no\nPermitTunnel no\nPermitTTY no\nPermitUserRC no\nPermitUserEnvironment no\nAllowUsers {account}\nLogLevel ERROR\n''')
            known = work / 'known_hosts'
            known.touch(mode=0o600)
            ssh_config = work / 'ssh_config'
            def ssh_identity(key):
                ssh_config.write_text(f'''Host 127.0.0.1\n  IdentityFile {work / key}\n  IdentitiesOnly yes\n  IdentityAgent none\n  UserKnownHostsFile {known}\n  GlobalKnownHostsFile /dev/null\n  StrictHostKeyChecking yes\n  BatchMode yes\n  PasswordAuthentication no\n  KbdInteractiveAuthentication no\n  PreferredAuthentications publickey\n  ProxyCommand none\n  ProxyJump none\n''')
            ssh_identity('client')
            run(tools['git'], 'config', '--global', 'core.sshCommand', f"{tools['ssh']} -F {ssh_config}")
            server = subprocess.Popen([tools['sshd'], '-D', '-e', '-f', str(config)], env=runtime,
                                      stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE)
            try:
                for _ in range(100):
                    if server.poll() is not None:
                        detail = server.stderr.read(8192).decode('utf-8', errors='replace')
                        raise RuntimeError(f'sshd da fixture não iniciou: {detail}')
                    try:
                        with socket.create_connection(('127.0.0.1', ssh_port), timeout=0.1):
                            break
                    except OSError:
                        time.sleep(0.05)
                else:
                    raise RuntimeError('sshd da fixture não ficou disponível no prazo.')
                ssh_url = f'ssh://{account}@127.0.0.1:{ssh_port}{remote}'
                cargo_case('SSH: host desconhecido', ssh_url, 'unknown-host')
                host_public = (work / 'host.pub').read_text().split()
                known.write_text(f'[127.0.0.1]:{ssh_port} {host_public[0]} {host_public[1]}\n')
                cargo_case('SSH: autenticação válida', ssh_url, 'ok')
                if not args.probe_mounted_config:
                    runtime['ARP_FETCH_FIXTURE_LOCAL_SSH_COMMAND'] = f"{tools['ssh']} -F {ssh_config}"
                    run(tools['git'], 'config', '--global', 'core.sshCommand', '/bin/false')
                    try:
                        cargo_case('SSH: comando local prevalece sobre configuração global', ssh_url, 'ok')
                    finally:
                        runtime.pop('ARP_FETCH_FIXTURE_LOCAL_SSH_COMMAND', None)
                        run(tools['git'], 'config', '--global', 'core.sshCommand', f"{tools['ssh']} -F {ssh_config}")
                ssh_identity('wrong')
                cargo_case('SSH: autenticação recusada', ssh_url, 'auth-denied')
                agent_socket = work / 'fixture-agent.sock'
                agent = subprocess.Popen(
                    [tools['ssh-agent'], '-D', '-a', str(agent_socket)], env=runtime,
                    stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE,
                )
                try:
                    for _ in range(100):
                        if agent.poll() is not None:
                            raise RuntimeError('Agente SSH da fixture não iniciou.')
                        if agent_socket.is_socket():
                            break
                        time.sleep(0.05)
                    else:
                        raise RuntimeError('Agente SSH da fixture não ficou disponível no prazo.')
                    runtime['SSH_AUTH_SOCK'] = str(agent_socket)
                    run(tools['ssh-add'], str(work / 'client'))
                    ssh_config.write_text(f'''Host 127.0.0.1\n  IdentitiesOnly no\n  IdentityAgent {agent_socket}\n  UserKnownHostsFile {known}\n  GlobalKnownHostsFile /dev/null\n  StrictHostKeyChecking yes\n  BatchMode yes\n  PasswordAuthentication no\n  KbdInteractiveAuthentication no\n  PreferredAuthentications publickey\n  ProxyCommand none\n  ProxyJump none\n''')
                    cargo_case('SSH: autenticação por agente sintético', ssh_url, 'ok')
                    # This fixed fixture-only command ignores SSH config files. It
                    # does not define the product policy for account configuration.
                    ssh_home = home / '.ssh'
                    ssh_home.mkdir(mode=0o700)
                    marker = work / 'account-config-was-read'
                    (ssh_home / 'config').write_text(
                        f'Match exec "/usr/bin/touch {marker}"\n  User fixture-user\n'
                    )
                    isolated_ssh = (f"{tools['ssh']} -F /dev/null -o UserKnownHostsFile={known} "
                                    "-o GlobalKnownHostsFile=/dev/null -o StrictHostKeyChecking=yes "
                                    "-o BatchMode=yes -o PasswordAuthentication=no "
                                    "-o KbdInteractiveAuthentication=no -o ProxyCommand=none "
                                    "-o ProxyJump=none")
                    run(tools['git'], 'config', '--global', 'core.sshCommand', isolated_ssh)
                    cargo_case('SSH: agente com configuração isolada', ssh_url, 'ok')
                    if marker.exists():
                        raise RuntimeError('A configuração SSH sintética ignorada foi executada.')
                    run(tools['ssh-add'], '-D')
                    cargo_case('SSH: agente sintético sem identidade', ssh_url, 'auth-denied')
                finally:
                    runtime.pop('SSH_AUTH_SOCK', None)
                    agent.terminate()
                    try:
                        agent.communicate(timeout=5)
                    except subprocess.TimeoutExpired:
                        agent.kill()
                        agent.communicate(timeout=5)
            finally:
                server.terminate()
                try:
                    server.communicate(timeout=5)
                except subprocess.TimeoutExpired:
                    server.kill()
                    server.communicate(timeout=5)

            if args.ssh_only:
                return

            cert, key = work / 'cert.pem', work / 'cert-key.pem'
            run(tools['openssl'], 'req', '-x509', '-newkey', 'rsa:2048', '-nodes', '-batch',
                '-keyout', str(key), '-out', str(cert), '-days', '1', '-subj', '/CN=127.0.0.1',
                '-addext', 'subjectAltName=IP:127.0.0.1')
            expected_header = 'Basic ' + base64.b64encode(f'{FAKE_USER}:{FAKE_PASSWORD}'.encode()).decode()

            class AuthHandler(http.server.SimpleHTTPRequestHandler):
                def do_GET(self):
                    path = posixpath.normpath(unquote(urlsplit(self.path).path))
                    if not path.startswith('/remote.git/'):
                        self.send_error(404)
                        return
                    if self.headers.get('Authorization') != expected_header:
                        self.send_response(401)
                        self.send_header('WWW-Authenticate', 'Basic realm="ArP fixture"')
                        self.end_headers()
                        return
                    super().do_GET()
                def do_HEAD(self):
                    self.send_error(405)
                def log_message(self, *_args):
                    pass

            handler = functools.partial(AuthHandler, directory=str(work))
            httpd = http.server.ThreadingHTTPServer(('127.0.0.1', 0), handler)
            context = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
            context.load_cert_chain(cert, key)
            httpd.socket = context.wrap_socket(httpd.socket, server_side=True)
            thread = threading.Thread(target=httpd.serve_forever, daemon=True)
            thread.start()
            try:
                run(tools['git'], 'config', '--global', 'http.sslCAInfo', str(cert))
                url = f'https://127.0.0.1:{httpd.server_port}/remote.git'
                cargo_case('HTTPS: credencial ausente', url, 'auth-denied')
                helper = work / 'credential-helper'
                def credential(password):
                    helper.write_text(f'#!/bin/sh\nprintf "username={FAKE_USER}\\npassword={password}\\n"\n')
                    helper.chmod(0o700)
                credential(FAKE_PASSWORD)
                run(tools['git'], 'config', '--global', '--add', 'credential.helper', str(helper))
                cargo_case('HTTPS: autenticação válida', url, 'ok')
                credential('senha-fictícia-incorreta')
                cargo_case('HTTPS: autenticação recusada', url, 'auth-denied')
            finally:
                httpd.shutdown()
                httpd.server_close()
                thread.join(timeout=5)
    finally:
        os.umask(old_umask)


if __name__ == '__main__':
    main()
