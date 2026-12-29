#!/usr/bin/env python3
"""Restore the API 0.2 PotionIngredient object after the a397cae packer normalizes it.
The official packer treats reagent as a generic ingredient and writes a bare ID.
Horizon 26.4.1's brewing runtime specifically requires {"item": "<id>"}.
Never modify mod.wasm or include external JAR artwork.
"""
import argparse
import hashlib
import json
from pathlib import Path
from zipfile import ZipFile, ZIP_DEFLATED

def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("built_hmod", type=Path)
    ap.add_argument("output_hmod", type=Path)
    args = ap.parse_args()
    if args.built_hmod.resolve() == args.output_hmod.resolve():
        ap.error("Use a separate output path")
    changed = 0
    with ZipFile(args.built_hmod) as source, ZipFile(args.output_hmod, "w", ZIP_DEFLATED) as output:
        for ent in source.infolist():
            data = source.read(ent.filename)
            if ent.filename.startswith("data/mutantmonsters/recipe/brewing/") and ent.filename.endswith(".json"):
                recipe = json.loads(data)
                reagent = recipe.get("reagent")
                if recipe.get("type") == "minecraft:brewing" and isinstance(reagent, str):
                    recipe["reagent"] = {"item": reagent}
                    data = (json.dumps(recipe, ensure_ascii=False, indent=2) + "\n").encode()
                    changed += 1
                assert isinstance(recipe["reagent"], dict) and recipe["reagent"]["item"]
            output.writestr(ent, data)
    with ZipFile(args.built_hmod) as source, ZipFile(args.output_hmod) as output:
        assert source.read("mod.wasm") == output.read("mod.wasm")
        assert output.testzip() is None
    print(f"Repaired {changed} brewing records; SHA256 {hashlib.sha256(args.output_hmod.read_bytes()).hexdigest()}")

if __name__ == "__main__":
    main()
