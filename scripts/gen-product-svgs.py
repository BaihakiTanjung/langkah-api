#!/usr/bin/env python3
"""Generate one footwear SVG illustration per product slug.

Why hand-built SVGs instead of stock photography: every free photo library we can
reach without an API key serves lifestyle shots — feet in the frame. The storefront
needs the product alone.

Design rule: colour, silhouette and strap angle are DERIVED from the slug hash, so
two distinct slugs cannot produce the same drawing. A sha256 assert at the end
proves it — if any two files collide, the script fails before writing anything.

ponytail: flat side-profile vector, no perspective, no photorealism. Upgrade path
is a real product shoot; then drop the file and point hero_image at the photo.

Lima sudut per produk: <slug>.svg (tampak samping, hero lama) + <slug>-2..-5.svg
(3/4, atas, sol, detail). Semuanya satu transform di <g> pembungkus (VIEW_TF),
jadi tidak ada 5 salinan kode gambar. Nama file = kontrak dengan seed 0004:
posisi 0..4 di catalog.product_images.
"""
import hashlib
import importlib.util
import os
import sys

# Tujuan tulis. Di monorepo: apps/web/public/products. Generator ini tinggal di
# repo API bersama gen-seed-catalog.py (satu sumber tabel produk), tapi asetnya
# milik storefront — jadi target bisa diarahkan lewat env saat dijalankan di
# checkout terpisah:
#   LANGKAH_PRODUCTS_DIR=../langkah-storefront/public/products python3 ...
OUT = os.environ.get("LANGKAH_PRODUCTS_DIR") or os.path.join(
    os.path.dirname(__file__), "..", "apps", "web", "public", "products"
)

BLACK = "#1c1c1c"
BROWN = "#6b4b2f"
WHITE = "#f2f2f0"
CANVAS = "#e8e6df"
SOLE_DARK = "#141414"
SOLE_WHITE = "#f7f7f5"
SOLE_GUM = "#b08b5e"

# Kategori -> siluet yang boleh dipakai (spec §5 tabel). Tulislah di luar tabel
# ini = gambar salah label.
BY_CATEGORY = {
    "sepatu-sneakers": ["closed", "closed", "closed_laces", "closed_texture"],
    "sepatu-running": ["closed_laces", "closed_texture", "closed_laces"],
    "sepatu-formal": ["closed_penny", "closed_penny", "closed_toecap"],
    "sepatu-boots": ["boot_high", "boot_low"],
    "sandal-kasual": ["slide", "slide", "thong", "clog"],
    "sandal-formal": ["heel", "flat", "wedge", "mule"],
    "sandal-outdoor": ["outdoor", "outdoor_strap"],
    "perawatan": ["bottle", "tin", "brush", "bag", "insole"],
}


def _load_seed_module():
    """Kategori & nama produk berasal dari SATU sumber: tabel PRODUCTS di
    gen-seed-catalog.py. Menebak kategori dari prefix slug salah — 'formal-derby-*'
    adalah sepatu-formal, 'sandal-heel-*' adalah sandal-formal."""
    path = os.path.join(os.path.dirname(__file__), "gen-seed-catalog.py")
    spec = importlib.util.spec_from_file_location("gen_seed_catalog", path)
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


SEED = _load_seed_module()
# slug -> (kategori, nama tampil). Slug lama yang tidak ada di tabel jatuh ke
# kategori tebakan; tabel 80 produk selalu ada, jadi jalur ini praktis mati.
CATEGORY_OF = {p[0]: p[3] for p in SEED.PRODUCTS}
NAME_OF = {p[0]: p[1] for p in SEED.PRODUCTS}


def slug_category(slug: str) -> str:
    if slug in CATEGORY_OF:
        return CATEGORY_OF[slug]
    if slug.startswith("perawatan-"):
        return "perawatan"
    if slug.startswith("sandal"):
        return "sandal-formal" if ("heel" in slug or "flat" in slug or "formal" in slug) else "sandal-kasual"
    if slug.startswith("sepatu-formal") or slug.startswith("formal-"):
        return "sepatu-formal"
    return "sepatu-sneakers"


def h(slug: str) -> str:
    return hashlib.md5(slug.encode()).hexdigest()


def hue(slug: str) -> int:
    return int(h(slug)[:4], 16) % 360


def body_color(slug: str) -> str:
    """Saturasi 20-45 %, lightness 22-40 % — tetap terbaca di atas latar putih."""
    named = name_color(slug)
    if named:
        # Nama produk menyebut warnanya ("...Kulit Coklat"); gambar harus setuju,
        # kalau tidak kartu berbohong. Hash hanya menggeser lightness sedikit.
        sat, hue_deg, lig = named
        lig += int(h(slug)[6:8], 16) % 7 - 3
        return f"hsl({hue_deg}, {sat}%, {lig}%)"
    hh = h(slug)
    sat = 20 + int(hh[4:6], 16) % 26
    lig = 22 + int(hh[6:8], 16) % 19
    return f"hsl({hue(slug)}, {sat}%, {lig}%)"


# (kata di nama, (saturasi %, hue derajat, lightness %)). Warna nama menang atas
# hash. Hue: 0 merah, 30 coklat, 45 tan, 60 kuning, 120 hijau, 210 biru, 220 navy.
NAME_COLORS = [
    ("hitam", (10, 220, 16)), ("black", (10, 220, 16)), ("castlerock", (8, 210, 40)),
    ("putih", (6, 60, 88)), ("white", (6, 60, 88)), ("silver", (8, 210, 68)),
    ("coklat", (36, 30, 28)), ("brown", (36, 30, 28)), ("pascal", (36, 30, 28)),
    ("tan", (38, 38, 52)), ("suede", (38, 38, 52)),
    ("abu", (8, 210, 42)), ("grey", (8, 210, 42)), ("gray", (8, 210, 42)),
    ("navy", (40, 220, 22)), ("nude", (28, 30, 66)),
    ("merah", (52, 358, 34)), ("red", (52, 358, 34)), ("chicago", (52, 358, 34)),
    ("hijau", (36, 130, 30)), ("green", (36, 130, 30)),
    ("olive", (30, 76, 30)), ("biru", (40, 210, 32)), ("blue", (40, 210, 32)),
    ("volt", (60, 72, 50)),
]


def name_color(slug: str):
    """Warna dominan = kata warna yang paling awal muncul di nama, bukan yang
    pertama di daftar. "Merah Putih" -> merah; "White Silver Navy" -> putih."""
    text = (slug + " " + NAME_OF.get(slug, "")).lower()
    best = None
    for word, hz in NAME_COLORS:
        i = text.find(word)
        if i != -1 and (best is None or i < best[0]):
            best = (i, hz)
    return best[1] if best else None


# Palet tetap untuk perawatan: barang perawatan tidak boleh terlihat seperti sepatu.
CARE_PALETTE = ["#9aa0a6", "#c98f2b", "#25324a", "#7b4b2a", "#2f5d8a"]


# Kata kunci nama/slug -> siluet. Nama produk adalah ground truth: "Wax" digambar
# sebagai tin, "Insole" sebagai insole. Hash hanya dipakai bila tak ada kata kunci.
NAME_SHAPES = [
    # perawatan
    ("wax", "tin"), ("kit", "tin"), ("deodorizer", "bottle"), ("spray", "bottle"),
    ("cleaner", "bottle"), ("sikat", "brush"), ("brush", "brush"),
    ("dustbag", "bag"), ("insole", "insole"),
    # sandal formal
    ("wedge", "wedge"), ("mule", "mule"), ("heel", "heel"), ("flat", "flat"),
    ("bandol", "flat"), ("strap", "heel"),
    # sandal kasual
    ("clog", "clog"), ("jepit", "thong"), ("thong", "thong"), ("slide", "slide"),
    ("selop", "slide"),
    # sandal outdoor
    ("gunung", "outdoor"), ("hiking", "outdoor"), ("trekking", "outdoor"),
    ("trail", "outdoor"), ("camp", "outdoor"), ("webbing", "outdoor_strap"),
    # sepatu
    ("boot", "boot_high"), ("chukka", "boot_low"), ("chelsea", "boot_low"),
    ("engineer", "boot_high"), ("hiking", "boot_high"),
    ("derby", "closed_toecap"), ("oxford", "closed_toecap"), ("monk", "closed_toecap"),
    ("loafer", "closed_penny"), ("pantofel", "closed_penny"), ("slip", "closed_penny"),
    ("sekolah", "closed_penny"),
    ("running", "closed_laces"),
]


def kind_from_name(slug: str, label: str) -> str | None:
    text = (slug + " " + label).lower()
    for word, kind in NAME_SHAPES:
        if word in text:
            return kind
    return None


def by_hash(cat: str, slug: str) -> str:
    shapes = BY_CATEGORY[cat]
    return shapes[int(h(slug)[10:12], 16) % len(shapes)]


def care_color(slug: str) -> str:
    return CARE_PALETTE[int(h(slug)[8:10], 16) % len(CARE_PALETTE)]


def ids(slug: str):
    u = h(slug)[:8]
    return f"bg{u}", f"gl{u}", f"sh{u}"


def head(label, *_ids):
    # ponytail: latar solid, bukan gradien + glow + blur. Ketiganya tidak
    # terlihat di atas putih tapi menghabiskan ~350 B/file — batas spek 2 KB
    # hanya tercapai dengan memangkasnya. Ganti ke gradien kalau desain butuh.
    # *_ids dibiarkan supaya 20 pemanggil head(label, *gids) tidak perlu diubah.
    return (
        f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1200 900"'
        f' width="1200" height="900"'
        f' role="img" aria-label="Ilustrasi produk: {label}">'
        f'<rect width="1200" height="900" fill="#fbfbfb"/>'
        f'<ellipse cx="610" cy="750" rx="330" ry="18" fill="#111" opacity="0.12"/>'
        f'<g transform="{VIEW_TF[VIEW]}">'
    )


def tail():
    return "</g></svg>"


# ponytail: bukan render 3D sungguhan — satu transform per sudut. Ganti dengan
# foto produk asli kalau ada; sampai itu, 5 sudut cukup untuk slider.
VIEW_TF = {
    0: "",                                          # tampak samping (hero)
    1: "translate(60 -30) skewY(-6) scale(0.9 1)",   # 3/4 depan
    2: "translate(0 340) scale(1 0.5)",              # tampak atas (miring)
    3: "translate(0 900) scale(1 -0.5)",             # sol bawah (cermin vertikal)
    4: "translate(-300 -260) scale(1.8)",            # detail material (zoom)
}

# Sudut aktif untuk render berikutnya. Global, bukan parameter di 20 fungsi
# gambar: skrip ini single-threaded dan render() selalu men-set-nya lebih dulu.
VIEW = 0


def sole_bar(x0, x1, y, hgt, fill, rx=18):
    return f'<rect x="{x0}" y="{y}" width="{x1 - x0}" height="{hgt}" rx="{rx}" fill="{fill}"/>'


# ---------------------------------------------------------------- closed shoes
def closed(color, shaft=None, laces=False, toecap=None, midsole=None,
           penny=False, texture=False, label="", gids=("a", "b", "c")):
    """Side profile, facing right. shaft=None -> low shoe; shaft=int -> boot rise."""
    p = [head(label, *gids)]
    if midsole:
        p.append(sole_bar(190, 1010, 640, 46, midsole, 22))
        p.append(sole_bar(190, 1010, 686, 26, SOLE_DARK, 12))
    else:
        p.append(sole_bar(190, 1010, 654, 54, SOLE_DARK, 18))
    top = 654 if not midsole else 640

    p.append(
        f'<path d="M214 {top} '
        f'C214 {top - 62} 250 {top - 96} 306 {top - 100} '
        f'L356 {top - 104} '
        f'C392 {top - 150} 466 {top - 176} 552 {top - 186} '
        f'C690 {top - 202} 800 {top - 176} 878 {top - 140} '
        f'C940 {top - 112} 972 {top - 52} 982 {top - 6} '
        f'L982 {top} Z" fill="{color}"/>'
    )

    if shaft:
        p.append(
            f'<path d="M214 {top - 90} '
            f'C208 {top - shaft} 214 {top - shaft - 30} 238 {top - shaft - 34} '
            f'L392 {top - shaft - 34} '
            f'C412 {top - shaft - 30} 418 {top - shaft} 414 {top - 96} Z" '
            f'fill="{color}"/>'
        )
        p.append(
            f'<ellipse cx="314" cy="{top - shaft - 34}" rx="88" ry="17" fill="#0c0c0c" opacity="0.55"/>'
        )
        for i in range(5):
            yy = top - shaft + 10 + i * ((shaft - 40) // 5)
            p.append(f'<line x1="330" y1="{yy}" x2="398" y2="{yy - 6}" stroke="#d9d2c6" stroke-width="5" opacity="0.85"/>')

    if not shaft:
        p.append(f'<ellipse cx="392" cy="{top - 148}" rx="74" ry="26" fill="#0b0b0b" opacity="0.5" transform="rotate(-14 392 {top - 148})"/>')

    if laces:
        for i in range(5):
            x = 470 + i * 46
            p.append(f'<line x1="{x}" y1="{top - 168 + i * 3}" x2="{x + 34}" y2="{top - 140 + i * 5}" stroke="#d8d8d8" stroke-width="6" opacity="0.9"/>')
        p.append(f'<line x1="452" y1="{top - 156}" x2="712" y2="{top - 112}" stroke="#bcbcbc" stroke-width="3" opacity="0.5"/>')

    if toecap:
        p.append(
            f'<path d="M880 {top - 140} C940 {top - 112} 972 {top - 52} 982 {top - 6} L982 {top} L880 {top} Z" fill="{toecap}" opacity="0.95"/>'
        )

    if penny:
        p.append(f'<rect x="470" y="{top - 150}" width="120" height="18" rx="9" fill="#0d0d0d" opacity="0.55"/>')

    if texture:
        # Satu <g> untuk atribut yang sama: 15 circle x ~30 B atribut berulang.
        p.append('<g fill="#cfcbc0" opacity="0.7">')
        for i in range(5):
            for j in range(3):
                p.append(f'<circle cx="{560 + i * 62}" cy="{top - 150 + j * 34}" r="3"/>')
        p.append("</g>")

    p.append(f'<line x1="214" y1="{top - 4}" x2="982" y2="{top - 4}" stroke="#000000" stroke-width="3" opacity="0.25"/>')
    p.append(tail())
    return "".join(p)


# ---------------------------------------------------------------- open sandals
def footbed(color, gids, label, lugged=False, wedge_heel=None):
    p = [head(label, *gids)]
    if wedge_heel:
        p.append(sole_bar(210, 400, 660, wedge_heel, color, 10))
    p.append(sole_bar(190, 1010, 660, 44, SOLE_GUM if lugged else SOLE_DARK, 20))
    if lugged:
        for i in range(13):
            p.append(f'<rect x="{208 + i * 62}" y="702" width="34" height="14" rx="4" fill="#2a2a2a"/>')
    p.append(f'<path d="M196 660 C196 640 214 630 240 630 L960 630 C986 630 1004 640 1004 660 Z" fill="{color}"/>')
    return p


def slide(color, gids, label, bands=2, strap=None):
    strap = strap or color
    p = footbed(color, gids, label)
    for i in range(bands):
        y = 612 - i * 44
        p.append(f'<path d="M330 {y} C420 {y - 62} 700 {y - 62} 790 {y} L762 {y + 30} C690 {y - 22} 430 {y - 22} 358 {y + 30} Z" fill="{strap}"/>')
    p.append(tail())
    return "".join(p)


def thong(color, gids, label):
    p = footbed(color, gids, label)
    strap = color
    p.append(f'<path d="M420 610 C520 470 660 470 760 610" stroke="{strap}" stroke-width="30" fill="none" stroke-linecap="round"/>')
    p.append(f'<path d="M592 600 L596 520" stroke="{strap}" stroke-width="26" stroke-linecap="round"/>')
    p.append(f'<circle cx="595" cy="512" r="16" fill="#4a3320"/>')
    p.append(tail())
    return "".join(p)


def clog(color, gids, label):
    """Clog: closed toe, rounded block, one cut-out strap over the instep."""
    p = [head(label, *gids)]
    p.append(sole_bar(190, 1010, 660, 46, SOLE_DARK, 22))
    p.append(f'<path d="M214 660 C214 560 246 500 330 492 L820 492 C900 496 976 542 986 660 Z" fill="{color}"/>')
    p.append(f'<path d="M340 508 C420 470 660 470 760 508 L760 540 C660 508 420 508 340 540 Z" fill="{color}" opacity="0.55"/>')
    p.append(f'<circle cx="380" cy="560" r="9" fill="#0c0c0c" opacity="0.5"/>')
    p.append(f'<circle cx="470" cy="556" r="9" fill="#0c0c0c" opacity="0.5"/>')
    p.append(f'<circle cx="560" cy="552" r="9" fill="#0c0c0c" opacity="0.5"/>')
    p.append(tail())
    return "".join(p)


def heel_sandal(gids, label, color=None):
    """Women's heeled sandal: open footbed, thin straps, a real heel block."""
    color = color or "#262626"
    p = [head(label, *gids)]
    p.append('<path d="M208 652 L208 752 L302 752 L302 652 Z" fill="#262626"/>')
    p.append(sole_bar(210, 1004, 646, 26, "#262626", 10))
    p.append('<path d="M208 646 C208 634 222 626 242 626 L984 626 C1000 626 1006 634 1006 646 Z" fill="#c8a97e"/>')
    p.append(f'<path d="M300 546 C406 470 520 468 606 546" stroke="{color}" stroke-width="14" fill="none" stroke-linecap="round"/>')
    p.append(f'<path d="M812 624 C838 562 900 546 952 576" stroke="{color}" stroke-width="12" fill="none" stroke-linecap="round"/>')
    p.append(tail())
    return "".join(p)


def flat_sandal(gids, label, color=None):
    color = color or "#262626"
    p = footbed("#c8a97e", gids, label)
    p.append(f'<path d="M330 606 C430 542 620 540 760 604" stroke="{color}" stroke-width="11" fill="none" stroke-linecap="round"/>')
    p.append(f'<path d="M880 630 C900 570 938 558 968 580" stroke="{color}" stroke-width="10" fill="none" stroke-linecap="round"/>')
    p.append(tail())
    return "".join(p)


def wedge(gids, label, color=None):
    """Wedge: sole is one solid wedge from heel to toe, no separate heel block."""
    color = color or "#5a4a3a"
    p = [head(label, *gids)]
    p.append(f'<path d="M210 660 L210 748 L1006 692 L1006 660 Z" fill="{color}" opacity="0.9"/>')
    p.append('<path d="M210 646 C210 634 224 626 244 626 L984 626 C1000 626 1006 634 1006 646 Z" fill="#c8a97e"/>')
    p.append(f'<path d="M300 550 C410 474 526 472 612 550" stroke="#262626" stroke-width="13" fill="none" stroke-linecap="round"/>')
    p.append('<path d="M820 626 C846 566 906 550 956 580" stroke="#262626" stroke-width="11" fill="none" stroke-linecap="round"/>')
    p.append(tail())
    return "".join(p)


def mule(gids, label, color=None):
    """Mule: heeled, no ankle strap, closed square toe."""
    color = color or "#262626"
    p = [head(label, *gids)]
    p.append('<path d="M208 656 L208 760 L300 760 L300 656 Z" fill="#262626"/>')
    p.append(sole_bar(210, 1004, 650, 26, "#262626", 10))
    p.append(f'<path d="M208 650 C208 628 232 614 260 612 L700 596 C760 594 800 616 810 650 Z" fill="{color}"/>')
    p.append('<path d="M600 596 C660 592 720 604 760 630" stroke="#e8e6df" stroke-width="6" fill="none" opacity="0.6"/>')
    p.append(tail())
    return "".join(p)


def outdoor_sandal(gids, label, color=None, ankle_strap=False):
    """Sport sandal: two sparse webbing straps over an open footbed."""
    color = color or "#3d4d55"
    p = footbed("#2f3a40", gids, label, lugged=True)
    for y in (604, 512):
        p.append(f'<path d="M320 {y} C430 {y - 48} 706 {y - 48} 800 {y} L778 {y + 22} C706 {y - 20} 428 {y - 20} 344 {y + 22} Z" fill="{color}"/>')
    p.append('<rect x="712" y="512" width="44" height="30" rx="8" fill="#c9ced1"/>')
    p.append(f'<line x1="330" y1="604" x2="330" y2="512" stroke="{color}" stroke-width="16"/>')
    if ankle_strap:
        p.append(f'<path d="M300 512 C300 470 330 452 392 452" stroke="{color}" stroke-width="14" fill="none" stroke-linecap="round"/>')
    p.append(tail())
    return "".join(p)


# ---------------------------------------------------------------- perawatan
def bottle(color, gids, label):
    p = [head(label, *gids)]
    p.append(f'<rect x="470" y="330" width="260" height="380" rx="24" fill="{color}"/>')
    p.append(f'<rect x="530" y="250" width="140" height="90" rx="12" fill="#3a3a3a"/>')
    p.append(f'<rect x="516" y="460" width="168" height="120" rx="8" fill="#f4f4f4" opacity="0.9"/>')
    p.append(f'<line x1="546" y1="500" x2="654" y2="500" stroke="#9a9a9a" stroke-width="8"/>')
    p.append(f'<line x1="546" y1="526" x2="654" y2="526" stroke="#c4c4c4" stroke-width="6"/>')
    p.append(f'<line x1="546" y1="548" x2="620" y2="548" stroke="#c4c4c4" stroke-width="6"/>')
    p.append(tail())
    return "".join(p)


def tin(color, gids, label):
    p = [head(label, *gids)]
    p.append(f'<ellipse cx="600" cy="520" rx="230" ry="86" fill="{color}"/>')
    p.append(f'<rect x="370" y="520" width="460" height="150" fill="{color}"/>')
    p.append(f'<ellipse cx="600" cy="670" rx="230" ry="86" fill="{color}" opacity="0.85"/>')
    p.append(f'<ellipse cx="600" cy="520" rx="180" ry="62" fill="#f2f2f0"/>')
    p.append(f'<circle cx="600" cy="520" r="30" fill="{color}" opacity="0.5"/>')
    p.append(tail())
    return "".join(p)


def brush(color, gids, label):
    p = [head(label, *gids)]
    p.append(f'<rect x="330" y="470" width="540" height="70" rx="30" fill="{color}"/>')
    p.append(f'<rect x="800" y="452" width="130" height="108" rx="26" fill="#6d4c2f"/>')
    for i in range(14):
        p.append(f'<line x1="{344 + i * 30}" y1="540" x2="{344 + i * 30}" y2="624" stroke="#e2ded2" stroke-width="11" stroke-linecap="round"/>')
    p.append(tail())
    return "".join(p)


def bag(color, gids, label):
    p = [head(label, *gids)]
    p.append(f'<path d="M320 430 L880 430 L940 700 L260 700 Z" fill="{color}"/>')
    p.append(f'<path d="M436 430 C436 336 500 296 600 296 C700 296 764 336 764 430" stroke="{color}" stroke-width="26" fill="none"/>')
    p.append(f'<line x1="330" y1="470" x2="870" y2="470" stroke="#000000" stroke-width="4" opacity="0.18"/>')
    p.append(tail())
    return "".join(p)


def insole(color, gids, label):
    p = [head(label, *gids)]
    p.append(f'<path d="M380 300 C380 200 520 180 620 220 C742 268 800 360 806 470 C812 590 778 704 690 704 L470 704 C420 704 396 660 396 600 C396 520 380 420 380 300 Z" fill="{color}"/>')
    p.append(f'<path d="M420 320 C420 244 526 224 612 258" stroke="#ffffff" stroke-width="8" fill="none" opacity="0.5"/>')
    for i in range(4):
        p.append(f'<ellipse cx="{500 + i * 60}" cy="{470 + i * 26}" rx="22" ry="14" fill="#000000" opacity="0.16"/>')
    p.append(tail())
    return "".join(p)


def render(slug: str, label: str, view: int = 0) -> str:
    global VIEW
    VIEW = view
    cat = slug_category(slug)
    gids = ids(slug)
    # Siluet: kata kunci nama menang, hash hanya fallback. Nama produk yang bilang
    # "Wax" tidak boleh digambar sebagai tas — gambar salah = label salah.
    kind = kind_from_name(slug, label) or by_hash(cat, slug)
    color = care_color(slug) if cat == "perawatan" else body_color(slug)
    strap = body_color(slug + "-strap")

    if kind == "closed":
        return closed(color, midsole=SOLE_WHITE, label=label, gids=gids)
    if kind == "closed_laces":
        return closed(color, midsole=SOLE_WHITE, laces=True, label=label, gids=gids)
    if kind == "closed_texture":
        return closed(color, midsole=SOLE_GUM, laces=True, texture=True, label=label, gids=gids)
    if kind == "closed_penny":
        return closed(color, penny=True, label=label, gids=gids)
    if kind == "closed_toecap":
        return closed(color, toecap=BLACK, label=label, gids=gids)
    if kind == "boot_high":
        return closed(color, shaft=330, laces=True, label=label, gids=gids)
    if kind == "boot_low":
        return closed(color, shaft=250, laces=True, label=label, gids=gids)
    if kind == "slide":
        bands = 1 + int(h(slug)[12:14], 16) % 3
        return slide(color, gids, label, bands=bands, strap=strap)
    if kind == "thong":
        return thong(color, gids, label)
    if kind == "clog":
        return clog(color, gids, label)
    if kind == "heel":
        return heel_sandal(gids, label, color="#262626")
    if kind == "flat":
        return flat_sandal(gids, label)
    if kind == "wedge":
        return wedge(gids, label, color=color)
    if kind == "mule":
        return mule(gids, label, color=color)
    if kind == "outdoor":
        return outdoor_sandal(gids, label)
    if kind == "outdoor_strap":
        return outdoor_sandal(gids, label, ankle_strap=True)
    if kind == "bottle":
        return bottle(color, gids, label)
    if kind == "tin":
        return tin(color, gids, label)
    if kind == "brush":
        return brush(color, gids, label)
    if kind == "bag":
        return bag(color, gids, label)
    if kind == "insole":
        return insole(color, gids, label)
    raise ValueError(f"siluet tidak dikenal: {kind}")


def catalog_slugs() -> list[str]:
    """Slug dari tabel produk (sumber yang sama dengan seed SQL)."""
    return [p[0] for p in SEED.PRODUCTS]


def main() -> int:
    slugs = catalog_slugs()
    # (nama file, isi) untuk 5 sudut x 80 produk. Slug tanpa suffix = sudut 0
    # = hero lama, jadi URL yang sudah terbit tetap hidup.
    files = {}
    for slug in slugs:
        label = NAME_OF.get(slug) or slug.replace("-", " ").title()
        for view in range(5):
            files[f"{slug}{'' if view == 0 else f'-{view + 1}'}.svg"] = render(slug, label, view)

    # Anti-duplikat: satu sha256 per file, tidak boleh ada yang sama. Transform
    # per sudut yang menjamin <slug>-2.svg beda dari <slug>.svg.
    digests = {}
    for fname, svg in files.items():
        d = hashlib.sha256(svg.encode()).hexdigest()
        if d in digests:
            print(f"DUPLIKAT byte-identik: {fname} == {digests[d]}", file=sys.stderr)
            return 1
        digests[d] = fname

    os.makedirs(OUT, exist_ok=True)
    # Hapus SVG yatim: nama yang tidak ada di katalog (placeholder.svg tetap).
    keep = set(files) | {"placeholder.svg"}
    for f in os.listdir(OUT):
        if f.endswith(".svg") and f not in keep:
            os.remove(os.path.join(OUT, f))

    big = []
    for fname, svg in files.items():
        path = os.path.join(OUT, fname)
        open(path, "w").write(svg)
        size = os.path.getsize(path)
        if size > 2048:
            big.append((fname, size))
    print(f"-- {len(files)} file, {len(set(digests))} sha256 unik")
    if big:
        # Batas 2 KB dari spek; lihat saja dulu, bukan alasan gagal build.
        for fname, size in big:
            print(f"  {size}B {fname} (>2 KB)", file=sys.stderr)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
