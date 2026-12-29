#!/usr/bin/env python3
"""Reproduce the compact DAK rule snapshot from a pinned, published Toolkit tree.

No dependency install or local working-tree reads. Run from any directory with
--toolkit-repo /path/to/cs2-toolkit [--check]. This is a build/verification tool,
not a Rust runtime dependency or a second game-data catalog.
"""
import argparse
import hashlib
import json
from pathlib import Path
import subprocess

COMMIT = "fc73ee43d80916862559427ecd6cb61100654d78"
TOOLKIT_VERSION = "1.0.0"
OUTPUT = Path(__file__).resolve().parents[1] / "crates/core/data/rules-snapshot.json"


def compact(obj):
    return json.dumps(obj, ensure_ascii=False, sort_keys=True, separators=(",", ":")).encode()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--toolkit-repo", type=Path, required=True)
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    repo = args.toolkit_repo.resolve(strict=True)
    sources = {}

    def git(*cmd):
        return subprocess.check_output(["git", "-C", str(repo), *cmd])

    if git("rev-parse", COMMIT).decode().strip() != COMMIT:
        raise SystemExit("unexpected Toolkit commit")

    def load(path):
        data = git("show", f"{COMMIT}:{path}")
        sources[path] = hashlib.sha256(data).hexdigest()
        return json.loads(data)

    package = load("packages/game-data/package.json")
    if package["name"] != "@cs2-toolkit/game-data" or package["version"] != TOOLKIT_VERSION:
        raise SystemExit("unexpected Game Data package identity/version")
    index = load("data/index.json")
    revision = index["latestRevision"]
    base = f"data/snapshots/{revision}"
    manifest = load(f"{base}/manifest.json")
    items = load(f"{base}/items.json")["items"]
    catalog = load("data/catalog.json")
    if manifest["revision"] != revision or not any(
        s["revision"] == revision and s["contentSha256"] == manifest["contentSha256"]
        for s in index["revisions"]
    ):
        raise SystemExit("snapshot revision/content hash mismatch")

    # SPEC-021 defines the damage mechanism separately from item identity; only
    # these actual canonical grenade IDs carry HE/fire damage. inferno is an
    # observed effect, not proof of which incendiary item was thrown.
    mechanisms = {"weapon_hegrenade": "he", "weapon_molotov": "fire", "weapon_incgrenade": "fire"}
    for item in mechanisms:
        if items[item]["category"] != "grenade":
            raise SystemExit(f"mechanism item no longer a grenade: {item}")

    def entry(item, source):
        return {"canonicalKey": item, "aliasSource": source, "damageMechanism": mechanisms.get(item, "other")}

    aliases = {}

    def insert(alias, item, source):
        normalized = alias.strip().lower()
        if not normalized or not normalized.isascii() or item not in items:
            raise SystemExit("invalid source alias")
        existing = aliases.get(normalized)
        if existing and existing["canonicalKey"] != item:
            raise SystemExit(f"ambiguous source alias: {normalized}")
        aliases.setdefault(normalized, entry(item, source))

    # Primary demo aliases retain their exact source precedence. Canonical and
    # short spellings are explicit fallback sources, not fabricated demo aliases.
    for key, item in sorted(items.items()):
        if key != item["id"]:
            raise SystemExit("canonical item ID mismatch")
        for alias in item["aliases"]["demo"]:
            insert(alias, key, "demo")
    for alias, key in sorted(catalog["extraDemoAliases"].items()):
        insert(alias, key, "demo")
    for key, item in sorted(items.items()):
        insert(key, key, "valve")
        for alias in item["aliases"]["short"]:
            insert(alias, key, "short")
    if "inferno" in aliases:
        raise SystemExit("inferno effect-to-item mapping requires semantic review")
    aliases["inferno"] = {"canonicalKey": None, "aliasSource": "mechanism", "damageMechanism": "fire"}

    # The English inventory display catalog is deliberately disjoint. Knife is
    # ambiguous across T/CT and must remain unknown rather than first-wins.
    display = {}
    for key, label in sorted(catalog["itemDisplayNames"]["en"].items()):
        if key in items:
            display.setdefault(label.strip().lower(), []).append(key)
    equipment_aliases = {
        label: entry(keys[0], "display") if len(keys) == 1 else entry(None, "display")
        for label, keys in sorted(display.items())
    }
    item_provenance = {
        key: {"category": item["category"], "sourceRef": item["sourceRef"],
              "aliasSourceRef": item.get("fieldSources", {}).get("aliases")}
        for key, item in sorted(items.items())
    }
    provenance = {
        "toolkitVersion": TOOLKIT_VERSION, "toolkitCommit": COMMIT,
        "revision": revision, "upstreamContentSha256": manifest["contentSha256"],
        "sourceSha256": sources, "items": item_provenance,
        "ambiguousInventoryLabels": {label: vals for label, vals in display.items() if len(vals) > 1},
        "mechanismPolicy": "SPEC-021 §4.4: HE + fire, inferno effect-only; no guessed item identity",
    }
    rules = {"revision": revision, "aliases": aliases, "equipmentAliases": equipment_aliases}
    envelope = {"schemaVersion": 1, "rules": rules, "provenance": provenance}
    rules["snapshotId"] = "cs2dak-game-data/1:" + hashlib.sha256(compact(envelope)).hexdigest()
    output = compact(envelope) + b"\n"
    if args.check:
        if OUTPUT.read_bytes() != output:
            raise SystemExit("snapshot differs from pinned source")
    else:
        OUTPUT.write_bytes(output)
    print(f"{revision}: {len(items)} items, {len(aliases)} event aliases, {len(equipment_aliases)} inventory labels, {len(output)} bytes, {rules['snapshotId']}")


if __name__ == "__main__":
    main()
