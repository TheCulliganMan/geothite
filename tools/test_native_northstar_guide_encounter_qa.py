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


class TerrainTamperTests(unittest.TestCase):
    def test_authenticated_blank_and_wrong_dimensions_are_rejected(self):
        try:
            from PIL import Image
        except ImportError:
            self.skipTest('Pillow is required for decoded terrain verification')
        with tempfile.TemporaryDirectory() as td:
            directory=Path(td)
            files=[directory/'day.png',directory/'night.png']
            view={'id':'a','width':2,'height':2,'snowPreview':False}
            manifest={'capture':{'tilePixels':16},'maps':[view]}
            def save_manifest():
                for period,path in zip(('day','night'),files):
                    view[period]={'file':path.name,'sha256':qa.digest(path)}
                (directory/'manifest.json').write_text(json.dumps(manifest),encoding='utf8')
            for file in files:
                im=Image.new('RGBA',(32,32),(2,5,8,255))
                im.putpixel((0,0),(7,9,30,255)); im.save(file)
            save_manifest()
            self.assertEqual(qa.verify_terrain(directory,1)['decoded_terrain_images'],2)
            for size,message in [((32,32),'uniform-color blank'),((31,32),'decoded dimensions mismatch')]:
                Image.new('RGBA',size,(0,0,0,255)).save(files[0])
                save_manifest() # Hash is correct: decode must still reject it.
                with self.assertRaisesRegex(ValueError,message):
                    qa.verify_terrain(directory,1)


if __name__ == '__main__':
    unittest.main()
