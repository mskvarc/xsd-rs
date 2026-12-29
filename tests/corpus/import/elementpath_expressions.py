"""elementpath: the expressions in the tests of its parsers for XPath 1.0 and 2.0, with the value or the error of each.

The tests of XPath 1.0 run with the parser of XPath 2.0 too, so its class for them counts and not the one for 1.0.
"""

import ast
import datetime
import operator
import re
import typing

import xpath_text
from examples import squeezed, suite
from python_tests import UNKNOWN, Value, Walker
from vectors import Unreadable

# The codes of XPath 2.0 that elementpath raises as each class of Python, by the table in its `exceptions.py`.
CODES = {
    "ValueError": "XPST0005 FOCA0001 FOCA0002 FOCA0003 FOCA0005 FOCA0006 FOCH0001 FOCH0003 FODC0001 FODC0002 FODC0003 FODC0004 FODC0005 FODT0003 FONS0005"
    " FORG0001 FORG0002 FORG0003 FORG0004 FORG0005 FORG0008 FORG0009 FORX0001 FORX0002 FORX0003 FORX0004 FOTY0012",
    "TypeError": "XPTY0004 XPST0017 XPTY0018 XPTY0019 XPTY0020 XPDY0050 FORG0006",
    "SyntaxError": "XPST0003", "NameError": "XPST0008 XPST0010 XPST0051 XPST0080 XPST0081", "KeyError": "FONS0004", "locale.Error": "FOCH0002 FOCH0004",
    "ZeroDivisionError": "FOAR0001", "OverflowError": "FOAR0002 FODT0001 FODT0002", "MissingContextError": "XPDY0002", "ElementPathError": "",
}  # fmt: skip
WRONG = {"wrong_type": "TypeError", "wrong_value": "ValueError", "wrong_syntax": "SyntaxError", "wrong_name": "NameError"}
NAMESPACES = {
    "XSD_NAMESPACE": "http://www.w3.org/2001/XMLSchema", "XPATH_FUNCTIONS_NAMESPACE": "http://www.w3.org/2005/xpath-functions",
    "UNICODE_CODEPOINT_COLLATION": "http://www.w3.org/2005/xpath-functions/collation/codepoint",
}  # fmt: skip
ARITHMETIC = {ast.Add: operator.add, ast.Sub: operator.sub, ast.Mult: operator.mul, ast.Pow: operator.pow}
CODE = re.compile(r"\b[A-Z]{4}\d{4}\b")
CONSTRUCTED = re.compile(r"\s*(?:xs:|fn:(?=dateTime\())(\w+)\(.*\)\s*", re.DOTALL)
# An adjustment to the implicit time zone, which elementpath leaves out where a test gives no context.
ADJUSTED = re.compile(r"(?:fn:)?adjust-\w+-to-timezone\(xs:\w+\(\"[^\"]*\"\)\)")
# A comment that names W3C as the origin of the tests below it.
ORIGIN = re.compile(r"\s*#.*(?:W3C|w3\.org|XPath 2\.0 examples)")
# The largest year of the source, which has no number in the standard. The W3C test suite asks for it with the same texts.
LARGEST_YEAR = re.compile(r'"9{29}(-01)?" castable as xs:gYear(Month)?')
COLLATION = re.compile(r"\b[a-z]{2}_[A-Z]{2}\.UTF-8\b|'deutsch'")
FROM_LITERAL = {
    "DateTime": "dateTime", "Date": "date", "Time": "time", "Duration": "duration", "YearMonthDuration": "yearMonthDuration",
    "DayTimeDuration": "dayTimeDuration", "HexBinary": "hexBinary", "Base64Binary": "base64Binary", "AnyURI": "anyURI", "Decimal": "number",
    "UntypedAtomic": "untypedAtomic",
}  # fmt: skip
# How the fields of a class for dates make a literal.
FIELDS = {
    "DateTime": ("dateTime", "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}"), "DateTimeStamp": ("dateTimeStamp", "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}"),
    "Date": ("date", "{:04}-{:02}-{:02}"), "Time": ("time", "{:02}:{:02}:{:02}"), "GregorianDay": ("gDay", "---{:02}"),
    "GregorianMonth": ("gMonth", "--{:02}"), "GregorianMonthDay": ("gMonthDay", "--{:02}-{:02}"), "GregorianYear": ("gYear", "{:05}"),
    "GregorianYearMonth": ("gYearMonth", "{:04}-{:02}"),
}  # fmt: skip
# The parts of a `datetime` that say something about a value of a datatype. The others are made up.
PARTS = {
    "dateTime": "%Y-%m-%dT%H:%M:%S", "dateTimeStamp": "%Y-%m-%dT%H:%M:%S", "date": "%Y-%m-%d", "time": "%H:%M:%S", "gDay": "---%d", "gMonth": "--%m",
    "gMonthDay": "--%m-%d", "gYear": "%Y", "gYearMonth": "%Y-%m",
}  # fmt: skip


class Context(typing.NamedTuple):
    """What an `XPathContext` or an `XPath2Parser` of a test says about the evaluation. Every context has a node."""

    variables: dict
    timezone: str | None = None


class Parsed(typing.NamedTuple):
    """An expression that a test keeps to evaluate it later."""

    expression: str
    base_uri: str | None = None


class ExpressionWalker(Walker):
    """Follows the calls that check the value of an expression, with the state of the parser that the test sets up."""

    checks = ("assert", "check_", "wrong_")
    silent = (
        (r"\.check_(tokenizer|token|tree|source)\(", "about the tokens and the tree of the parser"),
        (r"\.check_select(or)?\(|\bselect\(|\broot\b|\.evaluate\(context|get_results|\bchunks\b|date_node|is_valid|prefixes", "needs a node, a document or a context item"),
        (r"namespaces=", "declares other prefixes"),
        (r"\bresults?\b", "looks at one item of a result, or at the result of a function of Python"),
        (r"", "about the parser and not about the value of an expression"),
    )

    def __init__(self, path, reading, constants, expressions_of_w3c, overridden=()):
        super().__init__(path, reading, lambda path: None)
        self.shared, self.expressions_of_w3c, self.overridden = constants, expressions_of_w3c, overridden
        self.state = {}
        self.origins = [at for at, line in enumerate(path.read_text("utf-8").splitlines(), 1) if ORIGIN.match(line)]
        self.copied_from = None

    def run(self):
        names = {}
        super().block([part for part in self.tree.body if isinstance(part, ast.Assign)], names, False)
        for part in self.functions():
            self.state = {}
            # Nothing says where the tests from W3C end, so they go on to the end of the function.
            self.copied_from = next((at for at in self.origins if part.lineno < at <= part.end_lineno), None)
            if part.name in self.overridden:
                self.pass_over(part.body, "for XPath 1.0 alone")
            else:
                self.block(part.body, names | self.shared | self.constants(part), False)
        self.silence()

    def pass_over(self, statements, reason):
        for statement in statements:
            for node in filter(self.is_assertion, ast.walk(statement)):
                self.reading.skip(f"{self.name}:{node.lineno}", reason)

    def block(self, statements, names, fails):
        for at, statement in enumerate(statements):
            target = statement.targets[0] if isinstance(statement, ast.Assign) else None
            if isinstance(target, ast.Attribute):
                self.assign(ast.unparse(target), self.value(statement.value, names), names)
            elif isinstance(statement, ast.With):
                self.guarded(statement, statements[at + 1 :], names, fails)
            elif isinstance(statement, ast.If):
                self.choice(statement, names, fails)
            elif isinstance(statement, ast.Try):
                self.block([*statement.body, *statement.finalbody], names, fails)
            elif isinstance(statement, ast.Expr) and isinstance(statement.value, ast.Call):
                self.check(statement.value, names)
            else:
                super().block([statement], names, fails)

    def assign(self, target, value, names):
        """Keeps what a test sets on its parser or on its context."""
        name, _, attribute = target.rpartition(".")
        context = names.get(name)
        if name == "self.parser":
            self.state[attribute] = value
        elif isinstance(context, Context) and attribute in Context._fields:
            names[name] = context._replace(**{attribute: value})

    def guarded(self, statement, following, names, fails):
        """A block that has to raise. The assertions behind it look for the code in the text of the error."""
        item = statement.items[0]
        guard = ast.unparse(item.context_expr)
        raised = re.fullmatch(r"self\.assertRaises\((?:locale\.)?(\w+)\)", guard)
        if raised and raised.group(1) in {name.rpartition(".")[2] for name in CODES}:
            kept = f"str({ast.unparse(item.optional_vars)}.exception)" if item.optional_vars else "\0"
            texts = [ast.unparse(part) for part in following if kept in ast.unparse(part)]
            name = "locale.Error" if raised.group(1) == "Error" else raised.group(1)
            self.state["raised"] = (name, CODE.findall(" ".join(texts))[:1], statement.lineno)
            self.block(statement.body, names, fails)
            del self.state["raised"]
        elif raised:
            self.pass_over([statement], "says that a check of the tests fails")
        else:
            kept = self.state
            self.state = kept | {"reason": "needs a schema" if "schema" in guard else "for another edition of XSD"}
            self.block(statement.body, names, fails)
            self.state = kept

    def choice(self, statement, names, fails):
        text = ast.unparse(statement.test)
        version = re.fullmatch(r"self\.parser\.version ([<>=!]+) '([\d.]+)'", text)
        if version:
            mark, other = version.groups()
            holds = {"==": "2.0" == other, "!=": "2.0" != other, "<": "2.0" < other, "<=": "2.0" <= other, ">": "2.0" > other, ">=": "2.0" >= other}[mark]
        else:
            holds = text not in ("self.etree is lxml_etree", "platform.system() != 'Linux'")
        self.block(statement.body if holds else statement.orelse, names, fails)
        if version:
            self.pass_over(statement.orelse if holds else statement.body, "for another version of XPath")

    def value(self, node, names):
        if isinstance(node, ast.Call):
            return self.made(node, names)
        if isinstance(node, ast.BinOp):
            left, right = self.value(node.left, names), self.value(node.right, names)
            if isinstance(left, str) and isinstance(node.op, ast.Mod) and isinstance(right, str):
                return left % right
            if isinstance(left, int) and isinstance(right, int) and type(node.op) in ARITHMETIC:
                return ARITHMETIC[type(node.op)](left, right)
        return super().value(node, names)

    def made(self, node, names):
        """The value that a call makes, as far as an expression or its result can hold it."""
        called = ast.unparse(node.func).removeprefix("datatypes.")
        given = [self.value(part, names) for part in node.args]
        named = {part.arg: self.value(part.value, names) for part in node.keywords}
        name, _, method = called.partition(".")
        name = name.removesuffix("10")
        if called == "XPathContext":
            return Context(named.get("variables", {}), named.get("timezone"))
        if called in ("self.parser.parse", "parser.parse") or called.startswith("XPath2Parser(") and called.endswith(").parse"):
            maker = names.get("parser") if called == "parser.parse" else None
            if called == "parser.parse" and not isinstance(maker, Parsed):
                return UNKNOWN
            return Parsed(given[0], maker.base_uri if maker else self.state.get("base_uri"))
        if called == "XPath2Parser" and named.keys() <= {"base_uri", "strict"}:
            return Parsed("", named.get("base_uri"))
        if called == "Timezone.fromstring":
            return given[0]
        if called == "datetime.timedelta" and named.keys() <= {"hours", "minutes"}:
            return f"{named['hours']:+03}:{named.get('minutes', 0):02}"
        if called == "Timezone":
            return given[0]
        if called == "float":
            return float(given[0])
        if called in ("list", "range"):
            return list(range(*given)) if called == "range" else given[0]
        if called.endswith(".format") and isinstance(node.func.value, ast.Constant):
            return node.func.value.value.format(*given) if all(isinstance(part, str) for part in given) else UNKNOWN
        if called == "datetime.datetime":
            fields = {name: value for name, value in named.items() if name != "tzinfo"}
            return datetime.datetime(*given, **fields), named.get("tzinfo", "")
        if method in ("", "fromstring") and name in FROM_LITERAL and len(given) == 1 and isinstance(given[0], str):
            return Value(FROM_LITERAL[name], given[0])
        if name in FIELDS and not method and all(isinstance(part, int) for part in given):
            datatype, form = FIELDS[name]
            literal = form.format(*given, 0, 0, 0)
            return Value(datatype, literal.removeprefix("0") if datatype == "gYear" else literal + named.get("tzinfo", ""))
        if name in ("DayTimeDuration", "YearMonthDuration") and not method and named.keys() <= {"seconds", "months"}:
            unit, count = next(iter(named.items()), (None, None))
            if isinstance(count, int):
                sign = "-" if count < 0 else ""
                return Value(FROM_LITERAL[name], f"{sign}PT{abs(count)}S" if unit == "seconds" else f"{sign}P{abs(count)}M")
        if called == "QName" and len(given) == 2 and given[1].startswith("xs:"):
            return Value("QName", given[1])
        return UNKNOWN

    def check(self, node, names):
        """A call for its effect, which can be a check of an expression."""
        called = ast.unparse(node.func)
        method = called.removeprefix("self.")
        named = {part.arg: part.value for part in node.keywords}
        given = dict(zip(("path", "expected", "context"), node.args)) | named
        if method == "check_value":
            self.expect(node, given["path"], given.get("expected"), given.get("context"), names)
        elif method == "check_selector" and len(node.args) == 3 and "namespaces" not in named:
            # The second argument is the document, so the value cannot depend on a node.
            environment = Context(self.value(named["variables"], names) if "variables" in named else {})
            error = CODES.get(ast.unparse(node.args[2]))
            outcome = lambda: self.items(node.args[2], node.args[0], names) if error is None else {"error": error.split()}  # noqa: E731
            self.evaluated(node, self.value(node.args[0], names), environment, outcome)
        elif method in WRONG or method == "check_raise":
            start = 1 if method in WRONG else 2
            error = WRONG.get(method) or ast.unparse(node.args[1])
            self.refused(node, node.args[0], error, [self.value(part, names) for part in node.args[start:]], named.get("context"), names)
        elif called == "self.parser.parse" and "raised" in self.state:
            self.expect(node, node.args[0], None, None, names)
        elif method == "assertRaises" and len(node.args) > 1:
            action, error = self.path(node.args[1], names), ast.unparse(node.args[0])
            if action == "self.parser.parse":
                self.refused(node, node.args[2], error, [], None, names)
            elif action.endswith(".evaluate") and isinstance(names.get(action.removesuffix(".evaluate")), Parsed):
                self.refused(node, node.args[1].value, error, [], named.get("context"), names)
        elif method in ("assertEqual", "assertTrue"):
            self.compared(node, method, names)

    def compared(self, node, method, names):
        """An assertion about the result of `evaluate`."""
        call = node.args[0]
        is_nan = method == "assertTrue" and isinstance(call, ast.Call) and ast.unparse(call.func) == "math.isnan"
        call = call.args[0] if is_nan else call
        if isinstance(call, ast.Call) and isinstance(call.func, ast.Attribute) and call.func.attr == "evaluate":
            expected = ast.parse("math.isnan" if is_nan else "True", mode="eval").body if method == "assertTrue" else node.args[1]
            self.expect(node, call.func.value, expected, (call.args or [None])[0], names)

    def expect(self, node, expression, expected, context, names):
        """A check of a value, or of an error where the test expects a class of one."""
        error = ast.unparse(expected) if expected else None
        if "raised" in self.state:
            error, code, line = self.state["raised"]
            self.refused(ast.copy_location(ast.Pass(lineno=line, end_lineno=line), node), expression, error, code, context, names)
        elif error in CODES:
            self.refused(node, expression, error, [], context, names)
        else:
            self.evaluated(node, self.value(expression, names), self.context(context, names), lambda: self.items(expected, expression, names))

    def refused(self, node, expression, error, texts, context, names):
        codes = CODE.findall(" ".join(text for text in texts if isinstance(text, str)))[:1]
        self.evaluated(node, self.value(expression, names), self.context(context, names), lambda: {"error": codes or CODES[error].split()})

    def context(self, node, names):
        return None if node is None or ast.unparse(node) == "None" else self.value(node, names)

    def evaluated(self, node, expression, context, outcome):
        """Notes an expression with its outcome, unless its value depends on what an assertion does not have."""
        def note(test):
            given = expression if isinstance(expression, Parsed) else Parsed(expression, self.state.get("base_uri"))
            if not isinstance(given.expression, str):
                raise Unreadable("no fixed text, or a parser that the test changes")
            if reason := self.state.get("reason") or self.state.get("schema") and "needs a schema":
                raise Unreadable(reason)
            if self.state.get("strict") is False:
                raise Unreadable("for a parser that also takes expressions of XPath 3")
            if "dateTimeStamp" in given.expression and self.state.get("_xsd_version") != "1.1":
                raise Unreadable("for XSD 1.0, which has no dateTimeStamp")
            if self.state.get("compatibility_mode"):
                raise Unreadable("for the compatibility with XPath 1.0, which an assertion does not have")
            if context is None and ADJUSTED.fullmatch(given.expression):
                raise Unreadable("adjusts to the implicit time zone without a context, which gives one")
            uses_context = xpath_text.needs_context(given.expression)
            if context is not None and (context is UNKNOWN or uses_context):
                raise Unreadable("needs a node, a document or a context item")
            result = outcome()
            if result.get("error") == ["XPDY0002"] and not uses_context:
                raise Unreadable("asks for a context that the expression does not use")
            if COLLATION.search(given.expression) or "collation/UCA" in given.expression:
                raise Unreadable("compares by a collation of the operating system")
            if any(":" in name for name in xpath_text.variables(given.expression) if context and name in context.variables):
                raise Unreadable("a variable with a prefix, which no assertion has")
            variables = {name: self.source(context.variables.get(name, UNKNOWN)) for name in sorted(xpath_text.variables(given.expression))
                         if context and name in context.variables}
            base_uri = given.base_uri if "uri" in given.expression else None
            timezone = context.timezone if context else None
            if LARGEST_YEAR.fullmatch(given.expression):
                raise Unreadable("asks for the largest year of the source")
            is_marked = self.copied_from is not None and node.lineno > self.copied_from
            is_copied = is_marked or squeezed(given.expression) in self.expressions_of_w3c
            self.reading.expression(test, given.expression, **result, is_copied=is_copied, variables=variables, timezone=timezone, base_uri=base_uri)

        self.note(node.lineno, note)

    def source(self, value):
        """An expression with a value of Python."""
        if isinstance(value, list):
            return f"({', '.join(self.source(part) for part in value)})"
        if isinstance(value, Value):
            return xpath_text.call(value.datatype, value.literal)
        if isinstance(value, str):
            return xpath_text.string(value)
        if isinstance(value, float):
            return xpath_text.call("double", xpath_text.numeral(value))
        if isinstance(value, int):
            return str(value)
        raise Unreadable("needs a node, a document or a context item")

    def items(self, node, expression, names):
        """The items that a test expects, where a missing argument stands for none."""
        if node is None:
            return {"result": []}
        if ast.unparse(node) == "math.isnan":
            return {"result": [["number", "NaN"]]}
        datatype = (CONSTRUCTED.fullmatch(str(self.value(expression, names))) or [None, None])[1]
        if isinstance(node, ast.Tuple) and datatype:
            months, seconds = (self.value(part, names) for part in node.elts)
            literal = f"{'-' * (months < 0)}P{abs(months)}MT{getattr(seconds, 'literal', seconds)}S"
            parts = {"yearMonthDuration": literal.partition("T")[0], "dayTimeDuration": re.sub(r"\d+M", "", literal, count=1)}
            return {"result": [[datatype, parts.get(datatype, literal)]]}
        value = self.value(node, names)
        if isinstance(value, tuple) and isinstance(value[0], datetime.datetime):
            if datatype not in PARTS:
                raise Unreadable("compares with a value of Python that has other fields")
            return {"result": [[datatype, value[0].strftime(PARTS[datatype]) + value[1]]]}
        return {"result": [item(part) for part in (value if isinstance(value, list) else [] if value is None else [value])]}


def item(value):
    """The datatype and the literal of a value of Python. The class of a number or a text says nothing about the datatype."""
    if isinstance(value, Value):
        return [value.datatype, value.literal]
    if isinstance(value, bool):
        return ["boolean", "true" if value else "false"]
    if isinstance(value, (int, float)):
        return ["number", xpath_text.numeral(value)]
    if isinstance(value, str):
        return ["text", value]
    raise Unreadable("expects a class, a node or a value that Python computes")


def read(directory, reading):
    tests = directory / "tests"
    base = Walker(tests / "xpath_test_class.py", reading, lambda path: None)
    # Few of the tests from W3C have a comment that says so, so their texts are looked up too.
    expressions_of_w3c = suite(directory.parent / "qt3tests")
    constants = NAMESPACES | base.constants(next(part for part in base.functions() if part.name == "check_value"))
    parser = ExpressionWalker(tests / "test_xpath2_parser.py", reading, constants, expressions_of_w3c)
    # A method that the class for 2.0 replaces does not run with its parser, unless the new one calls it.
    replaced = [part.name for part in parser.functions() if f"super(XPath2ParserTest, self).{part.name}()" not in ast.unparse(part)]
    ExpressionWalker(tests / "test_xpath1_parser.py", reading, constants, expressions_of_w3c, replaced).run()
    parser.run()
    for name in ("test_xpath2_functions.py", "test_xpath2_constructors.py"):
        ExpressionWalker(tests / name, reading, constants, expressions_of_w3c).run()
