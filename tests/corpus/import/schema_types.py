"""Turns the simple type definitions of a small schema document into the definitions of the vectors."""

import io
import re
import xml.etree.ElementTree as ElementTree

from vectors import DATATYPES, Unreadable, normalized

XS = "{http://www.w3.org/2001/XMLSchema}"
FACETS = """
length minLength maxLength pattern enumeration whiteSpace maxInclusive maxExclusive minExclusive minInclusive totalDigits
fractionDigits assertion explicitTimezone
""".split()
# A name with a prefix in a test of XPath, and no axis.
PREFIX = re.compile(r"\b[A-Za-z_][\w.-]*:[A-Za-z_]")


def simple_types(text):
    """The definition of each named simple type of a schema document, in document order."""
    try:
        root = ElementTree.fromstring(text)
    except ElementTree.ParseError as fault:
        raise Unreadable(f"no XML document, {fault}") from None
    named = {node.get("name"): node for node in root.iterfind(f"{XS}simpleType")}
    return {name: definition(node, named) for name, node in named.items()}


def elements(text):
    """The definition of each global element of a schema document that has a simple type of its own."""
    root = ElementTree.fromstring(text)
    named = {node.get("name"): node for node in root.iterfind(f"{XS}simpleType")}
    found = {}
    for node in root.iterfind(f"{XS}element"):
        inline, name = node.find(f"{XS}simpleType"), node.get("type", "").rpartition(":")[2]
        if inline is not None or name in named:
            found[node.get("name")] = definition(named[name] if inline is None else inline, named)
    return found


def declarations(text):
    """What a schema document declares for the names in it, as the context of a vector."""
    events = ElementTree.iterparse(io.BytesIO(text.encode()), ("start-ns", "start"))
    namespaces, notations, target = {}, [], None
    for event, item in events:
        if event == "start-ns":
            namespaces[item[0]] = item[1]
        elif item.tag == f"{XS}schema":
            target = item.get("targetNamespace")
        elif item.tag == f"{XS}notation":
            notations.append([target, item.get("name")])
    return {"namespaces": namespaces, "notations": notations}


def names_things(definition):
    """Whether a facet of the definition holds a name whose meaning depends on the declarations around it."""
    facets = [(base_datatype(part), *facet[:2]) for part in bases(definition) for facet in part.get("facets", [])]
    return any(name == "enumeration" and base in ("QName", "NOTATION") or name == "assertion" and PREFIX.search(value) for base, name, value in facets)


def only_simple_types(text):
    """Whether the schema document holds nothing but simple types and elements that use them."""
    return all(node.tag in (XS + "simpleType", XS + "element") and not len(node) or node.tag == XS + "simpleType" for node in ElementTree.fromstring(text))


def reference(name, named):
    local = name.rpartition(":")[2]
    if local in named:
        return definition(named[local], named)
    if local not in DATATYPES:
        raise Unreadable(f"the type {name} is not defined")
    return local


def definition(node, named):
    """A definition as the vectors write it. A name of a user-defined datatype is replaced by the definition itself."""
    variety = next(child for child in node if child.tag != XS + "annotation")
    inner = [definition(child, named) for child in variety.iterfind(f"{XS}simpleType")]
    if variety.tag == XS + "list":
        return {"item": inner[0] if inner else reference(variety.get("itemType"), named)}
    if variety.tag == XS + "union":
        return {"members": [reference(name, named) for name in variety.get("memberTypes", "").split()] + inner}
    facets = []
    for child in variety:
        name = child.tag.removeprefix(XS)
        if name in FACETS:
            value = child.get("test") if name == "assertion" else child.get("value")
            if value is None:
                raise Unreadable(f"the facet {name} has no value")
            facets.append([name, value, "fixed"] if child.get("fixed") in ("true", "1") else [name, value])
        elif name not in ("annotation", "simpleType"):
            raise Unreadable(f"{name} is no facet")
    return {"base": inner[0] if inner else reference(variety.get("base"), named), "facets": facets}


def base_datatype(definition):
    """The built-in datatype that a restriction starts from, or None for a list and a union."""
    while isinstance(definition, dict):
        definition = definition.get("base")
    return definition


def literal_of(definition, text):
    """The literal that the content of an element is under a definition, after the whitespace processing that applies."""
    while isinstance(definition, dict):
        for facet in definition.get("facets", []):
            if facet[0] == "whiteSpace":
                return normalized({"preserve": "string", "replace": "normalizedString", "collapse": "token"}[facet[1]], text)
        definition = definition.get("base", "token")
    return normalized(definition, text)


def bases(definition):
    """The definition and everything it is made from."""
    if isinstance(definition, dict):
        yield definition
        for part in [definition.get("base"), definition.get("item"), *definition.get("members", [])]:
            yield from bases(part)
