#!/usr/bin/env python3
"""Generate the transparent RGBA pixel-art button PNGs in assets/ui."""
from pathlib import Path
from PIL import Image, ImageDraw

OUT = Path(__file__).resolve().parent.parent / "assets" / "ui"
FILL, EDGE, INK, HI = (30, 52, 74, 170), (132, 178, 208, 235), (226, 240, 250, 255), (90, 140, 175, 200)


def base(round_=True):
    im = Image.new("RGBA", (32, 32), (0, 0, 0, 0))
    d = ImageDraw.Draw(im)
    if round_:
        d.ellipse((0, 0, 31, 31), fill=FILL, outline=EDGE)
        d.ellipse((2, 2, 29, 29), outline=HI)
    else:
        d.rectangle((0, 0, 31, 31), fill=FILL, outline=EDGE)
        d.rectangle((2, 2, 29, 29), outline=HI)
    return im, d


def icon(cat, name, draw, round_=True):
    im, d = base(round_)
    draw(d)
    (OUT / cat).mkdir(parents=True, exist_ok=True)
    im.resize((128, 128), Image.NEAREST).save(OUT / cat / f"{name}.png")


r, l, p, e = "rectangle", "line", "polygon", "ellipse"


def ops(*items):
    def run(d):
        for kind, xy in items:
            if kind == l:
                d.line(xy, fill=INK, width=2)
            elif kind == "o":
                d.ellipse(xy, outline=INK, width=2)
            else:
                getattr(d, kind)(xy, fill=INK)
    return run


icon("joysticks", "stick_base", ops((p, [(16, 3), (13, 7), (19, 7)]), (p, [(16, 29), (13, 25), (19, 25)]),
                                    (p, [(3, 16), (7, 13), (7, 19)]), (p, [(29, 16), (25, 13), (25, 19)])))
icon("joysticks", "stick_knob", ops(("o", (10, 10, 21, 21))))
icon("combat", "melee", ops((l, [(9, 23), (22, 9)]), (l, [(11, 24), (23, 11)]), (r, (7, 22, 10, 25))))
icon("combat", "reload", ops((r, (9, 11, 12, 23)), (r, (15, 11, 18, 23)), (r, (21, 11, 24, 23)), (p, [(9, 10), (10, 7), (12, 10)])))
icon("combat", "throw", ops((e, (10, 12, 22, 25)), (r, (13, 8, 19, 12)), (l, [(19, 9), (24, 13)])))
icon("combat", "dodge", ops((e, (18, 6, 23, 11)), (l, [(19, 11), (14, 18)]), (l, [(14, 18), (19, 25)]),
                            (l, [(14, 18), (8, 23)]), (l, [(17, 13), (24, 16)]), (l, [(5, 11), (11, 11)])))
icon("combat", "swap", ops((l, [(8, 12), (23, 12)]), (p, [(23, 8), (27, 12), (23, 16)]), (l, [(9, 21), (24, 21)]), (p, [(9, 17), (5, 21), (9, 25)])))
icon("combat", "sneak", ops((e, (8, 13, 24, 21)), (e, (14, 15, 18, 19))))
icon("world", "interact", ops((r, (8, 13, 21, 17)), (r, (8, 9, 11, 13)), (r, (15, 18, 24, 25))))
icon("world", "vehicle", ops((p, [(10, 25), (10, 14), (15, 7), (23, 7), (23, 25)])))
icon("world", "pickup", ops((r, (9, 18, 23, 25)), (p, [(16, 6), (10, 13), (22, 13)]), (r, (14, 13, 18, 16))))
icon("world", "craft", ops((l, [(9, 24), (21, 12)]), ("o", (18, 6, 26, 14))))
icon("vehicle", "gas", ops((p, [(16, 6), (7, 18), (25, 18)]), (r, (13, 18, 19, 25))))
icon("vehicle", "brake", ops((p, [(16, 26), (7, 14), (25, 14)]), (r, (13, 7, 19, 14))))
icon("vehicle", "drift", ops((l, [(8, 24), (14, 18)]), (l, [(14, 18), (12, 12)]), (l, [(12, 12), (23, 8)]), (l, [(16, 25), (24, 17)])))
icon("vehicle", "exit", ops((r, (7, 7, 10, 25)), (l, [(12, 16), (24, 16)]), (p, [(21, 11), (26, 16), (21, 21)])))
icon("vehicle", "repair", ops((r, (13, 7, 19, 25)), (r, (7, 13, 25, 19))))
icon("slots", "slot", ops(), round_=False)
icon("slots", "heal", ops((r, (13, 9, 19, 24)), (r, (9, 13, 23, 20))), round_=False)
icon("slots", "pause", ops((r, (10, 9, 13, 23)), (r, (19, 9, 22, 23))), round_=False)
