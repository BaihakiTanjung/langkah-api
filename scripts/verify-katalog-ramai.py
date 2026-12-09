#!/usr/bin/env python3
"""Verify the live catalog after the 'ramai' seed (spec §8 checklist 4-6).

Reads the catalog Service through the apiserver service proxy — the public
ingress is unreachable from inside the pod network.

Two traps this script avoids:
  * `per_page` is clamped to 60 (ProductFilter::MAX_PER_PAGE), so 80 products
    need two pages. Reading page 1 only silently loses 20 products.
  * `/api/filters` is cached in Redis with a 600s TTL — right after a seed it
    still serves the OLD counts. Brands/colours are computed from the product
    list instead, which is the DB truth.

  python3 scripts/verify-katalog-ramai.py
"""
import json
import ssl
import urllib.request

SA = "/var/run/secrets/kubernetes.io/serviceaccount"
BASE = "https://kubernetes.default.svc"
CAT = "/api/v1/namespaces/langkah/services/catalog:http/proxy"
COLOR_VOCAB = {"Hitam", "Putih", "Coklat", "Tan", "Abu", "Navy", "Hijau", "Merah", "Biru", "Nude"}


def get(path):
    tok = open(f"{SA}/token").read().strip()
    ctx = ssl.create_default_context(cafile=f"{SA}/ca.crt")
    req = urllib.request.Request(BASE + CAT + path, headers={"Authorization": f"Bearer {tok}"})
    with urllib.request.urlopen(req, timeout=30, context=ctx) as r:
        return json.loads(r.read())


def all_products():
    first = get("/api/v1/products?per_page=60")
    total = first["meta"]["total"]
    items, page = list(first["data"]), 2
    while len(items) < total:
        items += get(f"/api/v1/products?per_page=60&page={page}")["data"]
        page += 1
    return total, items


def main() -> int:
    fails = []

    total, items = all_products()
    print(f"products total          = {total}")
    if total != 80:
        fails.append(f"expect 80 produk, dapat {total}")

    cats = get("/api/v1/categories")["data"]
    print(f"categories              = {len(cats)}: {[c['slug'] for c in cats]}")
    if len(cats) != 8:
        fails.append(f"expect 8 kategori, dapat {len(cats)}")

    for c in cats:
        n = get(f"/api/v1/products?category={c['slug']}&per_page=1")["meta"]["total"]
        print(f"  {c['slug']:<16} {n:>3} produk")
        if n < 6:
            fails.append(f"kategori {c['slug']} hanya {n} produk (< 6)")

    old = get("/api/v1/products?category=sandal&per_page=1")["meta"]["total"]
    print(f"category 'sandal'       = {old} (harus 0)")
    if old != 0:
        fails.append("kategori lama 'sandal' masih ada")

    brands = sorted({p["brand"] for p in items if p.get("brand")})
    print(f"brands                  = {len(brands)}: {brands}")
    if len(brands) < 12:
        fails.append(f"brand hanya {len(brands)} (< 12)")

    # Warna unik dihitung dari detail produk (varian) — facets bisa basi.
    colours = set()
    for p in items[:20]:
        detail = get(f"/api/v1/products/{p['slug']}")["data"]
        colours |= {v["color"] for v in detail["variants"] if v.get("color")}
    print(f"colours (sample 20)     = {len(colours)}: {sorted(colours)}")
    if not colours <= COLOR_VOCAB:
        fails.append(f"warna di luar kosakata tertutup: {colours - COLOR_VOCAB}")

    with_discount = 0
    for p in items:
        c = p.get("compare_at_price")
        if c is not None:
            with_discount += 1
            if c <= p["base_price"]:
                fails.append(f"{p['slug']}: compare_at_price {c} <= base_price {p['base_price']}")
    print(f"products with compare_at_price = {with_discount}")
    if with_discount != 15:
        fails.append(f"expect 15 produk diskon, dapat {with_discount}")

    archived = sum(1 for p in items if p["status"] != "active")
    if archived:
        fails.append(f"{archived} produk tidak aktif")

    if fails:
        print("\nFAIL:")
        for f in fails:
            print("  -", f)
        return 1
    print("\nPASS semua cek API")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
