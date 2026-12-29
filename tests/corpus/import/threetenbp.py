"""The ThreeTen backport: texts that its dates and times are written as and refuse, and dates in ascending order."""

import itertools
import re

import c_like
from vectors import Unreadable

CLASSES = {"TestLocalDate": "date", "TestLocalTime": "time", "TestOffsetTime": "time", "TestLocalDateTime": "dateTime", "TestOffsetDateTime": "dateTime"}
# A test that has to end with the refusal of its only text.
REFUSED = re.compile(r'expectedExceptions *= *\{?DateTimeParseException\.class\}?\)\s+public void \w+\(\) \{\s+\w+\.parse\("([^"]*)"\);')
REASONS = [
    (r"\(String\) *null|, *null\)", "an argument is missing"),
    (r'\.parse\("[^"]*", f\)', "a text in a format of its own"),
    (r"parse\([a-zA-Z]+\)|parsable\)", "in a function that is called with the texts of a table"),
    (r"^ *(assert|fail)", "about values that are made from numbers, and what Java does with them"),
]
NO_SECONDS = re.compile(r"(.*T)?\d\d:\d\d([+-]\d\d:\d\d|Z)?")


def read(directory, reading):
    for name, datatype in CLASSES.items():
        source = (directory / f"src/test/java/org/threeten/bp/{name}.java").read_text("utf-8")
        items = c_like.tokens(source)
        tables(items, name, datatype, reading)
        for refused in REFUSED.finditer(source):
            line = source.count("\n", 0, refused.start(1)) + 1
            note(reading, f"{name}.java:{line}", datatype, refused.group(1), False)
        if datatype == "date":
            ascending(items, name, reading)
        reading.rest(f"{name}.java", source, r"^\s*((assert\w+|fail)\(|(\w+ \w+ = )?\w+\.parse\()", REASONS)


def note(reading, test, datatype, literal, valid):
    # Java writes a year beyond 9999 with a plus sign, as ISO 8601 asks for when both sides agree on more digits.
    if valid and (literal.startswith("+") or NO_SECONDS.fullmatch(literal)):
        reading.skip(test, "a form of ISO 8601 that XSD does not have")
        return
    try:
        reading.literal(test, datatype, literal, valid)
    except Unreadable as reason:
        reading.skip(test, reason)


def tables(items, name, datatype, reading):
    """The data providers `sampleToString` and `sampleBadParse`, whose last or only column is the text."""
    for at, item in enumerate(items):
        if item.kind != "string" or item.text not in ("sampleToString", "sampleBadParse") or items[at - 2].text != "name":
            continue
        start = next(place for place in range(at, len(items)) if items[place].text == "{" and items[place + 1].text == "{")
        for row in c_like.split(c_like.group(items, start)[0]):
            cells = c_like.split(row[1:-1])
            note(reading, f"{name}.java:{row[0].line}", datatype, c_like.string(cells[-1]), item.text == "sampleToString")


def ascending(items, name, reading):
    """The dates that the test of the order lists from the first to the last."""
    _, arguments, line = next(c_like.calls(items, {"doTest_comparisons_LocalDate"}))
    dates = []
    for argument in arguments:
        year, month, day = (c_like.text(part) for part in c_like.split(c_like.group(argument, 3)[0]))
        number = {"Year.MIN_VALUE": -999_999_999, "Year.MAX_VALUE": 999_999_999}.get(year) or int(year)
        dates.append(f"{'-' if number < 0 else ''}{abs(number):04}-{int(month):02}-{int(day):02}")
    for place, (left, right) in enumerate(itertools.pairwise(dates), 1):
        reading.relation(f"{name}.java:{line}[{place}]", "less", ("date", left), ("date", right))
