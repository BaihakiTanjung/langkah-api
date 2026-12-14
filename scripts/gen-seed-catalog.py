#!/usr/bin/env python3
"""Generate services/catalog/seeds/0004_seed_ramai.sql from the product table.

Why a generator instead of 3.000 hand-written lines: 80 products x ~4 variants =
~320 INSERT rows with UNIQUE sku. One typo kills the whole seed job halfway.
Here the table is one line per product and the SQL is deterministic.

Idempotent by construction:
  * categories: ON CONFLICT (slug) DO UPDATE (name, position)
  * products:   ON CONFLICT (slug) DO UPDATE (name, brand, category, prices, image, status)
  * variants:   ON CONFLICT (sku) DO NOTHING  (stock never reset)
  * images:     5 sudut per produk (pos 0..4), per-position WHERE NOT EXISTS
  * old categories deleted LAST, and only when empty

Order matters: `products.category_id` is ON DELETE SET NULL, so 'sandal'/'sepatu'
must be deleted after every product has been remapped, or the 16 old products
silently vanish from all shelves.

  python3 scripts/gen-seed-catalog.py
"""
import hashlib
import os

OUT = os.path.join(os.path.dirname(__file__), "..", "services", "catalog", "seeds", "0004_seed_ramai.sql")

CATEGORIES = [
    ("sepatu-sneakers", "Sneakers", 10, "sneakers kasual, retro, lifestyle"),
    ("sepatu-running", "Running", 20, "sepatu lari, trail, race day"),
    ("sepatu-formal", "Formal & Kantor", 30, "pantofel, oxford, derby, loafer, monk"),
    ("sepatu-boots", "Boots", 40, "boots kulit, hiking, chelsea, chukka"),
    ("sandal-kasual", "Sandal Kasual", 50, "slide, jepit, selop, clog, arizona"),
    ("sandal-formal", "Sandal Formal", 60, "heel, wedge, flat strap, mule, selop pria"),
    ("sandal-outdoor", "Sandal Outdoor", 70, "sandal gunung, trekking, camp"),
    ("perawatan", "Perawatan", 80, "kit, sikat, wax, spray, insole, dustbag"),
]

# Kosakata warna TERTUTUP (10). FilterSidebar menampilkan chip per nilai unik;
# "Navy Gelap" + "Navy" = dua chip untuk satu warna.
COLORS = {
    "Hitam": "HTM", "Putih": "PTH", "Coklat": "CKT", "Tan": "TAN", "Abu": "ABU",
    "Navy": "NVY", "Hijau": "HIJ", "Merah": "MER", "Biru": "BRU", "Nude": "NUD",
}

CAT_CODE = {
    "sepatu-sneakers": "SNK", "sepatu-running": "RUN", "sepatu-formal": "FRM",
    "sepatu-boots": "BOT", "sandal-kasual": "SKL", "sandal-formal": "SFL",
    "sandal-outdoor": "SOD", "perawatan": "PRW",
}
BRAND_CODE = {
    "Nike": "NIK", "Adidas": "ADI", "Puma": "PUM", "New Balance": "NBL",
    "Vans": "VAN", "Converse": "CON", "Reebok": "REE", "Skechers": "SKE",
    "ASICS": "ASC", "Onitsuka Tiger": "ONT", "HOKA": "HOK", "Salomon": "SAL",
    "Dr. Martens": "DMT", "Birkenstock": "BIR", "Crocs": "CRO", "Langkah": "LKH",
}

# 5 sudut per produk. (position, suffix di URL, alt). Suffix "" = <slug>.svg
# lama (hero, tampak samping) yang tetap dipakai hero_image; sisanya -2..-5.
VIEWS = [
    (0, ".svg", " tampak samping"),
    (1, "-2.svg", " tampak 3/4"),
    (2, "-3.svg", " tampak atas"),
    (3, "-4.svg", " sol"),
    (4, "-5.svg", " detail material"),
]

# (slug, nama, brand, kategori, harga, compare_at_price)  — spec §3, 80 baris.
PRODUCTS = [
    ("sepatu-sneakers-kanvas-putih", "Sepatu Sneakers Kanvas Putih", "Adidas", "sepatu-sneakers", 429_000, None),
    ("sepatu-sneakers-kulit-putih", "Sepatu Sneakers Kulit Putih", "Adidas", "sepatu-sneakers", 749_000, None),
    ("sepatu-running-ringan", "Sepatu Running Ringan Mesh", "Nike", "sepatu-running", 599_000, None),
    ("sepatu-running-trail-hijau", "Sepatu Running Trail Hijau", "Nike", "sepatu-running", 649_000, None),
    ("sepatu-pantofel-kulit-hitam", "Sepatu Pantofel Kulit Hitam", "Skechers", "sepatu-formal", 899_000, None),
    ("sepatu-oxford-kerja-hitam", "Sepatu Oxford Kerja Hitam", "Reebok", "sepatu-formal", 849_000, None),
    ("sepatu-loafer-suede-coklat", "Sepatu Loafer Suede Coklat", "New Balance", "sepatu-formal", 689_000, None),
    ("sepatu-sekolah-hitam", "Sepatu Sekolah Hitam", "New Balance", "sepatu-formal", 259_000, None),
    ("sepatu-boot-kulit-coklat", "Sepatu Boot Kulit Coklat", "Converse", "sepatu-boots", 1_199_000, None),
    ("sandal-gunung-outdoor", "Sandal Gunung Outdoor", "Puma", "sandal-outdoor", 299_000, None),
    ("sandal-slide-kasual", "Sandal Slide Kasual", "Puma", "sandal-kasual", 149_000, None),
    ("sandal-jepit-kulit-wanita", "Sandal Jepit Kulit Wanita", "Vans", "sandal-kasual", 189_000, None),
    ("sandal-selop-kulit-pria", "Sandal Selop Kulit Pria", "Converse", "sandal-kasual", 269_000, None),
    ("sandal-kulit-pria-coklat", "Sandal Kulit Pria Coklat", "Vans", "sandal-kasual", 349_000, None),
    ("sandal-formal-wanita-heel", "Sandal Formal Wanita Heel 5cm", "Reebok", "sandal-formal", 459_000, None),
    ("sandal-flat-formal-wanita", "Sandal Flat Formal Wanita", "Skechers", "sandal-formal", 329_000, None),
    ("sneakers-retro-high-og-chicago", "Sneakers Retro High OG Chicago Merah Putih", "Nike", "sepatu-sneakers", 1_899_000, 2_299_000),
    ("sneakers-low-og-sp-traviss-olive", "Sneakers Low OG SP Travis Medium Olive", "Nike", "sepatu-sneakers", 2_450_000, None),
    ("sneakers-9060-black-castlerock", "Sneakers 9060 Black Castlerock Grey", "New Balance", "sepatu-sneakers", 1_749_000, 1_999_000),
    ("sneakers-530-white-silver-navy", "Sneakers 530 White Silver Navy", "New Balance", "sepatu-sneakers", 1_249_000, None),
    ("sneakers-speedcat-og-silver-black", "Sneakers Speedcat OG Metallic Silver Black", "Puma", "sepatu-sneakers", 1_399_000, None),
    ("sneakers-suede-classic-white-green", "Sneakers Suede Classic White Green", "Puma", "sepatu-sneakers", 899_000, 1_099_000),
    ("sneakers-old-skool-hitam-putih", "Sneakers Old Skool Hitam Putih", "Vans", "sepatu-sneakers", 799_000, None),
    ("sneakers-knu-skool-suede-tan", "Sneakers Knu Skool Suede Tan", "Vans", "sepatu-sneakers", 949_000, None),
    ("sneakers-chuck-70-high-hitam", "Sneakers Chuck 70 High Hitam", "Converse", "sepatu-sneakers", 849_000, None),
    ("sneakers-mexico-66-putih-biru", "Sneakers Mexico 66 Putih Biru", "Onitsuka Tiger", "sepatu-sneakers", 1_299_000, 1_499_000),
    ("sneakers-gel-kayano-14-white-silver", "Sneakers Gel-Kayano 14 White Pure Silver Slate Grey", "ASICS", "sepatu-sneakers", 1_649_000, None),
    ("sneakers-club-c85-putih-hijau", "Sneakers Club C 85 Putih Hijau", "Reebok", "sepatu-sneakers", 749_000, None),
    ("running-gel-nimbus-26-putih", "Sepatu Running Gel-Nimbus 26 Putih", "ASICS", "sepatu-running", 2_099_000, None),
    ("running-gel-cumulus-25-hitam", "Sepatu Running Gel-Cumulus 25 Hitam", "ASICS", "sepatu-running", 1_599_000, 1_799_000),
    ("running-pegasus-41-biru", "Sepatu Running Pegasus 41 Biru", "Nike", "sepatu-running", 1_749_000, None),
    ("running-vaporfly-3-volt", "Sepatu Running Vaporfly 3 Volt", "Nike", "sepatu-running", 3_299_000, None),
    ("running-clifton-9-abu", "Sepatu Running Clifton 9 Abu", "HOKA", "sepatu-running", 2_299_000, None),
    ("running-speedgoat-5-putih", "Sepatu Running Speedgoat 5 Putih", "HOKA", "sepatu-running", 2_899_000, 3_199_000),
    ("running-sense-ride-5-hitam", "Sepatu Running Sense Ride 5 Hitam", "Salomon", "sepatu-running", 1_899_000, 2_099_000),
    ("running-1080v13-biru", "Sepatu Running 1080v13 Biru", "New Balance", "sepatu-running", 1_949_000, None),
    ("formal-derby-kulit-hitam", "Sepatu Formal Derby Kulit Hitam", "Skechers", "sepatu-formal", 1_049_000, None),
    ("formal-monk-strap-coklat", "Sepatu Formal Monk Strap Coklat", "Reebok", "sepatu-formal", 1_149_000, 1_299_000),
    ("formal-loafer-penny-hitam", "Sepatu Formal Loafer Penny Hitam", "New Balance", "sepatu-formal", 969_000, None),
    ("formal-oxford-cap-toe-coklat", "Sepatu Formal Oxford Cap Toe Coklat", "Skechers", "sepatu-formal", 1_249_000, None),
    ("formal-chelsea-kulit-hitam", "Sepatu Formal Chelsea Kulit Hitam", "Dr. Martens", "sepatu-formal", 1_899_000, 2_199_000),
    ("formal-slip-on-kulit-navy", "Sepatu Formal Slip-On Kulit Navy", "Reebok", "sepatu-formal", 899_000, None),
    ("boots-1460-kulit-hitam", "Boots 1460 Kulit Hitam 8 Eye", "Dr. Martens", "sepatu-boots", 2_499_000, None),
    ("boots-1460-pascal-coklat", "Boots 1460 Pascal Coklat", "Dr. Martens", "sepatu-boots", 2_299_000, 2_599_000),
    ("boots-chelsea-suede-tan", "Boots Chelsea Suede Tan", "Dr. Martens", "sepatu-boots", 2_199_000, None),
    ("boots-hiking-gtx-coklat", "Boots Hiking GTX Coklat", "Salomon", "sepatu-boots", 2_749_000, None),
    ("boots-hiking-mid-abu", "Boots Hiking Mid Abu", "Salomon", "sepatu-boots", 1_999_000, 2_299_000),
    ("boots-engineer-kulit-hitam", "Boots Engineer Kulit Hitam", "Converse", "sepatu-boots", 1_799_000, None),
    ("boots-chukka-suede-coklat", "Boots Chukka Suede Coklat", "Vans", "sepatu-boots", 1_449_000, None),
    ("sandal-slide-eva-hitam", "Sandal Slide EVA Hitam", "Crocs", "sandal-kasual", 349_000, None),
    ("sandal-clog-classic-navy", "Sandal Clog Classic Navy", "Crocs", "sandal-kasual", 749_000, None),
    ("sandal-arizona-suede-tan", "Sandal Arizona Suede Tan", "Birkenstock", "sandal-kasual", 1_299_000, None),
    ("sandal-gizeh-kulit-coklat", "Sandal Gizeh Kulit Coklat", "Birkenstock", "sandal-kasual", 1_099_000, 1_299_000),
    ("sandal-jepit-eva-hitam", "Sandal Jepit EVA Hitam", "Crocs", "sandal-kasual", 229_000, None),
    ("sandal-selop-tenun-navy", "Sandal Selop Tenun Navy", "Vans", "sandal-kasual", 319_000, None),
    ("sandal-slide-sport-biru", "Sandal Slide Sport Biru", "Puma", "sandal-kasual", 399_000, None),
    ("sandal-kulit-wanita-nude", "Sandal Kulit Wanita Nude", "Birkenstock", "sandal-kasual", 899_000, None),
    ("sandal-heel-strap-hitam-7cm", "Sandal Heel Strap Hitam 7cm", "Skechers", "sandal-formal", 599_000, None),
    ("sandal-heel-block-nude-5cm", "Sandal Heel Block Nude 5cm", "Reebok", "sandal-formal", 549_000, 649_000),
    ("sandal-flat-strap-kulit-hitam", "Sandal Flat Strap Kulit Hitam", "Skechers", "sandal-formal", 429_000, None),
    ("sandal-flat-bandol-nude", "Sandal Flat Bandol Nude", "Reebok", "sandal-formal", 389_000, None),
    ("sandal-wedge-kulit-coklat", "Sandal Wedge Kulit Coklat", "Skechers", "sandal-formal", 679_000, None),
    ("sandal-mule-heel-hitam", "Sandal Mule Heel Hitam", "Reebok", "sandal-formal", 519_000, None),
    ("sandal-formal-pria-selop-hitam", "Sandal Formal Pria Selop Hitam", "Dr. Martens", "sandal-formal", 899_000, None),
    ("sandal-formal-pria-monk-coklat", "Sandal Formal Pria Monk Coklat", "Dr. Martens", "sandal-formal", 1_049_000, 1_149_000),
    ("sandal-gunung-ct-quantum-hitam", "Sandal Gunung CT Quantum Hitam", "Salomon", "sandal-outdoor", 1_399_000, None),
    ("sandal-gunung-webbing-abu", "Sandal Gunung Webbing Abu", "Salomon", "sandal-outdoor", 899_000, None),
    ("sandal-trekking-kulit-coklat", "Sandal Trekking Kulit Coklat", "Puma", "sandal-outdoor", 749_000, 849_000),
    ("sandal-trail-strap-hitam", "Sandal Trail Strap Hitam", "Puma", "sandal-outdoor", 559_000, None),
    ("sandal-gunung-wanita-hijau", "Sandal Gunung Wanita Hijau", "Salomon", "sandal-outdoor", 799_000, None),
    ("sandal-hiking-waterproof-coklat", "Sandal Hiking Waterproof Coklat", "Puma", "sandal-outdoor", 649_000, None),
    ("sandal-camp-slide-hitam", "Sandal Camp Slide Hitam", "HOKA", "sandal-outdoor", 699_000, None),
    ("perawatan-kit-pembersih-sneakers", "Kit Pembersih Sneakers 5-in-1", "Langkah", "perawatan", 149_000, None),
    ("perawatan-sikat-sepatu", "Sikat Sepatu Bulu Lembut", "Langkah", "perawatan", 149_000, None),
    ("perawatan-wax-kulit-100ml", "Wax Perawatan Kulit 100ml", "Langkah", "perawatan", 179_000, None),
    ("perawatan-spray-anti-air-300ml", "Spray Anti Air 300ml", "Langkah", "perawatan", 199_000, None),
    ("perawatan-cleaner-suede-250ml", "Cleaner Suede 250ml", "Langkah", "perawatan", 189_000, None),
    ("perawatan-deodorizer-spray", "Deodorizer Spray 150ml", "Langkah", "perawatan", 159_000, None),
    ("perawatan-insole-ortho", "Insole Ortho Support", "Langkah", "perawatan", 249_000, None),
    ("perawatan-dustbag-sepatu", "Dustbag Sepatu Bahan Flanel", "Langkah", "perawatan", 169_000, None),
]

# Nama produk menyebut warnanya; dipakai untuk warna varian utama supaya
# "Sneakers Old Skool Hitam Putih" tidak tiba-tiba berwarna hijau.
COLOR_WORDS = [
    ("hitam", "Hitam"), ("black", "Hitam"), ("putih", "Putih"), ("white", "Putih"),
    ("coklat", "Coklat"), ("brown", "Coklat"), ("tan", "Tan"), ("abu", "Abu"),
    ("grey", "Abu"), ("gray", "Abu"), ("castlerock", "Abu"), ("navy", "Navy"),
    ("hijau", "Hijau"), ("green", "Hijau"), ("olive", "Hijau"), ("merah", "Merah"),
    ("red", "Merah"), ("chicago", "Merah"), ("biru", "Biru"), ("blue", "Biru"),
    ("nude", "Nude"), ("volt", "Hijau"),
]


def h(slug: str) -> str:
    return hashlib.md5(slug.encode()).hexdigest()


def primary_color(name: str, slug: str) -> str:
    low = name.lower()
    for word, color in COLOR_WORDS:
        if word in low:
            return color
    if slug.startswith("perawatan-"):
        return ["Abu", "Hitam", "Navy"][int(h(slug)[0:2], 16) % 3]
    return list(COLORS)[int(h(slug)[4:6], 16) % len(COLORS)]


def secondary_color(primary: str, slug: str) -> str:
    pool = [c for c in COLORS if c != primary]
    return pool[int(h(slug)[8:10], 16) % len(pool)]


def size_band(category: str, slug: str):
    if category == "perawatan":
        return []
    if category == "sandal-formal":
        start = 36 + int(h(slug)[12:14], 16) % 2  # 36-37, wanita
        return [str(start + i) for i in range(4)]
    if category == "sandal-kasual" or category == "sandal-outdoor":
        start = 38 + int(h(slug)[12:14], 16) % 2
        return [str(start + i) for i in range(4)]
    start = 39 + int(h(slug)[12:14], 16) % 2  # sepatu
    return [str(start + i) for i in range(4)]


def variants_for(slug: str, name: str, category: str, price: int):
    """3-5 varian per produk. Perawatan: satu varian tanpa ukuran."""
    if category == "perawatan":
        color = primary_color(name, slug)
        weight = 150 + int(h(slug)[16:18], 16) % 250
        return [("ONE", None, color, price, 2 + int(h(slug)[18:20], 16) % 19, weight)]

    primary = primary_color(name, slug)
    secondary = secondary_color(primary, slug)
    sizes = size_band(category, slug)
    out = []
    # warna utama: 3 ukuran (atau 4 kalau hash genap)
    n_main = 3 + int(h(slug)[20:22], 16) % 2
    for size in sizes[:n_main]:
        stock = 2 + int(h(slug + size)[24:26], 16) % 19
        weight = (300 if category.startswith("sepatu") else 220) + int(h(slug + size)[26:28], 16) % 120
        out.append((size, "EU", primary, price, stock, weight))
    # warna kedua: 1 ukuran (kadang tidak ada, supaya jumlahnya 3-5)
    if int(h(slug)[22:24], 16) % 3 != 0:
        size = sizes[1]
        stock = 2 + int(h(slug + secondary)[24:26], 16) % 15
        weight = (300 if category.startswith("sepatu") else 220) + int(h(slug + secondary)[26:28], 16) % 120
        out.append((size, "EU", secondary, price, stock, weight))
    return out


def q(s: str) -> str:
    return "'" + s.replace("'", "''") + "'"


def main() -> int:
    skus, colors_used = set(), set()
    rows = []
    for slug, name, brand, category, price, compare in PRODUCTS:
        assert brand in BRAND_CODE, brand
        assert category in CAT_CODE, category
        if compare is not None:
            assert compare > price, f"{slug}: compare_at_price harus > base_price"
        code = h(slug)[:2].upper()
        for size, system, color, vprice, stock, weight in variants_for(slug, name, category, price):
            assert color in COLORS, f"{slug}: warna {color} di luar kosakata tertutup"
            colors_used.add(color)
            # Segmen 2 huruf dari hash slug membedakan dua produk yang
            # kategori+brand+warna+ukurannya kebetulan sama; assert di bawah
            # menjaga kalau bentrok (sku UNIQUE -> job seed mati di tengah).
            sku = "-".join(["LKH", CAT_CODE[category], BRAND_CODE[brand], code,
                            size if size != "ONE" else "ONE", COLORS[color]])
            assert sku not in skus, f"SKU duplikat: {sku}"
            skus.add(sku)
            rows.append((slug, sku, size, system, color, vprice, stock, weight, name, brand, category, price, compare))

    assert len({p[0] for p in PRODUCTS}) == len(PRODUCTS) == 80, "produk harus 80 dan slug unik"
    assert len(colors_used) <= 10, colors_used

    L = []
    L.append("-- auto-generated oleh scripts/gen-seed-catalog.py — jangan edit tangan.")
    L.append("-- 8 kategori, 80 produk, %d varian, 80 gambar. Idempoten." % len(rows))
    L.append("-- Urutan: kategori -> produk (upsert) -> varian -> gambar -> hapus kategori lama.")
    L.append("-- 'sandal'/'sepatu' dihapus BELAKANGAN: category_id ON DELETE SET NULL, jadi")
    L.append("-- menghapus lebih dulu akan mengosongkan kategori 16 produk lama tanpa error.")
    L.append("")
    L.append("-- 1. Kategori (upsert nama + posisi).")
    L.append("INSERT INTO catalog.categories (slug, name, position) VALUES")
    L.append(",\n".join(f"    ({q(s)}, {q(n)}, {pos})" for s, n, pos, _ in CATEGORIES))
    L.append("ON CONFLICT (slug) DO UPDATE")
    L.append("    SET name = EXCLUDED.name, position = EXCLUDED.position;")
    L.append("")

    # 2. Produk: satu upsert per produk (harga & brand ikut diperbarui supaya
    #    re-run menyembuhkan baris yang diubah manual).
    L.append("-- 2. Produk (upsert per slug; slug lama tidak berubah -> URL tetap hidup).")
    for slug, name, brand, category, price, compare in PRODUCTS:
        cmp_sql = str(compare) if compare is not None else "NULL"
        desc = (f"{name} dari {brand}. Ilustrasi katalog Langkah; warna dan kombinasi "
                f"dibuat sendiri, bukan SKU resmi merek mana pun.")
        seo_title = f"{name} | Langkah"
        seo_desc = f"{name} pilihan di kategori {category.replace('-', ' ')}. Gratis tukar ukuran."
        L.append("INSERT INTO catalog.products")
        L.append("    (slug, name, description, brand, category_id, base_price, compare_at_price,")
        L.append("     status, hero_image, seo_title, seo_description)")
        L.append("SELECT")
        L.append(f"    {q(slug)}, {q(name)}, {q(desc)}, {q(brand)}, c.id, {price}, {cmp_sql},")
        L.append(f"    'active', {q('/products/' + slug + '.svg')}, {q(seo_title)}, {q(seo_desc)}")
        L.append("FROM catalog.categories c WHERE c.slug = " + q(category))
        L.append("ON CONFLICT (slug) DO UPDATE SET")
        L.append("    name = EXCLUDED.name, brand = EXCLUDED.brand, category_id = EXCLUDED.category_id,")
        L.append("    base_price = EXCLUDED.base_price, compare_at_price = EXCLUDED.compare_at_price,")
        L.append("    hero_image = EXCLUDED.hero_image, status = 'active';")
        L.append("")

    # 3. Varian: ON CONFLICT (sku) DO NOTHING — stok tidak direset saat re-run.
    L.append("-- 3. Varian (stok deterministik; SKU unik -> re-run tidak menimpa stok terjual).")
    by_product = {}
    for r in rows:
        by_product.setdefault(r[0], []).append(r)
    for slug, *_ in PRODUCTS:
        vs = by_product[slug]
        L.append("INSERT INTO catalog.product_variants")
        L.append("    (product_id, sku, size, size_system, color, price, stock, weight_gram)")
        L.append("SELECT p.id, v.sku, v.size, v.size_system, v.color, v.price, v.stock, v.weight_gram")
        L.append("FROM catalog.products p")
        L.append("JOIN (VALUES")
        vals = []
        for (_, sku, size, system, color, vprice, stock, weight, *_rest) in vs:
            vals.append(f"    ({q(sku)}, {q(size) if size != 'ONE' else 'NULL'}, "
                        f"{q(system) if system else 'NULL'}, {q(color)}, {vprice}, {stock}, {weight})")
        L.append(",\n".join(vals))
        L.append(") AS v(sku, size, size_system, color, price, stock, weight_gram) ON true")
        L.append("WHERE p.slug = " + q(slug))
        L.append("ON CONFLICT (sku) DO NOTHING;")
        L.append("")

    # 4. Gambar: 5 sudut per produk, idempoten per (product, position).
    #    Tidak butuh UNIQUE index: WHERE NOT EXISTS per posisi membuat re-run
    #    menambah yang kurang tanpa menyentuh yang sudah ada, dan produk yang
    #    masih punya 1 baris lama (posisi 0) otomatis dilengkapi 1..4.
    L.append("-- 4. Gambar: 5 sudut per produk (samping, 3/4, atas, sol, detail).")
    L.append("INSERT INTO catalog.product_images (product_id, url, alt, position)")
    L.append("SELECT p.id, '/products/' || p.slug || v.suffix, p.name || v.alt, v.pos")
    L.append("FROM catalog.products p")
    L.append("JOIN (VALUES")
    L.append(",\n".join(f"    ({pos}, {q(suffix)}, {q(alt)})" for pos, suffix, alt in VIEWS))
    L.append(") AS v(pos, suffix, alt) ON true")
    L.append("WHERE NOT EXISTS (SELECT 1 FROM catalog.product_images i"
             " WHERE i.product_id = p.id AND i.position = v.pos);")
    L.append("")

    # 5. Kategori lama: hanya kalau benar-benar kosong.
    L.append("-- 5. Kategori lama dihapus terakhir, dan hanya bila sudah kosong.")
    L.append("DELETE FROM catalog.categories WHERE slug IN ('sandal', 'sepatu')")
    L.append("  AND NOT EXISTS (SELECT 1 FROM catalog.products p WHERE p.category_id = catalog.categories.id);")
    L.append("")

    open(OUT, "w").write("\n".join(L))
    print(f"wrote {OUT}")
    print(f"{len(PRODUCTS)} produk, {len(rows)} varian, {len(colors_used)} warna")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
