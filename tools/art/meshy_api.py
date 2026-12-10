"""Meshy API v2의 공용 조각 — 0350.

v2(2026-12)는 작업마다 꼴이 같다: 만들기 `POST /openapi/v2/<끝점>` → 작업 객체(`id`), 읽기는 어느 작업이든
`GET /openapi/v2/tasks/{id}`, 결과는 `output` 안에, 실패는 `task_error`. v1은 2027-03-15에 꺼진다(새 기능은 2027-01-15까지).
키는 코드에 두지 않는다 — 세션 프록시가 넣는다(밖에서는 `MESHY_API_KEY`).

    python3 tools/art/meshy_api.py balance      # 남은 크레딧(0 크레딧)
"""
import base64
import json
import os
import sys
import time
import urllib.error
import urllib.request

API = "https://api.meshy.ai/openapi/v2"
DONE = ("SUCCEEDED", "FAILED", "CANCELED")


def call(path, body=None):
    """`path`(끝점 또는 전체 주소)를 부른다 → (JSON, 다음 읽기까지 기다릴 초)."""
    url = path if path.startswith("http") else API + "/" + path.lstrip("/")
    key = os.environ.get("MESHY_API_KEY", "proxy")
    data = json.dumps(body).encode() if body is not None else None
    req = urllib.request.Request(url, data=data, headers={"Content-Type": "application/json", "Authorization": "Bearer " + key})
    try:
        with urllib.request.urlopen(req, timeout=300) as r:
            wait = r.headers.get("Retry-After")
            return json.load(r), float(wait) if wait else 5.0
    except urllib.error.HTTPError as e:
        # v2의 오류는 `{type, code, message}` — 무엇을 고칠지는 `message`가 말한다(모르는 인자는 400 `parameter_unknown`).
        sys.exit("Meshy {} {}: {}".format(e.code, url, e.read().decode(errors="replace")[:800]))


def run(endpoint, body):
    """작업을 만들고 끝날 때까지 기다린다 → 끝난 작업 객체(성공만 — 실패면 까닭을 찍고 끝낸다)."""
    t, wait = call(endpoint, body)
    tid = t["id"]
    print("task", tid, flush=True)
    while t["status"] not in DONE:
        # 읽기도 초당 한도에 든다 — 서버가 말한 만큼 기다린다.
        time.sleep(max(2.0, min(wait, 30.0)))
        t, wait = call("tasks/" + tid)
    if t["status"] != "SUCCEEDED":
        sys.exit("실패({}): {}".format(t["status"], json.dumps(t.get("task_error"))[:800]))
    return t


def fetch(url, path):
    """서명된 주소(`expires_at`에 죽는다 — 받자마자 내려받는다)를 파일로."""
    with urllib.request.urlopen(url, timeout=600) as r, open(path, "wb") as f:
        f.write(r.read())


def data_uri(path, mime="image/png"):
    with open(path, "rb") as f:
        return "data:{};base64,{}".format(mime, base64.b64encode(f.read()).decode())


def balance():
    """남은 크레딧(달마다 지워지는 것 · 남는 것) — 부르는 값은 0."""
    return call("balance")[0]


def opts(argv, defaults):
    """`--이름 값` 꼴을 걷어 낸다 → (남은 인자, 값 표)."""
    out = dict(defaults)
    for k in list(out):
        if k in argv:
            i = argv.index(k)
            out[k] = argv[i + 1]
            argv = argv[:i] + argv[i + 2:]
    return argv, out


if __name__ == "__main__":
    if sys.argv[1:] != ["balance"]:
        sys.exit(__doc__)
    b = balance()
    reset = b.get("monthly_resets_at")
    when = time.strftime("%Y-%m-%d", time.gmtime(reset / 1000)) if reset else "-"
    print("balance {} (monthly {} until {}, permanent {})".format(b["balance"], b["monthly_credits"], when, b["permanent_credits"]))
