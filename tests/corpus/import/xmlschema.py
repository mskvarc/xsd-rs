"""xmlschema: tests of the built-in datatypes and of simple types and facets in small schema documents."""

import ast
import re
import typing

import schema_types
from python_tests import Walker
from vectors import DATATYPES, PRIMITIVE, Unreadable, normalized

BUILT_IN = re.compile(r"self\.types\['(\w+)'\]\.(is_valid|decode|encode)")
NAMED = re.compile(r"\w+\.types\['([\w-]+)'\]\.(is_valid|validate|decode|encode|get_facet)")
CHANGED = "the test has changed the facets of the type"
CONSTANTS = {"decimal": (int,), "float": (float,), "double": (float,)}


def datatype_of(path):
    match = BUILT_IN.fullmatch(path)
    return match.group(1) if match and match.group(1) in DATATYPES else None


class Facet(typing.NamedTuple):
    """The check of one facet of a named type, and the definition of the type."""

    type: str
    definition: dict


class SchemaWalker(Walker):
    """A schema that is built from a text defines the simple types that later calls ask by name.

    The class for XSD 1.1 inherits the tests of the one for 1.0. A test that it overrides has another answer in 1.0.
    """

    edition = None
    silent = (
        (r"\.(white_space|variety|elem|value|patterns|documentation|root|xpath_default_namespace|parser|use_xpath3)\b|get_annotation|is_empty\(|\blen\(|maps\.", "asks for a property of a type or a facet"),
        (r"assertIsNot\(\w*facet", "asks whether two types share a facet"),
        (r"\bfacet\w*\((None|\[|float\()|\.encode(, |\()(-?\d|True)", "about a value of Python that is no text"),
        (r"\b(min|max)_length_facet\(", "about a type of a schema document in another file"),
        (r"\bfacet(\(|, )'", "about a class whose patterns match a part of the text"),
        (r"\.all_errors", "asks for an error of the function or for its text"),
        (r"IndexError", "asks for an annotation"),
    )

    def run(self):
        self.block([part for part in self.tree.body if isinstance(part, ast.Assign)], {}, False)
        functions = self.functions()
        for at, part in enumerate(functions):
            self.edition = "1.0" if any(part.name == later.name for later in functions[at + 1 :]) else None
            self.block(part.body, {}, False)
        self.silence()

    def edition_of(self, path):
        return self.edition

    def block(self, statements, names, fails):
        for at, statement in enumerate(statements):
            for node in ast.walk(statement) if isinstance(statement, (ast.Expr, ast.Assign)) else []:
                if getattr(getattr(node, "func", None), "attr", None) in ("schema_class", "check_schema", "get_schema") and node.args:
                    self.build(node, names, fails or self.has_errors(node, statements[at + 1 :]))
            if (changed := self.changed(statement, names)) and names.get("types of the schema"):
                names["types of the schema"] = names["types of the schema"] | {changed.type: CHANGED}
            super().block([statement], names, fails)

    def has_errors(self, node, following):
        """Whether the test goes on with the errors that a lax call collects instead of raising them."""
        if not any(keyword.arg == "validation" for keyword in node.keywords):
            return False
        for statement in following:
            if "schema.all_errors" in ast.unparse(statement):
                return True
            if isinstance(statement, ast.Assign) and ast.unparse(statement.targets[0]) == "schema":
                return False
        return False

    def changed(self, statement, names):
        """The facet whose values a statement changes."""
        if isinstance(statement, ast.Expr) and isinstance(statement.value, ast.Call) and isinstance(statement.value.func, ast.Attribute):
            target = statement.value.func.value if statement.value.func.attr in ("append", "pop") else None
        else:
            targets = statement.targets if isinstance(statement, (ast.Assign, ast.Delete)) else []
            target = targets[0].value if targets and isinstance(targets[0], ast.Subscript) else None
        facet = names.get(target.id) if isinstance(target, ast.Name) else None
        return facet if isinstance(facet, Facet) else None

    def build(self, node, names, refused):
        text = self.value(node.args[0], names)
        refused = refused or "XMLSchemaParseError" in [getattr(part, "id", None) for part in node.args]
        if isinstance(text, str) and "<xs:schema" not in text:
            text = f'<xs:schema xmlns:xs="{schema_types.XS[1:-1]}">{text}</xs:schema>'
        if any(keyword.arg == "use_xpath3" for keyword in node.keywords):
            self.reading.skip(f"{self.name}:{node.lineno}", "an assertion of XPath 3")
        elif isinstance(text, str) and "simpleType" in text:
            self.note(node.lineno, lambda test: self.schema(test, text, refused, names))

    def schema(self, test, text, refused, names):
        types = schema_types.simple_types(text)
        names["types of the schema"] = {} if refused else types
        names["elements of the schema"] = {} if refused else schema_types.elements(text)
        context = names["declarations of the schema"] = schema_types.declarations(text)
        if refused:
            last = list(types.values())[-1]
            inner = list(schema_types.bases(last))
            if not schema_types.only_simple_types(text) or any(other not in inner for other in types.values()):
                raise Unreadable("the schema has several definitions, and does not say which one is at fault")
            self.reading.definition(test, last, False, context=context if schema_types.names_things(last) else None)
        elif schema_types.only_simple_types(text):
            for definition in types.values():
                self.reading.definition(test, definition, True, context=context if schema_types.names_things(definition) else None)

    def value(self, node, names):
        if isinstance(node, ast.Call):
            named = NAMED.fullmatch(self.path(node.func, names))
            definition = names.get("types of the schema", {}).get(named.group(1)) if named and named.group(2) == "get_facet" else None
            if definition:
                return Facet(named.group(1), definition)
            if ast.unparse(node.func) == "decimal.Decimal":
                return self.value(node.args[0], names)
        return super().value(node, names)

    def asked(self, node, names, valid):
        """The definition and the literal that a call asks about, when a named type, an element or a facet of the schema is called."""
        function = ast.unparse(node.func)
        facet = self.value(node.func, names) if isinstance(node.func, (ast.Name, ast.Call)) else None
        if function in ("schema.is_valid", "schema.validate") and names.get("elements of the schema"):
            element = self.value(node.args[0], names)
            name, content = re.fullmatch(r"<(\w+)>(.*)</\w+>", element, re.DOTALL).groups()
            return schema_types.literal_of(names["elements of the schema"][name], content), names["elements of the schema"][name]
        named = NAMED.fullmatch(self.path(node.func, names))
        if named and named.group(2) != "get_facet" and not BUILT_IN.fullmatch(named.group()):
            definition, text = names.get("types of the schema", {}).get(named.group(1)), self.value(node.args[0], names)
            if definition is None or not isinstance(text, str):
                return None
            if definition == CHANGED:
                raise Unreadable(CHANGED)
            return schema_types.literal_of(definition, text), definition
        if isinstance(facet, Facet):
            return self.checked(facet, self.value(node.args[0], names), valid), facet.definition
        return None

    def checked(self, facet, value, valid):
        """The literal that the check of a facet takes. It takes a value of Python, which stands for one literal at least."""
        definition = facet.definition
        if definition == CHANGED:
            raise Unreadable(CHANGED)
        base, name = definition.get("base"), definition.get("facets", [[None]])[0][0]
        if name == "whiteSpace":
            raise Unreadable("the facet whiteSpace changes a text and refuses none")
        if isinstance(value, str):
            literal = value
        elif type(value) in CONSTANTS.get(PRIMITIVE.get(base, base) if isinstance(base, str) else None, ()):
            literal = str(value)
        else:
            raise Unreadable("the check of a facet for a value of Python that is no text")
        # What the check of one facet refuses is invalid. What it takes is valid when nothing else decides.
        if valid and (base not in ("string", "integer", "decimal", "double") or name != "enumeration" and len(definition["facets"]) != 1):
            raise Unreadable("the check of one facet does not look at the base type")
        return literal

    def answer(self, node, names, valid):
        """Notes the answer to a call about a type of the schema, and says whether the call is one."""
        found = []
        def note(test):
            found.extend(self.asked(node, names, valid) or [])
            if found:
                text, definition = found
                base = schema_types.base_datatype(definition) or "string"
                context = names["declarations of the schema"] if schema_types.names_things(definition) else None
                self.reading.literal(test, base, text, valid, definition=definition, edition=self.edition, context=context)

        before = len(self.reading.unread)
        self.note(node.lineno, note)
        return bool(found) or len(self.reading.unread) > before

    def expression(self, node, names, fails):
        name = node.func.attr if isinstance(node, ast.Call) and isinstance(node.func, ast.Attribute) else None
        first = node.args[0] if isinstance(node, ast.Call) and node.args else None
        if name == "assertRaises" and len(node.args) > 2:
            call = ast.copy_location(ast.Call(node.args[1], node.args[2:], []), node)
            if self.answer(call, names, False):
                return
        elif name == "assertIsNone" and isinstance(first, ast.Call) or name == "assertEqual" and isinstance(first, ast.Call) and not fails:
            if self.answer(first, names, True):
                return
        elif fails and isinstance(node, ast.Call) and self.answer(node, names, False):
            return
        elif not fails and (written := self.written(node, names)):
            self.note(node.lineno, lambda test: self.reading.literal(test, *written, edition=self.edition))
            return
        super().expression(node, names, fails)

    def written(self, node, names):
        """The datatype and the text of an assertion that a value of Python is encoded as the text."""
        name = node.func.attr if isinstance(node, ast.Call) and isinstance(node.func, ast.Attribute) else None
        sides = node.args[:2] if name == "assertEqual" else []
        if name == "assertTrue" and isinstance(node.args[0], ast.Compare):
            sides = [node.args[0].left, *node.args[0].comparators]
        if len(sides) != 2 or not isinstance(sides[0], ast.Call) or not self.path(sides[0].func, names).endswith(".encode"):
            return None
        datatype, given, text = datatype_of(self.path(sides[0].func, names)), self.value(sides[0].args[0], names), self.value(sides[1], names)
        return (datatype, text) if datatype and isinstance(text, str) and not isinstance(given, str) else None

    def truth(self, node, expected, names, fails):
        if not (isinstance(node, ast.Call) and self.answer(node, names, expected)):
            super().truth(node, expected, names, fails)


def read(directory, reading):
    tests = directory / "tests/validators"
    # A type decodes the content of an element, so the whitespace of the text is processed first.
    for name in ("test_builtins.py", "test_facets.py", "test_simple_types.py"):
        SchemaWalker(tests / name, reading, datatype_of, predicates=(".is_valid",), prepare=normalized).run()
