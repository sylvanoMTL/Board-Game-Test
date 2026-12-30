#!/bin/sh
# Builds dist/index.html: the whole game in one file, to play alone against bots.
set -e
cd "$(dirname "$0")"
cargo build --release -p magouilles-wasm --target wasm32-unknown-unknown
python3 - <<'PY'
import base64, os
wasm = base64.b64encode(open("target/wasm32-unknown-unknown/release/magouilles_wasm.wasm", "rb").read()).decode()
read = lambda f: open("web/" + f, encoding="utf-8").read()
page = read("index.html").replace('<link rel="stylesheet" href="style.css">', "<style>" + read("style.css") + "</style>")
page = page.replace('<script src="text.js"></script>', f'<script>window.WASM="{wasm}"</script><script src="text.js"></script>')
for f in ("bones.js", "text.js", "art.js", "app.js"):
    page = page.replace(f'<script src="{f}"></script>', "<script>" + read(f) + "</script>")
os.makedirs("dist", exist_ok=True)
open("dist/index.html", "w", encoding="utf-8").write(page)
print("dist/index.html", len(page) // 1024, "KB")
PY
