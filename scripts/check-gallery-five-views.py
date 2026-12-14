#!/usr/bin/env python3
"""Cek galeri 5 sudut — lokal & live. Tanpa dependency.

  python3 scripts/check-gallery-five-views.py            # aset lokal saja
  python3 scripts/check-gallery-five-views.py --live     # + API & HTML live

Yang diperiksa lokal: 5 file per produk ada, XML valid, < 2 KB, tidak ada
dua file byte-identik, dan ProductGallery.vue memuat panah/counter/thumb/swipe.
"""
import json
import os
import ssl
import sys
import urllib.error
import urllib.request
import xml.etree.ElementTree as ET

ROOT = os.path.join(os.path.dirname(__file__), "..")
DIR = os.path.join(ROOT, "apps", "web", "public", "products")
VIEWS = ["", "-2", "-3", "-4", "-5"]
SA = "/var/run/secrets/kubernetes.io/serviceaccount"
SVC = "/api/v1/namespaces/langkah/services/catalog:http/proxy/api/v1"
HOST = "/api/v1/namespaces/langkah/services/langkah-web:http/proxy"

fails = []


def check(cond, msg):
    print(("ok   " if cond else "FAIL ") + msg)
    if not cond:
        fails.append(msg)


def local():
    sys.path.insert(0, os.path.join(ROOT, "scripts"))
    import importlib.util

    spec = importlib.util.spec_from_file_location(
        "gsc", os.path.join(ROOT, "scripts", "gen-seed-catalog.py"))
    gsc = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(gsc)
    slugs = [p[0] for p in gsc.PRODUCTS]
    check(len(slugs) == 80, f"katalog {len(slugs)} produk")

    seen, dup, biggest, invalid = {}, [], 0, []
    for slug in slugs:
        digests = set()
        for v in VIEWS:
            f = os.path.join(DIR, f"{slug}{v}.svg")
            if not os.path.exists(f):
                invalid.append(f"missing {os.path.basename(f)}")
                continue
            raw = open(f, "rb").read()
            biggest = max(biggest, len(raw))
            if len(raw) >= 2048:
                invalid.append(f"{os.path.basename(f)} {len(raw)}B >= 2 KB")
            try:
                ET.fromstring(raw)
            except ET.ParseError as e:
                invalid.append(f"{os.path.basename(f)} XML: {e}")
            digests.add(raw)
        check(len(digests) == 5, f"{slug}: 5 sudut isi berbeda")
        for d in digests:
            if d in seen:
                dup.append((slug, seen[d]))
            seen[d] = slug

    check(not invalid, f"aset valid & < 2 KB (max {biggest}B) {invalid[:3]}")
    check(not dup, f"tidak ada SVG byte-identik antar produk {dup[:3]}")

    vue = open(os.path.join(ROOT, "apps/web/components/organisms/ProductGallery.vue")).read()
    for needle in ["aria-label=\"Gambar sebelumnya\"", "aria-label=\"Gambar berikutnya\"",
                   "aria-live=\"polite\"", "size-16", "pointerdown", "keydown.left",
                   "fetchpriority"]:
        check(needle in vue, f"galeri punya {needle}")

    pkg = json.load(open(os.path.join(ROOT, "apps/web/package.json")))
    check(not pkg.get("dependencies", {}).get("swiper") and
          not pkg.get("dependencies", {}).get("embla-carousel"),
          "tidak ada dependency slider baru")


def live():
    tok = open(f"{SA}/token").read().strip()
    ctx = ssl.create_default_context(cafile=f"{SA}/ca.crt")

    def get(path):
        req = urllib.request.Request("https://kubernetes.default.svc" + path,
                                     headers={"Authorization": "Bearer " + tok})
        try:
            with urllib.request.urlopen(req, timeout=60, context=ctx) as r:
                return r.read().decode()
        except urllib.error.HTTPError as e:
            return f"__HTTP_{e.code}__"

    slug = "sepatu-sneakers-kanvas-putih"
    raw = get(f"{SVC}/products/{slug}")
    try:
        detail = json.loads(raw)["data"]
    except Exception:
        check(False, f"API produk {slug}: {raw[:120]}")
        return
    imgs = detail["images"]
    check(len(imgs) == 5, f"API images length {len(imgs)}")
    check([i["position"] for i in imgs] == [0, 1, 2, 3, 4],
          f"posisi 0..4 {[i['position'] for i in imgs]}")
    urls = [i["url"] for i in imgs]
    check(len(set(urls)) == 5, f"5 URL unik {urls}")
    check(all(u.startswith("/products/") and u.endswith(".svg") for u in urls), "URL /products/*.svg")

    html = get(f"{HOST}/produk/{slug}")
    for u in urls:
        check(u in html, f"HTML memuat {u}")
    check(html.count("/products/") >= 5, "HTML punya >=5 referensi produk")
    # JSON-LD image harus 5 URL absolut.
    import re
    ld = [m for m in re.findall(r'<script type="application/ld\+json"[^>]*>(.*?)</script>',
                                html, re.S)]
    five = [b for b in ld if all(u in b for u in urls)]
    check(bool(five), "JSON-LD image memuat 5 URL")


if __name__ == "__main__":
    local()
    if "--live" in sys.argv:
        live()
    print(f"\n{len(fails)} FAIL")
    sys.exit(1 if fails else 0)
