"""Build the release description from one version in the README changelog."""

import re
import sys
import tomllib
from pathlib import Path


def changes_for(readme: str, tag: str) -> str:
    changelog = readme.partition("\n## Changelog\n")[2]
    sections = re.split(r"^### (.+)$", changelog, flags=re.MULTILINE)
    entries = [
        body.strip()
        for heading, body in zip(sections[1::2], sections[2::2])
        if heading.strip() == tag
    ]
    if len(entries) != 1 or not entries[0]:
        raise ValueError(f"Expected one non-empty '### {tag}' section under ## Changelog")
    return entries[0]


def main() -> None:
    tag = sys.argv[1]
    package = tomllib.loads(Path("Cargo.toml").read_text(encoding="utf-8"))["package"]
    expected = "v" + package["version"]
    if tag != expected:
        raise SystemExit(f"Requested {tag}, but Cargo.toml specifies {expected}")
    changes = changes_for(Path("README.md").read_text(encoding="utf-8"), tag)
    notes = f"""## What's new in {tag}

{changes}

## How to play

**Windows** — Download the Windows ZIP, unpack it and start `blackjack.exe`. Windows may warn about an unknown publisher because the program is unsigned.

**Linux** — Download the Linux ZIP, unpack it and start `blackjack`.

Keep the `assets` folder next to the program. Your save stays in `Documents/Blackjack` when you update. If the game closes unexpectedly, please include the `error.txt` next to the program in your report.

[All downloads, including earlier alpha versions](https://github.com/ShinlchiKudo/blackjack-rust/releases)
"""
    Path("notes.md").write_text(notes, encoding="utf-8")


if __name__ == "__main__":
    main()
