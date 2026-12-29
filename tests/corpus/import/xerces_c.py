"""Xerces-C: `XSValueTest.cpp`, one function for each datatype that validates, reads and canonicalizes literals."""

import c_like
from vectors import Unreadable, normalized

# Xerces processes the whitespace of a text before it validates it, except for the datatypes that are about whitespace.
RAW = ("normalizedString", "token")
CALLS = {"VALIDATE_TEST": 2, "ACTVALUE_TEST": 3, "CANREP_TEST": 3}


def functions(items):
    """The name, the parameters and the body of each function."""
    for at, item in enumerate(items):
        if item.text == "void" and items[at + 1].text.startswith("test_dt_"):
            parameters, brace = c_like.group(items, at + 2)
            yield items[at + 1].text, parameters, c_like.group(items, brace)[0]


def constants(body):
    """The strings of a function by name, and the datatype it sets."""
    strings, datatype = {}, None
    for at, item in enumerate(body[:-6]):
        shape = c_like.text(body[at + 1 : at + 4])
        if shape == "[]=" and body[at + 4].kind == "string":
            strings[item.text] = body[at + 4].text
        elif item.text == "dt" and body[at + 1].text == "=":
            datatype = body[at + 4].text
    return strings, datatype


def read(directory, reading):
    items = c_like.tokens((directory / "XSValueTest.cpp").read_text("latin-1"))
    for function, parameters, body in functions(items):
        strings, own = constants(body)
        given = [c_like.text(arguments[0]) for _, arguments, _ in c_like.calls(items, {function}) if arguments]
        for name in [own] if not parameters else given:
            if name.endswith("DataTypedt"):
                continue
            datatype = name.removeprefix("XSValue::").removeprefix("dt_")
            for call, arguments, line in c_like.calls(body, CALLS):
                test = f"XSValueTest.cpp:{line} {datatype}"
                literal, answer = strings.get(c_like.text(arguments[0])), c_like.text(arguments[CALLS[call]])
                if literal is not None and datatype not in RAW:
                    literal = normalized(datatype, literal)
                try:
                    if call == "VALIDATE_TEST" and datatype == "NOTATION" and answer.endswith("_FALSE"):
                        # Xerces wants an address before the colon. The standard asks which notations are declared.
                        raise Unreadable("a name of a notation, and the test does not say which ones are declared")
                    if call == "VALIDATE_TEST" or answer.endswith("_TRUE"):
                        canonical = strings.get(c_like.text(arguments[4])) if call == "CANREP_TEST" else None
                        reading.literal(test, datatype, literal, answer.endswith("_TRUE"), canonical)
                    else:
                        reading.skip(test, "without a value or a canonical form, which does not say that the literal is invalid")
                except Unreadable as reason:
                    reading.skip(test, reason)
