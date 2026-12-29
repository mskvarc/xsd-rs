"""Apache Jena: the assertions on operations and casts, each written as the expression of XPath that means the same.

`XSDFuncOp` is made after the functions of XPath, and `NodeValue` compares values as the operators of SPARQL do, which are those
of XPath for numbers, texts, booleans, dates and times.
"""

import re
import typing
from decimal import Decimal

import c_like
import xpath_text
from vectors import PRIMITIVE, Unreadable

OPERATORS = {"numAdd": "+", "numSubtract": "-", "numMultiply": "*", "numDivide": "div"}
FUNCTIONS = {"abs": "abs", "round": "round", "ceiling": "ceiling", "floor": "floor", "effectiveBooleanValue": "boolean"}
CONSTANTS = {
    "Double.NaN": "NaN", "Double.POSITIVE_INFINITY": "INF", "Double.NEGATIVE_INFINITY": "-INF", "Double.MIN_NORMAL": "2.2250738585072014E-308",
    "Double.MIN_VALUE": "4.9E-324", "Double.MAX_VALUE": "1.7976931348623157E308", "Float.NaN": "NaN", "Float.POSITIVE_INFINITY": "INF",
    "Float.NEGATIVE_INFINITY": "-INF", "Float.MIN_NORMAL": "1.17549435E-38", "Float.MIN_VALUE": "1.4E-45", "Float.MAX_VALUE": "3.4028235E38",
}  # fmt: skip
ORDER = {"LESS": "lt", "GREATER": "gt", "EQUAL": "eq"}
EQUALITY = {"sameValueAs": "eq", "notSameValueAs": "ne", "equalsByValue": "eq", "notEqualsByValue": "ne"}
NUMBERS = ("decimal", "float", "double")
ZONE = re.compile(r"(Z|[+-]\d\d:\d\d)$")
TERM = r"'([^']*)'\^\^xsd:(\w+)|'([^']*)'|(-?[\d.]+(?:[eE][+-]?\d+)?)|(true|false)"
CAST = re.compile(rf"xsd:(\w+)\((?:{TERM})\)")
OPERATION = re.compile(rf"(?:{TERM}) (=|!=|<|>|<=|>=) (?:{TERM})")


class Result:
    """The result of an operation that a test keeps in a variable, with its datatype and its literal once a row tells them.

    There is no expression for a function that XPath 2.0 does not have.
    """

    def __init__(self, expression):
        self.expression, self.datatype, self.literal, self.tests = expression, "number", None, []

    def note(self, reading, test):
        self.tests.append(test)
        if self.literal is not None:
            for row in self.tests:
                reading.expression(row, self.expression, result=[[self.datatype, self.literal]])


class Term(typing.NamedTuple):
    """A literal and its datatype."""

    datatype: str
    literal: str

    def source(self):
        return xpath_text.call(self.datatype, self.literal)

    def primitive(self):
        return PRIMITIVE.get(self.datatype, self.datatype)


def term(datatype_literal, datatype, text, number, truth):
    """The value of a term as SPARQL writes it, from the groups of `TERM`."""
    if datatype:
        return Term(datatype, datatype_literal)
    if number:
        return Term("double" if "e" in number.lower() else "decimal" if "." in number else "integer", number)
    return Term("boolean", truth) if truth else Term("string", text)


def values(arguments, made):
    """The values of the arguments that are made from a literal."""
    found = [made(argument) for argument in arguments]
    if any(value is None or value.literal is None for value in found):
        raise Unreadable("calculates with a value that is no literal of a datatype")
    return [Term(value.datatype, value.literal) for value in found]


def operation(items, made):
    """The expression for a call of `XSDFuncOp`, or None if there is none."""
    call = next(c_like.calls(items, {*OPERATORS, *FUNCTIONS, "strReplace", "sqrt"}), None)
    if call is None:
        return None
    name, arguments, _ = call
    if name == "sqrt":
        raise Unreadable("a function that XPath 2.0 does not have")
    sources = [value.source() for value in values(arguments, made)]
    if name in OPERATORS:
        return f" {OPERATORS[name]} ".join(sources)
    return f"fn:{FUNCTIONS.get(name, 'replace')}({', '.join(sources)})"


def compared(left, sign, right):
    """The expression for a comparison that SPARQL makes as XPath does."""
    if left.primitive() != right.primitive() and not {left.primitive(), right.primitive()} <= set(NUMBERS):
        raise Unreadable("compares values of two datatypes, which XPath refuses")
    if left.primitive() not in (*NUMBERS, "string", "boolean", "dateTime", "date", "time"):
        raise Unreadable("compares durations or other values by the order of XSD")
    if bool(ZONE.search(left.literal)) != bool(ZONE.search(right.literal)) and left.primitive() in ("dateTime", "date", "time"):
        raise Unreadable("compares with a value without a time zone, which has none in the source")
    return f"{left.source()} {sign} {right.source()}"


def truth(holds):
    return [["boolean", "true" if holds else "false"]]


def number(items):
    """The literal of a number that a test expects, which can be a product, or None."""
    text = c_like.text(items)
    if text in CONSTANTS:
        return CONSTANTS[text]
    if big := re.fullmatch(r'newBigDecimal\("([^"]*)"\)', text):
        return big.group(1)
    factors = [re.fullmatch(r"(-?\d[\d.]*)[dfL]?", factor) for factor in text.split("*")]
    if None in factors:
        return None
    literals = [factor.group(1) for factor in factors]
    return format(Decimal(literals[0]) * Decimal(literals[1]), "f") if len(literals) == 2 else literals[0]


def note(reading, test, statement, variables, made):
    """Notes the expression that a statement stands for. The result is false when it is about none."""
    call, text = statement[0].text, c_like.text(statement)
    arguments = c_like.split(c_like.group(statement, 1)[0]) if statement[1].text == "(" else []
    refused = call == "assertThrows"
    if call in ("testCast", "testNoCast"):
        return cast(reading, test, [c_like.string(argument) for argument in arguments])
    if inner := next(c_like.calls(statement, {"testDateTimeCast"}), None):
        given, target, expected = inner[1]
        [value] = [Term("boolean", "false")] if c_like.text(given) == "NodeValue.FALSE" else values([given], made)
        expression = f"xs:{target[-1].text.removeprefix('XSD')}({value.source()})"
        outcome = {"error": []} if refused else {"result": [list(values([expected], made)[0])]}
        reading.expression(test, expression, **outcome)
    elif call in ("testEval", "testEvalNotComparable"):
        found = OPERATION.fullmatch(c_like.string(arguments[0]))
        if not found:
            return False
        groups = found.groups()
        left, right = term(*groups[:5]), term(*groups[6:])
        signs = {"=": "eq", "!=": "ne", "<": "lt", ">": "gt", "<=": "le", ">=": "ge"}
        if call == "testEval":
            reading.expression(test, compared(left, signs[groups[5]], right), result=truth(arguments[1][-1].text == "TRUE"))
        else:
            reading.expression(test, f"{left.source()} {signs[groups[5]]} {right.source()}", error=[])
    elif refused and (expression := operation(statement, made)):
        reading.expression(test, expression, error=[])
    elif call in ("assertTrue", "assertFalse") and (found := next(c_like.calls(statement, {"ebvDouble", "ebvFloat"}), None)):
        given = CONSTANTS.get(c_like.text(found[1][0])) or number(found[1][0])
        value = Term(found[0].removeprefix("ebv").lower(), given)
        reading.expression(test, f"fn:boolean({value.source()})", result=truth(call == "assertTrue"))
    elif call in ("assertTrue", "assertFalse") and "effectiveBooleanValue(" in text:
        constant = re.search(r"NodeValue\.(TRUE|FALSE)", c_like.text(arguments[0]))
        expression = f"fn:boolean(fn:{constant.group(1).lower()}())" if constant else operation(statement, made)
        reading.expression(test, expression, result=truth(call == "assertTrue"))
    elif result := next((variables[item.text] for item in statement if isinstance(variables.get(item.text), Result)), None):
        return row(reading, test, call, text, arguments, result)
    else:
        return relation(reading, test, call, statement, arguments, variables, made)
    return True


def row(reading, test, call, text, arguments, result):
    """An assertion about the variable with the result of an operation."""
    if result.expression is None:
        raise Unreadable("about a function that XPath 2.0 does not have")
    if re.match(r"assertTrue\(\w+\.is\w+\(\)", text):
        raise Unreadable("asks which datatype or which form a value has")
    if kind := re.match(r"assertTrue\(\w+instanceofNodeValue(\w+)", text):
        result.datatype = kind.group(1).lower()
    elif re.match(r"assertTrue\(XSDNumUtils\.isNaN\(", text):
        result.literal = "NaN"
    elif infinite := re.match(r"assertTrue\(\w+\.getDouble\(\)==([\w.]+)", text):
        result.datatype, result.literal = "double", CONSTANTS[infinite.group(1)]
    elif same := re.match(r"assertTrue\(NodeValue\.equalsByValue\(NodeValue\.makeDecimal\(([\d.]+)\),", text):
        result.literal = same.group(1)
    elif call == "assertEquals" and (literal := number(arguments[0]) or number(arguments[1])):
        if result.literal is None:
            result.literal = literal
    else:
        return False
    result.note(reading, test)
    return True


def relation(reading, test, call, statement, arguments, variables, made):
    """A comparison of two values, or of the variable that holds one."""
    compare = next(c_like.calls(statement, {"compare"}), None)
    order = re.search(r"CMP_(\w+)", c_like.text(statement))
    held = next((variables[item.text] for argument in arguments[:2] for item in argument[:1] if isinstance(variables.get(item.text), list)), None)
    if call == "assertThrows" and compare:
        left, right = values(compare[1], made)
        if left.primitive() == right.primitive() or {left.primitive(), right.primitive()} <= set(NUMBERS):
            raise Unreadable("compares with a value without a time zone, which has none in the source")
        reading.expression(test, f"{left.source()} lt {right.source()}", error=[])
    elif call == "assertEquals" and order and order.group(1) in ORDER and (compare or held):
        pair = values(compare[1], made) if compare else [Term(*value[:2]) for value in held if value]
        if len(pair) != 2:
            return False
        reading.expression(test, compared(pair[0], ORDER[order.group(1)], pair[1]), result=truth(True))
    elif call in ("assertTrue", "assertFalse") and (found := next(c_like.calls(statement, set(EQUALITY)), None)) and len(found[1]) == 2:
        left, right = values(found[1], made)
        if "ameValue" in found[0] and "NaN" in (left.literal, right.literal):
            raise Unreadable("asks whether two values are the same, for which XPath has no operator")
        reading.expression(test, compared(left, EQUALITY[found[0]], right), result=truth(call == "assertTrue"))
    else:
        return False
    return True


def cast(reading, test, texts):
    found = CAST.fullmatch(texts[0])
    target, value = found.group(1), term(*found.groups()[1:])
    if len(texts) == 1:
        reading.expression(test, f"xs:{target}({value.source()})", error=[])
    else:
        expected = term(*re.fullmatch(TERM, texts[1]).groups())
        reading.expression(test, f"xs:{target}({value.source()})", result=[list(expected)])
    return True


def quotient(reading, test, items):
    """The function of the tests that divides one decimal by another and compares the result with a third."""
    left, right, expected = (c_like.string(argument) for argument in items)
    if Decimal(expected) * Decimal(right) != Decimal(left):
        raise Unreadable("rounds to the 24 digits of the source")
    reading.expression(test, f"{xpath_text.call('decimal', left)} div {xpath_text.call('decimal', right)}", result=[["decimal", expected]])
