"""Stage only build inputs, so flatpak-builder cannot copy its own output recursively."""
from pathlib import Path
import shutil
root = Path(__file__).resolve().parent.parent
stage = root / 'flatpak-sources'
stage.mkdir(exist_ok=True)
for name in ['native', 'flatpak', 'vendor', 'cargo-home']:
    shutil.copytree(root/name, stage/name, dirs_exist_ok=True,
                    ignore=shutil.ignore_patterns('target', '.build', 'build', 'dist') if name == 'native' else None)
config = stage/'cargo-home/config.toml'
config.write_text(config.read_text().replace('directory = "vendor"', 'directory = "/run/build/snow-desktop/vendor"'))
