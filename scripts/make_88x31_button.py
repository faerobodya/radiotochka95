import os
from PIL import Image

# Crisp 3x5 / 4x5 pixel bitmap font (each glyph is 5 rows, strings of '#' and '.')
FONT = {
    'Р': ["###.", "#..#", "###.", "#...", "#..."],
    'А': [".##.", "#..#", "####", "#..#", "#..#"],
    'Д': [".##.", ".#.#", ".#.#", "####", "#..#"],
    'І': ["###", ".#.", ".#.", ".#.", "###"],
    'О': [".##.", "#..#", "#..#", "#..#", ".##."],
    'Т': ["###", ".#.", ".#.", ".#.", ".#."],
    'О2': [".##.", "#..#", "#..#", "#..#", ".##."],
    'Ч': ["#..#", "#..#", "####", "...#", "...#"],
    'К': ["#..#", "#.#.", "##..", "#.#.", "#..#"],
    '9': ["###", "#.#", "###", "..#", "###"],
    '5': ["###", "#..", "###", "..#", "###"],
    '1': [".#.", "##.", ".#.", ".#.", "###"],
    '2': ["###", "..#", "###", "#..", "###"],
    'K': ["#.#", "#.#", "##.", "#.#", "#.#"],
    'B': ["##.", "#.#", "##.", "#.#", "##."],
    'P': ["###", "#.#", "###", "#..", "#.."],
    'S': ["###", "#..", "###", "..#", "###"],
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
}

def draw_pixel_text(px, x, y, text, color, shadow=(0, 0, 0, 255)):
    cx = x
    for ch in text:
        glyph = FONT.get(ch)
        if not glyph:
            cx += 3
            continue
        w = len(glyph[0])
        for row_i, row in enumerate(glyph):
            for col_i, bit in enumerate(row):
                if bit == '#':
                    if shadow:
                        px[cx + col_i + 1, y + row_i + 1] = shadow
                    px[cx + col_i, y + row_i] = color
        cx += w + 1
    return cx - x

def make_button():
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

    for f in range(6):
        im = Image.new("RGBA", (W, H), (0, 0, 0, 255))
        px = im.load()

        # Fill interior with classic dark-slate / bakelite split
        for y in range(1, H - 1):
            for x in range(1, W - 1):
                px[x, y] = (14, 20, 32, 255)

        # Left Radio-Tochka hardware icon block (x=2..24, y=2..28)
        for y in range(2, H - 2):
            for x in range(2, 24):
                px[x, y] = (224, 212, 184, 255)
        # Inner bevel on left block
        for x in range(2, 24):
            px[x, 2] = (252, 248, 236, 255)
            px[x, H - 3] = (130, 116, 92, 255)
        for y in range(2, H - 2):
            px[2, y] = (252, 248, 236, 255)
            px[23, y] = (130, 116, 92, 255)

        # Speaker grille (x=4..16, y=5..24)
        for y in range(5, 25):
            for x in range(4, 17):
                px[x, y] = (68, 48, 34, 255)
        for gy in range(7, 24, 3):
            for gx in range(6, 16, 3):
                px[gx, gy] = (20, 12, 8, 255)

        # Glowing blinking red-orange power LED (x=19..20, y=6..7)
        led = (255, 70, 25, 255) if f % 2 == 0 else (180, 35, 15, 255)
        for dy in (6, 7):
            for dx in (19, 20):
                px[dx, dy] = led
        if f % 2 == 0:
            px[18, 6] = (255, 140, 60, 255)
            px[21, 7] = (255, 140, 60, 255)

        # Rotary knob (x=18..21, y=12..15)
        for dy in range(12, 16):
            for dx in range(18, 22):
                px[dx, dy] = (46, 42, 38, 255)
        px[19, 13] = (245, 232, 185, 255)
        px[20, 12] = (245, 232, 185, 255)

        # Tiny UA flag pixel badge (x=18..21, y=21..24)
        for dx in range(18, 22):
            px[dx, 21] = (0, 87, 183, 255)
            px[dx, 22] = (0, 87, 183, 255)
            px[dx, 23] = (255, 215, 0, 255)
            px[dx, 24] = (255, 215, 0, 255)

        # Divider line x=24
        for y in range(2, H - 2):
            px[24, y] = (32, 24, 18, 255)

        # Right VFD screen (x=25..85, y=2..28)
        for y in range(2, H - 2):
            for x in range(25, W - 2):
                px[x, y] = (8, 22, 12, 255)
        # Sunken VFD inner bevel
        for x in range(25, W - 2):
            px[x, 2] = (4, 10, 6, 255)
            px[x, H - 3] = (54, 88, 64, 255)
        for y in range(2, H - 2):
            px[25, y] = (4, 10, 6, 255)
            px[W - 3, y] = (54, 88, 64, 255)

        # Top text: "РАДІОТОЧКА" (10 chars, ~45px wide -> x=28, y=5)
        draw_pixel_text(px, 28, 6, "РАДІОТОЧКА", (255, 210, 50, 255))

        # Bottom-left text: "95" + "192K" in phosphor green
        draw_pixel_text(px, 28, 17, "95", (65, 255, 95, 255))
        draw_pixel_text(px, 41, 17, "192K", (0, 235, 255, 255))

        # Bottom-right 4-bar bouncing spectrum equalizer (x=65..82, y=16..24)
        bars = eq_heights[f]
        for bi, bh in enumerate(bars):
            bx = 66 + bi * 4
            for row in range(bh):
                by = 23 - row
                col = (255, 50, 50, 255) if row >= 5 else ((255, 220, 35, 255) if row >= 3 else (65, 255, 95, 255))
                px[bx, by] = col
                px[bx + 1, by] = col
                px[bx + 2, by] = col

        # Outer 1px black border + 1px inner Win95 bevel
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

    out_web = r"C:\Users\Bogdan\.gemini\antigravity\scratch\radiotochka-95\website\button.gif"
    out_preview = r"C:\Users\Bogdan\.gemini\antigravity\brain\03627b92-d319-49f2-8edd-2f17274edd61\scratch\button_preview_4x.png"
    os.makedirs(os.path.dirname(out_preview), exist_ok=True)

    frames[0].save(
        out_web,
        save_all=True,
        append_images=frames[1:],
        loop=0,
        duration=160,
        disposal=2,
    )
    # Save 4x nearest-neighbor preview for visual inspection
    frames[0].convert("RGBA").resize((W * 4, H * 4), Image.Resampling.NEAREST).save(out_preview)
    print("Saved 88x31 button:", out_web, os.path.getsize(out_web), "bytes")

if __name__ == "__main__":
    make_button()
