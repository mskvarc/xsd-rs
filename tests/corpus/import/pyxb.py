"""PyXB: one test file for each datatype."""

import ast

from python_tests import Value, Walker
from vectors import DATATYPES, Unreadable, normalized


def datatype_of(path):
    name = path.removeprefix("xsd.").removesuffix(".Factory")
    return name if path.startswith("xsd.") and name in DATATYPES else None


class PyxbWalker(Walker):
    """PyXB takes a text raw, except with `_from_xml`, and writes a value in a form of its own, which has the same value."""

    silent = (
        (r"QNameResolutionError", "refused for a prefix that the test does not declare"),
        (r"THIS_TYPE|assertEqual\(n, |assertEqual\(s, bs", "asked of every class for integers, with the bounds that test-IntegerTypes.py gives"),
        (r"\bDecimal\(\(|Decimal\(\)|as_tuple|adjusted|Decimal\('321e5'\)|Decimal\(1\.2\)|1\.2, |(?<!')\b(nan|inf|zero|one)\b(?!')", "about the class for decimals of Python"),
        (r"\b(year|month|day|days|hour|minute|second|seconds|microsecond|microseconds)\b|\bset?attr\(|getattr|setattr|tzinfo|isoformat|total_seconds|negativeDuration", "asks for a part of a value"),
        (r"\blen\(|\bv\[\d\]|tuple\(|_IsUrType|assertEqual\(v, |str\(pdt\)|durationData", "asks for a part of a value"),
        (r"xsdLiteral\(\)|xsd\.\w+\((_from_xml=True)?\)|xsd\.\w+, (_from_xml=True|\d+)", "about a value that is made from numbers or from nothing"),
    )

    def read(self, node, names, function=None, arguments=None):
        value = super().read(node, names, function, arguments)
        if value and any(keyword.arg == "_from_xml" for keyword in node.keywords):
            return value._replace(literal=normalized(value.datatype, value.literal))
        return value

    def block(self, statements, names, fails):
        """A test can give the class another check of the length. What it asks after that is not about the datatype."""
        changes = [at for at, part in enumerate(statements) if ast.unparse(part).startswith("xsd.base64Binary.XsdValidateLength(")]
        rest = statements[changes[0] :] if changes else []
        super().block(statements[: len(statements) - len(rest)], names, fails)
        for part in filter(self.is_assertion, rest):
            self.reading.skip(f"{self.name}:{part.lineno}", "the test has changed how the class checks the length")

    def compare(self, node, kind, sides, names):
        text, written = self.value(sides[0], names), sides[1]
        if isinstance(text, str) and isinstance(written, ast.Call) and ast.unparse(written.func).endswith(".xsdLiteral"):
            value = self.value(written.func.value, names)
            if hasattr(value, "datatype"):
                self.relation(node, kind, value, Value(value.datatype, text))


def read(directory, reading):
    for path in sorted((directory / "tests/datatypes").glob("test-*.py")):
        if path.name == "test-IntegerTypes.py":
            integers(path, reading)
            PyxbWalker(path, reading, datatype_of).silence()
        else:
            PyxbWalker(path, reading, datatype_of).run()


def integers(path, reading):
    """Classes that give the smallest and the largest value of a datatype. The inherited test tries their neighbours."""
    for part in ast.parse(path.read_text("utf-8")).body:
        if not isinstance(part, ast.ClassDef):
            continue
        given = {ast.unparse(line.targets[0]): ast.unparse(line.value) for line in part.body if isinstance(line, ast.Assign)}
        datatype = datatype_of(given.get("THIS_TYPE", ""))
        test = f"{path.name}:{part.name}"
        for name, outside in (("MIN_IN_RANGE", -1), ("MAX_IN_RANGE", 1)):
            limit = given.get(name, "None")
            if datatype and limit != "None":
                try:
                    value = number(limit)
                    reading.literal(test, datatype, str(value))
                    reading.literal(test, datatype, str(value + outside), False)
                except Unreadable as reason:
                    reading.skip(test, reason)


def number(text):
    """An integer that is written as a number, or as a sum of numbers and powers of two."""
    def value(node):
        if isinstance(node, ast.Constant):
            return node.value
        if isinstance(node, ast.UnaryOp):
            return -value(node.operand)
        if isinstance(node, ast.BinOp):
            left, right = value(node.left), value(node.right)
            for kind, result in ((ast.Pow, lambda: left**right), (ast.Sub, lambda: left - right), (ast.Add, lambda: left + right)):
                if isinstance(node.op, kind):
                    return result()
        raise Unreadable(f"the limit {text} is no number")

    return value(ast.parse(text, mode="eval").body)
