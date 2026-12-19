"""Check the archived samples and render the two README trajectories as SVG."""
import csv
import html
import math
import statistics
from collections import defaultdict
from datetime import datetime
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def read(name):
    with (ROOT / 'results' / name).open(encoding='utf-8') as f:
        return list(csv.DictReader(f))


def points(group):
    proofs = {row['id']: row for row in read('proofs.csv')}
    rows = [r for r in read('experiment.csv') if r['group'] == group]
    raw = defaultdict(list)
    for r in read('trajectory.csv'):
        if r['group'] == group:
            raw[r['id']].append(r)
    assert set(raw) == {r['id'] for r in rows}
    assert len({s['output_hash'] for samples in raw.values() for s in samples}) == 1
    start = {k: datetime.fromisoformat(proofs[k]['started']) for k in raw}
    rows.sort(key=lambda r: start[r['id']])
    first = rows[0]['id']
    result = []
    best = 1
    for row in rows:
        key = row['id']
        samples = raw[key]
        assert row['first'] == first and row['rounds'] == '21'
        assert sorted(int(s['round']) for s in samples) == list(range(21))
        assert all(s['sha256'] == row['sha256'] == proofs[key]['sha256'] for s in samples)
        divisor = 1000 if row['units'] == 'us/call' else int(row['size'])
        cost = statistics.median(int(s['ns']) / int(s['reps']) / divisor for s in samples)
        gain = float(rows[0]['median']) / cost
        assert math.isclose(cost, float(row['median']))
        assert math.isclose(gain, float(row['speed_vs_first']))
        best = max(best, gain)
        result.append(((start[key] - start[first]).total_seconds() / 60, gain, best))
    return result


ink, gray, green, red = '#1b2420', '#505c56', '#00843d', '#b00020'
svg = ['<svg xmlns="http://www.w3.org/2000/svg" width="1080" height="865" viewBox="0 0 1080 865" role="img" aria-labelledby="title desc">',
       '<title id="title">Optimization over time</title>',
       '<desc id="desc">Each dot is a verified version. The horizontal axis measures minutes since the first verification started for each task. The vertical axis shows speed relative to the first implementation, measured in a separate benchmark.</desc>',
       '<rect width="1080" height="865" fill="white"/>']


def text(x, y, label, size=18, color=ink, bold=False, anchor='start', serif=False):
    font = 'Georgia, serif' if serif else 'Arial, sans-serif'
    svg.append(f'<text x="{x}" y="{y}" font-family="{font}" font-size="{size}" '
               f'fill="{color}" font-weight="{700 if bold else 400}" text-anchor="{anchor}">'
               f'{html.escape(str(label))}</text>')


def line(x, y, xx, yy, color='#d9e4dc', width=1):
    svg.append(f'<line x1="{x}" y1="{y}" x2="{xx}" y2="{yy}" stroke="{color}" stroke-width="{width}"/>')


def dot(x, y):
    svg.append(f'<circle cx="{x}" cy="{y}" r="6.4" fill="{red}" stroke="white" stroke-width="1.7"/>')


def panel(group, top, heading, subtitle, minutes, ticks, notes):
    text(46, top, heading, 27, bold=True, serif=True)
    text(46, top + 30, subtitle, 18, gray)
    left, right, base = 98, 1014, top + 284

    def x(t):
        return round(left + (right - left) * t / minutes, 2)

    def y(value):
        return round(base - 222 * (value - 1) / (ticks[-1] - 1), 2)

    data = points(group)
    assert data[0] == (0, 1, 1) and data[-1][0] <= minutes and data[-1][2] <= ticks[-1]
    path = f'M{left} {base}' + ''.join(f' H{x(t)} V{y(best)}' for t, _, best in data[1:])
    svg.append(f'<path d="{path} V{base} Z" fill="#f1f8f4"/>')
    for tick in ticks:
        text(left - 16, y(tick) + 6, f'{tick}×', 16, gray, anchor='end')
        line(left, y(tick), right, y(tick), '#a8bcb0' if tick == 1 else '#d9e4dc')
    for tick in range(minutes + 1):
        line(x(tick), base, x(tick), base + 6, '#a8bcb0', 1.2)
        text(x(tick), base + 26, f'{tick} min' if tick == minutes else tick, 16, gray, anchor='middle')
    svg.append(f'<path d="{path}" fill="none" stroke="{green}" stroke-width="3.6" stroke-linejoin="round"/>')
    for i, label, tx, ty, align in notes:
        t, gain, _ = data[i]
        step = 1 if align == 'start' else -1
        line(x(t), y(gain), tx - step * 8, ty - 6, '#83a08f', 1.25)
        text(tx, ty, f'{gain:.1f}×', 19, '#006735', True, align)
        text(tx + step * (77 if gain >= 100 else 66), ty, label, 18, anchor=align)
    for t, gain, _ in data:
        svg.append(f'<g><title>{t:.2f} min · {gain:.1f}× as fast as our first version</title>')
        dot(x(t), y(gain))
        svg.append('</g>')


text(45, 56, 'Optimization over time', 39, bold=True, serif=True)
dot(664, 47)
text(679, 53, 'Verified version', 17)
line(846, 47, 881, 47, green, 3.5)
text(893, 53, 'Best so far', 17)
text(46, 90, 'Each clock starts with the first verification run. We measured speedups separately over 21 rounds.', 18, gray)
line(46, 111, 1034, 111, '#bdcec4')
panel('large', 151, 'Conway’s Game of Life',
      '96 generations on a 1,024 × 1,024 grid, including conversion. Our first version updated one cell at a time.',
      6, [1, 150, 300, 450, 600], [
          (1, 'Pack 64 cells into one word', 175, 297, 'start'),
          (3, 'Update 256 cells', 389, 354, 'end'),
          (4, 'Use four strips', 626, 354, 'end'),
          (5, 'Reuse rows', 752, 297, 'end'),
          (6, 'Reuse shifted rows', 899, 246, 'end'),
      ])
line(46, 490, 1034, 490, '#bdcec4')
panel('finite1', 531, 'Reciprocal square root',
      'Batches of 131,072 positive normal floats. Our first version used integer binary search.',
      8, [1, 30, 60, 90, 120], [
          (1, 'Scale inputs and use double precision', 174, 729, 'start'),
          (2, 'Find the leading bit to scale tiny inputs', 376, 795, 'start'),
          (3, 'Use double precision without scaling', 924, 626, 'end'),
      ])
svg.append('</svg>')
(ROOT / 'assets/optimization-trajectory.svg').write_text('\n'.join(svg) + '\n', encoding='utf-8')
