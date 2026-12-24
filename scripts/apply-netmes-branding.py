#!/usr/bin/env python3
"""Apply small, deterministic NETMES identity edits to the pinned upstream checkout."""

from pathlib import Path
import sys

ROOT = Path(__file__).resolve().parents[1]
UPSTREAM = ROOT / "upstream" / "telegram-desktop"

REPLACEMENTS = {
    Path("CMakeLists.txt"): [
        (
            'DESCRIPTION "Official Telegram Desktop messenger"',
            'DESCRIPTION "NETMES Messenger based on Telegram Desktop"',
        ),
        (
            'HOMEPAGE_URL "https://desktop.telegram.org"',
            'HOMEPAGE_URL "https://github.com/ARARAT33/NETMES"',
        ),
    ],
    Path("Telegram/SourceFiles/boxes/about_box.cpp"): [
        (
            'https://github.com/telegramdesktop/tdesktop/blob/master/LICENSE',
            'https://github.com/ARARAT33/NETMES/blob/main/docs/LICENSING.md',
        ),
        (
            '"https://github.com/telegramdesktop/tdesktop"',
            '"https://github.com/ARARAT33/NETMES"',
        ),
        (
            'box->setTitle(u"Telegram Desktop"_q);',
            'box->setTitle(u"NETMES Messenger"_q);',
        ),
    ],
}


def main() -> int:
    if not (UPSTREAM / ".git").exists() and not (UPSTREAM / ".git").is_file():
        print("ERROR: Telegram Desktop submodule is not initialized.", file=sys.stderr)
        return 1

    changed = []
    for relative, pairs in REPLACEMENTS.items():
        path = UPSTREAM / relative
        if not path.is_file():
            print(f"ERROR: expected upstream file is missing: {relative}", file=sys.stderr)
            return 1
        content = path.read_text(encoding="utf-8")
        original = content
        for old, new in pairs:
            if new in content:
                continue
            count = content.count(old)
            if count != 1:
                print(
                    f"ERROR: expected exactly one occurrence of {old!r} in {relative}; found {count}. "
                    "The pinned upstream source may have changed. No unsafe fuzzy replacement was attempted.",
                    file=sys.stderr,
                )
                return 1
            content = content.replace(old, new, 1)
        if content != original:
            path.write_text(content, encoding="utf-8", newline="")
            changed.append(str(relative))

    print("NETMES branding patch applied (or already present).")
    for item in changed:
        print(f"  modified: upstream/telegram-desktop/{item}")
    if not changed:
        print("  no changes required")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
