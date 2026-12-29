"""The General Decimal Arithmetic tests: comparisons, and conversions that keep the value, of operands that XSD can write."""

import re

from vectors import Unreadable

CASE = re.compile(r"^\s*(\w+)\s+(\w+)\s+(.*?)\s*->\s*('[^']*'|\"[^\"]*\"|\S+)\s*(.*?)\s*(?:--.*)?$")
OPERAND = re.compile(r"'(?:[^']|'')*'|\"[^\"]*\"|\S+")
DECIMAL = re.compile(r"[+-]?(\d+(\.\d*)?|\.\d+)")
KEEPS = {"tosci", "toeng", "reduce", "apply"}
ORDER = {"-1": "less", "0": "equal", "1": "greater"}


def read(directory, reading):
    for path in sorted((directory / "cases").glob("*.decTest")):
        for line in path.read_text("latin-1").splitlines():
            case = CASE.match(line)
            if not case or line.lstrip().startswith("--"):
                continue
            test, operation, operands, result, conditions = case.groups()
            values = [operand.strip("'\"") for operand in [*OPERAND.findall(operands), result]]
            operation = operation.lower()
            try:
                if operation not in KEEPS | {"compare"}:
                    raise Unreadable(f"{operation} is no operation on a literal")
                if not all(DECIMAL.fullmatch(value) for value in values):
                    raise Unreadable("an operand or the result is no decimal of XSD")
                if operation == "compare":
                    left, right, answer = values
                    reading.relation(test, ORDER[answer], ("decimal", left), ("decimal", right))
                elif conditions:
                    raise Unreadable("the result is rounded")
                else:
                    reading.relation(test, "equal", ("decimal", values[0]), ("decimal", values[1]))
            except Unreadable as reason:
                reading.skip(test, reason)
