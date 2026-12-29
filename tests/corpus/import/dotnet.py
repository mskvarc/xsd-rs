"""The tests of `XmlConvert` in the .NET runtime: numbers, durations, the end of a day and names."""

import re

import c_like
from vectors import Unreadable

# `XmlConvert` trims a text before it reads it.
NORMALIZES = True
DATATYPES = {
    "bool": "boolean", "byte": "unsignedByte", "sbyte": "byte", "decimal": "decimal", "double": "double", "single": "float", "float": "float",
    "Int16": "short", "Int32": "int", "Int64": "long", "short": "short", "int": "int", "long": "long",
    "uint16": "unsignedShort", "uint32": "unsignedInt", "uint64": "unsignedLong", "ushort": "unsignedShort", "ulong": "unsignedLong",
    "timespan": "duration",
}  # fmt: skip
DATE_TIME = re.compile(r"-?\d{4,}-\d\d-\d\dT.*")


def read(directory, reading):
    marker = r"^\s*(return Test(Inv|V)alid|CError\.Compare|Assert\.\w+(<\w+>)?|\[InlineData)\("
    reasons = [
        (r"return Test", "the call that goes through a table, whose texts are rows of their own"),
        (r"Assert\.|expName|bException", "in a function that is called with the rows of a table"),
        (r"CError", "a value of .NET, or a text that is no literal of one datatype"),
    ]
    for file, parse in (("ToTypeTests.cs", conversions), ("XmlConvertEndOfDayTests.cs", end_of_day), ("VerifyNameTests1.cs", names)):
        source = (directory / file).read_text("utf-8-sig")
        parse(c_like.tokens(source), reading)
        reading.rest(file, source, marker, reasons)


def note(reading, test, datatype, literal, valid):
    try:
        reading.literal(test, datatype, literal, valid)
    except Unreadable as reason:
        reading.skip(test, reason)


def conversions(items, reading):
    """Arrays of texts that are given to a conversion, and the texts that values are written as."""
    array = []
    for at, item in enumerate(items[:-3]):
        shape = c_like.text(items[at : at + 3])
        if shape in ("array={", "array0={"):
            array = c_like.split(c_like.group(items, at + 2)[0])
        elif shape in ("TestValid(array0", "TestInvalid(array,"):
            arguments = c_like.split(c_like.group(items, at + 1)[0])
            type_name = next((c_like.string(argument) for argument in arguments if argument[0].kind == "string"), "datetimeOffset")
            for text in array:
                test, literal = f"ToTypeTests.cs:{text[0].line}", c_like.string(text)
                if type_name in DATATYPES:
                    note(reading, test, DATATYPES[type_name], literal, item.text == "TestValid")
                elif type_name.startswith("date") and literal and DATE_TIME.fullmatch(literal):
                    note(reading, test, "dateTime", literal, item.text == "TestValid")
                else:
                    reading.skip(test, f"{type_name} is no single datatype of XSD")
    for _, arguments, line in c_like.calls(items, {"Compare"}):
        written, label = c_like.string(arguments[1]) if len(arguments) > 1 else None, c_like.string(arguments[-1])
        if c_like.text(arguments[0]).startswith("XmlConvert.ToString(") and written and label:
            test, name = f"ToTypeTests.cs:{line}", label.split()[0]
            if name in DATATYPES:
                note(reading, test, DATATYPES[name], written, True)
            else:
                reading.skip(test, f"{label} is no single datatype of XSD")


def end_of_day(items, reading):
    """`InlineData` attributes, whose first argument is the literal, before a method that is named after the answer."""
    waiting = []
    for at, item in enumerate(items[:-1]):
        if item.text == "InlineData":
            waiting.append((item.line, c_like.split(c_like.group(items, at + 1)[0])[0]))
        elif item.text == "void":
            for line, literal in waiting:
                test, name = f"XmlConvertEndOfDayTests.cs:{line}", items[at + 1].text
                if literal[0].text[:1].isdigit():
                    note(reading, test, "dateTime" if "T" in literal[0].text else "time", literal[0].text, not name.endswith("_Invalid"))
                else:
                    reading.skip(test, "the argument is a time zone")
            waiting = []


def names(items, reading):
    """Two fixed names. The other cases are loops over all characters against a copy of the character classes."""
    methods = {"VerifyNMTOKEN": "NMTOKEN", "VerifyName": "Name", "VerifyNCName": "NCName"}
    for at, item in enumerate(items):
        if item.text == "actName" and items[at + 1].text == "=":
            literal = items[at + 2]
            if literal.kind == "string" and literal.text.startswith((":", "_")):
                for datatype in methods.values():
                    note(reading, f"VerifyNameTests1.cs:{literal.line} {datatype}", datatype, literal.text, datatype != "NCName")
            else:
                reading.skip(f"VerifyNameTests1.cs:{literal.line}", "a loop over all characters, which the character ranges of the standard cover")
