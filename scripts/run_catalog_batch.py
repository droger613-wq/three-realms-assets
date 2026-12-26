"""Batch runner: blender -b --python-exit-code 1 --python scripts/run_catalog_batch.py -- a|b|c|d|e|f"""
import importlib
from pathlib import Path
import sys

BASE_DIR = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(BASE_DIR / "scripts"))
import catalog_240_engine as eng


def main():
    if "--" not in sys.argv or sys.argv.index("--") + 1 >= len(sys.argv):
        raise SystemExit("Usage: blender -b --python scripts/run_catalog_batch.py -- <a|b|c|d|e|f>")
    batch = sys.argv[sys.argv.index("--") + 1].lower()
    mod = importlib.import_module(f"catalog_data_{batch}")
    for sheet_id, title, subtitle, specs in mod.SHEETS:
        assert len(specs) == 10, f"Sheet {sheet_id} has {len(specs)} specs (expected 10)"
        eng.build_sheet(sheet_id, title, subtitle, specs)
    print(f"=== BATCH {batch.upper()} ALL SHEETS COMPLETE ===")


if __name__ == "__main__":
    main()
