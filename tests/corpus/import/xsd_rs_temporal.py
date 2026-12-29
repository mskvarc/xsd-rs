"""The dates, times and durations of the vectors written for this crate."""

import itertools

# The digit one of scripts other than Latin. The other digits stand around it.
OTHER_DIGITS = [
    chr(code) for code in (0x661, 0x6F1, 0x7C1, 0x967, 0x9E7, 0xA67, 0xAE7, 0xB67, 0xBE7, 0xC67, 0xCE7, 0xD67, 0xE51, 0xED1, 0xF21, 0x1041, 0x17E1,
    0x1811, 0x1947, 0x1B51, 0x1C41, 0xA621, 0xA8D1, 0xFF11, 0x104A1, 0x1D7CF, 0x1D7D9)
]  # fmt: skip
YEARS = ("2000", "0000", "0001", "-0001", "1999", "9999", "10000", "-9999", "-12345", "2024")
# Offsets and their canonical forms.
OFFSETS = {
    "": "", "Z": "Z", "+00:00": "Z", "-00:00": "Z", "+01:00": "+01:00", "-05:30": "-05:30", "+13:59": "+13:59", "-13:59": "-13:59", "+14:00": "+14:00",
    "-14:00": "-14:00",
}  # fmt: skip
TIMES = {"00:00:00": "00:00:00", "23:59:59": "23:59:59", "12:30:05.5": "12:30:05.5", "01:02:03.1200": "01:02:03.12", "07:08:09.000": "07:08:09", "19:20:30": "19:20:30"}
SHORT = {"2": (28, 29), "4": (30,), "6": (30,), "9": (30,), "11": (30,)}

# Fragments with one fault, and the rule that refuses each.
BAD_YEARS = [("TM-9", year) for year in ("", "-", "200", "02000", "+2000", "--2000", "20 00", "2OOO", "\u0662\u0660\u0660\u0660", "00000", "-00001", "2.00")]
BAD_MONTHS = [("TM-11", month) for month in ("00", "13", "1", "001", "20", "99", "-1", "", "\u0660\u0661")]
BAD_DAYS = [("TM-11", day) for day in ("00", "32", "1", "001", "40", "99", "-1", "", "\u0660\u0661")]
BAD_TIMES = [("TM-11", time) for time in ("25:00:00", "1:00:00", "001:00:00", "12:60:00", "12:0:00", "12:000:00", "12:99:00", "-1:00:00", "12:00", "12", "", "120000")]
BAD_TIMES += [("TM-12", time) for time in ("12:00:60", "12:00:61", "12:00:0", "12:00:000", "12:00:00.", "12:00:.5", "12:00:00,5", "12:00:00.5.5", "12:00:00.-5", "12:00:99")]
BAD_TIMES += [("TM-13", time) for time in ("24:00:01", "24:01:00", "24:00:00.1", "24:00:00.", "24:00", "24:59:59", "24:00:00.000001")]
BAD_OFFSETS = [
    ("TM-14", offset) for offset in ("z", "+14:01", "-14:01", "+14:59", "+15:00", "-24:00", "+1:00", "+001:00", "+01:0", "+01:60", "+0100", "+01", "01:00", "+", "ZZ", "Z+01:00",
    " Z", "UTC", "GMT", "+01:00:00", "[UTC]", "\u221201:00", " ", "\n")
]  # fmt: skip

DATATYPES = {
    "dateTime": ("{y}-{m}-{d}T{t}", "DT-2", "DT-6"), "dateTimeStamp": ("{y}-{m}-{d}T{t}", "DTS-2", "DTS-3"), "date": ("{y}-{m}-{d}", "DATE-2", "DATE-4"),
    "time": ("{t}", "TIME-2", "TIME-5"), "gYearMonth": ("{y}-{m}", "GYM-2", "GYM-3"), "gYear": ("{y}", "GY-2", "GY-3"), "gMonthDay": ("--{m}-{d}", "GMD-3", "GMD-4"),
    "gDay": ("---{d}", "GD-2", "GD-3"), "gMonth": ("--{m}", "GM-2", "GM-3"),
}  # fmt: skip


def write(note, relation):
    for datatype, (template, lexical, canonical) in DATATYPES.items():
        moments(note, datatype, template, lexical, canonical)
    ends_of_day(note)
    days_of_month(note)
    durations(note)
    relations(relation)


def moments(note, datatype, template, lexical, canonical):
    months, days = ("01", "02", "06", "12"), ("01", "09", "15", "28")
    if "{y}" not in template:
        months, days = tuple(f"{month:02}" for month in range(1, 13)), tuple(f"{day:02}" for day in range(1, 29))
    parts = {"{y}": YEARS, "{m}": months, "{d}": days, "{t}": tuple(TIMES)}
    used = [name for name in parts if name in template]
    offsets = [offset for offset in OFFSETS if offset or datatype != "dateTimeStamp"]
    step = {"dateTime": 29, "dateTimeStamp": 29, "date": 5, "gMonthDay": 11}.get(datatype, 1)
    choices = [*itertools.product(*(parts[name] for name in used), offsets)]
    if datatype in ("time", "gYear", "gMonth"):
        # These have few fragments, so more offsets make up for it.
        choices += [(*choice, f"{sign}{hour:02}:15") for choice in itertools.product(*(parts[name][:3] for name in used)) for sign in "+-" for hour in range(1, 14)]
        choices += [(*choice, f"+{hour:02}:45") for choice in itertools.product(*(parts[name][3:5] for name in used)) for hour in range(1, 14)]
    for *values, offset in choices[::step]:
        literal, written = template, template
        for name, value in zip(used, values):
            literal, written = literal.replace(name, value), written.replace(name, TIMES.get(value, value))
        note(datatype, canonical, [(literal + offset, written + OFFSETS.get(offset, offset))])

    good = {"{y}": ("2000", "-0044", "12345", "0001", "1776"), "{m}": ("02", "10", "07", "12", "09"), "{d}": ("03", "28", "11", "20", "09"), "{t}": ("12:00:00", "00:00:00.5", "23:59:59")}
    bad = {"{y}": BAD_YEARS, "{m}": BAD_MONTHS, "{d}": BAD_DAYS, "{t}": BAD_TIMES}
    suffixes = ("Z", "+01:00", "-14:00") if datatype == "dateTimeStamp" else ("", "Z", "+01:00", "-14:00")
    bases = [*itertools.product(*(good[name] for name in used))]
    for name, base, suffix in itertools.product(used, bases[: 2 if len(used) > 1 else 5], suffixes):
        for rule, fault in bad[name]:
            text = template
            for other, value in zip(used, base):
                text = text.replace(other, fault if other == name else value)
            note(datatype, rule, [text + suffix], False)
    for base, (rule, offset) in itertools.product(bases[:8], BAD_OFFSETS):
        note(datatype, rule, [fill(template, used, base) + offset], False)
    whole = fill(template, used, bases[0]) + suffixes[0]
    first = next(digit for digit in whole if digit.isdigit())
    note(datatype, "DEC-4", (whole.replace(first, chr(ord(one) - 1 + int(first)), count) for one in OTHER_DIGITS for count in (1, -1)), False)
    around = (f" {whole}", f"{whole} ", f"\t{whole}", f"+{whole}", f"{whole}/{whole}")
    note(datatype, lexical, ["", *around, whole.replace("-", "/", 1) if "-" in whole else "12.00.00", "now", "foo"], False)
    if datatype == "dateTimeStamp":
        note(datatype, lexical, (fill(template, used, base) for base in bases), False)
        note(datatype, lexical, (f"{year}-06-15T{time}" for year, time in itertools.product(YEARS, TIMES)), False)
    if "T" in template:
        note(datatype, "DT-3", ("2000-01-01 12:00:00Z", "2000-01-01t12:00:00Z", "2000-01-01T12:00:00 Z", "20000101T120000Z", "2000-01-01", "2000-01-01TZ", "2000-1-1T12:00:00Z"), False)
    if datatype == "gMonth":
        note(datatype, lexical, (f"--{month:02}--{offset}" for month in range(1, 13) for offset in ("", "Z", "+01:00")), False)


def fill(template, used, values):
    for name, value in zip(used, values):
        template = template.replace(name, value)
    return template


def ends_of_day(note):
    pairs = {
        "1999-12-31T24:00:00": "2000-01-01T00:00:00", "2000-02-28T24:00:00": "2000-02-29T00:00:00", "2001-02-28T24:00:00": "2001-03-01T00:00:00",
        "2000-02-29T24:00:00": "2000-03-01T00:00:00", "-0001-12-31T24:00:00": "0000-01-01T00:00:00", "9999-12-31T24:00:00.000": "10000-01-01T00:00:00",
        "2002-04-30T24:00:00": "2002-05-01T00:00:00",
    }  # fmt: skip
    note("dateTime", "DT-5", pairs.items())
    note("dateTimeStamp", "DTS-3", ((f"{literal}Z", f"{canonical}Z") for literal, canonical in pairs.items()))
    note("time", "TIME-5", (("24:00:00", "00:00:00"), ("24:00:00.0", "00:00:00"), ("24:00:00Z", "00:00:00Z"), ("24:00:00.000-05:00", "00:00:00-05:00")))


def days_of_month(note):
    leap, common = ("2000", "2004", "0000", "-0004", "-0400", "2400", "10000"), ("1900", "2001", "2100", "-0001", "-0100", "-0003", "10001")
    for datatype, after in (("dateTime", "T12:00:00"), ("dateTimeStamp", "T12:00:00Z"), ("date", "")):
        note(datatype, "TM-5", (f"{year}-02-29{after}" for year in leap))
        note(datatype, "TM-18", (f"{year}-02-29{after}" for year in common), False)
        note(datatype, "TM-18", (f"{year}-{month}{after}" for year in (*leap, *common) for month in ("02-30", "02-31", "04-31", "06-31", "09-31", "11-31")), False)
        note(datatype, "TM-5", (f"2001-{month:02}-{31 if month in (1, 3, 5, 7, 8, 10, 12) else 28 if month == 2 else 30}{after}" for month in range(1, 13)))
    note("gMonthDay", "GMD-2", ("--02-29", "--04-30", "--06-30", "--09-30", "--11-30", "--01-31", "--12-31", "--02-29Z"))
    note("gMonthDay", "GMD-2", (f"--{day}{offset}" for day in ("02-30", "02-31", "04-31", "06-31", "09-31", "11-31") for offset in OFFSETS), False)


def durations(note):
    dates = [f"{years}{months}" for years in ("", "1Y", "20Y", "999Y") for months in ("", "1M", "11M")]
    days = ("", "1D", "45D")
    times = [f"{hours}{minutes}{seconds}" for hours in ("", "1H", "23H") for minutes in ("", "1M", "59M") for seconds in ("", "1S", "59S", "0.5S", "12.345S")]
    for minus, date, day, time in [*itertools.product(("", "-"), dates, days, times)][::5]:
        if date or day or time:
            literal = f"{minus}P{date}{day}{'T' * bool(time)}{time}"
            note("duration", "DUR-8", [(literal, literal)])
    for minus, day, time in itertools.product(("", "-"), days, times):
        if day or time:
            literal = f"{minus}P{day}{'T' * bool(time)}{time}"
            note("dayTimeDuration", "DTD-4", [(literal, literal)])
    for minus, years, months in itertools.product(("", "-"), range(0, 12, 2), range(12)):
        if years or months:
            written = f"{minus}P{f'{years}Y' if years else ''}{f'{months}M' if months else ''}"
            note("yearMonthDuration", "YMD-4", [(written, written), (f"{minus}P{years * 12 + months}M", written), (f"{minus}P0{years}Y00{months}M", written)])
    carried = {
        "PT24H": "P1D", "PT60S": "PT1M", "PT60M": "PT1H", "PT86400S": "P1D", "PT90061.50S": "P1DT1H1M1.5S", "-PT3600S": "-PT1H", "P0D": "PT0S", "-PT0S": "PT0S",
        "PT0.0S": "PT0S", "P01DT001H": "P1DT1H", "PT100M": "PT1H40M", "P1DT24H": "P2D",
    }  # fmt: skip
    note("dayTimeDuration", "DUR-10", carried.items())
    note("duration", "DUR-10", carried.items())
    note("duration", "DUR-9", (("P12M", "P1Y"), ("P13M", "P1Y1M"), ("-P24M", "-P2Y"), ("P0Y0M0DT0H0M0S", "PT0S"), ("P0Y", "PT0S"), ("P1Y0M0D", "P1Y"), ("P1Y12M", "P2Y")))
    note("yearMonthDuration", "YMD-5", (("P0M", "P0M"), ("P0Y", "P0M"), ("-P0M", "P0M"), ("-P0Y0M", "P0M")))

    fields = [(1, "Y"), (22, "M"), (3, "D"), (4, "H"), (55, "M"), (6, "S")]
    for number in ("1", "12", "007", "300"):
        broken = {
            "DUR-4": (f"{number}Y", f"P{number}", f"P{number}S", f"P{number}H", f"PT{number}Y", f"PT{number}D", f"P-{number}Y", f"+P{number}Y", f"P+{number}Y", f"--P{number}Y",
                      f"p{number}Y", f"P{number}y", f"P{number}YT", f"P{number}DT", f"P{number}M{number}Y", f"P{number}D{number}M", f"PT{number}M{number}H", f"PT{number}S{number}M",
                      f"P{number}Y{number}Y", f"PT{number}H{number}H", f"P{number}Y{number}H", f"PT{number}HT{number}M", f"P {number}Y", f"P{number} Y", f" P{number}Y", f"P{number}Y ",
                      f"P{number}W", f"P{number}Y,{number}M", f"-P-{number}D", f"PT-{number}S", f"P{number}DT-{number}H", f"P{number}Y\n", f"P\uff11Y{number}M", f"P{number}Y{number}"),
            "DUR-5": (f"PT{number}.S", f"PT.{number}S", f"P{number}.5Y", f"P{number}.5M", f"P{number}.5D", f"PT{number}.5H", f"PT{number}.5M", f"PT{number}.5.5S", f"PT{number},5S",
                      f"PT{number}.S1", f"PT{number}E1S"),
        }  # fmt: skip
        for rule, literals in broken.items():
            for datatype in ("duration", "yearMonthDuration", "dayTimeDuration"):
                note(datatype, rule, literals, False)
    for datatype in ("duration", "yearMonthDuration", "dayTimeDuration"):
        note(datatype, "DUR-4", ("", "P", "-P", "PT", "-PT", "T", "Y", "P0", "PT0", "-", "P1Y1", "duration"), False)
    # Every order of two or three fields but the right one.
    for count in (2, 3):
        for order in itertools.permutations(range(6), count):
            if list(order) != sorted(order):
                date = "".join(f"{fields[at][0]}{fields[at][1]}" for at in order if at < 3)
                time = "".join(f"{fields[at][0]}{fields[at][1]}" for at in order if at >= 3)
                wrong = [part for part in ([at for at in order if at < 3], [at for at in order if at >= 3]) if part != sorted(part)]
                if wrong:
                    note("duration", "DUR-4", [f"P{date}{'T' * bool(time)}{time}"], False)
    note("yearMonthDuration", "YMD-2", (f"P{date}{day}{'T' * bool(time)}{time}" for date in dates[:4] for day in days for time in times[:20:2] if day or time), False)
    note("dayTimeDuration", "DTD-2", (f"P{date}{day}{'T' * bool(time)}{time}" for date in dates[1:9] for day in days for time in times[:20:3]), False)


def relations(relation):
    """The examples that the standard gives, and pairs worked out by hand from the rule."""
    def note(rule, datatype, text):
        for line in text.split(","):
            left, sign, right = line.split()
            kinds = {"<": "less", ">": "greater", "=": "identical", "~": "equal", "<>": "incomparable"}
            relation(rule, kinds[sign], (datatype, left), (datatype, right))
            if sign == "~":
                relation(rule, "distinct", (datatype, left), (datatype, right))

    note("DUR-14", "duration", "P1Y > P364D, P1Y <> P365D, P1Y <> P366D, P1Y < P367D, P1M > P27D, P1M <> P28D, P1M <> P29D, P1M <> P30D, P1M <> P31D, P1M < P32D")
    note("DUR-14", "duration", "P5M > P149D, P5M <> P150D, P5M <> P151D, P5M <> P152D, P5M <> P153D, P5M < P154D, P1Y2M3DT4H5M6S < P1Y2M3DT4H5M6.1S, -P1M <> -P30D")
    note("DUR-13", "duration", "P1Y = P12M, P1D = PT24H, PT60S = PT1M, -PT0S = PT0S, P0M = PT0S")
    note("YMD-6", "yearMonthDuration", "P1Y < P13M, P12M = P1Y, -P1M < P0M, P2Y > P23M")
    note("DTD-5", "dayTimeDuration", "P1D < PT25H, PT24H = P1D, -PT1S < PT0S, PT0.5S < PT0.51S")
    note("DT-8", "dateTime", "2002-10-10T12:00:00-05:00 ~ 2002-10-10T17:00:00Z, 2002-10-10T12:00:00-05:00 > 2002-10-10T12:00:00Z")
    note("TM-26", "dateTime", "2000-01-15T00:00:00 < 2000-02-15T00:00:00, 2000-01-15T12:00:00 < 2000-01-16T12:00:00Z, 2000-01-01T12:00:00 <> 1999-12-31T23:00:00Z")
    note("TM-26", "dateTime", "2000-01-16T12:00:00 <> 2000-01-16T12:00:00Z, 2000-01-16T00:00:00 <> 2000-01-16T12:00:00Z, 2002-04-02T12:00:00 <> 2002-04-02T23:00:00+06:00")
    note("DT-5", "dateTime", "1999-12-31T24:00:00 = 2000-01-01T00:00:00")
    note("DATE-5", "date", "2000-01-01+13:00 ~ 1999-12-31-11:00, 2000-01-01 < 2000-01-02, 2000-01-01Z <> 2000-01-01, -0001-12-31 < 0000-01-01")
    note("TIME-6", "time", "05:00:00-03:00 ~ 10:00:00+02:00, 23:00:00-03:00 > 02:00:00Z, 12:00:00 <> 12:00:00Z")
    note("TIME-4", "time", "24:00:00 = 00:00:00, 23:59:59 > 24:00:00")
    note("TIME-6", "time", "12:00:00 <> 23:00:00+06:00, 11:00:00 <> 17:00:00Z, 08:00:00+09:00 < 17:00:00-06:00")
    note("GMD-5", "gMonthDay", "--12-12+13:00 < --12-12+11:00, --12-12+12:00 < --12-12+11:00, --12-25-14:00 ~ --12-26+10:00, --12-25 < --12-26Z, --02-28 < --02-29")
    note("GD-4", "gDay", "---15 < ---16, ---15-13:00 > ---16+13:00, ---15-11:00 ~ ---16+13:00, ---15-13:00 <> ---16, ---01+13:00 < ---31-13:00")
    note("GD-4", "gDay", "---15-13:00 > ---16+14:00, ---15-13:00 < ---16-14:00, ---25-14:00 > ---25+10:00, ---12 <> ---12Z")
    note("TM-25", "gMonth", "--01 < --12, --05Z = --05+00:00, --12-14:00 > --12+10:00, --12 <> --12Z")
    note("TM-25", "gYear", "-0001 < 0000, 1999Z < 2000Z, 2005-12:00 > 2005+12:00, 1976-05:00 <> 1976")
    note("TM-10", "gYear", "-0000 = 0000")
    note("TM-25", "gYearMonth", "1999-12 < 2000-01, 2000-01Z > 2000-01+01:00, 1976-02 < 1976-03Z, 1976-03 <> 1976-03Z")
    note("DEC-2", "decimal", "2.0 = 2.00, -0 = 0, 1. = 01.0")
    note("DEC-10", "decimal", "-1 < 0, 0.1 < 0.11, 10 > 9.999, 100000000000000000000000000000000000001 > 100000000000000000000000000000000000000.9")
    for datatype in ("float", "double"):
        note("FLT-15", datatype, "0 ~ -0, 1.0 = 1")
        note("FLT-16", datatype, "-INF < -1E30, 1E30 < INF, -1 < -0, NaN <> NaN, NaN <> 0, NaN <> INF")
        note("FLT-17", datatype, "NaN = NaN, INF = +INF")
    relation("INT-14", "identical", ("byte", "1"), ("decimal", "1.0"))
    relation("INT-14", "identical", ("integer", "+2"), ("decimal", "2"))
    relation("DS-11", "unequal", ("decimal", "2"), ("float", "2"))
    relation("DS-11", "distinct", ("float", "2"), ("double", "2"))
    relation("DTD-7", "identical", ("yearMonthDuration", "P0M"), ("dayTimeDuration", "PT0S"))
    relation("URI-5", "unequal", ("anyURI", "http://example.org/%7E"), ("anyURI", "http://example.org/~"))
    relation("LANG-3", "unequal", ("language", "MN"), ("language", "mn"))
    relation("HEX-5", "equal", ("hexBinary", "0fb7"), ("hexBinary", "0FB7"))
    relation("B64-10", "equal", ("base64Binary", "Zm9v YmFy"), ("base64Binary", "Zm9vYmFy"))
