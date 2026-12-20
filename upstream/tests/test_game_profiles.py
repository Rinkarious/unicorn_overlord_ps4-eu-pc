# SPDX-License-Identifier: GPL-2.0-or-later
"""The Europe (CUSA35792) profile: launch inputs, the exact build it lists, and capability gating."""
import hashlib
import struct
import tempfile
import unittest
from pathlib import Path

import paths  # noqa: F401  (puts scripts/ on sys.path)
import build_info
from game_profiles import (PC_ONLY_FEATURES, build_identity, capabilities, identity_matches,
                           profile)


def param_sfo(values):
    """A param.sfo of UTF-8 string values (the format prepare.sfo reads)."""
    keys = b''.join(k.encode() + b'\0' for k in values)
    data = [v.encode() + b'\0' for v in values.values()]
    table, key_at, data_at = b'', 0, 0
    for k, v in zip(values, data):
        table += struct.pack('<HHIII', key_at, 0x204, len(v), len(v), data_at)
        key_at += len(k) + 1
        data_at += len(v)
    start = 20 + len(table)
    return (struct.pack('<4sIIII', b'\0PSF', 0x101, start, start + len(keys), len(values)) +
            table + keys + b''.join(data))


class GameProfilesTest(unittest.TestCase):
    def test_europe_profile_links_the_psn_modules_and_names_its_archives(self):
        eu = profile('CUSA35792')
        self.assertEqual(eu['native_modules'],
                         ('libSceNpToolkit2.prx', 'libSceNpCppWebApi.prx', 'libSceJobManager.prx'))
        self.assertIn('UnicornPatch.CPK', eu['archives'])
        self.assertNotIn('Unicorn_CN.CPK', eu['archives'])

    def test_asia_profile_native_modules_unchanged(self):
        self.assertEqual(profile('CUSA36381')['native_modules'],
                         ('libSceNpToolkit2.prx', 'libSceNpCppWebApi.prx', 'libSceJobManager.prx'))


class EuropeBuildIdentityTest(unittest.TestCase):
    def make_game(self, app_ver='01.05', sfo_version='01.00',
                  content_id='EP0177-CUSA35792_00-UNICORNOVERLORD0', eboot=b'eu-eboot-fixture'):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        game = Path(temp.name)
        (game / 'sce_sys').mkdir()
        (game / 'sce_sys' / 'param.sfo').write_bytes(param_sfo({
            'TITLE_ID': 'CUSA35792', 'CONTENT_ID': content_id, 'APP_VER': app_ver,
            'VERSION': sfo_version}))
        (game / 'eboot.bin').write_bytes(eboot)
        expected = {'title_id': 'CUSA35792', 'content_id': content_id, 'app_ver': app_ver,
                    'sfo_version': sfo_version, 'eboot_bytes': len(eboot),
                    'eboot_sha256': hashlib.sha256(eboot).hexdigest()}
        return game, expected

    def test_europe_profile_lists_the_checked_build(self):
        ident = build_identity('CUSA35792')
        self.assertEqual(ident['content_id'], 'EP0177-CUSA35792_00-UNICORNOVERLORD0')
        self.assertEqual(ident['app_ver'], '01.05')
        self.assertEqual(ident['sfo_version'], '01.00')
        self.assertEqual(ident['eboot_bytes'], 23387464)
        self.assertEqual(ident['eboot_sha256'],
                         'ddb096891afa19a92f58b4ce4acb63cda7e6b7c71390a24ef214bb4cfbe2d02f')
        self.assertEqual(build_identity('CUSA36381'), {})

    def test_identity_accepts_the_expected_build(self):
        game, expected = self.make_game()
        ok, lines = identity_matches(game, expected)
        self.assertTrue(ok)
        self.assertIn('matches the listed build', lines[-1])

    def test_identity_refuses_another_update_or_executable(self):
        game, _ = self.make_game(app_ver='01.00')
        ok, lines = identity_matches(game, build_identity('CUSA35792'))
        self.assertFalse(ok)
        self.assertTrue(any(line.startswith('APP_VER: expected 01.05') for line in lines))
        game, expected = self.make_game()
        ok, lines = identity_matches(game, dict(expected, eboot_sha256='0' * 64))
        self.assertFalse(ok)
        self.assertTrue(any(line.startswith('eboot.bin SHA-256: expected') for line in lines))

    def test_capabilities_gate_the_pc_hooks_by_build(self):
        eu = capabilities('CUSA35792')
        self.assertEqual((eu['renderer'], eu['hooks']), ('native', 'verified'))
        for name in PC_ONLY_FEATURES:
            expected = name != 'text_language'
            self.assertIs(eu[name], expected, name)
        asia = capabilities('CUSA36381')
        self.assertEqual((asia['renderer'], asia['hooks']), ('native', 'verified'))
        self.assertTrue(all(asia[name] is True for name in PC_ONLY_FEATURES))
        self.assertEqual(capabilities('CUSA00000'), {})

    def test_report_marks_a_listed_build_with_another_eboot(self):
        game, expected = self.make_game()
        ok, lines = build_info.report(game)
        self.assertFalse(ok)  # fixture eboot.bin is not the listed 23 MB EU executable
        self.assertTrue(any(line.startswith('eboot.bin SHA-256: expected') for line in lines))
        caps = capabilities('CUSA35792')
        available = [name for name in PC_ONLY_FEATURES if caps[name]]
        unavailable = [name for name in PC_ONLY_FEATURES if not caps[name]]
        self.assertIn('Renderer: native (code hooks: verified)', lines)
        self.assertIn(f"PC options available: {', '.join(available)}", lines)
        self.assertIn(f"PC options unavailable: {', '.join(unavailable)}", lines)
        self.assertIn('text_language', unavailable)
        with tempfile.TemporaryDirectory() as empty:
            ok, _ = build_info.report(empty)
            self.assertFalse(ok)
            self.assertEqual(build_info.main([empty]), 1)
