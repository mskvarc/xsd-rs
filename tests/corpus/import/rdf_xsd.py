"""rdf-xsd: the Ruby specs of dates, durations, numbers, binaries and URIs."""

import re

from vectors import Unreadable

CLASSES = {
    "DateTimeStamp": "dateTimeStamp", "YearMonth": "gYearMonth", "Year": "gYear", "MonthDay": "gMonthDay", "Day": "gDay", "Month": "gMonth",
    "Duration": "duration", "YearMonthDuration": "yearMonthDuration", "DayTimeDuration": "dayTimeDuration", "HexBinary": "hexBinary",
    "Base64Binary": "base64Binary", "AnyURI": "anyURI",
}  # fmt: skip
DESCRIBED = re.compile(r"^ *describe RDF::Literal::(\w+) do$", re.MULTILINE)
WORDS = re.compile(r"^ *(\w*?)(in)?valid(?:_values)? = (?:%w\(jruby.*: )?%w\(([^)]*)\)$", re.MULTILINE)
STRINGS = re.compile(r'^ *base64_valid = \[(.*?)\]$', re.MULTILINE | re.DOTALL)
CANONICAL = re.compile(r'describe "#canonicalize" do\n *\{\n(.*?)\n *\}', re.DOTALL)
ENTRY = re.compile(r'"([^"]+)" *=> *"([^"]+)"')
MADE = r'RDF::Literal::(\w+)\.new\("([^"]+)"\)'
SAME = re.compile(rf"\[{MADE}, {MADE}\] => (true|false)")
ORDERED = re.compile(r'describe "#([<>])" do\n *\{\n(.*?)\n *\}', re.DOTALL)
ORDERED_ENTRY = re.compile(r'\["([^"]+)", "([^"]+)"\] => (true|false)')
# A case of a table, whose `value` is a text that is refused or written as `string`.
CASE = re.compile(r"""value: +['"]([^'"]+)['"],\n *(?:valid: (false)|string: '([^']+)')""")
NUMBER = re.compile(r'"(-?\d+)" => %w\(([^)]*)\)')
INTEGERS = """
nonPositiveInteger negativeInteger nonNegativeInteger positiveInteger long int short byte unsignedLong unsignedInt
unsignedShort unsignedByte
""".split()


def read(directory, reading):
    for name in ("any_uri_spec.rb", "binary_spec.rb", "date_spec.rb", "duration_spec.rb", "numeric_spec.rb"):
        text = (directory / "spec" / name).read_text("utf-8")

        def note(at, action, *arguments, **options):
            test = f"{name}:{text.count(chr(10), 0, at) + 1}"
            try:
                action(test, *arguments, **options)
            except Unreadable as reason:
                reading.skip(test, reason)

        if name == "numeric_spec.rb":
            for row in NUMBER.finditer(text):
                for datatype in INTEGERS:
                    note(row.start(), reading.literal, datatype, row.group(1), datatype in row.group(2).split())
            rest(reading, name, text)
            continue
        starts = [(match.start(), CLASSES[match.group(1)]) for match in DESCRIBED.finditer(text)]
        for (start, datatype), (end, _) in zip(starts, [*starts[1:], (len(text), None)]):
            part = text[start:end]
            for row in WORDS.finditer(part):
                for word in re.finditer(r"\S+", row.group(3)):
                    # The spec of the binaries compares the canonical form of each valid value with its upper case.
                    canonical = word.group().upper() if datatype == "hexBinary" and not row.group(2) else None
                    note(start + row.start(3) + word.start(), reading.literal, datatype, word.group(), not row.group(2), canonical)
            for row in STRINGS.finditer(part):
                for word in re.finditer(r'"([^"]*)"', row.group(1)):
                    note(start + row.start(1) + word.start(), reading.literal, datatype, word.group(1).replace("\\n", "\n"))
            for table in CANONICAL.finditer(part):
                for row in ENTRY.finditer(table.group(1)):
                    note(start + table.start(1) + row.start(), reading.literal, datatype, row.group(1), canonical=row.group(2))
            for row in CASE.finditer(part):
                note(start + row.start(), reading.literal, datatype, row.group(1), not row.group(2), row.group(3))
            for row in SAME.finditer(part):
                left, a, right, b, same = row.groups()
                pair = (CLASSES[left], a), (CLASSES[right], b)
                note(start + row.start(), reading.relation, "equal" if same == "true" else "unequal", *pair)
            for table in ORDERED.finditer(part):
                for row in ORDERED_ENTRY.finditer(table.group(2)):
                    kind = "less" if table.group(1) == "<" else "greater"
                    if row.group(3) == "true":
                        note(start + table.start(2) + row.start(), reading.relation, kind, (datatype, row.group(1)), (datatype, row.group(2)))
                    else:
                        reading.skip(f"{name}:{text.count(chr(10), 0, start + table.start(2) + row.start()) + 1}", "says that one value is not less, which leaves three relations")
        rest(reading, name, text)


def rest(reading, name, text):
    reasons = [
        (r"RDF::Literal::\w+,?$|described_class,?$|described_class }|Literal::\w+ }", "the class that belongs to a datatype"),
        (r":\w+ +=> ", "the datatype of a sum or a product"),
        (r"value: ", "a value that is made from numbers"),
        (r"=>", "asks for a part of a value, or for the result of an operation"),
    ]
    reading.rest(name, text, r"^\s*(\"[^\"]*\"|\[.*\]|:\w+) *=>.*[^{]$|^\s*value: ", reasons)
