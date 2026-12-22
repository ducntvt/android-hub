"""Experimental LLVM lowering for pure u16 predicates in .rt source.

This deliberately small grammar is independent of the upstream MIR reader.
Reject unsupported syntax rather than silently compiling it as Rust.
"""
import re
import sys
from pathlib import Path

SIGNATURE = re.compile(
    r"#!\[dialect\(Rattle\)\]\s+pub\s+fn\s+([A-Za-z_][A-Za-z_0-9]*)"
    r"\s*\(\s*([A-Za-z_][A-Za-z_0-9]*)\s*:\s*u16\s*\)\s*->\s*bool\s*"
    r"\{([^{}]*)\}", re.ASCII
)
TOKEN = re.compile(r"[A-Za-z_][A-Za-z_0-9]*|[0-9]+|&&|\|\||>=|<=|==|!=|[()&<>]|\S")
COMPARE = {"==": "eq", "!=": "ne", "<": "ult", "<=": "ule", ">": "ugt", ">=": "uge"}


class Predicate:
    def __init__(self, source):
        match = SIGNATURE.fullmatch(source.strip())
        if not match:
            raise ValueError("expected one Rattle pub fn with signature (u16) -> bool")
        self.name, self.param, body = match.groups()
        self.tokens = iter(TOKEN.findall(body))
        self.token = next(self.tokens, None)
        self.code = []

    def take(self):
        value = self.token
        if value is None:
            raise ValueError("incomplete expression")
        self.token = next(self.tokens, None)
        return value

    def emit(self, op, ty, a, b):
        dest = f"%v{len(self.code)}"
        self.code.append(f"  {dest} = {op} {ty} {a}, {b}")
        return dest

    def atom(self):
        token = self.take()
        if token == self.param:
            return "%arg"
        if token == "(":
            value = self.mask()
            if self.take() != ")":
                raise ValueError("unclosed integer expression")
            return value
        if token.isascii() and token.isdecimal() and int(token) <= 65535:
            return str(int(token))
        raise ValueError(f"expected u16 value, got {token!r}")

    def mask(self):
        value = self.atom()
        while self.token == "&":
            self.take()
            value = self.emit("and", "i16", value, self.atom())
        return value

    def comparison(self):
        lhs = self.mask()
        op = self.take()
        if op not in COMPARE:
            raise ValueError(f"expected comparison, got {op!r}")
        return self.emit("icmp " + COMPARE[op], "i16", lhs, self.mask())

    # All expressions in this subset are total and have no side effects.
    def conjunction(self):
        value = self.comparison()
        while self.token == "&&":
            self.take()
            value = self.emit("and", "i1", value, self.comparison())
        return value

    def lower(self):
        result = self.conjunction()
        while self.token == "||":
            self.take()
            result = self.emit("or", "i1", result, self.conjunction())
        if self.token is not None:
            raise ValueError(f"unexpected token {self.token!r}")
        return "\n".join([
            'target triple = "arm64-apple-macosx15.0.0"',
            f"define zeroext i1 @hub_{self.name}(i16 zeroext %arg) {{",
            *self.code, f"  ret i1 {result}", "}", "",
        ])


if __name__ == "__main__":
    print(Predicate(Path(sys.argv[1]).read_text(encoding="utf-8")).lower(), end="")
