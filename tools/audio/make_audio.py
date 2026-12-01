"""음악 · 환경음 파일 만들기(docs/decisions/0296 — 첫 게임 nail `tools/audio/make_audio.py`의 꼴). 이 파일의 표가 원본이고,
산출물(`assets/music/<이름>.ogg` — 네이티브 바이너리에, `<이름>.mp3` — 웹이 따로 받는다)을 커밋한다. 받은 원본은 커밋하지 않는다
(`assets/vendor/audio/` — gitignore).

  python3 tools/audio/make_audio.py check              출처 페이지를 다시 열어 라이선스 칸이 CC0 하나뿐인지 · 받는 주소가 그 페이지에 있는지
  python3 tools/audio/make_audio.py fetch [폴더]        원본을 받는다(기본 assets/vendor/audio — 있는 것은 건너뛴다)
  python3 tools/audio/make_audio.py build [폴더] [이름…]  변환(이름을 주면 그 줄만) — 줄마다 길이 · 크기 · LUFS · 300Hz 위의 몫을 찍는다
  python3 tools/audio/make_audio.py report             산출물 크기를 예산(0295 5.4절)과 견준다

ffmpeg(libvorbis · libmp3lame)와 numpy가 있어야 한다. 7z 묶음(마른 잎)은 `py7zr`(pip) 또는 `7z`.

- 형식(0295 5.3절, KB `reference/macroquad/audio.md`): 44.1kHz(엔진은 다른 표본율을 가까운 점으로 다시 재서 거칠다). 네이티브는 ogg만
  풀고 통째로 f32 스테레오로 쥔다(1분 ≈ 21MB) — 그래서 고리는 짧게. 웹은 mp3(Safari의 ogg는 판마다 다르다).
- 크기는 **LUFS**(BS.1770 — ffmpeg `ebur128`의 통합 값)로 맞춘다. 0295는 첫 게임의 값(곡 −19dB RMS · 환경음 −24dB RMS)을 적었지만, 고른
  소리들의 대역이 크게 달라(300Hz 위의 몫 0.04 ~ 1.0) RMS로 맞추면 귀에는 어긋난다 — 같은 −19dB RMS에서 문지기 2단계 곡(낮은 대역이
  많다)이 1단계 곡보다 1.6 LU 작았고, 숲 환경음(귀뚜라미 · 새)이 성소보다 4 LU 컸다(0296). −15 LUFS는 고른 스테레오 곡의 −19dB RMS 언저리다.
- 곡: 스테레오 · **−15 LUFS** + 미리 보는 리미터(봉우리 −1dBFS) · 앞뒤 5ms. 고리가 아닌 곡은 끝의 빈 곳을 자른다.
- 짧은 곡(스팅): 앞뒤 빈 곳을 자르고 같은 −15 LUFS + 리미터, 끝을 줄인다.
- 환경음: 모노 · 겹을 섞은 뒤 **−26 LUFS**(드문 봉우리는 누르지 않고 봉우리 −1dBFS에서 멈춘다 — 물방울이 뭉개지지 않게, 그래서 못 미치는
  고리도 있다).
  바탕(`bed`)은 긴 녹음의 한 구간 또는 고리 파일 전체를 **끝 → 처음 교차**(같은 힘)로 이어 고리로 만들고, 짧은 조각(`at`)은 그 위에 흩는다
  (자리 · 크기는 표 — 같은 간격으로 두지 않는다). 겹끼리의 크기는 K 가중(귀의 감도 — BS.1770의 거르개) 수준으로 맞춘 뒤 표의 dB.
- **300Hz 위의 몫이 0.12 아래면 경고**(폰 · 핸드헬드 스피커에서 거의 안 들린다 — 0295).
- 표를 고치면 그 줄을 다시 만들고 `src/music.rs`의 `Track::file` · `assets/LICENSES.md`를 함께 고친다. 새 출처는 `check`가 통과해야 넣는다.
"""
import glob
import html
import os
import re
import subprocess
import sys
import time
import urllib.parse
import urllib.request
import zipfile

import numpy as np

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
VENDOR = os.path.join(ROOT, "assets", "vendor", "audio")
OUT = os.path.join(ROOT, "assets", "music")
SR = 44100
PEAK = 10 ** (-1 / 20)
MUSIC_LUFS = -15.0
AMB_LUFS = -26.0
PHONE_FLOOR = 0.12
UA = "Mozilla/5.0 (X11; Linux x86_64) make_audio.py"
OGA = "https://opengameart.org/content/"
OGA_FILES = "https://opengameart.org/sites/default/files/"

# 출처(모두 CC0 1.0 — OpenGameArt 페이지의 라이선스 칸이 CC0 **하나뿐**인 것만, 0295 3절). `get` = 받는 파일(페이지에 걸린 주소 그대로),
# `checked` = 마지막으로 페이지를 열어 확인한 날. 묶음(zip · 7z)은 받은 뒤 <폴더>/<열쇠>/x/에 푼다.
# 받는 주소가 페이지에 그대로 걸린 출처만 싣는다 — 단추가 그때마다 서명한 주소를 내주는 곳(kenney.nl)은 이 표로 다시 받을 수 없어 뺐다(0296).
SOURCES = {
    "cathedral": dict(page=OGA + "cathedral-in-the-forest-ambient-loop", title="Cathedral in the forest (ambient loop)",
                      author="congusbongus", get=[OGA_FILES + "forest_2_0.ogg"], checked="2026-12-01"),
    "battle-theme": dict(page=OGA + "battle-theme-0", title="Battle Theme", author="Wolfgang_",
                         get=[OGA_FILES + "Battle.mp3"], checked="2026-12-01", note="You do not have to credit me."),
    "jrpg-evil": dict(page=OGA + "jrpg-pack-3-evil", title="JRPG Pack 3 Evil", author="SubspaceAudio(Juhani Junkala)",
                      get=[OGA_FILES + "JRPG%20Music%20Pack%20%233%20%5BEvil%5D%20by%20Juhani%20Junkala.zip"],
                      checked="2026-12-01"),
    "sad-clips": dict(page=OGA + "game-over-sad-short-music-clips", title="Game Over Sad Short Music Clips",
                      author="Robin Lamb",
                      get=[OGA_FILES + f"sadending{i}.ogg" for i in (1, 2, 3)], checked="2026-12-01"),
    "dark-stinger": dict(page=OGA + "dark-stinger-1", title="Dark Stinger 1", author="Kresiek The Furry",
                         get=[OGA_FILES + "dark_stinger_0.ogg"], checked="2026-12-01"),
    "dungeon-ambience": dict(page=OGA + "loopable-dungeon-ambience", title="Loopable Dungeon Ambience",
                             author="JaggedStone", get=[OGA_FILES + "dungeon_ambient_1_0.ogg"], checked="2026-12-01"),
    "wind1": dict(page=OGA + "wind1", title="wind1", author="Luke.RUSTLTD", get=[OGA_FILES + "wind1.wav"],
                  checked="2026-12-01"),
    "dark-ambiences": dict(page=OGA + "dark-ambiences", title="Dark Ambiences", author="Ogrebane",
                           get=[OGA_FILES + "dark_ambiences.zip"], checked="2026-12-01"),
    "birds": dict(page=OGA + "ambient-bird-sounds", title="Ambient Bird Sounds", author="isaiah658",
                  get=[OGA_FILES + "birds-isaiah658_0.ogg"], checked="2026-12-01"),
    "crickets": dict(page=OGA + "crickets-ambient-noise-loopable", title="Crickets Ambient Noise - loopable",
                     author="Wolfgang_", get=[OGA_FILES + "crickets_1.mp3"], checked="2026-12-01"),
    "wind-whoosh": dict(page=OGA + "wind-whoosh-loop", title="wind whoosh loop", author="SketchMan3",
                        get=[OGA_FILES + "wind%20woosh%20loop.ogg"], checked="2026-12-01"),
    "rustles": dict(page=OGA + "20-rustles-dry-leaves", title="20 Rustles of dry leaves", author="qubodup",
                    get=[OGA_FILES + "qubodup-rustle.7z"], checked="2026-12-01"),
    "dripping": dict(page=OGA + "dripping-water-loop", title="Dripping water loop", author="Independent.nu",
                     get=[OGA_FILES + "atmosbasement.mp3_.flac"], checked="2026-12-01"),
    "swamp": dict(page=OGA + "swamp-environment-audio", title="Swamp Environment Audio", author="LokiF",
                  get=[OGA_FILES + "swamp.ogg"], checked="2026-12-01"),
    "boiler": dict(page=OGA + "steam-boiler-sound-loop", title="Steam boiler sound loop", author="bart",
                   get=[OGA_FILES + "generator_loop.wav"], checked="2026-12-01", note="Attribution appreciated. :)"),
    "mechanical": dict(page=OGA + "mechanical-sounds", title="Mechanical Sounds", author="BMacZero",
                       get=[OGA_FILES + f"{n}.wav" for n in ("clank1", "lightclunk1", "lightclunk2", "rattle1")],
                       checked="2026-12-01"),
    "rumble": dict(page=OGA + "rumble-fx", title="rumble fx", author="cinameng", get=[OGA_FILES + "rumble.wav"],
                   checked="2026-12-01"),
    "fireplace": dict(page=OGA + "fireplace-sound-loop", title="Fireplace Sound loop", author="PagDev",
                      get=[OGA_FILES + "fire.wav"], checked="2026-12-01"),
    "fire-crackling": dict(page=OGA + "fire-crackling", title="Fire Crackling", author="AntumDeluge",
                           get=[OGA_FILES + "fire-1.wav"], checked="2026-12-01"),
}

# 곡: (게임 이름, 출처, 파일, 고리로 지은 곡인가). 고리가 아닌 곡(`Battle.mp3` — 끝이 2.4초 비어 있다)은 끝의 빈 곳을 자르고 이어 돌린다
# (첫머리가 조용한 도입이라 끝 화음 → 도입으로 이어진다).
# 자리마다의 곡은 `src/music.rs`: title = 타이틀, gate_one = 문지기 1단계, gate_two = 2단계.
MUSIC = [
    ("title", "cathedral", "forest_2_0.ogg", True),
    ("gate_one", "battle-theme", "Battle.mp3", False),
    ("gate_two", "jrpg-evil", "x/Evil1 - Ancient Evil Awakens.ogg", True),
]
# 사장이 "좋다"고 했지만 이번에 싣지 않은 것(바꿔 끼울 때 위 표의 한 줄 — 0296 "남겨 둔 것"). 받지도 만들지도 않는다.
ALTERNATES = [
    ("title", OGA + "at-the-end-of-hope", "at_the_end_of_hope_loop.wav", "Emma_MA — 72초 고리"),
    ("gate_*", OGA + "jrpg-pack-3-evil", "Evil2 - Catacombs.ogg · Evil5 - Whispers From Beyond.ogg",
     "같은 묶음 — 300Hz 위 0.08 · 0.07(폰에서 약함)"),
    ("amb_workings", "https://kenney.nl/assets/impact-sounds", "impactMining_000.ogg · impactMining_002.ogg",
     "Kenney 곡괭이 소리 — 받기 단추가 서명한 주소를 내줘 표로 다시 받을 수 없다(손으로 받아 줄 때)"),
]
# 짧은 곡: (게임 이름, 출처, 파일, 가장 긴 길이 초, 끝을 줄이는 초).
STINGS = [
    ("sting_fall_0", "sad-clips", "sadending1.ogg", 14.0, 0.05),
    ("sting_fall_1", "sad-clips", "sadending2.ogg", 14.0, 0.05),
    ("sting_fall_2", "sad-clips", "sadending3.ogg", 14.0, 0.05),
    # 20.6초 가운데 소리는 앞 6초에 있다(그 뒤는 −45dB 아래의 꼬리) — 10초에서 끊고 끝 3초를 줄인다. 96kHz 원본.
    ("sting_gate_down", "dark-stinger", "dark_stinger_0.ogg", 10.0, 3.0),
]

# 환경음: 이름 → 바탕 겹들(`bed`) + 흩는 조각들(`at`). 고리의 길이는 첫 바탕이 정한다.
# bed: (출처, 파일, 시작 초 | None = 파일 전체가 고리, 되풀이 수 또는 길이 초, 교차 초, 겹의 dB)
#   - 시작이 None이면 파일 전체를 교차로 이어 `되풀이 수`번 늘어놓는다. 숫자면 그 자리부터 `길이`초를 잘라 교차로 잇는다.
#   - 뒤의 바탕은 첫 바탕의 길이에 맞춘다(파일이 짧으면 앞뒤를 줄여 가운데에 한 번 얹는다 — `once`).
# at: (초, 출처, 파일, 봉우리 dB — 바탕 RMS 기준)
AMB = {
    # 침묵의 성소(A1): 낮은 바람과 물방울의 굴(폰에서는 거의 안 들린다 — 300Hz 위 0.05) 위에, 폰에서도 들리는 합성 바람을 얇게,
    # 어두운 울림 둘을 드물게.
    "amb_sanctuary": dict(
        bed=[("dungeon-ambience", "dungeon_ambient_1_0.ogg", 28.0, 32.0, 2.0, 0.0),
             ("wind1", "wind1.wav", 6.0, 32.0, 2.0, -5.0)],
        at=[(9.4, "dark-ambiences", "x/dark_ambiences/ambience-1.wav", 8.0),
            (22.7, "dark-ambiences", "x/dark_ambiences/ambience-3.wav", 5.0)],
    ),
    # 이름 없는 숲(서막, A2): 귀뚜라미 고리 셋(11.2초 × 3) 위에 새소리를 한 번(낮게 — 해 질 녘의 숲이라 귀뚜라미가 바탕).
    "amb_forest": dict(
        bed=[("crickets", "crickets_1.mp3", None, 3, 0.25, 0.0),
             ("birds", "birds-isaiah658_0.ogg", "once", 1.4, 1.0, -5.0)],
        at=[],
    ),
    # 떠난 마을(A3): 높은 바람 고리(5.7초 × 4)를 느리게 부풀렸다 줄이고(되풀이가 들리지 않게 — 고리 길이를 주기로), 마른 잎을 흩는다.
    "amb_village": dict(
        bed=[("wind-whoosh", "wind woosh loop.ogg", None, 4, 0.25, 0.0)],
        swell=[(1, 2.5, 0.0), (2, 1.5, 1.3)],
        at=[(2.1, "rustles", "x/rustle/rustle01.flac", 9.0), (7.9, "rustles", "x/rustle/rustle03.flac", 11.0),
            (11.6, "rustles", "x/rustle/rustle02.flac", 7.0), (16.8, "rustles", "x/rustle/rustle01.flac", 6.0),
            (19.9, "rustles", "x/rustle/rustle03.flac", 9.0)],
    ),
    # 잔뿌리의 정원(A4): 물방울 고리 둘(19.8초 × 2) 위에 늪(벌레 · 보글거림 — 폰에서 약하다)의 한 구간. 물방울의 봉우리가 높아(봉우리 ÷ RMS
    # 34dB) 고리 전체는 −26 LUFS에 못 미친다 — 늪을 3dB 올려 바탕을 채운다.
    "amb_garden": dict(
        bed=[("dripping", "atmosbasement.mp3_.flac", None, 2, 0.25, 0.0),
             ("swamp", "swamp.ogg", 28.0, None, 2.0, 3.0)],
        at=[],
    ),
    # 멈추지 않는 갱도(A5): 보일러 고리 둘(21.9초 × 2) + 낮은 울림 두 번 + 쇠 부딪힘 · 덜컹거림을 고르지 않게.
    "amb_workings": dict(
        bed=[("boiler", "generator_loop.wav", None, 2, 0.25, 0.0)],
        at=[(2.6, "rumble", "rumble.wav", 6.0), (24.9, "rumble", "rumble.wav", 4.0),
            (6.4, "mechanical", "clank1.wav", 9.0), (13.9, "mechanical", "lightclunk1.wav", 6.0),
            (17.6, "mechanical", "lightclunk2.wav", 7.0), (22.7, "mechanical", "rattle1.wav", 5.0),
            (29.3, "mechanical", "lightclunk2.wav", 5.0), (33.1, "mechanical", "clank1.wav", 5.0),
            (37.8, "mechanical", "lightclunk1.wav", 7.0), (41.2, "mechanical", "rattle1.wav", 4.0)],
    ),
    # 화롯불(A6): 장작불 고리 전체(29초 — 폰에서 약하다) 위에 타닥거림을 고르지 않게.
    "amb_fire": dict(
        bed=[("fireplace", "fire.wav", None, 1, 0.25, 0.0)],
        at=[(3.7, "fire-crackling", "fire-1.wav", 12.0), (9.9, "fire-crackling", "fire-1.wav", 8.0),
            (14.2, "fire-crackling", "fire-1.wav", 10.0), (21.5, "fire-crackling", "fire-1.wav", 6.0),
            (25.6, "fire-crackling", "fire-1.wav", 9.0)],
    ),
}

# 인코딩: 곡은 0295의 값(ogg q4 · mp3 V5), 환경음은 소음에 가까워 비트가 많이 든다 — 한 단 낮춘다(예산 2MB/형식).
ENC_MUSIC = {"ogg": ["-c:a", "libvorbis", "-q:a", "4"], "mp3": ["-c:a", "libmp3lame", "-q:a", "5"]}
ENC_AMB = {"ogg": ["-c:a", "libvorbis", "-q:a", "2"], "mp3": ["-c:a", "libmp3lame", "-q:a", "7"]}
# 크기 예산(0295 5.4절, 형식마다 MB).
BUDGET = {"amb": 2.0, "music": 13.0}


# ---------- 받기 · 확인 ----------

def http(url, binary=False):
    req = urllib.request.Request(url, headers={"User-Agent": UA})
    with urllib.request.urlopen(req, timeout=120) as r:
        data = r.read()
    return data if binary else data.decode("utf-8", "replace")


def local_name(url):
    return urllib.parse.unquote(url.rsplit("/", 1)[-1])


def oga_licences(page_html):
    """OpenGameArt 페이지의 라이선스 칸에 적힌 이름들."""
    m = re.search(r"field-name-field-art-licenses.*?</div></div></div>", page_html, re.S)
    return re.findall(r"license-name'>([^<]+)<", m.group(0)) if m else []


def check(keys=None):
    """출처 페이지를 열어 라이선스를 다시 본다. 하나라도 어긋나면 멈춘다 — 그 출처의 소리는 싣지 않는다."""
    bad = []
    for key, s in SOURCES.items():
        if keys and key not in keys:
            continue
        try:
            page = http(s["page"])
        except Exception as e:  # noqa: BLE001 — 못 연 페이지는 그대로 알린다
            bad.append(f"{key}: 페이지를 못 열었다({e})")
            continue
        lic = oga_licences(page)
        ok = lic == ["CC0"]
        seen = f"라이선스 칸 {lic}"
        links = all(html.escape(u, quote=False) in page or u in page for u in s["get"])
        if not ok:
            bad.append(f"{key}: {seen} — CC0 하나뿐이 아니다")
        if not links:
            bad.append(f"{key}: 받는 주소가 페이지에 없다")
        print(f"{'ok ' if ok and links else 'BAD'} {key:18} {seen:24} {s['page']}")
    if bad:
        sys.exit("라이선스 확인 실패:\n  " + "\n  ".join(bad))
    print("모두 CC0 하나뿐 · 받는 주소가 페이지에 있다")


def unpack(path, into):
    os.makedirs(into, exist_ok=True)
    if path.endswith(".zip"):
        with zipfile.ZipFile(path) as z:
            z.extractall(into)
    elif path.endswith(".7z"):
        try:
            import py7zr
            with py7zr.SevenZipFile(path) as z:
                z.extractall(into)
        except ImportError:
            subprocess.run(["7z", "x", "-y", f"-o{into}", path], check=True, stdout=subprocess.DEVNULL)


def fetch(folder):
    for key, s in SOURCES.items():
        d = os.path.join(folder, key)
        os.makedirs(d, exist_ok=True)
        for url in s["get"]:
            path = os.path.join(d, local_name(url))
            if not os.path.exists(path):
                data = http(url, binary=True)
                time.sleep(1.0)
                with open(path, "wb") as f:
                    f.write(data)
                print(f"받음 {os.path.relpath(path, ROOT)}  {len(data) // 1024}KB")
            if path.endswith((".zip", ".7z")) and not os.path.isdir(os.path.join(d, "x")):
                unpack(path, os.path.join(d, "x"))


def src_path(folder, key, member):
    path = os.path.join(folder, key, member)
    if not os.path.exists(path):
        sys.exit(f"없다: {path} — `make_audio.py fetch`로 받는다({SOURCES[key]['page']})")
    return path


# ---------- 소리 셈 ----------

def decode(path, channels):
    raw = subprocess.run(
        ["ffmpeg", "-v", "error", "-i", path, "-f", "f32le", "-ac", str(channels), "-ar", str(SR), "-"],
        capture_output=True, check=True,
    ).stdout
    a = np.frombuffer(raw, dtype=np.float32).astype(np.float64)
    return a.reshape(-1, channels) if channels > 1 else a


def rms(a):
    return float(np.sqrt((a ** 2).mean()))


def db(x):
    return 20 * np.log10(max(x, 1e-12))


def k_level(a):
    """K 가중(BS.1770의 높은 선반 + 낮은 대역 자르기) 뒤의 RMS(dB). 겹끼리의 크기를 귀의 감도로 맞출 때만 쓴다."""
    def biquad(kind, fc, q, gain_db=0.0):
        k = np.tan(np.pi * fc / SR)
        if kind == "shelf":
            vh, vb = 10 ** (gain_db / 20), (10 ** (gain_db / 20)) ** 0.4996667741545416
            a0 = 1 + k / q + k * k
            return ([(vh + vb * k / q + k * k) / a0, 2 * (k * k - vh) / a0, (vh - vb * k / q + k * k) / a0],
                    [1.0, 2 * (k * k - 1) / a0, (1 - k / q + k * k) / a0])
        a0 = 1 + k / q + k * k
        return [1 / a0, -2 / a0, 1 / a0], [1.0, 2 * (k * k - 1) / a0, (1 - k / q + k * k) / a0]

    spec = np.fft.rfft(a)
    z = np.exp(-2j * np.pi * np.fft.rfftfreq(len(a), 1.0))
    h = np.ones_like(z)
    for b, c in (biquad("shelf", 1681.974450955533, 0.7071752369554196, 3.999843853973347),
                 biquad("hp", 38.13547087602444, 0.5003270373238773)):
        h *= (b[0] + b[1] * z + b[2] * z * z) / (c[0] + c[1] * z + c[2] * z * z)
    power = (np.abs(spec * h) ** 2).sum() * 2 / len(a) ** 2
    return 10 * np.log10(max(power, 1e-20))


def above_300(a):
    mono = a.mean(axis=1) if a.ndim > 1 else a
    p = np.abs(np.fft.rfft(mono)) ** 2
    f = np.fft.rfftfreq(len(mono), 1 / SR)
    return float(p[f > 300].sum() / max(p.sum(), 1e-20))


def fade_edges(a, s_in, s_out):
    a = a.copy()
    n_in, n_out = min(int(SR * s_in), len(a)), min(int(SR * s_out), len(a))
    shape = (-1, 1) if a.ndim > 1 else (-1,)
    if n_in:
        a[:n_in] *= np.linspace(0.0, 1.0, n_in).reshape(shape)
    if n_out:
        a[-n_out:] *= np.linspace(1.0, 0.0, n_out).reshape(shape)
    return a


def trim_silence(a, floor_db=-50.0, keep=0.02):
    """봉우리에서 `floor_db` 아래인 앞뒤를 자른다(조금 남긴다)."""
    env = np.abs(a).max(axis=1) if a.ndim > 1 else np.abs(a)
    loud = np.nonzero(env > env.max() * 10 ** (floor_db / 20))[0]
    pad = int(SR * keep)
    return a[max(loud[0] - pad, 0):loud[-1] + 1 + pad]


def limit(a, block=64, attack_db=1.0, release_db=0.03):
    """미리 보는 봉우리 리미터(첫 게임 0154의 것 그대로): 64표본 칸마다 −1dBFS를 넘지 않을 이득을 구하고, 내려갈 때는 칸마다 1dB씩
    미리, 올라올 때는 칸마다 0.03dB씩 움직인다. 이웃 칸의 최솟값을 써서 어느 표본도 −1dBFS를 넘지 않는다."""
    n = len(a)
    nb = -(-n // block)
    peak = np.abs(a).reshape(n, -1).max(axis=1)
    peak = np.pad(peak, (0, nb * block - n)).reshape(nb, block).max(axis=1)
    need = np.minimum(0.0, 20 * np.log10(PEAK / np.maximum(peak, 1e-9)))
    g = np.minimum(need, np.minimum(np.r_[0.0, need[:-1]], np.r_[need[1:], 0.0]))
    for i in range(nb - 2, -1, -1):
        g[i] = min(g[i], g[i + 1] + attack_db)
    for i in range(1, nb):
        g[i] = min(g[i], g[i - 1] + release_db)
    centers = np.arange(nb) * block + block / 2
    gain = 10 ** (np.interp(np.arange(n), centers, g) / 20)
    note = f"리미터 가장 깊게 {g.min():.1f}dB · 1dB 넘게 누른 시간 {(g < -1).mean() * 100:.2f}%"
    return a * (gain.reshape(-1, 1) if a.ndim > 1 else gain), note


def loop_of(a, start, length, xf):
    """`a`의 `start`부터 `length`초를 고리로: 끝 뒤의 `xf`초를 처음에 같은 힘으로 겹친다(끝 표본 다음이 처음으로 이어진다)."""
    i, n, x = int(SR * start), int(SR * length), int(SR * xf)
    if i + n + x > len(a):
        sys.exit(f"구간이 파일을 넘는다: {start}+{length}+{xf}초 > {len(a) / SR:.1f}초")
    out = a[i:i + n].copy()
    t = np.linspace(0.0, np.pi / 2, x)
    out[:x] = a[i + n:i + n + x] * np.cos(t) + out[:x] * np.sin(t)
    return out


def seam(a):
    """고리 이음매의 뜀(끝 표본 → 첫 표본)을 RMS에 견준 값."""
    mono = a.mean(axis=1) if a.ndim > 1 else a
    return abs(mono[0] - mono[-1]) / max(rms(mono), 1e-9)


# ---------- 쓰기 ----------

def lufs(path):
    """파일의 통합 크기(LUFS)."""
    out = subprocess.run(["ffmpeg", "-nostats", "-i", path, "-filter_complex", "ebur128", "-f", "null", "-"],
                         capture_output=True, text=True).stderr
    m = re.findall(r"I:\s+(-?[\d.]+) LUFS", out)
    return float(m[-1]) if m else float("nan")


def lufs_of(a):
    """표본의 통합 크기(LUFS — ffmpeg `ebur128`)."""
    ch = 2 if a.ndim > 1 else 1
    out = subprocess.run(
        ["ffmpeg", "-nostats", "-f", "f32le", "-ar", str(SR), "-ac", str(ch), "-i", "-", "-filter_complex", "ebur128",
         "-f", "null", "-"],
        input=a.astype("<f4").tobytes(), capture_output=True,
    ).stderr.decode("utf-8", "replace")
    m = re.findall(r"I:\s+(-?[\d.]+) LUFS", out)
    return float(m[-1])


def encode(name, a, enc, label):
    os.makedirs(OUT, exist_ok=True)
    ch = 2 if a.ndim > 1 else 1
    pcm = (np.clip(a, -1.0, 1.0) * 32767).astype("<i2").tobytes()
    sizes = []
    for ext, args in enc.items():
        path = os.path.join(OUT, f"{name}.{ext}")
        subprocess.run(
            ["ffmpeg", "-v", "error", "-y", "-f", "s16le", "-ar", str(SR), "-ac", str(ch), "-i", "-",
             "-map_metadata", "-1", "-fflags", "+bitexact", "-flags:a", "+bitexact", *args, path],
            input=pcm, check=True,
        )
        sizes.append(f"{ext} {os.path.getsize(path) // 1024}KB")
    mid = a.mean(axis=1) if ch == 2 else a
    hi = above_300(a)
    warn = f"  ⚠ 300Hz 위 {hi:.2f} — 폰 스피커에서 약하다" if hi < PHONE_FLOOR else ""
    print(f"{name:16} {len(a) / SR:6.1f}s {'스테레오' if ch == 2 else '모노'}  {' · '.join(sizes)}  "
          f"RMS {db(rms(mid)):.1f}dB · 봉우리 {db(np.abs(a).max()):.1f}dB · {lufs(os.path.join(OUT, name + '.ogg')):.1f} LUFS · "
          f"300Hz 위 {hi:.2f} · 이음매 {seam(a):.3f}  ← {label}{warn}")


def make_music(folder, name, key, member, looped):
    a = decode(src_path(folder, key, member), 2)
    if not looped:
        a = trim_silence(a)
    a, note = limit(a * 10 ** ((MUSIC_LUFS - lufs_of(a)) / 20))
    print(f"  {name}: {note}")
    encode(name, fade_edges(a, 0.005, 0.005), ENC_MUSIC, f"{SOURCES[key]['author']} — {member}")


def make_sting(folder, name, key, member, max_s, tail):
    a = trim_silence(decode(src_path(folder, key, member), 2))[: int(SR * max_s)]
    a, note = limit(a * 10 ** ((MUSIC_LUFS - lufs_of(a)) / 20))
    print(f"  {name}: {note}")
    encode(name, fade_edges(a, 0.005, tail), ENC_MUSIC, f"{SOURCES[key]['author']} — {member}")


def make_amb(folder, name, spec):
    beds = []
    for key, member, start, span, xf, gain in spec["bed"]:
        a = decode(src_path(folder, key, member), 1)
        if start is None:
            unit = loop_of(a, 0.0, len(a) / SR - xf, xf)
            layer = np.tile(unit, int(span))
        elif start == "once":
            # 고리가 아닌 녹음을 한 번 얹는다: `span`초 자리에, 앞뒤를 `xf`초 줄여(첫 바탕보다 길면 자른다).
            layer = np.zeros(len(beds[0]))
            i = int(SR * span)
            n = min(len(a), len(layer) - i)
            layer[i:i + n] = fade_edges(a[:n], xf, xf)
        else:
            layer = loop_of(a, start, span if span else len(beds[0]) / SR, xf)
        if beds and len(layer) != len(beds[0]):
            sys.exit(f"{name}: 겹의 길이가 다르다({len(layer) / SR:.2f}초 ↔ {len(beds[0]) / SR:.2f}초)")
        # 겹마다 K 가중 수준을 같게 맞춘 뒤 표의 dB.
        beds.append(layer * 10 ** ((-30.0 - k_level(layer) + gain) / 20))
    mix = np.sum(beds, axis=0)
    n = len(mix)
    # 느린 부풂(고리 길이를 주기로 — 이음매가 그대로 이어진다): (주기의 배수, dB, 위상).
    if spec.get("swell"):
        t = np.arange(n) / n
        mix = mix * 10 ** (sum(d * np.sin(2 * np.pi * k * t + ph) for k, d, ph in spec["swell"]) / 20)
    bed_rms = rms(mix)
    for at, key, member, peak_db in spec["at"]:
        s = trim_silence(decode(src_path(folder, key, member), 1), -45.0)
        s = fade_edges(s, 0.004, min(0.25, len(s) / SR / 3)) * (bed_rms * 10 ** (peak_db / 20) / np.abs(s).max())
        i = int(SR * at)
        if i + len(s) > n:
            sys.exit(f"{name}: {at}초의 조각이 고리 끝을 넘는다")
        mix[i:i + len(s)] += s
    # 드문 봉우리는 누르지 않는다 — 봉우리에서 멈춘다.
    mix = mix * min(10 ** ((AMB_LUFS - lufs_of(mix)) / 20), PEAK / np.abs(mix).max())
    encode(name, mix, ENC_AMB, " + ".join(dict.fromkeys(SOURCES[k]["author"] for k, *_ in spec["bed"])
                                          | dict.fromkeys(SOURCES[k]["author"] for _, k, *_ in spec["at"])))


def build(folder, only=()):
    pick = lambda name: not only or name in only  # noqa: E731
    for name, key, member, looped in MUSIC:
        if pick(name):
            make_music(folder, name, key, member, looped)
    for name, key, member, max_s, tail in STINGS:
        if pick(name):
            make_sting(folder, name, key, member, max_s, tail)
    for name, spec in AMB.items():
        if pick(name):
            make_amb(folder, name, spec)


def names():
    return [m[0] for m in MUSIC] + [s[0] for s in STINGS] + list(AMB)


def report():
    """형식마다의 크기를 예산과 견준다. 표에 없는 파일이 남아 있으면 알린다."""
    stray = sorted(set(os.path.splitext(os.path.basename(p))[0] for p in glob.glob(os.path.join(OUT, "*"))) - set(names()))
    if stray:
        sys.exit(f"표에 없는 파일: {stray}")
    over = False
    for ext in ("ogg", "mp3"):
        size = lambda group: sum(os.path.getsize(os.path.join(OUT, f"{n}.{ext}")) for n in group) / 1e6  # noqa: E731
        amb, music = size(AMB), size([m[0] for m in MUSIC] + [s[0] for s in STINGS])
        over |= amb > BUDGET["amb"] or music > BUDGET["music"]
        print(f"{ext}: 환경음 {amb:.2f}MB(상한 {BUDGET['amb']}) · 곡 {music:.2f}MB(상한 {BUDGET['music']}) · 합 {amb + music:.2f}MB")
    first = os.path.getsize(os.path.join(OUT, "title.mp3")) / 1e6
    print(f"웹의 첫 받기에 더해지는 것: 타이틀 곡 {first:.2f}MB(타이틀이 뜬 뒤에 따로 받는다 — 0295 상한 +3MB)")
    if over:
        sys.exit("예산을 넘었다")


if __name__ == "__main__":
    step, args = (sys.argv[1], sys.argv[2:]) if len(sys.argv) > 1 else ("", [])
    if step == "check":
        check(set(args))
    elif step == "fetch":
        fetch(args[0] if args else VENDOR)
    elif step == "build":
        folder = args[0] if args and os.path.isdir(args[0]) else VENDOR
        only = set(args[1:] if args and os.path.isdir(args[0]) else args)
        unknown = only - set(names())
        if unknown:
            sys.exit(f"표에 없는 이름: {sorted(unknown)}")
        build(folder, only)
    elif step == "report":
        report()
    else:
        sys.exit(__doc__)
