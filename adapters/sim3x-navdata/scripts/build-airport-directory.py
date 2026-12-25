#!/usr/bin/env python3
"""Builds `airport_directory.bin` from the CSV archive of an FAA 28-day NASR subscription.

    build-airport-directory.py 26_Nov_2026_CSV.zip airport_directory.bin

The file: the letters `S3XADR01`, the length of an index as a little-endian u32, the index as
JSON, then one gzip member of JSON for each airport where the index says. An airport is
`{"name", "services", "facts": [[heading, text], ...]}`; a text may have several lines.

One more member, which the index calls `tables`, has the codes of the FAA as they stand:

* `places`: landing places as `[[identifiers], latitude, longitude, fuel, runways]`, a runway
  as `[surface, [end, right], [end, right]]` where `right` is Y, N or empty;
* `stations`: navaids as `[identifier, kind, latitude, longitude, altitude class, beacon
  class, city]`;
* `outlets`: radio sites of the en route centres and the flight service stations as
  `[facility, name, kind, latitude, longitude, frequencies, voice]`: a frequency as
  `[MHz, sector]`, the voice as `[identifier, MHz]` of the range a station answers on where it
  only listens on its own frequency, or null;
* `channels`: for the FAA's identifier of an airport, its radio channels as `[frequency, use,
  call sign, sector, hours, remark]`. A frequency that ends with R is only received there;
* `localizers`: for the same identifier its landing aids as `[runway end, identifier, system,
  category, MHz, magnetic course]`.

Every text is what the FAA publishes, put under a heading; nothing is worked out from it but
the height above the sea of a pattern. A service is listed only when a remark says that it is
there: that none is listed does not mean there is none.
"""

import collections
import csv
import gzip
import io
import json
import re
import struct
import sys
import zipfile

MAGIC = b"S3XADR01"

SURFACES = {
    "ASPH": "asphalt", "CONC": "concrete", "TURF": "turf", "GRASS": "grass", "DIRT": "dirt",
    "GRVL": "gravel", "GRAVEL": "gravel", "SAND": "sand", "WATER": "water", "TRTD": "treated",
    "PEM": "asphalt over concrete", "MATS": "mats", "SNOW": "snow", "ICE": "ice",
    "BRICK": "brick", "METAL": "metal", "ALUM": "aluminum", "STEEL": "steel", "WOOD": "wood",
    "ROOF": "rooftop", "CORAL": "coral",
}
LIGHTS = {"HIGH": "high intensity lights", "MED": "medium intensity lights",
          "LOW": "low intensity lights", "NSTD": "non-standard lights",
          "FLD": "flood lights", "PERI": "perimeter lights", "STRB": "strobe lights"}
SERVICES = {
    "AFRT": "air freight", "AGRI": "crop dusting", "AMB": "air ambulance", "AVNCS": "avionics",
    "BCHGR": "beaching gear", "CARGO": "cargo handling", "CHTR": "charter",
    "GLD": "glider service", "INSTR": "pilot instruction", "PAJA": "parachute jumping",
    "RNTL": "aircraft rental", "SALES": "aircraft sales", "SURV": "annual surveying",
    "TOW": "glider towing",
}

SELF_SERVE = re.compile(r"\bSELF[- ]?SERV")
COURTESY_CAR = re.compile(r"\b(COURTESY|CREW) (CARS?|VEHICLES?)\b")
RESTAURANT = re.compile(r"\bRESTAURANT (ON|AT) (THE )?(ARPT|AIRPORT|FLD|FIELD)\b|\bTRML RESTAURANT\b")
NOT_THERE = re.compile(r"\b(NO|NOT|UNAVBL|OTS|CLSD|CLOSED|DISCONTINUED|NONE)\b")
NOISE = re.compile(r"\bNOISE\b")
HAZARDS = re.compile(r"\bBIRDS?\b|\bDEER\b|\bWILDLIFE\b|\bOBSTN|\bTOWERS?\b|\bSTACKS?\b|\bPWR ?LINES?\b")


def table(archive, name):
    with archive.open(name) as raw:
        return list(csv.DictReader(io.TextIOWrapper(raw, encoding="latin-1", newline="")))


def by_site(rows):
    sites = collections.defaultdict(list)
    for row in rows:
        sites[row["SITE_NO"], row["SITE_TYPE_CODE"]].append(row)
    return sites


def sentence(text):
    return " ".join(text.split()).rstrip(" .") + "."


def hours(rows):
    said = []
    for row in rows:
        if row["MONTH"] in ("UNATNDD", ""):
            said.append("Unattended")
            continue
        if row["HOUR"] == "ALL" and row["DAY"] == "ALL" and row["MONTH"] == "ALL":
            said.append("24")
            continue
        words = [row["MONTH"], row["DAY"], row["HOUR"]]
        said.append(" ".join(word for word in words if word and word != "ALL") or "24")
    return "\n".join(dict.fromkeys(said))


def runway(row, ends, lit):
    surface = "-".join(SURFACES.get(part, part.lower()) for part in row["SURFACE_TYPE_CODE"].split("-"))
    said = f"{row['RWY_ID'].replace('/', '-')} {row['RWY_LEN']} x {row['RWY_WIDTH']}"
    if surface:
        said += f", {surface}"
        if row["COND"]:
            said += f" in {row['COND'].lower()} condition"
    if row["RWY_LGT_CODE"] in LIGHTS:
        said += f", {LIGHTS[row['RWY_LGT_CODE']]}{lit}"
    for end in ends:
        name = end["RWY_END_ID"]
        if end["RIGHT_HAND_TRAFFIC_PAT_FLAG"] == "Y":
            said += f", right traffic ry {name}"
        if end["DISPLACED_THR_LEN"] not in ("", "0"):
            said += f", threshold ry {name} displaced {end['DISPLACED_THR_LEN']} ft"
        if end["OBSTN_TYPE"]:
            said += f", {end['OBSTN_TYPE'].lower()} ry {name}"
            if end["OBSTN_HGT"] not in ("", "0"):
                said += f" {end['OBSTN_HGT']} ft high"
            if end["DIST_FROM_THR"] not in ("", "0"):
                said += f" {end['DIST_FROM_THR']} ft from runway"
    return said


def patterns(base, remarks):
    said = []
    if base["TPA"]:
        above = int(float(base["TPA"]))
        sea = round(float(base["ELEV"])) + above if base["ELEV"] else None
        said.append(f"{sea} MSL ({above} AGL)" if sea is not None else f"{above} AGL")
    said += [sentence(row["REMARK"]) for row in remarks if row["REF_COL_NAME"] == "TPA"]
    return "\n".join(said)


def services(remarks):
    there = []
    says = lambda words, rows: any(
        words.search(row["REMARK"].upper()) and not NOT_THERE.search(row["REMARK"].upper())
        for row in rows)
    if says(RESTAURANT, remarks):
        there.append("restaurant")
    if says(SELF_SERVE, [row for row in remarks if row["REF_COL_NAME"] == "FUEL_TYPE"]) or says(
            re.compile(SELF_SERVE.pattern + r".*\bFUEL\b"), remarks):
        there.append("self_serve_fuel")
    if says(COURTESY_CAR, remarks):
        there.append("courtesy_car")
    return there


def yes(base, flag, words):
    return [words] if base[flag].startswith("Y") else []


def entry(base, tower, attended, rows, ends, contacts, remarks):
    lit = {"SS-SR": " dusk-dawn"}.get(base["LGT_SKED"], "")
    runways = [runway(row, [end for end in ends if end["RWY_ID"] == row["RWY_ID"]], lit)
               for row in rows]
    offered = [SERVICES.get(code, code) for code in base["OTHER_SERVICES"].split(",") if code]
    offered += yes(base, "TRNS_STRG_TIE_FLAG", "tie-downs")
    offered += yes(base, "TRNS_STRG_HGR_FLAG", "hangars")
    for column, what in (("AIRFRAME_REPAIR_SER_CODE", "airframe"),
                         ("PWR_PLANT_REPAIR_SER", "engine")):
        if base[column] in ("MAJOR", "MINOR"):
            offered.append(f"{base[column].lower()} {what} repair")
    general = [row for row in remarks if row["REF_COL_NAME"] in ("GENERAL_REMARK", "SERVICE_TYPE_CODE")]
    noise = [row for row in general if NOISE.search(row["REMARK"].upper())]
    hazards = [row for row in general if row not in noise and HAZARDS.search(row["REMARK"].upper())]
    others = [row for row in general if row not in noise and row not in hazards]
    of_column = lambda name: [row for row in remarks if row["REF_COL_NAME"] == name]
    texts = lambda some: "\n".join(dict.fromkeys(sentence(row["REMARK"]) for row in some))
    phones = [f"Airport manager {row['PHONE_NO']}" for row in contacts
              if row["TITLE"] == "MANAGER" and row["PHONE_NO"]]
    phones += [f"Flight service {base['TOLL_FREE_NO']}"] if base["TOLL_FREE_NO"] else []
    fee = {"Y": "Yes", "N": "No"}.get(base["LNDG_FEE_FLAG"], "")
    fuel = ", ".join(base["FUEL_TYPES"].split(","))
    lines = lambda *some: "\n".join(text for text in some if text)
    facts = [
        ("Control Tower Hours", tower),
        ("Facility Hours", lines(hours(attended), texts(of_column("MONTH") + of_column("HOUR")))),
        ("Noise Abatement", texts(noise)),
        ("Obstructions", texts(hazards)),
        ("Pattern Altitudes", patterns(base, remarks)),
        ("Runways", "\n".join(runways)),
        ("Lighting", texts(of_column("LGT_SKED"))),
        ("Fuel", lines(fuel, texts(of_column("FUEL_TYPE")))),
        ("Services", ", ".join(offered)),
        ("Landing Fee", lines(fee, texts(of_column("LNDG_FEE_FLAG")))),
        ("Phone Numbers", "\n".join(phones)),
        ("Remarks", texts(others)),
    ]
    return {
        "name": base["ARPT_NAME"],
        "services": services(remarks),
        "facts": [[heading, text] for heading, text in facts if text],
    }


def civil(frequency):
    """The megahertz of a frequency civil aircraft have: `122.1R` is only received there."""
    number = re.fullmatch(r"(\d{3}(?:\.\d+)?)R?", frequency)
    mhz = float(number[1]) if number else 0.0
    return mhz if 118.0 <= mhz < 137.0 else None


def channels(rows):
    """What an airport's rows say, without the frequencies of the forces.

    A broadcast may be sent by a range, whose frequencies are lower."""
    heard = collections.defaultdict(list)
    for row in rows:
        number = re.fullmatch(r"(\d{3}(?:\.\d+)?)[RT]?", row["FREQ"])
        if not number or not 108.0 <= float(number[1]) < 137.0 or row["FACILITY_TYPE"] == "NAVAID":
            continue
        call = row["TOWER_OR_COMM_CALL"]
        if re.match(r"(APCH|DEP|FINAL|ARR|CLASS|TRSA)\b", row["FREQ_USE"]):
            call = row["PRIMARY_APPROACH_RADIO_CALL"] or call
        told = [row["FREQ"], row["FREQ_USE"], call, row["SECTORIZATION"], row["TOWER_HRS"],
                row["REMARK"]]
        if told not in heard[row["SERVICED_FACILITY"]]:
            heard[row["SERVICED_FACILITY"]].append(told)
    return heard


def localizers(rows):
    aids = collections.defaultdict(list)
    for row in rows:
        if not row["COMPONENT_STATUS"].startswith("OPERATIONAL") or not row["LOC_FREQ"]:
            continue
        course = float(row["APCH_BEAR"]) if row["APCH_BEAR"] else None
        aids[row["ARPT_ID"]].append([row["RWY_END_ID"], row["ILS_LOC_ID"], row["SYSTEM_TYPE_CODE"],
                                     row["CATEGORY"], float(row["LOC_FREQ"]), course])
    return aids


def places(bases, rows, ends, heard):
    for base in bases:
        site = base["SITE_NO"], base["SITE_TYPE_CODE"]
        told_of = is_listed(base) or base["FUEL_TYPES"] or base["ARPT_ID"] in heard
        if base["ARPT_STATUS"] != "O" or not told_of:
            continue
        sides = collections.defaultdict(list)
        for end in ends.get(site, []):
            sides[end["RWY_ID"]].append([end["RWY_END_ID"], end["RIGHT_HAND_TRAFFIC_PAT_FLAG"]])
        runways = [[row["SURFACE_TYPE_CODE"], *sides[row["RWY_ID"]]]
                   for row in rows.get(site, []) if len(sides[row["RWY_ID"]]) == 2]
        idents = [ident for ident in (base["ICAO_ID"], base["ARPT_ID"]) if ident]
        yield [idents, float(base["LAT_DECIMAL"]), float(base["LONG_DECIMAL"]),
               base["FUEL_TYPES"], runways]


def outlets(archive, navaids):
    """The sites, and the range each answers on: one that carries the voice of a station.

    A frequency's own row has the place of the airport it serves, so the place of the antenna
    is taken from the tables of the sites themselves."""
    heard = collections.defaultdict(list)
    for row in table(archive, "FRQ.csv"):
        heard[row["FACILITY"], row["FACILITY_TYPE"]].append(row)
    ranges = {(row["NAV_ID"], row["NAV_TYPE"]): row for row in navaids}
    sites = []
    for row in table(archive, "COM.csv"):
        ident = row["COMM_LOC_ID"] or row["COMM_OUTLET_NAME"]
        name, voice = row["COMM_OUTLET_NAME"], ranges.get((row["NAV_ID"], row["NAV_TYPE"]))
        sites.append((row, ident, row["COMM_TYPE"], row["FACILITY_ID"], name, voice))
    for row in table(archive, "FSS_BASE.csv"):
        sites.append((row, row["FSS_ID"], "FSS", row["FSS_ID"], row["NAME"], None))
    for site, ident, kind, facility, name, voice in sites:
        # Two centres may work from one site, each on frequencies of its own.
        rows = [row for row in heard[ident, kind] if civil(row["FREQ"])
                and row["ARTCC_OR_FSS_ID"] in ("", facility)]
        if not rows or not site["LAT_DECIMAL"]:
            continue
        channels = dict.fromkeys((civil(row["FREQ"]), row["SECTORIZATION"]) for row in rows)
        answers = None
        if (voice and voice["VOICE_CALL"].endswith(" RADIO")
                and all(row["FREQ"].endswith("R") for row in rows)):
            answers = [voice["NAV_ID"], float(voice["FREQ"])]
        yield [facility, name, "ARTCC" if kind == "RCAG" else "FSS", float(site["LAT_DECIMAL"]),
               float(site["LONG_DECIMAL"]), [list(channel) for channel in channels], answers]


def tables(archive, bases, rows, ends):
    navaids = [row for row in table(archive, "NAV_BASE.csv") if row["LAT_DECIMAL"]]
    stations = [[row["NAV_ID"], row["NAV_TYPE"], float(row["LAT_DECIMAL"]),
                 float(row["LONG_DECIMAL"]), row["ALT_CODE"], row["NDB_CLASS_CODE"], row["CITY"]]
                for row in navaids]
    heard = channels(table(archive, "FRQ.csv"))
    return {"places": list(places(bases, rows, ends, heard)), "stations": stations,
            "outlets": list(outlets(archive, navaids)), "channels": heard,
            "localizers": localizers(table(archive, "ILS_BASE.csv"))}


def packed(value):
    text = json.dumps(value, separators=(",", ":"))
    return gzip.compress(text.encode(), 9, mtime=0)


def is_listed(base):
    """Airports open to the public, and those of the forces."""
    in_use = base["ARPT_STATUS"] == "O"
    forces = base["OWNERSHIP_TYPE_CODE"] in ("MA", "MN", "MR", "CG")
    return in_use and (base["FACILITY_USE_CODE"] == "PU" or forces)


def main():
    if len(sys.argv) != 3:
        sys.exit(__doc__)
    with zipfile.ZipFile(sys.argv[1]) as archive:
        bases = table(archive, "APT_BASE.csv")
        towers = by_site(row for row in table(archive, "ATC_BASE.csv") if row["TWR_HRS"])
        others = [by_site(table(archive, name)) for name in
                  ("APT_ATT.csv", "APT_RWY.csv", "APT_RWY_END.csv", "APT_CON.csv", "APT_RMK.csv")]
        codes = packed(tables(archive, bases, others[1], others[2]))
    records, body = [], bytearray(codes)
    for base in bases:
        if not is_listed(base):
            continue
        site = base["SITE_NO"], base["SITE_TYPE_CODE"]
        tower = towers[site][0]["TWR_HRS"] if site in towers else ""
        whole = entry(base, tower, *(rows.get(site, []) for rows in others))
        member = packed(whole)
        ident = base["ICAO_ID"] or base["ARPT_ID"]
        records.append([ident, len(body), len(member)])
        body += member
    effective = bases[0]["EFF_DATE"]
    index = {"effective": effective, "airports": records, "tables": [0, len(codes)]}
    index = json.dumps(index, separators=(",", ":")).encode()
    with open(sys.argv[2], "wb") as out:
        out.write(MAGIC + struct.pack("<I", len(index)) + index + body)


if __name__ == "__main__":
    main()
