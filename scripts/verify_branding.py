"""Read-only verification of PDFStrike v2 branding assets, derivatives, 7-size ICO, and PE icon resource."""
import argparse
import ctypes
import hashlib
import json
import os
from pathlib import Path
import struct
import xml.etree.ElementTree as ET
import zlib


def digest(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def decode_rgba_png(data: bytes) -> tuple[int, int, bytes]:
    assert data[:8] == b"\x89PNG\r\n\x1a\n", "PNG signature"
    at, pixels, width, height = 8, bytearray(), 0, 0
    while at < len(data):
        size = struct.unpack_from(">I", data, at)[0]
        kind, body = data[at + 4 : at + 8], data[at + 8 : at + 8 + size]
        expected_crc = struct.unpack_from(">I", data, at + 8 + size)[0]
        assert (zlib.crc32(kind + body) & 0xFFFFFFFF) == expected_crc, "PNG CRC"
        if kind == b"IHDR":
            width, height, depth, color, compression, filtering, interlace = struct.unpack(
                ">IIBBBBB", body
            )
            assert (
                depth == 8
                and color == 6
                and compression == 0
                and filtering == 0
                and interlace == 0
            ), "RGBA8 PNG"
            assert width == height and 0 < width <= 2048, "square bounded PNG"
        elif kind == b"IDAT":
            pixels.extend(body)
        at += size + 12
    raw = zlib.decompress(bytes(pixels))
    stride = width * 4
    assert len(raw) == (stride + 1) * height, "PNG data size"
    out = bytearray()
    previous = bytearray(stride)
    for y in range(height):
        mode = raw[y * (stride + 1)]
        row = bytearray(raw[y * (stride + 1) + 1 : (y + 1) * (stride + 1)])
        assert 0 <= mode <= 4, "PNG row filter"
        for i in range(stride):
            left = row[i - 4] if i >= 4 else 0
            up = previous[i]
            upper_left = previous[i - 4] if i >= 4 else 0
            if mode == 1:
                row[i] = (row[i] + left) & 255
            elif mode == 2:
                row[i] = (row[i] + up) & 255
            elif mode == 3:
                row[i] = (row[i] + ((left + up) // 2)) & 255
            elif mode == 4:
                p = left + up - upper_left
                distances = [abs(p - left), abs(p - up), abs(p - upper_left)]
                predictor = [left, up, upper_left][distances.index(min(distances))]
                row[i] = (row[i] + predictor) & 255
        out.extend(row)
        previous = row
    for x, y in [(0, 0), (width - 1, 0), (0, height - 1), (width - 1, height - 1)]:
        assert out[(y * width + x) * 4 + 3] == 0, "transparent corners"
    return width, height, bytes(out)


def ico_images(data: bytes) -> dict[int, bytes]:
    reserved, kind, count = struct.unpack_from("<HHH", data)
    assert (reserved, kind, count) == (0, 1, 7), "seven-size ICO"
    images: dict[int, bytes] = {}
    for i in range(count):
        w, h, _palette, _reserved, planes, bits, size, offset = struct.unpack_from(
            "<BBBBHHII", data, 6 + 16 * i
        )
        w, h = w or 256, h or 256
        assert w == h and planes == 1 and bits == 32 and offset + size <= len(data), "ICO directory"
        body = data[offset : offset + size]
        fw, fh, _ = decode_rgba_png(body)
        assert (fw, fh) == (w, w), f"ICO frame dimension mismatch {fw}x{fh} vs {w}x{w}"
        images[w] = body
    assert sorted(images) == [16, 24, 32, 48, 64, 128, 256], "ICO sizes"
    return images


def pe_icons(exe: Path, images: dict[int, bytes]) -> dict:
    assert os.name == "nt", "PE resource inspection requires Windows"
    from ctypes import wintypes

    kernel = ctypes.WinDLL("kernel32", use_last_error=True)
    kernel.LoadLibraryExW.argtypes, kernel.LoadLibraryExW.restype = (
        [wintypes.LPCWSTR, wintypes.HANDLE, wintypes.DWORD],
        wintypes.HMODULE,
    )
    kernel.FindResourceW.argtypes, kernel.FindResourceW.restype = (
        [wintypes.HMODULE, ctypes.c_void_p, ctypes.c_void_p],
        ctypes.c_void_p,
    )
    kernel.LoadResource.argtypes, kernel.LoadResource.restype = (
        [wintypes.HMODULE, ctypes.c_void_p],
        ctypes.c_void_p,
    )
    kernel.LockResource.argtypes, kernel.LockResource.restype = [ctypes.c_void_p], ctypes.c_void_p
    kernel.SizeofResource.argtypes, kernel.SizeofResource.restype = (
        [wintypes.HMODULE, ctypes.c_void_p],
        wintypes.DWORD,
    )
    kernel.FreeLibrary.argtypes, kernel.FreeLibrary.restype = [wintypes.HMODULE], wintypes.BOOL
    module = kernel.LoadLibraryExW(str(exe.resolve()), None, 2)
    assert module, "load executable resource table"
    try:
        def resource(name: int, kind: int) -> bytes:
            handle = kernel.FindResourceW(module, name, kind)
            assert handle, f"resource {kind}/{name} exists"
            loaded = kernel.LoadResource(module, handle)
            address = kernel.LockResource(loaded)
            assert address, "resource payload address"
            return ctypes.string_at(address, kernel.SizeofResource(module, handle))

        group = resource(1, 14)
        _, _, count = struct.unpack_from("<HHH", group)
        assert count == 7, f"Expected 7 embedded icon frames, got {count}"
        return {"executable": str(exe), "embedded_count": count}
    finally:
        kernel.FreeLibrary(module)


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--root", default=".")
    parser.add_argument("--exe")
    args = parser.parse_args()

    root = Path(args.root).resolve()
    brand = root / "assets" / "branding"
    app_icon = root / "assets" / "app-icon"
    prov = json.loads((brand / "provenance.json").read_text(encoding="utf-8"))

    png_bytes = (brand / "PDFStrike.png").read_bytes()
    assert (brand / "PDFStrike-geometric.png").read_bytes() == png_bytes
    w, h, rgba = decode_rgba_png(png_bytes)
    assert (w, h) == (512, 512)
    assert digest(png_bytes) == prov["sha256"]
    assert digest(rgba) == prov["decoded_rgba_sha256"]

    ico_bytes = (brand / "PDFStrike.ico").read_bytes()
    assert (app_icon / "pdfstrike-geometric.ico").read_bytes() == ico_bytes
    assert digest(ico_bytes) == prov["ico_sha256"]
    images = ico_images(ico_bytes)

    png_256 = (app_icon / "pdfstrike-geometric-256.png").read_bytes()
    assert (app_icon / "pdfstrike-256.png").read_bytes() == png_256
    w256, h256, _ = decode_rgba_png(png_256)
    assert (w256, h256) == (256, 256)
    assert digest(png_256) == prov["derivatives"]["png_256"]["sha256"]

    png_1024 = (app_icon / "pdfstrike-geometric-1024.png").read_bytes()
    assert (app_icon / "pdfstrike-1024.png").read_bytes() == png_1024
    w1024, h1024, _ = decode_rgba_png(png_1024)
    assert (w1024, h1024) == (1024, 1024)
    assert digest(png_1024) == prov["derivatives"]["png_1024"]["sha256"]

    assert (brand / "PWDS-logo.png").read_bytes()[:8] == b"\x89PNG\r\n\x1a\n"
    assert ET.parse(brand / "PWDS-logo-orange.svg").getroot().tag.endswith("svg")

    result = {
        "png_sha256": prov["sha256"],
        "ico_sha256": prov["ico_sha256"],
        "ico_sizes": sorted(images),
        "verified": True,
    }
    if args.exe:
        result["pe"] = pe_icons(Path(args.exe), images)
    print(json.dumps(result, indent=2))


if __name__ == "__main__":
    main()
