"""jing-trang: `xsdtest.xml`, a list of literals for each datatype with classes of equal values, order and lengths."""

import re
import xml.etree.ElementTree as ElementTree

from vectors import Unreadable

# The texts are written as the content of an element, and jing processes their whitespace first.
NORMALIZES = True


def declared(element, bindings):
    """What the element declares for a literal inside it, for the datatypes that depend on it."""
    entities = re.findall(r"<!ENTITY (\S+) ", element.get("internalSubset", ""))
    prefix, _, local = (element.text or "").strip().rpartition(":")
    # jing does not look for the declaration of a notation. A name that it accepts is one where the notation is declared.
    notation = {"notations": [[bindings.get(prefix), local]]} if element.tag == "valid" else {}
    return {
        "QName": {"namespaces": bindings}, "NOTATION": {"namespaces": bindings, **notation}, "ENTITY": {"entities": entities},
        "ENTITIES": {"entities": entities},
    }  # fmt: skip


def read(directory, reading):
    bindings, pending, counters = {}, {}, {}
    datatype = None
    values = []
    for event, item in ElementTree.iterparse(directory / "mod/xsd-datatype/test/xsdtest.xml", ("start", "end", "start-ns")):
        if event == "start-ns":
            pending[item[0]] = item[1]
            continue
        if event == "start":
            if pending:
                bindings, pending = pending, {}
            elif item.tag in ("valid", "invalid", "equiv", "datatype"):
                bindings = {}
            if item.tag == "datatype":
                datatype, counters = item.get("name"), {}
            continue
        counters[item.tag] = counters.get(item.tag, 0) + 1
        test = f"{datatype}/{item.tag}[{counters[item.tag]}]"
        text = item.text or ""
        context = declared(item, bindings).get(datatype)
        try:
            if item.tag in ("valid", "invalid"):
                reading.literal(test, datatype, text, item.tag == "valid", context=context)
            elif item.tag == "length":
                reading.literal(test, datatype, text, definition={"base": datatype, "facets": [["length", item.get("value")]]})
            elif item.tag == "value":
                values.append(text)
            elif item.tag == "class":
                first, *others = values[-len(item):]
                for other in others or [first]:
                    reading.relation(test, "equal", (datatype, first), (datatype, other), context=context)
            elif item.tag in ("lessThan", "incomparable"):
                left, right = values[-2:]
                reading.relation(test, "less" if item.tag == "lessThan" else "incomparable", (datatype, left), (datatype, right))
            elif item.tag == "equiv":
                firsts = [group[0].text or "" for group in item]
                for at, left in enumerate(firsts):
                    for right in firsts[at + 1 :]:
                        reading.relation(test, "unequal", (datatype, left), (datatype, right), context=context)
        except Unreadable as reason:
            reading.skip(test, reason)
