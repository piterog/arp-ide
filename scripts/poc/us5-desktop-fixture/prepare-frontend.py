"""Create local frontend assets with an unmistakable static fixture badge."""
from pathlib import Path
import shutil
root = Path(__file__).resolve().parents[3]
source = root / 'dist'
destination = root / 'src-tauri/target/us5-desktop-fixture/frontend'
shutil.copytree(source, destination, dirs_exist_ok=True)
p = destination / 'index.html'
badge = '<div role="note" style="position:fixed;right:12px;top:8px;z-index:2147483647;padding:4px 8px;background:#8b3800;color:white;border-radius:4px;font:12px system-ui">FIXTURE US5 · offline</div>'
p.write_text(p.read_text().replace('<body>', '<body>' + badge, 1))
