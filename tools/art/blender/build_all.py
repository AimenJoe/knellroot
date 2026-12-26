"""Knellroot 초안 3D 모델 전부 → assets/models/<이름>.glb + docs/art/previews/<이름>*.png, 끝에 check_glb 검사.

    blender --background --python tools/art/blender/build_all.py
    blender --background --python tools/art/blender/build_all.py -- <모델 폴더> <미리보기 폴더>   # 다른 곳에(검사용)

같은 입력이면 같은 결과(텍스처 잡음도 고정 시드). 고칠 때는 모델 스크립트를 고치고 이것을 다시 돌린다 — .glb·PNG는 손으로 고치지 않는다.
"""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import bellkeeper  # noqa: E402
import borer  # noqa: E402
import charms  # noqa: E402
import check_glb  # noqa: E402
import common as C  # noqa: E402
import dust_husk  # noqa: E402
import eel  # noqa: E402
import empty_seat  # noqa: E402
import gatekeeper  # noqa: E402
import grasp  # noqa: E402
import hanger  # noqa: E402
import hermit  # noqa: E402
import holdfast  # noqa: E402
import holdfast_knot  # noqa: E402
import hushed_stag  # noqa: E402
import knot  # noqa: E402
import lampbearer  # noqa: E402
import mesh_props  # noqa: E402
import mossgrazer  # noqa: E402
import mossward  # noqa: E402
import moth  # noqa: E402
import packbearer  # noqa: E402
import pod  # noqa: E402
import props  # noqa: E402
import repeater  # noqa: E402
import res_cloth  # noqa: E402
import res_hearth  # noqa: E402
import res_water  # noqa: E402
import root_husk  # noqa: E402
import root_weevil  # noqa: E402
import ropeholder  # noqa: E402
import sap_beetle  # noqa: E402
import seedball  # noqa: E402
import seedroller  # noqa: E402
import shellback  # noqa: E402
import shrouded  # noqa: E402
import snail  # noqa: E402
import sporecap  # noqa: E402
import taproot  # noqa: E402
import thorn_beast  # noqa: E402
import thread_spider  # noqa: E402
import tremor  # noqa: E402
import wanderer  # noqa: E402
import water_bearer  # noqa: E402
import wellkeeper  # noqa: E402
import winchkeeper  # noqa: E402


def main():
    models, previews = C.out_dirs()
    paths = []
    for mod in (wanderer, root_husk, thorn_beast, gatekeeper, shellback, pod, bellkeeper, res_hearth, res_water, res_cloth,
                mossgrazer, repeater, packbearer, mossward, winchkeeper, hushed_stag, sporecap, lampbearer, shrouded, hermit, seedroller, seedball,
                eel, ropeholder, snail, tremor, hanger, grasp, borer, knot, empty_seat, moth, thread_spider,
                dust_husk, root_weevil, water_bearer, wellkeeper, sap_beetle, holdfast, holdfast_knot, taproot):
        paths.append(mod.build(models, previews))
    paths += props.build(models, previews)
    paths += mesh_props.build(models, previews)
    paths.append(charms.build(models, previews))
    print("\n[knellroot] check_glb")
    bad = check_glb.main(paths)
    if bad:
        raise SystemExit("check_glb: 문제 있음(위 '!!' 줄)")
    print("[knellroot] build_all 끝")


main()
