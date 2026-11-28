#!/usr/bin/env python3
# Thanks Claude for this awesome script :)
"""Generates one top-down SVG sprite per plant species.

Run from the crate root:   python3 tools/gen_plants.py
Writes:                    assets/plants/<name>.svg

Every sprite uses the same frame: viewBox -100..100 on both axes, and the plant
radius (= the circle the app draws around the plant) is exactly 100 units.
Hand-drawn files can replace any generated one as long as they keep that frame.
"""
import math
import os
import sys

OUT = sys.argv[1] if len(sys.argv) > 1 else "assets/plants"
R = 100.0

# (leaf count, length, width, angle offset in rad, colour mix outer->inner), relative to the radius
ROSETTE = [(7, 1.00, 0.46, 0.00, 0.00), (6, 0.72, 0.40, 0.52, 0.45), (5, 0.45, 0.32, 0.35, 0.80)]
STRAP = [(9, 1.00, 0.30, 0.00, 0.00), (7, 0.75, 0.28, 0.35, 0.45), (5, 0.45, 0.25, 0.20, 0.80)]
BROAD = [(6, 0.90, 0.60, 0.00, 0.00), (5, 0.65, 0.55, 0.50, 0.40), (4, 0.40, 0.50, 0.20, 0.80)]
BUSHY = [(9, 1.00, 0.38, 0.00, 0.00), (7, 0.70, 0.34, 0.30, 0.50), (5, 0.40, 0.30, 0.20, 0.80)]
COMPOUND = [(8, 1.00, 0.34, 0.00, 0.00), (6, 0.72, 0.30, 0.40, 0.50), (4, 0.42, 0.26, 0.20, 0.80)]
SPIKY = [(13, 1.00, 0.10, 0.00, 0.00), (10, 0.72, 0.10, 0.25, 0.40), (7, 0.42, 0.09, 0.10, 0.80)]
ROUND = [(5, 0.95, 0.70, 0.00, 0.00), (4, 0.62, 0.56, 0.60, 0.50), (3, 0.34, 0.40, 0.30, 0.80)]


def rgb(r, g, b):
    return (r, g, b)


def hexc(c):
    return "#%02x%02x%02x" % c


def mix(a, b, t):
    return tuple(round(a[i] + (b[i] - a[i]) * t) for i in range(3))


def shade(c, f):
    """f < 0 darkens, f > 0 lightens."""
    return mix(c, (255, 255, 255) if f > 0 else (0, 0, 0), abs(f))


def n(x):
    s = "%.1f" % x
    return s[:-2] if s.endswith(".0") else s


# name: (leaf kind, layers, outer, inner, bud, extras)
# leaf kinds: frilly | pointed | oval | broad | blade | compound | round
# extras: fruit=colour | flowers=(colour, petals, size) | rib=colour
#         comp=(nodes, aspect, angle[, leaflet scale]) | ripple=float | head | florets | pom=colour
SPECIES = {
    "lettuce": ("frilly", ROSETTE, rgb(52, 125, 62), rgb(120, 190, 90), rgb(190, 225, 120), {}),
    "romaine": ("pointed", STRAP, rgb(40, 110, 55), rgb(150, 200, 100), rgb(210, 235, 140), {}),
    "spinach": ("oval", BROAD, rgb(35, 100, 50), rgb(70, 140, 70), rgb(120, 175, 95), {}),
    "kale": ("frilly", BROAD, rgb(50, 95, 85), rgb(80, 140, 110), rgb(150, 190, 150), {"ripple": 0.34}),
    "chard": ("broad", BROAD, rgb(50, 115, 60), rgb(110, 170, 90), rgb(200, 60, 70), {"rib": rgb(205, 70, 90)}),
    "arugula": ("pointed", STRAP, rgb(60, 125, 55), rgb(130, 190, 90), rgb(190, 220, 120), {}),
    "tomato": ("compound", COMPOUND, rgb(46, 110, 50), rgb(90, 160, 70), rgb(150, 200, 90),
               {"comp": (3, 0.50, 50, 1.3), "fruit": rgb(205, 45, 40)}),
    "pepper": ("pointed", BROAD, rgb(38, 100, 48), rgb(80, 150, 70), rgb(150, 200, 90), {"fruit": rgb(225, 120, 30)}),
    "eggplant": ("oval", BROAD, rgb(60, 105, 60), rgb(100, 150, 90), rgb(150, 200, 110), {"fruit": rgb(95, 40, 110)}),
    "cucumber": ("broad", BROAD, rgb(45, 115, 55), rgb(95, 165, 80), rgb(230, 210, 70), {}),
    "zucchini": ("broad", BROAD, rgb(45, 105, 55), rgb(90, 150, 80), rgb(245, 190, 40), {"rib": rgb(190, 215, 170)}),
    "bean": ("oval", BUSHY, rgb(55, 125, 50), rgb(110, 175, 80), rgb(230, 235, 200), {}),
    "pea": ("oval", BUSHY, rgb(70, 140, 75), rgb(130, 190, 110), rgb(235, 240, 225), {}),
    "strawberry": ("broad", BROAD, rgb(50, 115, 55), rgb(100, 170, 80), rgb(240, 240, 200), {"fruit": rgb(215, 40, 65)}),
    "carrot": ("compound", COMPOUND, rgb(70, 140, 60), rgb(140, 200, 90), rgb(230, 140, 40), {"comp": (7, 0.20, 52)}),
    "radish": ("broad", BROAD, rgb(60, 120, 50), rgb(110, 170, 80), rgb(205, 60, 100), {"rib": rgb(200, 90, 130)}),
    "beetroot": ("broad", BROAD, rgb(55, 110, 55), rgb(110, 160, 85), rgb(150, 30, 70), {"rib": rgb(170, 45, 80)}),
    "onion": ("blade", SPIKY, rgb(70, 135, 60), rgb(130, 185, 95), rgb(220, 190, 120), {}),
    "garlic": ("blade", SPIKY, rgb(80, 140, 70), rgb(140, 190, 100), rgb(235, 230, 215), {}),
    "potato": ("compound", COMPOUND, rgb(50, 110, 50), rgb(95, 155, 75), rgb(235, 235, 245), {"comp": (3, 0.55, 48, 1.25)}),
    "broccoli": ("broad", BROAD, rgb(45, 100, 80), rgb(85, 145, 115), rgb(100, 150, 70), {"florets": True}),
    "cabbage": ("broad", BROAD, rgb(70, 125, 85), rgb(150, 200, 140), rgb(200, 230, 180), {"head": True}),
    "basil": ("oval", BROAD, rgb(30, 120, 60), rgb(110, 200, 110), rgb(200, 235, 150), {}),
    "parsley": ("compound", COMPOUND, rgb(40, 115, 45), rgb(90, 170, 75), rgb(140, 200, 100), {"comp": (5, 0.36, 55)}),
    "chives": ("blade", SPIKY, rgb(60, 130, 70), rgb(120, 185, 100), rgb(190, 110, 200), {"pom": rgb(190, 110, 200)}),
    "cilantro": ("compound", COMPOUND, rgb(70, 140, 70), rgb(130, 195, 100), rgb(235, 235, 225), {"comp": (5, 0.28, 58)}),
    "dill": ("compound", COMPOUND, rgb(95, 150, 80), rgb(150, 200, 110), rgb(230, 215, 80), {"comp": (8, 0.07, 62)}),
    "mint": ("oval", BUSHY, rgb(45, 120, 70), rgb(100, 175, 110), rgb(175, 160, 205), {}),
    "thyme": ("compound", COMPOUND, rgb(85, 120, 80), rgb(130, 165, 115), rgb(200, 150, 200), {"comp": (10, 0.50, 60, 0.80)}),
    "marigold": ("compound", COMPOUND, rgb(60, 120, 50), rgb(110, 170, 70), rgb(240, 150, 20),
                 {"comp": (6, 0.24, 55), "flowers": (rgb(245, 160, 25), 9, 1.0)}),
    "nasturtium": ("round", ROUND, rgb(60, 130, 60), rgb(110, 180, 90), rgb(250, 120, 40),
                   {"flowers": (rgb(240, 110, 35), 5, 1.15)}),
}


class Svg:
    def __init__(self):
        self.defs = []
        self.body = []
        self._id = 0

    def uid(self, prefix):
        self._id += 1
        return f"{prefix}{self._id}"


def leaf_shape(kind, length, width, ripple):
    """Path data of one leaf pointing along +x, starting at the origin."""
    L, h = length, width / 2.0
    if kind == "oval":
        return (f"M0,0C{n(.12*L)},{n(-1.4*h)} {n(.88*L)},{n(-1.4*h)} {n(L)},0"
                f"C{n(.88*L)},{n(1.4*h)} {n(.12*L)},{n(1.4*h)} 0,0Z")
    if kind == "pointed":
        return (f"M0,0C{n(.25*L)},{n(-1.5*h)} {n(.72*L)},{n(-1.15*h)} {n(L)},0"
                f"C{n(.72*L)},{n(1.15*h)} {n(.25*L)},{n(1.5*h)} 0,0Z")
    if kind == "broad":
        return (f"M0,0C{n(.02*L)},{n(-1.7*h)} {n(.58*L)},{n(-1.6*h)} {n(L)},0"
                f"C{n(.58*L)},{n(1.6*h)} {n(.02*L)},{n(1.7*h)} 0,0Z")
    if kind == "blade":
        h = max(h, 2.2)
        return (f"M0,{n(-h*.7)}C{n(.3*L)},{n(-h*1.2)} {n(.8*L)},{n(-h*.55)} {n(L)},0"
                f"C{n(.8*L)},{n(h*.55)} {n(.3*L)},{n(h*1.2)} 0,{n(h*.7)}Z")
    if kind == "frilly":
        pts_up, pts_dn = [], []
        steps = 26
        for i in range(steps + 1):
            t = i / steps
            env = math.sin(math.pi * t) ** 0.65
            w = 1.2 * h * env
            r = ripple * h * env * math.sin(t * math.pi * 7.0)
            x = L * t
            pts_up.append((x, -(w + r)))
            pts_dn.append((x, w + r * 0.8))
        pts = pts_up + pts_dn[::-1]
        return "M" + "L".join(f"{n(x)},{n(y)}" for x, y in pts) + "Z"
    raise ValueError(kind)


def leaf_group(sv, kind, length, width, colour, rib, ripple, comp):
    """Defines one leaf (pointing along +x); returns (id, svg)."""
    gid = sv.uid("leaf")
    L = length
    dark, light = shade(colour, -0.32), shade(colour, 0.12)
    rib_col = rib if rib else (255, 255, 255)
    rib_op = 0.9 if rib else 0.30
    parts = []

    if kind == "compound":
        nodes, aspect, ang = comp[:3]
        scale = comp[3] if len(comp) > 3 else 1.0
        stem_w = max(1.0, L * 0.03)
        parts.append(f'<path d="M0,0L{n(L*.94)},0" stroke="{hexc(dark)}" stroke-width="{n(stem_w)}" '
                     f'stroke-linecap="round" fill="none"/>')
        for k in range(nodes):
            t = k / max(1, nodes - 1)
            x = L * (0.22 + 0.62 * t)
            s = L * 0.36 * scale * (1.0 - 0.45 * t)  # leaflet length, smaller towards the tip
            ry = max(0.7, s * aspect)
            fill = hexc(shade(colour, 0.10 * (1 - t) - 0.05))
            for sign in (-1, 1):
                parts.append(f'<ellipse cx="{n(s/2)}" cy="0" rx="{n(s/2)}" ry="{n(ry)}" fill="{fill}" '
                             f'stroke="#000" stroke-opacity=".22" stroke-width=".6" '
                             f'transform="translate({n(x)},0) rotate({sign*ang})"/>')
        s = L * 0.24 * scale
        parts.append(f'<ellipse cx="{n(L - s*.45)}" cy="0" rx="{n(s*.6)}" ry="{n(max(.8, s*aspect*1.1))}" '
                     f'fill="{hexc(light)}" stroke="#000" stroke-opacity=".22" stroke-width=".6"/>')
        return gid, f'<g id="{gid}">' + "".join(parts) + "</g>"

    gradient = sv.uid("g")
    sv.defs.append(f'<linearGradient id="{gradient}" x1="0" y1="0" x2="1" y2="0">'
                   f'<stop offset="0" stop-color="{hexc(dark)}"/><stop offset=".55" stop-color="{hexc(colour)}"/>'
                   f'<stop offset="1" stop-color="{hexc(light)}"/></linearGradient>')

    if kind == "round":
        # lily-pad leaf: a stalk and a round blade with radial veins
        stalk = L * 0.22
        rx, ry = (L - stalk) / 2.0, width / 2.0 * 1.15
        cx = stalk + rx
        parts.append(f'<path d="M0,0L{n(stalk)},0" stroke="{hexc(dark)}" stroke-width="1.6" stroke-linecap="round"/>')
        parts.append(f'<ellipse cx="{n(cx)}" cy="0" rx="{n(rx)}" ry="{n(ry)}" fill="url(#{gradient})" '
                     f'stroke="#000" stroke-opacity=".25" stroke-width=".8"/>')
        for k in range(7):
            a = k / 7.0 * math.tau
            parts.append(f'<path d="M{n(cx)},0L{n(cx + math.cos(a)*rx*.92)},{n(math.sin(a)*ry*.92)}" '
                         f'stroke="{hexc(rib_col)}" stroke-opacity=".35" stroke-width=".8" fill="none"/>')
        return gid, f'<g id="{gid}">' + "".join(parts) + "</g>"

    parts.append(f'<path d="{leaf_shape(kind, L, width, ripple)}" fill="url(#{gradient})" '
                 f'stroke="#000" stroke-opacity=".25" stroke-width=".8" stroke-linejoin="round"/>')
    if kind != "blade":
        parts.append(f'<path d="M0,0L{n(L*.9)},0" stroke="{hexc(rib_col)}" stroke-opacity="{rib_op}" '
                     f'stroke-width="{n(max(.9, width*.05))}" stroke-linecap="round" fill="none"/>')
        h = width / 2.0
        for x in (0.28, 0.5, 0.7):
            for sign in (-1, 1):
                parts.append(f'<path d="M{n(x*L)},0L{n((x+.16)*L)},{n(sign*h*.55)}" stroke="#fff" '
                             f'stroke-opacity=".16" stroke-width=".7" fill="none"/>')
    return gid, f'<g id="{gid}">' + "".join(parts) + "</g>"


def flower(sv, colour, petals, size):
    gid = sv.uid("flower")
    p = []
    dark = hexc(shade(colour, -0.28))
    for k in range(petals):
        a = 360.0 / petals * k
        p.append(f'<ellipse cx="{n(7*size)}" cy="0" rx="{n(7*size)}" ry="{n((3.2 if petals > 6 else 4.6)*size)}" '
                 f'fill="{hexc(colour)}" stroke="{dark}" stroke-opacity=".6" stroke-width=".6" '
                 f'transform="rotate({n(a)})"/>')
    p.append(f'<circle r="{n(3.2*size)}" fill="{hexc(shade(colour, -0.35))}"/>')
    p.append(f'<circle r="{n(1.4*size)}" fill="{hexc(shade(colour, 0.35))}"/>')
    sv.defs.append(f'<g id="{gid}">' + "".join(p) + "</g>")
    return gid


def build(name):
    kind, layers, outer, inner, bud, ex = SPECIES[name]
    sv = Svg()
    sv.defs.append('<radialGradient id="shadow"><stop offset=".62" stop-color="#000" stop-opacity=".24"/>'
                   '<stop offset="1" stop-color="#000" stop-opacity="0"/></radialGradient>')
    sv.body.append('<circle r="100" fill="url(#shadow)"/>')

    for li, (count, length, width, offset, m) in enumerate(layers):
        colour = mix(outer, inner, m)
        base = 0.04 * R
        L0 = length * R - base
        W0 = width * R
        gid, group = leaf_group(sv, kind, L0, W0, colour, ex.get("rib"), ex.get("ripple", 0.22), ex.get("comp"))
        sv.defs.append(group)
        for i in range(count):
            jitter = math.sin(i * 7 + li * 13)
            angle = offset + math.tau * i / count + 0.12 * jitter
            sx = 1.0 - 0.09 * (0.5 + 0.5 * jitter)  # leaves only shrink, so tips stay inside the frame
            sv.body.append(f'<use xlink:href="#{gid}" transform="rotate({n(math.degrees(angle))}) '
                           f'translate({n(base)},0) scale({n(sx) if sx != 1 else 1},1)"/>')

    if ex.get("head"):
        sv.defs.append(f'<radialGradient id="head" cx=".4" cy=".35"><stop offset="0" stop-color="{hexc(shade(bud, .35))}"/>'
                       f'<stop offset=".7" stop-color="{hexc(bud)}"/><stop offset="1" stop-color="{hexc(shade(inner, -.1))}"/></radialGradient>')
        sv.body.append('<circle r="46" fill="url(#head)" stroke="#000" stroke-opacity=".28" stroke-width="1"/>')
        for a in (20, 140, 260):
            sv.body.append(f'<path d="M0,0Q{n(30*math.cos(math.radians(a)))},{n(30*math.sin(math.radians(a)))} '
                           f'{n(44*math.cos(math.radians(a+40)))},{n(44*math.sin(math.radians(a+40)))}" '
                           f'stroke="#fff" stroke-opacity=".35" stroke-width="1.2" fill="none"/>')

    if ex.get("florets"):
        spots = [(0, 0, 17)] + [(26 * math.cos(math.tau * k / 6 + .3), 26 * math.sin(math.tau * k / 6 + .3), 15) for k in range(6)]
        for x, y, r in spots:
            sv.body.append(f'<circle cx="{n(x)}" cy="{n(y)}" r="{n(r)}" fill="{hexc(shade(bud, -.05))}" '
                           f'stroke="#000" stroke-opacity=".25" stroke-width=".8"/>')
            for k in range(6):
                a = math.tau * k / 6
                sv.body.append(f'<circle cx="{n(x + math.cos(a)*r*.5)}" cy="{n(y + math.sin(a)*r*.5)}" r="2.6" '
                               f'fill="{hexc(shade(bud, .3))}" fill-opacity=".8"/>')

    if ex.get("pom"):
        c = ex["pom"]
        for k in range(16):
            a = math.tau * k * 0.382
            d = 3 + 11 * ((k % 5) / 4.0)
            sv.body.append(f'<circle cx="{n(math.cos(a)*d)}" cy="{n(math.sin(a)*d)}" r="5.2" fill="{hexc(shade(c, (k%3-1)*.08))}" '
                           f'stroke="#000" stroke-opacity=".2" stroke-width=".5"/>')

    if "fruit" in ex:
        for i in range(5):
            a = math.tau * i / 5 + 0.4
            x, y = math.cos(a) * 52, math.sin(a) * 52
            sv.body.append(f'<circle cx="{n(x)}" cy="{n(y)}" r="9" fill="{hexc(ex["fruit"])}" stroke="#000" '
                           f'stroke-opacity=".3" stroke-width="1.2"/>')
            sv.body.append(f'<circle cx="{n(x-3)}" cy="{n(y-3)}" r="2.6" fill="#fff" fill-opacity=".55"/>')

    if "flowers" in ex:
        colour, petals, size = ex["flowers"]
        fid = flower(sv, colour, petals, size)
        for i in range(6):
            a = math.tau * i / 6 + 0.3
            r = 56 if i % 2 == 0 else 40
            sv.body.append(f'<use xlink:href="#{fid}" transform="translate({n(math.cos(a)*r)},{n(math.sin(a)*r)}) '
                           f'rotate({i*17})"/>')

    sv.defs.append(f'<radialGradient id="bud" cx=".35" cy=".3"><stop offset="0" stop-color="{hexc(shade(bud, .45))}"/>'
                   f'<stop offset="1" stop-color="{hexc(bud)}"/></radialGradient>')
    sv.body.append('<circle r="9" fill="url(#bud)" stroke="#000" stroke-opacity=".3" stroke-width="1.2"/>')

    return ('<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" '
            'viewBox="-100 -100 200 200" width="200" height="200">'
            "<defs>" + "".join(sv.defs) + "</defs>" + "".join(sv.body) + "</svg>\n")


def main():
    os.makedirs(OUT, exist_ok=True)
    for name in SPECIES:
        with open(os.path.join(OUT, f"{name}.svg"), "w", encoding="utf-8") as fh:
            fh.write(build(name))
    print(f"wrote {len(SPECIES)} sprites to {OUT}")


if __name__ == "__main__":
    main()
