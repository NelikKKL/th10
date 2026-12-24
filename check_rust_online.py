#!/usr/bin/env python3
"""Online compile check for the th10-web Rust crate.

Bundles every module from web/src into a single self-contained source file
(WebBridge.rs and the wasm-bindgen import are stripped: the online compiler has
no external crates) and sends it as one request to the Godbolt API. Prints the
compiler diagnostics and exits non-zero on compile errors.

Usage:
    python check_rust_online.py            # library compile check
    python check_rust_online.py --test     # also typecheck #[cfg(test)] code
"""

import json
import sys
import time
import urllib.error
import urllib.request
from pathlib import Path

GODBOLT_API = "https://godbolt.org/api"
COMPILER_QUERY = "/compilers?fields=id,name,semver"
COMPILE = "/compile"
DEFAULT_COMPILER = "r1990"  # rustc 1.99.0 (latest stable on Godbolt)

SRC_DIR = Path(__file__).resolve().parent / "web" / "src"
SKIP_MODULES = {"lib", "WebBridge"}  # WebBridge needs the real wasm-bindgen crate
STRIP_LINES = ("use wasm_bindgen::prelude::wasm_bindgen;",)


def latest_rustc_id():
    try:
        request = urllib.request.Request(
            GODBOLT_API + COMPILER_QUERY, headers={"Accept": "application/json"}
        )
        with urllib.request.urlopen(request, timeout=30) as response:
            compilers = json.load(response)
        rust = [
            c
            for c in compilers
            if c.get("id", "").startswith("r")
            and "rustc" in c.get("name", "")
            and c.get("semver", "nightly") != "nightly"
        ]
        if not rust:
            return DEFAULT_COMPILER
        rust.sort(key=lambda c: tuple(int(p) for p in c["semver"].split(".")))
        return rust[-1]["id"]
    except Exception:
        return DEFAULT_COMPILER


def build_bundle():
    lib_text = (SRC_DIR / "lib.rs").read_text(encoding="utf-8")
    # Keep the leading inner attribute block (#![allow(...)]) of lib.rs.
    header_lines = []
    for line in lib_text.splitlines():
        if line.strip().startswith("pub mod "):
            break
        if line.strip().startswith("//"):
            continue
        header_lines.append(line)
    header = "\n".join(header_lines)

    parts = [header, ""]
    for path in sorted(SRC_DIR.glob("*.rs")):
        if path.stem in SKIP_MODULES:
            continue
        text = path.read_text(encoding="utf-8")
        lines = [
            line
            for line in text.splitlines()
            if line.strip() not in STRIP_LINES
        ]
        parts.append(f"pub mod {path.stem} {{")
        for line in lines:
            parts.append(f"    {line}" if line.strip() else "")
        parts.append("}")
        parts.append("")
    return "\n".join(parts)


def compile_online(source, extra_args):
    compiler_id = latest_rustc_id()
    user_arguments = "--edition 2021 --crate-type=lib"
    if extra_args:
        user_arguments = f"--edition 2021 {extra_args}"
    payload = {
        "source": source,
        "options": {"userArguments": user_arguments},
        "allowStoreCodeDebug": True,
    }
    request = urllib.request.Request(
        f"{GODBOLT_API}/compiler/{compiler_id}{COMPILE}",
        data=json.dumps(payload).encode("utf-8"),
        headers={"Accept": "application/json", "Content-Type": "application/json"},
        method="POST",
    )
    # Godbolt rate-limits bursts (HTTP 429), e.g. when several agents run the
    # check at once. Retry with backoff instead of failing immediately.
    delay = 15
    for attempt in range(10):
        try:
            with urllib.request.urlopen(request, timeout=180) as response:
                result = json.load(response)
            return compiler_id, result
        except urllib.error.HTTPError as error:
            if error.code == 429 and attempt < 9:
                print(
                    f"godbolt rate-limited (429); retrying in {delay}s...",
                    file=sys.stderr,
                )
                time.sleep(delay)
                delay = min(delay * 2, 120)
                continue
            raise


def print_diagnostics(result):
    stderr = result.get("stderr") or []
    for line in stderr:
        if isinstance(line, dict):
            print(line.get("text", ""), file=sys.stderr)
        else:
            print(line, file=sys.stderr)


def main():
    bundle = build_bundle()
    print(f"bundle: {len(bundle)} bytes, {len(bundle.splitlines())} lines")
    with_tests = "--test" in sys.argv
    checks = [("", "library")]
    if with_tests:
        checks.append(("--test", "library+tests"))
    failed = False
    for extra_args, label in checks:
        compiler_id, result = compile_online(bundle, extra_args)
        code = result.get("code", -1)
        print(f"[{label}] compiler={compiler_id} exit={code}")
        print_diagnostics(result)
        if code != 0:
            failed = True
            break
    sys.exit(1 if failed else 0)


if __name__ == "__main__":
    main()
