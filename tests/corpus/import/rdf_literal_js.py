"""rdf-literal.js: literals that are turned into JavaScript values, and the literals that values are turned into."""

import c_like
from vectors import XSD, Unreadable


def read(directory, reading):
    items = c_like.tokens((directory / "test/index-test.ts").read_text("utf-8"))
    for at, item in enumerate(items):
        if item.kind != "name" or item.text != "literal" or items[at + 1].text != "(":
            continue
        arguments, end = c_like.group(items, at + 1)
        parts = c_like.split(arguments)
        name = next((part.text for part in parts[-1] if part.kind == "string" and part.text.startswith(XSD)), None)
        test = f"index-test.ts:{item.line}"
        if len(parts) != 2 or name is None:
            reading.skip(test, "no datatype of XSD")
            continue
        # With `true` as its second argument `fromRdf` validates, and only then a refusal is thrown.
        after = c_like.text(items[end : end + 40])
        validates = after.startswith(",true)")
        throws = ".toThrow(" in after.split(";")[0]
        made = items[at - 4].text == "toEqual"
        try:
            if validates or made:
                reading.literal(test, name.removeprefix(XSD), c_like.string(parts[0]), not throws)
            else:
                reading.skip(test, "read without validation")
        except Unreadable as reason:
            reading.skip(test, reason)
