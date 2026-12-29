"""The W3C CSV on the Web tests: columns with a datatype and facets, and the cells below them."""

import csv
import json
import re

from vectors import DATATYPES, Unreadable, check_applicable

ENTRY = re.compile(r"^:(\w+) a csvt:(Positive|Negative|Warning)ValidationTest;(.*?)(?=^:|\Z)", re.MULTILINE | re.DOTALL)
FACETS = {"minimum": "minInclusive", "maximum": "maxInclusive"}
FACETS |= {name: name for name in ("length", "minLength", "maxLength", "minInclusive", "maxInclusive", "minExclusive", "maxExclusive")}


def columns(directory, action):
    """The datatype of each column and the cells below it, if the test has a metadata file with one table."""
    path = directory / action
    if path.suffix != ".json":
        path = directory / f"{path.stem}-metadata.json"
    if not path.is_file():
        raise Unreadable("no metadata file with one table")
    try:
        table = json.loads(path.read_text("utf-8"))
    except json.JSONDecodeError:
        raise Unreadable("the metadata is broken on purpose") from None
    schema, address = table.get("tableSchema"), table.get("url")
    described = schema.get("columns") if isinstance(schema, dict) else None
    if not isinstance(address, str) or not (path.parent / address).is_file() or not isinstance(described, list):
        raise Unreadable("no metadata file with one table")
    if not all(isinstance(column, dict) for column in described):
        raise Unreadable("the metadata is broken on purpose")
    with open(path.parent / address, encoding="utf-8", newline="") as lines:
        rows = [*csv.reader(lines)][1:]
    given = [column.get("datatype") for column in described if not column.get("virtual")]
    return [(datatype, [row[at] for row in rows if at < len(row)]) for at, datatype in enumerate(given)]


def read(directory, reading):
    directory = directory / "tests"
    for name, sign, body in ENTRY.findall((directory / "manifest-validation.ttl").read_text("utf-8")):
        try:
            if sign == "Warning":
                raise Unreadable("a test of a warning")
            found = columns(directory, re.search(r"mf:action <([^>]+)>", body).group(1))
            typed = [(datatype if isinstance(datatype, dict) else {"base": datatype}, cells) for datatype, cells in found]
            usable = [(datatype, cells) for datatype, cells in typed if datatype.get("base") in DATATYPES and set(datatype) <= {"base", *FACETS}]
            if not usable or sign == "Negative" and (len(found) != 1 or len(found[0][1]) != 1):
                raise Unreadable("no column that a facet or the datatype alone decides")
            for at, (datatype, cells) in enumerate(usable):
                facets = [[FACETS[facet], str(value)] for facet, value in datatype.items() if facet in FACETS]
                definition = {"base": datatype["base"], "facets": facets} if facets else None
                if sign == "Negative" and not applies(datatype["base"], facets):
                    reading.definition(f"{name}[{at}]", definition, False)
                    continue
                for cell in cells:
                    if cell == "NULL":
                        reading.definition(f"{name}[{at}]", definition, sign == "Positive")
                    elif " " in cell and datatype["base"] == "NMTOKEN":
                        raise Unreadable("the cell is split at a separator")
                    else:
                        reading.literal(f"{name}[{at}]", datatype["base"], cell, sign == "Positive", definition=definition)
        except Unreadable as reason:
            reading.skip(name, reason)


def applies(datatype, facets):
    """Whether a restriction of the datatype can have the facets."""
    try:
        check_applicable(datatype, facets)
    except Unreadable:
        return False
    return True
