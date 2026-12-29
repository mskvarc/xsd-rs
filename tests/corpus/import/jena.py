"""Apache Jena: tests of typed literals, of casts and of the comparison operators of SPARQL."""

import re
import typing

import c_like
import jena_operations as operations
from vectors import DATATYPES, PRIMITIVE, XSD, Unreadable

# Jena trims a text before it reads it.
NORMALIZES = True
FILES = ("TestTypedLiterals.java", "TestNodeValue.java", "TestXSDFuncOp.java", "TestCastXSD.java")
MAKERS = {
    f"make{node}{name}": datatype for node in ("", "Node") for name, datatype in (("Integer", "integer"), ("Decimal", "decimal"), ("Float", "float"),
    ("Double", "double"), ("String", "string"), ("Boolean", "boolean"), ("DateTime", "dateTime"), ("Date", "date"), ("Duration", "duration"))
}  # fmt: skip
ORDER = {"LESS": "less", "GREATER": "greater", "EQUAL": "equal", "INDETERMINATE": "incomparable"}
NUMBERS = ("integer", "decimal", "float", "double")
# The datatypes that each question of `NodeValue` is about.
QUESTIONS = {
    "Number": NUMBERS, "Integer": ("integer",), "Decimal": ("decimal",), "Float": ("float",), "Double": ("double",), "Boolean": ("boolean",),
    "String": ("string",), "DateTime": ("dateTime", "dateTimeStamp"), "Date": ("date",), "GYear": ("gYear",), "GYearMonth": ("gYearMonth",),
    "GMonth": ("gMonth",), "GMonthDay": ("gMonthDay",), "GDay": ("gDay",), "Duration": ("duration", "yearMonthDuration", "dayTimeDuration"),
    "YearMonthDuration": ("yearMonthDuration",),
}  # fmt: skip
TYPED = re.compile(r"'([^']*)'\^\^xsd:(\w+)")
CAST = re.compile(r"xsd:(\w+)\('([^']*)'(\^\^xsd:\w+)?\)")
OPERATION = re.compile(r"(\S+) (=|!=) (\S+)")
ASSERTION = re.compile(r"assert\w*|check\w+|test[A-Z]\w+|doTest\w+|doDateTimeTest|lex_decimal_\w+|divideDecimal|fail")
MODIFIERS = {"public", "private", "protected", "static"}
# Why an assertion says nothing about a literal. The first expression that is found in it gives the reason.
SILENT = (
    (r"asQuotedString|actualStr|getLexicalForm|asString", "asks for the text that a value was made from"),
    (r"Lang|@\w+'|SortKey|ordered|\"\"@", "about texts with a language tag"),
    (r"getURI|createURI|BlankNode|<<|expectedNode|Unknown|_variable|\?variable|BNODE|<ex:|fn:error|ex\.getMessage", "about a term that is no literal, or about a function"),
    (r"compareAlways|compareRDFTerms", "about the order in which any two terms are sorted"),
    (r"effectiveBooleanValue|ebv(Double|Float)\(|getBoolean", "about the condition that a value stands for"),
    (r"XSDFuncOp|\br[,.]|\br\)|\br\w*instanceof|\bresult\b|divideDecimal|x\.length|\"0\.0\",x", "asks for the result of an operation on values"),
    (r"\w+\.is[A-Z]\w+\(\)|hasNode|isWellFormed", "asks which datatype or which form a value has"),
    (r"getDatatype|getClass|instanceof|getLanguage", "asks which datatype or which form a value has"),
    (r"testEvalNotComparable", "asks for the order of values that share no order"),
    (r"testDateTimeCast", "a cast that fails for its datatypes"),
    (r"\.get\w+\(\)|\bcal\d?\b|testCal|\bdif\b|data2b|asCalendar|getIndexingValue", "asks for a part of a value, or for a value that is made from an object of Java"),
    (r"foundException|test[12],|\bok,|assertTrue\(false|fail\(|\(ok", "asks whether a call before it was refused"),
    (r"graph|contains|m\.|sameTermAs|\.equals\(|assertEquals\((nv1|v1|l2|l1),|!=|isValidValue|assertNotNull|assertEquals\(obj", "compares terms or objects of Java and not their values"),
    (r"CMP_", "compares in a way that says no single relation"),
)


class Made(typing.NamedTuple):
    """What an expression stands for. There is no literal for a value that is made from an object of Java."""

    datatype: str
    literal: str | None
    is_text: bool = True


def read(directory, reading):
    for name in FILES:
        items = unrolled(c_like.tokens((directory / name).read_text("utf-8")))
        variables, is_helper = {}, False
        marked = [part if part.kind != "mark" or part.text not in "{}" else c_like.Token("mark", ";", part.line) for part in flat(items)]
        for statement in filter(None, c_like.split(marked, ";")):
            if declared := parameters(statement):
                is_helper = declared != "()"
            remember(statement, variables)
            if not is_helper:
                for _, given, line in c_like.calls(statement, {"divideDecimal"}):
                    noted(reading, f"{name}:{line}", lambda test, given=given: operations.quotient(reading, test, given))
            if not ASSERTION.fullmatch(statement[0].text) or statement[1].text != "(":
                continue
            test = f"{name}:{statement[0].line}"
            if is_helper:
                reading.skip(test, "in a function that other tests call with their values")
            elif statement[0].text != "divideDecimal":
                noted(reading, test, lambda test: assertion(reading, test, statement, variables))


def noted(reading, test, action):
    try:
        action(test)
    except Unreadable as reason:
        reading.skip(test, reason)


def assertion(reading, test, statement, variables):
    """Notes what an assertion says about literals, and the expression of XPath that it stands for."""
    is_read, reason = False, None
    for look in (note, expression):
        try:
            is_read |= look(reading, test, statement, variables)
        except Unreadable as fault:
            reason = reason or fault
    if not is_read:
        raise Unreadable(reason or silence(statement))


def expression(reading, test, statement, variables):
    """The assertions on literals alone stand in the first file, and the operators and casts in the others."""
    if test.startswith(FILES[0]):
        return False
    return operations.note(reading, test, statement, variables, lambda items: made(items, variables))


def unrolled(items):
    """The tokens with the body of a loop over an array of strings once for each string."""
    found, at = [], 0
    while at < len(items):
        head = c_like.text(items[at : at + 9])
        if re.fullmatch(r"for\(String\w+:newString\[\]", head):
            name = items[at + 3].text
            texts, start = c_like.group(items, at + 9)
            body, at = c_like.group(items, start + 1)
            for text in c_like.split(texts):
                found += [text[0]._replace(line=item.line) if item.text == name else item for item in body]
        else:
            found.append(items[at])
            at += 1
    return found


def silence(statement):
    text = " ".join(f'"{item.text}"' if item.kind == "string" else item.text for item in statement)
    for form in (c_like.text(statement), text):
        for expression, reason in SILENT:
            if re.search(expression, form):
                return reason
    raise ValueError(f"nothing says why line {statement[0].line} is not read: {text}")


def flat(items):
    """The tokens with every brace that stands outside parentheses as a mark of its own, so that statements can be split."""
    depth = 0
    for item in items:
        depth += (item.text == "(") - (item.text == ")") if item.kind == "mark" else 0
        yield item if depth == 0 or item.text not in "{}" or item.kind != "mark" else c_like.Token("name", item.text + " ", item.line)


def parameters(statement):
    """The parameters of a method that the statement declares, or None for another statement."""
    texts = [item.text for item in statement]
    while texts[:1] == ["@"]:
        texts = texts[2:]
    return "".join(texts[texts.index("(") :]) if texts and texts[0] in MODIFIERS and "(" in texts and "=" not in texts else None


def text_of(items, variables):
    """The text of a string, of a variable that holds one, or of a number of Java, and whether it is a text there."""
    if (text := c_like.string(items)) is not None:
        return text, True
    names = [item.text for item in items]
    if len(items) == 1 and isinstance(variables.get(names[0]), str):
        return variables[names[0]], True
    if names[:1] == ["new"] and len(items) > 2 and items[-2].kind == "string":
        return items[-2].text, False
    number = "".join(names)
    if re.fullmatch(r"-?\d[\d._]*[fdlL]?", number):
        # In Java `-0` is the integer 0, and only `-0d` has a sign.
        return "0" if number == "-0" else number.rstrip("fdlL").replace("_", ""), False
    special = {"NaN": "NaN", "POSITIVE_INFINITY": "INF", "NEGATIVE_INFINITY": "-INF"}.get(names[-1])
    return special or (number if number in ("true", "false") else None), False


def made(items, variables):
    """The value that an expression stands for, if it is a variable or a call that makes a value of a datatype."""
    if len(items) == 1:
        value = variables.get(items[0].text)
        return value if isinstance(value, Made) else None
    if match := re.fullmatch(r"\((?:XSDDuration|XSDDateTime)\)(\w+)\.getValue\(\)", c_like.text(items)):
        return made([c_like.Token("name", match.group(1), 0)], variables)
    if match := re.fullmatch(r"(\w+)\.(getDateTime|asNode|asNode\(\)\.getLiteral)\(\)", c_like.text(items)):
        return made([c_like.Token("name", match.group(1), 0)], variables)
    if match := re.fullmatch(r"NodeValue\.makeNode\((\w+)\)", c_like.text(items)):
        return made([c_like.Token("name", match.group(1), 0)], variables)
    for call, arguments, _ in c_like.calls(items, {*MAKERS, "makeNode", "createTypedLiteral", "createLiteralDT", "parse", "make"}):
        text, is_text = text_of(arguments[0], variables)
        if call in ("parse", "make"):
            typed = TYPED.fullmatch(text or "")
            return Made(typed.group(2), typed.group(1)) if typed else None
        datatype = MAKERS.get(call) or (datatype_of(arguments[1]) if len(arguments) == 2 else None)
        if len(arguments) == 1 and call == "createTypedLiteral" and text is not None:
            # The class of the argument gives the datatype.
            datatype = "string" if is_text else "boolean" if text in ("true", "false") else "double" if "." in text else "int"
        if datatype in DATATYPES:
            return Made(datatype, text, is_text)
    return None


def datatype_of(items):
    name = items[-1].text if items else ""
    return name.removeprefix("XSD") if name.startswith("XSD") else name.removeprefix(XSD) if name.startswith(XSD) else None


def remember(statement, variables):
    at = next((at for at, item in enumerate(statement) if item.text == "=" and item.kind == "mark"), 0)
    if at and at + 1 < len(statement):
        given = statement[at + 1 :]
        compared = next(c_like.calls(given, {"compare"}), None)
        name = statement[at - 1].text
        operation = "XSDFuncOp." in c_like.text(given) and not c_like.text(given).startswith("return")
        if operation:
            variables[name] = kept(given, variables)
        elif compared and c_like.text(given).startswith("NodeValue.compare("):
            variables[name] = [made(argument, variables) for argument in compared[1]]
        else:
            variables[name] = made(given, variables) or text_of(given, variables)[0]


def kept(items, variables):
    """The result of an operation."""
    try:
        return operations.Result(operations.operation(items, lambda given: made(given, variables)))
    except Unreadable:
        return operations.Result(None)


def pair(arguments, variables):
    return checked([made(argument, variables) for argument in arguments])


def checked(values):
    if len(values) != 2 or any(value is None or value.literal is None for value in values):
        raise Unreadable("compares values that are not made from a text or a number")
    return [value[:2] for value in values]


def note(reading, test, statement, variables):
    """Notes what an assertion says about literals. The result is false when it says nothing."""
    call, text = statement[0].text, c_like.text(statement)
    arguments = c_like.split(c_like.group(statement, 1)[0])
    if call.startswith(("check", "lex_decimal", "doTest", "doDateTimeTest")):
        helper(reading, test, call, arguments)
        return True
    if call in ("testCast", "testNoCast"):
        cast(reading, test, [c_like.string(argument) for argument in arguments])
        return True
    if call in ("testCompare", "testEval", "testDateTimeCast"):
        return operation(reading, test, call, arguments, variables)
    if call == "assertThrows" and (inner := next(c_like.calls(statement, {"testCompare"}), None)):
        return operation(reading, test, inner[0], inner[1], variables)
    if call in ("assertSameValueAs", "assertDiffer"):
        reading.relation(test, "equal" if call == "assertSameValueAs" else "unequal", *pair(arguments[-2:], variables))
        return True
    return question(reading, test, text, arguments, variables) or comparison(reading, test, call, statement, text, arguments, variables)


def helper(reading, test, call, arguments):
    """The functions of the tests that take a literal, and what they expect of it."""
    first = c_like.string(arguments[0])
    second = c_like.string(arguments[1]) if len(arguments) > 1 else None
    if call in ("doTestDecimalCanonicalize", "lex_decimal_canonical"):
        reading.literal(test, "decimal", first, canonical=second)
    elif call == "lex_decimal_value":
        reading.literal(test, "decimal", second, canonical=second)
    elif call == "lex_decimal_nodevalue":
        reading.literal(test, "decimal", first)
    elif call == "doDateTimeTest":
        reading.literal(test, "dateTime", second, canonical=second)
    else:
        writes = call == "checkSerialization" or call == "doTestRoundTrip" and arguments[2][0].text == "true"
        reading.literal(test, datatype_of(arguments[1]) or "?", first, call != "checkIllegalLiteral", first if writes else None)


def operation(reading, test, call, arguments, variables):
    """A comparison or a cast that is written in SPARQL, or the cast of one variable to the value of another."""
    if call == "testDateTimeCast":
        for value in [made(arguments[0], variables), made(arguments[2], variables)]:
            reading.literal(test, value.datatype, value.literal)
        return True
    if call == "testCompare":
        left, right = (TYPED.fullmatch(c_like.string(argument)).group(2, 1) for argument in arguments[:2])
        reading.relation(test, ORDER[arguments[2][-1].text.removeprefix("CMP_")], left, right)
        return True
    found = OPERATION.fullmatch(c_like.string(arguments[0]))
    if not found:
        raise Unreadable("compares in a way that says no single relation")
    left, sign, right = found.groups()
    sides = [TYPED.fullmatch(side) or re.fullmatch(r"([\d.]+e\d+)", side) for side in (left, right)]
    if None in sides:
        return False
    sides = [side.group(2, 1) if side.re is TYPED else ("double", side.group(1)) for side in sides]
    reading.relation(test, "equal" if (arguments[1][-1].text == "TRUE") == (sign == "=") else "unequal", *sides)
    return True


def question(reading, test, text, arguments, variables):
    """Whether a value has the datatype that it is made with, which it has when its literal is valid."""
    if valid := re.match(r"assert(True|False)\((!?)XSDDatatype\.XSD(\w+)\.isValidLiteral\((\w+)", text):
        value = variables.get(valid.group(4))
        if not isinstance(value, Made) or PRIMITIVE.get(value.datatype, value.datatype) != PRIMITIVE.get(valid.group(3), valid.group(3)):
            raise Unreadable("a literal of another datatype than the one that is asked")
        reading.literal(test, valid.group(3), value.literal, (valid.group(1) == "True") != bool(valid.group(2)))
        return True
    asked = re.match(r"assert(True|False)\((\w+)\.is(\w+)\(\)", text)
    value = variables.get(asked.group(2)) if asked else None
    if not isinstance(value, Made) or not value.is_text or value.literal is None or value.datatype not in QUESTIONS.get(asked.group(3), ()):
        return False
    reading.literal(test, value.datatype, value.literal, asked.group(1) == "True")
    return True


def comparison(reading, test, call, statement, text, arguments, variables):
    """The functions of Jena that compare values, and the texts that they are written as."""
    order = re.search(r"CMP_(\w+)", text)
    named = [variables[item.text] for argument in arguments[:2] for item in argument[:1] if isinstance(variables.get(item.text), list)]
    if found := next(c_like.calls(statement, {"compare"}), None):
        if order and call == "assertEquals":
            reading.relation(test, ORDER[order.group(1)], *pair(found[1], variables))
        elif "ExprNotComparableException" in text:
            reading.relation(test, "incomparable", *pair(found[1], variables))
        elif backwards := re.match(r"assertEquals\(1,(\w+)\.compare\((\w+)\)", text):
            reading.relation(test, "greater", *checked([variables.get(name) for name in backwards.groups()]))
        else:
            raise Unreadable("compares in a way that says no single relation")
        return True
    if order and named and call == "assertEquals":
        reading.relation(test, ORDER[order.group(1)], *checked(named[0]))
        return True
    if found := next(c_like.calls(statement, {"sameValueAs", "notSameValueAs", "equalsByValue", "notEqualsByValue"}), None):
        same = (call == "assertTrue") ^ found[0].startswith("not") ^ ("(!" in text)
        values = found[1]
        if len(values) == 1:
            values = [statement[2 + ("(!" in text) :][:1], *values]
        reading.relation(test, "equal" if same else "unequal", *pair(values, variables))
        return True
    if re.match(r"assertEquals\(\w+\.getDateTime\(\),\w+\.getDateTime\(\)", text):
        reading.relation(test, "equal", *pair(arguments[:2], variables))
        return True
    written = re.search(r"(\w+)\.(getValue\(\)\.toString|getLiteralValue\(\)\.toString|getLexicalForm)\(\)", c_like.text(arguments[1])) if len(arguments) > 1 else None
    value, canonical = variables.get(written.group(1)) if written else None, text_of(arguments[0], variables)[0]
    if call == "assertEquals" and isinstance(value, Made) and canonical is not None and (value.literal is None or "toString" in written.group(2)):
        # `toString` gives the canonical representation, and so does the literal of a value that is made from an object.
        reading.literal(test, value.datatype, canonical if value.literal is None else value.literal, canonical=canonical)
        return True
    return False


def cast(reading, test, texts):
    """The literals in a cast. A cast from a string that fails says that the text is no literal of the target."""
    found = CAST.fullmatch(texts[0])
    from_string = found and found.group(3) in (None, "^^xsd:string")
    if from_string:
        reading.literal(test, found.group(1), found.group(2), len(texts) == 2)
    elif len(texts) == 1:
        raise Unreadable("a cast that fails, because of the literal or of the value")
    literals = [literal for text in texts for literal in TYPED.findall(text)] if len(texts) == 2 else []
    if not literals and not from_string:
        raise Unreadable("a cast from a number to a number or a boolean")
    for literal, datatype in literals:
        reading.literal(test, datatype, literal)
