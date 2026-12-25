#!/usr/bin/env python3
"""Fetches the FAA's terminal procedure charts of some airports into one pack.

    fetch-terminal-charts.py CYCLE dtpp_plates.bin KDOV KILG 33N ...

CYCLE is the AIRAC cycle, such as 2613. The pack is what build-terminal-charts.py reads: its
description is there. The FAA prints the takeoff and alternate minimums of a whole region in
one book; the pack gets the pages of the book that name the airport.

Needs pdftotext and pdfseparate.
"""

import concurrent.futures
import hashlib
import json
import struct
import subprocess
import sys
import tempfile
import urllib.error
import urllib.request
import xml.etree.ElementTree as tree
from pathlib import Path

SOURCE = "https://aeronav.faa.gov/d-tpp"
CODES = {"APD", "MIN", "DP", "ODP", "STR", "IAP"}
# What the books call the minimums that stand among those for the takeoff.
AMONG_OTHERS = "DIVERSE VECTOR AREA"


def fetched(url):
    with urllib.request.urlopen(url, timeout=120) as answer:
        return answer.read()


def file_of(cycle, name):
    """The file, or nothing when the FAA lists it and does not have it."""
    try:
        return fetched(f"{SOURCE}/{cycle}/{name}")
    except urllib.error.HTTPError as answer:
        if answer.code != 404:
            raise
        print("not there:", name)
        return None


def charts(listed, wanted):
    for airport in tree.fromstring(listed).iter("airport_name"):
        faa, icao = airport.get("apt_ident"), airport.get("icao_ident")
        if not wanted & {faa, icao}:
            continue
        for record in airport.iter("record"):
            code, name = record.findtext("chart_code"), record.findtext("pdf_name")
            if code in CODES:
                yield {
                    "airport_ident": icao or faa,
                    "faa_ident": faa,
                    "icao_ident": icao,
                    "chart_code": code,
                    "chart_name": record.findtext("chart_name"),
                    "pdf_name": name,
                }


def opened(folder, name, book):
    """The pages of a book, each with its text."""
    path = folder / name
    path.write_bytes(book)
    text = subprocess.run(["pdftotext", str(path), "-"], capture_output=True, check=True).stdout
    subprocess.run(["pdfseparate", str(path), f"{path}-%d"], capture_output=True, check=True)
    texts = text.decode("utf-8", "replace").split("\f")[:-1]
    return [(text, Path(f"{path}-{at}").read_bytes()) for at, text in enumerate(texts, 1)]


def of_airport(chart, book):
    """`chart` once for every page of `book` that names its airport, and those pages."""
    # Civil fields go by the FAA's identifier, military ones by the other.
    named = [f"({chart[key]})" for key in ("faa_ident", "icao_ident") if chart[key]]
    whole = chart["chart_name"]
    found = 0
    for at, (text, page) in enumerate(book, 1):
        there = any(name in text for name in named)
        if not there or (whole == AMONG_OTHERS and AMONG_OTHERS not in text):
            continue
        name = f"{whole}, CONT.{found}" if found else whole
        found += 1
        yield chart | {"chart_name": name, "pdf_name": f"{at}-{chart['pdf_name']}"}, page
    if not found:
        print("not in its book:", chart["airport_ident"], whole)


def single_pages(index, files):
    """Every chart with its page."""
    with tempfile.TemporaryDirectory() as folder:
        names = {chart["pdf_name"] for chart in index if chart["chart_code"] == "MIN"}
        books = {name: opened(Path(folder), name, files[name])
                 for name in sorted(names) if files[name]}
    for chart in index:
        name = chart["pdf_name"]
        if name in books:
            yield from of_airport(chart, books[name])
        elif files[name]:
            yield chart, files[name]


def main():
    cycle, target, wanted = sys.argv[1], Path(sys.argv[2]), set(sys.argv[3:])
    listed = fetched(f"{SOURCE}/{cycle}/xml_data/d-TPP_Metafile.xml")
    index = list(charts(listed, wanted))
    without = wanted - {name for chart in index for name in (chart["faa_ident"], chart["icao_ident"])}
    if without:
        print("no charts:", *sorted(without))
    names = sorted({chart["pdf_name"] for chart in index})
    with concurrent.futures.ThreadPoolExecutor(4) as pool:
        files = dict(zip(names, pool.map(lambda name: file_of(cycle, name), names)))
    placed, places, body = [], {}, bytearray()
    for chart, page in single_pages(index, files):
        name = chart["pdf_name"]
        if name not in places:
            places[name] = {
                "rel_offset": len(body),
                "length": len(page),
                "sha256_hex": hashlib.sha256(page).hexdigest(),
            }
            body += page
        placed.append(chart | places[name])
    head = json.dumps(placed).encode()
    target.write_bytes(b"FBDTPP01" + struct.pack("<I", len(head)) + head + body)
    print(f"{len(placed)} charts, {len(body)} bytes")


if __name__ == "__main__":
    main()
