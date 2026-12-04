mod ads;
mod calc;
mod guides;
pub(crate) mod i18n;

use calc::*;
use guides::{AquaPage, GunPage, JunkPage, RatPage};
use i18n::{decode_overrides, encode_overrides, Lang, Tx};
use leptos::prelude::*;

fn main() {
    ads::install();
    leptos::mount::mount_to_body(App);
}

// ───────────── 브라우저 저장 (언어 · 용어 표기) ─────────────

// v1 키는 예전 기본값(한국어)이 자동으로 저장돼 있다. 영어 기본이 적용되도록 키를 나눈다.
const KEY_LANG: &str = "ps_chem_lang_v2";
const KEY_TERMS: &str = "ps_chem_terms_ko";

fn storage() -> Option<web_sys::Storage> {
    web_sys::window().and_then(|w| w.local_storage().ok().flatten())
}
fn load(key: &str) -> Option<String> {
    storage().and_then(|s| s.get_item(key).ok().flatten())
}
fn save(key: &str, val: &str) {
    if let Some(s) = storage() {
        let _ = s.set_item(key, val);
    }
}

/// 화면 문구 함수: 언어(Tx)를 받아 문자열을 돌려준다. 캡처 없는 클로저를 그대로 넘길 수 있다.
type TxText = fn(&Tx) -> String;

fn use_tx() -> Memo<Tx> {
    expect_context::<Memo<Tx>>()
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Section {
    Home,
    Chem,
    Brew,
    Grow,
    Junk,
    Aqua,
    Rat,
    Gun,
}

fn section_copy(section: Section, t: &Tx) -> (&'static str, String, String) {
    let (title_ko, title_en, desc_ko, desc_en) = match section {
        Section::Home => (
            "Probably Stolen · 전당포 계산기와 가이드",
            "Probably Stolen · Pawn shop calculators",
            "Probably Stolen 전당포를 위한 팬 계산기입니다. 화학, 양조, 수경의 넣을 양과 고물상, 양식, 쥐, 총기공 단계 가이드를 모았습니다.",
            "Fan calculators for the Probably Stolen pawn shop: chemistry, brewing and hydroponics amounts, plus junker, aquafarmer, rat and gunsmith step guides.",
        ),
        Section::Chem => (
            "Probably Stolen · 화학 계산기 + 공정",
            "Probably Stolen · Chemistry calculator + process",
            "Probably Stolen 화학 계산기. 드림 더스트, 나이트메어, 카페인, 노모어, 판타의 모듈 손실, 순도, 온도와 공정 체크리스트.",
            "Chemistry calculator for Probably Stolen. Dream Dust, Nightmare Dust, caffeine, NoMore and Phanta, with module loss, purity, heat and a process checklist.",
        ),
        Section::Brew => (
            "Probably Stolen · 양조 레시피",
            "Probably Stolen · Brewing recipes",
            "Probably Stolen 양조 계산기. 효모, 베리 등급, 하룻밤 이익을 비교하고 발효와 숙성 순서를 적습니다.",
            "Brewing calculator for Probably Stolen. Compare yeast, berry grade and overnight profit, with ferment and aging notes.",
        ),
        Section::Grow => (
            "Probably Stolen · 수경 재배",
            "Probably Stolen · Hydroponics",
            "Probably Stolen 수경 계산기. 작물 모듈, 수확량, 이익을 전당포 재배실 기준으로 계산합니다.",
            "Hydroponics calculator for Probably Stolen. Crop modules, harvest size and profit for the pawn shop grow room.",
        ),
        Section::Junk => (
            "Probably Stolen · 고물상",
            "Probably Stolen · Junker",
            "Probably Stolen 고물상 가이드. 용광로, 스크랩, 덤프 도구(플래시, 스캐너, 커터)를 단계로 체크합니다.",
            "Junker guide for Probably Stolen. Furnace, scrap and the dump tools: flashlight, scanner and cutter, as a step checklist.",
        ),
        Section::Aqua => (
            "Probably Stolen · 양식업자",
            "Probably Stolen · Aquafarmer",
            "Probably Stolen 양식 가이드. RAS 틸라피아를 입식, 번식, 도축 순서로 적습니다.",
            "Aquafarmer guide for Probably Stolen. RAS tilapia stock, breeding and butcher steps, in order.",
        ),
        Section::Rat => (
            "Probably Stolen · 쥐 사육사",
            "Probably Stolen · Rat Wrangler",
            "Probably Stolen 쥐 사육 가이드. 케이지, 번식, 위생, 도축 체크리스트입니다.",
            "Rat wrangler guide for Probably Stolen. Cage setup, breeding, hygiene and the butcher checklist.",
        ),
        Section::Gun => (
            "Probably Stolen · 총기공",
            "Probably Stolen · Gunsmith",
            "Probably Stolen 총기공 가이드. 3D 인쇄, 조립, 수리, 허가증 체크리스트입니다.",
            "Gunsmith guide for Probably Stolen. 3D print, assemble, refurbish and the permit checklist.",
        ),
    };
    (section_path(section), t.s(title_ko, title_en), t.s(desc_ko, desc_en))
}

fn section_path(section: Section) -> &'static str {
    match section {
        Section::Home => "/",
        Section::Chem => "/chem",
        Section::Brew => "/brewing",
        Section::Grow => "/hydroponics",
        Section::Junk => "/junker",
        Section::Aqua => "/aqua",
        Section::Rat => "/rats",
        Section::Gun => "/guns",
    }
}

fn section_from_path(path: &str) -> Section {
    let path = if path.len() > 1 { path.trim_end_matches('/') } else { path };
    match path {
        "/chem" => Section::Chem,
        "/brewing" => Section::Brew,
        "/hydroponics" => Section::Grow,
        "/junker" => Section::Junk,
        "/aqua" => Section::Aqua,
        "/rats" => Section::Rat,
        "/guns" => Section::Gun,
        _ => Section::Home,
    }
}

fn upsert_meta(doc: &web_sys::Document, attr: &str, key: &str, content: &str) {
    let selector = format!("meta[{attr}=\"{key}\"]");
    if let Ok(Some(el)) = doc.query_selector(&selector) {
        let _ = el.set_attribute("content", content);
        return;
    }
    let (Ok(el), Some(head)) = (doc.create_element("meta"), doc.head()) else {
        return;
    };
    let _ = el.set_attribute(attr, key);
    let _ = el.set_attribute("content", content);
    let _ = head.append_child(&el);
}

fn upsert_canonical(doc: &web_sys::Document, url: &str) {
    if let Ok(Some(el)) = doc.query_selector("link[rel=\"canonical\"]") {
        let _ = el.set_attribute("href", url);
        return;
    }
    let (Ok(el), Some(head)) = (doc.create_element("link"), doc.head()) else {
        return;
    };
    let _ = el.set_attribute("rel", "canonical");
    let _ = el.set_attribute("href", url);
    let _ = head.append_child(&el);
}

fn sync_meta(doc: &web_sys::Document, title: &str, desc: &str, url: &str, image: &str) {
    upsert_meta(doc, "name", "description", desc);
    upsert_meta(doc, "name", "robots", "index, follow");
    upsert_meta(doc, "property", "og:title", title);
    upsert_meta(doc, "property", "og:description", desc);
    upsert_meta(doc, "property", "og:url", url);
    upsert_meta(doc, "property", "og:image", image);
    upsert_meta(doc, "property", "og:type", "website");
    upsert_meta(doc, "property", "og:site_name", "Probably Stolen");
    upsert_meta(doc, "name", "twitter:card", "summary_large_image");
    upsert_meta(doc, "name", "twitter:title", title);
    upsert_meta(doc, "name", "twitter:description", desc);
    upsert_meta(doc, "name", "twitter:image", image);
    upsert_canonical(doc, url);
}

fn json_escape(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

fn sync_json_ld(doc: &web_sys::Document, title: &str, desc: &str, url: &str) {
    let body = format!(
        concat!(
            "{{\"@context\":\"https://schema.org\",\"@type\":\"WebApplication\",",
            "\"name\":\"{}\",\"applicationCategory\":\"GameApplication\",\"operatingSystem\":\"Web\",",
            "\"isAccessibleForFree\":true,\"description\":\"{}\",\"url\":\"{}\",",
            "\"offers\":{{\"@type\":\"Offer\",\"price\":\"0\",\"priceCurrency\":\"USD\"}}}}"
        ),
        json_escape(title),
        json_escape(desc),
        json_escape(url),
    );
    if let Ok(Some(el)) = doc.query_selector("script[type=\"application/ld+json\"]") {
        el.set_text_content(Some(&body));
        return;
    }
    let (Ok(el), Some(head)) = (doc.create_element("script"), doc.head()) else {
        return;
    };
    let _ = el.set_attribute("type", "application/ld+json");
    el.set_text_content(Some(&body));
    let _ = head.append_child(&el);
}

fn window_path() -> String {
    web_sys::window()
        .and_then(|w| w.location().pathname().ok())
        .unwrap_or_else(|| "/".to_string())
}

fn push_section(section: Section) {
    let Some(win) = web_sys::window() else { return };
    let next = section_path(section);
    let current = window_path();
    let current = if current.len() > 1 {
        current.trim_end_matches('/').to_string()
    } else {
        current
    };
    if current == next {
        return;
    }
    if let Ok(hist) = win.history() {
        let _ = hist.push_state_with_url(&web_sys::wasm_bindgen::JsValue::NULL, "", Some(next));
    }
}

fn open_section(
    dest: Section,
    section: RwSignal<Section>,
    seen_chem: RwSignal<bool>,
    seen_brew: RwSignal<bool>,
    seen_grow: RwSignal<bool>,
    seen_junk: RwSignal<bool>,
    seen_aqua: RwSignal<bool>,
    seen_rat: RwSignal<bool>,
    seen_gun: RwSignal<bool>,
) {
    match dest {
        Section::Chem => seen_chem.set(true),
        Section::Brew => seen_brew.set(true),
        Section::Grow => seen_grow.set(true),
        Section::Junk => seen_junk.set(true),
        Section::Aqua => seen_aqua.set(true),
        Section::Rat => seen_rat.set(true),
        Section::Gun => seen_gun.set(true),
        Section::Home => {}
    }
    section.set(dest);
}

#[component]
fn App() -> impl IntoView {
    // 언어 + 사용자 용어 표기 (브라우저에 저장)
    let lang = RwSignal::new(load(KEY_LANG).map(|s| Lang::from_code(&s)).unwrap_or(Lang::En));
    let over = RwSignal::new(load(KEY_TERMS).map(|s| decode_overrides(&s)).unwrap_or_default());
    Effect::new(move |_| save(KEY_LANG, lang.get().code()));
    Effect::new(move |_| over.with(|m| save(KEY_TERMS, &encode_overrides(m))));
    let tx = Memo::new(move |_| Tx { lang: lang.get(), ko_over: over.get() });
    provide_context(tx);
    let initial = section_from_path(&window_path());
    let section = RwSignal::new(initial);
    let seen_chem = RwSignal::new(initial == Section::Chem);
    let seen_brew = RwSignal::new(initial == Section::Brew);
    let seen_grow = RwSignal::new(initial == Section::Grow);
    let seen_junk = RwSignal::new(initial == Section::Junk);
    let seen_aqua = RwSignal::new(initial == Section::Aqua);
    let seen_rat = RwSignal::new(initial == Section::Rat);
    let seen_gun = RwSignal::new(initial == Section::Gun);
    Effect::new(move |_| {
        let (path, title, desc) = tx.with(|t| section_copy(section.get(), t));
        let lang_code = lang.get().code();
        if let Some(win) = web_sys::window() {
            if let Some(doc) = win.document() {
                if let Some(el) = doc.document_element() {
                    let _ = el.set_attribute("lang", lang_code);
                }
                doc.set_title(&title);
                let origin = win.location().origin().unwrap_or_default();
                let url = format!("{origin}{path}");
                let image = format!("{origin}/game/hero.webp");
                sync_meta(&doc, &title, &desc, &url, &image);
                sync_json_ld(&doc, &title, &desc, &url);
            }
        }
    });

    // 공통 장비
    let blender = RwSignal::new(0.0_f64);
    let finisher = RwSignal::new(4.0_f64);
    let heating = RwSignal::new(1.0_f64);
    let purity_pct = RwSignal::new(0.0_f64);
    let equip = Memo::new(move |_| Equip {
        blender: blender.get().clamp(0.0, 4.0) as usize,
        finisher: finisher.get().clamp(0.0, 4.0) as usize,
        heating: heating.get().clamp(0.0, 4.0) as usize,
        purity_override: purity_pct.get() / 100.0,
    });
    let tab = RwSignal::new(0usize);
    // 처음엔 보이는 탭만 그린다. 한 번 연 탭은 숨겨 두고 입력값을 유지한다.
    let seen: [RwSignal<bool>; 6] = [
        RwSignal::new(true),
        RwSignal::new(false),
        RwSignal::new(false),
        RwSignal::new(false),
        RwSignal::new(false),
        RwSignal::new(false),
    ];

    let go = move |dest: Section| {
        open_section(
            dest, section, seen_chem, seen_brew, seen_grow, seen_junk, seen_aqua, seen_rat, seen_gun,
        );
        push_section(dest);
    };
    // 뒤로/앞으로. 리스너는 앱이 살아있는 동안 유지한다.
    {
        use web_sys::wasm_bindgen::{closure::Closure, JsCast};
        let on_pop = Closure::<dyn FnMut(web_sys::Event)>::new(move |_| {
            open_section(
                section_from_path(&window_path()),
                section,
                seen_chem,
                seen_brew,
                seen_grow,
                seen_junk,
                seen_aqua,
                seen_rat,
                seen_gun,
            );
        });
        if let Some(win) = web_sys::window() {
            let _ = win.add_event_listener_with_callback("popstate", on_pop.as_ref().unchecked_ref());
        }
        on_pop.forget();
    }

    view! {
        <div class="topbar">
            <button class="brand-mark" type="button" on:click=move |_| go(Section::Home) aria-label="Probably Stolen">
                <img class="px brand-mark-img" src="game/logo-mark.png" width="36" height="36" alt="" />
            </button>
            <nav class="site-nav">
                <button class:active=move || section.get() == Section::Home on:click=move |_| go(Section::Home)>
                    {move || tx.with(|t| t.s("메인", "Home"))}
                </button>
                <button class:active=move || section.get() == Section::Chem on:click=move |_| go(Section::Chem)>
                    <img class="px nav-ico" src="game/chemist-nav.png" width="18" height="18" alt="" />
                    {move || tx.with(|t| t.s("화학", "Chemistry"))}
                </button>
                <button class:active=move || section.get() == Section::Brew on:click=move |_| go(Section::Brew)>
                    <img class="px nav-ico" src="game/brew-nav.png" width="18" height="18" alt="" />
                    {move || tx.with(|t| t.s("양조", "Brewing"))}
                </button>
                <button class:active=move || section.get() == Section::Grow on:click=move |_| go(Section::Grow)>
                    <img class="px nav-ico" src="game/grow-nav.png" width="18" height="18" alt="" />
                    {move || tx.with(|t| t.s("수경", "Hydroponics"))}
                </button>
                <button class:active=move || section.get() == Section::Junk on:click=move |_| go(Section::Junk)>
                    <img class="px nav-ico" src="game/junk-nav.png" width="18" height="18" alt="" />
                    {move || tx.with(|t| t.s("고물", "Junker"))}
                </button>
                <button class:active=move || section.get() == Section::Aqua on:click=move |_| go(Section::Aqua)>
                    <img class="px nav-ico" src="game/aqua-nav.png" width="18" height="18" alt="" />
                    {move || tx.with(|t| t.s("양식", "Aqua"))}
                </button>
                <button class:active=move || section.get() == Section::Rat on:click=move |_| go(Section::Rat)>
                    <img class="px nav-ico" src="game/rat-nav.png" width="18" height="18" alt="" />
                    {move || tx.with(|t| t.s("쥐", "Rats"))}
                </button>
                <button class:active=move || section.get() == Section::Gun on:click=move |_| go(Section::Gun)>
                    <img class="px nav-ico" src="game/gun-nav.png" width="18" height="18" alt="" />
                    {move || tx.with(|t| t.s("총기", "Guns"))}
                </button>
            </nav>
            <label class="lang">
                <span>{move || tx.with(|t| t.s("언어", "Language"))}</span>
                <select on:change=move |ev| lang.set(Lang::from_code(&event_target_value(&ev)))>
                    <option value="en" selected=move || lang.get() == Lang::En>"English"</option>
                    <option value="ko" selected=move || lang.get() == Lang::Ko>"한국어 (한글 패치)"</option>
                    <option value="zh" selected=move || lang.get() == Lang::Zh>"中文"</option>
                    <option value="fr" selected=move || lang.get() == Lang::Fr>"Français"</option>
                    <option value="de" selected=move || lang.get() == Lang::De>"Deutsch"</option>
                    <option value="ru" selected=move || lang.get() == Lang::Ru>"Русский"</option>
                    <option value="es" selected=move || lang.get() == Lang::Es>"Español"</option>
                    <option value="pl" selected=move || lang.get() == Lang::Pl>"Polski"</option>
                    <option value="ja" selected=move || lang.get() == Lang::Ja>"日本語"</option>
                    <option value="pt" disabled>"Português → No Access"</option>
                </select>
            </label>
        </div>

        <div class="page home-page" style:display=move || if section.get() == Section::Home { "block" } else { "none" }>
            <header class="home-hero">
                <div class="home-hero-media" aria-hidden="true">
                    <picture>
                        <source srcset="game/hero.webp" type="image/webp" />
                        <img class="home-hero-img" src="game/hero.jpg" alt="" width="1920" height="620" decoding="async" fetchpriority="high" />
                    </picture>
                </div>
                <div class="home-hero-veil" aria-hidden="true"></div>
                <div class="home-hero-copy">
                    <h1 class="home-logo-wrap">
                        <picture>
                            <source srcset="game/logo.webp" type="image/webp" />
                            <img class="home-logo" src="game/logo.png" width="220" height="215" alt="Probably Stolen" decoding="async" fetchpriority="high" />
                        </picture>
                    </h1>
                    <p class="sub">{move || tx.with(|t| t.s(
                        "화학·양조·수경 계산과 고물·양식·쥐·총기 단계 가이드를 나눠 두었습니다. 버튼을 누르면 그 페이지로 가고, 위의 메뉴로 돌아옵니다.",
                        "Calculators for chemistry, brewing and hydroponics, plus step guides for junker, aquafarmer, rat wrangler and gunsmith. Open one with a button, and come back with the menu above.",
                    ))}</p>
                    <div class="home-links">
                        <button class="home-link chem" type="button" on:click=move |_| go(Section::Chem)>
                            <img class="px home-ico wide" src="game/chemist.png" width="56" height="40" alt="" />
                            <span class="home-text">
                                <span class="home-title">{move || tx.with(|t| t.s("화학 계산기", "Chemistry calculator"))}</span>
                                <span class="home-copy">{move || tx.with(|t| t.s(
                                    "제품 아이콘·공정 요약과 넣을 양 계산.",
                                    "Product icons, process notes, and amount calculator.",
                                ))}</span>
                            </span>
                            <span class="home-thumbs" aria-hidden="true">
                                <img class="px" src="game/vial-dream.png" width="28" height="28" alt="" />
                                <img class="px" src="game/vial-nightmare.png" width="28" height="28" alt="" />
                                <img class="px" src="game/vial-caffeine.png" width="28" height="28" alt="" />
                                <img class="px" src="game/vial-phanta.png" width="28" height="28" alt="" />
                            </span>
                        </button>
                        <button class="home-link brew" type="button" on:click=move |_| go(Section::Brew)>
                            <img class="px home-ico berry" src="game/wine-berry.png" width="48" height="48" alt="" />
                            <span class="home-text">
                                <span class="home-title">{move || tx.with(|t| t.s("양조", "Brewing"))}</span>
                                <span class="home-copy">{move || tx.with(|t| t.s(
                                    "효모 아이콘·상세와 등급·이익 계산.",
                                    "Yeast icons with details, plus grade and profit calc.",
                                ))}</span>
                            </span>
                            <img class="px home-side" src="game/yeast.png" width="32" height="32" alt="" />
                        </button>
                        <button class="home-link grow" type="button" on:click=move |_| go(Section::Grow)>
                            <img class="px home-ico" src="game/hydroponic.png" width="40" height="52" alt="" />
                            <span class="home-text">
                                <span class="home-title">{move || tx.with(|t| t.s("수경 재배", "Hydroponics"))}</span>
                                <span class="home-copy">{move || tx.with(|t| t.s(
                                    "작물 아이콘·모듈 요령과 수확·이익 계산.",
                                    "Crop icons, module tips, harvest and profit calc.",
                                ))}</span>
                            </span>
                            <img class="px home-side" src="game/dream-cap.png" width="28" height="36" alt="" />
                        </button>
                        <button class="home-link junk" type="button" on:click=move |_| go(Section::Junk)>
                            <img class="px home-ico" src="game/junk.png" width="40" height="40" alt="" />
                            <span class="home-text">
                                <span class="home-title">{move || tx.with(|t| t.s("고물상", "Junker"))}</span>
                                <span class="home-copy">{move || tx.with(|t| t.s(
                                    "용광로·덤프 툴(플래시·스캐너·커터) 체크리스트.",
                                    "Furnace and dump tools: flashlight, scanner, cutter.",
                                ))}</span>
                            </span>
                            <img class="px home-side" src="game/furnace.png" width="28" height="40" alt="" />
                        </button>
                        <button class="home-link aqua" type="button" on:click=move |_| go(Section::Aqua)>
                            <img class="px home-ico" src="game/aqua.png" width="40" height="52" alt="" />
                            <span class="home-text">
                                <span class="home-title">{move || tx.with(|t| t.s("양식업자", "Aquafarmer"))}</span>
                                <span class="home-copy">{move || tx.with(|t| t.s(
                                    "RAS 틸라피아 사육·번식·도축 순서.",
                                    "RAS tilapia: stock, breed and butcher in order.",
                                ))}</span>
                            </span>
                        </button>
                        <button class="home-link rat" type="button" on:click=move |_| go(Section::Rat)>
                            <img class="px home-ico" src="game/rat.png" width="28" height="56" alt="" />
                            <span class="home-text">
                                <span class="home-title">{move || tx.with(|t| t.s("쥐 사육사", "Rat Wrangler"))}</span>
                                <span class="home-copy">{move || tx.with(|t| t.s(
                                    "케이지·번식·위생·도축 체크리스트.",
                                    "Cage, breeding, hygiene and butcher checklist.",
                                ))}</span>
                            </span>
                        </button>
                        <button class="home-link gun" type="button" on:click=move |_| go(Section::Gun)>
                            <img class="px home-ico" src="game/gun.png" width="48" height="28" alt="" />
                            <span class="home-text">
                                <span class="home-title">{move || tx.with(|t| t.s("총기공", "Gunsmith"))}</span>
                                <span class="home-copy">{move || tx.with(|t| t.s(
                                    "3D 인쇄·조립·수리·허가증 체크리스트.",
                                    "3D print, assemble, refurbish and permit checklist.",
                                ))}</span>
                            </span>
                            <img class="px home-side" src="game/gun-printer.png" width="32" height="32" alt="" />
                        </button>
                    </div>
                </div>
            </header>
            <footer class="site-foot">
                <p class="site-foot-name">"Probably Stolen"</p>
                <p>{move || tx.with(|t| t.s(
                    "팬이 만든 계산기입니다. 화학, 양조, 수경의 넣을 양과 고물상, 양식, 쥐, 총기공의 단계 가이드를 모았습니다. 공식 사이트가 아닙니다. 수치는 2026년 12월 3일 위키 기준이며, 게임 패치로 달라질 수 있습니다.",
                    "A fan-made calculator. It gathers the amounts for chemistry, brewing and hydroponics, and the step guides for junker, aquafarmer, rat wrangler and gunsmith. This is not an official site. Figures follow the wiki as of 3 December 2026 and can change with a game patch.",
                ))}</p>
                <p class="site-foot-copy">{move || tx.with(|t| t.s(
                    "© Questing Goose Studio. Probably Stolen의 이름, 스프라이트, 그림에 대한 권리는 원작자에게 있습니다. 이 페이지는 그 자산을 팬 도구로만 보여 줍니다.",
                    "© Questing Goose Studio. The name Probably Stolen, its sprites and its pictures stay with their owners. This page only shows those assets as a fan tool.",
                ))}</p>
            </footer>
        </div>

        <div class="page page-chem" style:display=move || if section.get() == Section::Chem { "block" } else { "none" }>
        {move || seen_chem.get().then(|| view! {
        <header>
            <div class="title-row">
                <img class="px title-ico wide" src="game/chemist.png" width="72" height="48" alt="" />
                <h1>{move || tx.with(|t| t.s("화학", "Chemistry"))}</h1>
                <img class="px title-scan" src="game/chem-scan.png" width="72" height="120" alt="" />
            </div>
        </header>

        <ChemRoster tab=tab seen=seen />

        <p class="equip-bar">
            {move || {
                let e = equip.get();
                tx.with(|t| {
                    let (g, m) = grade(e.purity());
                    let cap = e.heat_setpoint_c(0.0) as i64;
                    let lock = if e.heating < 2 {
                        tr!(t, "고정 {}°C", "locked {}°C", cap)
                    } else {
                        t.s("최대 160°C", "max 160°C")
                    };
                    tr!(t,
                        "{} 손실 {}% · 최대 순도 {}% · 적용 {}% → {} ×{} · {} ×{} {}",
                        "{} loss {}% · max purity {}% · applied {}% → {} ×{} · {} ×{} {}",
                        t.t("blender"),
                        format!("{:.0}", e.loss() * 100.0),
                        format!("{:.0}", e.max_purity() * 100.0),
                        format!("{:.1}", e.purity() * 100.0),
                        t.t(g),
                        format!("{:.2}", m),
                        t.t("heating_plate"),
                        e.heat_rate() as i64,
                        lock)
                })
            }}
        </p>
        <details class="fold">
            <summary>{move || tx.with(|t| t.s("장비 모듈", "Machine modules"))}</summary>
            <div class="fields">
                <Field label=|t| tr!(t, "{} 모듈", "{} modules", t.t("blender")) value=blender unit=|t| t.s("개", "") max=4.0 />
                <Field label=|t| tr!(t, "{} 모듈", "{} modules", t.t("chem_finisher")) value=finisher unit=|t| t.s("개", "") max=4.0 />
                <Field label=|t| tr!(t, "{} 모듈", "{} modules", t.t("heating_plate")) value=heating unit=|t| t.s("개", "") max=4.0 />
                <Field label=|t| t.s("예상 순도 (0=최대)", "Expected purity (0 = max)") value=purity_pct unit=|_| "%".into() max=100.0 />
            </div>
        </details>

        <main>
            <Pane idx=0 tab=tab seen=seen[0]><DreamPage equip=equip /></Pane>
            <Pane idx=1 tab=tab seen=seen[1]><NightPage equip=equip /></Pane>
            <Pane idx=2 tab=tab seen=seen[2]><CafPage equip=equip /></Pane>
            <Pane idx=3 tab=tab seen=seen[3]><NomPage equip=equip /></Pane>
            <Pane idx=4 tab=tab seen=seen[4]><PhantaPage equip=equip /></Pane>
            <Pane idx=5 tab=tab seen=seen[5]><HelpPage /></Pane>
        </main>

        <details class="fold note-fold">
            <summary>{move || tx.with(|t| t.s("실측을 넣는 법", "When to type a measured value"))}</summary>
            <p class="sub">{move || tx.with(|t| tr!(t,
                "원료 개수만 넣으면 위에 결과, 아래에 넣을 양이 나옵니다. 추정치는 위키 평균값이라 개체마다 다릅니다 — 블렌딩 후 {}의 '{}' 줄 값을 '실측'에 넣으면 그 값으로 계산합니다.",
                "Enter how many ingredients you have: the result sits on top and the amounts sit under it. Estimates are wiki averages and vary per item — after blending, put the '{}' line from the {} into 'Measured' and the calculator uses that.",
                if t.ko() { t.t("scanner") } else { t.t("mush") }, if t.ko() { t.t("mush") } else { t.t("scanner") }))}</p>
        </details>

        <footer>{move || tx.with(|t| t.s(
            "수치 출처: probablystolen.wiki.gg/wiki/Chemistry (주), 성분 위키, xpjournal.com, treyexgaming.com, prodigygamers.com 외. 2026-12-03 기준 — 게임 패치로 바뀔 수 있음. 가치 = 기본가 × 등급 배수 (밀수품·소매 할증 제외). 아이콘·히어로 이미지는 Probably Stolen 게임 자산(팬 도구 용도, 저작권은 원작자 소유).",
            "Figures from probablystolen.wiki.gg/wiki/Chemistry (main), the component pages, xpjournal.com, treyexgaming.com, prodigygamers.com and others. As of 2026-12-03 — may change with game patches. Value = base price × grade multiplier (contraband and retail markups excluded). Icons and hero art are Probably Stolen game assets (fan tool use; rights stay with the owners).",
        ))}</footer>
        })}
        </div>

        <div class="page page-brew" style:display=move || if section.get() == Section::Brew { "block" } else { "none" }>
            {move || seen_brew.get().then(|| view! { <BrewPage/> })}
        </div>

        <div class="page page-grow" style:display=move || if section.get() == Section::Grow { "block" } else { "none" }>
            {move || seen_grow.get().then(|| view! { <GrowPage/> })}
        </div>

        <div class="page page-junk" style:display=move || if section.get() == Section::Junk { "block" } else { "none" }>
            {move || seen_junk.get().then(|| view! { <JunkPage/> })}
        </div>

        <div class="page page-aqua" style:display=move || if section.get() == Section::Aqua { "block" } else { "none" }>
            {move || seen_aqua.get().then(|| view! { <AquaPage/> })}
        </div>

        <div class="page page-rat" style:display=move || if section.get() == Section::Rat { "block" } else { "none" }>
            {move || seen_rat.get().then(|| view! { <RatPage/> })}
        </div>

        <div class="page page-gun" style:display=move || if section.get() == Section::Gun { "block" } else { "none" }>
            {move || seen_gun.get().then(|| view! { <GunPage/> })}
        </div>
        <AdBanner/>
    }
}

/// One responsive unit, shown only after CLIENT and SLOT are filled in.
#[component]
fn AdBanner() -> impl IntoView {
    let tx = use_tx();
    if !ads::enabled() || ads::SLOT.is_empty() {
        return ().into_any();
    }
    Effect::new(move |_| ads::push_unit());
    view! {
        <aside class="ad-slot">
            <span class="ad-lab">{move || tx.with(|t| t.s("광고", "Ad"))}</span>
            <ins
                class="adsbygoogle"
                style="display:block"
                data-ad-client=ads::CLIENT
                data-ad-slot=ads::SLOT
                data-ad-format="auto"
                data-full-width-responsive="true"
            ></ins>
        </aside>
    }
    .into_any()
}

/// 한 번 열리기 전에는 그리지 않는다. 연 뒤에는 숨기기만 해서 입력값이 남는다.
#[component]
fn Pane(idx: usize, tab: RwSignal<usize>, seen: RwSignal<bool>, children: ChildrenFn) -> impl IntoView {
    view! {
        <div style:display=move || if tab.get() == idx { "block" } else { "none" }>
            {move || seen.get().then(|| children())}
        </div>
    }
}

/// 라벨이 위, 숫자가 아래. 표·문장 끼워넣기 없이 한 칸씩 읽힌다.
#[component]
fn Field(
    label: TxText,
    value: RwSignal<f64>,
    unit: TxText,
    #[prop(default = 10000.0)] max: f64,
    #[prop(default = 0.0)] min: f64,
    #[prop(default = false)] signed: bool,
    #[prop(optional)] hint: Option<TxText>,
) -> impl IntoView {
    let tx = use_tx();
    let initial = fmt_input(value.get_untracked());
    let bad = RwSignal::new(false);
    view! {
        <label class="field" class:bad=move || bad.get()>
            <span class="field-lab">
                <span class="lbl">{move || tx.with(|t| label(t))}</span>
                <span class="unit">{move || tx.with(|t| unit(t))}</span>
            </span>
            <input
                type="text"
                inputmode="decimal"
                autocomplete="off"
                spellcheck="false"
                value=initial
                on:focus=move |ev| {
                    use leptos::wasm_bindgen::JsCast;
                    if let Some(el) = ev.target().and_then(|t| t.dyn_into::<web_sys::HtmlInputElement>().ok()) {
                        el.select();
                    }
                }
                on:input=move |ev| {
                    let parsed = if signed {
                        parse_signed(&event_target_value(&ev))
                    } else {
                        parse_num(&event_target_value(&ev))
                    };
                    match parsed {
                        Some(v) => {
                            if bad.get_untracked() { bad.set(false); }
                            let v = v.clamp(min, max);
                            if value.get_untracked() != v { value.set(v); }
                        }
                        None => bad.set(true),
                    }
                }
            />
            {hint.map(|h| view! { <span class="hint">{move || tx.with(|t| h(t))}</span> })}
        </label>
    }
}

fn fmt_input(v: f64) -> String {
    if v.fract() == 0.0 { format!("{}", v as i64) } else { format!("{}", v) }
}

/// 계산량이 박힌 문장. `\u{E000}수량\u{E001}` 만 굵고 밝은 색으로 그린다.
fn marked_text(text: String) -> AnyView {
    let mut views: Vec<AnyView> = Vec::new();
    let mut rest = text.as_str();
    loop {
        let Some(start) = rest.find('\u{E000}') else {
            if !rest.is_empty() {
                let tail = rest.to_string();
                views.push(view! { <span>{tail}</span> }.into_any());
            }
            break;
        };
        if start > 0 {
            let head = rest[..start].to_string();
            views.push(view! { <span>{head}</span> }.into_any());
        }
        let after = &rest[start + '\u{E000}'.len_utf8()..];
        let Some(end) = after.find('\u{E001}') else {
            let tail = rest[start..].to_string();
            views.push(view! { <span>{tail}</span> }.into_any());
            break;
        };
        let word = after[..end].to_string();
        views.push(view! { <b class="live">{word}</b> }.into_any());
        rest = &after[end + '\u{E001}'.len_utf8()..];
    }
    if views.is_empty() {
        view! { <span></span> }.into_any()
    } else {
        views.into_iter().collect_view().into_any()
    }
}

/// 단계 칸에 붙는 기계 또는 재료 그림.
#[derive(Clone, PartialEq)]
struct StationPic {
    pub src: &'static str,
    pub label: String,
    pub machine: bool,
}

fn station_machine(key: &str) -> bool {
    matches!(key, "blender" | "evaporator" | "chem_finisher" | "heating_plate" | "scanner" | "water_pitcher")
}

fn station_src(key: &str) -> &'static str {
    match key {
        "blender" => "game/chem-blender.png",
        "evaporator" => "game/chem-evaporator.png",
        "chem_finisher" => "game/chem-finisher-ico.png",
        "heating_plate" => "game/heating-plate.png",
        "scanner" => "game/chem-scanner.png",
        "dream_cap" => "game/dream-cap.png",
        "dream_mush" => "game/chem-dream.png",
        "dream_extract" => "game/vial-dream.png",
        "dream_dust" => "game/item-dream-dust.png",
        "nightmare_cap" => "game/nightmare-cap.png",
        "nightmare_mush" => "game/item-nightmare-dust.png",
        "extract" | "nightmare_dust" => "game/vial-nightmare.png",
        "coffee_bean" => "game/coffee-bean.png",
        "coffee_mush" => "game/grow-coffee.png",
        "caffeine" => "game/vial-caffeine.png",
        "caffeine_pill" => "game/chem-caf-pill.png",
        "kotton" => "game/kotton-fabric.png",
        "water_filter" => "game/water-filter.png",
        "water_pitcher" => "game/water-pitcher.png",
        "phanta" | "phanta_pill" => "game/phanta.png",
        "nomore" | "nomore_injector" => "game/nomore.png",
        "vial" => "game/vial-dream.png",
        "acid" => "game/bottle-acid.png",
        "base" => "game/bottle-base.png",
        "lipobond" => "game/bottle-lipobond.png",
        "reducing" => "game/bottle-reducing.png",
        "water" => "game/water-ration.png",
        "nmethylol" => "game/bottle-methylol.png",
        "restricted_pack" => "game/chem-supplies.png",
        _ => "game/chem-module.png",
    }
}

fn keys_to_pics(tx: &Tx, keys: &[&str]) -> Vec<StationPic> {
    keys.iter()
        .map(|k| StationPic {
            src: station_src(k),
            label: tx.t(k),
            machine: station_machine(k),
        })
        .collect()
}

fn slot_view(p: StationPic) -> impl IntoView {
    let src = p.src;
    let label = p.label;
    let machine = p.machine;
    let alt = label.clone();
    let tip = label.clone();
    view! {
        <span class="slot" class:machine=machine title=tip>
            <img class="px" src=src alt=alt width="64" height="40" />
            <span class="slot-name">{label}</span>
        </span>
    }
}

/// 기계는 왼쪽 칸, 재료는 오른쪽 칸. 둘 다 있으면 화살표로 잇는다.
#[component]
fn SpriteBench(pics: Signal<Vec<StationPic>>) -> impl IntoView {
    let machines = Signal::derive(move || pics.get().into_iter().filter(|p| p.machine).collect::<Vec<_>>());
    let mats = Signal::derive(move || pics.get().into_iter().filter(|p| !p.machine).collect::<Vec<_>>());
    view! {
        <div class="bench">
            {move || {
                let ms = machines.get();
                (!ms.is_empty()).then(|| view! {
                    <div class="well machines">
                        {ms.into_iter().map(slot_view).collect_view()}
                    </div>
                })
            }}
            {move || {
                let both = !machines.with(Vec::is_empty) && !mats.with(Vec::is_empty);
                both.then(|| view! { <span class="bench-arrow" aria-hidden="true">"→"</span> })
            }}
            {move || {
                let ms = mats.get();
                (!ms.is_empty()).then(|| view! {
                    <div class="well mats">
                        {ms.into_iter().map(slot_view).collect_view()}
                    </div>
                })
            }}
        </div>
    }
}

/// 체크 한 칸. 제목·설명은 신호라서 숫자를 다시 써도 체크박스 DOM은 그대로다.
#[component]
fn CheckRow(
    title: Signal<String>,
    detail: Signal<String>,
    temp: Signal<Option<&'static str>>,
    pics: Signal<Vec<&'static str>>,
    index: usize,
    number: usize,
    checked: RwSignal<Vec<bool>>,
    now: Signal<bool>,
) -> impl IntoView {
    let tx = use_tx();
    let open = RwSignal::new(false);
    let done = move || checked.with(|c| c.get(index).copied().unwrap_or(false));
    let toggle = move || {
        checked.update(|c| {
            if index >= c.len() { c.resize(index + 1, false); }
            c[index] = !c[index];
        });
    };
    let bench = Signal::derive(move || tx.with(|t| keys_to_pics(t, &pics.get())));
    view! {
        <li class="station" class:done=done class:now=move || now.get() class:open=move || open.get()>
            <div class="station-row" on:click=move |_| toggle()>
                <label class="station-tick" on:click=|ev| ev.stop_propagation()>
                    <input type="checkbox"
                        prop:checked=done
                        on:change=move |_| toggle() />
                </label>
                <span class="num">{number}</span>
                <button type="button" class="station-face"
                    aria-expanded=move || open.get() || now.get()
                    on:click=move |_| open.update(|v| *v = !*v)>
                    <span class="station-copy">
                        {move || now.get().then(|| view! {
                            <span class="now-tag">{move || tx.with(|t| t.s("지금 할 일", "Do this now"))}</span>
                        })}
                        <b>{move || title.get()}</b>
                        {move || temp.get().map(|t| view! { <span class="temp">{t}</span> })}
                    </span>
                    <SpriteBench pics=bench />
                </button>
            </div>
            <div class="station-detail" on:click=move |ev| { ev.stop_propagation(); toggle(); }>
                <div class="detail-inner">
                    <p class="detail">{move || marked_text(detail.get())}</p>
                </div>
            </div>
        </li>
    }
}

fn step_title(steps: Memo<Vec<Step>>, ord: usize) -> Signal<String> {
    Signal::derive(move || steps.with(|s| s.get(ord).map(|st| st.title.clone()).unwrap_or_default()))
}
fn step_detail(steps: Memo<Vec<Step>>, ord: usize) -> Signal<String> {
    Signal::derive(move || steps.with(|s| s.get(ord).map(|st| st.detail.clone()).unwrap_or_default()))
}
fn step_temp(steps: Memo<Vec<Step>>, ord: usize) -> Signal<Option<&'static str>> {
    Signal::derive(move || steps.with(|s| s.get(ord).and_then(|st| st.temp)))
}
fn child_title(steps: Memo<Vec<Step>>, ord: usize, j: usize) -> Signal<String> {
    Signal::derive(move || steps.with(|s| {
        s.get(ord).and_then(|st| st.children.get(j)).map(|c| c.title.clone()).unwrap_or_default()
    }))
}
fn child_detail(steps: Memo<Vec<Step>>, ord: usize, j: usize) -> Signal<String> {
    Signal::derive(move || steps.with(|s| {
        s.get(ord).and_then(|st| st.children.get(j)).map(|c| c.detail.clone()).unwrap_or_default()
    }))
}
fn child_temp(steps: Memo<Vec<Step>>, ord: usize, j: usize) -> Signal<Option<&'static str>> {
    Signal::derive(move || steps.with(|s| {
        s.get(ord).and_then(|st| st.children.get(j)).and_then(|c| c.temp)
    }))
}
fn step_pics(steps: Memo<Vec<Step>>, ord: usize) -> Signal<Vec<&'static str>> {
    Signal::derive(move || steps.with(|s| s.get(ord).map(|st| st.pics.clone()).unwrap_or_default()))
}
fn child_pics(steps: Memo<Vec<Step>>, ord: usize, j: usize) -> Signal<Vec<&'static str>> {
    Signal::derive(move || steps.with(|s| {
        s.get(ord).and_then(|st| st.children.get(j)).map(|c| c.pics.clone()).unwrap_or_default()
    }))
}

/// 공정 한 칸. 단계 수가 같으면 칸을 유지하고 문장만 바꾼다.
/// 부모 체크는 자식이 모두 켜져 있을 때 켜지고, 누르면 자식을 한꺼번에 바꾼다.
#[component]
fn StepSlot(
    ord: usize,
    index: usize,
    n: usize,
    steps: Memo<Vec<Step>>,
    checked: RwSignal<Vec<bool>>,
    current: Memo<Option<usize>>,
) -> impl IntoView {
    let tx = use_tx();
    let number = ord + 1;
    let child_start = index + 1;
    let now = Signal::derive(move || current.get() == Some(ord));
    if n == 0 {
        view! {
            <CheckRow
                title=step_title(steps, ord)
                detail=step_detail(steps, ord)
                temp=step_temp(steps, ord)
                pics=step_pics(steps, ord)
                index=index
                number=number
                checked=checked
                now=now
            />
        }.into_any()
    } else {
        let done = move || {
            checked.with(|c| (0..n).all(|j| c.get(child_start + j).copied().unwrap_or(false)))
        };
        let title = step_title(steps, ord);
        let detail = step_detail(steps, ord);
        let bench = Signal::derive(move || {
            tx.with(|t| {
                let keys = steps.with(|s| s.get(ord).map(|st| st.pics.clone()).unwrap_or_default());
                keys_to_pics(t, &keys)
            })
        });
        let open = RwSignal::new(false);
        let idle = Signal::derive(|| false);
        let toggle = move || {
            checked.update(|c| {
                let end = child_start + n;
                if c.len() < end { c.resize(end, false); }
                let on = !(0..n).all(|j| c[child_start + j]);
                for j in 0..n { c[child_start + j] = on; }
            });
        };
        view! {
            <li class="group station" class:done=done class:now=move || now.get() class:open=move || open.get()>
                <div class="station-row" on:click=move |_| toggle()>
                    <label class="station-tick" on:click=|ev| ev.stop_propagation()>
                        <input type="checkbox"
                            prop:checked=done
                            on:change=move |_| toggle() />
                    </label>
                    <span class="num">{number}</span>
                    <button type="button" class="station-face"
                        aria-expanded=move || open.get() || now.get()
                        on:click=move |_| open.update(|v| *v = !*v)>
                        <span class="station-copy">
                            {move || now.get().then(|| view! {
                                <span class="now-tag">{move || tx.with(|t| t.s("지금 할 일", "Do this now"))}</span>
                            })}
                            <b>{move || title.get()}</b>
                        </span>
                        <SpriteBench pics=bench />
                    </button>
                </div>
                <div class="station-detail" on:click=move |ev| { ev.stop_propagation(); toggle(); }>
                    <div class="detail-inner">
                        <p class="detail">{move || marked_text(detail.get())}</p>
                    </div>
                </div>
                <ol class="steps sub">
                    {(0..n).map(|j| view! {
                        <CheckRow
                            title=child_title(steps, ord, j)
                            detail=child_detail(steps, ord, j)
                            temp=child_temp(steps, ord, j)
                            pics=child_pics(steps, ord, j)
                            index=child_start + j
                            number=j + 1
                            checked=checked
                            now=idle
                        />
                    }).collect_view()}
                </ol>
            </li>
        }.into_any()
    }
}

/// 왼쪽: 입력 + 투입량 + 결과 / 오른쪽: 수치가 들어간 공정 체크리스트
#[component]
fn ProductLayout(
    title: TxText,
    temp: TxText,
    out: Memo<Output>,
    inputs: AnyView,
    #[prop(optional)] icon: Option<&'static str>,
) -> impl IntoView {
    let tx = use_tx();
    let checked = RwSignal::new(vec![false; 16]);
    let reagents = Memo::new(move |_| out.with(|o| o.reagents.clone()));
    let results = Memo::new(move |_| out.with(|o| o.results.clone()));
    let warnings = Memo::new(move |_| out.with(|o| o.warnings.clone()));
    let steps = Memo::new(move |_| out.with(|o| o.steps.clone()));
    // (순서, 체크 인덱스, 자식 수). 구조가 같으면 For가 칸을 다시 만들지 않는다.
    let rows = Memo::new(move |_| {
        let mut rows = Vec::new();
        let mut next = 0usize;
        steps.with(|list| {
            for (ord, st) in list.iter().enumerate() {
                rows.push((ord, next, st.children.len()));
                next += 1 + st.children.len();
            }
        });
        rows
    });
    let current = Memo::new(move |_| {
        let rs = rows.get();
        checked.with(|c| {
            rs.into_iter().find(|(_, index, n)| {
                if *n == 0 {
                    !c.get(*index).copied().unwrap_or(false)
                } else {
                    !(0..*n).all(|j| c.get(*index + 1 + j).copied().unwrap_or(false))
                }
            }).map(|row| row.0)
        })
    });
    view! {
        <div class="product">
            <div class="product-head">
                {icon.map(|src| view! { <img class="px product-ico" src=src width="40" height="40" alt="" /> })}
                <h2>{move || tx.with(|t| title(t))}</h2>
                <span class="temp big">{move || tx.with(|t| temp(t))}</span>
                <div class="goal">
                    {move || results.with(|v| {
                        v.iter().filter(|l| l.strong).map(|l| {
                            let value = l.value.clone();
                            let label = l.label.clone();
                            view! { <span class="goal-chip"><b class="live">{value}</b><span>{label}</span></span> }
                        }).collect_view()
                    })}
                </div>
                <button class="reset" on:click=move |_| checked.set(vec![false; 16])>
                    {move || tx.with(|t| t.s("체크 초기화", "Reset checks"))}
                </button>
            </div>
            <div class="sheet">
                {move || {
                    let w = warnings.get();
                    (!w.is_empty()).then(|| view! {
                        <ul class="warn">{w.into_iter().map(|s| view! { <li>{marked_text(s)}</li> }).collect_view()}</ul>
                    })
                }}
                <section class="prep">
                    <h3>{move || tx.with(|t| t.s("가지고 있는 개수", "What you have"))}</h3>
                    <div class="asks">{inputs}</div>
                </section>
                <p class="say steps-hint">{move || tx.with(|t| t.s(
                    "기계는 왼쪽, 넣는 재료는 오른쪽입니다. 단계에 마우스를 올리거나 누르면 방법이 나옵니다.",
                    "The machine sits on the left, materials on the right. Hover or press a step for the method.",
                ))}</p>
                <ol class="steps">
                    <For each=move || rows.get() key=|row| row.0 let(row)>
                        <StepSlot ord=row.0 index=row.1 n=row.2 steps=steps checked=checked current=current />
                    </For>
                </ol>
                <details class="fold">
                    <summary>{move || tx.with(|t| t.s("이 배치의 숫자", "Numbers for this batch"))}</summary>
                    <div class="receipts">
                        <div>
                            <h3>{move || tx.with(|t| t.s("결과", "Result"))}</h3>
                            <Lines lines=results skip_strong=true />
                        </div>
                        <div>
                            <h3>{move || tx.with(|t| t.s("넣을 양", "Amounts"))}</h3>
                            <Lines lines=reagents />
                        </div>
                    </div>
                </details>
            </div>
        </div>
    }
}

#[component]
fn Lines(lines: Memo<Vec<Line>>, #[prop(default = false)] skip_strong: bool) -> impl IntoView {
    let indexes = move || {
        lines.with(|v| {
            v.iter()
                .enumerate()
                .filter(|(_, l)| !(skip_strong && l.strong))
                .map(|(i, _)| i)
                .collect::<Vec<_>>()
        })
    };
    view! {
        <dl class="metrics compact">
            <For each=indexes key=|i| *i let(i)>
                <div>
                    <dt>{move || lines.with(|v| v.get(i).map(|l| l.label.clone()).unwrap_or_default())}</dt>
                    <dd>
                        <b class:live=move || lines.with(|v| v.get(i).is_some_and(|l| l.strong))>
                            {move || lines.with(|v| v.get(i).map(|l| l.value.clone()).unwrap_or_default())}
                        </b>
                    </dd>
                </div>
            </For>
        </dl>
    }
}

fn water_of(code: &str) -> BrewWater {
    match code {
        "high" => BrewWater::High,
        "base" => BrewWater::Base,
        "ghost" => BrewWater::Ghost,
        "rust" => BrewWater::Rust,
        "gutter" => BrewWater::Gutter,
        _ => BrewWater::Pure,
    }
}

fn yeast_of(i: usize) -> BrewYeast {
    match i {
        1 => BrewYeast::Normal,
        2 => BrewYeast::Super,
        3 => BrewYeast::Reactor,
        4 => BrewYeast::Synthetic,
        _ => BrewYeast::None,
    }
}

fn yeast_name(t: &Tx, i: usize) -> String {
    match i {
        1 => t.t("yeast"),
        2 => t.t("super_yeast"),
        3 => t.t("yeast_bioreactor"),
        4 => t.t("synthetic_yeast"),
        _ => t.s("효모 없음", "No yeast"),
    }
}

fn wine_grade_name(t: &Tx, o: &BrewOut) -> String {
    if !o.started {
        return t.s("발효 안 됨", "does not start");
    }
    if o.gloom {
        return t.t("gloomberry_wine");
    }
    match o.grade {
        0 => t.t("undrinkable"),
        1 => t.s("버킷", "Bucket"),
        2 => t.t("homebrew"),
        3 => t.t("production_wine"),
        4 => t.t("reserve"),
        _ => t.t("master_vintage"),
    }
}

fn brew_money(o: &BrewOut, v: f64) -> String {
    if o.started { cr_text(v) } else { "—".to_string() }
}

fn best_brew(rows: &[BrewOut]) -> usize {
    let mut best = 0usize;
    for i in 1..rows.len() {
        let score = |o: &BrewOut| if o.started { o.profit } else { f64::NEG_INFINITY };
        if score(&rows[i]) > score(&rows[best]) {
            best = i;
        }
    }
    best
}

fn brew_note(t: &Tx, o: &BrewOut, is_best: bool) -> String {
    if !o.started {
        return t.s("발효가 시작되지 않습니다.", "Fermentation does not start.");
    }
    if is_best {
        t.s("이 재료에서 예상 이익이 가장 큽니다.", "Highest expected profit with these ingredients.")
    } else {
        t.s("고른 효모입니다.", "The yeast you selected.")
    }
}

const CHEM_CARDS: &[(&str, TxText, TxText, TxText)] = &[
    (
        "game/vial-dream.png",
        |t| t.t("dream_dust"),
        |t| t.s("드림 캡 → 바이알", "Dream Cap → vials"),
        |t| t.s(
            "캡을 블렌더에 갈아 머시를 만들고, 증발·피니셔로 추출한 뒤 바이알에 담습니다. 장비 모듈이 손실·최대 순도를 바꿉니다.",
            "Blend caps into mush, evaporate/finish the extract, then vial it. Machine modules change loss and max purity.",
        ),
    ),
    (
        "game/vial-nightmare.png",
        |t| t.t("nightmare_dust"),
        |t| t.s("드림 추출물 분기", "From dream extract"),
        |t| t.s(
            "드림 라인 추출물을 악몽 쪽으로 넘깁니다. 순도 계산은 드림과 같은 장비 규칙을 씁니다.",
            "Branch dream-line extract into Nightmare. Purity uses the same equipment rules as Dream.",
        ),
    ),
    (
        "game/chem-caf-pill.png",
        |t| t.t("caffeine_pill"),
        |t| t.s("커피콩 → 알약", "Coffee beans → pills"),
        |t| t.s(
            "커피콩을 갈아 추출·정제해 카페인 알약으로 만듭니다. 수경 커피 수확과 맞물립니다.",
            "Grind coffee beans, extract and finish into caffeine pills. Ties into hydro coffee harvests.",
        ),
    ),
    (
        "game/nomore.png",
        |t| t.t("nomore_injector"),
        |t| t.s("해독 주사기", "Detox injector"),
        |t| t.s(
            "노모어(날록손) 주사기 공정입니다. 블렌더·피니셔 모듈과 실측 mL를 맞춰 넣으세요.",
            "NoMore (naloxone) injector process. Match blender/finisher modules and measured mL.",
        ),
    ),
    (
        "game/phanta.png",
        |t| t.t("phanta_pill"),
        |t| t.s("희석 알약 (독성 주의)", "Diluted pills (toxicity)"),
        |t| t.s(
            "고순도는 독·치사 구간에 들어갑니다. 시중 등급은 보통 60%대 희석. 희석액·알약 수는 추정치입니다.",
            "High purity hits toxic/lethal bands. Street grade is usually diluted into the 60s. Diluent and pill counts are estimates.",
        ),
    ),
    (
        "game/medical.png",
        |t| t.s("도움말", "Help"),
        |t| t.s("팁 · 실측 넣는 법", "Tips · measured values"),
        |t| t.s(
            "모듈 순서, 온도, 스캐너 실측값을 계산에 넣는 방법을 모았습니다.",
            "Module order, temperatures, and how to feed scanner measurements into the calculator.",
        ),
    ),
];

#[component]
fn ChemRoster(tab: RwSignal<usize>, seen: [RwSignal<bool>; 6]) -> impl IntoView {
    let tx = use_tx();
    view! {
        <section class="panel fish-roster">
            <h3>{move || tx.with(|t| t.s("제품 · 클릭해서 열기", "Products · click to open"))}</h3>
            <p class="panel-help">{move || tx.with(|t| t.s(
                "아이콘을 클릭하면 그 계산기로 바뀌고, 아래에 공정 요약이 나옵니다.",
                "Click an icon to open that calculator — a short process summary sits below.",
            ))}</p>
            <div class="fish-grid" role="list">
                {CHEM_CARDS.iter().enumerate().map(|(i, (icon, name, tag, _))| {
                    let icon = *icon;
                    let name = *name;
                    let tag = *tag;
                    view! {
                        <button
                            type="button"
                            class="fish-item"
                            class:on=move || tab.get() == i
                            role="listitem"
                            on:click=move |_| {
                                seen[i].set(true);
                                tab.set(i);
                            }
                        >
                            <img class="px fish-ico" src=icon width="88" height="50" alt="" />
                            <span class="fish-name">{move || tx.with(|t| name(t))}</span>
                            <span class="fish-diet">{move || tx.with(|t| tag(t))}</span>
                        </button>
                    }
                }).collect_view()}
            </div>
            <div class="fish-detail" aria-live="polite">
                {move || {
                    let i = tab.get().min(CHEM_CARDS.len().saturating_sub(1));
                    let (icon, name, tag, notes) = CHEM_CARDS[i];
                    let show_gear = i < 5;
                    view! {
                        <div class="fish-detail-inner">
                            <div class="fish-pop-head">
                                <img class="px" src=icon width="112" height="63" alt="" />
                                <div>
                                    <b>{move || tx.with(|t| name(t))}</b>
                                    <span>{move || tx.with(|t| tag(t))}</span>
                                </div>
                            </div>
                            {show_gear.then(|| view! {
                                <div class="fish-feeds">
                                    <span class="fish-feeds-lab">{move || tx.with(|t| t.s("장비", "Gear"))}</span>
                                    <div class="fish-feed-row">
                                        <span class="fish-feed">
                                            <img class="px" src="game/chem-blender.png" width="36" height="28" alt="" />
                                            <span>{move || tx.with(|t| t.t("blender"))}</span>
                                        </span>
                                        <span class="fish-feed">
                                            <img class="px" src="game/chem-evaporator.png" width="36" height="28" alt="" />
                                            <span>{move || tx.with(|t| t.t("evaporator"))}</span>
                                        </span>
                                        <span class="fish-feed">
                                            <img class="px" src="game/chem-finisher-ico.png" width="36" height="28" alt="" />
                                            <span>{move || tx.with(|t| t.t("chem_finisher"))}</span>
                                        </span>
                                    </div>
                                </div>
                            })}
                            <p class="fish-pop-note">{move || tx.with(|t| notes(t))}</p>
                        </div>
                    }
                }}
            </div>
        </section>
    }
}

const BREW_YEAST_META: &[(&str, TxText, TxText)] = &[
    (
        "game/brew-yeast-none.png",
        |t| t.s("야생 발효 · 힘 1", "Wild ferment · power 1"),
        |t| t.s(
            "효모 비용 0. 시작이 가장 까다롭고 점수가 낮게 나오기 쉽습니다. 베리·물 등급을 더 신경 쓰세요.",
            "Yeast cost 0. Hardest to start and usually low score — berry and water grades matter more.",
        ),
    ),
    (
        "game/brew-yeast-normal.png",
        |t| t.s("10 cr · 힘 2", "10 cr · power 2"),
        |t| t.s(
            "기본 효모. 병·물·베리를 맞춘 뒤 하룻밤 발효합니다. 숙성은 선반 또는 에이지웰.",
            "Standard yeast. After berries, water and bottle fill, ferment overnight. Age on a shelf or AgeWell.",
        ),
    ),
    (
        "game/brew-yeast-super.png",
        |t| t.s("20 cr · 힘 4", "20 cr · power 4"),
        |t| t.s(
            "발효 힘이 가장 큽니다. 재료비가 올라도 등급·하룻밤 이익이 자주 이깁니다.",
            "Highest ferment power. Extra yeast cost often pays off in grade and profit per night.",
        ),
    ),
    (
        "game/brew-yeast-reactor.png",
        |t| t.s("바이오리액터 · 힘 2", "Bioreactor · power 2"),
        |t| t.s(
            "효모 비용 0(리액터 사용). 일반 효모와 같은 힘이지만 기계 슬롯을 씁니다.",
            "Yeast cost 0 while using the reactor. Same power as normal yeast, but it occupies the machine.",
        ),
    ),
    (
        "game/brew-yeast-synth.png",
        |t| t.s("합성 → 글룸베리", "Synthetic → Gloomberry"),
        |t| t.s(
            "항상 Gloomberry Wine으로 고정됩니다. 위키에 가격이 없어 단가는 직접 넣으세요.",
            "Always locks to Gloomberry Wine. The wiki lists no price — set the synthetic cost yourself.",
        ),
    ),
];

#[component]
fn BrewYeastRoster(chosen: RwSignal<Option<usize>>, rows: Memo<Vec<BrewOut>>, help: RwSignal<bool>) -> impl IntoView {
    let tx = use_tx();
    let active = Signal::derive(move || chosen.get().unwrap_or_else(|| rows.with(|r| best_brew(r))));
    view! {
        <section class="panel fish-roster">
            <h3>{move || tx.with(|t| t.s("효모 · 클릭해서 보기", "Yeast · click to view"))}</h3>
            <p class="panel-help">{move || tx.with(|t| t.s(
                "효모 아이콘은 이익을 비교합니다. 도움말은 점수·숙성·전력 팁을 엽니다.",
                "Yeast icons compare profit. Help opens the score, aging and power tips.",
            ))}</p>
            <div class="fish-grid" role="list">
                {(0..5).map(|i| {
                    let (icon, tag, _) = BREW_YEAST_META[i];
                    view! {
                        <button
                            type="button"
                            class="fish-item"
                            class:on=move || !help.get() && active.get() == i
                            role="listitem"
                            on:click=move |_| { help.set(false); chosen.set(Some(i)); }
                        >
                            <img class="px fish-ico" src=icon width="88" height="50" alt="" />
                            <span class="fish-name">{move || tx.with(|t| yeast_name(t, i))}</span>
                            <span class="fish-diet">{move || tx.with(|t| tag(t))}</span>
                            <span class="fish-diet">{move || rows.with(|r| brew_money(&r[i], r[i].profit))}</span>
                        </button>
                    }
                }).collect_view()}
                <HelpCard open=help />
            </div>
            <div class="fish-detail" aria-live="polite">
                {move || {
                    if help.get() {
                        return help_blurb(|t| t.s(
                            "아래 팁은 점수, 숙성, 전력, 이익 계산입니다. 효모 아이콘을 누르면 다시 비교로 돌아갑니다.",
                            "The tips below cover score, aging, power and profit. Click a yeast icon to go back to the comparison.",
                        )).into_any();
                    }
                    let i = active.get().min(4);
                    let (icon, tag, notes) = BREW_YEAST_META[i];
                    let best = rows.with(|r| best_brew(r));
                    view! {
                        <div class="fish-detail-inner grow-unified">
                            <div class="fish-pop-head">
                                <img class="px" src=icon width="112" height="63" alt="" />
                                <div>
                                    <b>{move || tx.with(|t| yeast_name(t, i))}</b>
                                    <span>{move || tx.with(|t| tag(t))}</span>
                                    <span class="fish-pop-sub">{move || tx.with(|t| rows.with(|r| brew_note(t, &r[i], i == best)))}</span>
                                </div>
                            </div>
                            <dl class="metrics grow-metrics">
                                <div>
                                    <dt>{move || tx.with(|t| t.s("예상 이익", "Expected profit"))}</dt>
                                    <dd><b class="live">{move || rows.with(|r| brew_money(&r[i], r[i].profit))}</b></dd>
                                </div>
                                <div>
                                    <dt>{move || tx.with(|t| t.s("등급", "Grade"))}</dt>
                                    <dd>{move || tx.with(|t| rows.with(|r| wine_grade_name(t, &r[i])))}</dd>
                                </div>
                                <div>
                                    <dt>{move || tx.with(|t| t.s("하룻밤", "Per night"))}</dt>
                                    <dd>{move || rows.with(|r| brew_money(&r[i], r[i].per_night))}</dd>
                                </div>
                                <div>
                                    <dt>{move || tx.with(|t| t.s("발효", "Ferment"))}</dt>
                                    <dd>{move || rows.with(|r| if r[i].started { format!("{}n", r[i].nights) } else { "—".into() })}</dd>
                                </div>
                                <div>
                                    <dt>{move || tx.with(|t| t.s("점수", "Score"))}</dt>
                                    <dd>{move || rows.with(|r| if r[i].started { r[i].score.to_string() } else { "—".into() })}</dd>
                                </div>
                                <div>
                                    <dt>{move || tx.with(|t| t.s("숙성", "Aging"))}</dt>
                                    <dd>{move || rows.with(|r| if r[i].started { r[i].age_steps.to_string() } else { "—".into() })}</dd>
                                </div>
                                <div>
                                    <dt>{move || tx.with(|t| t.s("판매", "Sale"))}</dt>
                                    <dd>{move || rows.with(|r| brew_money(&r[i], r[i].revenue))}</dd>
                                </div>
                                <div>
                                    <dt>{move || tx.with(|t| t.s("재료", "Ingredients"))}</dt>
                                    <dd>{move || rows.with(|r| brew_money(&r[i], r[i].berry_cost + r[i].yeast_cost))}</dd>
                                </div>
                                <div>
                                    <dt>{move || tx.with(|t| t.s("전력비", "Power bill"))}</dt>
                                    <dd>{move || rows.with(|r| brew_money(&r[i], r[i].power_cost))}</dd>
                                </div>
                            </dl>
                            <div class="notes grow-notes">
                                <p class="fish-pop-note">{move || tx.with(|t| notes(t))}</p>
                                <p>{move || tx.with(|t| t.s(
                                    "이익 = 판매 기본값 − 베리 14 cr×줌 − 효모값 − 전력비. 효모 10 / 슈퍼 20 / 리액터 0. 물·빈 병·기계값은 빼지 않습니다.",
                                    "Profit = sale base − 14 cr per handful − yeast − power. Yeast 10 / super 20 / reactor 0. Water, empty bottle and machine prices stay out.",
                                ))}</p>
                                <p>{move || tx.with(|t| t.s(
                                    "점수: 줌(작음+2·보통+1·덜/과익 0·곰팡이−1, 2줌↑ +1) + 효모 +1 + 물(순수/고품질+1 … 거터−3). 6+=마스터, 5=리저브, 3–4=프로덕션.",
                                    "Score: handfuls (small +2, normal +1, under/over 0, moldy −1, 2+ handfuls +1) + yeast +1 + water (pure/high +1 … gutter −3). 6+=Master, 5=Reserve, 3–4=Production.",
                                ))}</p>
                            </div>
                        </div>
                    }.into_any()
                }}
            </div>
        </section>
    }
}

const GROW_CROP_META: &[(&str, TxText, TxText)] = &[
    (
        "game/grow-dream.png",
        |t| t.s("드림 / 밀 / 악몽 모듈", "Dream / Meal / Nightmare mods"),
        |t| t.s(
            "기본 드림 캡. 중화 모듈이면 식사 캡, 악몽 모듈이면 악몽 캡(성능·효능 패널티).",
            "Base Dream Cap. Neutralizer → Meal Cap; Nightmare module → Nightmare Cap (perf/eff penalties).",
        ),
    ),
    (
        "game/grow-coffee.png",
        |t| t.s("카페인 원료", "Caffeine feedstock"),
        |t| t.s(
            "커피콩 수확. 화학 카페인 알약 라인으로 넘기기 좋습니다.",
            "Coffee bean harvest. Feeds the chemistry caffeine-pill line cleanly.",
        ),
    ),
    (
        "game/grow-kotton.png",
        |t| t.s("섬유 · 직조 모듈", "Fiber · loom module"),
        |t| t.s(
            "기본은 코튼 섬유. 오토룸이 있으면 천으로 바뀌고 성능 −50, 효능 −100.",
            "Base Kotton fiber. Auto loom turns it into fabric (−50 perf, −100 eff).",
        ),
    ),
    (
        "game/grow-bloom.png",
        |t| t.s("양조용 베리 나무", "Brewing berry bush"),
        |t| t.s(
            "블룸베리. 첫 수확에 씨앗 40 cr가 들어가고, 이후 이익은 나무가 남은 뒤 기준입니다.",
            "BloomBerry. First harvest includes the 40 cr seed; later profit assumes the bush stays.",
        ),
    ),
    (
        "game/grow-nutri.png",
        |t| t.s("열매 +1 모듈", "+1 fruit module"),
        |t| t.s(
            "뉴트리프루트. 전용 모듈은 성능/효능 −10에 열매 +1(건강이 낮아도 개수 유지).",
            "Nutrifruit. Its module is −10 perf/eff and +1 fruit (count keeps even at low health).",
        ),
    ),
    (
        "game/grow-filler.png",
        |t| t.s("작음/보통 · 씨앗 없음", "Small/normal · no seeds"),
        |t| t.s(
            "필러위드. 생산 모듈은 효능 −25, 개수 +4 한 번, 씨앗은 돌아오지 않습니다.",
            "Fillerweed. Production module: −25 eff, +4 once, and no seeds return.",
        ),
    ),
    (
        "game/grow-reed.png",
        |t| t.s("필터 모듈", "Filter module"),
        |t| t.s(
            "하이드로리드. 필터 모듈 수만큼 필터가 나오고 효능 −15.",
            "Hydroreed. Filter module count becomes filters, with −15 efficiency.",
        ),
    ),
];

#[component]
fn GrowCropRoster(chosen: RwSignal<Option<usize>>, rows: Memo<Vec<GrowOut>>, help: RwSignal<bool>) -> impl IntoView {
    let tx = use_tx();
    let active = Signal::derive(move || chosen.get().unwrap_or_else(|| rows.with(|r| best_grow(r))));
    view! {
        <section class="panel fish-roster">
            <h3>{move || tx.with(|t| t.s("작물 · 클릭해서 보기", "Crops · click to view"))}</h3>
            <p class="panel-help">{move || tx.with(|t| t.s(
                "작물 아이콘은 수확과 이익을 비교합니다. 도움말은 모듈·건강·전력 팁을 엽니다.",
                "Crop icons compare harvest and profit. Help opens the module, health and power tips.",
            ))}</p>
            <div class="fish-grid" role="list">
                {(0..7).map(|i| {
                    let (icon, tag, _) = GROW_CROP_META[i];
                    view! {
                        <button
                            type="button"
                            class="fish-item"
                            class:on=move || !help.get() && active.get() == i
                            role="listitem"
                            on:click=move |_| { help.set(false); chosen.set(Some(i)); }
                        >
                            <img class="px fish-ico" src=icon width="88" height="50" alt="" />
                            <span class="fish-name">{move || tx.with(|t| crop_name(t, i))}</span>
                            <span class="fish-diet">{move || tx.with(|t| tag(t))}</span>
                            <span class="fish-diet">{move || tx.with(|t| rows.with(|r| grow_profit(t, &r[i])))}</span>
                        </button>
                    }
                }).collect_view()}
                <HelpCard open=help />
            </div>
            <div class="fish-detail" aria-live="polite">
                {move || {
                    if help.get() {
                        return help_blurb(|t| t.s(
                            "아래 팁은 공통 모듈, 작물 전용 모듈, 이익 계산입니다. 작물 아이콘을 누르면 다시 비교로 돌아갑니다.",
                            "The tips below cover shared modules, crop modules and profit. Click a crop icon to go back to the comparison.",
                        )).into_any();
                    }
                    let i = active.get().min(6);
                    let (icon, tag, notes) = GROW_CROP_META[i];
                    let best = rows.with(|r| best_grow(r));
                    view! {
                        <div class="fish-detail-inner grow-unified">
                            <div class="fish-pop-head">
                                <img class="px" src=icon width="112" height="63" alt="" />
                                <div>
                                    <b>{move || tx.with(|t| crop_name(t, i))}</b>
                                    <span>{move || tx.with(|t| tag(t))}</span>
                                    <span class="fish-pop-sub">{move || tx.with(|t| rows.with(|r| grow_note(t, &r[i], i == best)))}</span>
                                </div>
                            </div>
                            <dl class="metrics grow-metrics">
                                <div>
                                    <dt>{move || tx.with(|t| t.s("예상 이익", "Expected profit"))}</dt>
                                    <dd><b class="live">{move || tx.with(|t| rows.with(|r| grow_profit(t, &r[i])))}</b></dd>
                                </div>
                                <div>
                                    <dt>{move || tx.with(|t| t.s("하룻밤", "Per night"))}</dt>
                                    <dd>{move || rows.with(|r| if r[i].stalled { "—".into() } else { cr_text(r[i].per_night) })}</dd>
                                </div>
                                <div>
                                    <dt>{move || tx.with(|t| t.s("수확", "Harvest"))}</dt>
                                    <dd>{move || tx.with(|t| rows.with(|r| grow_harvest(t, &r[i])))}</dd>
                                </div>
                                <div>
                                    <dt>{move || tx.with(|t| t.s("밤", "Nights"))}</dt>
                                    <dd>{move || tx.with(|t| rows.with(|r| grow_nights_label(t, &r[i])))}</dd>
                                </div>
                                <div>
                                    <dt>{move || tx.with(|t| t.s("작업", "Work"))}</dt>
                                    <dd>{move || rows.with(|r| format!("{}/n", r[i].speed))}</dd>
                                </div>
                                <div>
                                    <dt>{move || tx.with(|t| t.s("판매", "Sale"))}</dt>
                                    <dd>{move || rows.with(|r| if r[i].stalled { "—".into() } else { cr_text(r[i].revenue) })}</dd>
                                </div>
                                <div>
                                    <dt>{move || tx.with(|t| t.s("씨앗", "Seed"))}</dt>
                                    <dd>{move || rows.with(|r| if r[i].stalled { "—".into() } else { cr_text(r[i].seed_back - r[i].seed_cost) })}</dd>
                                </div>
                                <div>
                                    <dt>{move || tx.with(|t| t.s("물", "Water"))}</dt>
                                    <dd>{move || rows.with(|r| grow_water_label(&r[i]))}</dd>
                                </div>
                                <div>
                                    <dt>{move || tx.with(|t| t.s("전력", "Power"))}</dt>
                                    <dd>{move || rows.with(|r| grow_power_label(&r[i]))}</dd>
                                </div>
                                <div>
                                    <dt>{move || tx.with(|t| t.s("전력비", "Power bill"))}</dt>
                                    <dd>{move || rows.with(|r| if r[i].stalled { "—".into() } else { cr_text(r[i].power_cost) })}</dd>
                                </div>
                            </dl>
                            <div class="notes grow-notes">
                                <p class="fish-pop-note">{move || tx.with(|t| notes(t))}</p>
                                <p>{move || tx.with(|t| t.s(
                                    "이익 = 판매 기본값 + 돌아올 씨앗 기대값 − 심은 씨앗 − 전력비. 물(mL)과 기계 값 300 cr는 이익에서 빼지 않습니다.",
                                    "Profit = sale base + expected returned seeds − planted seed − power. Water (mL) and the 300 cr machine stay out of profit.",
                                ))}</p>
                                <p>{move || tx.with(|t| t.s(
                                    "블룸베리 이익은 나무가 남은 뒤 수확 기준입니다. 첫 수확에는 씨앗 40 cr가 들어 있습니다.",
                                    "BloomBerry profit is a later harvest after the bush stays. The first harvest includes the 40 cr seed.",
                                ))}</p>
                            </div>
                        </div>
                    }.into_any()
                }}
            </div>
        </section>
    }
}

fn brew_tip_page() -> impl IntoView {
    tip_page(vec![
        (
            |t| t.s("사용법", "How to use"),
            vec![
                |t| t.s(
                    "확대경으로 베리 상태를 본 뒤 병에 넣고, 749 mL 이상이 되도록 물을 채웁니다. 물 배급 한 통은 750 mL입니다.",
                    "Check berries with a magnifying glass, put them in the bottle, and fill to at least 749 mL. One water ration is 750 mL.",
                ),
                |t| t.s(
                    "효모 아이콘을 누르면 그 효모의 이익이 열립니다. 도움말 카드를 다시 누르거나 효모를 고르면 비교로 돌아갑니다.",
                    "Click a yeast icon to open that yeast's profit. Click Help again, or pick a yeast, to return to the comparison.",
                ),
                |t| t.s(
                    "같은 재료로 나란히 담그면 판매와 재료값이 병 수만큼 곱해집니다.",
                    "Parallel bottles multiply the sale and the ingredient cost.",
                ),
            ],
        ),
        (
            |t| t.s("이익", "Profit"),
            vec![
                |t| t.s(
                    "이익 = 판매 기본값 − 베리 14 cr×줌 − 효모값 − 전력비. 효모 10 / 슈퍼 20 / 리액터 0. 물·빈 병·기계값은 빼지 않습니다.",
                    "Profit = sale base − 14 cr per handful − yeast − power. Yeast 10 / super 20 / reactor 0. Water, empty bottle and machine prices stay out.",
                ),
                |t| t.s(
                    "합성 효모는 항상 Gloomberry Wine으로 고정됩니다. 위키에 가격이 없어 단가는 직접 넣으세요.",
                    "Synthetic yeast always locks to Gloomberry Wine. The wiki lists no price — set the synthetic cost yourself.",
                ),
            ],
        ),
        (
            |t| t.s("점수", "Score"),
            vec![
                |t| t.s(
                    "점수: 줌(작음+2·보통+1·덜/과익 0·곰팡이−1, 2줌↑ +1) + 효모 +1 + 물(순수/고품질+1 … 거터−3). 6+=마스터, 5=리저브, 3–4=프로덕션.",
                    "Score: handfuls (small +2, normal +1, under/over 0, moldy −1, 2+ handfuls +1) + yeast +1 + water (pure/high +1 … gutter −3). 6+=Master, 5=Reserve, 3–4=Production.",
                ),
            ],
        ),
        (
            |t| t.s("숙성과 전력", "Aging and power"),
            vec![
                |t| t.s(
                    "발효가 끝난 뒤 병이 앉아 있는 밤. 1밤마다 기본값 +3.",
                    "Nights the finished bottle sits. Each night adds 3 to the base value.",
                ),
                |t| t.s(
                    "에이지웰 0이면 선반입니다. 1 이상이면 그 밤을 에이지웰에서 보냅니다. 전력은 기계마다 한 번입니다.",
                    "0 AgeWells is a shelf. 1 or more spends those nights in an AgeWell. Power is once per machine.",
                ),
                |t| t.s(
                    "에이지웰 품질 125마다 하룻밤에 숙성이 1단 더 붙습니다. 성능과 효능이 기본 24 kJ를 줄입니다. 최소 1 kJ.",
                    "Each 125 AgeWell quality adds one more aging step per night. Performance and efficiency cut the 24 kJ base. The floor is 1 kJ.",
                ),
                |t| t.s(
                    "전류 변환기 기본 1.5. 발효 자체는 전력을 쓰지 않습니다.",
                    "A current converter starts at 1.5. Fermentation itself uses no power.",
                ),
            ],
        ),
    ])
}

fn grow_tip_page() -> impl IntoView {
    tip_page(vec![
        (
            |t| t.s("사용법", "How to use"),
            vec![
                |t| t.s(
                    "성능·효능·품질은 모든 기계에 더하는 공통 모듈입니다. 전용 모듈 개수는 그 작물의 밤·전력·수확에만 더해집니다.",
                    "Performance, efficiency and quality are shared modules on every machine. Specialist counts change nights, power and harvest for that crop only.",
                ),
                |t| t.s(
                    "작물 아이콘을 누르면 그 수확이 열립니다. 도움말 카드를 다시 누르거나 작물을 고르면 비교로 돌아갑니다.",
                    "Click a crop icon to open that harvest. Click Help again, or pick a crop, to return to the comparison.",
                ),
            ],
        ),
        (
            |t| t.s("공통 모듈", "Shared modules"),
            vec![
                |t| t.s("성능은 모듈 %를 합친 값입니다. 양수 25마다 작업이 1 오릅니다.", "Performance is the sum of the module percents. Each +25 adds 1 work."),
                |t| t.s("효능은 전력에 씁니다. 100이면 하룻밤 1 kJ까지 내려갑니다.", "Efficiency changes power. 100 brings a night down to 1 kJ."),
                |t| t.s("품질은 절반을 버린 뒤 개수에 곱합니다. 0.5는 올려 셉니다.", "Quality keeps half, truncates it, then applies it to the count. Halves round away from zero."),
                |t| t.s("같은 기계가 나란히 돌면 수확, 물, 전력, 이익이 그 배수입니다.", "Parallel machines multiply harvest, water, power and profit."),
                |t| t.s("양분이 범위를 벗어나면 건강이 깎입니다. 모자라면 작업 1점당 1, 넘치면 0.5. 그 결과를 건강에 넣습니다.", "Nutrients outside the crop range cut health: 1 per work point when short, 0.5 when over. Type that result into Health."),
                |t| t.s("전류 변환기 기본 1.5. 전자 부품 하나마다 0.1씩 내려가고, 최대 5개입니다.", "A current converter starts at 1.5. Each electronic part takes off 0.1, up to 5."),
            ],
        ),
        (
            |t| t.s("작물 모듈", "Crop modules"),
            vec![
                |t| t.s("중화는 드림 캡 기계만. 1개당 성능 +15, 효능 +15, 캡 +2, 식사 캡.", "Neutralizer is Dream Cap machines only. Each is performance +15, efficiency +15, +2 caps, and Meal Caps."),
                |t| t.s("악몽은 드림 캡 기계만. 1개당 성능 -33, 효능 -50. 중화 모듈이 있으면 식사 캡이 이깁니다.", "Nightmare is Dream Cap machines only. Each is performance -33 and efficiency -50. A neutralizer makes Meal Caps instead."),
                |t| t.s("직조는 코튼 기계만. 1개당 성능 -50, 효능 -100. 천은 하나면 바뀝니다.", "Auto loom is Kotton machines only. Each is performance -50 and efficiency -100. One is enough to make fabric."),
                |t| t.s("뉴트리프루트는 1개당 성능 -10, 효능 -10, 열매 +1.", "Nutrifruit: each module is performance -10, efficiency -10 and +1 fruit."),
                |t| t.s("필러위드 생산 모듈은 1개당 효능 -25. 개수 +4는 한 번이고 씨앗은 안 돌아옵니다.", "Fillerweed production: each is efficiency -25. The +4 count happens once, and no seeds come back."),
                |t| t.s("하이드로리드는 1개당 효능 -15. 필터 개수는 이 모듈 수입니다.", "Hydroreed: each is efficiency -15. Filter count is this module count."),
                |t| t.s("커피콩 수확은 화학 카페인 알약 라인으로 넘기기 좋습니다.", "Coffee bean harvest feeds the chemistry caffeine-pill line cleanly."),
            ],
        ),
        (
            |t| t.s("이익", "Profit"),
            vec![
                |t| t.s(
                    "이익 = 판매 기본값 + 돌아올 씨앗 기대값 − 심은 씨앗 − 전력비. 물(mL)과 기계 값 300 cr는 이익에서 빼지 않습니다.",
                    "Profit = sale base + expected returned seeds − planted seed − power. Water (mL) and the 300 cr machine stay out of profit.",
                ),
                |t| t.s(
                    "블룸베리 이익은 나무가 남은 뒤 수확 기준입니다. 첫 수확에는 씨앗 40 cr가 들어 있습니다.",
                    "BloomBerry profit is a later harvest after the bush stays. The first harvest includes the 40 cr seed.",
                ),
            ],
        ),
    ])
}

#[component]
fn BrewPage() -> impl IntoView {
    let tx = use_tx();
    let small = RwSignal::new(0.0);
    let normal = RwSignal::new(2.0);
    let plain = RwSignal::new(0.0);
    let moldy = RwSignal::new(0.0);
    let water = RwSignal::new("pure".to_string());
    let bottles = RwSignal::new(1.0);
    let age_nights = RwSignal::new(0.0);
    let racks = RwSignal::new(0.0);
    let age_qual = RwSignal::new(0.0);
    let age_perf = RwSignal::new(0.0);
    let age_eff = RwSignal::new(0.0);
    let power_cr = RwSignal::new(1.5);
    let synthetic_cr = RwSignal::new(0.0);
    let rows = Memo::new(move |_| {
        let input = BrewIn {
            small: small.get() as i64,
            normal: normal.get() as i64,
            plain: plain.get() as i64,
            moldy: moldy.get() as i64,
            yeast: BrewYeast::None,
            water: water_of(&water.get()),
            bottles: bottles.get() as i64,
            age_nights: age_nights.get() as i64,
            racks: racks.get() as i64,
            age_qual: age_qual.get() as i64,
            age_perf: age_perf.get() as i64,
            age_eff: age_eff.get() as i64,
            cr_per_kj: power_cr.get(),
            synthetic_cr: synthetic_cr.get(),
        };
        (0..5).map(|i| {
            let mut b = input;
            b.yeast = yeast_of(i);
            brew(&b)
        }).collect::<Vec<_>>()
    });
    let chosen = RwSignal::new(None::<usize>);
    let help = RwSignal::new(false);
    let handful: TxText = |t| t.s("줌", "");
    let none_unit: TxText = |t| t.s("개", "");
    let nights_unit: TxText = |t| t.s("밤", "");
    let pct: TxText = |t| t.s("%", "%");
    let cr_unit: TxText = |t| t.s("cr/kJ", "cr/kJ");
    let cr_only: TxText = |t| t.s("cr", "cr");
    let hint_age: TxText = |t| t.s("발효가 끝난 뒤 병이 앉아 있는 밤. 1밤마다 기본값 +3.", "Nights the finished bottle sits. Each night adds 3 to the base value.");
    let hint_rack: TxText = |t| t.s("0이면 선반입니다. 1 이상이면 그 밤을 에이지웰에서 보냅니다. 전력은 기계마다 한 번입니다.", "0 is a shelf. 1 or more spends those nights in an AgeWell. Power is once per machine.");
    let hint_synth: TxText = |t| t.s("합성 효모 항목에 가격이 없어서 0입니다. 아는 값으로 바꾸세요.", "The synthetic yeast page lists no price, so this is 0. Change it if you know the price.");
    view! {
        <header>
            <div class="title-row">
                <img class="px title-ico" src="game/wine-berry.png" width="48" height="48" alt="" />
                <h1>{move || tx.with(|t| t.s("양조", "Brewing"))}</h1>
            </div>
        </header>
        <div class="product brew">
            <BrewYeastRoster chosen=chosen rows=rows help=help />

            <div style:display=move || if help.get() { "none" } else { "block" }>
            <section class="panel">
                <h3>{move || tx.with(|t| t.s("설정", "Settings"))}</h3>
                <p class="panel-help">{move || tx.with(|t| t.s(
                    "확대경으로 베리 상태를 본 뒤 병에 넣고, 749 mL 이상이 되도록 물을 채웁니다. 물 배급 한 통은 750 mL입니다.",
                    "Check berries with a magnifying glass, put them in the bottle, and fill to at least 749 mL. One water ration is 750 mL.",
                ))}</p>
                <div class="fields">
                    <Field label=|t| t.s("작은 베리", "Small berries") value=small unit=handful max=40.0 />
                    <Field label=|t| t.s("보통 베리", "Normal berries") value=normal unit=handful max=40.0 />
                    <Field label=|t| t.s("덜/너무 익음", "Under or over") value=plain unit=handful max=40.0 />
                    <Field label=|t| t.s("곰팡이", "Moldy") value=moldy unit=handful max=40.0 />
                    <Field label=|t| t.s("병 수", "Bottles") value=bottles unit=none_unit max=24.0 hint=|t| t.s("같은 재료로 나란히 담그면 판매와 재료값이 그 배수입니다.", "Parallel bottles multiply the sale and the ingredient cost.") />
                    <Field label=|t| t.s("숙성", "Aging") value=age_nights unit=nights_unit max=365.0 hint=hint_age />
                    <Field label=|t| t.t("agewell") value=racks unit=none_unit max=9.0 hint=hint_rack />
                    <Field label=|t| t.s("에이지웰 품질", "AgeWell quality") value=age_qual unit=pct min=-400.0 max=800.0 signed=true hint=|t| t.s("125마다 하룻밤에 숙성이 1단 더 붙습니다.", "Each 125 adds one more aging step per night.") />
                    <Field label=|t| t.s("에이지웰 성능", "AgeWell performance") value=age_perf unit=pct min=-400.0 max=800.0 signed=true />
                    <Field label=|t| t.s("에이지웰 효능", "AgeWell efficiency") value=age_eff unit=pct min=-400.0 max=800.0 signed=true hint=|t| t.s("성능과 효능이 기본 24 kJ를 줄입니다. 최소 1 kJ.", "Performance and efficiency cut the 24 kJ base. The floor is 1 kJ.") />
                    <Field label=|t| t.s("전력 단가", "Power price") value=power_cr unit=cr_unit max=20.0 hint=|t| t.s("전류 변환기 기본 1.5. 발효 자체는 전력을 쓰지 않습니다.", "A current converter starts at 1.5. Fermentation itself uses no power.") />
                    <Field label=|t| t.s("합성 효모 가격", "Synthetic yeast price") value=synthetic_cr unit=cr_only max=500.0 hint=hint_synth />
                </div>
                <div class="segment water" role="list">
                    {["pure", "high", "base", "ghost", "rust", "gutter"].into_iter().map(|code| {
                        let set_code = code.to_string();
                        let on_code = set_code.clone();
                        view! {
                            <button type="button" class="seg" class:on=move || water.get() == on_code
                                on:click=move |_| water.set(set_code.clone())>
                                <span class="seg-name">{move || tx.with(|t| match code {
                                    "pure" => t.t("pure_water"),
                                    "high" => t.t("high_water"),
                                    "base" => t.t("basewater"),
                                    "ghost" => t.t("ghostwater"),
                                    "rust" => t.t("rustwater"),
                                    _ => t.t("gutterflow"),
                                })}</span>
                            </button>
                        }
                    }).collect_view()}
                </div>
            </section>
            </div>
            <div style:display=move || if help.get() { "block" } else { "none" }>
                {brew_tip_page()}
            </div>
        </div>
    }
}

fn cr_text(v: f64) -> String {
    let r = (v * 10.0).round() / 10.0;
    if (r - r.round()).abs() < 1e-9 {
        format!("{} cr", r.round() as i64)
    } else {
        format!("{r:.1} cr")
    }
}

fn crop_of(i: usize) -> GrowCrop {
    match i {
        1 => GrowCrop::Coffee,
        2 => GrowCrop::Kotton,
        3 => GrowCrop::Bloom,
        4 => GrowCrop::Nutri,
        5 => GrowCrop::Filler,
        6 => GrowCrop::Reed,
        _ => GrowCrop::Dream,
    }
}

fn crop_name(t: &Tx, i: usize) -> String {
    match i {
        0 => t.t("dream_cap"),
        1 => t.t("coffee_bean"),
        2 => t.t("kotton_seed"),
        3 => t.t("bloomberry"),
        4 => t.t("nutrifruit"),
        5 => t.t("fillerweed"),
        _ => t.t("hydroreed_seed"),
    }
}

fn grow_name(t: &Tx, k: GrowKind) -> String {
    match k {
        GrowKind::Dream => t.t("dream_cap"),
        GrowKind::Meal => t.s("식사 캡", "Meal Cap"),
        GrowKind::Nightmare => t.t("nightmare_cap"),
        GrowKind::Coffee => t.t("coffee_bean"),
        GrowKind::Fiber => t.t("kotton_fiber"),
        GrowKind::Fabric => t.t("kotton"),
        GrowKind::Berry => t.t("bloomberry"),
        GrowKind::Nutri => t.t("nutrifruit"),
        GrowKind::Filler => t.t("fillerweed"),
        GrowKind::Filter => t.t("hydroreed_filter"),
    }
}

fn grow_harvest(t: &Tx, o: &GrowOut) -> String {
    if o.stalled {
        return t.s("끝나지 않음", "does not finish");
    }
    let name = grow_name(t, o.kind);
    let body = if o.count <= 0 {
        t.s("0개", "0")
    } else if o.kind == GrowKind::Filler {
        t.s(&format!("작음 {}, 보통 {}", o.small, o.normal), &format!("{} small, {} normal", o.small, o.normal))
    } else if o.huge == o.count {
        t.s(&format!("아주 큼 {}", o.huge), &format!("{} huge", o.huge))
    } else if o.large == o.count {
        t.s(&format!("큼 {}", o.large), &format!("{} large", o.large))
    } else if o.small == o.count {
        t.s(&format!("작음 {}", o.small), &format!("{} small", o.small))
    } else if o.normal == o.count {
        format!("{}", o.normal)
    } else {
        let mut parts = Vec::new();
        if o.huge > 0 {
            parts.push(t.s(&format!("아주 큼 {}", o.huge), &format!("huge {}", o.huge)));
        }
        if o.large > 0 {
            parts.push(t.s(&format!("큼 {}", o.large), &format!("large {}", o.large)));
        }
        if o.normal > 0 {
            parts.push(t.s(&format!("보통 {}", o.normal), &format!("normal {}", o.normal)));
        }
        if o.small > 0 {
            parts.push(t.s(&format!("작음 {}", o.small), &format!("small {}", o.small)));
        }
        parts.join(", ")
    };
    let one = format!("{name} {body}");
    if o.machines <= 1 {
        one
    } else {
        let total = o.count * o.machines;
        t.s(
            &format!("{one} × {}대 = {total}", o.machines),
            &format!("{one} × {} machines = {total}", o.machines),
        )
    }
}

fn grow_cycles(o: &GrowOut) -> i64 {
    if o.stalled {
        0
    } else if o.nights != o.nights_next {
        o.nights_next
    } else {
        o.nights
    }
}

fn grow_profit(t: &Tx, o: &GrowOut) -> String {
    if o.stalled {
        return t.s("없음", "none");
    }
    if o.kind == GrowKind::Berry {
        t.s(
            &format!("{} (첫 {})", cr_text(o.profit), cr_text(o.first_profit)),
            &format!("{} (first {})", cr_text(o.profit), cr_text(o.first_profit)),
        )
    } else {
        cr_text(o.profit)
    }
}

fn best_grow(rows: &[GrowOut]) -> usize {
    let mut best = 0usize;
    for i in 1..rows.len() {
        let score = |o: &GrowOut| if o.stalled { f64::NEG_INFINITY } else { o.profit };
        if score(&rows[i]) > score(&rows[best]) {
            best = i;
        }
    }
    best
}

fn grow_note(t: &Tx, o: &GrowOut, is_best: bool) -> String {
    if o.stalled {
        return t.s("이 값이면 수확이 끝나지 않습니다.", "It does not finish at these numbers.");
    }
    if is_best {
        t.s("이 기계에서 예상 이익이 가장 큽니다.", "Highest expected profit on this machine.")
    } else {
        t.s("고른 작물입니다.", "The crop you selected.")
    }
}

fn grow_nights_label(t: &Tx, o: &GrowOut) -> String {
    if o.stalled {
        t.s("안 끝남", "never")
    } else if o.nights != o.nights_next {
        t.s(
            &format!("{} → {}", o.nights, o.nights_next),
            &format!("{} → {}", o.nights, o.nights_next),
        )
    } else {
        format!("{}", o.nights)
    }
}

fn grow_water_label(o: &GrowOut) -> String {
    if o.stalled {
        return format!("{} mL/night", o.ml_night);
    }
    let cycles = grow_cycles(o);
    let total = o.ml_night * cycles * o.machines.max(0);
    format!("{}×{} = {} mL", o.ml_night, cycles, total)
}

fn grow_power_label(o: &GrowOut) -> String {
    if o.stalled {
        return format!("{} kJ/night", o.kj_night);
    }
    let cycles = grow_cycles(o);
    let kj = o.kj_night * cycles * o.machines.max(0);
    format!("{}×{} = {} kJ", o.kj_night, cycles, kj)
}

#[component]
fn GrowPage() -> impl IntoView {
    let tx = use_tx();
    let perf = RwSignal::new(0.0);
    let eff = RwSignal::new(0.0);
    let qual = RwSignal::new(0.0);
    let machines = RwSignal::new(1.0);
    let health = RwSignal::new(100.0);
    let power_cr = RwSignal::new(1.5);
    let neutralizer = RwSignal::new(0.0);
    let nightmare = RwSignal::new(0.0);
    let loom = RwSignal::new(0.0);
    let nutri_mod = RwSignal::new(0.0);
    let filler_prod = RwSignal::new(0.0);
    let filters = RwSignal::new(0.0);
    let rows = Memo::new(move |_| {
        let input = GrowIn {
            crop: GrowCrop::Dream,
            perf: perf.get() as i64,
            eff: eff.get() as i64,
            qual: qual.get() as i64,
            machines: machines.get() as i64,
            health: health.get() as i64,
            neutralizer: neutralizer.get() as i64,
            nightmare: nightmare.get() as i64,
            loom: loom.get() as i64,
            nutri_mod: nutri_mod.get() as i64,
            filler_prod: filler_prod.get() as i64,
            filters: filters.get() as i64,
            cr_per_kj: power_cr.get(),
        };
        (0..7).map(|i| {
            let mut g = input;
            g.crop = crop_of(i);
            grow(&g)
        }).collect::<Vec<_>>()
    });
    let chosen = RwSignal::new(None::<usize>);
    let help = RwSignal::new(false);
    let pct: TxText = |t| t.s("%", "%");
    let none: TxText = |t| t.s("개", "");
    let cr_unit: TxText = |t| t.s("cr/kJ", "cr/kJ");
    let hint_perf: TxText = |t| t.s("모듈 %를 합친 값. 양수 25마다 작업이 1 오릅니다.", "Sum of the module percents. Each +25 adds 1 work.");
    let hint_eff: TxText = |t| t.s("전력에 씁니다. 100이면 하룻밤 1 kJ까지 내려갑니다.", "This changes power. 100 brings a night down to 1 kJ.");
    let hint_qual: TxText = |t| t.s("절반을 버린 뒤 개수에 곱합니다. 0.5는 올려 셉니다.", "Half is kept, truncated, then applied to the count. Halves round away from zero.");
    let hint_mach: TxText = |t| t.s("같은 기계가 나란히 돌면 수확, 물, 전력, 이익이 그 배수입니다.", "Parallel machines multiply harvest, water, power and profit.");
    let hint_health: TxText = |t| t.s("양분이 범위를 벗어나면 건강이 깎입니다. 모자라면 작업 1점당 1, 넘치면 0.5. 그 결과를 여기 넣습니다.", "Nutrients outside the crop range cut health: 1 per work point when short, 0.5 when over. Type that result here.");
    let hint_power: TxText = |t| t.s("전류 변환기 기본 1.5. 전자 부품 하나마다 0.1씩 내려가고, 최대 5개입니다.", "A current converter starts at 1.5. Each electronic part takes off 0.1, up to 5.");
    let hint_neu: TxText = |t| t.s("드림 캡 기계만. 1개당 성능 +15, 효능 +15, 캡 +2, 식사 캡.", "Dream Cap machines only. Each is performance +15, efficiency +15, +2 caps, and Meal Caps.");
    let hint_night: TxText = |t| t.s("드림 캡 기계만. 1개당 성능 -33, 효능 -50. 중화 모듈이 있으면 식사 캡이 이깁니다.", "Dream Cap machines only. Each is performance -33 and efficiency -50. A neutralizer makes Meal Caps instead.");
    let hint_loom: TxText = |t| t.s("코튼 기계만. 1개당 성능 -50, 효능 -100. 천은 하나면 바뀝니다.", "Kotton machines only. Each is performance -50 and efficiency -100. One is enough to make fabric.");
    let hint_nutri: TxText = |t| t.s("뉴트리프루트 기계만. 1개당 성능 -10, 효능 -10, 열매 +1.", "Nutrifruit machines only. Each is performance -10, efficiency -10 and +1 fruit.");
    let hint_fill: TxText = |t| t.s("필러위드 기계만. 1개당 효능 -25. 개수 +4는 한 번이고 씨앗은 안 돌아옵니다.", "Fillerweed machines only. Each is efficiency -25. The +4 count happens once, and no seeds come back.");
    let hint_filter: TxText = |t| t.s("하이드로리드 기계만. 1개당 효능 -15. 필터 개수는 이 모듈 수입니다.", "Hydroreed machines only. Each is efficiency -15. Filter count is this module count.");
    view! {
        <header>
            <div class="title-row">
                <img class="px title-ico" src="game/hydroponic.png" width="40" height="52" alt="" />
                <h1>{move || tx.with(|t| t.s("수경 재배", "Hydroponics"))}</h1>
            </div>
        </header>
        <div class="product brew">
            <GrowCropRoster chosen=chosen rows=rows help=help />

            <div style:display=move || if help.get() { "none" } else { "block" }>
            <section class="panel">
                <h3>{move || tx.with(|t| t.s("설정", "Settings"))}</h3>
                <p class="panel-help">{move || tx.with(|t| t.s(
                    "성능·효능·품질은 모든 기계에 더하는 공통 모듈입니다. 아래 전용 모듈 개수는 그 작물의 밤·전력·수확에만 더해집니다.",
                    "Performance, efficiency and quality are shared modules on every machine. The specialist counts below change nights, power and harvest for that crop only.",
                ))}</p>
                <div class="fields">
                    <Field label=|t| t.s("성능", "Performance") value=perf unit=pct min=-400.0 max=800.0 signed=true hint=hint_perf />
                    <Field label=|t| t.s("효능", "Efficiency") value=eff unit=pct min=-400.0 max=800.0 signed=true hint=hint_eff />
                    <Field label=|t| t.s("품질", "Quality") value=qual unit=pct min=-400.0 max=800.0 signed=true hint=hint_qual />
                    <Field label=|t| t.s("기계", "Machines") value=machines unit=none max=99.0 hint=hint_mach />
                    <Field label=|t| t.s("건강", "Health") value=health unit=pct max=100.0 hint=hint_health />
                    <Field label=|t| t.s("전력 단가", "Power price") value=power_cr unit=cr_unit max=20.0 hint=hint_power />
                    <Field label=|t| t.s("중화", "Neutralizer") value=neutralizer unit=none max=20.0 hint=hint_neu />
                    <Field label=|t| t.s("악몽", "Nightmare") value=nightmare unit=none max=20.0 hint=hint_night />
                    <Field label=|t| t.s("직조", "Auto loom") value=loom unit=none max=20.0 hint=hint_loom />
                    <Field label=|t| t.t("nutrifruit") value=nutri_mod unit=none max=20.0 hint=hint_nutri />
                    <Field label=|t| t.s("생산", "Production") value=filler_prod unit=none max=20.0 hint=hint_fill />
                    <Field label=|t| t.s("필터", "Filter") value=filters unit=none max=20.0 hint=hint_filter />
                </div>
            </section>
            </div>
            <div style:display=move || if help.get() { "block" } else { "none" }>
                {grow_tip_page()}
            </div>
        </div>
    }
}

// ───────────── 제품별 페이지 ─────────────

const OPT_COUNT: TxText = |t| t.s("개", "");

#[component]
fn DreamPage(equip: Memo<Equip>) -> impl IntoView {
    let tx = use_tx();
    let small = RwSignal::new(0.0);
    let normal = RwSignal::new(3.0);
    let large = RwSignal::new(0.0);
    let weight = RwSignal::new(0.0);
    let mush = RwSignal::new(0.0);
    let prot = RwSignal::new(0.0);
    let extract = RwSignal::new(0.0);
    let portion = RwSignal::new(false);
    let out = Memo::new(move |_| dream(&DreamIn {
        small: small.get(),
        normal: normal.get(),
        large: large.get(),
        weight_g: weight.get(),
        mush_measured: mush.get(),
        protein_measured: prot.get(),
        extract_measured: extract.get(),
        portion: portion.get(),
    }, &equip.get(), &tx.get()));
    let inputs = view! {
        <p class="panel-help">{move || tx.with(|t| t.s("크기를 섞어 넣습니다. 빈 칸은 0입니다.", "Mix the sizes. An empty field counts as 0."))}</p>
        <div class="fields">
            <Field label=|t| t.s("작음", "Small") value=small unit=OPT_COUNT hint=|t| t.s("집어 든 캡 머시 14.4 mL (손실 전). 기준 17.2에 생산 +2 mL, 허약 −25%.", "Picked-up cap is 14.4 mL before blender loss. Base 17.2, then production +2 mL and Weak −25%.") />
            <Field label=|t| t.s("보통", "Normal") value=normal unit=OPT_COUNT hint=|t| t.s("집어 든 캡 머시 22.0 mL (손실 전). 3개·모듈 0이면 42.9 mL.", "Picked-up cap is 22.0 mL before blender loss. 3 caps with 0 modules is 42.9 mL.") />
            <Field label=|t| t.s("큼", "Large") value=large unit=OPT_COUNT hint=|t| t.s("집어 든 캡 머시 48.8 mL (손실 전). 기준 63.1에 생산 +2 mL, 허약 −25%.", "Picked-up cap is 48.8 mL before blender loss. Base 63.1, then production +2 mL and Weak −25%.") />
            <Field label=|t| tr!(t, "{} 실측", "Measured {}", t.t("dream_extract")) value=extract unit=|_| "mL".into()
                hint=|t| t.s("0이면 머시의 50%입니다. DNA를 바꾼 캡은 가열 후 스캔한 추출물 mL를 넣으세요.", "0 uses 50% of the mush. For a DNA-edited cap, enter the extract mL scanned after heating.") />
        </div>
        <details class="fold">
            <summary>{move || tx.with(|t| t.s("무게와 머시 실측", "Weight and measured mush"))}</summary>
            <div class="fields">
                <Field label=|t| t.s("총 무게", "Total weight") value=weight unit=|_| "g".into()
                    hint=|t| t.s("아이템 툴팁에 적힌 무게를 합친 값입니다. 넣으면 크기 대신 이 무게로 추정하고, 1 g당 0.84 mL입니다.", "This is the tooltip weights added together. If you enter it, the estimate uses weight instead of size, at 0.84 mL per gram.") />
                <Field label=|t| tr!(t, "{} 실측", "Measured {}", t.t("dream_mush")) value=mush unit=|_| "mL".into()
                    hint=|t| tr!(t, "{}의 '{}' 줄 값 — 용기 총량 아님. 입력 시 이 값으로 계산", "The '{}' line on the {} — not the container total. Used when entered",
                        if t.ko() { t.t("scanner") } else { t.t("dream_mush") }, if t.ko() { t.t("dream_mush") } else { t.t("scanner") }) />
                <Field label=|t| tr!(t, "{} 실측", "Measured {}", t.t("protein")) value=prot unit=|_| "mL".into()
                    hint=|t| t.s("0으로 두면 추정치를 씁니다.", "Leave 0 to use the estimate.") />
            </div>
            <label class="check">
                <input type="checkbox" prop:checked=move || portion.get() on:change=move |_| portion.update(|p| *p = !*p) />
                <span>{move || tx.with(|t| tr!(t, "{} 절약: {}를 25 mL씩 나누어 넣기 (소모되지 않음)", "Save {}: add {} 25 mL at a time (it is not used up)", t.t("alcohol"), t.t("mush")))}</span>
            </label>
        </details>
    }.into_any();
    view! {
        <ProductLayout title=|t| format!("① {}", t.t("dream_dust")) temp=|t| t.s("40~49°C · 50°C 금지", "40–49°C · never 50°C") out=out inputs=inputs icon="game/vial-dream.png" />
    }
}

#[component]
fn NightPage(equip: Memo<Equip>) -> impl IntoView {
    let tx = use_tx();
    let count = RwSignal::new(2.0);
    let mush = RwSignal::new(0.0);
    let prot = RwSignal::new(0.0);
    let out = Memo::new(move |_| nightmare(&NightIn {
        count: count.get(), mush_measured: mush.get(), protein_measured: prot.get(),
    }, &equip.get(), &tx.get()));
    let inputs = view! {
        <div class="fields">
            <Field label=|t| tr!(t, "{} 개수", "{} count", t.t("nightmare_cap")) value=count unit=OPT_COUNT
                hint=|t| t.s("집어 든 캡 머시 15.0 mL (손실 전). 기준 18 mL에 생산 +2 mL, 허약 −25%.", "Picked-up cap is 15.0 mL before blender loss. Base 18 mL, then production +2 mL and Weak −25%.") />
        </div>
        <details class="fold">
            <summary>{move || tx.with(|t| t.s("실측", "Measured"))}</summary>
            <div class="fields">
                <Field label=|t| tr!(t, "{} 실측", "Measured {}", t.t("nightmare_mush")) value=mush unit=|_| "mL".into()
                    hint=|t| tr!(t, "{}의 '{}' 줄 값 — 용기 총량 아님", "The '{}' line on the {} — not the container total",
                        if t.ko() { t.t("scanner") } else { t.t("nightmare_mush") }, if t.ko() { t.t("nightmare_mush") } else { t.t("scanner") }) />
                <Field label=|t| tr!(t, "{} 실측", "Measured {}", t.t("protein")) value=prot unit=|_| "mL".into()
                    hint=|t| t.s("0으로 두면 추정치를 씁니다.", "Leave 0 to use the estimate.") />
            </div>
        </details>
    }.into_any();
    view! {
        <ProductLayout title=|t| format!("② {}", t.t("nightmare_dust"))
            temp=|t| tr!(t, "40~49°C · {} 50°C부터 분해", "40–49°C · {} breaks down from 50°C", t.t("extract")) out=out inputs=inputs icon="game/vial-nightmare.png" />
    }
}

#[component]
fn CafPage(equip: Memo<Equip>) -> impl IntoView {
    let tx = use_tx();
    let count = RwSignal::new(2.0);
    let weight = RwSignal::new(0.0);
    let mush = RwSignal::new(0.0);
    let fat = RwSignal::new(0.0);
    let prot = RwSignal::new(0.0);
    let out = Memo::new(move |_| caffeine(&CafIn {
        count: count.get(), weight_g: weight.get(), mush_measured: mush.get(), fat_measured: fat.get(), protein_measured: prot.get(),
    }, &equip.get(), &tx.get()));
    let inputs = view! {
        <div class="fields">
            <Field label=|t| tr!(t, "{} 개수", "{} count", t.t("coffee_bean")) value=count unit=OPT_COUNT
                hint=|t| t.s("집어 든 콩은 머시 44.8 mL, 카페인 8.0 mL (손실 전). 기준 25.8 / 4.4에 생산 +10 / +2 mL, 강함 +25%.", "Picked-up bean is 44.8 mL mush and 8.0 mL caffeine before blender loss. Base 25.8 / 4.4, then production +10 / +2 mL and Potent +25%.") />
        </div>
        <details class="fold">
            <summary>{move || tx.with(|t| t.s("무게와 실측", "Weight and measured"))}</summary>
            <div class="fields">
                <Field label=|t| t.s("총 무게", "Total weight") value=weight unit=|_| "g".into()
                    hint=|t| t.s("입력하면 80 g/개 기준 비례 추정", "Scales from 80 g per bean") />
                <Field label=|t| tr!(t, "{} 실측", "Measured {}", t.t("coffee_mush")) value=mush unit=|_| "mL".into()
                    hint=|t| tr!(t, "{}의 '{}' 줄 값 — 용기 총량 아님", "The '{}' line on the {} — not the container total",
                        if t.ko() { t.t("scanner") } else { t.t("coffee_mush") }, if t.ko() { t.t("coffee_mush") } else { t.t("scanner") }) />
                <Field label=|t| tr!(t, "{} 실측", "Measured {}", t.t("fat")) value=fat unit=|_| "mL".into()
                    hint=|t| t.s("0으로 두면 추정치를 씁니다.", "Leave 0 to use the estimate.") />
                <Field label=|t| tr!(t, "{} 실측", "Measured {}", t.t("protein")) value=prot unit=|_| "mL".into()
                    hint=|t| t.s("0으로 두면 추정치를 씁니다.", "Leave 0 to use the estimate.") />
            </div>
        </details>
    }.into_any();
    view! {
        <ProductLayout title=|t| format!("③ {}", t.t("caffeine_pill")) temp=|t| t.s("50~78°C · 합법", "50–78°C · legal") out=out inputs=inputs icon="game/chem-caf-pill.png" />
    }
}

#[component]
fn NomPage(equip: Memo<Equip>) -> impl IntoView {
    let tx = use_tx();
    let small = RwSignal::new(0.0);
    let normal = RwSignal::new(2.0);
    let large = RwSignal::new(0.0);
    let mush = RwSignal::new(0.0);
    let prot = RwSignal::new(0.0);
    let extract = RwSignal::new(0.0);
    let out = Memo::new(move |_| nomore(&NomIn {
        small: small.get(),
        normal: normal.get(),
        large: large.get(),
        mush_measured: mush.get(),
        protein_measured: prot.get(),
        extract_measured: extract.get(),
    }, &equip.get(), &tx.get()));
    let inputs = view! {
        <div class="fields">
            <Field label=|t| t.s("작음", "Small") value=small unit=OPT_COUNT />
            <Field label=|t| t.s("보통", "Normal") value=normal unit=OPT_COUNT />
            <Field label=|t| t.s("큼", "Large") value=large unit=OPT_COUNT />
            <Field label=|t| tr!(t, "{} 실측", "Measured {}", t.t("dream_extract")) value=extract unit=|_| "mL".into()
                hint=|t| t.s("0이면 머시의 50%입니다. DNA를 바꾼 캡은 가열 후 스캔한 추출물 mL를 넣으세요.", "0 uses 50% of the mush. For a DNA-edited cap, enter the extract mL scanned after heating.") />
        </div>
        <details class="fold">
            <summary>{move || tx.with(|t| t.s("실측", "Measured"))}</summary>
            <div class="fields">
                <Field label=|t| tr!(t, "{} 실측", "Measured {}", t.t("dream_mush")) value=mush unit=|_| "mL".into()
                    hint=|t| tr!(t, "{}의 '{}' 줄 값 — 용기 총량 아님. 입력 시 이 값으로 계산", "The '{}' line on the {} — not the container total. Used when entered",
                        if t.ko() { t.t("scanner") } else { t.t("dream_mush") }, if t.ko() { t.t("dream_mush") } else { t.t("scanner") }) />
                <Field label=|t| tr!(t, "{} 실측", "Measured {}", t.t("protein")) value=prot unit=|_| "mL".into()
                    hint=|t| t.s("0으로 두면 추정치를 씁니다.", "Leave 0 to use the estimate.") />
            </div>
        </details>
    }.into_any();
    view! {
        <ProductLayout title=|t| format!("④ {}", t.t("nomore_injector"))
            temp=|t| tr!(t, "50~55°C · {} ≤10% · 합법", "50–55°C · {} ≤10% · legal", t.t("alcohol")) out=out inputs=inputs icon="game/nomore.png" />
    }
}

#[component]
fn PhantaPage(equip: Memo<Equip>) -> impl IntoView {
    let tx = use_tx();
    let bottles = RwSignal::new(1.0);
    let meth = RwSignal::new(0.0);
    let sell = RwSignal::new(61.0);
    let out = Memo::new(move |_| phanta(&PhantaIn {
        bottles: bottles.get(), meth_measured: meth.get(), sell_purity: sell.get() / 100.0,
    }, &equip.get(), &tx.get()));
    let inputs = view! {
        <div class="fields">
            <Field label=|t| tr!(t, "{} 병", "{} bottles", t.t("nmethylol")) value=bottles unit=|t| t.s("병", "") />
            <Field label=|t| t.s("판매 순도", "Selling purity") value=sell unit=|_| "%".into() max=100.0
                hint=|t| t.s("75% 이상이면 독성이고, 100%면 치명적입니다. 기본값은 61%입니다.", "It is toxic from 75% and lethal at 100%. The default is 61%.") />
        </div>
        <details class="fold">
            <summary>{move || tx.with(|t| t.s("실측", "Measured"))}</summary>
            <div class="fields">
                <Field label=|t| tr!(t, "{} 실측", "Measured {}", t.t("nmethylol")) value=meth unit=|_| "mL".into()
                    hint=|t| t.s("0으로 두면 한 병당 125 mL로 계산합니다.", "Leave 0 to count 125 mL per bottle.") />
            </div>
        </details>
    }.into_any();
    view! {
        <ProductLayout title=|t| format!("⑤ {}", t.t("phanta_pill")) temp=|t| t.s("120~129°C · 130°C 금지", "120–129°C · never 130°C") out=out inputs=inputs icon="game/phanta.png" />
    }
}

// ───────────── 도움말 ─────────────

/// 제품 칸과 같은 그리드에 붙는 도움말 카드. 누르면 팁 페이지가 열린다.
#[component]
fn HelpCard(open: RwSignal<bool>) -> impl IntoView {
    let tx = use_tx();
    view! {
        <button
            type="button"
            class="fish-item"
            class:on=move || open.get()
            role="listitem"
            on:click=move |_| open.update(|v| *v = !*v)
        >
            <img class="px fish-ico" src="game/medical.png" width="88" height="50" alt="" />
            <span class="fish-name">{move || tx.with(|t| t.s("도움말", "Help"))}</span>
            <span class="fish-diet">{move || tx.with(|t| t.s("팁", "Tips"))}</span>
        </button>
    }
}

fn help_blurb(line: TxText) -> impl IntoView {
    let tx = use_tx();
    view! {
        <div class="fish-detail-inner">
            <div class="fish-pop-head">
                <img class="px" src="game/medical.png" width="112" height="63" alt="" />
                <div>
                    <b>{move || tx.with(|t| t.s("도움말", "Help"))}</b>
                    <span>{move || tx.with(|t| t.s("팁", "Tips"))}</span>
                </div>
            </div>
            <p class="fish-pop-note">{move || tx.with(|t| line(t))}</p>
        </div>
    }
}

fn tip_page(sections: Vec<(TxText, Vec<TxText>)>) -> impl IntoView {
    let tx = use_tx();
    view! {
        <div class="product help">
            <div class="product-head"><h2>{move || tx.with(|t| t.s("도움말 · 팁", "Help · tips"))}</h2></div>
            {sections.into_iter().map(|(title, items)| view! {
                <section class="help-sec">
                    <h3>{move || tx.with(|t| title(t))}</h3>
                    <ul>
                        {items.into_iter().map(|f| view! { <li>{move || tx.with(|t| f(t))}</li> }).collect_view()}
                    </ul>
                </section>
            }).collect_view()}
        </div>
    }
}

/// 모듈 순서 표: (순서, 기계 키, 몇 번째, 효과(ko,en), 수익 변화(ko,en))
const MODULE_ORDER: &[(&str, &str, &str, (&str, &str), (&str, &str))] = &[
    ("1", "chem_finisher", "1", ("최대 순도 88→94%, 준제약 ×1.40 → 제약 ×1.85", "Max purity 88→94%, Near Pharma ×1.40 → Pharma ×1.85"), ("+32%", "+32%")),
    ("2", "blender", "1", ("수율 65→80%", "Yield 65→80%"), ("+23%", "+23%")),
    ("3", "blender", "2", ("80→90%", "80→90%"), ("+12.5%", "+12.5%")),
    ("4", "heating_plate", "1", ("160°C까지 가열 (판타 해금)", "Heats to 160°C (unlocks Phanta)"), ("판타를 만들 때만", "Only if you make Phanta")),
    ("5–6", "chem_finisher", "2·3", ("97→99%, 정제가 완벽하면 최고 등급 ×2.35", "97→99%; top grade ×2.35 if perfectly pure"), ("2개 합쳐 +27%", "+27% for both")),
    ("7", "heating_plate", "2", ("목표 온도 설정 → 과열 실수 방지", "Target temperature → no overheating mistakes"), ("편의", "Convenience")),
    ("8", "chem_finisher", "4", ("100%, 정제가 조금 덜 돼도 최고 등급 보장", "100%; top grade even if slightly impure"), ("안전장치", "Safety net")),
    ("9–10", "blender", "3·4", ("90→95→100%", "90→95→100%"), ("+5.6% / +5.3%", "+5.6% / +5.3%")),
    ("11–12", "heating_plate", "3·4", ("가열 4배 → 16배 빠름", "Heating 4× → 16× faster"), ("시간 절약", "Saves time")),
];

#[component]
fn HelpPage() -> impl IntoView {
    let tx = use_tx();

    let section = |title: TxText, items: Vec<TxText>| {
        view! {
            <section class="help-sec">
                <h3>{move || tx.with(|t| title(t))}</h3>
                <ul>{items.into_iter().map(|f| view! { <li>{move || tx.with(|t| f(t))}</li> }).collect_view()}</ul>
            </section>
        }
    };

    view! {
        <div class="product help">
            <div class="product-head"><h2>{move || tx.with(|t| t.s("도움말 · 팁", "Help · tips"))}</h2></div>

            {section(|t| t.s("사용법", "How to use"), vec![
                |t| t.s("맨 위에서 장비 모듈 수를 맞추면 모든 제품에 적용됩니다.", "Set your module counts at the top; every product uses them."),
                |t| t.s("제품 아이콘을 클릭한 뒤 원료 개수를 넣으면 넣을 양과 공정 순서가 함께 바뀝니다. 단계를 끝낼 때마다 체크하세요.", "Click a product icon, enter your ingredient count; amounts and steps update together. Tick each step as you finish it."),
                |t| tr!(t, "블렌딩 후 {}의 '{}' 줄 값을 '실측'에 넣으면 추정 대신 그 값으로 계산합니다. 용기 총량을 넣으면 안 됩니다.", "After blending, enter the '{}' line from the {} as 'Measured'. Don't enter the container total.",
                    if t.ko() { t.t("scanner") } else { t.t("mush") }, if t.ko() { t.t("mush") } else { t.t("scanner") }),
                |t| t.s("숫자 칸은 소수점(. 또는 ,)을 그대로 칠 수 있고, 클릭하면 기존 값이 전체 선택됩니다. 숫자로 읽을 수 없으면 테두리가 빨갛게 바뀝니다.", "Number fields accept a decimal point (. or ,); clicking selects the old value. A red border means it can't be read as a number."),
                |t| t.s("오른쪽 위 Language에서 표시 언어를 바꿉니다.", "Use Language (top right) to change the display language."),
            ])}

            <section class="help-sec">
                <h3>{move || tx.with(|t| tr!(t, "{} 넣는 순서 (추천)", "{} order (recommended)", t.t("module")))}</h3>
                <p class="note">{move || tx.with(|t| tr!(t,
                    "한 번 넣으면 빠지지 않습니다 ({} 필요). 기계당 최대 4개, 상점 250 크레딧. 화학자 시작에서는 개수를 채우고 순도가 목표보다 5포인트 이상 낮지 않으면, 카르텔이 매주 모듈 1개를 줍니다. 아래 순서는 위키 효과에 등급 배수와 수율을 곱한 값입니다. {}가 부족하면 {} 1번째를 먼저 넣으세요.",
                    "Once installed they're stuck (needs a {}). Max 4 per machine, 250 credits in the shop. On the Chemist start the cartel gives 1 module a week if you meet the count and stay within 5 points under the purity target. The order below multiplies the wiki effects by the grade multiplier and the yield. If {} are scarce, install the first {} module first.",
                    t.t("module_extractor"), t.t("dream_cap"), t.t("blender")))}</p>
                <ol class="recipe">
                    {MODULE_ORDER.iter().map(|&(n, key, nth, eff, gain)| view! {
                        <li>
                            {n} ". "
                            {move || tx.with(|t| tr!(t, "{} {}번째", "{} #{}", t.t(key), nth))}
                            " — "
                            {move || tx.with(|t| t.s(eff.0, eff.1))}
                            " "
                            <b class="live">{move || tx.with(|t| t.s(gain.0, gain.1))}</b>
                        </li>
                    }).collect_view()}
                </ol>
                <p class="note">{move || tx.with(|t| tr!(t,
                    "{} 2번째만으로는 등급이 오르지 않습니다(97% = 여전히 제약 등급). 2·3번째는 연달아 넣으세요.",
                    "A 2nd {} module alone doesn't raise the grade (97% is still Pharma). Install the 2nd and 3rd back to back.",
                    t.t("chem_finisher")))}</p>
            </section>

            {section(|t| tr!(t, "{} 실측이 추정과 다를 때", "When measured {} differs from the estimate", t.t("mush")), vec![
                |t| t.s("추정치는 위키의 크기별 대표값(작음 20.5 g / 보통 32.5 g / 큼 75 g)입니다. 실제 개체는 재배 상태에 따라 무게가 다릅니다.", "Estimates use the wiki's size averages (Small 20.5 g / Normal 32.5 g / Large 75 g). Real items vary in weight with growing conditions."),
                |t| tr!(t, "{}는 무게에 비례하므로, 아이템 툴팁의 무게 합계를 '총 무게'에 넣으면 더 정확합니다.", "{} scales with weight, so entering the summed tooltip weight in 'Total weight' is more accurate.", t.t("mush")),
                |t| tr!(t, "블렌딩 결과에는 {} 외에 {} 등도 섞여 있습니다. 반드시 '{}' 줄 값만 넣으세요.", "The blended mixture also holds {} and other things besides {}. Enter only the '{}' line.",
                    if t.ko() { t.t("mush") } else { t.t("protein") }, if t.ko() { t.t("protein") } else { t.t("mush") }, t.t("mush")),
                |t| tr!(t, "{} 모듈 0개는 35%를 잃습니다. 설정이 실제와 같은지 확인하세요.", "An unmodded {} loses 35%. Check the module count matches your setup.", t.t("blender")),
                |t| tr!(t, "직접 키운 개체는 유전 형질({} +2 mL, 유효 성분 ×0.75 등)로 양이 달라질 수 있습니다.", "Home-grown items can differ through genetic traits ({} +2 mL, active ingredients ×0.75, etc.).", t.t("mush")),
                |t| tr!(t, "{}는 작음·보통·큼을 한 냄비에 섞을 수 있습니다. 추정 {}는 크기별 대표값을 더한 것입니다.", "{} can mix small, normal and large in one pot. Estimated {} adds the size averages.", t.t("dream_cap"), t.t("mush")),
                |t| tr!(t, "DNA를 바꾼 캡은 {}이 {}의 50%와 달라질 수 있습니다. 가열 후 스캔한 mL를 '{} 실측'에 넣으면 그 값으로 개수를 셉니다.", "A DNA-edited cap can make {} differ from 50% of the {}. Enter the mL scanned after heating in 'Measured {}' and the count uses that.", t.t("dream_extract"), t.t("mush"), t.t("dream_extract")),
            ])}

            {section(|t| tr!(t, "최고 등급({}) 만들기", "Getting top grade ({})", t.t("g_lab")), vec![
                |t| tr!(t, "{} 모듈 4개가 안전합니다. 99% 이상이면 실험실 순수입니다. 모듈 3개는 혼합물이 완전히 깨끗할 때만 99%가 되고, 불순물이 있으면 그 아래로 떨어집니다.", "4 {} modules are the safe choice. 99% or more is Lab Pure. 3 modules reach 99% only when the mix is perfectly clean; any impurity drops it below that.", t.t("chem_finisher")),
                |t| tr!(t, "재료·용기·드로퍼·기계 표면까지 모두 {}로 확인하고, 오염된 병은 버리세요.", "Check ingredients, containers, droppers and machine surfaces with the {}; discard contaminated bottles.", t.t("scanner")),
                |t| tr!(t, "{}이 거의 사라지면 {}을 물에 약 10%로 희석해서 미세 조정하세요.", "When {} is almost gone, fine-tune with {} diluted to about 10% in water.", t.t("protein"), t.t("acid")),
                |t| tr!(t, "새 필터로 {}을 먼저 거르고, 이어서 {}를 거른 다음 한 번 더 {}를 거르세요.", "With fresh filters, strain with {} first, then with {}, then with {} once more.", t.t("kotton"), t.t("water_filter"), t.t("water_filter")),
                |t| tr!(t, "{}·{}·{}는 넘치면 제거할 수 없습니다({}과 {}는 서로 상쇄 가능). 조금씩 넣고 매번 스캔하세요.", "{}, {} and {} can't be removed once overdosed ({} and {} cancel each other). Add little by little and scan.",
                    t.t("acid"), t.t("base"), t.t("reducing"), t.t("acid"), t.t("base")),
                |t| tr!(t, "{}에서 레시피를 잘못 고르면 {}이 됩니다.", "Picking the wrong recipe in the {} gives {}.", t.t("chem_finisher"), t.t("g_starch")),
            ])}

            {section(|t| t.s("온도 한눈에", "Temperatures at a glance"), vec![
                |t| tr!(t, "{}와 {}는 40~49°C로 맞추세요. 50°C부터 손해가 납니다.", "Hold {} and {} at 40–49°C. You lose product from 50°C.", t.t("dream_dust"), t.t("nightmare_dust")),
                |t| tr!(t, "{}는 50~55°C로 맞추고, {}은 전체의 10% 이하여야 합니다.", "Hold {} at 50–55°C, and keep {} at or below 10% of the mix.", t.t("nomore_injector"), t.t("alcohol")),
                |t| tr!(t, "{}은 50~78°C로 맞추세요. {}의 끓는점은 78.37°C입니다.", "Hold {} at 50–78°C. {} boils at 78.37°C.", t.t("caffeine_pill"), t.t("alcohol")),
                |t| tr!(t, "{}은 120~129°C로 맞추세요. {} 모듈이 1개 이상 필요합니다.", "Hold {} at 120–129°C. The {} needs at least 1 module.", t.t("phanta_pill"), t.t("heating_plate")),
                |t| tr!(t, "{}은 55°C, {}은 60°C, {}은 70°C, {}은 100°C부터 상합니다.", "{} breaks from 55°C, {} from 60°C, {} from 70°C, and {} from 100°C.", t.t("lipobond"), t.t("dream_extract"), t.t("microbes"), t.t("water")),
            ])}

            {section(|t| t.s("출처", "Sources"), vec![
                |_| "probablystolen.wiki.gg/wiki/Chemistry".into(),
                |_| "xpjournal.com/probably-stolen-chemistry".into(),
                |_| "treyexgaming.com · gamerblurb.com · powerupgaming.co.uk · noobfeed.com".into(),
                |_| "prodigygamers.com (Chemistry upgrade modules) · wikily.gg (Dream Cap)".into(),
            ])}
        </div>
    }
}
