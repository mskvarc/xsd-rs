"""Xerces-J: canonical forms of dates, and texts that its calendar type accepts and refuses as a `gMonth`."""

import re

import c_like
from vectors import Unreadable

MARKER = r"^\s*(assert\w+|fail)\("


def read(directory, reading):
    tests = directory / "tests/org/apache/xerces"
    source = (tests / "impl/dv/xs/DateDVTest.java").read_text("utf-8")
    items = c_like.tokens(source)
    for _, arguments, line in c_like.calls(items, {"assertCanonicalValue"}):
        canonical, literal = (c_like.string(argument) for argument in arguments)
        if literal is not None:
            # The last call is there to see the refusal of its literal.
            refused = not re.match(r"[\d-]", canonical)
            reading.literal(f"DateDVTest.java:{line}", "date", literal, not refused, None if refused else canonical)
    reading.rest("DateDVTest.java", source, MARKER, [(r"", "in a function that is called with a literal")])
    source = (tests / "jaxp/datatype/XMLGregorianCalendarTest.java").read_text("utf-8")
    items = c_like.tokens(source)
    for _, arguments, line in c_like.calls(items, {"assertMonthFormat"}):
        literal, written = (c_like.string(argument) for argument in arguments)
        if literal is not None:
            reading.relation(f"XMLGregorianCalendarTest.java:{line}", "identical", ("gMonth", literal), ("gMonth", written))
    for call, arguments, line in c_like.calls(items, {"newXMLGregorianCalendar", "assertEqualHashes"}):
        test = f"XMLGregorianCalendarTest.java:{line}"
        literal = c_like.string(arguments[0])
        try:
            if literal is None or call == "assertEqualHashes":
                raise Unreadable("no fixed text, or a comparison of hashes alone")
            reading.literal(test, "gMonthDay" if literal.startswith("--07-") else "gMonth" if literal.startswith("--") else "dateTime", literal)
        except Unreadable as reason:
            reading.skip(test, reason)
    at = next(at for at, item in enumerate(items) if c_like.text(items[at : at + 3]) == "invalid:new")
    for literal in c_like.split(c_like.group(items, next(place for place in range(at, len(items)) if items[place].text == "{"))[0]):
        reading.literal(f"XMLGregorianCalendarTest.java:{literal[0].line}", "gMonth", c_like.string(literal), False)
    reasons = [
        (r"hash", "asks for the hash of a value"),
        (r"input|fail", "in a function that is called with a literal"),
        (r"calendar\.", "asks for a part of a value"),
        (r"first, second", "compares objects of Java"),
    ]
    reading.rest("XMLGregorianCalendarTest.java", source, MARKER, reasons)
