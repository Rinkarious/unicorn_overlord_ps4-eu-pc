# SPDX-License-Identifier: GPL-2.0-or-later
"""Synthetic and real-executable tests for the CUSA36381 v01.04 -> EU CUSA35792 v01.05 map."""
import json
import struct
import sys
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
RE_TOOLS = ROOT / 'tools' / 're'
if str(RE_TOOLS) not in sys.path:
    sys.path.insert(0, str(RE_TOOLS))
import eu_map_tool as mt  # noqa: E402


class PatternTests(unittest.TestCase):
    def test_fnv1a64_known_vectors(self):
        self.assertEqual(mt.fnv1a64(b''), 0xCBF29CE484222325)
        self.assertEqual(mt.fnv1a64(b'a'), 0xAF63DC4C8601EC8C)
        self.assertEqual(mt.fnv1a64(b'foobar'), 0x85944171F73967E8)

    def test_wildcard_pattern_matches_uniquely(self):
        data = b'\x00\x11\x22\x33\x44\x55\x66\x77'
        pat = mt.parse_pattern('00 ?? 22 33 44')
        res = mt.scan_pattern(data, pat, expected_addr=0, expected_count=1)
        self.assertEqual(res['status'], 'unique')
        self.assertEqual(res['found'], 0)
        self.assertEqual(res['occurrences'], 1)

    def test_ambiguous_duplicate_is_rejected(self):
        data = b'\xaa\xbb\xcc\xaa\xbb\xcc'
        res = mt.scan_pattern(data, 'aa bb cc', expected_addr=0, expected_count=1)
        self.assertEqual(res['status'], 'ambiguous')
        self.assertEqual(res['occurrences'], 2)
        self.assertIsNone(res['found'])

    def test_missing_pattern_is_rejected(self):
        res = mt.scan_pattern(b'\x01\x02\x03', 'aa bb cc', expected_addr=0, expected_count=1)
        self.assertEqual(res['status'], 'missing')
        self.assertEqual(res['occurrences'], 0)

    def test_wrong_expected_address_is_rejected(self):
        data = b'\xaa\x00\x01\x00\x02\xbb'
        res = mt.scan_pattern(data, '00 01 00 02', expected_addr=0, expected_count=1)
        self.assertEqual(res['status'], 'wrong_address')
        self.assertEqual(res['found'], 1)

    def test_fingerprint_covers_solid_bytes_only(self):
        a = mt.Pattern('aa ?? cc')
        b = mt.Pattern('aa ?? cc')
        c = mt.Pattern('aa ff cc')
        self.assertEqual(a.solid_bytes, b'\xaa\xcc')
        self.assertEqual(a.fingerprint, b.fingerprint)
        self.assertEqual(a.fingerprint, mt.fnv1a64(b'\xaa\xcc'))
        self.assertNotEqual(a.fingerprint, c.fingerprint)


class RelationAndImportTests(unittest.TestCase):
    def test_call_rel32_relation(self):
        data = bytearray(0x60)
        addr, target = 0x10, 0x40
        data[addr] = 0xE8
        struct.pack_into('<i', data, addr + 1, target - (addr + 5))
        got, err = mt.compute_relation_target(bytes(data), addr, {}, 'call_rel32')
        self.assertIsNone(err)
        self.assertEqual(got, target)

    def test_call_rel32_rejects_wrong_opcode(self):
        data = bytearray(0x60)
        data[0x10] = 0x90
        got, err = mt.compute_relation_target(bytes(data), 0x10, {}, 'call_rel32')
        self.assertIsNone(got)
        self.assertIn('expected call opcode', err)

    def test_rip_rel32_relation_and_field(self):
        data = bytearray(0x80)
        addr, target = 0x20, 0x70
        data[addr:addr + 3] = b'\x48\x8b\x05'
        struct.pack_into('<i', data, addr + 3, target - (addr + 7))
        site = {'relation_field_offset': 3, 'relation_instruction_length': 7}
        got, err = mt.compute_relation_target(bytes(data), addr, site, 'rip_rel32')
        self.assertIsNone(err)
        self.assertEqual(got, target)
        got, err = mt.compute_relation_target(bytes(data), addr, {}, 'rip_rel32')
        self.assertIsNone(got)
        self.assertIn('lacks relation_field_offset', err)

    def test_import_hash_is_order_independent(self):
        rows = [
            {'index': '0', 'extern': '0x1', 'got_slots': '0x2', 'nid': 'NID1#lib', 'name': 'alpha', 'library': 'libA'},
            {'index': '1', 'extern': '0x3', 'got_slots': '0x4', 'nid': 'NID2#lib', 'name': '?', 'library': 'libB'},
        ]
        shuffled = [dict(rows[1], index='0', extern='0x9', got_slots='0xa'), dict(rows[0], index='1', extern='0xb', got_slots='0xc')]
        a, b = mt.normalize_imports(rows), mt.normalize_imports(shuffled)
        self.assertEqual(a, b)
        self.assertEqual(a['count'], 2)
        self.assertEqual(a['named'], 1)
        self.assertEqual(a['unnamed'], 1)
        changed = [dict(rows[0], nid='OTHER#lib'), rows[1]]
        self.assertNotEqual(mt.normalize_imports(changed)['sha256'], a['sha256'])

    def test_range_table_rejects_overlap_and_bad_delta(self):
        good = [
            {'old_start': '0x100', 'old_end': '0x200', 'new_start': '0x120', 'new_end': '0x220', 'delta': '+0x20', 'comment': 'a'},
            {'old_start': '0x200', 'old_end': '0x280', 'new_start': '0x240', 'new_end': '0x2c0', 'delta': '+0x40', 'comment': 'b'},
        ]
        report, _ = mt.check_ranges(good)
        self.assertEqual(report['failed'], 0)
        overlap = [dict(good[0]), dict(good[1], old_start='0x180', new_start='0x1c0')]
        report, _ = mt.check_ranges(overlap)
        self.assertGreater(report['failed'], 0)
        bad_delta = [dict(good[0], new_end='0x221')]
        report, _ = mt.check_ranges(bad_delta)
        self.assertGreater(report['failed'], 0)


OLD_ELF = ROOT.parent / 're-cusa36381' / 're' / 'eboot_ghidra.elf'
NEW_ELF = ROOT.parent / 'run-eu' / 're' / 'eboot_ghidra.elf'
OLD_IMPORTS = ROOT.parent / 're-cusa36381' / 're' / 'imports.tsv'
NEW_IMPORTS = ROOT.parent / 'run-eu' / 're' / 'imports.tsv'
MAP_JSON = ROOT / 'tools' / 're' / 'eu_cusa35792_map.json'


@unittest.skipUnless(OLD_ELF.is_file() and NEW_ELF.is_file() and OLD_IMPORTS.is_file() and NEW_IMPORTS.is_file(),
                     'real CUSA36381/EU Ghidra ELF and imports.tsv artifacts not present')
class RealExecutableMapTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.map_doc = json.loads(MAP_JSON.read_text(encoding='utf-8'))
        cls.old, cls.old_meta = mt.load_flat_elf(OLD_ELF)
        cls.new, cls.new_meta = mt.load_flat_elf(NEW_ELF)
        cls.report = mt.validate_map(cls.map_doc, cls.old, cls.new, cls.old_meta, cls.new_meta,
                                     str(OLD_IMPORTS), str(NEW_IMPORTS))

    def test_map_validates_against_both_real_executables(self):
        self.assertTrue(self.report['ok'], mt.format_report(self.report))
        self.assertEqual(self.report['sites']['failed'], 0)
        self.assertEqual(self.report['relations']['failed'], 0)
        self.assertEqual(self.report['globals']['failed'], 0)
        self.assertEqual(self.report['ranges']['failed'], 0)

    def test_map_coverage_and_imports_metadata(self):
        doc = self.map_doc
        self.assertEqual(doc['format'], mt.FORMAT)
        self.assertEqual(doc['source']['eboot_sha256'],
                         'de8e4970ae6ab39278bd61cd7818d7844adf934e1909e1356476a28d239414c4')
        self.assertEqual(doc['target']['eboot_sha256'],
                         'ddb096891afa19a92f58b4ce4acb63cda7e6b7c71390a24ef214bb4cfbe2d02f')
        self.assertGreaterEqual(len(doc['sites']), 120)
        self.assertEqual(doc['imports']['count'], 720)
        self.assertEqual(doc['imports']['named'], 480)
        self.assertEqual(doc['imports']['unnamed'], 240)
        self.assertEqual(doc['imports']['sha256_old'], doc['imports']['sha256_new'])
        features = {s['feature'] for s in doc['sites']}
        for needed in ('native_renderer', 'render_resolution', 'aspect_ratio', 'options_rows',
                       'button_icons', 'exit_game_menu', 'mouse_cursor', 'gameplay_patches', 'text_wrap'):
            self.assertIn(needed, features)
        self.assertEqual(sum(1 for s in doc['sites'] if s['feature'] == 'native_renderer'), 29)

    def test_gfx_sites_have_verified_prologues_and_unique_patterns(self):
        gfx = [s for s in self.map_doc['sites'] if s['feature'] == 'native_renderer']
        self.assertEqual(len(gfx), 29)
        for s in gfx:
            old, new = mt.parse_hex(s['old']), mt.parse_hex(s['new'])
            self.assertEqual(self.old[old:old + 4], b'\x55\x48\x89\xe5', s['name'])
            self.assertEqual(self.new[new:new + 4], b'\x55\x48\x89\xe5', s['name'])
            self.assertEqual(s['expected'], 1)
            self.assertEqual(s['occurrences_old'], 1)
            self.assertEqual(s['occurrences_new'], 1)

    def test_text_language_and_false_timer_vtable_row_excluded(self):
        names = {e['name'] for e in self.map_doc.get('excluded', [])}
        self.assertIn('text_language', names)
        self.assertTrue(any('timer_vtable' in n or '1569bd8' in n.lower() or '1569bb0' in n.lower() for n in names),
                        names)


if __name__ == '__main__':
    unittest.main()
