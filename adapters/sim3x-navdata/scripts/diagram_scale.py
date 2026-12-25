"""Finds where an airport diagram lies on the earth.

The PDF of a diagram does not say it, but it draws every runway from one end to the other and
to one scale, and the FAA publishes where the ends are. The drawn runways are laid over the
published ones; the result counts only if the diagram's own meridians and parallels then fall
on whole or half minutes, so that nothing is placed by a chance likeness.
"""

import cmath
import csv
import io
import math
import re
import subprocess
import zipfile

# The ellipsoid of the satellites.
AXIS_M, SQUEEZE = 6378137.0, 0.00669437999014
# A runway's middle line is a white stroke this wide, and lines of the graticule are black
# ones no wider than the other, points.
MIDDLE_WIDTH, THIN_WIDTH = 0.9, 0.4
# The least length of a drawn runway and of a line that is looked at, points.
RUNWAY, LINE = 40.0, 24.0
# How far a drawn runway end may lie from the published one, points.
END_OFF = 3.0
# How far north may lie from an edge of the page, radians.
TURN_OFF = math.radians(1.0)
# How far a line of the graticule may lie from its half minute, metres.
MINUTE_OFF = 12.0
# The least radius of a circle that holds a part of the airport, points.
CIRCLE = 20.0
WHITE, BLACK = "rgb(100%, 100%, 100%)", "rgb(0%, 0%, 0%)"


class Plane:
    """The ground about an airport, flat: places as east + i north, metres."""

    def __init__(self, places):
        self.centre = [sum(place[axis] for place in places) / len(places) for axis in (0, 1)]
        sine = math.sin(math.radians(self.centre[0]))
        bent = 1 - SQUEEZE * sine * sine
        self.cosine = math.cos(math.radians(self.centre[0]))
        self.sine = sine
        # Metres in a radian along the meridian and across it.
        self.along = AXIS_M * (1 - SQUEEZE) / bent**1.5
        self.across = AXIS_M / math.sqrt(bent)

    def factors(self):
        """East and north as sums of 1, dlat, dlon, dlat^2, dlat dlon and dlon^2, degrees."""
        by = math.radians(1)
        east = [0, 0, self.across * self.cosine * by, 0, -self.across * self.sine * by * by, 0]
        bow = self.across * self.sine * self.cosine / 2 * by * by
        return east, [0, self.along * by, 0, 0, 0, bow]

    def at(self, place):
        lat, lon = (value - middle for value, middle in zip(place, self.centre))
        terms = (1, lat, lon, lat * lat, lat * lon, lon * lon)
        return complex(*(sum(a * b for a, b in zip(terms, part)) for part in self.factors()))

    def place(self, at):
        lat = lon = 0.0
        for _ in range(4):
            off = at - self.at((self.centre[0] + lat, self.centre[1] + lon))
            lat += math.degrees(off.imag / self.along)
            lon += math.degrees(off.real / (self.across * self.cosine))
        return self.centre[0] + lat, self.centre[1] + lon


def published(archive):
    """The two ends of every runway of every airport by the FAA's identifier, from the
    archive of its 28-day subscription's tables."""
    with zipfile.ZipFile(archive) as tables, tables.open("APT_RWY_END.csv") as table:
        found = {}
        for row in csv.DictReader(io.TextIOWrapper(table, encoding="latin-1")):
            if row["LAT_DECIMAL"] and row["LONG_DECIMAL"]:
                ends = found.setdefault(row["ARPT_ID"], {}).setdefault(row["RWY_ID"], [])
                ends.append((float(row["LAT_DECIMAL"]), float(row["LONG_DECIMAL"])))
    return {airport: [ends for ends in runways.values() if len(ends) == 2]
            for airport, runways in found.items()}


def strokes(folder, pdf):
    """Everything drawn on the page: its fill, its stroke, the width of that, whether it is
    curved, and its corners as right + i up, points."""
    drawn = folder / "diagram.svg"
    subprocess.run(["pdftocairo", "-svg", str(pdf), str(drawn)], capture_output=True, check=True)
    for path in re.finditer(r"<path ([^>]*)/>", drawn.read_text()):
        about = dict(re.findall(r'([\w-]+)="([^"]*)"', path[1]))
        by = [1, 0, 0, 1, 0, 0]
        if turned := re.match(r"matrix\(([^)]*)\)", about.get("transform", "")):
            by = [float(number) for number in turned[1].replace(",", " ").split()]
        width = float(about.get("stroke-width", 0))
        for part in about.get("d", "").split("M")[1:]:
            corners = []
            for step in re.findall(r"[LCZ]?[^LCZ]*", part):
                numbers = [float(number) for number in re.findall(r"-?[\d.]+", step)]
                if len(numbers) >= 2:
                    x, y = numbers[-2:]
                    corners.append(complex(by[0] * x + by[2] * y + by[4],
                                           -(by[1] * x + by[3] * y + by[5])))
            yield about.get("fill"), about.get("stroke"), width, "C" in part, corners


def strip(corners):
    """The two ends of a shape that is long and narrow, or nothing."""
    edges = list(zip(corners, corners[1:] + corners[:1]))
    a, b = max(edges, key=lambda edge: abs(edge[1] - edge[0]))
    if abs(b - a) < RUNWAY / 2:
        return None
    way = (b - a) / abs(b - a)
    seen = [(corner - a) / way for corner in corners]
    first, last = min(at.real for at in seen), max(at.real for at in seen)
    low, high = min(at.imag for at in seen), max(at.imag for at in seen)
    if last - first < RUNWAY or high - low > (last - first) / 8:
        return None
    return tuple(a + way * complex(at, (low + high) / 2) for at in (first, last))


def runways_drawn(shapes):
    """The ends of every runway: of its middle line where it has one, of its surface where
    it has none."""
    middles = [tuple(corners) for _, stroke, width, _, corners in shapes
               if stroke == WHITE and width == MIDDLE_WIDTH and len(corners) == 2
               and abs(corners[1] - corners[0]) >= RUNWAY]
    surfaces = [strip(corners) for fill, _, _, _, corners in shapes
                if fill == BLACK and len(corners) >= 4]
    return middles, [ends for ends in surfaces if ends]


def matched(turn, start, runways, strips):
    """The published ends beside the drawn ones, of every runway that lies on one."""
    pairs = []
    for ends in runways:
        on_page = [turn * end + start for end in ends]
        ways = [way for found in strips for way in (found, found[::-1])]
        off = lambda way: max(abs(a - b) for a, b in zip(on_page, way))
        best = min(ways, key=off, default=None)
        if best and off(best) <= END_OFF:
            pairs += zip(ends, best)
    return pairs


def fitted(pairs):
    """The turn with the scale, and the start, that bring the first of each pair to the
    second."""
    middle, drawn = (sum(pair[side] for pair in pairs) / len(pairs) for side in (0, 1))
    top = sum((there - drawn) * (here - middle).conjugate() for here, there in pairs)
    turn = top / sum(abs(here - middle) ** 2 for here, _ in pairs)
    return turn, drawn - turn * middle


def upright(turn):
    """Whether north is along an edge of the page."""
    off = cmath.phase(turn) % (math.pi / 2)
    return min(off, math.pi / 2 - off) <= TURN_OFF


def candidates(runways, strips):
    """Every way to lay the published runways on the drawn ones, the best first."""
    found = {}
    for ends in runways:
        for drawn in strips:
            for way in (drawn, drawn[::-1]):
                turn, start = fitted(list(zip(ends, way)))
                if not upright(turn):
                    continue
                pairs = matched(turn, start, runways, strips)
                if len(pairs) >= 2:
                    turn, start = fitted(pairs)
                    off = max(abs(turn * here + start - there) for here, there in pairs)
                    key = (round(cmath.phase(turn), 2), round(abs(start)))
                    found.setdefault(key, (-len(pairs), off, turn, start))
    return sorted(found.values(), key=lambda way: way[:2])


def graticule(shapes, plane, turn, start):
    """How many parallels and how many meridians of the page fall on half minutes."""
    count = [0, 0]
    for _, stroke, width, curved, corners in shapes:
        if stroke != BLACK or width > THIN_WIDTH or curved or not 2 <= len(corners) <= 4:
            continue
        a, b = corners[0], corners[-1]
        if abs(b - a) < LINE or min(abs((b - a).real), abs((b - a).imag)) > 0.2:
            continue
        places = [plane.place((end - start) / turn) for end in (a, b)]
        for axis, metres in ((0, plane.along), (1, plane.across * plane.cosine)):
            halves = [place[axis] * 120 for place in places]
            by = math.radians(1 / 120) * metres
            if all(abs(at - round(halves[0])) * by <= MINUTE_OFF for at in halves):
                count[axis] += 1
    return count


def box(corners, size):
    """The left, top, right and bottom of a shape, in parts of the page."""
    across, up = [at.real for at in corners], [at.imag for at in corners]
    wide, high = size
    return [round(part, 5) for part in
            (min(across) / wide, -max(up) / high, max(across) / wide, -min(up) / high)]


def framed(shapes):
    """The corners of the frame about the drawing: the largest box on the page."""
    boxes = [corners for _, stroke, _, curved, corners in shapes
             if stroke == BLACK and not curved and len(corners) in (4, 5)]
    area = lambda corners: abs(((corners[2] - corners[0]) ** 2).imag)
    return max(boxes, key=area)


def enlarged(shapes):
    """The circles that show a part of the airport again and larger. A circle about the same
    part where it lies is drawn too: of every two the larger is the enlargement."""
    circles = []
    for _, stroke, _, curved, corners in shapes:
        if stroke != BLACK or not curved or abs(corners[0] - corners[-1]) > 0.5:
            continue
        wide = max(at.real for at in corners) - min(at.real for at in corners)
        high = max(at.imag for at in corners) - min(at.imag for at in corners)
        if wide >= 2 * CIRCLE and abs(wide - high) < 1:
            circles.append((wide, corners))
    circles.sort(key=lambda circle: circle[0])
    return [corners for _, corners in circles[len(circles) // 2 :]] if len(circles) > 1 else []


def scale(folder, pdf, size, runways):
    """How places on the earth fall on the diagram of an airport with these `runways`, as
    build-terminal-charts.py describes it; nothing where they are not found on it."""
    if not runways:
        raise ValueError(f"{pdf.name}: nobody publishes its runways")
    shapes = list(strokes(folder, pdf))
    middles, surfaces = runways_drawn(shapes)
    plane = Plane([end for ends in runways for end in ends])
    flat = [[plane.at(end) for end in ends] for ends in runways]
    for _, _, turn, start in candidates(flat, middles + surfaces):
        if min(graticule(shapes, plane, turn, start)) == 0:
            continue
        ways = [turn * complex(east, north) for east, north in zip(*plane.factors())]
        ways[0] += start
        return {
            "centre": [round(value, 7) for value in plane.centre],
            "across": [round(way.real / size[0], 9) for way in ways],
            "down": [round(-way.imag / size[1], 9) for way in ways],
            "within": box(framed(shapes), size),
            "insets": [box(circle, size) for circle in enlarged(shapes)],
        }
    raise ValueError(f"{pdf.name}: its runways are not where they are published")
