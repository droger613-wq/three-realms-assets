"""Generate crisp stylized SVG icons (5 Rune Orbs, 2 ReleaseMode, 5 Economy Resources),
render 128x128 & 64x64 PNGs via rsvg-convert, and assemble a cozy showcase contact sheet."""
import os
from pathlib import Path
import subprocess
from PIL import Image, ImageDraw, ImageFont

BASE_DIR = Path(__file__).resolve().parent.parent
OUT_SVG = str(BASE_DIR / "icons" / "svg")
OUT_128 = str(BASE_DIR / "icons" / "png_128")
OUT_64 = str(BASE_DIR / "icons" / "png_64")
PREVIEW = str(BASE_DIR / "previews" / "04_rune_and_ui_icons.png")

for d in (OUT_SVG, OUT_128, OUT_64, os.path.dirname(PREVIEW)):
    os.makedirs(d, exist_ok=True)

COMMON_DEFS = """
  <filter id="drop" x="-20%" y="-20%" width="140%" height="140%">
    <feDropShadow dx="0" dy="4" stdDeviation="3.5" flood-color="#241812" flood-opacity="0.45"/>
  </filter>
  <filter id="softGlow" x="-25%" y="-25%" width="150%" height="150%">
    <feGaussianBlur stdDeviation="2.5" result="blur"/>
    <feMerge><feMergeNode in="blur"/><feMergeNode in="SourceGraphic"/></feMerge>
  </filter>
  <radialGradient id="glassShine" cx="35%" cy="25%" r="55%">
    <stop offset="0%" stop-color="#ffffff" stop-opacity="0.72"/>
    <stop offset="45%" stop-color="#ffffff" stop-opacity="0.18"/>
    <stop offset="100%" stop-color="#ffffff" stop-opacity="0"/>
  </radialGradient>
"""

ICONS = [
    # --- 5 Rune Orbs (distinct silhouette rims + inner emblem for colorblind clarity) ---
    ("rune_fire", "火 Fire Rune", "rune", f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 128 128">
  <defs>{COMMON_DEFS}
    <radialGradient id="bg" cx="40%" cy="32%" r="65%">
      <stop offset="0%" stop-color="#ffaa5c"/><stop offset="52%" stop-color="#e45735"/><stop offset="100%" stop-color="#7c1d18"/>
    </radialGradient>
    <linearGradient id="rim" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0%" stop-color="#ffe1a8"/><stop offset="100%" stop-color="#8c4223"/>
    </linearGradient>
    <linearGradient id="flame" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0%" stop-color="#fff8c4"/><stop offset="60%" stop-color="#ffd154"/><stop offset="100%" stop-color="#ff8e2b"/>
    </linearGradient>
  </defs>
  <g filter="url(#drop)">
    <polygon points="64,6 106,24 120,64 106,104 64,122 22,104 8,64 22,24" fill="url(#rim)" stroke="#4c1c12" stroke-width="4" stroke-linejoin="round"/>
    <circle cx="64" cy="64" r="46" fill="url(#bg)" stroke="#5c1712" stroke-width="3.5"/>
    <path d="M64 25 C70 42 88 50 86 73 C85 88 76 98 64 98 C50 98 41 87 42 72 C43 60 50 53 52 46 C55 54 60 56 60 56 C57 44 60 33 64 25 Z" fill="url(#flame)" stroke="#7a2414" stroke-width="3.5" stroke-linejoin="round"/>
    <path d="M64 56 C69 65 75 69 74 79 C73 86 69 91 64 91 C58 91 54 86 55 78 C56 71 61 65 64 56 Z" fill="#fffbe0"/>
    <ellipse cx="48" cy="40" rx="18" ry="11" transform="rotate(-28 48 40)" fill="url(#glassShine)"/>
  </g>
</svg>"""),

    ("rune_water", "水 Water Rune", "rune", f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 128 128">
  <defs>{COMMON_DEFS}
    <radialGradient id="bg" cx="38%" cy="30%" r="68%">
      <stop offset="0%" stop-color="#9cf2ff"/><stop offset="50%" stop-color="#2da6d6"/><stop offset="100%" stop-color="#144b78"/>
    </radialGradient>
    <linearGradient id="rim" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0%" stop-color="#daf7ff"/><stop offset="100%" stop-color="#2d5f85"/>
    </linearGradient>
    <linearGradient id="dropGrad" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0%" stop-color="#ffffff"/><stop offset="55%" stop-color="#ccf6ff"/><stop offset="100%" stop-color="#69d2f2"/>
    </linearGradient>
  </defs>
  <g filter="url(#drop)">
    <circle cx="64" cy="64" r="55" fill="url(#rim)" stroke="#1a3752" stroke-width="4"/>
    <circle cx="64" cy="64" r="46" fill="url(#bg)" stroke="#123a5e" stroke-width="3.5"/>
    <path d="M64 26 C64 26 91 58 91 75 C91 90 79 101 64 101 C49 101 37 90 37 75 C37 58 64 26 64 26 Z" fill="url(#dropGrad)" stroke="#14496e" stroke-width="3.5" stroke-linejoin="round"/>
    <path d="M47 75 C51 82 58 84 64 80 C70 76 76 76 81 80" fill="none" stroke="#2286b8" stroke-width="4.5" stroke-linecap="round"/>
    <ellipse cx="52" cy="54" rx="5.5" ry="11" transform="rotate(24 52 54)" fill="#ffffff" opacity="0.85"/>
    <ellipse cx="47" cy="39" rx="17" ry="10" transform="rotate(-28 47 39)" fill="url(#glassShine)"/>
  </g>
</svg>"""),

    ("rune_nature", "木 Nature Rune", "rune", f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 128 128">
  <defs>{COMMON_DEFS}
    <radialGradient id="bg" cx="40%" cy="30%" r="68%">
      <stop offset="0%" stop-color="#c6f58c"/><stop offset="50%" stop-color="#5ab54e"/><stop offset="100%" stop-color="#265e29"/>
    </radialGradient>
    <linearGradient id="rim" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0%" stop-color="#e9f5b8"/><stop offset="100%" stop-color="#487534"/>
    </linearGradient>
    <linearGradient id="leaf" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="#f5ffca"/><stop offset="60%" stop-color="#a8e868"/><stop offset="100%" stop-color="#56ad3e"/>
    </linearGradient>
  </defs>
  <g filter="url(#drop)">
    <rect x="11" y="11" width="106" height="106" rx="28" fill="url(#rim)" stroke="#23471d" stroke-width="4"/>
    <circle cx="64" cy="64" r="45" fill="url(#bg)" stroke="#1e4a1f" stroke-width="3.5"/>
    <path d="M64 96 L64 56" stroke="#fff7d6" stroke-width="5.5" stroke-linecap="round"/>
    <path d="M64 66 C45 64 33 52 35 37 C51 35 64 46 64 66 Z" fill="url(#leaf)" stroke="#1f4d1e" stroke-width="3.5" stroke-linejoin="round"/>
    <path d="M64 58 C84 55 96 42 93 27 C77 26 64 38 64 58 Z" fill="url(#leaf)" stroke="#1f4d1e" stroke-width="3.5" stroke-linejoin="round"/>
    <path d="M48 96 Q64 89 80 96" fill="none" stroke="#d8f5ab" stroke-width="4" stroke-linecap="round"/>
    <ellipse cx="47" cy="40" rx="16" ry="9" transform="rotate(-25 47 40)" fill="url(#glassShine)"/>
  </g>
</svg>"""),

    ("rune_light_heal", "光 Heal Rune", "rune", f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 128 128">
  <defs>{COMMON_DEFS}
    <radialGradient id="bg" cx="42%" cy="32%" r="65%">
      <stop offset="0%" stop-color="#fff8d6"/><stop offset="48%" stop-color="#f7c94a"/><stop offset="100%" stop-color="#b87414"/>
    </radialGradient>
    <linearGradient id="rim" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0%" stop-color="#fff7d1"/><stop offset="100%" stop-color="#9e6d24"/>
    </linearGradient>
  </defs>
  <g filter="url(#drop)">
    <polygon points="64,4 80,20 104,20 108,44 124,64 108,84 104,108 80,108 64,124 48,108 24,108 20,84 4,64 20,44 24,20 48,20" fill="url(#rim)" stroke="#614012" stroke-width="3.5" stroke-linejoin="round"/>
    <circle cx="64" cy="64" r="44" fill="url(#bg)" stroke="#754c12" stroke-width="3.5"/>
    <path d="M64 24 L72 52 L100 60 L72 68 L64 96 L56 68 L28 60 L56 52 Z" fill="#fffdf0" stroke="#996412" stroke-width="3" stroke-linejoin="round" filter="url(#softGlow)"/>
    <path d="M64 78 C54 71 49 65 49 58 C49 53 53 49 58 49 C61 49 63 51 64 53 C65 51 67 49 70 49 C75 49 79 53 79 58 C79 65 74 71 64 78 Z" fill="#ff9e8a" stroke="#9c4830" stroke-width="2.5"/>
    <ellipse cx="48" cy="39" rx="16" ry="9" transform="rotate(-28 48 39)" fill="url(#glassShine)"/>
  </g>
</svg>"""),

    ("rune_dark_mana", "暗 Mana Rune", "rune", f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 128 128">
  <defs>{COMMON_DEFS}
    <radialGradient id="bg" cx="40%" cy="32%" r="65%">
      <stop offset="0%" stop-color="#df9eff"/><stop offset="48%" stop-color="#7c3fb8"/><stop offset="100%" stop-color="#311552"/>
    </radialGradient>
    <linearGradient id="rim" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0%" stop-color="#eed6ff"/><stop offset="100%" stop-color="#432366"/>
    </linearGradient>
    <linearGradient id="moon" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="#fff0ff"/><stop offset="100%" stop-color="#df96ff"/>
    </linearGradient>
  </defs>
  <g filter="url(#drop)">
    <polygon points="64,4 118,64 64,124 10,64" fill="url(#rim)" stroke="#2c1347" stroke-width="4" stroke-linejoin="round"/>
    <circle cx="64" cy="64" r="43" fill="url(#bg)" stroke="#281040" stroke-width="3.5"/>
    <path d="M74 34 A28 28 0 1 0 86 85 A22 22 0 1 1 74 34 Z" fill="url(#moon)" stroke="#381859" stroke-width="3" stroke-linejoin="round"/>
    <polygon points="82,42 85,51 94,54 85,57 82,66 79,57 70,54 79,51" fill="#fff7b8" stroke="#683899" stroke-width="2" stroke-linejoin="round"/>
    <ellipse cx="48" cy="40" rx="15" ry="8" transform="rotate(-30 48 40)" fill="url(#glassShine)"/>
  </g>
</svg>"""),

    # --- 2 Combat ReleaseMode Icons ---
    ("mode_instant", "即刻發射 Instant", "mode", f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 128 128">
  <defs>{COMMON_DEFS}
    <linearGradient id="bg" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0%" stop-color="#4e6173"/><stop offset="100%" stop-color="#283542"/>
    </linearGradient>
    <linearGradient id="bolt" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0%" stop-color="#fff8b8"/><stop offset="55%" stop-color="#ffbe3b"/><stop offset="100%" stop-color="#e86b24"/>
    </linearGradient>
  </defs>
  <g filter="url(#drop)">
    <rect x="8" y="8" width="112" height="112" rx="26" fill="url(#bg)" stroke="#f0c878" stroke-width="5"/>
    <line x1="20" y1="42" x2="46" y2="42" stroke="#ffd88c" stroke-width="5" stroke-linecap="round" opacity="0.8"/>
    <line x1="16" y1="64" x2="38" y2="64" stroke="#ffd88c" stroke-width="5" stroke-linecap="round" opacity="0.8"/>
    <line x1="22" y1="86" x2="44" y2="86" stroke="#ffd88c" stroke-width="5" stroke-linecap="round" opacity="0.8"/>
    <polygon points="72,18 39,68 62,68 52,110 95,55 69,55" fill="url(#bolt)" stroke="#5c280e" stroke-width="4" stroke-linejoin="round"/>
    <circle cx="96" cy="30" r="5" fill="#fff3b0"/>
    <polygon points="103,72 106,80 114,83 106,86 103,94 100,86 92,83 100,80" fill="#ffe588"/>
  </g>
</svg>"""),

    ("mode_magazine", "裝填待發 Magazine", "mode", f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 128 128">
  <defs>{COMMON_DEFS}
    <linearGradient id="bg" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0%" stop-color="#3e596e"/><stop offset="100%" stop-color="#1e3142"/>
    </linearGradient>
    <linearGradient id="orb" x1="0" y1="0" x2="1" y2="0">
      <stop offset="0%" stop-color="#8ff5ff"/><stop offset="100%" stop-color="#2ca8d6"/>
    </linearGradient>
  </defs>
  <g filter="url(#drop)">
    <rect x="8" y="8" width="112" height="112" rx="26" fill="url(#bg)" stroke="#b8d9eb" stroke-width="5"/>
    <rect x="30" y="22" width="68" height="84" rx="14" fill="#182736" stroke="#d4b47c" stroke-width="5"/>
    <rect x="38" y="31" width="52" height="18" rx="9" fill="url(#orb)" stroke="#124763" stroke-width="3"/>
    <rect x="38" y="55" width="52" height="18" rx="9" fill="url(#orb)" stroke="#124763" stroke-width="3"/>
    <rect x="38" y="79" width="52" height="18" rx="9" fill="#ffe07d" stroke="#754c12" stroke-width="3"/>
    <rect x="44" y="34" width="24" height="5" rx="2.5" fill="#ffffff" opacity="0.65"/>
    <rect x="44" y="58" width="24" height="5" rx="2.5" fill="#ffffff" opacity="0.65"/>
    <rect x="44" y="82" width="24" height="5" rx="2.5" fill="#ffffff" opacity="0.65"/>
    <path d="M52 22 L76 22 L71 13 L57 13 Z" fill="#d4b47c" stroke="#4d361c" stroke-width="3" stroke-linejoin="round"/>
    <path d="M98 64 L112 64 M106 56 L114 64 L106 72" stroke="#ffe58a" stroke-width="5" stroke-linecap="round" stroke-linejoin="round" fill="none"/>
  </g>
</svg>"""),

    # --- 5 Strategy Economy Resource Icons ---
    ("res_gold", "金幣 Gold", "resource", f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 128 128">
  <defs>{COMMON_DEFS}
    <radialGradient id="coin" cx="38%" cy="30%" r="68%">
      <stop offset="0%" stop-color="#fff4ad"/><stop offset="55%" stop-color="#f2b830"/><stop offset="100%" stop-color="#a8640d"/>
    </radialGradient>
  </defs>
  <g filter="url(#drop)">
    <ellipse cx="48" cy="76" rx="34" ry="30" fill="#c78316" stroke="#593607" stroke-width="4"/>
    <ellipse cx="48" cy="70" rx="34" ry="30" fill="url(#coin)" stroke="#593607" stroke-width="4"/>
    <ellipse cx="74" cy="58" rx="36" ry="34" fill="#c78316" stroke="#593607" stroke-width="4"/>
    <ellipse cx="74" cy="52" rx="36" ry="34" fill="url(#coin)" stroke="#593607" stroke-width="4"/>
    <ellipse cx="74" cy="52" rx="25" ry="23" fill="none" stroke="#8a4f0a" stroke-width="3" opacity="0.65"/>
    <polygon points="74,34 79,46 92,47 82,55 85,68 74,61 63,68 66,55 56,47 69,46" fill="#fff7cc" stroke="#8a4f0a" stroke-width="2.5" stroke-linejoin="round"/>
  </g>
</svg>"""),

    ("res_food", "糧食 Food", "resource", f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 128 128">
  <defs>{COMMON_DEFS}
    <linearGradient id="wheat" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="#fff1ab"/><stop offset="65%" stop-color="#ebaa34"/><stop offset="100%" stop-color="#ab6915"/>
    </linearGradient>
    <linearGradient id="ribbon" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0%" stop-color="#e35b52"/><stop offset="100%" stop-color="#9c2c26"/>
    </linearGradient>
  </defs>
  <g filter="url(#drop)">
    <g stroke="#5c360c" stroke-width="3.5" stroke-linejoin="round">
      <path d="M40 108 Q48 76 34 32" fill="none" stroke-width="6" stroke-linecap="round" stroke="#9e6d24"/>
      <path d="M64 110 Q64 70 64 20" fill="none" stroke-width="6" stroke-linecap="round" stroke="#9e6d24"/>
      <path d="M88 108 Q80 76 94 32" fill="none" stroke-width="6" stroke-linecap="round" stroke="#9e6d24"/>
      <ellipse cx="64" cy="24" rx="8" ry="12" fill="url(#wheat)"/>
      <ellipse cx="52" cy="36" rx="7.5" ry="11" transform="rotate(-32 52 36)" fill="url(#wheat)"/>
      <ellipse cx="76" cy="36" rx="7.5" ry="11" transform="rotate(32 76 36)" fill="url(#wheat)"/>
      <ellipse cx="51" cy="52" rx="7.5" ry="11" transform="rotate(-35 51 52)" fill="url(#wheat)"/>
      <ellipse cx="77" cy="52" rx="7.5" ry="11" transform="rotate(35 77 52)" fill="url(#wheat)"/>
      <ellipse cx="32" cy="36" rx="7" ry="11" transform="rotate(-24 32 36)" fill="url(#wheat)"/>
      <ellipse cx="26" cy="54" rx="7" ry="10.5" transform="rotate(-48 26 54)" fill="url(#wheat)"/>
      <ellipse cx="96" cy="36" rx="7" ry="11" transform="rotate(24 96 36)" fill="url(#wheat)"/>
      <ellipse cx="102" cy="54" rx="7" ry="10.5" transform="rotate(48 102 54)" fill="url(#wheat)"/>
    </g>
    <rect x="38" y="76" width="52" height="14" rx="6" fill="url(#ribbon)" stroke="#521614" stroke-width="3.5"/>
    <path d="M52 90 L46 108 L60 98 Z" fill="url(#ribbon)" stroke="#521614" stroke-width="3" stroke-linejoin="round"/>
    <path d="M76 90 L82 108 L68 98 Z" fill="url(#ribbon)" stroke="#521614" stroke-width="3" stroke-linejoin="round"/>
  </g>
</svg>"""),

    ("res_mana", "魔力水晶 Mana", "resource", f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 128 128">
  <defs>{COMMON_DEFS}
    <linearGradient id="cMain" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="#dcffff"/><stop offset="48%" stop-color="#48d8f0"/><stop offset="100%" stop-color="#196b9e"/>
    </linearGradient>
    <linearGradient id="cSide" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0%" stop-color="#8cf0ff"/><stop offset="100%" stop-color="#2286b8"/>
    </linearGradient>
  </defs>
  <g filter="url(#drop)">
    <polygon points="36,42 52,58 46,104 24,96 22,64" fill="url(#cSide)" stroke="#113c57" stroke-width="3.5" stroke-linejoin="round"/>
    <polygon points="94,48 106,68 102,98 78,104 76,62" fill="url(#cSide)" stroke="#113c57" stroke-width="3.5" stroke-linejoin="round"/>
    <polygon points="64,12 88,42 82,102 64,114 46,102 40,42" fill="url(#cMain)" stroke="#113c57" stroke-width="4" stroke-linejoin="round"/>
    <polygon points="64,12 64,114 46,102 40,42" fill="#ffffff" opacity="0.28"/>
    <polygon points="64,12 88,42 64,52 40,42" fill="#e6ffff" opacity="0.45"/>
    <polygon points="26,24 29,33 38,36 29,39 26,48 23,39 14,36 23,33" fill="#fff9cc" stroke="#1e6f99" stroke-width="2" stroke-linejoin="round"/>
    <circle cx="96" cy="28" r="5" fill="#e8ffff"/>
  </g>
</svg>"""),

    ("res_morale", "民心 Morale", "resource", f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 128 128">
  <defs>{COMMON_DEFS}
    <radialGradient id="heart" cx="38%" cy="30%" r="72%">
      <stop offset="0%" stop-color="#ffd0d0"/><stop offset="48%" stop-color="#f06e7e"/><stop offset="100%" stop-color="#a82d46"/>
    </radialGradient>
  </defs>
  <g filter="url(#drop)">
    <path d="M64 108 C64 108 18 80 18 46 C18 28 32 18 46 18 C55 18 61 23 64 30 C67 23 73 18 82 18 C96 18 110 28 110 46 C110 80 64 108 64 108 Z" fill="url(#heart)" stroke="#5c1728" stroke-width="4.5" stroke-linejoin="round"/>
    <ellipse cx="42" cy="40" rx="12" ry="7" transform="rotate(-35 42 40)" fill="#ffffff" opacity="0.58"/>
    <path d="M46 66 Q64 81 82 66" fill="none" stroke="#fff7ed" stroke-width="5" stroke-linecap="round"/>
    <circle cx="48" cy="54" r="4.5" fill="#5c1728"/>
    <circle cx="80" cy="54" r="4.5" fill="#5c1728"/>
    <ellipse cx="39" cy="60" rx="5.5" ry="3.5" fill="#ffb8b8" opacity="0.8"/>
    <ellipse cx="89" cy="60" rx="5.5" ry="3.5" fill="#ffb8b8" opacity="0.8"/>
  </g>
</svg>"""),

    ("res_faith_scale", "信仰天秤 Balance", "resource", f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 128 128">
  <defs>{COMMON_DEFS}
    <linearGradient id="gold" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0%" stop-color="#fff3b5"/><stop offset="55%" stop-color="#e8b243"/><stop offset="100%" stop-color="#9c6419"/>
    </linearGradient>
    <radialGradient id="sun" cx="50%" cy="50%" r="50%">
      <stop offset="0%" stop-color="#fff7c2"/><stop offset="100%" stop-color="#f2aa30"/>
    </radialGradient>
  </defs>
  <g filter="url(#drop)">
    <path d="M42 108 L86 108 L78 96 L50 96 Z" fill="url(#gold)" stroke="#543610" stroke-width="4" stroke-linejoin="round"/>
    <rect x="59" y="24" width="10" height="74" rx="4" fill="url(#gold)" stroke="#543610" stroke-width="3.5"/>
    <rect x="20" y="34" width="88" height="9" rx="4.5" fill="url(#gold)" stroke="#543610" stroke-width="3.5"/>
    <line x1="28" y1="43" x2="18" y2="70" stroke="#754c19" stroke-width="3.5" stroke-linecap="round"/>
    <line x1="28" y1="43" x2="38" y2="70" stroke="#754c19" stroke-width="3.5" stroke-linecap="round"/>
    <path d="M12 70 Q28 84 44 70 Z" fill="#f7e3a6" stroke="#543610" stroke-width="3.5" stroke-linejoin="round"/>
    <circle cx="28" cy="64" r="6" fill="url(#sun)" stroke="#8c5412" stroke-width="2"/>
    <line x1="100" y1="43" x2="90" y2="70" stroke="#754c19" stroke-width="3.5" stroke-linecap="round"/>
    <line x1="100" y1="43" x2="110" y2="70" stroke="#754c19" stroke-width="3.5" stroke-linecap="round"/>
    <path d="M84 70 Q100 84 116 70 Z" fill="#d9a6ff" stroke="#3c1b5c" stroke-width="3.5" stroke-linejoin="round"/>
    <circle cx="100" cy="64" r="6" fill="#9a4ee8" stroke="#3c1b5c" stroke-width="2"/>
    <circle cx="64" cy="22" r="9" fill="#fff7d6" stroke="#543610" stroke-width="3.5"/>
  </g>
</svg>"""),
]


def load_font(size):
    candidates = [
        "/usr/share/fonts/opentype/noto/NotoSansCJK-Bold.ttc",
        "/usr/share/fonts/truetype/noto/NotoSansCJK-Bold.ttc",
        "/usr/share/fonts/truetype/wqy/wqy-zenhei.ttc",
        "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf",
    ]
    for p in candidates:
        if os.path.exists(p):
            try:
                return ImageFont.truetype(p, size)
            except Exception:
                pass
    return ImageFont.load_default()


def main():
    for name, label, group, svg in ICONS:
        svg_path = os.path.join(OUT_SVG, f"{name}.svg")
        p128 = os.path.join(OUT_128, f"{name}.png")
        p64 = os.path.join(OUT_64, f"{name}.png")
        with open(svg_path, "w", encoding="utf-8") as f:
            f.write(svg)
        subprocess.run(["rsvg-convert", "-w", "128", "-h", "128", svg_path, "-o", p128], check=True)
        subprocess.run(["rsvg-convert", "-w", "64", "-h", "64", svg_path, "-o", p64], check=True)
    print(f"Rendered {len(ICONS)} SVGs -> 128px & 64px PNGs")

    # Build cozy warm wood/parchment showcase contact sheet
    W, H = 1280, 760
    sheet = Image.new("RGB", (W, H), (48, 38, 34))
    draw = ImageDraw.Draw(sheet)

    # Subtle rounded parchment cards for sections
    draw.rounded_rectangle([24, 20, W - 24, 82], radius=16, fill=(76, 56, 46), outline=(212, 174, 114), width=2)
    f_title = load_font(28)
    f_sub = load_font(20)
    f_lbl = load_font(16)
    f_small = load_font(14)

    draw.text((48, 36), "Three Realms Balance — 2D Puzzle Runes, Release Modes & Resource Icons", fill=(250, 236, 204), font=f_title)

    # Section 1: 5 Rune Orbs (top-left)
    draw.rounded_rectangle([24, 102, 820, 355], radius=16, fill=(242, 232, 212), outline=(168, 128, 86), width=3)
    draw.text((44, 116), "5 Rune Orbs (128x128 SVG -> PNG, Colorblind-Friendly Rim Shapes)", fill=(72, 48, 34), font=f_sub)
    runes = [ic for ic in ICONS if ic[2] == "rune"]
    for i, (name, label, _, _) in enumerate(runes):
        im = Image.open(os.path.join(OUT_128, f"{name}.png")).convert("RGBA")
        x = 56 + i * 148
        y = 162
        sheet.paste(im, (x, y), im)
        # Clean ASCII fallback subtitle if CJK font missing
        en_lbl = label.split(" ", 1)[1] if " " in label else label
        tw = draw.textlength(en_lbl, font=f_lbl)
        draw.text((x + 64 - tw / 2, y + 136), en_lbl, fill=(84, 56, 40), font=f_lbl)

    # Section 2: 2 ReleaseMode Icons (top-right)
    draw.rounded_rectangle([840, 102, W - 24, 355], radius=16, fill=(236, 226, 208), outline=(168, 128, 86), width=3)
    draw.text((862, 116), "ReleaseMode Switch (2 Modes)", fill=(72, 48, 34), font=f_sub)
    modes = [ic for ic in ICONS if ic[2] == "mode"]
    for i, (name, label, _, _) in enumerate(modes):
        im = Image.open(os.path.join(OUT_128, f"{name}.png")).convert("RGBA")
        x = 892 + i * 184
        y = 162
        sheet.paste(im, (x, y), im)
        en_lbl = label.split(" ", 1)[1] if " " in label else label
        tw = draw.textlength(en_lbl, font=f_lbl)
        draw.text((x + 64 - tw / 2, y + 136), en_lbl, fill=(84, 56, 40), font=f_lbl)

    # Section 3: 5 Strategy Economy Icons (bottom-left)
    draw.rounded_rectangle([24, 375, 820, 628], radius=16, fill=(242, 232, 212), outline=(168, 128, 86), width=3)
    draw.text((44, 389), "5 Core Strategy Resources (Economy & Balance Scale)", fill=(72, 48, 34), font=f_sub)
    ress = [ic for ic in ICONS if ic[2] == "resource"]
    for i, (name, label, _, _) in enumerate(ress):
        im = Image.open(os.path.join(OUT_128, f"{name}.png")).convert("RGBA")
        x = 56 + i * 148
        y = 434
        sheet.paste(im, (x, y), im)
        en_lbl = label.split(" ", 1)[1] if " " in label else label
        tw = draw.textlength(en_lbl, font=f_lbl)
        draw.text((x + 64 - tw / 2, y + 136), en_lbl, fill=(84, 56, 40), font=f_lbl)

    # Section 4: 6x4 Actual-Size 64x64 Puzzle Grid Mockup (bottom-right)
    draw.rounded_rectangle([840, 375, W - 24, 738], radius=16, fill=(40, 32, 30), outline=(204, 168, 108), width=3)
    draw.text((862, 389), "64x64 Actual Puzzle Board Mockup", fill=(250, 232, 194), font=f_sub)
    pattern = [
        [0, 1, 2, 0, 3, 4],
        [1, 3, 0, 2, 4, 2],
        [2, 0, 4, 1, 1, 3],
        [4, 2, 1, 3, 0, 0],
    ]
    rnames = [r[0] for r in runes]
    r64 = [Image.open(os.path.join(OUT_64, f"{n}.png")).convert("RGBA") for n in rnames]
    gx0, gy0 = 860, 434
    cell = 62
    for row in range(4):
        for col in range(6):
            cx = gx0 + col * cell
            cy = gy0 + row * cell
            tile_bg = (64, 52, 46) if (row + col) % 2 == 0 else (54, 44, 40)
            draw.rounded_rectangle([cx, cy, cx + 58, cy + 58], radius=8, fill=tile_bg, outline=(92, 74, 62), width=1)
            icon_im = r64[pattern[row][col]].resize((52, 52), Image.LANCZOS)
            sheet.paste(icon_im, (cx + 3, cy + 3), icon_im)
    draw.text((862, 696), "6x4 preview @ 52px tiles: clear shapes & hues", fill=(224, 206, 178), font=f_small)

    # Bottom-left info strip
    draw.rounded_rectangle([24, 648, 820, 738], radius=14, fill=(68, 52, 44), outline=(180, 146, 98), width=2)
    draw.text((44, 665), "Output: /home/antigravity/three_realms_assets/icons/{svg, png_128, png_64}/", fill=(244, 224, 186), font=f_lbl)
    draw.text((44, 695), "Total: 12 vector assets (lossless SVG + anti-aliased 128px & 64px PNGs, ready for Bevy UI)", fill=(214, 198, 174), font=f_small)

    sheet.save(PREVIEW)
    print(f"Saved preview sheet -> {PREVIEW}")


if __name__ == "__main__":
    main()
