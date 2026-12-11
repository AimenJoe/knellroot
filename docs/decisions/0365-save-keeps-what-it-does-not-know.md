# 0365. 기록은 모르는 것을 지우지 않고, 깨진 바이트는 그 줄만, 플레이 시간은 30초마다

- 날짜: 2026-12-11
- 상태: **구현**(`release/v0.10`, 합치면 `release/v0.11`에도)
- 사장: 2차 QA 결과를 받고 "전부 고쳐줘"(2026-12-11)
- 고치는 것: 0064(기록) · 0310(떼 마당 무더기 비트). 기록 키와 칸의 뜻은 그대로다.

## 무엇이 문제였나
1. **모르는 것을 지움(2차 QA 높음 2)**: 기록의 약속은 "모르는 키도 지키며 들고 다닌다"인데, 목록 칸(`weapons` · `shields` · `garbs` ·
   `charms`)과 가방의 줄(`item.*`)은 이 판이 아는 것만 다시 썼다. `release/v0.10`과 `release/v0.11`이 웹 별칭 `dev` · APK 미리 보기
   `dev`의 같은 기록을 써서, v0.11이 준 무기 · 아이템이 v0.10에서 한 번 저장하면 사라졌다.
2. **바이트 하나(2차 QA 중간)**: 파일 기록을 `read_to_string`으로 읽어, UTF-8이 아닌 바이트 하나로 슬롯 전체가 빈칸이 됐다 — "이어하기"가
   사라지고 슬롯 창의 "시작"이 묻지 않고 덮어썼다.
3. **1초마다 저장(2차 QA 중간)**: 싸움 화면이 플레이 시간을 1초마다 늘리고, 바뀌면 쓰므로 기록 전체(약 4KB)를 1초마다 썼다(웹은
   localStorage에 동기로, Android는 파일로).
4. **무더기 비트(2차 QA 낮음)**: `hoard_bit`이 u32라 계획된 아홉째 지역(지역 8)부터 넘쳤다.

## 결정
- `Record::list_keeping_unknown` — 목록 칸은 아는 것 뒤에 원래 값의 **모르는 키**를 붙여 쓴다(무기 · 방패 · 덧옷 · 장신구).
- `Bag::write` — 읽지 못하는 `item.<번호>` 줄은 번호 그대로 남긴다. 이 판은 그 번호를 쓰지 않는다(`item.next`가 그 뒤).
  - 남는 한계: 다음 판이 모르는 무기를 **든 채** 기록하면 이 판은 든 칸을 비워 쓴다(무기와 아이템은 남는다). 저장 형식은 바꾸지 않았다.
- 파일 · 웹 둘 다 `from_utf8_lossy` — 깨진 글자는 그 줄만 못 알아본다(형식이 원래 "깨진 줄은 건너뛴다").
- `Progress::needs_write` — 플레이 시간 밖의 것이 바뀌면 늘 바로 쓰고, 플레이 시간만 늘었으면 30초(`PLAY_WRITE_EVERY`)가 쌓일 때만.
  그 사이에 창을 닫으면 그만큼의 플레이 시간만 덜 적힌다.
- `hoard_bit`과 `RunAt::hoards`를 u64로. 기록의 글은 같은 십진수라 옛 기록이 그대로 읽힌다.

## 시험
`a_newer_record_keeps_what_this_build_does_not_know` · `one_bad_byte_does_not_empty_the_slot`(ignore — `-- --ignored`로 혼자) ·
`play_time_alone_is_written_every_so_often_not_every_second` · `hoard_bits_stay_distinct_for_the_planned_nine_regions`(`save.rs`).

## 되돌릴 자리
`save.rs` `list_keeping_unknown` · `needs_write` · `store::load`, `items.rs` `Bag::write`, `app/progress.rs` `persist`.
