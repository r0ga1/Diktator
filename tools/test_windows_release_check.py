"""Portable checks for the candidate's pre-execution hash gate (no installer run)."""
import contextlib
import hashlib
import io
import os
import sys
from unittest.mock import patch
import tempfile
import unittest
from pathlib import Path

from windows_release_check import main, verified_installer


class CandidateHashGate(unittest.TestCase):
    def test_exact_hash_accepts_path_and_uppercase_digest(self):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / 'candidate.exe'
            path.write_bytes(b'non-executable fixture')
            digest = hashlib.sha256(path.read_bytes()).hexdigest()
            self.assertEqual(verified_installer(path, digest.upper()), path.resolve())

    def test_tampered_installer_is_rejected(self):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / 'candidate.exe'
            path.write_bytes(b'candidate')
            digest = hashlib.sha256(path.read_bytes()).hexdigest()
            path.write_bytes(b'tampered candidate')
            with self.assertRaisesRegex(ValueError, 'mismatch'):
                verified_installer(path, digest)

    def test_missing_or_malformed_digest_is_rejected_before_file_access(self):
        for digest in (None, '', '0' * 63, 'g' * 64, '0' * 64 + '\n'):
            with self.subTest(digest=digest), self.assertRaises(ValueError):
                verified_installer('does-not-exist.exe', digest)


class PublicUpdateVersionGate(unittest.TestCase):
    def test_invalid_transitions_stop_before_profile_access(self):
        for source,target in [('0.12.0','0.13.1'),('0.13.0','0.13.0'),('0.13.0','0.12.0')]:
            with self.subTest(source=source,target=target):
                argv=['windows_release_check.py','--version',target,'--from-version',source]
                with patch.object(sys,'argv',argv), patch.object(sys,'platform','win32'), patch.dict(os.environ,{'GITHUB_ACTIONS':'true'}), contextlib.redirect_stderr(io.StringIO()):
                    with self.assertRaises(SystemExit) as failure:
                        main()
                    self.assertEqual(failure.exception.code,2)


if __name__ == '__main__':
    unittest.main()
