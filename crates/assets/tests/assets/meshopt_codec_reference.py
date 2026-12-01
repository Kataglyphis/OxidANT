#!/usr/bin/env python3
"""Write meshopt_codec_reference.json: meshoptimizer's own streams over fixed inputs, with what its decoder returns.

Usage: python3 meshopt_codec_reference.py <meshoptimizer-1.3.tar.gz> > meshopt_codec_reference.json

The tarball must be meshoptimizer's v1.3 source release (its SHA-256 is checked). The script builds its codecs twice
with the host's `c++`, scalar (`MESHOPTIMIZER_NO_SIMD`) and with SIMD, both with `-ffp-contract=off` so the COLOR
filter's float math is not fused, encodes every case, and keeps a case only when both builds decode its stream alike
and filter it within a unit (SIMD's reciprocal is an estimate); the scalar build's bytes are written. It also fails when the streams leave a code path of the decoder unexercised.
"""

import ctypes
import hashlib
import json
import math
import subprocess
import sys
import tarfile
import tempfile
from pathlib import Path

SHA256 = "d50a0b5e1323ba4379cdb32f89436c20652b7393445f8e18c88ae64445b67b77"
SOURCES = ["indexcodec.cpp", "vertexcodec.cpp", "vertexfilter.cpp", "quantization.cpp"]
SIZE = ctypes.c_size_t


def build(source: Path, out: Path, scalar: bool) -> ctypes.CDLL:
    flags = ["-DMESHOPTIMIZER_NO_SIMD"] if scalar else []
    files = [str(source / "src" / name) for name in SOURCES]
    subprocess.run(["c++", "-O2", "-shared", "-fPIC", "-ffp-contract=off", *flags, *files, "-o", str(out)],
                   check=True)
    lib = ctypes.CDLL(str(out))
    for name in ["meshopt_encodeIndexBuffer", "meshopt_encodeIndexSequence", "meshopt_encodeVertexBufferLevel",
                 "meshopt_encodeIndexBufferBound", "meshopt_encodeIndexSequenceBound",
                 "meshopt_encodeVertexBufferBound"]:
        getattr(lib, name).restype = SIZE
    return lib


class Random:
    """A fixed xorshift, so the inputs never depend on Python's generator."""

    def __init__(self, seed: int):
        self.state = seed

    def next(self) -> int:
        x = self.state
        x ^= (x << 13) & 0xFFFFFFFF
        x ^= x >> 17
        x ^= (x << 5) & 0xFFFFFFFF
        self.state = x
        return x


def grid_triangles(side: int, rng: Random) -> list[int]:
    """Lone triangles, a grid's in row order, then a shuffled tail: codeaux, cached and explicit index codes."""
    tris = [[3 * i, 3 * i + 1, 3 * i + 2] for i in range(20)]
    for y in range(side - 1):
        for x in range(side - 1):
            a = 60 + y * side + x
            tris += [[a, a + 1, a + side], [a + side, a + 1, a + side + 1]]
    tail = tris[len(tris) * 3 // 4:]
    for i in range(len(tail) - 1, 0, -1):
        j = rng.next() % (i + 1)
        tail[i], tail[j] = tail[j], tail[i]
    return [index for tri in tris[:len(tris) * 3 // 4] + tail for index in tri]


def sequence(rng: Random, count: int) -> list[int]:
    """Runs of nearby indices with jumps between them: both baselines and every varint length."""
    out, base = [], 0
    for i in range(count):
        if i % 37 == 0:
            base = rng.next() % (1 << 16)
        out.append((base + i % 37 + rng.next() % 3) % (1 << 16))
    return out


def as_bytes(values: list[int], size: int) -> bytes:
    return b"".join(value.to_bytes(size, "little") for value in values)


def floats(values: list[float]) -> bytes:
    return b"".join(ctypes.c_float(value) for value in values)


def smooth_vertices(count: int, rng: Random) -> bytes:
    """24 bytes: a curve as f32, UVs as u16, top bits flipped one at a time, then bytes; groups of zero deltas too."""
    out = bytearray()
    for i in range(count):
        t = i / 17.0
        out += floats([math.sin(t) * 3.0, math.cos(t * 0.7) * 2.0, t * 0.05])
        out += as_bytes([(i * 97 + rng.next() % 5) % 65536, (i * 31) % 65536], 2)
        gray = i ^ (i >> 1)
        out += sum(((gray >> bit) & 1) << (8 * bit + 7) for bit in range(4)).to_bytes(4, "little")
        out += bytes([i % 7, (i // 40) % 256, (i // 3) % 256, 0])
    return bytes(out)


def noisy_vertices(count: int, stride: int, rng: Random) -> bytes:
    """Mostly noise, every fourth word zero: literal and all-zero byte columns."""
    out = bytearray()
    for i in range(count):
        for k in range(stride // 4):
            word = 0 if k % 4 == 3 else rng.next()
            if k % 4 == 2:
                word = (i * 3) & 0xFF
            out += word.to_bytes(4, "little")
    return bytes(out)


def ramp_bytes(count: int, stride: int) -> bytes:
    return bytes((i * (k + 1) // 3 + k * 11) % 256 for i in range(count) for k in range(stride))


def colors(count: int, rng: Random) -> list[float]:
    out = []
    for i in range(count):
        t = i / 23.0
        out += [0.5 + 0.5 * math.sin(t), 0.5 + 0.5 * math.cos(t * 1.3), (rng.next() % 1000) / 999.0,
                0.25 + 0.75 * ((i * 7) % 13) / 12.0]
    return out


def encode_vertices(lib, data: bytes, count: int, stride: int, level: int, version: int) -> bytes:
    bound = lib.meshopt_encodeVertexBufferBound(SIZE(count), SIZE(stride))
    out = ctypes.create_string_buffer(bound)
    size = lib.meshopt_encodeVertexBufferLevel(out, SIZE(bound), data, SIZE(count), SIZE(stride), level, version)
    assert size > 0
    return out.raw[:size]


def decode(lib, mode: str, stream: bytes, count: int, stride: int, filter_name: str) -> bytes:
    out = ctypes.create_string_buffer(count * stride)
    function = {"ATTRIBUTES": lib.meshopt_decodeVertexBuffer, "TRIANGLES": lib.meshopt_decodeIndexBuffer,
                "INDICES": lib.meshopt_decodeIndexSequence}[mode]
    assert function(out, SIZE(count), SIZE(stride), stream, SIZE(len(stream))) == 0
    if filter_name == "COLOR":
        lib.meshopt_decodeFilterColor(out, SIZE(count), SIZE(stride))
    return out.raw


def encode_indices(lib, kind: str, indices: list[int], version: int) -> bytes:
    lib.meshopt_encodeIndexVersion(version)
    encode = getattr(lib, f"meshopt_encodeIndex{kind}")
    bound = getattr(lib, f"meshopt_encodeIndex{kind}Bound")(SIZE(len(indices)), SIZE(max(indices) + 1))
    out = ctypes.create_string_buffer(bound)
    size = encode(out, SIZE(bound), (ctypes.c_uint * len(indices))(*indices), SIZE(len(indices)))
    assert size > 0
    return out.raw[:size]


def color_stream(lib, count: int, stride: int, bits: int, rng: Random) -> bytes:
    values = colors(count, rng)
    filtered = ctypes.create_string_buffer(count * stride)
    lib.meshopt_encodeFilterColor(filtered, SIZE(count), SIZE(stride), bits, (ctypes.c_float * len(values))(*values))
    return encode_vertices(lib, filtered.raw, count, stride, 3, 1)


def cases(lib) -> list[tuple]:
    rng = Random(0x6D657368)
    out = []
    for version in [1, 0]:
        indices = grid_triangles(24, rng)
        out.append((f"triangles, index codec version {version}, 4-byte", "TRIANGLES", len(indices), 4, "NONE",
                    encode_indices(lib, "Buffer", indices, version)))
    for version, size in [(1, 2), (1, 4), (0, 4)]:
        indices = sequence(rng, 250)
        out.append((f"index sequence, version {version}, {size}-byte", "INDICES", len(indices), size, "NONE",
                    encode_indices(lib, "Sequence", indices, version)))
    both, latest = [(0, 2), (1, 1), (1, 3)], [(0, 2), (1, 3)]
    attributes = [(300, 24, smooth_vertices(300, rng), both), (260, 4, ramp_bytes(260, 4), latest),
                  (33, 256, noisy_vertices(33, 256, rng), latest), (520, 8, ramp_bytes(520, 8), [(1, 3)])]
    for count, stride, data, encodings in attributes:
        for version, level in encodings:
            out.append((f"attributes, vertex codec version {version} at level {level}, {count} of {stride} bytes",
                        "ATTRIBUTES", count, stride, "NONE", encode_vertices(lib, data, count, stride, level, version)))
    for count, stride, bits in [(300, 4, 8), (300, 4, 6), (300, 8, 12), (300, 8, 16)]:
        out.append((f"COLOR filter, {bits}-bit, vertex codec version 1, {count} of {stride} bytes", "ATTRIBUTES",
                    count, stride, "COLOR", color_stream(lib, count, stride, bits, rng)))
    return out


def first_block_modes(stream: bytes, stride: int) -> tuple[set[int], set[int]]:
    """A version 1 stream's control modes in its first block and its channel modes."""
    controls = {(byte >> shift) & 3 for byte in stream[1:1 + stride // 4] for shift in (0, 2, 4, 6)}
    channels = {byte & 15 for byte in stream[len(stream) - stride // 4:]}
    return controls, channels


def units_apart(a: bytes, b: bytes, stride: int) -> int:
    """The largest difference between two arrays' components: the SIMD filters round through a reciprocal estimate."""
    size = 2 if stride == 8 else 1
    values = [[int.from_bytes(x[i:i + size], "little") for i in range(0, len(x), size)] for x in (a, b)]
    return max((abs(p - q) for p, q in zip(*values)), default=0)


def triangle_code(code: int) -> str:
    """Which part of the triangle decoder a code takes: the FIFOs, the codeaux table or an explicit index."""
    if code >= 0xF0:
        return "explicit" if code >= 0xFE else "aux"
    return "explicit" if code & 15 == 15 else "fifo"


def check_coverage(written: list[dict]) -> None:
    headers, controls, channels, codes = set(), set(), set(), set()
    for case in written:
        stream = bytes.fromhex(case["stream"])
        headers.add(stream[0])
        if stream[0] == 0xA1:
            control, channel = first_block_modes(stream, case["byteStride"])
            controls |= control
            channels |= channel
        if case["mode"] == "TRIANGLES":
            codes |= {triangle_code(code) for code in stream[1:1 + case["count"] // 3]}
    missing = ({0xA0, 0xA1, 0xE0, 0xE1, 0xD0, 0xD1} - headers, {0, 1, 2, 3} - controls, {0, 1, 2} - channels,
               {"fifo", "explicit", "aux"} - codes)
    assert not any(missing), f"unexercised: headers, control modes, channel modes, triangle codes {missing}"


def main() -> None:
    tarball = Path(sys.argv[1])
    assert hashlib.sha256(tarball.read_bytes()).hexdigest() == SHA256, "not meshoptimizer-1.3.tar.gz"
    with tempfile.TemporaryDirectory() as work:
        work = Path(work)
        with tarfile.open(tarball) as archive:
            archive.extractall(work, filter="data")
        source = work / "meshoptimizer-1.3"
        scalar, simd = build(source, work / "scalar.so", True), build(source, work / "simd.so", False)
        written = []
        for name, mode, count, stride, filter_name, stream in cases(scalar):
            decoded = decode(scalar, mode, stream, count, stride, filter_name)
            assert decode(scalar, mode, stream, count, stride, "NONE") == decode(simd, mode, stream, count, stride,
                                                                                  "NONE"), f"{name}: SIMD disagrees"
            assert units_apart(decoded, decode(simd, mode, stream, count, stride, filter_name), stride) <= 1, name
            case = {"name": name, "mode": mode, "count": count, "byteStride": stride}
            if filter_name != "NONE":
                case["filter"] = filter_name
            written.append({**case, "stream": stream.hex(), "decoded": decoded.hex()})
    check_coverage(written)
    lines = [(f'  "source": "meshoptimizer 1.3 (meshoptimizer-1.3.tar.gz, SHA-256 {SHA256}): each stream from its '
              'encoder, each decoded from its scalar decoder, which its SIMD decoder matches; written by '
              'meshopt_codec_reference.py",'), '  "cases": [']
    for i, case in enumerate(written):
        head = json.dumps({k: v for k, v in case.items() if k not in ("stream", "decoded")})[:-1]
        end = "," if i + 1 < len(written) else ""
        lines += [f"    {head},", f'     "stream": "{case["stream"]}",', f'     "decoded": "{case["decoded"]}"}}{end}']
    print("{\n" + "\n".join(lines) + "\n  ]\n}")


if __name__ == "__main__":
    main()
