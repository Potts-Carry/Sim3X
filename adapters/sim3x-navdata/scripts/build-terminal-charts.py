#!/usr/bin/env python3
"""Compiles the terminal charts of the Waypoint page into one PMTiles archive.

    build-terminal-charts.py dtpp_plates.bin AIRAC CSV.zip terminal_charts.pmtiles

The input is the FAA's terminal procedure charts as the electronic flight bag packs them:
"FBDTPP01", the length of an index as a little-endian u32, the index in JSON and the PDF
pages it points into. AIRAC is their cycle, such as 2612. CSV.zip holds the tables of the FAA's
28-day subscription, which say where the runways of the airport diagrams end.

Every page becomes a sheet of pictures: one tile of ZOOMS[0] near the equator, where the
Mercator projection does not bend it, and finer ones down to ZOOMS[1]. The archive's
metadata lists the sheets of each airport under "airports":

    {"name", "kind", "corners": [north, west, south, east],
     "scale": {"centre": [lat, lon], "across": [6], "down": [6],
               "within": [left, top, right, bottom], "insets": [[4], ...]}}

The corners are those of what is printed on the page, without the empty paper about it.
"scale" is there for the pages whose PDF says where they lie on the earth. The fraction of
the width at which a place is drawn is

    a0 + a1 dlat + a2 dlon + a3 dlat^2 + a4 dlat dlon + a5 dlon^2

with dlat and dlon in degrees from "centre", and the same for its height. "within" bounds
the plan view, outside which the page is not to scale, and "insets" are the boxes in it
that are not to scale either. The PDFs do not say where the plan view is, so it is
looked for among the ruled lines of the page; a page on which it is not found has no scale.
The PDFs of airport diagrams do not say where they lie at all: diagram_scale.py finds it.

Needs pdftoppm, pdftocairo, pdfinfo, gdalinfo, gdaltransform and magick.
"""

import concurrent.futures
import gzip
import hashlib
import json
import math
import re
import struct
import subprocess
import sys
import tempfile
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import diagram_scale

MAGIC = b"FBDTPP01"
KINDS = {
    "APD": "airport_diagram",
    "MIN": "minimums",
    "DP": "departure",
    "ODP": "departure",
    "STR": "arrival",
    "IAP": "approach",
}
ZOOMS = (12, 15)
TILE = 256
SHEET = TILE << (ZOOMS[1] - ZOOMS[0])
# White left about a page, so that nothing of the next one shines through its edge.
MARGIN = 32
# White kept about what is printed.
BORDER = 6
# Resolution at which the ruled lines are looked for, dots per inch, and how far from one
# another two of them may end that meet.
RULED_DPI = 150
MEET = 4
# How far a place may be drawn from where the PDF puts it, as a part of the page.
MOST_ERROR = 0.0005
ROOT_BYTES = 16384 - 127


def run(*command, text=None):
    done = subprocess.run(command, input=text, capture_output=True, check=True)
    return done.stdout


def plates(path):
    blob = path.read_bytes()
    if blob[:8] != MAGIC:
        sys.exit(f"{path} is not a pack of terminal charts")
    (length,) = struct.unpack_from("<I", blob, 8)
    index = json.loads(blob[12 : 12 + length])
    for plate in index:
        start = 12 + length + plate["rel_offset"]
        page = blob[start : start + plate["length"]]
        if hashlib.sha256(page).hexdigest() != plate["sha256_hex"]:
            sys.exit(f"{plate['pdf_name']} is damaged")
        yield plate, page


def solved(rows, values):
    """The least-squares solution of rows * x = values."""
    size = len(rows[0])
    table = [
        [sum(row[i] * row[j] for row in rows) for j in range(size)]
        + [sum(row[i] * value for row, value in zip(rows, values))]
        for i in range(size)
    ]
    for at in range(size):
        best = max(range(at, size), key=lambda row: abs(table[row][at]))
        table[at], table[best] = table[best], table[at]
        table[at] = [value / table[at][at] for value in table[at]]
        for row in range(size):
            if row != at:
                by = table[row][at]
                table[row] = [a - by * b for a, b in zip(table[row], table[at])]
    return [row[size] for row in table]


def terms(lat, lon):
    return [1.0, lat, lon, lat * lat, lat * lon, lon * lon]


def runs(dots, least):
    """The first and the last of every run of at least so many black dots."""
    return [(run.start(), run.end() - 1) for run in re.finditer(b"\1{%d,}" % least, dots)]


def lines_apart(places):
    """One place of each line, which may be several dots thick."""
    return [at for at, before in zip(places, [-9, *places]) if at - before > 1]


def boxes(lines, columns, frame):
    """The rectangles among the horizontal `lines`, each a row and its first and last
    column, that the black dots of the `columns` close at the sides, or the frame does."""
    left, top, right, bottom = frame

    def closed(x, above, below):
        if x <= left + MEET or x >= right - MEET:
            return True
        least = below - above - 2 * MEET
        return any(start <= above + MEET and end >= below - MEET
                   for column in columns[x - MEET : x + MEET + 1]
                   for start, end in runs(column, least))

    found = []
    for at, (above, a, b) in enumerate(lines):
        for below, c, d in lines[at + 1 :]:
            # One of the two may go on beyond the box, as the frame does.
            west, east = max(a, c), min(b, d)
            whole = [(a, b), (c, d)]
            if below - above < 5 * MEET or east - west > (right - left) * 0.7:
                continue
            if not any(abs(w - west) <= MEET and abs(e - east) <= MEET for w, e in whole):
                continue
            if closed(west, above, below) and closed(east, above, below):
                found.append((west, above, east, below))
    # What a larger box holds says nothing more.
    holds = lambda big, box: big != box and all(
        big[n] <= box[n] + MEET and big[n + 2] >= box[n + 2] - MEET for n in (0, 1))
    kept = []
    for box in sorted(set(found), key=lambda b: (b[0] - b[2]) * (b[3] - b[1])):
        if not any(holds(big, box) for big in kept):
            kept.append(box)
    return kept


def plan_view(folder, pdf):
    """The plan view of an approach chart and the boxes in it, each as left, top, right and
    bottom in parts of the page. The plan view is the tallest part of the page between two
    lines ruled from one of its edges."""
    drawn = folder / "ruled"
    run("pdftoppm", "-gray", "-r", str(RULED_DPI), "-aa", "no", "-aaVector", "no",
        "-singlefile", str(pdf), str(drawn))
    picture = Path(f"{drawn}.pgm").read_bytes()
    head = re.match(rb"P5\s+(\d+)\s+(\d+)\s+255\s", picture)
    wide, high = int(head[1]), int(head[2])
    # Water and terrain are grey.
    dots = picture[head.end():].translate(bytes(int(shade < 100) for shade in range(256)))
    columns = [dots[x::wide] for x in range(wide)]
    tall = [x for x in range(wide) if runs(columns[x], high * 3 // 10)]
    if not tall or tall[-1] - tall[0] < wide * 0.7:
        raise ValueError(f"{pdf.name}: it has no frame")
    left, right = tall[0], tall[-1]
    across = right - left
    ruled = [runs(dots[y * wide : (y + 1) * wide], across // 10) for y in range(high)]
    parting = lines_apart([
        y for y, found in enumerate(ruled)
        if any((a <= left + MEET or b >= right - MEET) and b - a >= across / 2 for a, b in found)
    ])
    parts = [(after - before, before, after) for before, after in zip(parting, parting[1:])]
    depth, top, bottom = max(parts, default=(0, 0, 0))
    if depth < high / 4:
        raise ValueError(f"{pdf.name}: it has no plan view")
    lines = [(y, a, b) for y in range(top + MEET + 1, bottom - MEET) for a, b in ruled[y]]
    lines = [(top, left, right), *lines, (bottom, left, right)]
    parts_of = lambda box: [box[0] / wide, box[1] / high, box[2] / wide, box[3] / high]
    frame = (left, top, right, bottom)
    # A box that stands free is the name of a station, over ground that is to scale.
    insets = [box for box in boxes(lines, columns, frame)
              if box[0] <= left + MEET or box[1] == top
              or box[2] >= right - MEET or box[3] == bottom]
    return parts_of(frame), [parts_of(box) for box in insets]


def scale(folder, pdf, page_points):
    """How places on the earth fall on the page, or nothing if its PDF does not say."""
    info = json.loads(run("gdalinfo", "-json", str(pdf)))
    step = info.get("geoTransform")
    if not step or not info.get("coordinateSystem", {}).get("wkt"):
        return None
    wide, high = info["size"]
    if abs(wide / high - page_points[0] / page_points[1]) > 0.003:
        raise ValueError(f"{pdf.name}: the page and its picture differ in shape")
    if step[2] or step[4]:
        raise ValueError(f"{pdf.name}: the page is turned")
    within, insets = plan_view(folder, pdf)
    left, top, right, bottom = within
    spots = [
        (left + (right - left) * i / 6, top + (bottom - top) * j / 6)
        for i in range(7)
        for j in range(7)
    ]
    asked = "".join(f"{x * wide} {y * high}\n" for x, y in spots)
    told = run("gdaltransform", "-t_srs", "EPSG:4326", str(pdf), text=asked.encode())
    places = [tuple(map(float, line.split()[:2])) for line in told.splitlines()]
    centre = [sum(p[1] for p in places) / 49, sum(p[0] for p in places) / 49]
    rows = [terms(lat - centre[0], lon - centre[1]) for lon, lat in places]
    fits = [solved(rows, [spot[axis] for spot in spots]) for axis in (0, 1)]
    for axis, fit in enumerate(fits):
        for row, spot in zip(rows, spots):
            if abs(sum(a * b for a, b in zip(row, fit)) - spot[axis]) > MOST_ERROR:
                raise ValueError(f"{pdf.name}: its projection does not fit")
    return {
        "centre": [round(value, 7) for value in centre],
        "across": [round(value, 9) for value in fits[0]],
        "down": [round(value, 9) for value in fits[1]],
        "within": within,
        "insets": insets,
    }


def trimmed(scale, box):
    """`scale` in parts of the `box` of the page: its left, top, width and height."""
    def along(factors, start, part):
        return [round((factor - start * (at == 0)) / part, 9)
                for at, factor in enumerate(factors)]

    left, top, wide, high = box
    def inside(edges):
        parts = zip(edges, (left, top, left, top), (wide, high, wide, high))
        return [round((at - start) / part, 5) for at, start, part in parts]

    return {
        "centre": scale["centre"],
        "across": along(scale["across"], left, wide),
        "down": along(scale["down"], top, high),
        "within": inside(scale["within"]),
        "insets": [inside(box) for box in scale["insets"]],
    }


def printed(picture, size):
    """The box of what is printed on a page of `size` pixels, in parts of the page: its
    left, top, width and height."""
    found = run("magick", picture, "-fuzz", "20%", "-format", "%@", "info:").decode()
    wide, high, left, top = map(int, re.fullmatch(r"(\d+)x(\d+)\+(\d+)\+(\d+)", found).groups())
    right, bottom = min(left + wide + BORDER, size[0]), min(top + high + BORDER, size[1])
    left, top = max(left - BORDER, 0), max(top - BORDER, 0)
    return [left / size[0], top / size[1], (right - left) / size[0], (bottom - top) / size[1]]


def pictures(folder, pdf, size):
    """The box of what is printed, and the tiles of a page of `size` pixels in the middle of
    its sheet, by zoom, column and row."""
    wide, high = size
    drawn = folder / "page"
    run("pdftoppm", "-png", "-singlefile", "-scale-to-x", str(wide),
        "-scale-to-y", str(high), str(pdf), str(drawn))
    tiles = {}
    for zoom in range(ZOOMS[0], ZOOMS[1] + 1):
        count = 1 << (zoom - ZOOMS[0])
        run("magick", f"{drawn}.png", "-background", "white", "-gravity", "center",
            "-extent", f"{SHEET}x{SHEET}", "-filter", "Box",
            "-resize", f"{count * TILE}x{count * TILE}!", "-gravity", "NorthWest",
            "-dither", "None", "-colors", "48",
            "-crop", f"{TILE}x{TILE}", "+repage", "-strip",
            "-define", "png:compression-level=9", f"PNG8:{folder}/{zoom}-%d.png")
        for number in range(count * count):
            row, column = divmod(number, count)
            tiles[zoom, column, row] = (folder / f"{zoom}-{number}.png").read_bytes()
    return printed(f"{drawn}.png", size), tiles


def compiled(job):
    (plate, page), runways = job
    with tempfile.TemporaryDirectory() as name:
        folder = Path(name)
        pdf = folder / plate["pdf_name"]
        pdf.write_bytes(page)
        about = run("pdfinfo", str(pdf)).decode()
        points = re.search(r"Page size:\s+([\d.]+) x ([\d.]+)", about)
        points = [float(points[1]), float(points[2])]
        by = (SHEET - 2 * MARGIN) / max(points)
        size = [2 * round(side * by / 2) for side in points]
        try:
            if plate["chart_code"] == "APD":
                lies = diagram_scale.scale(folder, pdf, points, runways)
            else:
                lies = scale(folder, pdf, points)
        except ValueError as error:
            print(f"without a position: {error}", file=sys.stderr)
            lies = None
        box, tiles = pictures(folder, pdf, size)
        return size, box, lies and trimmed(lies, box), tiles


def number_of(zoom, x, y):
    """The place of a tile along the Hilbert curves of all zooms."""
    total = ((1 << (2 * zoom)) - 1) // 3
    side = 1 << zoom
    half = side >> 1
    while half:
        right, below = int(x & half > 0), int(y & half > 0)
        total += half * half * ((3 * right) ^ below)
        if not below:
            if right:
                x, y = side - 1 - x, side - 1 - y
            x, y = y, x
        half >>= 1
    return total


def varint(value):
    out = bytearray()
    while value >= 0x80:
        out.append(value & 0x7F | 0x80)
        value >>= 7
    out.append(value)
    return bytes(out)


def directory(entries):
    """Entries of first tile, run, offset and length, as the format packs them."""
    out = [varint(len(entries))]
    starts = [0] + [entry[0] for entry in entries]
    out += [varint(after - before) for before, after in zip(starts, starts[1:])]
    out += [varint(entry[1]) for entry in entries]
    out += [varint(entry[3]) for entry in entries]
    out += [varint(entry[2] + 1) for entry in entries]
    return gzip.compress(b"".join(out), mtime=0)


def directories(entries):
    root = directory(entries)
    size = 4096
    leaves = b""
    while len(root) > ROOT_BYTES or not entries:
        leaves, pointers = b"", []
        for at in range(0, len(entries), size):
            leaf = directory(entries[at : at + size])
            pointers.append((entries[at][0], 0, len(leaves), len(leaf)))
            leaves += leaf
        root = directory(pointers)
        size *= 2
    return root, leaves


def archive(tiles, metadata, bounds):
    data, known, entries = bytearray(), {}, []
    for number in sorted(tiles):
        picture = tiles[number]
        digest = hashlib.sha256(picture).digest()
        if digest not in known:
            known[digest] = len(data)
            data += picture
        offset = known[digest]
        last = entries[-1] if entries else None
        if last and last[0] + last[1] == number and last[2] == offset:
            entries[-1] = (last[0], last[1] + 1, offset, len(picture))
        else:
            entries.append((number, 1, offset, len(picture)))
    root, leaves = directories(entries)
    about = gzip.compress(json.dumps(metadata, separators=(",", ":")).encode(), mtime=0)
    starts = [127]
    for part in (root, about, leaves):
        starts.append(starts[-1] + len(part))
    header = b"PMTiles\x03" + struct.pack(
        "<11Q", starts[0], len(root), starts[1], len(about), starts[2], len(leaves),
        starts[3], len(data), len(tiles), len(entries), len(known)
    )
    middle = [(bounds[0] + bounds[2]) // 2, (bounds[1] + bounds[3]) // 2]
    # Clustered; directories in gzip; pictures not packed again; PNG.
    header += bytes([1, 2, 1, 2, *ZOOMS])
    header += struct.pack("<4i", *bounds) + bytes([ZOOMS[0]]) + struct.pack("<2i", *middle)
    return header + root + about + leaves + bytes(data)


def latitude(y):
    """Of a line `y` tiles of the coarsest zoom from the top of the world."""
    return math.degrees(math.atan(math.sinh(math.pi * (1 - 2 * y / (1 << ZOOMS[0])))))


def longitude(x):
    return x / (1 << ZOOMS[0]) * 360 - 180


def main():
    source, cycle, tables, target = Path(sys.argv[1]), sys.argv[2], sys.argv[3], Path(sys.argv[4])
    runways = diagram_scale.published(tables)
    jobs = [(job, runways.get(job[0]["faa_ident"], []))
            for job in plates(source) if job[0]["chart_code"] in KINDS]
    side = math.ceil(math.sqrt(len(jobs)))
    first = (1 << ZOOMS[0]) // 2 - side // 2
    tiles, airports = {}, {}
    with concurrent.futures.ThreadPoolExecutor(4) as pool:
        for at, (((plate, _), _), made) in enumerate(zip(jobs, pool.map(compiled, jobs))):
            (wide, high), (left, top, box_w, box_h), lies, sheet = made
            down, across = divmod(at, side)
            column, row = first + across, first + down
            for (zoom, x, y), picture in sheet.items():
                deep = zoom - ZOOMS[0]
                tiles[number_of(zoom, (column << deep) + x, (row << deep) + y)] = picture
            west = column + 0.5 + (left - 0.5) * wide / SHEET
            north = row + 0.5 + (top - 0.5) * high / SHEET
            east, south = west + box_w * wide / SHEET, north + box_h * high / SHEET
            chart = {
                "name": plate["chart_name"],
                "kind": KINDS[plate["chart_code"]],
                "corners": [
                    round(latitude(north), 9),
                    round(longitude(west), 9),
                    round(latitude(south), 9),
                    round(longitude(east), 9),
                ],
            }
            if lies:
                chart["scale"] = lies
            airports.setdefault(plate["icao_ident"] or plate["airport_ident"], []).append(chart)
    order = list(dict.fromkeys(KINDS.values()))
    for charts in airports.values():
        charts.sort(key=lambda chart: (order.index(chart["kind"]), chart["name"]))
    metadata = {"name": f"Terminal charts, AIRAC {cycle}", "airports": airports}
    edges = [longitude(first), latitude(first + side), longitude(first + side), latitude(first)]
    packed = archive(tiles, metadata, [round(edge * 1e7) for edge in edges])
    target.write_bytes(packed)
    to_scale = sum("scale" in chart for charts in airports.values() for chart in charts)
    print(f"{len(jobs)} charts of {len(airports)} airports, {to_scale} to scale, "
          f"{len(packed)} bytes")


if __name__ == "__main__":
    main()
