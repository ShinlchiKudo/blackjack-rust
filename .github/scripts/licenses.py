"""Collect the license texts of all libraries inside the game.

Usage: python licenses.py FOLDER [TARGET]

Writes two files into the folder:
  THIRD-PARTY.txt             every library with its license, and all license texts
  rust-standard-library.html  the notices the Rust project writes for its standard library

The list is made for the computer this runs on, or for TARGET (like x86_64-unknown-linux-gnu),
because Windows and Linux need different libraries. It stops with an error when a library has no
license text the script could use, so nothing is ever left out silently.
"""

import json
import re
import shutil
import subprocess
import sys
from collections import defaultdict
from pathlib import Path

# The files with a license or with the names of the authors.
LICENSE_FILE = re.compile(r"(licen[sc]e|copying|copyright|notice|unlicense|attribution)", re.I)

# Our own crates; their licenses lie next to the game.
OWN = {"blackjack", "loadoutlab-engine"}

LINE = "=" * 80


def run(*command: str) -> str:
    result = subprocess.run(command, check=True, stdout=subprocess.PIPE, encoding="utf-8")
    return result.stdout


def shipped_packages(target: str) -> list[dict]:
    """All packages whose code ends up in the program. The ones that only help while building
    stay out. The libraries of the console version are in, too; that does no harm."""
    metadata = json.loads(
        run("cargo", "metadata", "--format-version", "1", "--filter-platform", target)
    )
    packages = {package["id"]: package for package in metadata["packages"]}
    needs = {node["id"]: node["deps"] for node in metadata["resolve"]["nodes"]}

    def is_macro(package: dict) -> bool:
        return any("proc-macro" in part["kind"] for part in package["targets"])

    found = set()
    waiting = [metadata["resolve"]["root"]]
    while waiting:
        package = waiting.pop()
        if package in found or is_macro(packages[package]):
            continue
        found.add(package)
        for need in needs[package]:
            # The usual libraries have no kind; "dev" and "build" are the others.
            if any(kind["kind"] is None for kind in need["dep_kinds"]):
                waiting.append(need["pkg"])
    shipped = [packages[package] for package in found if packages[package]["name"] not in OWN]
    return sorted(shipped, key=lambda package: (package["name"].lower(), package["version"]))


def read(path: Path) -> str:
    text = path.read_text(encoding="utf-8", errors="replace").replace("\r\n", "\n")
    return text.strip("\n").rstrip()


def is_apache(text: str) -> bool:
    return "Apache License" in text[:300]


def license_texts(package: dict, apache: str) -> list[str]:
    """The texts that belong to this package."""
    folder = Path(package["manifest_path"]).parent
    files = {path for path in folder.iterdir() if path.is_file() and LICENSE_FILE.match(path.name)}
    if package["license_file"]:
        files.add(folder / package["license_file"])
    texts = [read(path) for path in sorted(files)]
    choices = package["license"] or ""
    may_choose = " AND " not in choices
    # "MIT OR Apache-2.0" lets us choose, and one of them is enough. So the long one is only
    # there where it is needed.
    others = [text for text in texts if not is_apache(text)]
    if others and may_choose and re.search(r"\bMIT\b", choices):
        return others
    if not texts and may_choose and re.search(r"Apache-2\.0(?! WITH)", choices):
        # Some packages forget their text, but the Apache License is the same for everybody.
        return [apache]
    if not texts:
        raise SystemExit(f"{package['name']} {package['version']} ({choices}) has no license text")
    return texts


def third_party(target: str) -> str:
    apache = read(Path("LICENSE-APACHE"))
    packages = shipped_packages(target)
    users = defaultdict(list)
    texts = {}
    rows = []
    for package in packages:
        name = f"{package['name']} {package['version']}"
        rows.append(f"{name}\n    License: {package['license'] or 'see below'}")
        rows.append(f"    Source code: https://crates.io/crates/{name.replace(' ', '/')}")
        for text in license_texts(package, apache):
            # The same text often only has other line breaks.
            key = " ".join(text.split())
            texts.setdefault(key, text)
            users[key].append(name)
    parts = [
        "Blackjack contains the libraries below. They belong to their authors and keep their own\n"
        "licenses. Where a license offers a choice, one of them is enough. The fonts, the pictures\n"
        "and the other files of the game are listed in assets/CREDITS.md.\n\n"
        "The Rust standard library is part of the game, too. Its notices are in\n"
        "rust-standard-library.html.",
        "\n".join(rows),
    ]
    for key, names in sorted(users.items(), key=lambda item: item[1]):
        parts.append(f"{LINE}\nFor {', '.join(names)}:\n{LINE}\n\n{texts[key]}")
    return "\n\n".join(parts) + "\n"


def main() -> None:
    folder = Path(sys.argv[1])
    host = re.search(r"^host: (\S+)", run("rustc", "-vV"), re.M)[1]
    target = sys.argv[2] if len(sys.argv) > 2 else host
    text = third_party(target)
    folder.mkdir(parents=True, exist_ok=True)
    (folder / "THIRD-PARTY.txt").write_text(text, encoding="utf-8", newline="\n")
    rust = Path(run("rustc", "--print", "sysroot").strip())
    notices = rust / "share/doc/rust/COPYRIGHT-library.html"
    shutil.copyfile(notices, folder / "rust-standard-library.html")
    print(f"{target}: {text.count('Source code: ')} libraries, {len(text) // 1024} KB of text")


if __name__ == "__main__":
    main()
