import os
import math
from PIL import Image, ImageDraw, ImageFont

OUT_DIR = os.path.join(os.path.dirname(os.path.dirname(__file__)), "assets")
GEO_DIR = os.path.join(OUT_DIR, "geocities")
os.makedirs(GEO_DIR, exist_ok=True)


def save_gif(frames, path, duration=140):
    pal_frames = []
    for im in frames:
        rgba = im.convert("RGBA")
        # Quantize RGB channels cleanly while preserving hard 1-bit transparency
        alpha = rgba.getchannel("A")
        rgb = rgba.convert("RGB").quantize(colors=255, method=Image.Quantize.MEDIANCUT, dither=Image.Dither.NONE)
        p = rgb.convert("RGBA")
        p.putalpha(alpha)
        # Convert to P with index 255 as transparency
        pal = Image.new("P", rgba.size)
        pal_rgb = rgba.convert("RGB").quantize(colors=254, method=Image.Quantize.MEDIANCUT, dither=Image.Dither.NONE)
        palette = pal_rgb.getpalette()[: 254 * 3]
        palette += [0, 0, 0] * (256 - len(palette) // 3)
        # Put transparent color at index 255
        palette[255 * 3 : 255 * 3 + 3] = [0, 255, 0]
        pal.putpalette(palette)
        src_px = pal_rgb.load()
        a_px = alpha.load()
        dst_px = pal.load()
        w, h = rgba.size
        for y in range(h):
            for x in range(w):
                if a_px[x, y] < 128:
                    dst_px[x, y] = 255
                else:
                    dst_px[x, y] = src_px[x, y]
        pal_frames.append(pal)

    pal_frames[0].save(
        path,
        save_all=True,
        append_images=pal_frames[1:],
        loop=0,
        duration=duration,
        transparency=255,
        disposal=2,
    )


def make_on_air():
    frames = []
    w, h = 88, 31
    for i in range(6):
        im = Image.new("RGBA", (w, h), (16, 8, 24, 255))
        d = ImageDraw.Draw(im)
        # Classic Win95/GeoCities bevel border
        c_border = (255, 40, 40, 255) if i % 2 == 0 else (255, 220, 0, 255)
        d.rectangle([0, 0, w - 1, h - 1], outline=(192, 192, 192, 255))
        d.rectangle([1, 1, w - 2, h - 2], outline=c_border)
        # Blinking dot
        if i % 2 == 0:
            d.ellipse([6, 9, 17, 20], fill=(255, 30, 30, 255), outline=(255, 180, 180, 255))
        else:
            d.ellipse([6, 9, 17, 20], fill=(120, 15, 15, 255), outline=(180, 50, 50, 255))
        # Pixel text "ON AIR" & "LIVE 90s"
        txt_col = (255, 255, 80, 255) if i % 2 == 0 else (255, 120, 40, 255)
        d.text((23, 5), "ON AIR!", fill=txt_col)
        d.text((23, 17), "УКР.РАДІО", fill=(0, 255, 200, 255))
        frames.append(im)
    save_gif(frames, os.path.join(GEO_DIR, "on_air.gif"), duration=280)


def make_spinning_cd():
    frames = []
    size = 40
    cx, cy = 20, 20
    for f in range(12):
        im = Image.new("RGBA", (size, size), (0, 0, 0, 0))
        px = im.load()
        ang0 = (f / 12.0) * 2.0 * math.pi
        for y in range(size):
            for x in range(size):
                dx, dy = x - cx + 0.5, y - cy + 0.5
                r = math.hypot(dx, dy)
                if 5.5 <= r <= 18.0:
                    a = math.atan2(dy, dx) - ang0
                    s = math.sin(a * 2.0)
                    c = math.cos(a * 2.0)
                    # Iridescent silver/rainbow 90s CD shine
                    base = 175 + int(55 * s)
                    rr = max(60, min(255, base + int(55 * math.sin(a + 0.0))))
                    gg = max(60, min(255, base + int(55 * math.sin(a + 2.1))))
                    bb = max(80, min(255, base + int(65 * math.sin(a + 4.2))))
                    if abs(r - 18.0) < 1.0 or abs(r - 5.5) < 1.0:
                        rr, gg, bb = 64, 64, 96
                    px[x, y] = (rr, gg, bb, 255)
                elif 3.2 <= r < 5.5:
                    px[x, y] = (180, 180, 195, 255)
        frames.append(im)
    save_gif(frames, os.path.join(GEO_DIR, "spinning_cd.gif"), duration=90)


def make_cassette_rec():
    frames = []
    w, h = 68, 42
    for f in range(8):
        im = Image.new("RGBA", (w, h), (0, 0, 0, 0))
        d = ImageDraw.Draw(im)
        # Cassette body
        d.rectangle([2, 2, w - 3, h - 3], fill=(42, 42, 48, 255), outline=(190, 190, 200, 255))
        # Label
        d.rectangle([7, 6, w - 8, 20], fill=(245, 232, 185, 255), outline=(180, 80, 20, 255))
        d.line([9, 10, w - 10, 10], fill=(210, 50, 30, 255), width=2)
        d.text((12, 11), "TDK-90", fill=(20, 20, 60, 255))
        # Tape window
        d.rectangle([14, 22, w - 15, 31], fill=(20, 20, 26, 255), outline=(120, 120, 130, 255))
        # Two spinning spools
        for sx in (21, w - 22):
            sy = 26
            d.ellipse([sx - 4, sy - 4, sx + 4, sy + 4], fill=(220, 220, 220, 255))
            ang = (f / 8.0) * 2.0 * math.pi
            for k in range(3):
                a = ang + k * (2.0 * math.pi / 3.0)
                x2 = sx + int(round(3.5 * math.cos(a)))
                y2 = sy + int(round(3.5 * math.sin(a)))
                d.line([sx, sy, x2, y2], fill=(30, 30, 35, 255))
        # Bottom trapezoid
        d.rectangle([16, 34, w - 17, h - 4], fill=(28, 28, 32, 255), outline=(90, 90, 100, 255))
        # Blinking red REC LED
        led = (255, 30, 30, 255) if (f // 2) % 2 == 0 else (110, 10, 10, 255)
        d.rectangle([w - 11, 5, w - 6, 10], fill=led)
        frames.append(im)
    save_gif(frames, os.path.join(GEO_DIR, "cassette_rec.gif"), duration=110)


def make_dancing_notes():
    frames = []
    w, h = 40, 32
    colors = [(0, 255, 255, 255), (255, 0, 255, 255), (255, 255, 0, 255), (50, 255, 50, 255)]
    for f in range(8):
        im = Image.new("RGBA", (w, h), (0, 0, 0, 0))
        d = ImageDraw.Draw(im)
        for n in range(2):
            nx = 7 + n * 18
            ny = 14 + int(round(5 * math.sin((f / 8.0) * 2.0 * math.pi + n * 1.8)))
            col = colors[(f + n) % len(colors)]
            # Note head + stem + flag
            d.ellipse([nx, ny + 4, nx + 7, ny + 10], fill=col)
            d.line([nx + 6, ny + 6, nx + 6, ny - 6], fill=col, width=2)
            d.line([nx + 6, ny - 6, nx + 11, ny - 3], fill=col, width=2)
        frames.append(im)
    save_gif(frames, os.path.join(GEO_DIR, "dancing_notes.gif"), duration=130)


def make_christmas_tree():
    frames = []
    w, h = 44, 56
    bulbs = [
        (22, 16), (17, 22), (27, 24), (14, 31), (22, 30), (30, 33),
        (11, 40), (20, 39), (26, 41), (33, 42)
    ]
    palette = [
        (255, 40, 40, 255),
        (255, 230, 30, 255),
        (40, 230, 255, 255),
        (255, 50, 220, 255),
        (80, 255, 80, 255),
    ]
    for f in range(6):
        im = Image.new("RGBA", (w, h), (0, 0, 0, 0))
        d = ImageDraw.Draw(im)
        # Trunk
        d.rectangle([19, 44, 25, 52], fill=(120, 68, 28, 255))
        # Pine tiers
        d.polygon([(22, 8), (11, 24), (33, 24)], fill=(12, 128, 42, 255))
        d.polygon([(22, 16), (8, 34), (36, 34)], fill=(16, 150, 50, 255))
        d.polygon([(22, 25), (5, 45), (39, 45)], fill=(10, 118, 38, 255))
        # Star on top (twinkling)
        sc = (255, 255, 100, 255) if f % 2 == 0 else (255, 190, 40, 255)
        d.line([22, 2, 22, 10], fill=sc, width=2)
        d.line([18, 6, 26, 6], fill=sc, width=2)
        d.rectangle([20, 4, 24, 8], fill=sc)
        # Blinking neon bulbs
        for idx, (bx, by) in enumerate(bulbs):
            c = palette[(idx + f) % len(palette)]
            if (idx + f) % 3 == 0:
                # Dimmed bulb
                c = (c[0] // 3, c[1] // 3, c[2] // 3, 255)
            else:
                d.ellipse([bx - 3, by - 3, bx + 3, by + 3], fill=(c[0], c[1], c[2], 140))
            d.ellipse([bx - 2, by - 2, bx + 2, by + 2], fill=c)
        frames.append(im)
    save_gif(frames, os.path.join(GEO_DIR, "christmas_tree.gif"), duration=220)


def make_garland_lights():
    frames = []
    w, h = 144, 22
    palette = [
        (255, 40, 50, 255),
        (255, 220, 30, 255),
        (40, 255, 90, 255),
        (30, 210, 255, 255),
        (255, 60, 230, 255),
    ]
    for f in range(5):
        im = Image.new("RGBA", (w, h), (0, 0, 0, 0))
        d = ImageDraw.Draw(im)
        # Dark green scalloped cord
        pts = []
        for x in range(0, w, 4):
            y = int(4 + 4 * abs(math.sin(x / 18.0)))
            pts.append((x, y))
        d.line(pts, fill=(20, 90, 35, 255), width=2)
        for i, bx in enumerate(range(8, w - 6, 16)):
            by = int(4 + 4 * abs(math.sin(bx / 18.0)))
            d.rectangle([bx - 2, by, bx + 2, by + 3], fill=(50, 50, 55, 255))
            c = palette[(i + f) % len(palette)]
            lit = (i + f) % 2 == 0
            col = c if lit else (max(25, c[0] // 3), max(25, c[1] // 3), max(25, c[2] // 3), 255)
            d.ellipse([bx - 3, by + 3, bx + 3, by + 11], fill=col)
            if lit:
                d.point((bx - 1, by + 5), fill=(255, 255, 255, 255))
        frames.append(im)
    save_gif(frames, os.path.join(GEO_DIR, "garland_lights.gif"), duration=240)


def make_geocities_88x31():
    frames = []
    w, h = 88, 31
    for f in range(4):
        im = Image.new("RGBA", (w, h), (0, 0, 128, 255))
        d = ImageDraw.Draw(im)
        d.rectangle([0, 0, w - 1, h - 1], outline=(255, 255, 255, 255))
        d.line([0, h - 1, w - 1, h - 1], fill=(128, 128, 128, 255))
        d.line([w - 1, 0, w - 1, h - 1], fill=(128, 128, 128, 255))
        # Starry GeoCities corner
        stars = [(8, 6), (78, 7), (72, 23), (12, 24)]
        for idx, (sx, sy) in enumerate(stars):
            if (idx + f) % 2 == 0:
                d.point((sx, sy), fill=(255, 255, 120, 255))
        d.text((16, 4), "СУСПІЛЬНЕ", fill=(255, 255, 0, 255))
        c2 = (0, 255, 255, 255) if f % 2 == 0 else (255, 120, 255, 255)
        d.text((10, 16), "WIN95 192K", fill=c2)
        frames.append(im)
    save_gif(frames, os.path.join(GEO_DIR, "geocities_88x31.gif"), duration=320)


def make_tv_cast():
    frames = []
    w, h = 44, 36
    for f in range(6):
        im = Image.new("RGBA", (w, h), (0, 0, 0, 0))
        d = ImageDraw.Draw(im)
        # Bunny ears antenna
        d.line([22, 9, 13, 1], fill=(180, 180, 190, 255), width=2)
        d.line([22, 9, 31, 1], fill=(180, 180, 190, 255), width=2)
        # Retro wooden/plastic CRT TV box
        d.rectangle([4, 9, w - 5, h - 3], fill=(96, 64, 42, 255), outline=(210, 190, 160, 255))
        # CRT Screen
        d.rectangle([8, 13, w - 13, h - 7], fill=(12, 28, 42, 255), outline=(40, 40, 40, 255))
        # Animated broadcast bars
        for i in range(3):
            yy = 16 + i * 4
            if (f + i) % 2 == 0:
                d.line([11, yy, w - 16, yy], fill=(0, 255, 220, 255), width=2)
        # Dials on right
        d.ellipse([w - 11, 14, w - 7, 18], fill=(210, 210, 210, 255))
        d.ellipse([w - 11, 21, w - 7, 25], fill=(210, 210, 210, 255))
        frames.append(im)
    save_gif(frames, os.path.join(GEO_DIR, "tv_cast.gif"), duration=180)


def make_app_icon():
    # Classic 90s Ukrainian "Радіо-точка" wall speaker icon
    im = Image.new("RGBA", (256, 256), (0, 0, 0, 0))
    d = ImageDraw.Draw(im)
    # Warm ivory/cream bakelite body with Win95 bevel
    d.rounded_rectangle([18, 28, 238, 228], radius=16, fill=(224, 214, 188, 255), outline=(72, 62, 48, 255), width=6)
    d.rounded_rectangle([26, 36, 230, 220], radius=12, outline=(250, 245, 230, 255), width=3)
    # Dark brown perforated grille area
    d.rounded_rectangle([42, 52, 168, 202], radius=8, fill=(58, 42, 32, 255), outline=(32, 22, 16, 255), width=4)
    for gy in range(66, 194, 14):
        for gx in range(56, 160, 14):
            d.ellipse([gx - 3, gy - 3, gx + 3, gy + 3], fill=(22, 14, 10, 255))
    # Glowing red/orange neon power LED + chrome tuning dial on right
    d.ellipse([186, 62, 212, 88], fill=(255, 65, 25, 255), outline=(140, 20, 10, 255), width=3)
    d.ellipse([192, 67, 200, 75], fill=(255, 220, 160, 255))
    # Rotary volume knob
    d.ellipse([178, 120, 220, 162], fill=(64, 60, 56, 255), outline=(24, 22, 20, 255), width=4)
    d.line([199, 141, 212, 126], fill=(245, 235, 200, 255), width=5)
    # Small blue-yellow Ukrainian flag badge at bottom right
    d.rectangle([182, 182, 216, 192], fill=(0, 87, 183, 255))
    d.rectangle([182, 192, 216, 202], fill=(255, 215, 0, 255))
    im.save(
        os.path.join(OUT_DIR, "radiotochka.ico"),
        format="ICO",
        sizes=[(16, 16), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)],
    )


if __name__ == "__main__":
    make_on_air()
    make_spinning_cd()
    make_cassette_rec()
    make_dancing_notes()
    make_christmas_tree()
    make_garland_lights()
    make_geocities_88x31()
    make_tv_cast()
    make_app_icon()
    print("Generated all GeoCities GIFs and radiotochka.ico!")
