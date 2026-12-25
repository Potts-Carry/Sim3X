#!/usr/bin/env python3
"""Fetches the airspace the FAA's 28-day subscription does not have the outlines of.

    fetch-airspace-areas.py airspace_areas.json

These are the terminal radar service areas, the areas around class B airports where a
transponder with altitude is required, the air defence identification zones and the areas
with special air traffic rules. They come from the public map layers of the FAA's
aeronautical information services. The file:

    {"effective": "2026/12/23", "areas": [[name, type, floor, ceiling, outline], ...]}

where the type is the FAA's code, `TRSA`, `MODE-C`, `ADIZ` or `SATA`, a floor or a ceiling is
`[feet, "MSL"]`, `[feet, "SFC"]` above the surface or null for none, and the outline is
`[[latitude, longitude], ...]`, true to TOLERANCE_NM.

Around Guam and Hawaii a zone has an inner boundary that the FAA has as an outline of its own.
Such a zone is one outline here: a cut joins both boundaries where they are nearest.
"""

import datetime
import json
import math
import sys
import urllib.parse
import urllib.request

LAYERS = "https://services6.arcgis.com/ssFJjBXIUyZDrSYZ/arcgis/rest/services"
WANTED = (("Class_Airspace", "MODE-C"), ("Boundary_Airspace", "TRSA"),
          ("Boundary_Airspace", "ADIZ"), ("Boundary_Airspace", "SATA"))
FIELDS = "NAME,UPPER_VAL,UPPER_UOM,UPPER_CODE,LOWER_VAL,LOWER_UOM,LOWER_CODE"
TOLERANCE_NM = 0.05
# The FAA's number for a limit there is none of.
NONE = -9998


def asked(path, **parameters):
    url = f"{LAYERS}/{path}?{urllib.parse.urlencode(parameters)}"
    with urllib.request.urlopen(url, timeout=120) as answer:
        found = json.load(answer)
    if "error" in found or found.get("properties", {}).get("exceededTransferLimit"):
        sys.exit(f"{path}: {found.get('error', 'more than one answer holds')}")
    return found


def height(value, unit, code):
    if code == "UNLTD" or value in (None, NONE):
        return None
    feet = value * 100 if unit == "FL" else value
    return [feet, "SFC" if code == "SFC" else "MSL"]


def flat(place, scale):
    return place[0] * scale * 60.0, place[1] * 60.0


def off(place, start, end):
    """How far a place is from a line, all on a flat map."""
    dx, dy = end[0] - start[0], end[1] - start[1]
    length = dx * dx + dy * dy
    share = 0.0
    if length:
        share = min(1.0, max(0.0, ((place[0] - start[0]) * dx + (place[1] - start[1]) * dy) / length))
    return math.hypot(place[0] - start[0] - share * dx, place[1] - start[1] - share * dy)


def simpler(ring):
    """The corners of a ring that are needed to stay within the tolerance."""
    scale = math.cos(math.radians(ring[0][1]))
    places = [flat(place, scale) for place in ring]
    kept, spans = {0, len(ring) - 1}, [(0, len(ring) - 1)]
    while spans:
        first, last = spans.pop()
        between = range(first + 1, last)
        if not between:
            continue
        worst = max(between, key=lambda at: off(places[at], places[first], places[last]))
        if off(places[worst], places[first], places[last]) > TOLERANCE_NM:
            kept.add(worst)
            spans += [(first, worst), (worst, last)]
    return [ring[at] for at in sorted(kept)]


def turned(ring, at):
    """A closed ring that begins and ends at one of its corners."""
    open_ring = ring[:-1] if ring[0] == ring[-1] else ring
    return open_ring[at:] + open_ring[:at + 1]


def cut(outer, inner):
    """One outline of what lies between two."""
    pairs = ((math.dist(a, b), i, j) for i, a in enumerate(outer[:-1]) for j, b in enumerate(inner[:-1]))
    _, i, j = min(pairs)
    clockwise = lambda ring: sum((b[0] - a[0]) * (b[1] + a[1]) for a, b in zip(ring, ring[1:])) > 0
    hole = turned(inner, j)
    if clockwise(outer) == clockwise(inner):
        hole = hole[::-1]
    return turned(outer, i) + hole


def outlines(kind, features):
    """Name, floor, ceiling and outline of each area."""
    areas, inner = [], {}
    for feature in features:
        about, shape = feature["properties"], feature["geometry"]
        floor = height(about["LOWER_VAL"], about["LOWER_UOM"], about["LOWER_CODE"]) or [0, "SFC"]
        ceiling = height(about["UPPER_VAL"], about["UPPER_UOM"], about["UPPER_CODE"])
        whole = shape["coordinates"] if shape["type"] == "MultiPolygon" else [shape["coordinates"]]
        for polygon in whole:
            ring, name = simpler(polygon[0]), " ".join(about["NAME"].split())
            if name.endswith(" INNER BOUNDARY"):
                inner[name.removesuffix(" INNER BOUNDARY")] = ring
            else:
                areas.append([name.removesuffix(" OUTER BOUNDARY"), kind, floor, ceiling, ring])
    for area in areas:
        if area[0] in inner:
            area[4] = cut(area[4], inner.pop(area[0]))
    if inner:
        sys.exit(f"an inner boundary without an outer one: {sorted(inner)}")
    return areas


def main():
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    areas, edited = [], 0
    for layer, kind in WANTED:
        path = f"{layer}/FeatureServer/0"
        edited = max(edited, asked(path, f="json")["editingInfo"]["dataLastEditDate"])
        found = asked(f"{path}/query", where=f"TYPE_CODE='{kind}'", outFields=FIELDS, outSR=4326,
                      geometryPrecision=5, f="geojson")
        areas += outlines(kind, found["features"])
    for area in areas:
        area[4] = [[lat, lon] for lon, lat in area[4]]
    day = datetime.datetime.fromtimestamp(edited / 1000, datetime.UTC)
    with open(sys.argv[1], "w") as out:
        json.dump({"effective": day.strftime("%Y/%m/%d"), "areas": areas}, out, separators=(",", ":"))


if __name__ == "__main__":
    main()
