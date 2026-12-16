from pathlib import Path
from PIL import Image

ROOT = Path(__file__).resolve().parents[2]
SOURCE = ROOT / "assets/native/timeline/26.png"
TARGET = ROOT / "assets/native/timeline/race-results-background.png"

image = Image.open(SOURCE).convert("RGB")
pixels = image.load()
source_pixels = Image.open(SOURCE).convert("RGB").load()

# Frame 26's DefineEditText fields are at x≈96..311, y≈153..183 and 215..398.
# Their background is a vertical blue/green gradient; the adjacent x=95 column
# is the same background without the rasterized default strings.
for y in (*range(153, 184), *range(215, 400)):
    background = pixels[95, y]
    for x in range(96, 312):
        pixels[x, y] = background

# FFDec also lets the long default string spill outside the text-field bounds.
# Restore the narrow exposed sky gap from blue-dominant pixels in the original,
# interpolating rows fully covered by text. The ad-panel fill is sampled from its
# clear far-right edge, so the cloud artwork remains untouched.
sky_rows = {}
for y in range(215, 340):
    candidates = [
        source_pixels[x, y]
        for x in range(312, 330)
        if source_pixels[x, y][2] - source_pixels[x, y][0] > 65
        and source_pixels[x, y][1] - source_pixels[x, y][0] > 30
    ]
    if candidates:
        sky_rows[y] = tuple(
            sorted(color[channel] for color in candidates)[len(candidates) // 2]
            for channel in range(3)
        )

for y in range(215, 340):
    if y not in sky_rows:
        lower = max((row for row in sky_rows if row < y), default=None)
        upper = min((row for row in sky_rows if row > y), default=None)
        if lower is not None and upper is not None:
            t = (y - lower) / (upper - lower)
            sky_rows[y] = tuple(
                round(sky_rows[lower][channel] * (1 - t) + sky_rows[upper][channel] * t)
                for channel in range(3)
            )
        elif lower is not None:
            sky_rows[y] = sky_rows[lower]
        elif upper is not None:
            sky_rows[y] = sky_rows[upper]
        else:
            sky_rows[y] = (160, 211, 255)
    for x in range(312, 330):
        pixels[x, y] = sky_rows[y]
    ad_panel = source_pixels[620, y]
    for x in range(330, 390):
        pixels[x, y] = ad_panel

TARGET.parent.mkdir(parents=True, exist_ok=True)
image.save(TARGET)
print(f"Wrote {TARGET} ({image.width}x{image.height}) from {SOURCE}")
