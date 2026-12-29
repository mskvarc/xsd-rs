"""Eclipse RDF4J: `XMLDatatypeUtilTest.java`, lists of valid and invalid literals, a few normal forms and comparisons."""

import c_like
from vectors import DATATYPES, Unreadable

ORDER = {"==": "equal", ">": "greater", "<": "less"}
BY_CONSTANT = {name.upper(): name for name in DATATYPES}


def read(directory, reading):
    source = (directory / "XMLDatatypeUtilTest.java").read_text("utf-8")
    items = c_like.tokens(source)
    lists = {}
    for at, item in enumerate(items[:-2]):
        if item.kind == "name" and c_like.text(items[at + 1 : at + 3]) == "={":
            lists[item.text] = c_like.split(c_like.group(items, at + 2)[0])
    for call, arguments, line in c_like.calls(items, {"testValidation", "assertEquals"}):
        if call == "testValidation" and arguments[0][0].text in lists:
            for literal in lists[arguments[0][0].text]:
                note(reading, literal[0].line, arguments[1], literal, arguments[2][0].text == "true")
        elif call == "assertEquals" and c_like.text(arguments[1]).startswith("XMLDatatypeUtil.normalize("):
            literal, datatype = c_like.split(c_like.group(arguments[1], 3)[0])
            note(reading, line, datatype, literal, True, c_like.string(arguments[0]))
    comparisons(items, reading)
    reasons = [(r"values|result|fail", "in the function that goes through the lists"), (r"toString\(d\)", "about a number of Java")]
    reading.rest("XMLDatatypeUtilTest.java", source, r"^\s*(assert\w+|fail)\(", reasons)


def comparisons(items, reading):
    """Numbers that `compare` gives, and the assertion that each one is zero, or above or below it."""
    numbers = {}
    for at, item in enumerate(items[:-2]):
        if c_like.text(items[at : at + 4]) == "=XMLDatatypeUtil.compare":
            numbers[items[at - 1].text] = c_like.split(c_like.group(items, at + 4)[0])
        elif item.text == "assertTrue" and items[at + 4].text in numbers:
            left, right, datatype = numbers[items[at + 4].text]
            pair = [(BY_CONSTANT[datatype[-1].text], c_like.string(side)) for side in (left, right)]
            reading.relation(f"XMLDatatypeUtilTest.java:{item.line}", ORDER[items[at + 5].text], *pair)


def note(reading, line, constant, literal, valid, canonical=None):
    test = f"XMLDatatypeUtilTest.java:{line}"
    try:
        reading.literal(test, BY_CONSTANT[constant[-1].text], c_like.string(literal), valid, canonical)
    except Unreadable as reason:
        reading.skip(test, reason)
