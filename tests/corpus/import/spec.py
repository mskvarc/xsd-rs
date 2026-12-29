"""The standards: every date, time and duration that they write, their numerals, and the comparisons in their examples.

The text of XSD 1.1 Part 2 and of Functions and Operators is read without its markup. A text with the form of a date, a time or
a duration is a literal of the datatype with that form, since both documents write such values as literals.
"""

import html
import re

from vectors import DATATYPES, Unreadable

PART_2, FUNCTIONS = "xmlschema11-2", "xpath-functions-20101214"
ZONE = r"(?:Z|[+-]\d\d:\d\d)?"
FORMS = {
    "dateTime": rf"-?\d{{4,}}-\d\d-\d\dT\d\d:\d\d:\d\d(?:\.\d+)?{ZONE}", "time": rf"\d\d:\d\d:\d\d(?:\.\d+)?{ZONE}", "date": rf"-?\d{{4,}}-\d\d-\d\d{ZONE}",
    "gYearMonth": rf"-?\d{{4,}}-\d\d{ZONE}", "gMonthDay": rf"--\d\d-\d\d{ZONE}", "gDay": rf"---\d\d{ZONE}", "gMonth": rf"--\d\d{ZONE}",
    "duration": r"-?P(?=[-\dT])(?:-?\d+(?:\.\d+)?[YMD])*(?:T(?:\d+(?:\.\d+)?[HMS])*)?",
}  # fmt: skip
LITERAL = re.compile(r"(?<![\w.:/+#-])(?:" + "|".join(f"(?P<{name}>{form})" for name, form in FORMS.items()) + r")(?![\w:/-]|\.\d|\+\d)")
# Functions and Operators writes these to say that they are not allowed.
REFUSED = ("P-1347M", "P1Y2MT", "P-134D")
CONSTRUCTOR = r'xs:(\w+)\(\s*"([^"]*)"\s*\)'
COMPARISON = re.compile(rf"op:(\w+-(equal|less-than|greater-than))\(\s*{CONSTRUCTOR},\s*{CONSTRUCTOR}\s*\)\s+returns\s+(true|false)")
KINDS = {"equal": "equal", "less-than": "less", "greater-than": "greater"}
NUMERALS = re.compile(r"\n\s*(\w+) has a\s+lexical representation [^\n]*?[Ff]or example: ([^\n]*?)\.(?=\s)")


def text_of(path):
    """The text of a document, with a line for each block and an ASCII minus sign."""
    source = re.sub(r"<(script|style)\b.*?</\1>|\s+", " ", path.read_text("utf-8"), flags=re.DOTALL)
    blocks = re.sub(r"</?(?:p|div|li|td|dt|dd|pre|h\d|tr)\b[^>]*>", "\n", source)
    return html.unescape(re.sub(r"<[^>]*>", "", blocks)).replace("\u2212", "-").replace("\xb7", "")


def read(directory, reading):
    for name in (PART_2, FUNCTIONS):
        text = text_of(directory / f"{name}.html")
        for at, match in enumerate(LITERAL.finditer(text), 1):
            reading.literal(f"{name} {match.lastgroup}[{at}]", match.lastgroup, match.group(), match.group() not in REFUSED)
    numerals(text_of(directory / f"{PART_2}.html"), reading)
    text = text_of(directory / f"{FUNCTIONS}.html")
    for at, (datatype, literal) in enumerate(re.findall(CONSTRUCTOR, text), 1):
        test = f"{FUNCTIONS} constructor[{at}]"
        if datatype in DATATYPES:
            reading.literal(test, datatype, literal)
        else:
            reading.skip(test, f"{datatype} is no built-in datatype")
    comparisons(text, reading)


def numerals(text, reading):
    """The examples behind the description of the lexical space of a numeric datatype."""
    for datatype, examples in NUMERALS.findall(text):
        for literal in re.split(r",\s*", examples):
            reading.literal(f"{PART_2} {datatype}", datatype, literal.strip().removeprefix("and "))


def comparisons(text, reading):
    """The operators compare a value without an offset in the implicit time zone, and XSD does without one."""
    for at, match in enumerate(COMPARISON.finditer(text), 1):
        function, operator, left, first, right, second, answer = match.groups()
        test = f"op:{function}[{at}]"
        pair = (left, first), (right, second)
        try:
            if len({bool(re.search(r"(Z|[+-]\d\d:\d\d)$", literal)) for _, literal in pair}) > 1:
                raise Unreadable("the result depends on the implicit time zone")
            if answer == "false" and operator != "equal":
                raise Unreadable("says that one value is not less or not greater, which leaves three relations")
            reading.relation(test, KINDS[operator] if answer == "true" else "unequal", *pair)
        except Unreadable as reason:
            reading.skip(test, reason)
