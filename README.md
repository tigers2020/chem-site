# Probably Stolen · 화학 계산기 + 공정 (Rust / Leptos CSR)

제품마다 한 화면에 **왼쪽은 입력·투입량·결과**, **오른쪽은 그 수치가 그대로 들어간 공정 체크리스트**가 나옵니다.
대상 제품은 Dream Dust, Nightmare Dust, Caffeine Pill, Nomore Injector, Phanta Pill 입니다.

추가로 **고물상(Junker)**, **양식업자(Aquafarmer)**, **쥐 사육사(Rat Wrangler)** 페이지에 단계별 체크리스트 가이드가 있습니다.
(고물상 시작 직업은 게임에서 아직 Coming Soon이지만, 스크랩·정크·용광로 루프 가이드는 포함합니다.)

## 실행

```bash
rustup target add wasm32-unknown-unknown
cargo install trunk --locked      # 한 번만
trunk serve --open                # 개발 서버 (http://127.0.0.1:8080)
trunk build --release             # dist/ 에 정적 사이트 생성 → 아무 정적 호스팅에 올리면 됨
```

## Ads

Google AdSense can run on GitHub Pages. The script and `ads.txt` are already wired; both stay off until the publisher id is filled in.

1. After approval, set `CLIENT` in `src/ads.rs` to `ca-pub-…`.
2. Uncomment the seller line in `ads.txt` and use the same number as `pub-…` (drop the `ca-` prefix).
3. Optional: set `SLOT` to a manual unit id. Without it, only Auto ads run.
4. `trunk build --release` and publish `dist/`, including `ads.txt` at the site root. A custom domain reviews more easily than `github.io`.

## 검증

```bash
cargo test    # 계산 로직 7개 테스트: 위키 수치(캡당 Vial 6.8개, 병당 Phanta 25알 등)와 대조
```

## 구조

- `src/calc.rs` — 순수 계산 로직과 상수. 게임 패치로 수치가 바뀌면 이 파일만 고치면 됩니다.
- `src/main.rs` — Leptos UI (탭 5개, 공통 장비 설정, 체크리스트)
- `style.css`, `index.html` — Trunk 진입점
- `game/` — Probably Stolen 스프라이트·Steam 라이브러리 아트 (팬 도구 장식용). 저작권은 원작자 소유.

## 수치 출처

probablystolen.wiki.gg/wiki/Chemistry (주), 성분 페이지(Alcohol, Dream Cap Mush, Nightmare Extract, Phanta, Lipobond Agent, Nomore, Stabilizing Agent), xpjournal.com, treyexgaming.com, Steam 가이드 "The Complete Chemist Guide".
2026-12-03 기준입니다. 모듈이 없는 증발기는 하룻밤 300 mL입니다.
