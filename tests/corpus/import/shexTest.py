"""The ShEx tests: shapes with one property whose value has a datatype or facets, and nodes with one literal.

A test names a shape and a node. Where a schema has several shapes, or a file the data of several nodes, that decides.
"""

import json
import re

import patterns
from turtle import literals, without_comments
from vectors import DATATYPES, PRIMITIVE, XSD, Unreadable, check_applicable

FACETS = {
    "mininclusive": "minInclusive", "minexclusive": "minExclusive", "maxinclusive": "maxInclusive", "maxexclusive": "maxExclusive",
    "length": "length", "minlength": "minLength", "maxlength": "maxLength", "totaldigits": "totalDigits", "fractiondigits": "fractionDigits",
    "pattern": "pattern",
}  # fmt: skip


def constraint(path, name):
    """The constraint on the value of the shape with a name, which has one property."""
    if path is None or not path.exists():
        raise Unreadable("no schema in JSON")
    shapes = json.loads(path.read_text("utf-8")).get("shapes", [])
    if len(shapes) != 1:
        shapes = [shape for shape in shapes if shape.get("id") == name]
    if len(shapes) != 1:
        raise Unreadable("a schema without a shape, or a test that names none of its shapes")
    shape = shapes[0].get("shapeExpr", shapes[0])
    if "extends" in shape or shapes[0].get("abstract"):
        raise Unreadable("a shape that is made from others")
    expression = shape.get("expression")
    value = expression.get("valueExpr") if isinstance(expression, dict) else None
    if not isinstance(value, dict) or value.get("type") != "NodeConstraint":
        raise Unreadable("no schema with one property whose value has one constraint")
    if "values" in value:
        raise Unreadable("a list of values, which ShEx compares as terms")
    if value.get("nodeKind", "literal") != "literal":
        raise Unreadable("a constraint on a node that is no literal")
    if not value.keys() & {"datatype", *FACETS}:
        raise Unreadable("a constraint without a datatype and without a facet")
    if not value.get("datatype", XSD).startswith(XSD):
        raise Unreadable("a datatype that is not one of XSD")
    return value


def facet(base, name, limit):
    """A facet as a definition of XSD writes it."""
    if name == "pattern":
        return [name, patterns.whole(limit)]
    if PRIMITIVE.get(base) == "decimal" and "." in str(limit):
        raise Unreadable("the limit is no integer, and a facet of XSD has to be one")
    return [FACETS[name], str(limit)]


def data(text, node):
    """The literals of a file, or those of the node where it has several. Each triple of such a file has a line of its own."""
    found = list(literals(text))
    if len(found) > 1 and isinstance(node, str):
        found = list(literals("\n".join(re.findall(rf"^\s*<{re.escape(node)}>\s.*$", text, re.MULTILINE))))
        if not found:
            raise Unreadable("the data has several literals and none in a triple of the node that the test names")
    return found


def read(directory, reading):
    validation = directory / "validation"
    for entry in json.loads((validation / "manifest.jsonld").read_text("utf-8"))["@graph"][0]["entries"]:
        action, test = entry["action"], entry["name"]
        try:
            value = constraint((validation / action["schema"]).with_suffix(".json") if "schema" in action else None, action.get("shape"))
            found = data(without_comments((validation / action["data"]).read_bytes().decode("utf-8")), action.get("focus"))
            # A facet alone holds for a literal of any datatype.
            datatype = value["datatype"].removeprefix(XSD) if "datatype" in value else found[0][0] if found else None
            if len(found) != 1 or found[0][0] != datatype:
                raise Unreadable("the data does not hold one literal of the datatype")
            if "flags" in value:
                raise Unreadable("a pattern with flags")
            if datatype not in DATATYPES:
                raise Unreadable("a datatype that is not one of XSD")
            facets = [facet(datatype, name, limit) for name, limit in value.items() if name in FACETS]
            check_applicable(datatype, facets)
            definition = {"base": datatype, "facets": facets} if facets else None
            reading.literal(test, *found[0], entry["@type"] == "sht:ValidationTest", definition=definition)
        except Unreadable as reason:
            reading.skip(test, reason)
