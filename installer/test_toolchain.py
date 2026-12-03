"""Reject the incompatible NSIS layouts which caused pre-onInit setup crashes."""
import hashlib
import json
from pathlib import Path
import tempfile
from types import SimpleNamespace
import unittest
from unittest.mock import patch

import build_installer


class NsisLayoutGate(unittest.TestCase):
    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory()
        self.addCleanup(self.temporary.cleanup)
        self.root = Path(self.temporary.name)
        (self.root / 'installer').mkdir()
        self.stub = self.root / 'stub'
        self.stub.write_bytes(b'official stub fixture')
        pin = {'version': '3.13', 'maxStrlen': 1024, 'target': 'x86-unicode',
               'sdkSha256': 'fixture', 'files': {'stub': hashlib.sha256(self.stub.read_bytes()).hexdigest()}}
        (self.root / 'installer/nsis-toolchain.json').write_text(json.dumps(pin))
        self.header = f'NSIS_VERSION=v3.13,NSIS_MAX_STRLEN=1024,NSISDIR={self.root},OTHER=1'

    def check(self, header=None):
        with patch.object(build_installer, 'ROOT', self.root), patch.object(build_installer.subprocess, 'run', return_value=SimpleNamespace(stdout=header or self.header)):
            return build_installer.check_nsis()

    def test_matched_sdk_is_accepted(self):
        self.assertEqual(self.check()['target'], 'x86-unicode')

    def test_replaced_stub_is_rejected(self):
        self.stub.write_bytes(b'incompatible vendor stub')
        with self.assertRaisesRegex(RuntimeError, 'SDK mismatch'):
            self.check()

    def test_incompatible_compiler_layout_is_rejected(self):
        for header in [self.header.replace('1024', '8192'), self.header + ',NSIS_CONFIG_LOG']:
            with self.subTest(header=header), self.assertRaises(RuntimeError):
                self.check(header)


if __name__ == '__main__':
    unittest.main()
