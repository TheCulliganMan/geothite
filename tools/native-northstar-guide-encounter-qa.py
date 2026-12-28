#!/usr/bin/env python3
"""Read-only release gate for generated Northstar Guide habitat artifacts.

Not a live gameplay test: uses the exact native-exported grid and roll tables.
Pass --source/--version (and preferably --pack) for the intended candidate.
"""
import argparse
from collections import Counter
from fractions import Fraction
import hashlib
import json
from pathlib import Path
import re
import sys


DENOMINATORS = {
    'Grass': (256, 100), 'Cave floor': (256, 100),
    'Local habitat': (256, 100), 'Surf': (256, 100),
    'Old Rod': (256, 256), 'Good Rod': (256, 256), 'Super Rod': (256, 256),
    'Headbutt': (10, 100), 'Rock Smash': (10, 100),
}
RODS = {'Old Rod', 'Good Rod', 'Super Rod'}
TIMES = ('day', 'night')
# Actual native export coordinates. Changes here require a separately reviewed
# native map change, not a convenient replacement to make the gate pass.
SAMPLES = (
    ('route-1', 14, 22, 'green', 'Grass', {'Grass'}),
    ('route-1', 14, 22, 'snow', 'Grass', {'Grass'}),
    ('route-7', 34, 25, 'green', 'Water', RODS | {'Surf'}),
    ('route-7', 34, 25, 'snow', 'No wild encounter at this tile', set()),
    ('bemidji-layered-fen', 15, 7, 'green', 'Water', RODS | {'Surf'}),
    ('bemidji-layered-fen', 15, 7, 'snow', 'Ice fishing hole', RODS),
    ('room-mnr03cave1f', 10, 3, 'green', 'Cave floor', {'Cave floor'}),
    ('room-mnr03cave1f', 10, 3, 'snow', 'Cave floor', {'Cave floor'}),
)


def require(condition, message):
    if not condition:
        raise ValueError(message)


def digest(path):
    with path.open('rb') as stream:
        return hashlib.file_digest(stream, 'sha256').hexdigest()


def inspect(directory, source, version, pack=None):
    paths = {name: directory / f'{name}.json' for name in ('manifest', 'encounters')}
    manifest, index = (json.loads(paths[name].read_text(encoding='utf-8')) for name in paths)
    capture = manifest['capture']
    identity = {key: index[key] for key in (
        'schema', 'source', 'packSha256', 'contentSha256', 'catalogSha256', 'edition', 'version')}
    require(identity['schema'] == 1, 'Unsupported encounter schema')
    for key, other in [('source', 'source'), ('packSha256', 'packSha256'),
                       ('contentSha256', 'contentSha256'), ('catalogSha256', 'catalogSha256'),
                       ('edition', 'hostedEdition'), ('version', 'hostedVersion')]:
        require(identity[key] == capture[other], f'Identity mismatch: encounters.{key} vs manifest.capture.{other}')
    for key in ('packSha256', 'contentSha256', 'catalogSha256'):
        require(re.fullmatch('[0-9a-f]{64}', identity[key]), f'Invalid {key}')
    require(re.fullmatch('[0-9a-f]{40}', identity['source']), 'Source is not a full commit hash')
    require(identity['source'] == source, 'Not the expected source commit')
    require(identity['version'] == version, 'Not the expected hosted version')
    require(all(capture['terrainDates'].get(w) for w in ('green', 'snow')), 'Missing clear/snow forecast sample')
    require(capture['hours'].get('day') == 12 and capture['hours'].get('night') == 22,
            'Unexpected day/night sample clocks')
    if pack is not None:
        require(digest(pack) == identity['packSha256'], 'Candidate pack does not match Guide identity')

    rooms = index['rooms']
    maps = {view['id']: view for view in manifest['maps']}
    require(len(maps) == len(manifest['maps']) > 0, 'Duplicate/empty map IDs')
    seen = set()
    for view in maps.values():
        require(view['sections'], f"{view['id']}: no native room sections")
        for sec in view['sections']:
            room = rooms[sec['map']]
            seen.add(sec['map'])
            require((room['width'], room['height']) == (sec['width'], sec['height']),
                    f"{view['id']}/{sec['map']}: section disagrees with room dimensions")
            require(0 <= sec['x'] <= view['width'] - sec['width'] and
                    0 <= sec['y'] <= view['height'] - sec['height'],
                    f"{view['id']}/{sec['map']}: section outside map bounds")
    require(seen == set(rooms), 'Native encounter rooms missing from manifest')

    counts = Counter()
    for name, room in rooms.items():
        groups = room['groups']
        require(room['width'] > 0 and room['height'] > 0 and groups, f'{name}: empty room')
        require(not groups[0]['methods'], f'{name}: zero cell must not have encounter tables')
        for field in ('rows', 'snowRows'):
            rows = room.get(field)
            if field == 'snowRows' and rows is None:
                continue
            require(len(rows) == room['height'], f'{name}/{field}: row count')
            for y, row in enumerate(rows):
                require(len(row) == room['width'] * 2 and re.fullmatch('[0-9a-fA-F]+', row),
                        f'{name}/{field}/{y}: malformed habitat grid row')
                require(all(value < len(groups) for value in bytes.fromhex(row)),
                        f'{name}/{field}/{y}: unknown habitat group')
        for i, group in enumerate(groups):
            for m in group['methods']:
                context = f"{name}/group{i}/{m['method']}/{m.get('time')}/{m['condition']}"
                chance, chance_out, weight_out = m['chance'], m['chanceOutOf'], m['weightOutOf']
                require(DENOMINATORS.get(m['method']) == (chance_out, weight_out),
                        f'{context}: wrong native denominator')
                require(type(chance) is int and 0 <= chance <= chance_out, f'{context}: invalid chance')
                entries = m['entries']
                require(len({e['species'] for e in entries}) == len(entries), f'{context}: duplicate species')
                require(all(type(e['weight']) is int and 0 < e['weight'] <= weight_out and
                            1 <= e['low'] <= e['high'] <= 100 for e in entries), f'{context}: bad species row')
                require(sum(e['weight'] for e in entries) == (weight_out if chance else 0),
                        f'{context}: weights fail denominator (or positive entries at zero chance)')
                counts[(m['method'], 'positive' if chance else 'zero')] += 1
    require(sum(counts.values()) > 0, 'No native encounter tables')

    samples = []
    for mid, x, y, weather, label, expected in SAMPLES:
        view = maps[mid]
        sections = [s for s in view['sections'] if s['x'] <= x < s['x'] + s['width'] and
                    s['y'] <= y < s['y'] + s['height']]
        require(len(sections) == 1, f'{mid} {x},{y}: expected exactly one native section')
        sec = sections[0]
        room = rooms[sec['map']]
        rows = (room.get('snowRows') or room['rows']) if weather == 'snow' else room['rows']
        local_x, local_y = x-sec['x'], y-sec['y']
        group = room['groups'][int(rows[local_y][local_x*2:local_x*2+2], 16)]
        require(group['label'] == label, f"{mid} {x},{y} {weather}: {group['label']} != {label}")
        for time in TIMES:
            methods = [m for m in group['methods'] if m.get('time', time) == time and
                       (m.get('weather') or weather) == weather and
                       m['story'] in ('All journeys', 'After the League') and m['chance'] > 0]
            require({m['method'] for m in methods} == expected,
                    f'{mid} {x},{y} {weather}/{time}: unexpected habitat methods')
            # Report actual raw native numerators, exact combined rational odds,
            # and percentage for each species, not copy historical species data.
            tables = []
            for m in methods:
                odds = []
                for e in m['entries']:
                    raw = Fraction(m['chance'] * e['weight'], m['chanceOutOf'] * m['weightOutOf'])
                    odds.append({'species': e['species'], 'name': e['name'],
                                 'levels': [e['low'], e['high']],
                                 'species_roll': [e['weight'], m['weightOutOf']],
                                 'per_attempt': [raw.numerator, raw.denominator],
                                 'percent': round(float(raw) * 100, 6)})
                require(sum(Fraction(*row['per_attempt']) for row in odds) ==
                        Fraction(m['chance'], m['chanceOutOf']), f'{mid}/{m["method"]}: joint odds do not sum to chance')
                tables.append({'method': m['method'], 'condition': m['condition'],
                               'encounter_roll': [m['chance'], m['chanceOutOf']], 'species': odds})
            samples.append({'map': mid, 'tile': [x,y], 'room': sec['map'], 'local_tile': [local_x, local_y],
                            'weather': weather, 'time': time, 'label': label, 'tables': tables})
    return {'result': 'PASS', 'identity': identity, 'pack_file_verified': pack is not None,
            'artifact_sha256': {name: digest(path) for name, path in paths.items()},
            'maps': len(maps), 'rooms': len(rooms), 'tables': sum(counts.values()),
            'table_counts': {f'{method}/{kind}': count for (method, kind), count in sorted(counts.items())},
            'samples': samples}


def verify_terrain(directory, expected_maps):
    """Decode actual terrain images, not just PNG header dimensions."""
    try:
        from PIL import Image
    except ImportError as error:
        raise ValueError('Terrain decoding requires Pillow in the QA Python environment') from error
    manifest = json.loads((directory / 'manifest.json').read_text(encoding='utf-8'))
    views = manifest['maps']
    require(len(views) == expected_maps, f'Expected {expected_maps} views, got {len(views)}')
    tile_pixels = manifest['capture']['tilePixels']
    counts = Counter()
    for view in views:
        periods = ('day', 'night', 'snow-day', 'snow-night') if view.get('snowPreview') else ('day','night')
        for period in periods:
            artifact = view[period]
            path = directory / artifact['file']
            context = f"{view['id']}/{period}"
            require(path.parent.resolve() == directory.resolve(), f'{context}: unexpected file path')
            require(digest(path) == artifact['sha256'], f'{context}: terrain SHA256 mismatch')
            with Image.open(path) as im:
                require(im.format == 'PNG', f'{context}: non-PNG terrain')
                require(im.size == (view['width'] * tile_pixels, view['height'] * tile_pixels),
                        f'{context}: decoded dimensions mismatch')
                im.verify()
            with Image.open(path) as im:
                rgb = im.convert('RGBA')
                extrema = rgb.getextrema()
                require(extrema[3][1] != 0, f'{context}: completely transparent terrain')
                require(any(minimum != maximum for minimum, maximum in extrema[:3]),
                        f'{context}: uniform-color blank terrain')
            counts[period] += 1
        if view.get('permanentWinter'):
            require(view['day']['sha256'] == view['snow-day']['sha256'] and
                    view['night']['sha256'] == view['snow-night']['sha256'],
                    f"{view['id']}: permanent-winter preview differs by climate")
    outdoor_count = sum(bool(view.get('snowPreview')) for view in views)
    require(all(counts.get(p, 0) == len(views) for p in ('day','night')) and
            all(counts.get(p, 0) == outdoor_count for p in ('snow-day','snow-night')),
            'Missing terrain climate coverage')
    return {'views': len(views), 'four_climate_views': outdoor_count,
            'decoded_terrain_images': sum(counts.values()), 'period_counts': dict(counts),
            'blank_or_dimension_failures': 0}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('guide_dir', type=Path, help='Generated explorer directory containing manifest.json and encounters.json')
    parser.add_argument('--source', required=True, help='Exact expected full git source hash')
    parser.add_argument('--version', required=True, type=int, help='Exact expected hosted release version')
    parser.add_argument('--pack', type=Path, help='Optional actual candidate hosted.crystalpack; hash checked')
    parser.add_argument('--receipt', type=Path, help='Optional complete JSON receipt with raw sample tables')
    parser.add_argument('--expected-maps', type=int, help='Exact intended map view count; also decode every declared terrain PNG via Pillow')
    args = parser.parse_args()
    try:
        result = inspect(args.guide_dir, args.source, args.version, args.pack)
        if args.expected_maps is not None:
            result['terrain'] = verify_terrain(args.guide_dir, args.expected_maps)
        if args.receipt:
            args.receipt.write_text(json.dumps(result, indent=2, ensure_ascii=False)+'\n', encoding='utf-8')
        print(json.dumps({k:v for k,v in result.items() if k!='samples'}, indent=2))
        for sample in result['samples']:
            print(f"{sample['map']} {sample['tile']} {sample['weather']}/{sample['time']}: {sample['label']}")
            for table in sample['tables']:
                top = table['species'][0]
                print(f"  {table['method']} ({table['condition']}) {table['encounter_roll']}: "
                      f"{top['name']} {top['species_roll']} => {top['percent']}%/attempt")
    except (OSError, ValueError, KeyError, TypeError, IndexError) as error:
        print(f'FAIL: {error}', file=sys.stderr)
        return 1
    return 0


if __name__ == '__main__':
    raise SystemExit(main())
