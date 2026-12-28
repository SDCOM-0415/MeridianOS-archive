"""Summarise the three complete run.py logs before discarding them."""
from collections import Counter
from pathlib import Path
import re
import sys

if not __debug__:
    raise SystemExit('enable assertions')
root = Path(sys.argv[1])
total = Counter()
for name, expected in [('normal', (24, 56, 8, 0, 88, 132, 0)),
                       ('stale', (12, 12, 0, 0, 24, 36, 0)),
                       ('faults', (80, 0, 0, 120, 80, 120, 24))]:
    data = (root / (name + '.log')).read_text().splitlines()
    assert data[-1] == f'{name} transactions {sum(expected[:4])} PASS'
    signatures, cases = {}, Counter()
    counts = Counter()
    for line in data:
        if re.fullmatch(name + ' (checked|small) [AB]', line):
            _, profile, layout = line.split()
        if line.startswith(('tx ', 'stale ')) and ' case=' in line:
            case = int(re.search(r'case=(\d+)', line).group(1))
            assert layout == line.split()[1]
            signature = re.sub(r'pid=\d+', 'pid=#', line)
            key = (layout, case)
            assert signatures.setdefault(key, signature) == signature
            cases[profile, key] += 1
            if layout == 'B':
                assert 'writes=[0, ' in line and 'sync=[0, ' in line
            if case == 0:
                assert 'slot=Locked home=match' in line and 'writes=[0, 0] sync=[0, 0]' in line
                counts['metadata'] += 1
            elif 'Ok(Some(Receipt' in line:
                counts['confirmed'] += 1
                assert 'phases=[1, 1, 1]' in line and ('sync=[8, 0]' in line or 'sync=[0, 8]' in line)
            elif 'Err(Rejected(' in line or 'Ok(None)' in line:
                counts['rejected' if 'Err' in line else 'abort'] += 1
                assert 'writes=[0, 0] sync=[0, 0]' in line
            elif 'Err(Unconfirmed(' in line:
                assert 'isolated=true' in line and 'writes=[0, 0]' not in line
                counts['uncertain'] += 1
            else:
                raise AssertionError(line)
        if 'closed case=' in line:
            assert 'stable=yes' in line
            counts['fsck'] += int(re.search(r'fsck=(\d+)x0', line).group(1))
        if 'forensic-only' in line:
            assert 'isolated=yes' in line and 'visible=new confirmed=no' in line
            counts['isolated_readback'] += 1
    assert all(cases['checked', k] == cases['small', k] for k in signatures)
    keys = ('confirmed', 'rejected', 'abort', 'uncertain', 'metadata', 'fsck', 'isolated_readback')
    assert tuple(counts[k] for k in keys) == expected, counts
    total.update(counts)
    print(name, dict(counts), 'O2/Oz match')
print('total', dict(total), 'OK')
