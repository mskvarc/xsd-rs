"""Follows test functions written in Python far enough to know which literals they read and what they expect of them.

It never runs the tests. It keeps the constants that names stand for, unrolls loops over constant lists, and hands every call
that reads a literal to a function of the source's own module, which knows the datatype behind the call. At the end it lists
every assertion that said nothing about a literal, each with the reason.
"""

import ast
import itertools
import re
import textwrap
import typing

from vectors import Unreadable

UNKNOWN = object()
OPERATORS = {ast.Eq: "equal", ast.NotEq: "unequal", ast.Lt: "less", ast.Gt: "greater"}
OPPOSITE = {"equal": "unequal", "unequal": "equal"}
RELATIONS = {"assertEqual": "equal", "assertNotEqual": "unequal", "assertLess": "less", "assertGreater": "greater"}

# Why an assertion says nothing about a literal. The first expression that is found in it gives the reason.
SILENT = (
    (r"IsInstance\(|\b(issubclass|isinstance|callable|type)\(|\b__class__\b", "asks for a class of Python"),
    (r"\b(ctx|ec|err|cm|exc|exc_info)\.(exception|value)|assertRaises\(TypeError|raises\(TypeError", "asks for an error of the function or for its text"),
    (r"\b(repr|hash|pickle|id)\b\W", "asks how Python shows, hashes or stores an object"),
)

# Errors that do not say that a literal is invalid: an argument of the wrong type, and a prefix that nothing declares.
OTHER_ERRORS = ("TypeError", "QNameResolutionError")


class Value(typing.NamedTuple):
    """A value that a test reads from a literal, with the edition of XSD when the class reads one alone."""

    datatype: str
    literal: str
    edition: str | None = None


class Alias(typing.NamedTuple):
    """A name that stands for a function or a class."""

    path: str


class Walker:
    """Reads one test file.

    `datatype_of` maps the path of a called function, such as `XmlDate.from_string`, to the name of a datatype or to None.
    A path that ends with one of `predicates` answers whether the literal is valid and does not raise. Any other method of the
    test case that starts with one of `checks` makes an assertion too.
    """

    checks = ("assert",)
    # What the source's own assertions are about, in the form of `SILENT`, which is looked at first.
    silent = ()

    def __init__(self, path, reading, datatype_of, predicates=(), prepare=lambda datatype, literal: literal):
        self.name, self.reading = path.name, reading
        self.datatype_of, self.predicates, self.prepare = datatype_of, predicates, prepare
        self.tree = ast.parse(path.read_text("utf-8"))

    def run(self):
        names = {}
        self.block([part for part in self.tree.body if isinstance(part, ast.Assign)], names, False)
        for part in self.functions():
            self.block(part.body, names | self.constants(part), False)
        self.silence()

    def constants(self, function):
        """The names that the class of a test gives to constants, as the test writes them."""
        for part in self.tree.body:
            if isinstance(part, ast.ClassDef) and function in part.body:
                given = [line for line in part.body if isinstance(line, ast.Assign) and isinstance(line.targets[0], ast.Name)]
                return {f"self.{line.targets[0].id}": self.value(line.value, {}) for line in given}
        return {}

    def silence(self):
        """Lists the assertions that left no trace so far."""
        lines = {int(line) for name, _, line in (test.rpartition(":") for test in self.reading.tests()) if name == self.name and line.isdigit()}
        for node in sorted(filter(self.is_assertion, ast.walk(self.tree)), key=lambda node: node.lineno):
            if lines.isdisjoint(range(node.lineno, node.end_lineno + 1)):
                text = ast.unparse(node)
                reasons = (reason for expression, reason in (*SILENT, *self.silent) if re.search(expression, text))
                reason = next(reasons, None)
                if reason is None:
                    raise ValueError(f"nothing says why {self.name}:{node.lineno} is not read: {text}")
                self.reading.skip(f"{self.name}:{node.lineno}", reason)

    def is_assertion(self, node):
        if isinstance(node, ast.With):
            return any(ast.unparse(item.context_expr).startswith(("self.assertRaises(", "pytest.raises(")) for item in node.items)
        call = node.value if isinstance(node, ast.Expr) else None
        return isinstance(node, ast.Assert) or isinstance(getattr(call, "func", None), ast.Attribute) and call.func.attr.startswith(self.checks)

    def functions(self):
        return [part for part in ast.walk(self.tree) if isinstance(part, ast.FunctionDef)]

    def block(self, statements, names, fails):
        for statement in statements:
            if isinstance(statement, ast.Assign) and isinstance(statement.targets[0], ast.Name):
                self.expression(statement.value, names, fails)
                names[statement.targets[0].id] = self.value(statement.value, names)
            elif isinstance(statement, ast.Assign) and isinstance(statement.targets[0], ast.Tuple):
                self.expression(statement.value, names, fails)
                self.bind(statement.targets[0], self.value(statement.value, names), names)
            elif isinstance(statement, ast.For):
                self.loop(statement, names, fails)
            elif isinstance(statement, ast.With):
                checks = [ast.unparse(item.context_expr) for item in statement.items]
                if not any(error in check for check in checks for error in OTHER_ERRORS):
                    raises = any(check.startswith(("self.assertRaises(", "pytest.raises(")) for check in checks)
                    self.block(statement.body, names, fails or raises)
            elif isinstance(statement, ast.If):
                self.block(statement.orelse if self.is_false(statement.test, names) else statement.body, names, fails)
            elif isinstance(statement, ast.Try) and all(any(isinstance(part, ast.Raise) for part in ast.walk(way)) for way in statement.handlers):
                # Where an error is caught for good, nothing says whether there is one.
                self.block(statement.body, names, fails)
            elif isinstance(statement, ast.Assert):
                self.truth(statement.test, True, names, fails)
            elif isinstance(statement, ast.Expr):
                self.expression(statement.value, names, fails)

    def is_false(self, node, names):
        """Whether a comparison of a known text with `None` fails. Every other condition is taken to hold."""
        if not isinstance(node, ast.Compare) or ast.unparse(node.comparators[0]) != "None":
            return False
        value = self.value(node.left, names)
        return isinstance(node.ops[0], ast.Is) and isinstance(value, str) or isinstance(node.ops[0], ast.IsNot) and value is None

    def loop(self, statement, names, fails):
        values = self.value(statement.iter, names)
        if not isinstance(values, (list, dict)):
            self.block(statement.body, names, fails)
            return
        for value in values:
            self.bind(statement.target, value, names)
            self.block(statement.body, names, fails)

    def bind(self, target, value, names):
        if isinstance(target, ast.Name):
            names[target.id] = value
        elif isinstance(target, ast.Tuple):
            parts = value if isinstance(value, list) and len(value) == len(target.elts) else itertools.repeat(UNKNOWN)
            for part, inner in zip(target.elts, parts):
                self.bind(part, inner, names)

    def path(self, node, names):
        """The path of a called function, with the name it starts with replaced by what it stands for."""
        inner = []
        while isinstance(node, ast.Attribute):
            inner.append(node.attr)
            node = node.value
        start = names.get(node.id) if isinstance(node, ast.Name) else None
        return ".".join([start.path if isinstance(start, Alias) else ast.unparse(node), *reversed(inner)])

    def value(self, node, names):
        """What an expression stands for, as a constant, a list, a value read from a literal, or a function."""
        if isinstance(node, ast.Constant):
            return node.value.decode("latin-1") if isinstance(node.value, bytes) else node.value
        if isinstance(node, ast.UnaryOp) and isinstance(node.op, ast.USub) and isinstance(self.value(node.operand, names), (int, float)):
            return -self.value(node.operand, names)
        if isinstance(node, (ast.List, ast.Tuple, ast.Set)):
            return [self.value(part, names) for part in node.elts]
        if isinstance(node, ast.Dict):
            return {self.value(key, names): self.value(part, names) for key, part in zip(node.keys, node.values)}
        if isinstance(node, ast.Name) and node.id in names:
            return names[node.id]
        if isinstance(node, ast.Attribute) and ast.unparse(node) in names:
            return names[ast.unparse(node)]
        if isinstance(node, ast.ListComp) and len(node.generators) == 1 and not node.generators[0].ifs:
            values = self.value(node.generators[0].iter, names)
            if isinstance(values, list):
                return [self.value(node.elt, names | {ast.unparse(node.generators[0].target): value}) for value in values]
        if isinstance(node, (ast.Name, ast.Attribute, ast.Subscript)):
            return Alias(self.path(node, names))
        if isinstance(node, ast.BinOp):
            left, right = self.value(node.left, names), self.value(node.right, names)
            if isinstance(left, str) and isinstance(node.op, ast.Add) and isinstance(right, str):
                return left + right
            if isinstance(left, str) and isinstance(node.op, ast.Mult) and isinstance(right, int):
                return left * right
        if isinstance(node, ast.JoinedStr):
            parts = [self.value(part.value if isinstance(part, ast.FormattedValue) else part, names) for part in node.values]
            return "".join(parts) if all(isinstance(part, str) for part in parts) else UNKNOWN
        if isinstance(node, ast.Call):
            called = ast.unparse(node.func)
            if called == "six.u":
                return self.value(node.args[0], names)
            if called == "pairwise" and isinstance(values := self.value(node.args[0], names), list):
                return [list(pair) for pair in itertools.pairwise(values)]
            if called == "dedent":
                return textwrap.dedent(text) if isinstance(text := self.value(node.args[0], names), str) else UNKNOWN
            if called.endswith(".items") and isinstance(self.value(node.func.value, names), dict):
                return [list(pair) for pair in self.value(node.func.value, names).items()]
            return self.read(node, names) or UNKNOWN
        return UNKNOWN

    def read(self, node, names, function=None, arguments=None):
        """The value that a call reads, if it is a call that reads a literal of a known datatype."""
        datatype = self.datatype_of(self.path(function or node.func, names))
        arguments = node.args if arguments is None else arguments
        literal = self.value(arguments[0], names) if datatype and arguments else None
        if not isinstance(literal, str):
            return None
        return Value(datatype, self.prepare(datatype, literal), self.edition_of(self.path(function or node.func, names)))

    def edition_of(self, path):
        """The edition of XSD that a class or a function reads alone, or None when it reads both alike."""
        return None

    def note(self, line, action):
        test = f"{self.name}:{line}"
        try:
            action(test)
        except Unreadable as reason:
            self.reading.skip(test, reason)

    def literal(self, node, value, valid):
        self.note(node.lineno, lambda test: self.reading.literal(test, value.datatype, value.literal, valid, edition=value.edition))

    def relation(self, node, kind, left, right):
        edition = left.edition or right.edition
        self.note(node.lineno, lambda test: self.reading.relation(test, kind, left[:2], right[:2], edition=edition))

    def expression(self, node, names, fails):
        """Notes what an expression expects, and that every other literal in it can be read."""
        name = node.func.attr if isinstance(node, ast.Call) and isinstance(node.func, ast.Attribute) else None
        if name == "assertRaises" and len(node.args) > 1:
            value = self.read(node, names, node.args[1], node.args[2:])
            if value and ast.unparse(node.args[0]) not in OTHER_ERRORS:
                self.literal(node, value, False)
        elif name in ("assertTrue", "assertFalse"):
            self.truth(node.args[0], name == "assertTrue", names, fails)
        elif name in RELATIONS and not fails:
            self.compare(node, RELATIONS[name], node.args[:2], names)
            self.calls(node, names, fails)
        else:
            self.calls(node, names, fails)

    def truth(self, node, expected, names, fails):
        if isinstance(node, ast.UnaryOp) and isinstance(node.op, ast.Not):
            self.truth(node.operand, not expected, names, fails)
        elif isinstance(node, ast.Compare) and type(node.ops[0]) in OPERATORS and not fails:
            kind = OPERATORS[type(node.ops[0])]
            if expected or kind in OPPOSITE:
                self.compare(node, kind if expected else OPPOSITE[kind], [node.left, node.comparators[0]], names)
            self.calls(node, names, fails)
        elif isinstance(node, ast.Call) and self.path(node.func, names).endswith(tuple(self.predicates) or ("\0",)):
            value = self.read(node, names)
            if value:
                self.literal(node, value, expected)
        else:
            self.calls(node, names, fails)

    def compare(self, node, kind, sides, names):
        left, right = (self.value(side, names) for side in sides)
        if isinstance(left, Value) and isinstance(right, Value):
            self.relation(node, kind, left, right)

    def calls(self, node, names, fails):
        # Only the call itself is meant to fail, and not a call whose result it works with.
        for part in [node] if fails else ast.walk(node):
            value = self.read(part, names) if isinstance(part, ast.Call) else None
            if value:
                self.literal(part, value, not fails)
            elif isinstance(part, ast.Call) and part.args and self.datatype_of(self.path(part.func, names)):
                self.reading.skip(f"{self.name}:{part.lineno}", "the argument is not a fixed text")
