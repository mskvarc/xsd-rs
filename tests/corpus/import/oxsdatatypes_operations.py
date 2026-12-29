"""oxsdatatypes: the assertions on operations, each written as the expression of XPath that means the same.

The methods of the crate stand for the operators and functions of XPath, whose sections its documentation names. A method
returns `None` for an error, and also for a result that its types of a fixed size cannot hold.
"""

import re
import struct
import typing
from decimal import Decimal, localcontext

import c_like
import xpath_text
from vectors import DATATYPES, Unreadable

BY_TYPE = {name.lower(): name for name in DATATYPES}
CONSTANTS = {
    ("decimal", "MAX"): "170141183460469231731.687303715884105727", ("decimal", "MIN"): "-170141183460469231731.687303715884105728",
    ("decimal", "STEP"): "0.000000000000000001", ("decimal", "default"): "0", ("double", "NAN"): "NaN", ("double", "INFINITY"): "INF",
    ("double", "NEG_INFINITY"): "-INF", ("double", "MAX"): "1.7976931348623157E308", ("double", "MIN"): "-1.7976931348623157E308",
}  # fmt: skip
# The constants of Rust that are an argument.
NUMBERS = {
    "f32::NAN": "NaN", "f32::INFINITY": "INF", "f32::NEG_INFINITY": "-INF", "f64::NAN": "NaN", "f64::INFINITY": "INF", "f64::NEG_INFINITY": "-INF",
    "i64::MIN": "-9223372036854775808", "i64::MAX": "9223372036854775807", "true": "true", "false": "false",
}  # fmt: skip
OPERATORS = {
    "checked_add": "+", "checked_sub": "-", "checked_mul": "*", "checked_div": "div", "checked_rem": "mod", "checked_add_duration": "+",
    "checked_sub_duration": "-", "checked_sub_year_month_duration": "-",
}  # fmt: skip
ROUNDED = {"checked_round": "fn:round", "round": "fn:round", "checked_ceil": "fn:ceiling", "checked_floor": "fn:floor", "abs": "fn:abs"}
PARTS = {"year": "year", "month": "month", "day": "day", "hour": "hours", "minute": "minutes", "second": "seconds", "timezone": "timezone"}
DURATION_PARTS = ("years", "months", "days", "hours", "minutes", "seconds")
WITH_PARTS = {"dateTime": PARTS.keys(), "date": ("year", "month", "day", "timezone"), "time": ("hour", "minute", "second", "timezone")}
# The datatypes whose values XPath puts in an order.
ORDERED = ("decimal", "float", "double", "dateTime", "date", "time", "yearMonthDuration", "dayTimeDuration")
ORDER = {"<": "lt", ">": "gt"}


class Term(typing.NamedTuple):
    """A value as an expression, with its literal if the test shows one or if it is a sum or a product of decimals."""

    datatype: str
    expression: str
    literal: str | None = None

    def is_read(self):
        """Whether the value is read from a literal and nothing is done with it."""
        return re.fullmatch(r'xs:\w+\("(?:[^"]|"")*"\)', self.expression) is not None


def term(datatype, literal):
    return Term(datatype, xpath_text.call(datatype, literal), literal)


class Reader:
    """Reads an expression of Rust from its tokens."""

    def __init__(self, items):
        self.items, self.at = items, 0

    def text(self, ahead=0):
        return self.items[self.at + ahead].text if self.at + ahead < len(self.items) else ""

    def take(self, *texts):
        if self.text() in texts and self.items[self.at].kind != "string":
            self.at += 1
            return True
        return False

    def group(self):
        """The arguments between the parentheses that open here."""
        inner, self.at = c_like.group(self.items, self.at)
        return c_like.split(inner)

    def whole(self):
        value = self.value()
        if self.at < len(self.items):
            raise Unreadable("asks for the result of an operation that XPath does not have")
        return value

    def value(self):
        value = self.primary()
        while self.text() in ("?", "."):
            if not self.take("?"):
                self.at += 2
                value = method(value, self.text(-1), self.group())
        return value

    def primary(self):
        """A literal, a constant, or a value that a type makes from its arguments."""
        self.take("&")
        if self.items[self.at].kind == "mark" and self.text() == "(":
            return Reader(self.group()[0]).whole()
        if self.items[self.at].kind == "string":
            self.at += 1
            return term("string", self.text(-1))
        path = c_like.text(self.items[self.at : self.at + 3])
        minus = "-" if self.take("-") else ""
        if self.items[self.at].kind == "number":
            self.at += 1
            digits = re.sub(r"_?[fiu]\d+$", "", self.text(-1)).replace("_", "")
            return minus + (digits + "0" if digits.endswith(".") else digits)
        if minus or path in NUMBERS or self.text() in NUMBERS:
            known = path if path in NUMBERS else self.text()
            self.at += 3 if known == path else 1
            if minus or known not in NUMBERS:
                raise Unreadable("asks for a value that the source computes")
            return NUMBERS[known]
        if self.take("None"):
            return None
        if self.take("Some"):
            return Reader(self.group()[0]).whole()
        name, _, function = self.text(), self.text(1), self.text(2)
        self.at += 3
        datatype = BY_TYPE.get(name.lower())
        arguments = self.group() if self.text() == "(" else []
        if name == "Ordering":
            return {"Less": "lt", "Equal": "eq", "Greater": "gt"}[function]
        if (datatype, function) in CONSTANTS:
            return term(datatype, CONSTANTS[datatype, function])
        if datatype and function == "from_str" and (literal := c_like.string(arguments[0])) is not None:
            return term(datatype, literal)
        if datatype and function in ("from", "try_from"):
            return converted(datatype, Reader(arguments[0]).whole())
        raise Unreadable("a constant of the source, or a value that it makes in its own way")


def converted(datatype, given):
    if isinstance(given, str) and given in ("true", "false"):
        return Term(datatype, f"xs:{datatype}(fn:{given}())", str(int(given == "true")))
    if isinstance(given, str):
        return term(datatype, given)
    if not isinstance(given, Term):
        raise Unreadable("asks for a value that the source computes")
    if datatype == "decimal" and given.literal not in ("NaN", "INF", "-INF"):
        number = float(given.literal)
        exact = Decimal(struct.unpack("f", struct.pack("f", number))[0] if given.datatype == "float" else number)
        if exact.as_tuple().exponent < -18 or abs(exact) > Decimal(CONSTANTS["decimal", "MAX"]):
            raise Unreadable("rounds to the 18 fraction digits of the source, or is beyond its range")
    return Term(datatype, f"xs:{datatype}({given.expression})")


def computed(value, name, other):
    """The exact sum, difference or product of two decimals."""
    if None in (value.literal, other.literal) or value.datatype != "decimal" or name not in ("checked_add", "checked_sub", "checked_mul"):
        return None
    with localcontext(prec=100):
        left, right = Decimal(value.literal), Decimal(other.literal)
        return format({"checked_add": left + right, "checked_sub": left - right, "checked_mul": left * right}[name], "f")


def method(value, name, arguments):
    """What a method of a value returns."""
    if name in ("ok", "unwrap", "try_into"):
        return value
    if not isinstance(value, Term):
        raise Unreadable("asks for a value that the source computes")
    given = [Reader(argument).whole() for argument in arguments]
    if name == "to_string" and value.datatype not in ("float", "double"):
        # XPath writes a number with an exponent in another way than XSD.
        return Term("string", f"xs:string({value.expression})")
    if name in OPERATORS:
        other = given[0] if isinstance(given[0], Term) else term(value.datatype, given[0])
        if other.datatype == "duration":
            other = of_one_kind(other)
        if value.datatype == "duration":
            value = of_one_kind(value)
        datatype = "dayTimeDuration" if other.datatype == value.datatype and value.datatype in WITH_PARTS else value.datatype
        return Term(datatype, f"{operand(value)} {OPERATORS[name]} {operand(other)}", computed(value, name, other))
    if name == "checked_neg":
        return Term(value.datatype, f"-{operand(value)}", format(-Decimal(value.literal), "f"))
    if name in ROUNDED:
        return Term(value.datatype, f"{ROUNDED[name]}({value.expression})")
    if name in WITH_PARTS.get(value.datatype, ()):
        datatype = {"second": "decimal", "timezone": "dayTimeDuration"}.get(name, "integer")
        return Term(datatype, f"fn:{PARTS[name]}-from-{value.datatype}({value.expression})")
    if name in DURATION_PARTS and value.datatype == "duration":
        return Term("decimal" if name == "seconds" else "integer", f"fn:{name}-from-duration({value.expression})")
    if name == "adjust":
        timezone = given[0].expression if given[0] else "()"
        return Term(value.datatype, f"fn:adjust-{value.datatype}-to-timezone({value.expression}, {timezone})")
    raise Unreadable("asks for the result of an operation that XPath does not have")


def operand(value):
    return value.expression if value.is_read() else f"({value.expression})"


def of_one_kind(duration):
    """A duration of months or of seconds as the datatype that XPath calculates with."""
    has_months = re.fullmatch(r"-?P(\d+Y)?(\d+M)?", duration.literal or "")
    if not has_months and re.search(r"\d+[YM].*T|\d+Y|P\d+M", duration.literal or "Y"):
        raise Unreadable("calculates with a duration of months and seconds, for which XPath has no operator")
    return term("yearMonthDuration" if has_months else "dayTimeDuration", duration.literal)


def comparable(left, right):
    """Refuses a comparison that depends on the implicit time zone, which the source does not have."""
    zoned = [bool(re.search(r"(Z|[+-]\d\d:\d\d)$", side.literal or "")) for side in (left, right)]
    if zoned[0] != zoned[1] and left.datatype in (*WITH_PARTS, "gYearMonth", "gYear", "gMonthDay", "gDay", "gMonth"):
        raise Unreadable("compares with a value without a time zone, which has none in the source")


def compared(left, sign, right):
    """The expression for a comparison of two values."""
    comparable(left, right)
    if sign != "eq" and (left.datatype not in ORDERED or left.datatype != right.datatype):
        raise Unreadable("asks for an order that XPath does not have")
    return f"{operand(left)} {sign} {operand(right)}"


def truth(holds):
    return {"result": [["boolean", "true" if holds else "false"]]}


def operation(macro, arguments):
    """The expression and the outcome that an assertion stands for."""
    if macro == "assert":
        return condition(arguments[0])
    partial = next((at for at, item in enumerate(arguments[0]) if item.text == "partial_cmp"), None)
    expected = Reader(arguments[1]).whole()
    if partial:
        left, right = Reader(arguments[0][: partial - 1]).whole(), Reader(c_like.group(arguments[0], partial + 1)[0]).whole()
        if expected:
            return compared(left, expected, right), truth(True)
        return f"({', '.join(compared(left, sign, right) for sign in ('lt', 'eq', 'gt'))})", {"result": [["boolean", "false"]] * 3}
    value = Reader(arguments[0]).whole()
    if not isinstance(value, Term):
        raise Unreadable("asks for a value that the source computes")
    if macro == "assert_ne" or value.is_read() and isinstance(expected, Term):
        return compared(value, "eq", expected), truth(macro == "assert_eq")
    if expected is None:
        if "timezone-from" in value.expression:
            return value.expression, {"result": []}
        if re.search(r'(div|mod) xs:decimal\("0"\)$', value.expression):
            return value.expression, {"error": []}
        raise Unreadable("a result that is beyond the range of the source")
    literal = expected.literal if isinstance(expected, Term) else expected
    if literal is None:
        raise Unreadable("asks for a value that the source computes")
    if isinstance(expected, Term) and expected.datatype == "duration":
        literal = of_one_kind(expected).literal
    return value.expression, {"result": [[value.datatype, literal]]}


def condition(items):
    """The expression for the condition of `assert!`."""
    holds = True
    if [item.text for item in items[:2]] == ["!", "("]:
        items, holds = c_like.group(items, 1)[0], False
    identical = next((at for at, item in enumerate(items) if item.text == "is_identical_with"), None)
    if identical and items[0].text != "!":
        value, same = Reader(items[: identical - 1]).whole(), Reader(c_like.group(items, identical + 1)[0]).whole()
        if value.is_read():
            raise Unreadable("asks whether two values are identical, for which XPath has no operator")
        return value.expression, {"result": [[value.datatype, same.literal]]}
    for sign in ORDER:
        sides = c_like.split(items, sign)
        if len(sides) == 2 and items[0].text != "!":
            left, right = (Reader(side).whole() for side in sides)
            return compared(left, ORDER[sign], right), truth(holds)
    raise Unreadable("asks for the result of an operation that XPath does not have")


def refused(items):
    """The outcome of a statement that ends with `unwrap_err`, for a conversion that XPath refuses too."""
    value = Reader(items).whole()
    if not re.search(r'"(NaN|-?INF)"', value.expression):
        raise Unreadable("a value that is beyond the range of the source")
    return value.expression, {"error": []}
