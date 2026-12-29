"""Splits source files of C++, C#, Java, Rust and TypeScript into tokens, as far as reading test tables needs it."""

import re
import typing


class Token(typing.NamedTuple):
    """A piece of a source file. The text of a string is its value, without quotes and escapes."""

    kind: str
    text: str
    line: int


PIECES = re.compile(
    r"""
    (?P<comment>//[^\n]*|/\*.*?\*/)
  | (?P<verbatim>@"(?:[^"]|"")*")
  | (?P<raw>\br\#+".*?"\#+|\br"[^"]*")
  | (?P<string>[bL]?"(?:[^"\\\n]|\\.)*"|b?'(?:[^'\\\n]|\\.)*'|`(?:[^`\\]|\\.)*`)
  | (?P<number>\b\d[\w.]*(?:(?<=[eE])[+-]\w+)?)
  | (?P<name>[A-Za-z_]\w*)
  | (?P<mark>->|::|=>|==|!=|<=|>=|&&|\|\||[^\s\w])
    """,
    re.VERBOSE | re.DOTALL,
)
ESCAPE = re.compile(r"\\(?:u\{([0-9a-fA-F]+)\}|u+([0-9a-fA-F]{4})|U([0-9a-fA-F]{8})|x([0-9a-fA-F]{1,4})|([0-7]{1,3})|(\r?\n\s*)|(.))", re.DOTALL)
NAMED = {"n": "\n", "t": "\t", "r": "\r", "b": "\b", "f": "\f", "v": "\v", "a": "\a", "0": "\0"}


def _unescape(text):
    def value(match):
        for number in match.group(1, 2, 3, 4):
            if number:
                return chr(int(number, 16))
        if match.group(5):
            return chr(int(match.group(5), 8))
        return "" if match.group(6) else NAMED.get(match.group(7), match.group(7))

    plain = ESCAPE.sub(value, text)
    return plain.encode("utf-16", "surrogatepass").decode("utf-16", "surrogatepass")


def tokens(source):
    """The tokens of a file without its comments. In Rust a lifetime is no string, and the tables hold none."""
    found, line, end = [], 1, 0
    for match in PIECES.finditer(source):
        line += source.count("\n", end, match.start())
        end = match.start()
        kind, text = match.lastgroup, match.group()
        if kind == "verbatim":
            kind, text = "string", text[2:-1].replace('""', '"')
        elif kind == "raw":
            kind, text = "string", re.fullmatch(r'r(#*)"(.*)"\1', text, re.DOTALL).group(2)
        elif kind == "string":
            kind, text = "string", _unescape(text.lstrip("bL")[1:-1])
        if kind != "comment":
            found.append(Token(kind, text, line))
    return found


CLOSING = {"(": ")", "[": "]", "{": "}"}


def group(items, start):
    """The tokens between the bracket at `start` and the one that closes it, and the place after that one."""
    depth, at = 0, start
    while True:
        text = items[at].text if items[at].kind == "mark" else ""
        depth += (text in CLOSING) - (text in CLOSING.values())
        at += 1
        if depth == 0:
            return items[start + 1 : at - 1], at


def split(items, mark=","):
    """The parts of a list between the marks that stand in no inner bracket."""
    parts, depth = [[]], 0
    for item in items:
        if item.kind == "mark":
            depth += (item.text in CLOSING) - (item.text in CLOSING.values())
            if item.text == mark and depth == 0:
                parts.append([])
                continue
        parts[-1].append(item)
    return parts if parts[-1] else parts[:-1]


def calls(items, names):
    """Each call of one of the functions, as its name, its arguments as lists of tokens and its line."""
    for at, item in enumerate(items[:-1]):
        if item.kind == "name" and item.text in names and items[at + 1] == Token("mark", "(", items[at + 1].line):
            yield item.text, split(group(items, at + 1)[0]), item.line


def string(items):
    """The string that a list of tokens is, with adjacent parts and parts joined by `+` put together, or None."""
    parts = [item for item in items if item != Token("mark", "+", item.line)]
    return "".join(part.text for part in parts) if parts and all(part.kind == "string" for part in parts) else None


def text(items):
    """The tokens as one text without spaces, to compare with a pattern."""
    return "".join(f'"{item.text}"' if item.kind == "string" else item.text for item in items)
