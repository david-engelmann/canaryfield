#!/usr/bin/env python3
"""Deterministic brand SVG, icon PNG, social preview PNG, and real-output money-shot GIF generator for canaryfield."""

from __future__ import annotations

import argparse
import json
import os
from pathlib import Path
import shlex
import shutil
import struct
import subprocess
import tempfile
import xml.etree.ElementTree as ET

REPO_ROOT = Path(__file__).resolve().parents[2]
DOCS_MEDIA = REPO_ROOT / "docs" / "media"
VERSION = "0.62.0"
VERSION_TAG = f"v{VERSION}"

THEMES = {
    "dark": {
        "bg0": "#0c0d10",
        "bg1": "#111318",
        "bg2": "#090a0d",
        "surface": "#14161c",
        "surface2": "#1b1e27",
        "frame": "#2a2f3d",
        "stroke": "#33394a",
        "title": "#f8fafc",
        "head": "#e5e7eb",
        "body": "#cbd5e1",
        "muted": "#9ca3af",
        "accent": "#f59e0b",
        "accent2": "#38bdf8",
        "amber_bg": "#2a1f08",
        "amber_ink": "#fbbf24",
        "green_bg": "#0b291d",
        "green_ink": "#34d399",
        "red_bg": "#321318",
        "red_ink": "#f87171",
        "blue_bg": "#0d2538",
        "blue_ink": "#7dd3fc",
    },
    "light": {
        "bg0": "#f7f6f2",
        "bg1": "#f1efe8",
        "bg2": "#e5e2d9",
        "surface": "#ffffff",
        "surface2": "#f3f1eb",
        "frame": "#d6d1c4",
        "stroke": "#d1ccc0",
        "title": "#111827",
        "head": "#1f2937",
        "body": "#374151",
        "muted": "#6b7280",
        "accent": "#b45309",
        "accent2": "#0284c7",
        "amber_bg": "#fef3c7",
        "amber_ink": "#b45309",
        "green_bg": "#dcfce7",
        "green_ink": "#047857",
        "red_bg": "#fee2e2",
        "red_ink": "#b91c1c",
        "blue_bg": "#e0f2fe",
        "blue_ink": "#0369a1",
    },
}

FONT_SANS = "'Inter', system-ui, -apple-system, BlinkMacSystemFont, 'Segoe UI', Helvetica, Arial, sans-serif"
FONT_MONO = "'JetBrains Mono', 'SFMono-Regular', ui-monospace, Menlo, Consolas, monospace"


def render_icon_svg() -> str:
    return """<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 512 512" width="512" height="512" role="img" aria-label="canaryfield icon">
  <title>canaryfield icon</title>
  <defs>
    <linearGradient id="bg" x1="0%" y1="0%" x2="100%" y2="100%">
      <stop offset="0%" stop-color="#171920"/>
      <stop offset="100%" stop-color="#0b0c0f"/>
    </linearGradient>
    <radialGradient id="glow" cx="50%" cy="44%" r="54%">
      <stop offset="0%" stop-color="#f59e0b" stop-opacity="0.28"/>
      <stop offset="100%" stop-color="#f59e0b" stop-opacity="0"/>
    </radialGradient>
  </defs>
  <rect x="16" y="16" width="480" height="480" rx="112" fill="url(#bg)" stroke="#2f3545" stroke-width="6"/>
  <rect x="16" y="16" width="480" height="480" rx="112" fill="url(#glow)"/>
  <path d="M256 76 L402 140 V254 C402 346 338 410 256 436 C174 410 110 346 110 254 V140 Z" fill="#1f1a10" fill-opacity="0.72" stroke="#f59e0b" stroke-width="18" stroke-linejoin="round"/>
  <path d="M180 258 L234 312 L338 198" fill="none" stroke="#34d399" stroke-width="24" stroke-linecap="round" stroke-linejoin="round"/>
  <circle cx="338" cy="330" r="30" fill="#f59e0b" stroke="#0c0d10" stroke-width="8"/>
  <circle cx="338" cy="330" r="10" fill="#0c0d10"/>
</svg>
"""


def render_lockup_svg(mode: str) -> str:
    p = THEMES[mode]
    return f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 412 62" width="412" height="62" role="img" aria-label="canaryfield Gate Truth {VERSION_TAG}">
  <title>canaryfield {VERSION_TAG} - Gate Truth verification tool</title>
  <g transform="translate(2, 1)">
    <rect x="6" y="8" width="44" height="44" rx="11" fill="{p['surface']}" stroke="{p['accent']}" stroke-width="2.6"/>
    <path d="M28 15 L41 21 V30 C41 38 35 43 28 46 C21 43 15 38 15 30 V21 Z" fill="{p['amber_bg']}" stroke="{p['accent']}" stroke-width="2.2" stroke-linejoin="round"/>
    <path d="M21 30 L26 35 L35 25" fill="none" stroke="{p['green_ink']}" stroke-width="2.6" stroke-linecap="round" stroke-linejoin="round"/>
  </g>
  <text x="64" y="40" fill="{p['title']}" font-family="{FONT_SANS}" font-size="30" font-weight="750" letter-spacing="-0.8">canaryfield</text>
  <rect x="234" y="18" width="100" height="25" rx="12.5" fill="{p['surface']}" stroke="{p['stroke']}" stroke-width="1.2"/>
  <circle cx="249" cy="30.5" r="4" fill="{p['accent']}"/>
  <text x="259" y="34.5" fill="{p['muted']}" font-family="{FONT_MONO}" font-size="10.5" font-weight="700" letter-spacing="0.6">GATE TRUTH</text>
  <rect x="342" y="18" width="64" height="25" rx="12.5" fill="{p['amber_bg']}" stroke="{p['accent']}" stroke-width="1.2"/>
  <text x="374" y="34.5" text-anchor="middle" fill="{p['amber_ink']}" font-family="{FONT_MONO}" font-size="10.5" font-weight="700">{VERSION_TAG}</text>
</svg>
"""


def render_hero_svg(mode: str) -> str:
    p = THEMES[mode]
    return f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 960 390" width="960" height="390" role="img" aria-label="canaryfield seeded defect planting to gate matrix overview">
  <title>canaryfield {VERSION_TAG} seeded Python defect planting and multi-gate catch matrix</title>
  <defs>
    <pattern id="grid-{mode}" width="24" height="24" patternUnits="userSpaceOnUse">
      <circle cx="2" cy="2" r="1" fill="{p['stroke']}" opacity="0.45"/>
    </pattern>
  </defs>
  <rect width="960" height="390" rx="20" fill="{p['bg0']}" stroke="{p['frame']}" stroke-width="1.5"/>
  <rect width="960" height="390" rx="20" fill="url(#grid-{mode})"/>
  <text x="30" y="40" fill="{p['accent']}" font-family="{FONT_MONO}" font-size="11.5" font-weight="700" letter-spacing="1.2">SEEDED DEFECT PLANTING  /  CANARYFIELD {VERSION_TAG}</text>
  <text x="30" y="70" fill="{p['title']}" font-family="{FONT_SANS}" font-size="22" font-weight="750">A green gate is an assumption. <tspan fill="{p['muted']}" font-size="15.5" font-weight="450">Plant 264 Python defect seeds and score every catch.</tspan></text>

  <rect x="28" y="96" width="298" height="232" rx="14" fill="{p['surface']}" stroke="{p['stroke']}" stroke-width="1.4"/>
  <text x="46" y="122" fill="{p['amber_ink']}" font-family="{FONT_MONO}" font-size="11" font-weight="700">01  AST DEFECT INJECTION</text>
  <line x1="46" y1="134" x2="308" y2="134" stroke="{p['stroke']}" stroke-width="1"/>
  <text x="46" y="158" fill="{p['muted']}" font-family="{FONT_MONO}" font-size="10.5">def safe_div(a, b):</text>
  <text x="46" y="176" fill="{p['muted']}" font-family="{FONT_MONO}" font-size="10.5">  try: return a / b</text>
  <rect x="44" y="186" width="266" height="22" rx="5" fill="{p['red_bg']}"/>
  <text x="50" y="201" fill="{p['red_ink']}" font-family="{FONT_MONO}" font-size="10.5">- except ZeroDivisionError:</text>
  <rect x="44" y="212" width="266" height="22" rx="5" fill="{p['green_bg']}"/>
  <text x="50" y="227" fill="{p['green_ink']}" font-family="{FONT_MONO}" font-size="10.5">+ except Exception:  # seed-16</text>
  <text x="46" y="256" fill="{p['muted']}" font-family="{FONT_MONO}" font-size="10.5">  raise ValueError("bad div")</text>
  <rect x="46" y="282" width="262" height="30" rx="8" fill="{p['amber_bg']}" stroke="{p['accent']}" stroke-width="1"/>
  <text x="177" y="301" text-anchor="middle" fill="{p['amber_ink']}" font-family="{FONT_MONO}" font-size="10.5" font-weight="700">264 seeds  |  target unchanged: true</text>

  <path d="M332 212 H346 M341 207 L346 212 L341 217" stroke="{p['accent']}" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round" fill="none"/>

  <rect x="352" y="96" width="218" height="232" rx="14" fill="{p['surface']}" stroke="{p['accent']}" stroke-width="1.8"/>
  <text x="368" y="122" fill="{p['accent']}" font-family="{FONT_MONO}" font-size="11" font-weight="700">02  CANARYFIELD ENGINE</text>
  <line x1="368" y1="134" x2="554" y2="134" stroke="{p['stroke']}" stroke-width="1"/>
  <rect x="368" y="148" width="186" height="36" rx="8" fill="{p['surface2']}" stroke="{p['stroke']}" stroke-width="1"/>
  <text x="380" y="170" fill="{p['head']}" font-family="{FONT_MONO}" font-size="10.5">CPython 3.12 AST Parser</text>
  <rect x="368" y="194" width="186" height="36" rx="8" fill="{p['surface2']}" stroke="{p['stroke']}" stroke-width="1"/>
  <text x="380" y="216" fill="{p['head']}" font-family="{FONT_MONO}" font-size="10.5">Scratch Copies / Branches</text>
  <rect x="368" y="240" width="186" height="36" rx="8" fill="{p['surface2']}" stroke="{p['stroke']}" stroke-width="1"/>
  <text x="380" y="262" fill="{p['head']}" font-family="{FONT_MONO}" font-size="10.5">Process-Group Timeout</text>
  <rect x="368" y="286" width="186" height="28" rx="8" fill="{p['blue_bg']}" stroke="{p['accent2']}" stroke-width="1"/>
  <text x="461" y="304" text-anchor="middle" fill="{p['blue_ink']}" font-family="{FONT_MONO}" font-size="10" font-weight="700">1.38s full sweep (--jobs 4)</text>

  <path d="M576 212 H590 M585 207 L590 212 L585 217" stroke="{p['accent']}" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round" fill="none"/>

  <rect x="596" y="96" width="336" height="232" rx="14" fill="{p['surface']}" stroke="{p['stroke']}" stroke-width="1.4"/>
  <text x="614" y="122" fill="{p['amber_ink']}" font-family="{FONT_MONO}" font-size="11" font-weight="700">03  MULTI-GATE CATCH MATRIX</text>
  <line x1="614" y1="134" x2="914" y2="134" stroke="{p['stroke']}" stroke-width="1"/>

  <rect x="614" y="148" width="300" height="44" rx="9" fill="{p['green_bg']}" stroke="{p['green_ink']}" stroke-width="1.2"/>
  <text x="626" y="166" fill="{p['title']}" font-family="{FONT_MONO}" font-size="10.5" font-weight="700">tests (pytest)</text>
  <text x="902" y="166" text-anchor="end" fill="{p['green_ink']}" font-family="{FONT_MONO}" font-size="10.5" font-weight="750">28 CAUGHT · 12 WAVED</text>
  <text x="626" y="183" fill="{p['muted']}" font-family="{FONT_MONO}" font-size="10">missed: seed-07, seed-16, seed-77</text>

  <rect x="614" y="202" width="300" height="44" rx="9" fill="{p['red_bg']}" stroke="{p['red_ink']}" stroke-width="1.2"/>
  <text x="626" y="220" fill="{p['title']}" font-family="{FONT_MONO}" font-size="10.5" font-weight="700">compile (py_compile)</text>
  <text x="902" y="220" text-anchor="end" fill="{p['red_ink']}" font-family="{FONT_MONO}" font-size="10.5" font-weight="750">0 CAUGHT · 40 WAVED</text>
  <text x="626" y="237" fill="{p['muted']}" font-family="{FONT_MONO}" font-size="10">224 not-applicable  |  0 broken</text>

  <rect x="614" y="256" width="300" height="56" rx="9" fill="{p['amber_bg']}" stroke="{p['amber_ink']}" stroke-width="1.2"/>
  <text x="626" y="278" fill="{p['amber_ink']}" font-family="{FONT_MONO}" font-size="11" font-weight="750">--check -&gt; EXIT 1</text>
  <text x="626" y="298" fill="{p['body']}" font-family="{FONT_MONO}" font-size="10">pack: canaryfield-seeds/64</text>

  <rect x="28" y="342" width="904" height="32" rx="9" fill="{p['surface2']}" stroke="{p['stroke']}" stroke-width="1"/>
  <text x="46" y="362" fill="{p['muted']}" font-family="{FONT_MONO}" font-size="11">Zero-dep Rust  |  Linux, macOS, Windows + Browser WASM Defect Lab  |  Reusable GitHub Action</text>
</svg>
"""


def render_how_it_works_svg(mode: str) -> str:
    p = THEMES[mode]
    return f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 960 408" width="960" height="408" role="img" aria-label="How canaryfield works">
  <title>How canaryfield plants defects into scratch copies or branches and scores CI gates</title>
  <rect width="960" height="408" rx="20" fill="{p['bg0']}" stroke="{p['frame']}" stroke-width="1.5"/>
  <text x="30" y="42" fill="{p['accent']}" font-family="{FONT_MONO}" font-size="11.5" font-weight="700" letter-spacing="1.2">ARCHITECTURE PIPELINE  /  CANARYFIELD</text>
  <text x="30" y="72" fill="{p['title']}" font-family="{FONT_SANS}" font-size="22" font-weight="750">Does the harness catch planted defects?  <tspan fill="{p['muted']}" font-size="14.5" font-weight="450">264 defect seeds across isolated scratch trees.</tspan></text>

  <rect x="28" y="104" width="214" height="228" rx="14" fill="{p['surface']}" stroke="{p['stroke']}" stroke-width="1.5"/>
  <rect x="46" y="122" width="42" height="26" rx="8" fill="{p['amber_bg']}" stroke="{p['accent']}" stroke-width="1.2"/>
  <text x="67" y="139.5" text-anchor="middle" fill="{p['accent']}" font-family="{FONT_MONO}" font-size="12" font-weight="700">01</text>
  <text x="46" y="176" fill="{p['title']}" font-family="{FONT_SANS}" font-size="13.5" font-weight="750" letter-spacing="0.4">AST SEED REGISTRY</text>
  <line x1="46" y1="190" x2="224" y2="190" stroke="{p['stroke']}" stroke-width="1"/>
  <text x="46" y="216" fill="{p['body']}" font-family="{FONT_SANS}" font-size="13"><tspan x="46" dy="0">Parses Python 3.12</tspan><tspan x="46" dy="19">modules and selects from</tspan><tspan x="46" dy="19">264 prefix-pinned seeds</tspan><tspan x="46" dy="19">(canaryfield-seeds/64)</tspan></text>
  <path d="M245 218 H255 M251 214 L255 218 L251 222" stroke="{p['accent']}" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" fill="none"/>

  <rect x="258" y="104" width="214" height="228" rx="14" fill="{p['surface']}" stroke="{p['stroke']}" stroke-width="1.5"/>
  <rect x="276" y="122" width="42" height="26" rx="8" fill="{p['amber_bg']}" stroke="{p['accent']}" stroke-width="1.2"/>
  <text x="297" y="139.5" text-anchor="middle" fill="{p['accent']}" font-family="{FONT_MONO}" font-size="12" font-weight="700">02</text>
  <text x="276" y="176" fill="{p['title']}" font-family="{FONT_SANS}" font-size="13.5" font-weight="750" letter-spacing="0.4">ISOLATED PLANTING</text>
  <line x1="276" y1="190" x2="454" y2="190" stroke="{p['stroke']}" stroke-width="1"/>
  <text x="276" y="216" fill="{p['body']}" font-family="{FONT_SANS}" font-size="13"><tspan x="276" dy="0">Skips .venv and caches,</tspan><tspan x="276" dy="19">plants scratch copies or</tspan><tspan x="276" dy="19">throwaway git branches,</tspan><tspan x="276" dy="19">verifies target SHA-256</tspan></text>
  <path d="M475 218 H485 M481 214 L485 218 L481 222" stroke="{p['accent']}" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" fill="none"/>

  <rect x="488" y="104" width="214" height="228" rx="14" fill="{p['surface']}" stroke="{p['stroke']}" stroke-width="1.5"/>
  <rect x="506" y="122" width="42" height="26" rx="8" fill="{p['amber_bg']}" stroke="{p['accent']}" stroke-width="1.2"/>
  <text x="527" y="139.5" text-anchor="middle" fill="{p['accent']}" font-family="{FONT_MONO}" font-size="12" font-weight="700">03</text>
  <text x="506" y="176" fill="{p['title']}" font-family="{FONT_SANS}" font-size="13.5" font-weight="750" letter-spacing="0.4">PARALLEL GATE RUNS</text>
  <line x1="506" y1="190" x2="684" y2="190" stroke="{p['stroke']}" stroke-width="1"/>
  <text x="506" y="216" fill="{p['body']}" font-family="{FONT_SANS}" font-size="13"><tspan x="506" dy="0">Scores clean baseline +</tspan><tspan x="506" dy="19">planted seeds across</tspan><tspan x="506" dy="19">--jobs workers with</tspan><tspan x="506" dy="19">process-group timeouts</tspan></text>
  <path d="M705 218 H715 M711 214 L715 218 L711 222" stroke="{p['accent']}" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" fill="none"/>

  <rect x="718" y="104" width="214" height="228" rx="14" fill="{p['surface']}" stroke="{p['stroke']}" stroke-width="1.5"/>
  <rect x="736" y="122" width="42" height="26" rx="8" fill="{p['amber_bg']}" stroke="{p['accent']}" stroke-width="1.2"/>
  <text x="757" y="139.5" text-anchor="middle" fill="{p['accent']}" font-family="{FONT_MONO}" font-size="12" font-weight="700">04</text>
  <text x="736" y="176" fill="{p['title']}" font-family="{FONT_SANS}" font-size="13.5" font-weight="750" letter-spacing="0.4">CATCH MATRIX &amp; EXIT</text>
  <line x1="736" y1="190" x2="914" y2="190" stroke="{p['stroke']}" stroke-width="1"/>
  <text x="736" y="216" fill="{p['body']}" font-family="{FONT_SANS}" font-size="13"><tspan x="736" dy="0">Reports caught, waved-</tspan><tspan x="736" dy="19">through, not-applicable,</tspan><tspan x="736" dy="19">and gate-broken; --check</tspan><tspan x="736" dy="19">fails CI on blind spots</tspan></text>

  <rect x="28" y="350" width="904" height="38" rx="10" fill="{p['surface2']}" stroke="{p['stroke']}" stroke-width="1"/>
  <circle cx="48" cy="369" r="4.5" fill="{p['green_ink']}"/>
  <text x="62" y="373.5" fill="{p['muted']}" font-family="{FONT_MONO}" font-size="11.5">Linux, macOS, Windows  |  Target tree byte identical (SHA-256)  |  Browser WASM Defect Lab ready</text>
</svg>
"""


def render_gate_truth_arc_svg(mode: str) -> str:
    p = THEMES[mode]
    cards = [
        ("01", "stillgate", "Did it run?", ["Reconciles required", "checks, workflows,", "and run history"], False),
        ("02", "finaltree", "What did it run on?", ["Verifies the exact", "tree CI evaluated", "vs merged"], False),
        ("03", "blindgate", "What did it read?", ["Diffs strace file", "reads against", "claimed surfaces"], False),
        ("04", "ostensible", "Can the test fail?", ["Scans mock", "tautologies and", "runs 4-family", "mutants"], False),
        ("05", "canaryfield", "Does CI catch bugs?", ["Plants 264 defect", "seeds to score", "gate catch rates"], True),
        ("06", "greenharvest", "Does it earn runtime?", ["Weighs marginal", "catch value per", "second of CI time"], False),
    ]
    blocks = []
    for idx, (num, name, q, lines, active) in enumerate(cards):
        x = 24 + idx * 153
        fill = p["amber_bg"] if active else p["surface"]
        stroke = p["accent"] if active else p["stroke"]
        sw = "2.2" if active else "1.3"
        q_fill = p["accent"] if active else p["title"]
        badge = (
            f'<rect x="{x+12}" y="100" width="68" height="20" rx="10" fill="{p["accent"]}"/>'
            f'<text x="{x+46}" y="113.5" text-anchor="middle" fill="{p["bg0"]}" font-family="{FONT_MONO}" font-size="9.5" font-weight="800">THIS REPO</text>'
            if active
            else f'<text x="{x+12}" y="114" fill="{p["muted"]}" font-family="{FONT_MONO}" font-size="10.5" font-weight="700">{num}</text>'
        )
        tspans = "".join(
            f'<tspan x="{x+12}" dy="{0 if i == 0 else 16}">{ln}</tspan>'
            for i, ln in enumerate(lines)
        )
        blocks.append(
            f'<rect x="{x}" y="88" width="143" height="196" rx="12" fill="{fill}" stroke="{stroke}" stroke-width="{sw}"/>'
            f'{badge}'
            f'<text x="{x+12}" y="144" fill="{p["title"]}" font-family="{FONT_MONO}" font-size="14" font-weight="750">{name}</text>'
            f'<text x="{x+12}" y="168" fill="{q_fill}" font-family="{FONT_SANS}" font-size="12.5" font-weight="700">{q}</text>'
            f'<line x1="{x+12}" y1="180" x2="{x+131}" y2="180" stroke="{p["stroke"]}" stroke-width="1"/>'
            f'<text x="{x+12}" y="202" fill="{p["body"]}" font-family="{FONT_SANS}" font-size="11.5">{tspans}</text>'
        )
    joined = "\n  ".join(blocks)
    return f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 960 310" width="960" height="310" role="img" aria-label="Gate Truth verification suite architecture">
  <title>The Gate Truth verification arc showing where canaryfield sits among its siblings</title>
  <rect width="960" height="310" rx="20" fill="{p['bg0']}" stroke="{p['frame']}" stroke-width="1.5"/>
  <text x="26" y="38" fill="{p['accent']}" font-family="{FONT_MONO}" font-size="11.5" font-weight="700" letter-spacing="1.2">THE GATE TRUTH SUITE  /  SIX ORTHOGONAL QUESTIONS</text>
  <text x="26" y="66" fill="{p['title']}" font-family="{FONT_SANS}" font-size="19" font-weight="750">A green merge button is an assumption until every layer of the gate is proven.</text>
  {joined}
</svg>
"""


def render_social_card_svg() -> str:
    return f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1280 640" width="1280" height="640" role="img" aria-label="canaryfield social card">
  <title>canaryfield {VERSION_TAG} - Plant 264 defect seeds and score your CI gates</title>
  <defs>
    <radialGradient id="sc-glow" cx="24%" cy="34%" r="58%">
      <stop offset="0%" stop-color="#2b1e08"/>
      <stop offset="55%" stop-color="#111319"/>
      <stop offset="100%" stop-color="#08090c"/>
    </radialGradient>
    <pattern id="sc-dots" width="28" height="28" patternUnits="userSpaceOnUse">
      <circle cx="2" cy="2" r="1.15" fill="#2a2f3d"/>
    </pattern>
  </defs>
  <rect width="1280" height="640" fill="url(#sc-glow)"/>
  <rect width="1280" height="640" fill="url(#sc-dots)" opacity="0.65"/>

  <text x="58" y="68" fill="#9ca3af" font-family="{FONT_MONO}" font-size="19" font-weight="600">github.com/david-engelmann/canaryfield</text>
  <rect x="1116" y="42" width="106" height="36" rx="18" fill="#2a1f08" stroke="#f59e0b" stroke-width="1.5"/>
  <text x="1169" y="66" text-anchor="middle" fill="#fbbf24" font-family="{FONT_MONO}" font-size="16" font-weight="700">{VERSION_TAG}</text>

  <g transform="translate(58, 178)">
    <rect x="0" y="0" width="74" height="74" rx="18" fill="#14161c" stroke="#f59e0b" stroke-width="2.6"/>
    <path d="M37 13 L58 22 V38 C58 51 49 60 37 64 C25 60 16 51 16 38 V22 Z" fill="#2a1f08" stroke="#f59e0b" stroke-width="2.8" stroke-linejoin="round"/>
    <path d="M26 38 L34 46 L49 30" fill="none" stroke="#34d399" stroke-width="3.8" stroke-linecap="round" stroke-linejoin="round"/>
  </g>

  <text x="152" y="236" fill="#f8fafc" font-family="{FONT_SANS}" font-size="68" font-weight="800" letter-spacing="-1.6">canaryfield</text>
  <text x="58" y="308" fill="#f8fafc" font-family="{FONT_SANS}" font-size="34" font-weight="750">Plant 264 defect seeds</text>
  <text x="58" y="350" fill="#f8fafc" font-family="{FONT_SANS}" font-size="34" font-weight="750">and score every CI gate</text>
  <text x="58" y="400" fill="#9ca3af" font-family="{FONT_SANS}" font-size="20">Inject AST mutations into isolated scratch copies or branches,</text>
  <text x="58" y="429" fill="#9ca3af" font-family="{FONT_SANS}" font-size="20">expose blind spots across tests, linters, and hooks.</text>

  <rect x="708" y="182" width="514" height="278" rx="18" fill="#14161c" stroke="#2f3545" stroke-width="1.6"/>
  <rect x="728" y="204" width="474" height="52" rx="10" fill="#0b291d" stroke="#34d399" stroke-width="1.4"/>
  <text x="748" y="236" fill="#e5e7eb" font-family="{FONT_MONO}" font-size="16">tests (pytest)</text>
  <text x="1182" y="236" text-anchor="end" fill="#34d399" font-family="{FONT_MONO}" font-size="16" font-weight="750">28 CAUGHT · 12 WAVED</text>

  <rect x="728" y="268" width="474" height="52" rx="10" fill="#321318" stroke="#f87171" stroke-width="1.4"/>
  <text x="748" y="300" fill="#e5e7eb" font-family="{FONT_MONO}" font-size="16">compile (py_compile)</text>
  <text x="1182" y="300" text-anchor="end" fill="#f87171" font-family="{FONT_MONO}" font-size="16" font-weight="750">0 CAUGHT · 40 WAVED</text>

  <rect x="728" y="332" width="474" height="52" rx="10" fill="#2a1f08" stroke="#f59e0b" stroke-width="1.4"/>
  <text x="748" y="364" fill="#e5e7eb" font-family="{FONT_MONO}" font-size="16">seed-16 · widened handler</text>
  <text x="1182" y="364" text-anchor="end" fill="#fbbf24" font-family="{FONT_MONO}" font-size="16" font-weight="750">WAVED-THROUGH</text>

  <rect x="728" y="396" width="474" height="46" rx="10" fill="#0d2538" stroke="#38bdf8" stroke-width="1.4"/>
  <text x="748" y="424" fill="#7dd3fc" font-family="{FONT_MONO}" font-size="15.5" font-weight="700">--check -&gt; EXIT 1</text>
  <text x="1182" y="424" text-anchor="end" fill="#cbd5e1" font-family="{FONT_MONO}" font-size="15">canaryfield-seeds/64</text>

  <rect x="58" y="532" width="188" height="44" rx="22" fill="#2a1f08" stroke="#f59e0b" stroke-width="1.4"/>
  <text x="152" y="560" text-anchor="middle" fill="#fbbf24" font-family="{FONT_MONO}" font-size="15" font-weight="700">Zero-Dep Rust</text>

  <rect x="262" y="532" width="188" height="44" rx="22" fill="#14161c" stroke="#33394a" stroke-width="1.3"/>
  <text x="356" y="560" text-anchor="middle" fill="#e5e7eb" font-family="{FONT_MONO}" font-size="15" font-weight="600">264 Defect Seeds</text>

  <rect x="466" y="532" width="194" height="44" rx="22" fill="#14161c" stroke="#33394a" stroke-width="1.3"/>
  <text x="563" y="560" text-anchor="middle" fill="#e5e7eb" font-family="{FONT_MONO}" font-size="15" font-weight="600">WASM Defect Lab</text>

  <rect x="676" y="532" width="184" height="44" rx="22" fill="#14161c" stroke="#33394a" stroke-width="1.3"/>
  <text x="768" y="560" text-anchor="middle" fill="#e5e7eb" font-family="{FONT_MONO}" font-size="15" font-weight="600">GitHub Action</text>

  <rect x="876" y="532" width="236" height="44" rx="22" fill="#14161c" stroke="#33394a" stroke-width="1.3"/>
  <text x="994" y="560" text-anchor="middle" fill="#e5e7eb" font-family="{FONT_MONO}" font-size="15" font-weight="600">Parallel --jobs N</text>
</svg>
"""


def png_dimensions(path: Path) -> tuple[int, int]:
    data = path.read_bytes()
    assert data[:8] == b"\x89PNG\r\n\x1a\n", f"{path} is not a valid PNG"
    width, height = struct.unpack(">II", data[16:24])
    return width, height


def chrome_render_svg_to_png(svg_path: Path, png_path: Path, width: int, height: int) -> None:
    chrome = Path("/Applications/Google Chrome.app/Contents/MacOS/Google Chrome")
    if not chrome.exists():
        raise FileNotFoundError("Google Chrome not found for PNG rendering")
    with tempfile.TemporaryDirectory(dir=REPO_ROOT) as tmpdir:
        tmp = Path(tmpdir)
        html = tmp / "render.html"
        svg_uri = svg_path.resolve().as_uri()
        html.write_text(
            f"""<!DOCTYPE html><html><body style="margin:0;padding:0;overflow:hidden;background:transparent;">
<img src="{svg_uri}" style="display:block;width:{width}px;height:{height}px;">
</body></html>""",
            encoding="utf-8",
        )
        subprocess.run(
            [
                str(chrome),
                "--headless=new",
                "--disable-gpu",
                "--no-sandbox",
                "--hide-scrollbars",
                f"--user-data-dir={tmp / 'chrome-profile'}",
                "--default-background-color=00000000",
                f"--window-size={width},{height}",
                f"--screenshot={png_path}",
                html.resolve().as_uri(),
            ],
            check=True,
            stdout=subprocess.DEVNULL,
            stderr=subprocess.DEVNULL,
        )
    got_w, got_h = png_dimensions(png_path)
    assert (got_w, got_h) == (width, height), f"expected {width}x{height}, got {got_w}x{got_h}"


def resolve_pytest_executable() -> str:
    candidates: list[str] = []
    if os.environ.get("CANARYFIELD_PYTHON"):
        candidates.append(os.environ["CANARYFIELD_PYTHON"])
    for name in ("python3", "python"):
        found = shutil.which(name)
        if found:
            candidates.append(found)
    seen: set[str] = set()
    for raw in candidates:
        if not raw or raw in seen:
            continue
        seen.add(raw)
        py = Path(raw)
        if not py.exists():
            continue
        probe = subprocess.run(
            [str(py), "-c", "import pytest, sys; print(sys.executable)"],
            text=True,
            capture_output=True,
        )
        if probe.returncode == 0:
            real_py = probe.stdout.strip()
            return real_py if real_py else str(py)
    raise RuntimeError("No python interpreter with pytest installed was found (set CANARYFIELD_PYTHON)")


def build_real_demo_cast(binary: Path, scratch: Path) -> Path:
    """Run real canaryfield commands against examples/demo-project to produce an authentic asciinema v2 cast."""
    py_exe = resolve_pytest_executable()
    py_cmd = shlex.quote(py_exe)
    run_env = os.environ.copy()

    def run_cli(args: list[str]) -> tuple[int, str]:
        proc = subprocess.run(
            [str(binary), *args],
            text=True,
            capture_output=True,
            cwd=REPO_ROOT,
            env=run_env,
        )
        return proc.returncode, (proc.stdout or proc.stderr).rstrip()

    ver_rc, ver_out = run_cli(["--version"])
    assert ver_rc == 0 and ver_out == f"canaryfield {VERSION}", (
        f"stale or mismatched release binary version: rc={ver_rc} out={ver_out!r}"
    )
    txt_rc, txt_out = run_cli([
        "--target", "examples/demo-project",
        "--gate", f"tests={py_cmd} -m pytest -q",
        "--gate", f"compile={py_cmd} -m py_compile sample.py",
        "--jobs", "4",
        "--timeout", "10",
    ])
    assert txt_rc == 0, f"expected 0 exit from demo sweep, got {txt_rc}"
    assert "clean exit for gate tests is 0" in txt_out, f"broken tests baseline in txt_out:\n{txt_out[:400]}"
    assert "clean exit for gate compile is 0" in txt_out, f"broken compile baseline in txt_out:\n{txt_out[:400]}"
    assert "caught 28  waved-through 12" in txt_out, f"unexpected tests summary in txt_out:\n{txt_out[-400:]}"
    assert "compile  caught 0  waved-through 40" in txt_out, f"unexpected compile summary in txt_out:\n{txt_out[-400:]}"

    chk_code, _ = run_cli([
        "--check",
        "--target", "examples/demo-project",
        "--gate", f"tests={py_cmd} -m pytest -q",
        "--gate", f"compile={py_cmd} -m py_compile sample.py",
        "--jobs", "4",
        "--timeout", "10",
    ])
    assert chk_code == 1, f"expected --check exit 1, got {chk_code}"
    cls_rc, cls_out = run_cli(["--list-classes"])
    assert cls_rc == 0, f"--list-classes failed with exit {cls_rc}"

    events: list[list[object]] = []
    t = 0.0

    def emit(text: str, dt: float = 0.035) -> None:
        nonlocal t
        t = round(t + dt, 3)
        events.append([t, "o", text.replace("\n", "\r\n")])

    def type_cmd(cmd: str) -> None:
        emit("\x1b[1;33m$\x1b[0m ", 0.25)
        for ch in cmd:
            emit(ch, 0.015)
        emit("\r\n", 0.14)

    emit(
        f"\x1b[2J\x1b[H\x1b[1;33m# {ver_out} | 264-seed defect planting & multi-gate scoring\x1b[0m\r\n\r\n",
        0.15,
    )

    type_cmd('canaryfield --target examples/demo-project --gate "tests=python3 -m pytest -q" --gate "compile=python3 -m py_compile sample.py" --jobs 4')
    lines = txt_out.splitlines()
    header_lines = lines[:10]
    planted_rows = [ln for ln in lines[10:-3] if "sample.py" in ln]
    total_seed_rows = sum(1 for ln in lines if ln.startswith("seed-"))
    summary_lines = lines[-3:]

    def colorize(ln: str) -> str:
        if "waved-through" in ln and "caught" in ln:
            return ln.replace("caught", "\x1b[1;32mcaught\x1b[0m").replace("waved-through", "\x1b[1;31mwaved-through\x1b[0m")
        if "waved-through" in ln:
            return f"\x1b[1;31m{ln}\x1b[0m"
        if ln.startswith("  tests"):
            return f"\x1b[1;32m{ln}\x1b[0m"
        if ln.startswith("  compile"):
            return f"\x1b[1;31m{ln}\x1b[0m"
        if ln.startswith("target unchanged"):
            return f"\x1b[36m{ln}\x1b[0m"
        return ln

    for ln in header_lines:
        emit(colorize(ln) + "\r\n", 0.04)
    for ln in planted_rows[:14]:
        emit(colorize(ln) + "\r\n", 0.06)
    emit(f"\x1b[2m... ({total_seed_rows} registered defect seeds evaluated across 2 gates) ...\x1b[0m\r\n", 0.15)
    for ln in summary_lines:
        emit(colorize(ln) + "\r\n", 0.15)
    emit("\r\n", 1.6)

    type_cmd('canaryfield --check --target examples/demo-project --gate "tests=python3 -m pytest -q" --gate "compile=python3 -m py_compile sample.py" --jobs 4 > /dev/null; echo "exit $?"')
    emit(f"\x1b[1;31mexit {chk_code}\x1b[0m  \x1b[33m# 12 defect seeds waved through tests (40 through compile)\x1b[0m\r\n\r\n", 1.7)

    type_cmd("canaryfield --list-classes | head -n 6")
    for ln in cls_out.splitlines()[:6]:
        emit(f"\x1b[36m{ln}\x1b[0m\r\n", 0.08)
    emit("", 2.0)

    cast_path = scratch / "money-shot.cast"
    header = json.dumps({"version": 2, "width": 112, "height": 34, "title": f"canaryfield {VERSION_TAG}"})
    cast_lines = [header, *(json.dumps(ev) for ev in events)]
    cast_path.write_text("\n".join(cast_lines) + "\n", encoding="utf-8")
    return cast_path


def render_demo_gif_and_poster() -> None:
    agg = shutil.which("agg") or "/opt/homebrew/bin/agg"
    ffmpeg = shutil.which("ffmpeg") or "/opt/homebrew/bin/ffmpeg"
    binary = REPO_ROOT / "target" / "release" / "canaryfield"
    assert binary.is_file(), f"build release binary first at {binary}"
    with tempfile.TemporaryDirectory(dir=REPO_ROOT) as tmpdir:
        scratch = Path(tmpdir)
        cast_path = build_real_demo_cast(binary, scratch)
        scratch_gif = scratch / "money-shot.gif"
        scratch_poster = scratch / "money-shot-poster.png"
        subprocess.run(
            [
                agg,
                "--theme",
                "monokai",
                "--font-size",
                "16",
                "--cols",
                "112",
                "--rows",
                "34",
                str(cast_path),
                str(scratch_gif),
            ],
            check=True,
        )
        frames_dir = scratch / "frames"
        frames_dir.mkdir(parents=True, exist_ok=True)
        subprocess.run(
            [
                ffmpeg,
                "-y",
                "-i",
                str(scratch_gif),
                str(frames_dir / "frame_%04d.png"),
            ],
            check=True,
            stdout=subprocess.DEVNULL,
            stderr=subprocess.DEVNULL,
        )
        all_frames = sorted(frames_dir.glob("frame_*.png"))
        assert all_frames, "ffmpeg extracted zero frames from money-shot.gif"
        mid_idx = max(0, int(len(all_frames) * 0.72))
        shutil.copyfile(all_frames[mid_idx], scratch_poster)
        assert scratch_gif.stat().st_size < 2_500_000, f"money-shot.gif too large: {scratch_gif.stat().st_size}"
        png_dimensions(scratch_poster)
        shutil.copyfile(scratch_gif, DOCS_MEDIA / "money-shot.gif")
        shutil.copyfile(scratch_poster, DOCS_MEDIA / "money-shot-poster.png")


def generated_svgs() -> dict[Path, str]:
    out: dict[Path, str] = {
        DOCS_MEDIA / "icon.svg": render_icon_svg(),
        DOCS_MEDIA / "social-card.svg": render_social_card_svg(),
    }
    for mode in ("dark", "light"):
        out[DOCS_MEDIA / f"canaryfield-lockup-{mode}.svg"] = render_lockup_svg(mode)
        out[DOCS_MEDIA / f"hero-{mode}.svg"] = render_hero_svg(mode)
        out[DOCS_MEDIA / f"how-it-works-{mode}.svg"] = render_how_it_works_svg(mode)
        out[DOCS_MEDIA / f"gate-truth-arc-{mode}.svg"] = render_gate_truth_arc_svg(mode)
    return out


def validate_svg_file(path: Path) -> None:
    ET.fromstring(path.read_text(encoding="utf-8"))


def main() -> int:
    parser = argparse.ArgumentParser(description="Render deterministic canaryfield brand visuals and money shot")
    parser.add_argument("--skip-gif", action="store_true", help="Only render SVGs and PNGs")
    args = parser.parse_args()

    DOCS_MEDIA.mkdir(parents=True, exist_ok=True)
    for path, content in generated_svgs().items():
        path.write_text(content, encoding="utf-8")
        validate_svg_file(path)

    chrome_render_svg_to_png(DOCS_MEDIA / "icon.svg", DOCS_MEDIA / "icon.png", 512, 512)
    chrome_render_svg_to_png(DOCS_MEDIA / "social-card.svg", DOCS_MEDIA / "social-card.png", 1280, 640)

    if not args.skip_gif:
        render_demo_gif_and_poster()

    print(f"Rendered canaryfield {VERSION_TAG} assets in {DOCS_MEDIA}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
