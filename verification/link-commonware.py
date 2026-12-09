"""Reuse the pinned Simplex declarations in the Tempo extraction.

Aeneas emits local copies for included external items and a template for opaque
functions. Compare every copied definition with its owner before removing it.
For an opaque function, emit a type check against its Rust-qualified owner.
"""

import re
import sys
from pathlib import Path


CRATE = "commonware_verification_simplex"
# Rust's qualified path plus the suffix distinguishes a function from its loops.
ITEM = re.compile(
    r"^/-- \[([^\]\n]+)\]([^\n]*)\n.*?-/\n(.*?)(?=^/--|^end\s|\Z)",
    re.MULTILINE | re.DOTALL,
)


def shape(code):
    # The owner's crate prefix is implicit inside its own generated namespace.
    # Keep literal contents exact while ignoring pretty-printer whitespace.
    parts = re.split(r'("(?:\\.|[^"\\])*")', code)
    return tuple(
        part if i % 2 else " ".join(part.replace(CRATE + ".", "").split())
        for i, part in enumerate(parts)
    )


def replace_once(source, old, new):
    if source.count(old) != 1:
        raise ValueError(f"expected one occurrence of {old!r}")
    return source.replace(old, new)


def link_copies(source, canonical):
    known = {(m[1], m[2]): shape(m[3]) for m in ITEM.finditer(canonical)}

    def link(m):
        if not m[1].startswith(CRATE + "::"):
            return m[0]
        # Aeneas tags an external declaration with its Rust path. The
        # canonical extraction sees it as local and has no registration tag.
        tag = r'^@\[rust_(?:type|fun)\s+"' + re.escape(m[1]) + r'"\]\n'
        body = re.sub(tag, "", m[3], count=1)
        loop_tag = r'^@\[rust_loop,\s*rust_fun\s+"' + re.escape(m[1]) + r'"\]'
        body = re.sub(loop_tag, "@[rust_loop]", body, count=1)
        if known.get((m[1], m[2])) != shape(body):
            raise ValueError(f"copied declaration differs from its owner: {m[1]}{m[2]}")
        return ""

    linked = ITEM.sub(link, source)
    if re.search(r"^(?:def|structure|inductive|axiom|opaque)\s+" + CRATE + r"\.", linked, re.MULTILINE):
        raise ValueError("unrecognized local declaration shadows the pinned Simplex owner")
    return linked


def external_checks(template, canonical):
    checks = []
    for m in ITEM.finditer(template):
        path = m[1]
        if not path.startswith(CRATE + "::"):
            raise ValueError(f"unsupported external function: {path}")
        name = path.replace("::", ".")
        # An opaque Rust function has an arrow signature and a placeholder
        # implementation. Only the signature and the Rust name cross the boundary.
        decl = re.search(
            r"^axiom\s+" + re.escape(name) + r"\s*:\s*(.+?)\s*\Z",
            m[3], re.MULTILINE | re.DOTALL,
        )
        local_name = name[len(CRATE) + 1:]
        if not decl or not re.search(r"^def " + re.escape(local_name) + r"\b", canonical, re.MULTILINE):
            raise ValueError(f"missing matching pinned external function: {path}")
        checks.append(f"example : {decl[1].strip()} := _root_.{name}\n")
    if not checks or len(checks) != len(re.findall(r"^axiom\s", template, re.MULTILINE)):
        raise ValueError("empty or unrecognized external declarations template")
    return "\n".join(checks)


def main():
    generated, owner = map(Path, sys.argv[1:])
    types_file = generated / "Types.lean"
    funcs_file = generated / "Funs.lean"
    canonical_funcs = (owner / "Funs.lean").read_text()
    types = link_copies(types_file.read_text(), (owner / "Types.lean").read_text())
    funcs = link_copies(funcs_file.read_text(), canonical_funcs)
    types = replace_once(types, "public import Aeneas\n",
                         "public import CommonwareSimplex.Gen.Types\n")
    externals = generated / "FunsExternal_Template.lean"
    if externals.exists():
        lib = generated.parent.name
        funcs = replace_once(funcs, f"public import {lib}.Gen.FunsExternal\n",
                             "public import CommonwareSimplex.Gen.Funs\n")
        check = external_checks(externals.read_text(), canonical_funcs)
        namespace = re.search(r"^namespace [\w.]+\n", funcs, re.MULTILINE)
        if not namespace:
            raise ValueError("missing generated namespace")
        funcs = funcs[:namespace.end()] + "\n" + check + funcs[namespace.end():]
    else:
        funcs = replace_once(funcs, "@[expose] public section",
                             "public import CommonwareSimplex.Gen.Funs\n@[expose] public section")
    types_file.write_text(types)
    # The pretty-printer can leave spaces after a wrapped application.
    # Preserve quoted literals, including their internal whitespace.
    funcs = re.sub(r'"(?:\\.|[^"\\])*"|[ \t]+(?=\n)',
                   lambda m: m[0] if m[0].startswith('"') else "", funcs)
    funcs_file.write_text(funcs)


if __name__ == "__main__":
    main()
