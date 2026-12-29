"""oxsdatatypes: the unit tests of its dates, durations, decimals and doubles."""

import re

import c_like
import oxsdatatypes_operations as operations
from oxsdatatypes_operations import BY_TYPE
from vectors import Unreadable

ORDER = {"<": "less", ">": "greater"}
VALUE = r'&?(\w+)::from_str\("([^"]*)"\)\?'


def read(directory, reading):
    for name in ("date_time.rs", "duration.rs", "decimal.rs", "double.rs"):
        source = (directory / name).read_text("utf-8")
        items = c_like.tokens(source)
        start = next(at for at, item in enumerate(items) if c_like.text(items[at : at + 2]) == "modtests")
        for at in range(start, len(items) - 1):
            test = f"{name}:{items[at].line}"
            text = c_like.text(items[at : at + 3])
            try:
                if text in ("assert!(", "assert_eq!(", "assert_ne!("):
                    assertion(reading, test, items[at].text, c_like.split(c_like.group(items, at + 2)[0]))
                elif text == "from_str(" + text[9:] and items[at + 2].kind == "string":
                    after = c_like.text(items[at + 4 : at + 6])
                    refused = after.startswith((".unwrap_err", ".is_err"))
                    if refused or after.startswith("?"):
                        reading.literal(test, BY_TYPE[items[at - 2].text.lower()], items[at + 2].text, not refused)
                elif text == ".unwrap_err(" and (statement := conversion(items, at)):
                    expression, outcome = operations.refused(statement)
                    reading.expression(f"{name}:{statement[0].line}", expression, **outcome)
                elif text.startswith("invalidin["):
                    for literal in c_like.split(c_like.group(items, at + 2)[0]):
                        reading.literal(f"{name}:{literal[0].line}", name.removesuffix(".rs"), c_like.string(literal), False)
            except Unreadable as reason:
                reading.skip(test, reason)
        reading.rest(name, source, r"^\s*assert(_eq|_ne)?!\(", [], items[start].line)


def conversion(items, end):
    """The statement that ends here, if it converts a number, or None."""
    start = max(at for at in range(end) if items[at].text in (";", "{", "}")) + 1
    return items[start:end] if c_like.text(items[start : start + 3]).endswith("::try_from") else None


def assertion(reading, test, macro, arguments):
    """Notes what an assertion says about literals, and the expression that it stands for."""
    is_read = check(reading, test, macro, arguments)
    try:
        expression, outcome = operations.operation(macro, arguments)
        reading.expression(test, expression, **outcome)
    except Unreadable:
        if not is_read:
            raise


def check(reading, test, macro, arguments):
    """Notes a relation of two literals or a canonical representation. The result is false for another assertion."""
    sides = [c_like.text(argument) for argument in arguments]
    if macro == "assert":
        ordered = re.fullmatch(f"{VALUE}([<>]){VALUE}", sides[0])
        none = re.fullmatch(rf"{VALUE}\.partial_cmp\({VALUE}\)\.is_none\(\)", sides[0])
        if ordered:
            left, a, sign, right, b = ordered.groups()
            reading.relation(test, ORDER[sign], (BY_TYPE[left.lower()], a), (BY_TYPE[right.lower()], b))
        elif none:
            left, a, right, b = none.groups()
            reading.relation(test, "incomparable", (BY_TYPE[left.lower()], a), (BY_TYPE[right.lower()], b))
        return bool(ordered or none)
    left, right = (re.fullmatch(VALUE, side) for side in sides[:2])
    written = re.fullmatch(VALUE + r"\.to_string\(\)", sides[0])
    if left and right:
        pair = [(BY_TYPE[side.group(1).lower()], side.group(2)) for side in (left, right)]
        reading.relation(test, "equal" if macro == "assert_eq" else "unequal", *pair)
    elif written and arguments[1][0].kind == "string":
        reading.literal(test, BY_TYPE[written.group(1).lower()], written.group(2), True, c_like.string(arguments[1]))
    else:
        return False
    return True
