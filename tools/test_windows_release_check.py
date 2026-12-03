"""Portable checks for the candidate's pre-execution hash gate (no installer run)."""
import hashlib
import tempfile
import unittest
from pathlib import Path

from windows_release_check import verified_installer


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


if __name__ == '__main__':
    unittest.main()
