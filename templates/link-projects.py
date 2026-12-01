"""Register Rust years in VS Code settings while preserving JSONC text."""

import json
import os
from pathlib import Path
import re
import stat
import sys
import tempfile


KEY = "rust-analyzer.linkedProjects"
TOKEN = re.compile(
    r'(?P<space>\s+)|(?P<comment>//[^\r\n]*|/\*[\s\S]*?\*/)'
    r'|(?P<string>"(?:\\.|[^"\\])*")|(?P<other>[^\s])'
)


def parse_settings(text):
    clean = list(text)
    tokens = []
    for match in TOKEN.finditer(text):
        if match.lastgroup == "comment":
            clean[match.start():match.end()] = " " * len(match[0])
        elif match.lastgroup != "space":
            tokens.append(match)
    # VS Code accepts trailing commas; remove only actual comma tokens.
    for current, following in zip(tokens, tokens[1:]):
        if current.lastgroup == "other" and current[0] == "," and following[0] in ("]", "}"):
            clean[current.start()] = " "
    settings = json.loads("".join(clean))
    if not isinstance(settings, dict):
        raise ValueError("workspace settings must be a JSON object")
    return settings, tokens


def indent_at(text, position):
    start = text.rfind("\n", 0, position) + 1
    return re.match(r"[ \t]*", text[start:position])[0]


def append_items(text, tokens, opening, closing, items, item_indent, close_indent):
    edits = {}
    previous = tokens[closing - 1]
    nonempty = closing > opening + 1
    trailing_comma = nonempty and previous[0] == ","
    if nonempty and not trailing_comma:
        edits[previous.end()] = ","
    newline = "\r\n" if "\r\n" in text else "\n"
    position = tokens[closing].start()
    line_start = text.rfind("\n", 0, position) + 1
    addition = ("," + newline).join(item_indent + item for item in items)
    addition += ("," if trailing_comma else "") + newline
    if not text[line_start:position].strip():
        position = line_start
    else:
        addition = newline + addition + close_indent
    edits[position] = edits.get(position, "") + addition
    for position, addition in sorted(edits.items(), reverse=True):
        text = text[:position] + addition + text[position:]
    return text


def update_settings(text, root, manifests):
    settings, tokens = parse_settings(text)
    linked = settings.get(KEY, [])
    if not isinstance(linked, list):
        raise ValueError(f"{KEY} must be an array")
    existing = {(root / value).resolve() for value in linked if isinstance(value, str)}
    missing = [value for value in manifests if (root / value).resolve() not in existing]
    if not missing:
        return text, []

    # Locate the top-level property without confusing comments or nested objects.
    depth = 0
    property_indices = []
    for index, token in enumerate(tokens):
        if token.lastgroup == "other":
            if token[0] in ("{", "["):
                depth += 1
            elif token[0] in ("}", "]"):
                depth -= 1
        elif depth == 1 and token.lastgroup == "string" and tokens[index + 1][0] == ":":
            if json.loads(token[0]) == KEY:
                property_indices.append(index)
    if len(property_indices) > 1:
        raise ValueError(f"duplicate {KEY} properties; settings were left unchanged")

    if property_indices:
        key_index = property_indices[0]
        opening = key_index + 2
        depth = 1
        closing = opening
        while depth:
            closing += 1
            token = tokens[closing]
            if token.lastgroup == "other":
                if token[0] in ("[", "{"):
                    depth += 1
                elif token[0] in ("]", "}"):
                    depth -= 1
        indent = indent_at(text, tokens[key_index].start())
        updated = append_items(
            text, tokens, opening, closing,
            [json.dumps(value) for value in missing], indent + "    ", indent,
        )
    else:
        property_text = json.dumps(KEY) + ": " + json.dumps(missing)
        updated = append_items(text, tokens, 0, len(tokens) - 1, [property_text], "    ", "")

    result, _ = parse_settings(updated)
    assert result == {**settings, KEY: linked + missing}
    return updated, missing


def main():
    root = Path(sys.argv[1]).resolve()
    manifests = sorted(
        path.relative_to(root).as_posix()
        for path in root.glob("[0-9][0-9][0-9][0-9]/Cargo.toml")
        if path.is_file()
    )
    settings_path = root / ".vscode/settings.json"
    original = settings_path.read_bytes() if settings_path.exists() else None
    text = original.decode("utf-8") if original is not None else "{}\n"
    updated, missing = update_settings(text, root, manifests)
    if not missing:
        print("VS Code already links all Rust years.")
        return

    settings_path.parent.mkdir(parents=True, exist_ok=True)
    mode = stat.S_IMODE(settings_path.stat().st_mode) if original is not None else 0o644
    temporary = None
    try:
        with tempfile.NamedTemporaryFile(dir=settings_path.parent, delete=False) as output:
            temporary = Path(output.name)
            output.write(updated.encode("utf-8"))
        temporary.chmod(mode)
        current = settings_path.read_bytes() if settings_path.exists() else None
        if current != original:
            raise ValueError("workspace settings changed during setup; please rerun")
        os.replace(temporary, settings_path)
    finally:
        if temporary is not None and temporary.exists():
            temporary.unlink()
    print("Linked Rust years in VS Code: " + ", ".join(missing))


if __name__ == "__main__":
    try:
        main()
    except (OSError, ValueError) as error:
        sys.exit(f"Could not update VS Code workspace settings: {error}")
