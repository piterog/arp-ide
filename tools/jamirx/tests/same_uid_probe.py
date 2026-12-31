"""Sonda sintética: kill(pid, 0) verifica existência/permissão, não entrega.

Não demonstra segurança do bootstrap real ou isolamento de processos.
"""

import os
import selectors
import signal
import subprocess
import sys


TARGET = """
import os, sys
expected = int(sys.stdin.readline())
print('ready' if os.geteuid() == expected else 'different', flush=True)
sys.stdin.readline()
"""
OBSERVER = """
import os, sys
pid = int(sys.stdin.readline())
expected = int(sys.stdin.readline())
if os.geteuid() != expected:
    sys.exit(2)
os.kill(pid, 0)
print('permitted', flush=True)
"""


def stop(process: subprocess.Popen) -> None:
    if process.poll() is None:
        try:
            os.killpg(process.pid, signal.SIGKILL)
        except ProcessLookupError:
            pass
    process.wait(timeout=2)


def main() -> int:
    if len(sys.argv) != 1:
        print('A sonda não aceita argumentos.', file=sys.stderr)
        return 1
    target = observer = None
    result = 1
    child_env = {'PATH': '/usr/bin:/bin', 'LC_ALL': 'C'}
    try:
        target = subprocess.Popen(
            [sys.executable, '-I', '-c', TARGET], stdin=subprocess.PIPE,
            stdout=subprocess.PIPE, text=True, start_new_session=True, env=child_env,
        )
        target.stdin.write(f'{os.geteuid()}\n')
        target.stdin.flush()
        with selectors.DefaultSelector() as selector:
            selector.register(target.stdout, selectors.EVENT_READ)
            if not selector.select(timeout=3) or target.stdout.readline().strip() != 'ready':
                raise RuntimeError('Alvo não confirmou identidade e disponibilidade')
        if target.poll() is not None:
            raise RuntimeError('Alvo terminou antes da verificação')
        observer = subprocess.Popen(
            [sys.executable, '-I', '-c', OBSERVER], stdin=subprocess.PIPE,
            stdout=subprocess.PIPE, text=True, start_new_session=True, env=child_env,
        )
        output, _ = observer.communicate(f'{target.pid}\n{os.geteuid()}\n', timeout=3)
        if observer.returncode != 0 or output.strip() != 'permitted':
            raise RuntimeError('Verificação de identidade ou permissão falhou')
        if target.poll() is not None:
            raise RuntimeError('Alvo não permaneceu vivo durante a verificação')
        target.stdin.write('stop\n')
        target.stdin.flush()
        if target.wait(timeout=3) != 0:
            raise RuntimeError('Alvo não terminou normalmente')
        print('Mesma identidade efetiva e permissão kill(pid, 0) observadas na sonda.')
        print('Sinal zero não demonstra entrega de sinal nem segurança do bootstrap real.')
        result = 0
    except (OSError, RuntimeError, subprocess.SubprocessError, KeyboardInterrupt) as error:
        print(f'Falha ou interrupção da sonda: {error}', file=sys.stderr)
    finally:
        for process in (observer, target):
            if process is not None:
                try:
                    stop(process)
                except (OSError, subprocess.SubprocessError) as error:
                    print(f'Limpeza não confirmada: {error}', file=sys.stderr)
                    result = 1
                for stream in (process.stdin, process.stdout):
                    if stream is not None:
                        stream.close()
    return result


if __name__ == '__main__':
    sys.exit(main())
