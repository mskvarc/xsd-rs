"""The W3C SHACL tests: shapes with a datatype, a range, a length or a pattern, and the literals that violate them."""

import re

import patterns
from turtle import literals
from vectors import PRIMITIVE, Unreadable, check_applicable

FACETS = ["minInclusive", "minExclusive", "maxInclusive", "maxExclusive", "minLength", "maxLength", "pattern"]
RESULT = re.compile(r"sh:result\s*\[(.*?)\]", re.DOTALL)
GRAPH = r"sht:{0}Graph\s+<([^>]*)>"


def values(name, text):
    """The literals of a property with one value in each statement."""
    found = re.findall(rf"(?<!sh:path )\b{name}\s+((?:\"[^\"]*\"|[^;\]\"])*?)\s*(?:[;\]\n]|\.\n)", text)
    return [literal for value in found for literal in literals(value)]


def graph(path, text, name):
    """The text of the data or of the shapes of a test, which can stand in a file of their own."""
    file = re.search(GRAPH.format(name), text).group(1)
    return (path.parent / file).read_text("utf-8") if file else text[: text.index("mf:Manifest")]


def shape(path, text):
    """The datatypes and the facets of the only shape, and the literals that it is about."""
    shapes, data = graph(path, text, "shapes"), graph(path, text, "data")
    properties = re.findall(r"sh:path (ex:\w+)", shapes)
    if not properties:
        return [(shapes, values("sh:targetNode", shapes))]
    parts = re.split(r"\n\.\n", shapes) if len(properties) > 1 else [shapes]
    return [(part, values(name, data)) for part in parts for name in re.findall(r"sh:path (ex:\w+)", part)]


def read(directory, reading):
    for suite in ("data-shapes-test-suite", "shacl12-test-suite"):
        for path in sorted((directory / suite / "tests/core").glob("*/*.ttl")):
            text, name = path.read_text("utf-8"), f"{suite}/{path.parent.name}/{path.stem}"
            if "sht:Validate" not in text:
                continue
            if not path.name.startswith(("datatype-", *(f"{facet}-" for facet in FACETS))):
                reading.skip(name, "a test of another constraint than a datatype or a facet")
                continue
            violations = [value for result in RESULT.findall(text) for value in values("sh:value", result)]
            found = [(part, target) for part, targets in shape(path, text) for target in targets]
            if not found:
                reading.skip(name, "a shape whose nodes are no literals of a datatype")
            for at, (part, target) in enumerate(found, 1):
                try:
                    literal(reading, f"{name}[{at}]", part, target, target not in violations)
                except Unreadable as reason:
                    reading.skip(f"{name}[{at}]", reason)


def literal(reading, test, part, target, valid):
    datatypes = re.findall(r"sh:datatype ([^;]+?) *[;.\n]", part)
    limits = [(facet, *limit) for facet in FACETS for limit in values(f"sh:{facet}", part)]
    if len(datatypes) > 1 or datatypes and not re.fullmatch(r"xsd:\w+", datatypes[0]):
        raise Unreadable("a datatype that is not one of XSD, or a list of several")
    if datatypes and datatypes != [f"xsd:{target[0]}"]:
        raise Unreadable("the literal has another datatype than the shape")
    if "sh:flags" in part:
        raise Unreadable("a pattern with flags")
    facets = []
    for facet, limited, limit in limits:
        if facet == "pattern":
            facets.append([facet, patterns.whole(limit)])
        elif facet.endswith("Length") or PRIMITIVE.get(limited, limited) == PRIMITIVE.get(target[0], target[0]):
            facets.append([facet, limit])
        else:
            raise Unreadable("the literal and the limit have different datatypes, which SPARQL compares after a conversion")
    if not facets and not datatypes:
        raise Unreadable("a shape without a datatype and without a facet")
    check_applicable(target[0], facets)
    if any(name.endswith("clusive") for name, _ in facets) and target[0] == "integer" and any("." in limit for _, limit in facets):
        raise Unreadable("the limit is no integer, and a facet of XSD has to be one")
    reading.literal(test, *target, valid, definition={"base": target[0], "facets": facets} if facets else None)
