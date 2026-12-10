#!/usr/bin/env python3
"""Meshy Image to 3D API(v2)로 참조 그림 한 장 → GLB — 0234 → 0350.

    python3 tools/art/meshy_image3d.py <그림.png> <나올.glb> [--model meshy-t2.5] [--polys 3000] [--texture meshy-n1]

받는 것: GLB + 앞·오른쪽·뒤·왼쪽 미리보기(`<나올>_front.png` …, 평가용 — 레포에 넣지 않아도 된다). 쓴 크레딧과 작업 번호를 찍는다
(사장 2026-11-17: Meshy API는 불러도 된다, 크레딧만 알린다).

모델의 갈래(0350 — v2의 Models 문서):
- **저폴리 전용(Smart Topology)** `meshy-t2.5`(모양이 그림에 더 가깝다) · `meshy-t2`(빠르고 부위가 따로 떨어진다): `--polys`가 **받는
  삼각형 수 그대로**(t2.5 100~30,000 · t2 100~15,000). 텍스처까지 15 크레딧. 게임의 예산(1~2천 정점)에 맞는 수를 바로 준다 —
  3만으로 받아 Blender로 줄이면 얇은 부위(지게 · 뿔)가 몸을 먹었다(0348).
- **보통 모델** `meshy-6` · `meshy-7.1` · `meshy-7.5`: 촘촘한 메시를 `--polys`로 리메시해 받는다. 텍스처까지 30 크레딧.
텍스처 `--texture`: `meshy-n1`(참조 그림에서 깨끗한 바탕색만 — 이음매가 적다, 저폴리 · 스타일 에셋용) · `meshy-7`(PBR · 글 프롬프트) ·
`meshy-6-lite`. v2는 텍스처 모델을 꼭 적어야 한다. 금속 · 노멀 맵은 버리니 PBR은 끈다.
"""
import sys

sys.path.insert(0, __file__.rsplit("/", 1)[0])
import meshy_api as M  # noqa: E402

# 저폴리 전용 모델: 리메시 인자를 받지 않는다(무시한다) — 삼각형만 만든다.
SMART = ("meshy-t2.5", "meshy-t2", "meshy-smart-topology-latest")


def main(argv):
    argv, o = M.opts(argv, {"--model": "meshy-t2.5", "--polys": "3000", "--texture": "meshy-n1"})
    if len(argv) != 2:
        sys.exit(__doc__)
    image, out = argv
    body = {
        "image_url": M.data_uri(image),
        "ai_model": o["--model"],
        "should_texture": True,
        "texture_model": o["--texture"],
        "enable_pbr": False,
        "target_polycount": int(o["--polys"]),
        "target_formats": ["glb"],
        "multi_view_thumbnails": True,
    }
    if o["--model"] not in SMART:
        # 보통 모델은 리메시해서 받는다(원본이 크면 변환이 오래 걸린다). 그림은 손대지 않고 쓴다.
        body.update({"should_remesh": True, "topology": "triangle", "image_enhancement": False})
    t = M.run("image-to-3d", body)
    res = t["output"]
    M.fetch(res["model_urls"]["glb"], out)
    stem = out[: -len(".glb")] if out.endswith(".glb") else out
    for side, url in (res.get("thumbnail_urls") or {}).items():
        M.fetch(url, "{}_{}.png".format(stem, side))
    print(out, o["--model"], o["--texture"], "faces", res.get("target_polycount", o["--polys"]), "credits", t.get("consumed_credits"), "task", t["id"])


if __name__ == "__main__":
    main(sys.argv[1:])
