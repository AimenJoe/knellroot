#!/usr/bin/env python3
"""Meshy Rigging API(v2)로 Image to 3D 결과(작업 번호)에 뼈 붙이기 — 0247.

    python3 tools/art/meshy_rigging.py <image-to-3d 작업 번호 | 몸.glb> <나올.glb> [--template mixamo] [--height 1.0] [--fingers] [--type biped|quadruped]

0283: 작업 번호 대신 GLB 파일을 주면 data URI(`model_url`)로 올린다 — Meshy는 작업 결과를 며칠 뒤 지운다(`expires_at`), 그 뒤에는
레포의 원본 GLB(`sources/meshy/raccoon_v3.glb`)로 다시 리깅한다. 작업 번호는 동작 받기(`meshy_animation.py`)의 `rig_task_id`.

받는 것: 뼈 붙은 GLB + 걷기·달리기 기본 동작 GLB(`<나올>_walking.glb`·`_running.glb`). 쓴 크레딧과 작업 번호를 찍는다
(사장 2026-11-17: Meshy API는 불러도 된다, 크레딧만 알린다). 키는 코드에 두지 않는다 — 세션 프록시가 넣는다(밖에서는 `MESHY_API_KEY`).
`--type quadruped`(0350 — v2): 네발짐승의 뼈대. 뼈 이름 틀 · 손가락은 받지 않는다(같이 보내면 400). 입힐 수 있는 동작은
라이브러리의 `rig_type`이 `quadruped`인 것뿐이다(`meshy_animation.py library --rig quadruped`). 몸은 +Z를 보고 있어야 한다.
뼈 이름은 `--template`(기본 mixamo — 지금 방랑자의 동작 49개가 `mixamorig:*` 이름이라 이름으로 옮겨 쓸 수 있게).
"""
import sys

sys.path.insert(0, __file__.rsplit("/", 1)[0])
import meshy_api as M  # noqa: E402


def main(argv):
    fingers = "--fingers" in argv
    argv = [a for a in argv if a != "--fingers"]
    argv, o = M.opts(argv, {"--template": "mixamo", "--height": "1.0", "--type": "biped"})
    if len(argv) != 2:
        sys.exit(__doc__)
    task, out = argv
    body = {"input_task_id": task}
    if task.endswith(".glb"):
        body = {"model_url": M.data_uri(task, "model/gltf-binary")}
    body.update({"height_meters": float(o["--height"]), "animation_type": o["--type"]})
    if o["--type"] == "biped":
        body.update({"skeleton_template": o["--template"], "include_fingers": fingers})
    t = M.run("rigging", body)
    r = t["output"]
    M.fetch(r["rigged_character_glb_url"], out)
    stem = out[: -len(".glb")] if out.endswith(".glb") else out
    for name in ("walking", "running"):
        url = (r.get("basic_animations") or {}).get(name + "_glb_url")
        if url:
            M.fetch(url, "{}_{}.glb".format(stem, name))
    print(out, o["--type"], o["--template"], "credits", t.get("consumed_credits"), "task", t["id"])


if __name__ == "__main__":
    main(sys.argv[1:])
