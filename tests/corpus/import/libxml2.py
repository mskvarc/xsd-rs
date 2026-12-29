"""libxml2: patterns with the texts that they match, and schema documents whose root element has a simple type."""

import re
import xml.etree.ElementTree as ElementTree

from patterns import check
from schema_types import XS, base_datatype, definition, literal_of
from vectors import Unreadable


def read(directory, reading):
    for path in sorted((directory / "result/regexp").iterdir()):
        if path.suffix != ".err":
            patterns(path, reading)
    for path in sorted((directory / "result/schemas").glob("*.err")):
        try:
            schema(directory / "test/schemas", path, reading)
        except Unreadable as reason:
            reading.skip(path.name, reason)


def patterns(path, reading):
    """A file with a line for each pattern, and below it a line for each text with `Ok` or `Fail`."""
    pattern = None
    for number, line in enumerate(path.read_text("utf-8").splitlines(), 1):
        test = f"{path.name}:{number}"
        try:
            if line.startswith("Regexp: "):
                pattern = {"base": "string", "facets": [["pattern", line.removeprefix("Regexp: ")]]}
            elif line.strip() == "failed to compile":
                reading.definition(test, pattern, False)
            elif match := re.fullmatch(r"(.*): (Ok|Fail)", line):
                # libxml2 has escapes of its own, such as `\f`.
                check(pattern["facets"][0][1])
                reading.literal(test, "string", match.group(1), match.group(2) == "Ok", definition=pattern)
            else:
                raise Unreadable("neither a pattern nor an answer")
        except Unreadable as reason:
            reading.skip(test, reason)


def schema(directory, path, reading):
    """`NAME_S_I.err` holds the errors of the instance `NAME_I.xml` under the schema `NAME_S.xsd`."""
    name, schema, instance = re.fullmatch(r"(.+)_(\d+)_(\d+)\.err", path.name).groups()
    document, data = directory / f"{name}_{schema}.xsd", directory / f"{name}_{instance}.xml"
    if not document.is_file() or not data.is_file():
        raise Unreadable("the schema or the instance has another name")
    try:
        root, element = ElementTree.parse(document).getroot(), ElementTree.parse(data).getroot()
    except ElementTree.ParseError:
        raise Unreadable("no well-formed document") from None
    errors = path.read_text("utf-8", "replace").strip()
    named = {node.get("name"): node for node in root.iterfind(f"{XS}simpleType")}
    declared = next((node for node in root.iterfind(f"{XS}element") if node.get("name") == element.tag.rpartition("}")[2]), None)
    if declared is None or len(element):
        raise Unreadable("the root element has no simple type")
    inline = declared.find(f"{XS}simpleType")
    if inline is None and declared.get("type", "").rpartition(":")[2] not in named:
        raise Unreadable("the root element has no simple type of its own")
    simple = definition(inline if inline is not None else named[declared.get("type").rpartition(":")[2]], named)
    if "Schemas parser error" in errors:
        reading.definition(path.name, simple, False)
        return
    if not errors.endswith(("validates", "fails to validate")):
        raise Unreadable("the result does not say whether the instance is valid")
    text = literal_of(simple, element.text or "")
    reading.literal(path.name, base_datatype(simple) or "string", text, errors.endswith(" validates"), definition=simple)
