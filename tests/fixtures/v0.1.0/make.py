"""Makes the compatibility fixtures with a v0.1.0 binary. They are frozen: do not regenerate them to make
a failing test pass, because files like these are what users already have.

    python make.py path/to/stegosaur-0.1.0
"""
import pathlib
import random
import struct
import subprocess
import sys
import wave

from PIL import Image

HERE = pathlib.Path(__file__).resolve().parent
TOOL = str(pathlib.Path(sys.argv[1]).resolve())
PASS, OTHER = "fixture passphrase", "second fixture passphrase"


def run(*args):
    subprocess.run([TOOL, *map(str, args)], check=True, cwd=HERE, capture_output=True)


if (HERE / "secret.txt").exists():
    sys.exit("fixtures already exist")

(HERE / "secret.txt").write_bytes(b"Stegosaur compatibility fixture.\nFiles made by v0.1.0 must keep opening.\n")
(HERE / "public.txt").write_bytes(b"The public file.\n")
covers = HERE / "covers"
covers.mkdir()

rng = random.Random(1)
size = (128, 128)
noise = Image.frombytes("RGB", size, bytes(rng.randrange(256) for _ in range(size[0] * size[1] * 3)))
for ext, options in (("png", {}), ("bmp", {}), ("tiff", {}), ("ppm", {}), ("webp", {"lossless": True})):
    noise.save(covers / f"cover.{ext}", **options)
noise.resize((256, 256)).save(covers / "cover.jpg", quality=90)

with wave.open(str(covers / "cover.wav"), "wb") as out:
    out.setnchannels(1)
    out.setsampwidth(2)
    out.setframerate(22050)
    out.writeframes(b"".join(struct.pack("<h", rng.randrange(-3000, 3000)) for _ in range(30000)))
subprocess.run(["ffmpeg", "-y", "-loglevel", "error", "-i", str(covers / "cover.wav"), str(covers / "cover.flac")], check=True)

for ext in ("png", "bmp", "tiff", "ppm", "webp", "jpg", "wav", "flac"):
    run("embed", f"covers/cover.{ext}", f"single.{ext}", "--data", "secret.txt", "--pass", PASS)
run("embed", "covers/cover.png", "replace.png", "--data", "secret.txt", "--pass", PASS, "--mode", "replace")
run("embed", "covers/cover.png", "noparity.png", "--data", "secret.txt", "--pass", PASS, "--parity", "0")
run("hidden-embed", "covers/cover.png", "hidden.png", "--public-data", "public.txt", "--public-pass", PASS,
    "--hidden-data", "secret.txt", "--hidden-pass", OTHER)

big = bytes(rng.randrange(256) for _ in range(9000))
(HERE / "big.bin").write_bytes(big)
run("embed", "covers/cover.png", "extraroom.png", "--data", "big.bin", "--pass", PASS, "--extra-room")

(HERE / "shares").mkdir()
run("split", "--secret", "secret.txt", "--k", "2", "--pass", PASS, "--out-dir", "shares",
    "covers/cover.png", "covers/cover.bmp", "covers/cover.wav")

for style in ("prose", "syslog", "postgres", "nginx", "env"):
    run("text-embed", "--data", "secret.txt", "--pass", PASS, "--style", style, "--out", f"text-{style}.txt")
print("done")
