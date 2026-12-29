"""The IANA language subtag registry: every registered tag and every registered subtag in the place that it is for."""

RECORD = "\n%%\n"


def read(directory, reading):
    for record in (directory / "language-subtag-registry").read_text("utf-8").split(RECORD)[1:]:
        fields = {}
        for line in record.splitlines():
            name, colon, value = line.partition(": ")
            if colon and not line.startswith(" "):
                fields.setdefault(name, value)
        tag = fields.get("Tag") or fields["Subtag"]
        test = f"{fields['Type']} {tag}"
        if ".." in tag:
            reading.skip(test, "a range of private subtags")
        elif "Tag" in fields or fields["Type"] == "language":
            reading.literal(test, "language", tag)
        else:
            reading.literal(test, "language", f"{fields.get('Prefix', 'und')}-{tag}")
