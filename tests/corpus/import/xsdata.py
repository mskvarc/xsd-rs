"""xsdata: tests of its dates, times, durations and periods, and of the conversion of numbers."""

import re

from python_tests import Walker
from vectors import normalized

CLASSES = {"XmlDate.from_string": "date", "XmlDateTime.from_string": "dateTime", "XmlTime.from_string": "time", "XmlDuration": "duration"}


def period(literal):
    """`XmlPeriod` reads five datatypes. The hyphens at the start and the length tell which one a text has to be."""
    text = literal.strip()
    if text.startswith("---"):
        return "gDay"
    if text.startswith("--"):
        return "gMonthDay" if re.match(r"--\d\d-\d\d(?!:)", text) else "gMonth"
    return "gYearMonth" if "-" in text[1:7].split("+")[0].split(":")[0] and ":" not in text[:8] else "gYear"


class XsdataWalker(Walker):
    silent = (
        (r"replace\(", "about a changed copy of a value"),
        (r"(from|to)_(datetime|date|time)\(|asdict|\bobj_b\b", "about the conversion from a class of Python and to one"),
        (r"\b(expected|actual)\b|str\(obj\)", "asks for the parts of a value, or for a text that is no canonical representation"),
        (r"\b(duration|period|obj)\.\w+|\b[ab]\.duration", "asks for a part of a value"),
        (r"assert(Less|Greater)Equal\(", "says that one value is not greater than another one, which leaves two relations"),
        (r"\(a, (True|c)\)|\(1, c\)|\(\w, \w\)", "about a value that is made from numbers, or about one of Python"),
    )

    def read(self, node, names, function=None, arguments=None):
        value = super().read(node, names, function, arguments)
        if value and value.datatype == "gYear":
            datatype = period(value.literal)
            return value._replace(datatype=datatype, literal=normalized(datatype, value.literal))
        return value


def read(directory, reading):
    def datatype_of(path):
        return "gYear" if path == "XmlPeriod" else CLASSES.get(path)

    # The classes strip the whitespace around a text.
    XsdataWalker(directory / "tests/models/test_datatype.py", reading, datatype_of, prepare=normalized).run()
