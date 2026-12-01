#!/usr/bin/env python3
"""두 스크린숏의 화소 차(0292 — 멈춘 월드의 다시 쓴 그림 ↔ 새로 그린 그림, 고친 앞 ↔ 뒤).

    python3 tools/test/imgdiff.py a.png b.png [diff.png]

다른 화소의 수와 몫, 가장 큰 차(0..255), 다른 화소를 다 덮는 상자를 찍는다. 세 번째 이름을 주면 다른 화소를 빨갛게 칠한
그림을 남긴다(창의 움직이는 것 — 인형의 흔들림 · 반짝임 — 이 어디인지 본다). PIL · numpy가 있어야 한다.
"""
import sys

import numpy as np
from PIL import Image


def main():
    if len(sys.argv) < 3:
        print(__doc__)
        sys.exit(2)
    a = np.asarray(Image.open(sys.argv[1]).convert("RGB")).astype(np.int16)
    b = np.asarray(Image.open(sys.argv[2]).convert("RGB")).astype(np.int16)
    if a.shape != b.shape:
        print(f"크기가 다르다: {a.shape} vs {b.shape}")
        sys.exit(1)
    d = np.abs(a - b).max(axis=2)
    diff = d > 0
    n = int(diff.sum())
    total = d.size
    print(f"다른 화소 {n} / {total} ({100.0 * n / total:.3f}%), 가장 큰 차 {int(d.max())}, 평균 차 {float(d.mean()):.4f}")
    if n:
        ys, xs = np.nonzero(diff)
        print(f"다른 곳을 덮는 상자: x {xs.min()}..{xs.max()}, y {ys.min()}..{ys.max()}")
    if len(sys.argv) > 3:
        out = (a * 0.35).astype(np.uint8)
        out[diff] = [255, 0, 0]
        Image.fromarray(out).save(sys.argv[3])


if __name__ == "__main__":
    main()
