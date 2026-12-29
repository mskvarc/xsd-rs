"""RDFLib: the tables of ill-typed literals and of the classes for their values, and normal forms of `double` and `float`."""

import ast

from python_tests import Walker
from vectors import Unreadable


class TestWalker(Walker):
    """The assertions stand below the tables that they go through."""

    silent = (
        (r"ill_typed|lit\.value|literal\.value|assert lexical ==|str\(literal\)|literal == Literal\(lexical", "asked of every row of a table"),
        (r"\bresult\b|Not a number|raises\((TypeError|ValueError)\)", "asks for the result of an operation on values"),
        (r"", "about the class for literals and how it is written"),
    )


def rows(tree, columns):
    """The rows of the tables of `pytest.mark.parametrize` that have these columns."""
    for node in ast.walk(tree):
        if isinstance(node, ast.Call) and ast.unparse(node.func) == "pytest.mark.parametrize" and set(columns) <= set(names(node.args[0])):
            for row in (node.args[1].left if isinstance(node.args[1], ast.BinOp) else node.args[1]).elts:
                yield row.lineno, row.args if isinstance(row, ast.Call) else row.elts


def names(node):
    text = ast.literal_eval(node)
    return [part.strip() for part in text.split(",")] if isinstance(text, str) else text


def text(node):
    value = node.value if isinstance(node, ast.Constant) else None
    return value.decode("utf-8") if isinstance(value, bytes) else value


def datatype(node):
    name = ast.unparse(node)
    if not name.startswith("XSD."):
        raise Unreadable(f"{name} is no datatype of XSD")
    return name.removeprefix("XSD.")


def read(directory, reading):
    tests = directory / "test/test_literal"
    tree = ast.parse((tests / "test_literal.py").read_text("utf-8"))
    for line, (literal, name, ill_typed) in rows(tree, ["lexical", "datatype", "is_ill_typed"]):
        test = f"test_literal.py:{line}"
        try:
            reading.literal(test, datatype(name), text(literal), not text(ill_typed))
        except Unreadable as reason:
            reading.skip(test, reason)
    for line, (literal, name, value_class) in rows(tree, ["lexical", "literal_type", "value_cls"]):
        test = f"test_literal.py:{line}"
        if ast.unparse(value_class) == "None":
            reading.skip(test, "without a value, which a valid literal can be here too")
        else:
            reading.literal(test, datatype(name), text(literal))
    tree = ast.parse((tests / "test_special_doubles.py").read_text("utf-8"))
    for line, (made, lexical, *_) in rows(tree, ["literal", "lexical"]):
        test = f"test_special_doubles.py:{line}"
        given = {keyword.arg: keyword.value for keyword in made.keywords}
        if isinstance(text(made.args[0]) if made.args else None, str) and "datatype" in given and "normalize" not in given:
            name = datatype(given["datatype"])
            reading.literal(test, name, text(made.args[0]), canonical=text(lexical))
        else:
            reading.skip(test, "a value that is made from a number or changed by a method")
    for name in ("test_literal.py", "test_special_doubles.py"):
        TestWalker(tests / name, reading, lambda path: None).silence()
