"""Build an offline CPU waterfall from native-2d-profile traces."""
import argparse
from html import escape
from math import ceil
from pathlib import Path
from statistics import mean

MAIN = ["Between updates", "Before input", "Input and ticks", "Before field",
        "Playfield", "After field", "Post marker to Last"]
RENDER = ["Extraction and handoff", "Render preparation", "Render and submit"]
COLORS = ["#64748b", "#0369a1", "#047857", "#687bb4", "#be4a14", "#95632b",
          "#6d28d9", "#276697", "#0f766e", "#933368"]


def read_trace(path):
    main, render, changes = [], [], []
    last = scene = None
    cpu_only = False
    with path.open(encoding="utf-8") as stream:
        for line in stream:
            if not line.endswith("\n"):
                break
            kind, stamp, *values = line.strip().split(",")
            end = int(stamp)
            if kind == "begin" and values == ["cpu.only"]:
                cpu_only = True
            elif kind == "main":
                if last is not None:
                    main.append([last, *map(int, values), end])
                last = end
            elif kind == "render":
                render.append([*map(int, values), end])
            elif kind == "frame" and values[:-3] != scene:
                scene = values[:-3]
                changes.append((end, " ".join(scene)))
    if cpu_only and not render:
        main = [row[1:] for row in main]
    if not main or (not render and not cpu_only):
        raise ValueError(f"{path} needs both main and render markers")
    for rows in (main, render):
        if any(r != sorted(r) for r in rows):
            raise ValueError(f"Unordered markers in {path}")
    return main, render, changes


def percentile(rows, p):
    return sorted(rows)[ceil(len(rows) * p / 100) - 1]


def duration(row):
    return (row[-1] - row[0]) / 1e6


def waterfall(label, selected, render):
    # Use timestamps, since the render worker can be a frame behind.
    begin, end = selected[0], selected[-1]
    overlapping = [r for r in render if r[0] < end and r[-1] > begin]
    start = min([begin] + [r[0] for r in overlapping])
    scale = 100 / (max([end] + [r[-1] for r in overlapping]) - start)
    html = [f"<h3>{escape(label)} · {duration(selected):.3f} ms</h3>",
            f"<small>Window starts at {start / 1e6:.3f} ms · width {100 / scale / 1e6:.3f} ms</small>"]
    for row, labels, offset in [(selected, MAIN if render else MAIN[1:], 0)] + [(r, RENDER, len(MAIN)) for r in overlapping]:
        html.append('<div class="track">')
        for i, (name, a, b) in enumerate(zip(labels, row, row[1:])):
            title = f"{name} · {(a-start)/1e6:.4f}–{(b-start)/1e6:.4f} ms · {(b-a)/1e3:.1f} µs"
            html.append(f'<span title="{title}" style="left:{(a-start)*scale}%;'
                        f'width:{(b-a)*scale}%;background:{COLORS[i+offset]}"></span>')
        html.append("</div>")
    return "".join(html)


def overview(rows):
    """Keep the peak of every 25 ms bin so a single hitch remains visible."""
    peaks = [0.0] * 200
    for row in rows:
        index = (rows[-1][-1] - row[-1]) // 25_000_000
        if index < len(peaks):
            peaks[-1-index] = max(peaks[-1-index], duration(row))
    maximum = max(peaks)
    bars = ["<h3>Update peaks · last 5 seconds</h3>",
            f"<small>25 ms bins · scale 0 to {maximum:.3f} ms</small>",
            '<svg viewBox="0 0 1000 92" width="100%" role="img" aria-label="Update peaks">']
    for i, value in enumerate(peaks):
        height = 90 * value / maximum
        bars.append(f'<rect x="{i*5}" y="{90-height}" width="4" height="{height}" fill="#0369a1">'
                    f'<title>{(200-i)*25} ms before end · {value:.4f} ms</title></rect>')
    return "".join(bars) + "</svg>"


def section(path, index, summary):
    main, render, changes = read_trace(path)
    cutoff = main[-1][-1] - 5_000_000_000
    html = [f'<section id="run{index}"><h2>{escape(path.stem)}</h2>']
    steady = [r for r in main if r[0] >= cutoff]
    mode = "Last to Last with render worker" if render else "CPU only, First to Last excluding runner sleep"
    html.append(f"<p>{mode}</p>")
    html.append(overview(steady))
    summary.append(f'<tr><td><a href="#run{index}">{escape(path.stem)}</a> · {mode}</td>'
                   + "".join(f"<td>{percentile([duration(r) for r in steady], p):.4f}</td>"
                             for p in (50, 95, 99, 100)) + "</tr>")
    tail = percentile([duration(r) for r in steady], 99)
    for rows, labels, offset in [(steady, MAIN if render else MAIN[1:], 0), (render, RENDER, len(MAIN))]:
        rows = [r for r in rows if r[0] >= cutoff]
        if not rows:
            continue
        group = "Main" if offset == 0 else "Render"
        html.append(f"<table><tr><th>{group} · {len(rows):,} samples</th>"
                    "<th>p50</th><th>p95</th><th>p99</th><th>Max</th><th>Tail mean</th></tr>")
        for i, name in enumerate(labels + ["Total"]):
            times = [duration(r) if name == "Total" else (r[i+1] - r[i])/1e6 for r in rows]
            stats = [percentile(times, p) for p in (50, 95, 99, 100)]
            color = COLORS[offset+i] if name != "Total" else "#111827"
            avg = "-" if offset else f"{mean(t for t, r in zip(times, rows) if duration(r) >= tail):.4f}"
            print(path.stem, name, *(round(t, 4) for t in stats), avg)
            html.append(f'<tr><td style="border-left:6px solid {color}">{name}</td>'
                        + "".join(f"<td>{v:.4f}</td>" for v in stats) + f"<td>{avg}</td></tr>")
        html.append("</table>")
    ordered = sorted(steady, key=duration)
    for p in (50, 95, 99, 100):
        html.append(waterfall(f"p{p}" if p < 100 else "Slowest", ordered[ceil(p*len(steady)/100)-1], render))
    for stamp, name in changes[1:]:
        arrival = next((row for row in main if row[-1] == stamp), None)
        if arrival:
            print(path.stem, name, "arrival", duration(arrival),
                  [(b-a)/1e6 for a, b in zip(arrival, arrival[1:])])
            html.append(waterfall(f"First update in {name}", arrival, render))
        transition = [r for r in main if stamp - 300_000_000 <= r[-1] <= stamp + 300_000_000]
        if transition:
            worst = max(transition, key=duration)
            print(path.stem, name, "transition", duration(worst), [(b-a)/1e6 for a, b in zip(worst,worst[1:])])
            html.append(waterfall(f"Slowest near {name}", worst, render))
    return "".join(html) + "</section>"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path)
    parser.add_argument("traces", nargs="+", type=Path)
    args = parser.parse_args()
    html = """<!doctype html><meta charset="utf-8"><title>Native 2D frame waterfall</title>
<style>
body{font:16px system-ui;color:#18293c;background:#edf2f7;max-width:980px;margin:40px auto;padding:0 16px}
section{background:white;padding:24px;margin:24px 0;border-radius:12px}
h2{margin-top:0}h3{margin-bottom:2px}small{color:#475569}
table{width:100%;margin:20px 0;border-collapse:collapse;font:14px monospace}
td,th{padding:6px;text-align:right;border-bottom:1px solid #ddd}
td:first-child,th:first-child{text-align:left}section tr:last-child{font-weight:bold}a{color:#075985}
.track{position:relative;background:#e2e8f0;height:22px;margin:4px 0}
span{position:absolute;height:100%}span:hover{opacity:.7}
</style><h1>Native 2D · CPU frame waterfall</h1>
<p>Milliseconds over the last five seconds of trace. Tail mean averages each interval
across the slowest 1% of main updates. Percentiles are independent.</p>
<p>Each example shows one real main update above overlapping render work.
Hover for timing. The gray gap includes scheduling, extraction and waits.
Tracks overlap in time. GPU execution and display latency are unmeasured.
Each arrival shows the first update in that scene and the slowest update within ±300 ms.</p>"""
    summary = ["<table><tr><th>Jump to capture</th><th>p50</th><th>p95</th><th>p99</th><th>Max</th></tr>"]
    sections = "".join(section(path, i, summary) for i, path in enumerate(args.traces))
    args.output.write_text(html + "".join(summary) + "</table>" + sections, encoding="utf-8")


if __name__ == "__main__":
    main()
