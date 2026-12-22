import math
import os
from PIL import Image, ImageDraw

ROOT = r"C:\Users\Bogdan\.gemini\antigravity\scratch\radiotochka-95"
ASSETS = os.path.join(ROOT, "assets")
WEB = os.path.join(ROOT, "website")
WEB_ASSETS = os.path.join(WEB, "assets")
os.makedirs(ASSETS, exist_ok=True)
os.makedirs(WEB_ASSETS, exist_ok=True)

# Crisp 5x7 pixel bitmap font for high-craft retro software logo & 88x31 button
FONT_3X5 = {
    'Р': ["###.", "#..#", "###.", "#...", "#..."],
    'А': [".##.", "#..#", "####", "#..#", "#..#"],
    'Д': [".##.", ".#.#", ".#.#", "####", "#..#"],
    'І': ["###", ".#.", ".#.", ".#.", "###"],
    'О': [".##.", "#..#", "#..#", "#..#", ".##."],
    'Т': ["###", ".#.", ".#.", ".#.", ".#."],
    'Ч': ["#..#", "#..#", "####", "...#", "...#"],
    'К': ["#..#", "#.#.", "##..", "#.#.", "#..#"],
    '9': ["###", "#.#", "###", "..#", "###"],
    '5': ["###", "#..", "###", "..#", "###"],
    '1': [".#.", "##.", ".#.", ".#.", "###"],
    '2': ["###", "..#", "###", "#..", "###"],
    'K': ["#.#", "#.#", "##.", "#.#", "#.#"],
    'R': ["###.", "#..#", "###.", "#.#.", "#..#"],
    'A': [".##.", "#..#", "####", "#..#", "#..#"],
    'D': ["###.", "#..#", "#..#", "#..#", "###."],
    'I': ["###", ".#.", ".#.", ".#.", "###"],
    'O': [".##.", "#..#", "#..#", "#..#", ".##."],
    'T': ["###", ".#.", ".#.", ".#.", ".#."],
    'C': [".###", "#...", "#...", "#...", ".###"],
    'H': ["#..#", "#..#", "####", "#..#", "#..#"],
    'W': ["#...#", "#...#", "#.#.#", "##.##", "#...#"],
    'N': ["#..#", "##.#", "#.##", "#..#", "#..#"],
    '/': ["..#", "..#", ".#.", "#..", "#.."],
    ' ': ["..", "..", "..", "..", ".."],
    '-': ["...", "...", "###", "...", "..."],
    '•': ["...", ".#.", "###", ".#.", "..."],
    'У': ["#..#", "#..#", ".###", "...#", "###."],
    'С': [".###", "#...", "#...", "#...", ".###"],
    'П': ["####", "#..#", "#..#", "#..#", "#..#"],
    'Л': [".###", "#..#", "#..#", "#..#", "#..#"],
    'Ь': ["#...", "#...", "###.", "#..#", "###."],
    'Н': ["#..#", "#..#", "####", "#..#", "#..#"],
    'Е': ["####", "#...", "###.", "#...", "####"],
    'FM': ["###", "#..", "##.", "#..", "#.."],
}


def draw_bitmap_text(im, x, y, text, color, scale=1, shadow=(0, 0, 0, 255)):
    px = im.load()
    w_im, h_im = im.size
    cx = x
    for ch in text:
        glyph = FONT_3X5.get(ch)
        if not glyph:
            cx += 3 * scale
            continue
        gw = len(glyph[0])
        for r_i, row in enumerate(glyph):
            for c_i, bit in enumerate(row):
                if bit == '#':
                    for sy in range(scale):
                        for sx in range(scale):
                            if shadow:
                                sxp = cx + c_i * scale + sx + scale
                                syp = y + r_i * scale + sy + scale
                                if 0 <= sxp < w_im and 0 <= syp < h_im:
                                    px[sxp, syp] = shadow
                            xp = cx + c_i * scale + sx
                            yp = y + r_i * scale + sy
                            if 0 <= xp < w_im and 0 <= yp < h_im:
                                px[xp, yp] = color
        cx += (gw + 1) * scale
    return cx - x


def make_logo_square():
    # Authentic 256x256 90s software emblem: bakelite Radio-Tochka + glowing VFD + UA ribbon + antenna waves
    S = 256
    im = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    d = ImageDraw.Draw(im)

    # Outer CRT / Win95 dark shadow + beveled cream casing
    d.rectangle([14, 24, 244, 236], fill=(24, 18, 12, 255))
    d.rectangle([10, 20, 238, 230], fill=(224, 212, 184, 255), outline=(64, 48, 34, 255), width=4)
    # Win95 highlight edges
    d.line([14, 24, 234, 24], fill=(254, 250, 240, 255), width=3)
    d.line([14, 24, 14, 226], fill=(254, 250, 240, 255), width=3)

    # Dark walnut top header bar inside logo
    d.rectangle([20, 30, 228, 62], fill=(82, 46, 24, 255), outline=(36, 20, 12, 255), width=2)
    draw_bitmap_text(im, 32, 39, "РАДІО-ТОЧКА 95", (255, 224, 120, 255), scale=3, shadow=(24, 12, 6, 255))

    # Left speaker grille box
    d.rectangle([24, 74, 152, 214], fill=(64, 44, 30, 255), outline=(28, 18, 12, 255), width=3)
    for gy in range(86, 206, 12):
        for gx in range(36, 144, 12):
            d.ellipse([gx - 3, gy - 3, gx + 3, gy + 3], fill=(20, 12, 8, 255))
    # Metallic badge in center of grille
    d.rectangle([54, 130, 122, 156], fill=(206, 184, 140, 255), outline=(42, 28, 18, 255), width=2)
    draw_bitmap_text(im, 64, 138, "ДРТ-1", (36, 22, 12, 255), scale=2, shadow=None)

    # Right control panel: Neon LED, Rotary Knob, VFD Mini Screen, UA Flag
    # Neon glowing power bulb
    d.ellipse([172, 74, 210, 112], fill=(255, 90, 30, 75))
    d.ellipse([178, 80, 204, 106], fill=(255, 58, 20, 255), outline=(120, 20, 8, 255), width=2)
    d.ellipse([184, 86, 192, 94], fill=(255, 225, 165, 255))

    # Bakelite Rotary Volume Knob
    d.ellipse([166, 122, 216, 172], fill=(48, 44, 40, 255), outline=(20, 18, 16, 255), width=3)
    d.ellipse([172, 128, 210, 166], fill=(68, 62, 56, 255))
    d.line([191, 147, 205, 131], fill=(255, 236, 185, 255), width=5)

    # Ukrainian flag badge at bottom right
    d.rectangle([168, 186, 216, 199], fill=(0, 87, 183, 255))
    d.rectangle([168, 199, 216, 212], fill=(255, 215, 0, 255))
    d.rectangle([168, 186, 216, 212], outline=(28, 20, 14, 255), width=2)

    # Save ICO & Square Logo
    im.save(os.path.join(ASSETS, "radiotochka.ico"), format="ICO", sizes=[(16, 16), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)])
    im.save(os.path.join(WEB_ASSETS, "radiotochka.ico"), format="ICO", sizes=[(16, 16), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)])
    im.save(os.path.join(ASSETS, "logo_emblem.png"))
    im.save(os.path.join(WEB_ASSETS, "logo_emblem.png"))
    return im


def make_logo_banner(emblem):
    # Wide retro 90s software banner logo (420x104) used on site header & about dialog
    W, H = 420, 104
    im = Image.new("RGBA", (W, H), (10, 22, 14, 255))
    d = ImageDraw.Draw(im)

    # Classic 3D Win95 border around dark VFD banner
    d.rectangle([0, 0, W - 1, H - 1], outline=(0, 0, 0, 255))
    d.line([1, 1, W - 2, 1], fill=(255, 248, 232, 255), width=2)
    d.line([1, 1, 1, H - 2], fill=(255, 248, 232, 255), width=2)
    d.line([1, H - 2, W - 2, H - 2], fill=(108, 96, 76, 255), width=2)
    d.line([W - 2, 1, W - 2, H - 2], fill=(108, 96, 76, 255), width=2)

    # Subtle scanline grid on VFD background
    for y in range(4, H - 4, 3):
        d.line([4, y, W - 5, y], fill=(16, 36, 22, 255))

    # Paste resized emblem on the left
    mini = emblem.resize((84, 84), Image.Resampling.LANCZOS)
    im.paste(mini, (10, 10), mini)

    # Crisp pixel typography on right
    draw_bitmap_text(im, 106, 18, "РАДІО-ТОЧКА 95", (255, 206, 48, 255), scale=4, shadow=(0, 0, 0, 255))
    draw_bitmap_text(im, 106, 52, "СУСПІЛЬНЕ • 192K", (64, 255, 104, 255), scale=3, shadow=(0, 0, 0, 255))

    # Rainbow underline + mini equalizer bars on bottom right
    eq = [5, 11, 8, 14, 6, 12, 9, 4]
    for i, bh in enumerate(eq):
        bx = 106 + i * 11
        col = (255, 55, 55, 255) if bh >= 12 else ((255, 215, 40, 255) if bh >= 8 else (64, 255, 104, 255))
        d.rectangle([bx, 92 - bh, bx + 7, 92], fill=col)

    draw_bitmap_text(im, 208, 80, "WIN95 / ANDROID", (0, 230, 255, 255), scale=2, shadow=(0, 0, 0, 255))

    im.save(os.path.join(ASSETS, "logo.png"))
    im.save(os.path.join(WEB_ASSETS, "logo.png"))
    return im


def make_88x31_from_logo(emblem):
    # Exact 88x31 web badge faithfully representing the official Radio-Tochka 95 logo
    W, H = 88, 31
    frames = []
    eq_heights = [
        [2, 5, 3, 6],
        [4, 3, 6, 4],
        [6, 4, 2, 5],
        [3, 6, 4, 2],
        [5, 2, 5, 4],
        [2, 4, 6, 3],
    ]
    mini_logo = emblem.resize((25, 25), Image.Resampling.LANCZOS)

    for f in range(6):
        im = Image.new("RGBA", (W, H), (8, 22, 14, 255))
        px = im.load()

        # Subtle CRT scanline rows across VFD right half
        for y in range(2, H - 2):
            row_col = (12, 30, 18, 255) if (y % 2 == 0) else (8, 20, 12, 255)
            for x in range(28, W - 2):
                px[x, y] = row_col

        # Left logo emblem panel (warm bakelite frame around resized emblem)
        for y in range(2, H - 2):
            for x in range(2, 28):
                px[x, y] = (224, 212, 184, 255)
        im.paste(mini_logo, (3, 3), mini_logo)

        # Blinking neon LED pulse right on the logo's power lamp
        if f % 2 == 0:
            px[20, 9] = (255, 85, 25, 255)
            px[21, 9] = (255, 85, 25, 255)
            px[20, 10] = (255, 230, 140, 255)

        # Crisp dark walnut divider
        for y in range(2, H - 2):
            px[28, y] = (46, 34, 24, 255)

        # Crisp pixel text matching logo.png banner
        draw_bitmap_text(im, 31, 6, "РАДІОТОЧКА", (255, 210, 52, 255), scale=1)
        draw_bitmap_text(im, 31, 17, "95", (65, 255, 100, 255), scale=1)
        draw_bitmap_text(im, 43, 17, "192K", (0, 232, 255, 255), scale=1)

        # Equalizer bars
        for bi, bh in enumerate(eq_heights[f]):
            bx = 68 + bi * 4
            for row in range(bh):
                by = 24 - row
                col = (255, 50, 50, 255) if row >= 5 else ((255, 220, 35, 255) if row >= 3 else (65, 255, 95, 255))
                px[bx, by] = col
                px[bx + 1, by] = col
                px[bx + 2, by] = col

        # Outer 1px border + Win95 bevel
        for x in range(W):
            px[x, 0] = (0, 0, 0, 255)
            px[x, H - 1] = (0, 0, 0, 255)
        for y in range(H):
            px[0, y] = (0, 0, 0, 255)
            px[W - 1, y] = (0, 0, 0, 255)
        for x in range(1, W - 1):
            px[x, 1] = (255, 250, 235, 255)
            px[x, H - 2] = (92, 82, 68, 255)
        for y in range(1, H - 1):
            px[1, y] = (255, 250, 235, 255)
            px[W - 2, y] = (92, 82, 68, 255)

        frames.append(im.convert("P", palette=Image.Palette.ADAPTIVE, colors=64))

    out_web = os.path.join(WEB, "button.gif")
    frames[0].save(out_web, save_all=True, append_images=frames[1:], loop=0, duration=160, disposal=2)
    out_prev = os.path.join(ROOT, "scripts", "button_logo_4x.png")
    frames[0].convert("RGBA").resize((W * 4, H * 4), Image.Resampling.NEAREST).save(out_prev)
    print("Generated logo.png, logo_emblem.png, radiotochka.ico, and button.gif!")


if __name__ == "__main__":
    emb = make_logo_square()
    make_logo_banner(emb)
    make_88x31_from_logo(emb)
