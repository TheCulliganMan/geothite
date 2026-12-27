"""Targeted positive and tamper tests using real generated Guide artifacts."""
import importlib.util
import json
import os
from pathlib import Path
import tempfile
import unittest

spec = importlib.util.spec_from_file_location('guideqa', Path(__file__).with_name('native-northstar-guide-encounter-qa.py'))
qa = importlib.util.module_from_spec(spec)
spec.loader.exec_module(qa)


@unittest.skipUnless(os.environ.get('NORTHSTAR_HABITAT_FIXTURE_DIR'), 'set actual exporter fixture directory')
class ActualGuideTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.directory = Path(os.environ['NORTHSTAR_HABITAT_FIXTURE_DIR'])
        cls.capture = json.loads((cls.directory/'manifest.json').read_text(encoding='utf-8'))['capture']
        cls.source, cls.version = cls.capture['source'], cls.capture['hostedVersion']

    def test_actual_native_grid_and_raw_samples(self):
        r = qa.inspect(self.directory, self.source, self.version)
        self.assertEqual(r['result'], 'PASS')
        self.assertEqual(len(r['samples']), 16)
        hole = next(s for s in r['samples'] if s['map']=='bemidji-layered-fen' and s['weather']=='snow' and s['time']=='night')
        old = next(t for t in hole['tables'] if t['method']=='Old Rod')
        self.assertNotIn('Surf', [t['method'] for t in hole['tables']])
        self.assertEqual(sum(qa.Fraction(*e['per_attempt']) for e in old['species']), qa.Fraction(*old['encounter_roll']))

    def test_wrong_expected_release_is_rejected(self):
        with self.assertRaisesRegex(ValueError, 'expected source'):
            qa.inspect(self.directory, '0'*40, self.version)
        with self.assertRaisesRegex(ValueError, 'expected hosted version'):
            qa.inspect(self.directory, self.source, self.version+1)

    def test_mismatched_manifest_and_corrupt_weight_are_rejected(self):
        m = (self.directory/'manifest.json').read_bytes()
        x = json.loads((self.directory/'encounters.json').read_text(encoding='utf-8'))
        with tempfile.TemporaryDirectory() as td:
            p = Path(td)
            (p/'manifest.json').write_bytes(m)
            old = x['catalogSha256']; x['catalogSha256'] = '0'*64
            (p/'encounters.json').write_text(json.dumps(x), encoding='utf-8')
            with self.assertRaisesRegex(ValueError, 'Identity mismatch'):
                qa.inspect(p, self.source, self.version)
            x['catalogSha256'] = old
            table = next(m for r in x['rooms'].values() for g in r['groups'] for m in g['methods'] if m['chance'] and m['entries'][0]['weight']>1)
            table['entries'][0]['weight'] -= 1
            (p/'encounters.json').write_text(json.dumps(x), encoding='utf-8')
            with self.assertRaisesRegex(ValueError, 'weights fail denominator'):
                qa.inspect(p, self.source, self.version)


if __name__ == '__main__':
    unittest.main()
