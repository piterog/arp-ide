#!/usr/bin/env python3
"""Isolated Git CLI experiment for the proposed fetch policy; not a product test."""
import os
from pathlib import Path
import subprocess
import tempfile
import unittest


class FetchPolicyProbe(unittest.TestCase):
    def test_explicit_mapping_ignores_repository_mapping_and_prune(self):
        with tempfile.TemporaryDirectory(prefix='arp-fetch-probe-') as temporary:
            root = Path(temporary)
            env = os.environ.copy()
            env.update(HOME=str(root), GIT_CONFIG_NOSYSTEM='1', GIT_CONFIG_GLOBAL='/dev/null',
                       GIT_TERMINAL_PROMPT='0', GIT_ALLOW_PROTOCOL='file')

            def git(cwd, *args):
                result = subprocess.run(['/usr/bin/git', *args], cwd=cwd, env=env,
                                        check=True, capture_output=True, text=True, timeout=15)
                return result.stdout.strip()

            git(root, 'init', '--bare', 'remote.git')
            git(root, 'clone', 'remote.git', 'client')
            client = root / 'client'
            git(client, 'config', 'user.name', 'Fixture')
            git(client, 'config', 'user.email', 'fixture@example.invalid')
            git(client, 'checkout', '-b', 'main')
            file = client / 'file.txt'
            file.write_text('base\n')
            git(client, 'add', 'file.txt')
            git(client, 'commit', '-m', 'base')
            git(client, 'push', '-u', 'origin', 'main')
            git(client, 'checkout', '-b', 'feature')
            file.write_text('feature\n')
            git(client, 'commit', '-am', 'feature')
            git(client, 'push', 'origin', 'feature')
            git(client, 'tag', 'fixture-tag')
            git(client, 'push', 'origin', 'fixture-tag')
            git(client, 'checkout', 'main')
            git(client, 'update-ref', '-d', 'refs/remotes/origin/feature')
            git(client, 'update-ref', 'refs/remotes/origin/absent', git(client, 'rev-parse', 'HEAD'))
            git(client, 'config', '--unset-all', 'remote.origin.fetch')
            git(client, 'config', '--add', 'remote.origin.fetch', '+refs/heads/*:refs/heads/*')
            git(client, 'config', 'fetch.prune', 'true')
            git(client, 'config', 'fetch.pruneTags', 'true')
            git(client, 'config', 'remote.origin.tagOpt', '--tags')
            git(client, 'tag', '-d', 'fixture-tag')
            head_before = git(client, 'rev-parse', 'HEAD')
            index_before = (client / '.git/index').read_bytes()
            worktree_before = file.read_bytes()
            git(client, 'fetch', '--atomic', '--no-tags', '--no-prune', '--no-prune-tags',
                '--no-recurse-submodules', '--no-write-fetch-head', '--no-auto-maintenance',
                '--refmap=', 'origin', '+refs/heads/*:refs/remotes/origin/*')
            self.assertEqual(git(client, 'rev-parse', 'HEAD'), head_before)
            self.assertEqual((client / '.git/index').read_bytes(), index_before)
            self.assertEqual(file.read_bytes(), worktree_before)
            self.assertEqual(git(client, 'rev-parse', 'refs/remotes/origin/feature'),
                             git(client, 'rev-parse', 'refs/heads/feature'))
            self.assertEqual(git(client, 'rev-parse', 'refs/remotes/origin/absent'), head_before)
            self.assertNotIn('fixture-tag', git(client, 'tag', '--list').splitlines())


if __name__ == '__main__':
    unittest.main()
