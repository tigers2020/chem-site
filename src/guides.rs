//! Step-by-step guides for Junker, Aquafarmer, Rat Wrangler and Gunsmith loops.
//! Numbers come from community/wiki write-ups of the 1.0 Station build (2026-12).
//! Junker as a starting specialization is still WIP; the junk/furnace/scavenger loop is playable.

use super::{HelpCard, tip_page};
use crate::{use_tx, SpriteBench, StationPic, TxText};
use leptos::prelude::*;

struct FeedIcon {
    src: &'static str,
    label: TxText,
}

struct FishCard {
    icon: &'static str,
    name: TxText,
    diet: TxText,
    feeds: &'static [FeedIcon],
    adult: TxText,
    notes: TxText,
}

const FEED_MEAT: FeedIcon = FeedIcon {
    src: "game/feed-meat.png",
    label: |t| t.s("고기(디스펜서)", "Meat (dispenser)"),
};
const FEED_OTHER: FeedIcon = FeedIcon {
    src: "game/feed-other.png",
    label: |t| t.s("일반 먹이", "Other food"),
};
const FEED_PELLET: FeedIcon = FeedIcon {
    src: "game/feed-gutterflow.png",
    label: |t| t.s("Gutterflow Pellet", "Gutterflow Pellet"),
};
const FEED_INDUSTRIAL: FeedIcon = FeedIcon {
    src: "game/feed-industrial.png",
    label: |t| t.s("Industrial Fish Feed", "Industrial Fish Feed"),
};

const FISH_CARDS: &[FishCard] = &[
    FishCard {
        icon: "game/fish-tilapia.png",
        name: |t| t.s("틸라피아", "Tilapia"),
        diet: |t| t.s("잡식", "Omnivore"),
        feeds: &[FEED_MEAT, FEED_OTHER, FEED_PELLET, FEED_INDUSTRIAL],
        adult: |t| t.s("성어 450 g (8일) · 노령 600 g (13일) · 노환 27일", "Adult 450 g (day 8) · elder 600 g (day 13) · old age day 27"),
        notes: |t| t.s(
            "번식함. 고기 비중↑면 성장 +25%. Industrial Feed만 쓰면 최대 −25%. 펠릿이 식단의 25%를 넘으면 고기가 Trash Grade.",
            "Breeds. Meat speeds growth +25%. Industrial Feed alone can slow up to −25%. Pellets over 25% of the diet taint meat to Trash Grade.",
        ),
    },
    FishCard {
        icon: "game/fish-gutter.png",
        name: |t| t.s("거터 틸라피아", "Gutter Tilapia"),
        diet: |t| t.s("잡식", "Omnivore"),
        feeds: &[FEED_MEAT, FEED_OTHER, FEED_PELLET, FEED_INDUSTRIAL],
        adult: |t| t.s("성어 450 g (10일) · 노령 600 g (16일) · 노환 33일", "Adult 450 g (day 10) · elder 600 g (day 16) · old age day 33"),
        notes: |t| t.s(
            "폐기물 면역. 중금속·화학·물리 오염을 물에서 뺌. 펠릿 페널티 없음. 같은 먹이 대비 고기 효율은 낮음.",
            "Ignores waste. Removes heavy metal, chemical and physical contaminants. No pellet penalty. Less meat per feed.",
        ),
    },
    FishCard {
        icon: "game/fish-graft.png",
        name: |t| t.s("그래프트 틸라피아", "Graft Tilapia"),
        diet: |t| t.s("잡식", "Omnivore"),
        feeds: &[FEED_MEAT, FEED_OTHER, FEED_PELLET, FEED_INDUSTRIAL],
        adult: |t| t.s("성어 450 g (8일) · 노령 600 g (13일) · 노환 27일", "Adult 450 g (day 8) · elder 600 g (day 13) · old age day 27"),
        notes: |t| t.s(
            "깨끗한 물 필요(폐기물에 2배 민감). 피부 → Tilapia Skin Graft(의료), 알도 의료 태그.",
            "Needs clean water (twice as sensitive to waste). Skin → Tilapia Skin Graft (medical); roe is medical too.",
        ),
    },
    FishCard {
        icon: "game/fish-eel.png",
        name: |t| t.s("뱀장어", "Eel"),
        diet: |t| t.s("육식", "Carnivore"),
        feeds: &[FEED_MEAT],
        adult: |t| t.s("성어 1,400 g (10일) · 노령 2,400 g (18일) · 노환 36일", "Adult 1,400 g (day 10) · elder 2,400 g (day 18) · old age day 36"),
        notes: |t| t.s(
            "번식 안 함. 고급 필렛. 자기 무게의 20% 이하 생물을 잡아먹으니 틸라피아와 섞지 마세요.",
            "Does not breed. Luxury fillets. Eats live fish ≤20% of its weight — keep separate from young tilapia.",
        ),
    },
    FishCard {
        icon: "game/fish-electric.png",
        name: |t| t.s("전기뱀장어", "Electric Eel"),
        diet: |t| t.s("육식", "Carnivore"),
        feeds: &[FEED_MEAT],
        adult: |t| t.s("성어 1,400 g (10일) · 노령 2,400 g (18일) · 노환 36일", "Adult 1,400 g (day 10) · elder 2,400 g (day 18) · old age day 36"),
        notes: |t| t.s(
            "육식. 매일 밤 자기 RAS 배터리와 인접 배터리를 충전합니다.",
            "Carnivore. Charges its RAS battery and adjacent batteries each night.",
        ),
    },
    FishCard {
        icon: "game/fish-sturgeon.png",
        name: |t| t.s("철갑상어", "Sturgeon"),
        diet: |t| t.s("육식", "Carnivore"),
        feeds: &[FEED_MEAT],
        adult: |t| t.s("성어 3,500 g (18일) · 노령 5,000 g (34일) · 노환 80일", "Adult 3,500 g (day 18) · elder 5,000 g (day 34) · old age day 80"),
        notes: |t| t.s(
            "항상 암컷. 캐비아/철갑상어 알. 수술 도구로 산 상태에서 알을 뜰 수 있음.",
            "Always female. Caviar / sturgeon roe. Surgery tools can take eggs from a living fish.",
        ),
    },
];

#[component]
fn FishRoster(help: RwSignal<bool>) -> impl IntoView {
    let tx = use_tx();
    // Details sit under the grid so they never clip off-screen.
    let active = RwSignal::new(0usize);
    view! {
        <section class="panel fish-roster">
            <h3>{move || tx.with(|t| t.s("물고기 · 올려서 상세", "Fish · hover for details"))}</h3>
            <p class="panel-help">{move || tx.with(|t| t.s(
                "아이콘에 마우스를 올리거나 탭/포커스하면, 아래 칸에 먹이·성장·주의사항이 나옵니다.",
                "Hover, tap or focus an icon — diet, growth and notes appear in the panel below.",
            ))}</p>
            <div class="fish-grid" role="list">
                {FISH_CARDS.iter().enumerate().map(|(i, fish)| {
                    let icon = fish.icon;
                    let name = fish.name;
                    let diet = fish.diet;
                    view! {
                        <button
                            type="button"
                            class="fish-item"
                            class:on=move || active.get() == i
                            role="listitem"
                            on:mouseenter=move |_| active.set(i)
                            on:focus=move |_| active.set(i)
                            on:click=move |_| { help.set(false); active.set(i); }
                        >
                            <img class="px fish-ico" src=icon width="88" height="50" alt="" />
                            <span class="fish-name">{move || tx.with(|t| name(t))}</span>
                            <span class="fish-diet">{move || tx.with(|t| diet(t))}</span>
                        </button>
                    }
                }).collect_view()}
                <HelpCard open=help />
            </div>
            <div class="fish-detail" aria-live="polite">
                {move || {
                    let i = active.get().min(FISH_CARDS.len().saturating_sub(1));
                    let fish = &FISH_CARDS[i];
                    let icon = fish.icon;
                    let name = fish.name;
                    let diet = fish.diet;
                    let adult = fish.adult;
                    let notes = fish.notes;
                    let feeds = fish.feeds;
                    view! {
                        <div class="fish-detail-inner">
                            <div class="fish-pop-head">
                                <img class="px" src=icon width="112" height="63" alt="" />
                                <div>
                                    <b>{move || tx.with(|t| name(t))}</b>
                                    <span>{move || tx.with(|t| diet(t))}</span>
                                </div>
                            </div>
                            <p class="fish-pop-line">{move || tx.with(|t| adult(t))}</p>
                            <div class="fish-feeds">
                                <span class="fish-feeds-lab">{move || tx.with(|t| t.s("먹이", "Feed"))}</span>
                                <div class="fish-feed-row">
                                    {feeds.iter().map(|f| {
                                        let src = f.src;
                                        let label = f.label;
                                        view! {
                                            <span class="fish-feed">
                                                <img class="px" src=src width="36" height="28" alt="" />
                                                <span>{move || tx.with(|t| label(t))}</span>
                                            </span>
                                        }
                                    }).collect_view()}
                                </div>
                            </div>
                            <p class="fish-pop-note">{move || tx.with(|t| notes(t))}</p>
                        </div>
                    }
                }}
            </div>
        </section>
    }
}

struct RatCard {
    icon: &'static str,
    name: TxText,
    tag: TxText,
    items: &'static [FeedIcon],
    growth: TxText,
    notes: TxText,
}

const RAT_FEED_PILK: FeedIcon = FeedIcon {
    src: "game/rat-feed-pilk.png",
    label: |t| t.s("Pilk (600 kcal)", "Pilk (600 kcal)"),
};
const RAT_FEED_PEAT: FeedIcon = FeedIcon {
    src: "game/rat-feed-peat.png",
    label: |t| t.s("Peat (디스펜서만)", "Peat (dispenser only)"),
};
const RAT_FEED_NUTRI: FeedIcon = FeedIcon {
    src: "game/rat-feed-nutrifruit.png",
    label: |t| t.s("Nutrifruit", "Nutrifruit"),
};
const RAT_FEED_ICE: FeedIcon = FeedIcon {
    src: "game/rat-feed-icecream.png",
    label: |t| t.s("Bei's Icecream", "Bei's Icecream"),
};
const RAT_FEED_CHEESE: FeedIcon = FeedIcon {
    src: "game/rat-feed-cheese.png",
    label: |t| t.s("Processed Cheese", "Processed Cheese"),
};
const RAT_FEED_DANGER: FeedIcon = FeedIcon {
    src: "game/rat-feed-danger.png",
    label: |t| t.s("쥐고기 = 프리온", "Rat meat = prions"),
};
const RAT_TOOL_CLEAVER: FeedIcon = FeedIcon {
    src: "game/rat-tool-cleaver.png",
    label: |t| t.s("Meat Cleaver", "Meat Cleaver"),
};
const RAT_TOOL_TRAP: FeedIcon = FeedIcon {
    src: "game/rat-tool-trap.png",
    label: |t| t.s("Mouse Trap", "Mouse Trap"),
};
const RAT_TOOL_SERUM: FeedIcon = FeedIcon {
    src: "game/rat-tool-serum.png",
    label: |t| t.s("Immunity Serum", "Immunity Serum"),
};

const RAT_SAFE_FEEDS: &[FeedIcon] = &[RAT_FEED_PILK, RAT_FEED_PEAT, RAT_FEED_NUTRI, RAT_FEED_ICE];

const RAT_CARDS: &[RatCard] = &[
    RatCard {
        icon: "game/rat-infant.png",
        name: |t| t.s("유아", "Infant"),
        tag: |t| t.s("0일 · 번식 불가", "Day 0 · no breeding"),
        items: RAT_SAFE_FEEDS,
        growth: |t| t.s(
            "출생 5 g · 허기 125. 첫 밤부터 Juvenile로 넘기며 +75 g.",
            "Born at 5 g with 125 Hunger. First night already gains +75 g as Juvenile.",
        ),
        notes: |t| t.s(
            "디스펜서가 없으면 매일 케이지에 먹이를 넣어야 합니다. 신생아는 허기가 낮아 하룻밤만 굶어도 위험합니다.",
            "Without a dispenser, drop loose food every night. Newborns start hungry — one missed night risks starvation.",
        ),
    },
    RatCard {
        icon: "game/rat-juvenile.png",
        name: |t| t.s("새끼", "Juvenile"),
        tag: |t| t.s("1–2일 · 번식 불가", "Days 1–2 · no breeding"),
        items: RAT_SAFE_FEEDS,
        growth: |t| t.s(
            "허기 ≥400이면 밤마다 +75 g (Growth Rate 배율). 평균 유전자면 2일째 ≈155 g.",
            "+75 g/night when Hunger ≥400 (× Growth Rate). Average genes ≈155 g on day 2.",
        ),
        notes: |t| t.s(
            "180 g 미만은 케이지 2칸. 성장은 빠르지만 아직 짝짓기를 하지 않습니다.",
            "Under 180 g takes 2 cage cells. Fast growth, still cannot mate.",
        ),
    },
    RatCard {
        icon: "game/rat-adolescent.png",
        name: |t| t.s("청소년", "Adolescent"),
        tag: |t| t.s("3–4일 · 번식 가능", "Days 3–4 · can mate"),
        items: RAT_SAFE_FEEDS,
        growth: |t| t.s(
            "계속 +75 g/밤. 평균 유전자면 4일째 ≈305 g. 생후 3일부터 Mature.",
            "Still +75 g/night. Average genes ≈305 g on day 4. Mature from day 3.",
        ),
        notes: |t| t.s(
            "이 시점부터 번식쌍을 Marking Pen/라벨로 표시하세요. Fertility는 양쪽 중 낮은 쪽을 씁니다.",
            "Mark keepers with the Marking Pen or labeler now. Mating uses the lower Fertility of the pair.",
        ),
    },
    RatCard {
        icon: "game/rat-adult.png",
        name: |t| t.s("성체", "Adult"),
        tag: |t| t.s("5–10일 · 도축 구간", "Days 5–10 · butcher window"),
        items: &[RAT_FEED_PILK, RAT_FEED_PEAT, RAT_TOOL_CLEAVER, RAT_FEED_DANGER],
        growth: |t| t.s(
            "+17 g/밤. 평균 유전자·풀피딩이면 10일째 ≈407 g(최대). 400 g = Raw Meat (Standard).",
            "+17 g/night. Average + full feed ≈407 g on night 10 (peak). 400 g = one Raw Meat (Standard).",
        ),
        notes: |t| t.s(
            "도축: 400→200→100→50 g 순. 병든 쥐는 무게 75%로 계산. 쥐고기를 디스펜서/케이지에 넣지 마세요(프리온).",
            "Cuts: 400→200→100→50 g. Diseased rats butcher at 75% weight. Never put rat meat in the cage or dispenser (prions).",
        ),
    },
    RatCard {
        icon: "game/rat-elder.png",
        name: |t| t.s("노령", "Elder"),
        tag: |t| t.s("11일+ · 감량", "Day 11+ · losing weight"),
        items: &[RAT_TOOL_SERUM, RAT_TOOL_CLEAVER, RAT_FEED_DANGER],
        growth: |t| t.s(
            "밤마다 −17 g · Fertility −15%. Longevity×14일부터 노환 사망 75%/밤.",
            "−17 g/night and Fertility −15%. From day 14×Longevity: 75% chance of old-age death each night.",
        ),
        notes: |t| t.s(
            "번식쌍은 Elder 전에 교체하세요. Immunity Serum은 4밤 Immunity +75%(허기도 +25%). Steroid만 단독 사용은 Immunity가 위험 구간으로 떨어질 수 있습니다.",
            "Replace breeders before Elder. Immunity Serum: +75% Immunity for 4 nights (+25% Hunger Rate). Steroid alone can drop Immunity into the danger zone.",
        ),
    },
    RatCard {
        icon: "game/rat-tool-trap.png",
        name: |t| t.s("포획·먹이 팁", "Catch & feed tips"),
        tag: |t| t.s("함정 · 칼로리", "Traps · calories"),
        items: &[RAT_FEED_CHEESE, RAT_TOOL_TRAP, RAT_FEED_PILK, RAT_FEED_PEAT],
        growth: |t| t.s(
            "칼로리/크레딧: Pilk·Icecream 37.5 → Peat 32 → Nutrifruit 20. Peat는 통조림이라 디스펜서로만.",
            "kcal/credit: Pilk & Icecream 37.5 → Peat 32 → Nutrifruit 20. Peat is canned — dispenser only.",
        ),
        notes: |t| t.s(
            "Mouse Trap+치즈: 밤 50%로 3–7일 쥐. 빈 함정 1%. 물고기용 Gutterflow/Industrial Feed는 쥐가 안 먹습니다. 케이지 >55%면 밀집 1단계.",
            "Mouse Trap + cheese: 50% nightly catch ages 3–7 (empty 1%). Fish pellets do not feed rats. Cage >55% full = overcrowding tier 1.",
        ),
    },
];

#[component]
fn RatRoster(help: RwSignal<bool>) -> impl IntoView {
    let tx = use_tx();
    let active = RwSignal::new(3usize); // Adult is the usual focus
    view! {
        <section class="panel fish-roster">
            <h3>{move || tx.with(|t| t.s("성장 단계 · 올려서 상세", "Growth stages · hover for details"))}</h3>
            <p class="panel-help">{move || tx.with(|t| t.s(
                "아이콘에 마우스를 올리거나 탭/포커스하면, 아래 칸에 성장·먹이·주의사항이 나옵니다.",
                "Hover, tap or focus an icon — growth, feed and notes appear in the panel below.",
            ))}</p>
            <div class="fish-grid" role="list">
                {RAT_CARDS.iter().enumerate().map(|(i, card)| {
                    let icon = card.icon;
                    let name = card.name;
                    let tag = card.tag;
                    view! {
                        <button
                            type="button"
                            class="fish-item"
                            class:on=move || active.get() == i
                            role="listitem"
                            on:mouseenter=move |_| active.set(i)
                            on:focus=move |_| active.set(i)
                            on:click=move |_| { help.set(false); active.set(i); }
                        >
                            <img class="px fish-ico" src=icon width="88" height="50" alt="" />
                            <span class="fish-name">{move || tx.with(|t| name(t))}</span>
                            <span class="fish-diet">{move || tx.with(|t| tag(t))}</span>
                        </button>
                    }
                }).collect_view()}
                <HelpCard open=help />
            </div>
            <div class="fish-detail" aria-live="polite">
                {move || {
                    let i = active.get().min(RAT_CARDS.len().saturating_sub(1));
                    let card = &RAT_CARDS[i];
                    let icon = card.icon;
                    let name = card.name;
                    let tag = card.tag;
                    let growth = card.growth;
                    let notes = card.notes;
                    let items = card.items;
                    view! {
                        <div class="fish-detail-inner">
                            <div class="fish-pop-head">
                                <img class="px" src=icon width="112" height="63" alt="" />
                                <div>
                                    <b>{move || tx.with(|t| name(t))}</b>
                                    <span>{move || tx.with(|t| tag(t))}</span>
                                </div>
                            </div>
                            <p class="fish-pop-line">{move || tx.with(|t| growth(t))}</p>
                            <div class="fish-feeds">
                                <span class="fish-feeds-lab">{move || tx.with(|t| t.s("관련 아이템", "Related items"))}</span>
                                <div class="fish-feed-row">
                                    {items.iter().map(|f| {
                                        let src = f.src;
                                        let label = f.label;
                                        view! {
                                            <span class="fish-feed">
                                                <img class="px" src=src width="36" height="28" alt="" />
                                                <span>{move || tx.with(|t| label(t))}</span>
                                            </span>
                                        }
                                    }).collect_view()}
                                </div>
                            </div>
                            <p class="fish-pop-note">{move || tx.with(|t| notes(t))}</p>
                        </div>
                    }
                }}
            </div>
        </section>
    }
}

struct GPic {
    src: &'static str,
    ko: &'static str,
    en: &'static str,
    machine: bool,
}
fn gp(src: &'static str, ko: &'static str, en: &'static str, machine: bool) -> GPic {
    GPic { src, ko, en, machine }
}

#[component]
fn GuideShell(
    title: TxText,
    blurb: TxText,
    icon: &'static str,
    note: TxText,
    steps: Vec<(TxText, TxText, Vec<GPic>)>,
    tips: Vec<TxText>,
    help: RwSignal<bool>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let tx = use_tx();
    let checked = RwSignal::new(vec![false; steps.len().max(16)]);
    let n = steps.len();
    let goal = note;
    view! {
        <header>
            <div class="title-row">
                <img class="px title-ico" src=icon width="48" height="48" alt="" />
                <h1>{move || tx.with(|t| title(t))}</h1>
            </div>
            <p class="sub">{move || tx.with(|t| blurb(t))}</p>
        </header>
        <div class="product">
            {children.map(|c| c())}
            <div style:display=move || if help.get() { "none" } else { "block" }>
            <div class="product-head">
                <h2>{move || tx.with(|t| t.s("단계별 가이드", "Step-by-step guide"))}</h2>
                <button class="reset" on:click=move |_| checked.set(vec![false; n.max(16)])>
                    {move || tx.with(|t| t.s("체크 초기화", "Reset checks"))}
                </button>
            </div>
            <p class="say">{move || tx.with(|t| goal(t))}</p>
            <p class="say steps-hint">{move || tx.with(|t| t.s(
                "기계는 왼쪽, 재료는 오른쪽입니다. 단계에 마우스를 올리거나 누르면 방법이 나옵니다.",
                "The machine sits on the left, materials on the right. Hover or press a step for the method.",
            ))}</p>
            <ol class="steps">
                {steps.into_iter().enumerate().map(|(i, (head, detail, pics))| {
                    let done = Signal::derive(move || checked.with(|c| c.get(i).copied().unwrap_or(false)));
                    let now = Signal::derive(move || {
                        checked.with(|c| {
                            (0..i).all(|j| c.get(j).copied().unwrap_or(false))
                                && !c.get(i).copied().unwrap_or(false)
                        })
                    });
                    let open = RwSignal::new(false);
                    let toggle = move || {
                        checked.update(|c| {
                            if c.len() <= i { c.resize(i + 1, false); }
                            c[i] = !c[i];
                        });
                    };
                    let bench = Signal::derive(move || {
                        tx.with(|t| {
                            pics.iter().map(|p| StationPic {
                                src: p.src,
                                label: t.s(p.ko, p.en),
                                machine: p.machine,
                            }).collect()
                        })
                    });
                    view! {
                        <li class="station" class:done=move || done.get() class:now=move || now.get() class:open=move || open.get()>
                            <div class="station-row" on:click=move |_| toggle()>
                                <label class="station-tick" on:click=|ev| ev.stop_propagation()>
                                    <input type="checkbox"
                                        prop:checked=move || done.get()
                                        on:change=move |_| toggle() />
                                </label>
                                <span class="num">{i + 1}</span>
                                <button type="button" class="station-face"
                                    aria-expanded=move || open.get() || now.get()
                                    on:click=move |_| open.update(|v| *v = !*v)>
                                    <span class="station-copy">
                                        {move || now.get().then(|| view! {
                                            <span class="now-tag">{move || tx.with(|t| t.s("지금 할 일", "Do this now"))}</span>
                                        })}
                                        <b>{move || tx.with(|t| head(t))}</b>
                                    </span>
                                    <SpriteBench pics=bench />
                                </button>
                            </div>
                            <div class="station-detail" on:click=move |ev| { ev.stop_propagation(); toggle(); }>
                                <div class="detail-inner">
                                    <p class="detail">{move || tx.with(|t| detail(t))}</p>
                                </div>
                            </div>
                        </li>
                    }
                }).collect_view()}
            </ol>
            </div>
            <div style:display=move || if help.get() { "block" } else { "none" }>
                {guide_tip_page(note, tips)}
            </div>
        </div>
    }
}

fn guide_tip_page(note: TxText, tips: Vec<TxText>) -> impl IntoView {
    tip_page(vec![
        (
            |t| t.s("사용법", "How to use"),
            vec![
                |t| t.s(
                    "위의 아이콘은 장비·생물 상세입니다. 도움말 카드는 이 팁 페이지를 엽니다.",
                    "The icons above are gear and creature details. The Help card opens this tip page.",
                ),
                |t| t.s(
                    "단계 카드의 번호·제목·그림을 누르면 체크가 바뀝니다. 체크박스도 그대로 됩니다.",
                    "Click a step's number, title or sprites to toggle its check. The checkbox still works.",
                ),
                |t| t.s(
                    "단계에 마우스를 올리거나 누르면 방법이 펼쳐집니다. 펼친 글을 눌러도 체크되지는 않습니다.",
                    "Hover or press a step to open the method. Pressing the method text does not check the step.",
                ),
                note,
            ],
        ),
        (|t| t.s("팁", "Tips"), tips),
    ])
}

struct JunkCard {
    icon: &'static str,
    name: TxText,
    tag: TxText,
    items: &'static [FeedIcon],
    line: TxText,
    notes: TxText,
}

const JUNK_FLASH: FeedIcon = FeedIcon {
    src: "game/junk-flashlight.png",
    label: |t| t.s("Flashlight", "Flashlight"),
};
const JUNK_SCAN: FeedIcon = FeedIcon {
    src: "game/junk-scanner.png",
    label: |t| t.s("Scav Scanner", "Scav Scanner"),
};
const JUNK_PLASMA: FeedIcon = FeedIcon {
    src: "game/junk-plasma.png",
    label: |t| t.s("Plasma Cutter", "Plasma Cutter"),
};
const JUNK_WIRECUT: FeedIcon = FeedIcon {
    src: "game/junk-wirecutter.png",
    label: |t| t.s("Wire Cutter", "Wire Cutter"),
};
const JUNK_DRIVER: FeedIcon = FeedIcon {
    src: "game/junk-screwdriver.png",
    label: |t| t.s("Screwdriver", "Screwdriver"),
};
const JUNK_CROW: FeedIcon = FeedIcon {
    src: "game/junk-crowbar.png",
    label: |t| t.s("Crowbar", "Crowbar"),
};
const JUNK_SCRAP: FeedIcon = FeedIcon {
    src: "game/junk-scrap.png",
    label: |t| t.s("Scrap Metal", "Scrap Metal"),
};
const JUNK_INGOT: FeedIcon = FeedIcon {
    src: "game/junk-ingot.png",
    label: |t| t.s("Metal Ingot", "Metal Ingot"),
};
const JUNK_FURNACE: FeedIcon = FeedIcon {
    src: "game/junk-furnace.png",
    label: |t| t.s("Furnace", "Furnace"),
};
const JUNK_FLUX: FeedIcon = FeedIcon {
    src: "game/junk-flux.png",
    label: |t| t.s("Flux", "Flux"),
};
const JUNK_ELEC: FeedIcon = FeedIcon {
    src: "game/junk-electronics.png",
    label: |t| t.s("Electronic Parts", "Electronic Parts"),
};
const JUNK_TOOLBOX: FeedIcon = FeedIcon {
    src: "game/junk-toolbox.png",
    label: |t| t.s("Toolbox", "Toolbox"),
};
const JUNK_WIRE: FeedIcon = FeedIcon {
    src: "game/junk-wire.png",
    label: |t| t.s("Wire", "Wire"),
};

const JUNK_CARDS: &[JunkCard] = &[
    JunkCard {
        icon: "game/junk-flashlight.png",
        name: |t| t.s("플래시라이트", "Flashlight"),
        tag: |t| t.s("부상 ↓50%", "Injury −50%"),
        items: &[JUNK_FLASH, JUNK_TOOLBOX],
        line: |t| t.s(
            "덤프 수색 시 Minor/Major 부상 확률을 절반으로. 기본가 40 cr. Dr. Jackson 모듈 진열에 50%(미보유 시).",
            "Halves Dumping Ground minor/major injury chances. Base 40 cr. Dr. Jackson modules stock: 50% if you don’t own one.",
        ),
        notes: |t| t.s(
            "애프터아워 인벤(또는 Toolbox)에만 있으면 됩니다. Careful Scavenger면 부상이 없어 효과가 없습니다. 같은 도구 여러 개는 중첩 안 됩니다.",
            "Just carry it after hours (Toolbox is fine). Useless with Careful Scavenger. Extra copies do not stack.",
        ),
    },
    JunkCard {
        icon: "game/junk-scanner.png",
        name: |t| t.s("스캐브 스캐너", "Scav Scanner"),
        tag: |t| t.s("더블 룻 · 금속탐지기", "Double loot · metal detector"),
        items: &[JUNK_SCAN, JUNK_ELEC, JUNK_TOOLBOX],
        line: |t| t.s(
            "아이템 ID metal_scanner. 룻이 나온 수색에서 추가 1회 뽑기 확률(기본 ~15–20%). Electronic Parts로 +5%씩, 최대 100%.",
            "Item ID metal_scanner. On a loot hit, chance of a second base-pool draw (~15–20% start). +5% per Electronic Parts, cap 100%.",
        ),
        notes: |t| t.s(
            "Dr. Jackson에서 구매(미보유 시 50%). 부상/공수색에는 발동 안 함. 스캐너 1대만 유효. Toolbox 안에 넣어도 됩니다.",
            "Buy from Dr. Jackson (50% if you lack one). No roll on injury/empty searches. Only one scanner counts. Fits in a Toolbox.",
        ),
    },
    JunkCard {
        icon: "game/junk-plasma.png",
        name: |t| t.s("플라즈마 커터", "Plasma Cutter"),
        tag: |t| t.s("스크랩 +10%", "Scrap +10%"),
        items: &[JUNK_PLASMA, JUNK_SCRAP, JUNK_TOOLBOX],
        line: |t| t.s(
            "아이템 ID welder. 성공 수색마다 Scrap Metal 추가 10%. 기본가 80 cr. 고장 기계 해체에도 사용.",
            "Item ID welder. +10% Scrap Metal on each successful search. Base 80 cr. Also cuts broken machines for scrap.",
        ),
        notes: |t| t.s(
            "Screwdriver(+나사)·Wire Cutter(+전선)와 같은 방식으로 툴 보너스가 따로 굴러갑니다. Handy 시작 특성이면 Shabby 커터를 받습니다.",
            "Separate from Screwdriver (+screws) and Wire Cutter (+wire) tool rolls. Handy start gives a Shabby cutter.",
        ),
    },
    JunkCard {
        icon: "game/junk-wirecutter.png",
        name: |t| t.s("핸드 툴 세트", "Hand tool set"),
        tag: |t| t.s("전선 · 나사 · 지렛대", "Wire · screws · crowbar"),
        items: &[JUNK_WIRECUT, JUNK_DRIVER, JUNK_CROW],
        line: |t| t.s(
            "성공 수색 후 각 10%: Wire Cutter→Wire, Screwdriver→Metal Screws. Crowbar는 잔해/오프닝용.",
            "After a loot hit, 10% each: Wire Cutter → Wire, Screwdriver → Metal Screws. Crowbar for debris/openings.",
        ),
        notes: |t| t.s(
            "툴은 소모되지 않습니다(잔해 더미 Hoarder 루트 제외). Toolbox(4×3)에 넣어 애프터아워 자리를 아끼세요.",
            "Tools are not consumed on normal scav (except Hoarder debris piles). Pack them in a Toolbox (4×3) to free bag space.",
        ),
    },
    JunkCard {
        icon: "game/junk-furnace.png",
        name: |t| t.s("용광로", "Furnace"),
        tag: |t| t.s("정크 · 제련", "Junk · smelt"),
        items: &[JUNK_FURNACE, JUNK_SCRAP, JUNK_INGOT, JUNK_FLUX],
        line: |t| t.s(
            "Junk Processing 모듈: 6 Junk → 4 Scrap(제련 비운 밤만). 제련: Scrap/Ore ×2 → Ingot ×1. Blast 모듈이면 Scrap ×3 → Ingot ×2.",
            "Junk Processing module: 6 Junk → 4 Scrap (only if smelting is empty). Smelt: Scrap/Ore ×2 → Ingot ×1. Blast: Scrap ×3 → Ingot ×2.",
        ),
        notes: |t| t.s(
            "같은 밤엔 제련이 정크 처리보다 우선. Flux는 순도 업이 이득일 때만. 전원·출력 칸을 막지 마세요.",
            "Smelting wins over junk processing the same night. Flux only when purity pays off. Keep power and output clear.",
        ),
    },
    JunkCard {
        icon: "game/junk-scrap.png",
        name: |t| t.s("재료 루프", "Material loop"),
        tag: |t| t.s("손님 · 덤프", "Buyers · dump"),
        items: &[JUNK_SCRAP, JUNK_WIRE, JUNK_ELEC, JUNK_INGOT],
        line: |t| t.s(
            "하층 Junker: Scrap 3–4, Wire 2–3, Filament 2–3, Electronics 1–2. 인트로 2일차는 33% 도매.",
            "Lower-Level Junkers: Scrap 3–4, Wire 2–3, Filament 2–3, Electronics 1–2. Day-2 intro visit is 33% wholesale.",
        ),
        notes: |t| t.s(
            "덤프 기본 시도 5회/방문. 부상은 시도마다 증가(플래시로 절반). 잉곳·스크랩은 총기 인쇄/케이지 확장에도 씁니다.",
            "Dump visits start at 5 attempts; injury odds climb each try (flashlight halves). Ingots/scrap also feed gun printing and cage expands.",
        ),
    },
];

#[component]
fn JunkRoster(help: RwSignal<bool>) -> impl IntoView {
    let tx = use_tx();
    let active = RwSignal::new(0usize);
    view! {
        <section class="panel fish-roster">
            <h3>{move || tx.with(|t| t.s("장비 · 올려서 상세", "Gear · hover for details"))}</h3>
            <p class="panel-help">{move || tx.with(|t| t.s(
                "아이콘에 마우스를 올리거나 탭/포커스하면, 아래 칸에 효과·재료·주의사항이 나옵니다.",
                "Hover, tap or focus an icon — effects, materials and notes appear in the panel below.",
            ))}</p>
            <div class="fish-grid" role="list">
                {JUNK_CARDS.iter().enumerate().map(|(i, card)| {
                    let icon = card.icon;
                    let name = card.name;
                    let tag = card.tag;
                    view! {
                        <button
                            type="button"
                            class="fish-item"
                            class:on=move || active.get() == i
                            role="listitem"
                            on:mouseenter=move |_| active.set(i)
                            on:focus=move |_| active.set(i)
                            on:click=move |_| { help.set(false); active.set(i); }
                        >
                            <img class="px fish-ico" src=icon width="88" height="50" alt="" />
                            <span class="fish-name">{move || tx.with(|t| name(t))}</span>
                            <span class="fish-diet">{move || tx.with(|t| tag(t))}</span>
                        </button>
                    }
                }).collect_view()}
                <HelpCard open=help />
            </div>
            <div class="fish-detail" aria-live="polite">
                {move || {
                    let i = active.get().min(JUNK_CARDS.len().saturating_sub(1));
                    let card = &JUNK_CARDS[i];
                    let icon = card.icon;
                    let name = card.name;
                    let tag = card.tag;
                    let line = card.line;
                    let notes = card.notes;
                    let items = card.items;
                    view! {
                        <div class="fish-detail-inner">
                            <div class="fish-pop-head">
                                <img class="px" src=icon width="112" height="63" alt="" />
                                <div>
                                    <b>{move || tx.with(|t| name(t))}</b>
                                    <span>{move || tx.with(|t| tag(t))}</span>
                                </div>
                            </div>
                            <p class="fish-pop-line">{move || tx.with(|t| line(t))}</p>
                            <div class="fish-feeds">
                                <span class="fish-feeds-lab">{move || tx.with(|t| t.s("관련 아이템", "Related items"))}</span>
                                <div class="fish-feed-row">
                                    {items.iter().map(|f| {
                                        let src = f.src;
                                        let label = f.label;
                                        view! {
                                            <span class="fish-feed">
                                                <img class="px" src=src width="36" height="28" alt="" />
                                                <span>{move || tx.with(|t| label(t))}</span>
                                            </span>
                                        }
                                    }).collect_view()}
                                </div>
                            </div>
                            <p class="fish-pop-note">{move || tx.with(|t| notes(t))}</p>
                        </div>
                    }
                }}
            </div>
        </section>
    }
}

/// 고물상 / Junker · scavenger + furnace loop (specialization still WIP).
#[component]
pub fn JunkPage() -> impl IntoView {
    let steps: Vec<(TxText, TxText, Vec<GPic>)> = vec![
        (
            |t| t.s("스크랩 공급부터 잡기", "Secure a scrap supply"),
            |t| t.s(
                "인트로 2일차 Junker 방문(도매 할인)과 5일차 스캐빈저 스크랩 거래를 챙기세요. 하층 손님 중 Junker는 스크랩 3~4, 전선·필라멘트·전자부품을 팝니다.",
                "Take the Day-2 Junker intro visit (wholesale discount) and the Day-5 scavenger scrap trade. Lower-Level Junkers sell 3–4 Scrap Metal plus wire, filament and electronics.",
            ),
            vec![
                gp("game/junk.png", "정크", "Junk", false),
                gp("game/junk-scrap.png", "스크랩", "Scrap", false),
                gp("game/junk-wire.png", "전선", "Wire", false),
                gp("game/gun-filament.png", "필라멘트", "Filament", false),
                gp("game/junk-electronics.png", "전자부품", "Electronics", false),
            ],
        ),
        (
            |t| t.s("용광로와 전원 준비", "Set up the Furnace and power"),
            |t| t.s(
                "용광로를 두고 Energy Cell(또는 전력)을 넣으세요. 전원·출력 칸이 막히면 밤새 아무 것도 안 나옵니다.",
                "Place a Furnace and fit an Energy Cell (or grid power). No power or a blocked output means nothing overnight.",
            ),
            vec![gp("game/junk-furnace.png", "용광로", "Furnace", true)],
        ),
        (
            |t| t.s("정크 → 스크랩 (모듈 밤)", "Junk → scrap (module night)"),
            |t| t.s(
                "Furnace Module (Junk Processing)를 끼우고 정크 6개를 넣으세요. 그 밤에는 일반 제련 레시피를 비워 두세요. 모듈은 6 Junk → 4 Scrap Metal입니다.",
                "Install Furnace Module (Junk Processing) and load 6 Junk. Leave normal smelting empty that night. The module turns 6 Junk into 4 Scrap Metal.",
            ),
            vec![
                gp("game/junk-furnace.png", "용광로", "Furnace", true),
                gp("game/junk.png", "정크", "Junk", false),
                gp("game/junk-scrap.png", "스크랩", "Scrap", false),
            ],
        ),
        (
            |t| t.s("스크랩 → 잉곳 (제련 밤)", "Scrap → ingot (smelt night)"),
            |t| t.s(
                "스크랩 금속 2개(또는 광석 2개)를 넣고 하룻밤 돌리세요. 광석이 순도가 더 높습니다. Flux는 순도를 올릴 때만 쓰세요.",
                "Load two Scrap Metal (or two Metal Ore) and sleep. Ore makes a higher-purity ingot. Use Flux only when the purity upgrade is worth it.",
            ),
            vec![
                gp("game/junk-furnace.png", "용광로", "Furnace", true),
                gp("game/junk-scrap.png", "스크랩", "Scrap", false),
                gp("game/junk-ingot.png", "잉곳", "Ingot", false),
                gp("game/junk-flux.png", "플럭스", "Flux", false),
            ],
        ),
        (
            |t| t.s("덤프 툴 챙기고 수색", "Pack scav tools, then dump"),
            |t| t.s(
                "애프터아워에 Flashlight(부상↓)·Scav Scanner(더블 룻)·Plasma Cutter(+스크랩 10%)·Wire Cutter/Screwdriver를 Toolbox에 넣고 덤프를 도세요. 기본 시도 5회.",
                "After hours, pack Flashlight (injury↓), Scav Scanner (double loot), Plasma Cutter (+10% scrap), Wire Cutter/Screwdriver in a Toolbox, then dump. Base 5 attempts.",
            ),
            vec![
                gp("game/junk-flashlight.png", "플래시", "Flashlight", false),
                gp("game/junk-scanner.png", "스캐너", "Scanner", false),
                gp("game/junk-plasma.png", "플라즈마", "Plasma", false),
                gp("game/junk-wirecutter.png", "니퍼", "Wire cutter", false),
                gp("game/junk-screwdriver.png", "드라이버", "Screwdriver", false),
                gp("game/junk-toolbox.png", "툴박스", "Toolbox", false),
            ],
        ),
        (
            |t| t.s("재료 손님에게 팔기", "Sell to material buyers"),
            |t| t.s(
                "잉곳·스크랩·전선·필라멘트를 재료 손님/제작 루프에 넘기세요. 물질(Substance)을 사 가려는 Junker에게는 싸게 넘기지 말고 여유 분만 파세요.",
                "Feed ingots, scrap, wire and filament into crafting or material buyers. Junkers also buy substances cheap — only sell surplus.",
            ),
            vec![
                gp("game/junk-ingot.png", "잉곳", "Ingot", false),
                gp("game/junk-scrap.png", "스크랩", "Scrap", false),
                gp("game/junk-wire.png", "전선", "Wire", false),
                gp("game/gun-filament.png", "필라멘트", "Filament", false),
            ],
        ),
    ];
    let tips: Vec<TxText> = vec![
        |t| t.s(
            "같은 밤에 제련과 정크 처리는 동시에 안 됩니다. 제련이 우선입니다.",
            "Smelting and junk processing do not run the same night. Smelting wins.",
        ),
        |t| t.s(
            "툴 보너스는 중첩 종류만 따로 굴러갑니다. 같은 Flashlight/Scanner를 여러 개 들고 있어도 한 번만 적용됩니다.",
            "Different tool bonuses roll separately; duplicate Flashlights/Scanners still count once.",
        ),
        |t| t.s(
            "시작 직업 Junker(용광로·스캐빈저 평판·스캐 장비)는 로드맵상 추후 해금 예정입니다.",
            "The Junker start (furnace, scavenger rep, scav gear) is still marked Coming Soon on the roadmap.",
        ),
        |t| t.s(
            "수치 출처: wiki Flashlight / Scav Scanner / Plasma Cutter / Scrap Metal, scavenging 가이드. 패치로 바뀔 수 있습니다.",
            "Figures from wiki Flashlight / Scav Scanner / Plasma Cutter / Scrap Metal and scavenging guides. Patches may change them.",
        ),
    ];
    let help = RwSignal::new(false);
    view! {
        <GuideShell
            help=help
            title=|t| t.s("고물상", "Junker")
            blurb=|t| t.s(
                "고물·스크랩·용광로 루프입니다. 시작 직업 ‘Junker’는 아직 Coming Soon이지만, 스크랩 매입·정크 처리·제련·덤프 툴은 지금도 됩니다.",
                "Junk, scrap and furnace loop. The Junker start is still Coming Soon, but buying scrap, processing junk, smelting and dump tools already work.",
            )
            icon="game/junk.png"
            note=|t| t.s(
                "목표: 정크/스크랩을 모아 잉곳으로 바꾸고, 플래시·스캐너·커터로 덤프 효율을 올린 뒤 재료 손님을 굴립니다.",
                "Goal: turn junk/scrap into ingots, boost dump runs with flashlight/scanner/cutter, and keep material buyers moving.",
            )
            steps=steps
            tips=tips
        >
            <JunkRoster help=help />
        </GuideShell>
    }
}

/// 양식업자 / Aquafarmer.
#[component]
pub fn AquaPage() -> impl IntoView {
    let steps: Vec<(TxText, TxText, Vec<GPic>)> = vec![
        (
            |t| t.s("RAS 배치와 전원", "Place the RAS and power it"),
            |t| t.s(
                "시작 시 Shabby RAS 2대(각각 물탱크·Energy Cell 50)를 두세요. 물이 부족하면 알·치어가 죽습니다. Ghostwater 주전자 2개가 따라옵니다.",
                "Place the two Shabby RAS units (each with a water tank and a 50-charge Energy Cell). Low water kills roe and fry. You also get two Ghostwater jugs.",
            ),
            vec![
                gp("game/fish-tilapia.png", "틸라피아", "Tilapia", false),
                gp("game/water-ration.png", "물", "Water", false),
            ],
        ),
        (
            |t| t.s("암수·알 넣기", "Stock the pair and roe"),
            |t| t.s(
                "성어 암수 틸라피아와 수정란을 탱크에 넣으세요. 같은 종 수컷이 있어야 알이 수정됩니다.",
                "Put the adult male and female Tilapia plus the fertilized roe in a tank. A fed adult male of the same species fertilizes plain roe.",
            ),
            vec![gp("game/fish-tilapia.png", "틸라피아", "Tilapia", false)],
        ),
        (
            |t| t.s("사료 디스펜서 채우기", "Fill the feed dispenser"),
            |t| t.s(
                "Industrial Fish Feed를 디스펜서에 넣으세요. 배고픈 잡식/육식어는 알·치어·작은 고기를 잡아먹습니다. Gutterflow Pellet은 싸지만 잡식만 먹고, 일반 틸라피아는 펠릿 비중이 25%를 넘으면 고기 등급이 망가집니다.",
                "Load Industrial Fish Feed. Hungry omnivores/carnivores eat roe, fry and small fish. Gutterflow Pellets are cheap and omnivore-only; on normal Tilapia, over 25% pellets taints meat grade.",
            ),
            vec![
                gp("game/feed-industrial.png", "산업 사료", "Industrial feed", false),
                gp("game/feed-gutterflow.png", "거터 펠릿", "Gutterflow", false),
            ],
        ),
        (
            |t| t.s("성장 단계 보기", "Watch the life stages"),
            |t| t.s(
                "틸라피아: 알(0) → 치어(1) → 유어 50 g(3) → 아성어 200 g(5) → 성어 450 g(8) → 노령 600 g(13). 27일부터 매일 50% 노환 사망 굴림.",
                "Tilapia: roe (0) → fry (1) → juvenile 50 g (3) → adolescent 200 g (5) → adult 450 g (8) → elder 600 g (13). From day 27 each night has a 50% old-age death roll.",
            ),
            vec![gp("game/fish-tilapia.png", "틸라피아", "Tilapia", false)],
        ),
        (
            |t| t.s("번식 루프", "Run the breeding loop"),
            |t| t.s(
                "포만 성어 암컷은 밤마다 15%로 알을 낳습니다. 포만 수컷이 있으면 수정 → 다음날 치어. 번식 스톡은 Marking Pen으로 표시하고 Auto Butcher의 Keep breeders를 켜세요.",
                "A fed adult female has a 15% nightly chance to lay roe. A fed male fertilizes it, then fry hatch next day. Mark breeders and enable Auto Butcher Keep breeders.",
            ),
            vec![gp("game/fish-tilapia.png", "번식 스톡", "Breeders", false)],
        ),
        (
            |t| t.s("도축과 판매", "Butcher and sell"),
            |t| t.s(
                "칼로리 순으로 Large/보통/Small/Tiny 필렛이 나오고, 25 kcal 이상 남으면 Fish Scrap 1. Kitchen Knife로 산 고기→사체→필렛. Gutter Tilapia는 오염을 먹지만 고기 효율은 낮습니다.",
                "Calories split into Large/normal/Small/Tiny fillets; ≥25 kcal left makes one Fish Scrap. Knife: live → carcass → fillets. Gutter Tilapia cleans contaminants but yields less meat.",
            ),
            vec![
                gp("game/fish-tilapia.png", "틸라피아", "Tilapia", false),
                gp("game/fish-gutter.png", "거터", "Gutter", false),
            ],
        ),
    ];
    let tips: Vec<TxText> = vec![
        |t| t.s(
            "고기를 먹이면 틸라피아 성장 +25%, Industrial Feed만 쓰면 최대 −25%.",
            "Meat in the diet speeds Tilapia by +25%; Industrial Feed alone can slow growth by up to −25%.",
        ),
        |t| t.s(
            "직업이 아니면 Wild’s Network Aquaculture(400 favor, Water Trading 선행)로 키트를 받고, 은퇴 양식업자가 주 1회 방문합니다.",
            "Without the start, buy Aquaculture in Wild’s Network (400 favor, needs Water Trading) for a kit; a retired aquafarmer visits weekly.",
        ),
        |t| t.s(
            "시작 렌트가 높고 시작 크레딧은 150입니다. 수치 출처: wiki Aquafarmer, aquaculture 가이드.",
            "Starting rent is higher and cash is 150. Figures from the Aquafarmer wiki and aquaculture guides.",
        ),
    ];
    let help = RwSignal::new(false);
    view! {
        <GuideShell
            help=help
            title=|t| t.s("양식업자", "Aquafarmer")
            blurb=|t| t.s(
                "순환 양식(RAS)으로 틸라피아를 키워 살코기와 알을 팝니다. 시작 키트는 RAS 2대, 성어 암수, 수정란, 사료입니다.",
                "Raise tilapia in recirculating tanks for fillets and roe. The start kit is two RAS units, an adult pair, fertilized roe and feed.",
            )
            icon="game/aqua.png"
            note=|t| t.s(
                "목표: 먹이·물·공간을 유지한 채 번식 스톡을 남기고, 다 큰 고기만 도축합니다.",
                "Goal: keep feed, water and space stable, spare breeders, and butcher only grown meat fish.",
            )
            steps=steps
            tips=tips
        >
            <FishRoster help=help />
        </GuideShell>
    }
}

/// 쥐 사육사 / Rat Wrangler.
#[component]
pub fn RatPage() -> impl IntoView {
    let steps: Vec<(TxText, TxText, Vec<GPic>)> = vec![
        (
            |t| t.s("케이지에 쥐와 먹이", "Cage, rats and food"),
            |t| t.s(
                "케이지에 쥐 6마리와 Livestock Feed Dispenser를 확인하세요. 디스펜서 목표 포만은 기본 85%(약 425/500). 배가 400 아래로 오래 가면 성장이 죽습니다.",
                "Confirm six rats and the Livestock Feed Dispenser in the cage. Default feed-to is 85% (~425/500). Hunger under 400 slows growth.",
            ),
            vec![
                gp("game/rat-adult.png", "쥐", "Rat", false),
                gp("game/rat-feed.png", "사료", "Feed", false),
                gp("game/rat-feed-pilk.png", "필크", "Pilk", false),
            ],
        ),
        (
            |t| t.s("암수·번식 표시", "Sex check and mark breeders"),
            |t| t.s(
                "암수 3쌍인지 보고, 남길 번식쌍에 Marking Pen을 쓰세요. 생후 3일부터 번식 가능. 임신 3밤, 한배 약 3마리(±1).",
                "Confirm three pairs and mark keepers with the Marking Pen. Mature from day 3. Pregnancy lasts 3 nights; litter about 3 (±1).",
            ),
            vec![gp("game/rat-adult.png", "번식쌍", "Breeders", false)],
        ),
        (
            |t| t.s("밀도·위생 관리", "Control crowding and hygiene"),
            |t| t.s(
                "성체 기준 30칸 케이지에 6마리면 이미 밀집 1단계(>55%). 70%/90%에서 약한 개체를 죽일 수 있습니다. 분변·사체가 25%를 넘기 전에 Cleaner Robot으로 치우세요.",
                "Six adults in a 30-cell cage already hit crowding tier 1 (>55%). At 70%/90% they can kill lighter cage-mates. Clear feces/corpses before 25% with a Cleaner Robot.",
            ),
            vec![gp("game/rat-adult.png", "성체", "Adult", false)],
        ),
        (
            |t| t.s("케이지 확장·수리", "Expand and repair the cage"),
            |t| t.s(
                "기본 10×3, 내구 100. 금속 잉곳을 올려 행을 늘리면(최대 10×8) 내구 최대치 +20. 스크랩으로 최대치의 50%를 수리. 내구 20 미만이면 탈출 위험이 생깁니다.",
                "Starts 10×3 at 100 durability. Drop a metal ingot to add a row (up to 10×8, +20 max durability). Scrap repairs 50% of max. Below 20 durability, escapes begin.",
            ),
            vec![
                gp("game/junk-ingot.png", "잉곳", "Ingot", false),
                gp("game/junk-scrap.png", "스크랩", "Scrap", false),
            ],
        ),
        (
            |t| t.s("도축", "Butcher"),
            |t| t.s(
                "Meat Cleaver: 산 쥐에 한 번(사망), 사체에 한 번(분할). Auto Butcher는 무게(기본 ≥400 g) 또는 나이로 자르고, Keep breeders·병든 개체 도태를 켤 수 있습니다. 산출: 400 g→Raw Meat, 나머지 200/100 g 조각.",
                "Meat Cleaver: once on a live rat (kill), once on the carcass (cuts). Auto Butcher can use weight (default ≥400 g) or age, with Keep breeders. Yield: one Raw Meat per 400 g, then 200/100 g pieces.",
            ),
            vec![
                gp("game/rat-tool-cleaver.png", "클리버", "Cleaver", true),
                gp("game/rat-adult.png", "쥐", "Rat", false),
            ],
        ),
        (
            |t| t.s("함정으로 보충", "Top up with traps"),
            |t| t.s(
                "Mouse Trap(50 cr)에 Processed Cheese를 넣으면 밤마다 50%로 생후 3~7일 쥐를 잡습니다. 빈 함정은 1%. 치즈는 성공 시 소비, 실패 시 25%로 사라집니다.",
                "A Mouse Trap (50 cr) with Processed Cheese has a 50% nightly catch (ages 3–7). Empty traps are 1%. Cheese is used on a catch, and 25% of misses still eat it.",
            ),
            vec![
                gp("game/rat-tool-trap.png", "쥐덫", "Trap", true),
                gp("game/rat-feed-cheese.png", "치즈", "Cheese", false),
            ],
        ),
    ];
    let tips: Vec<TxText> = vec![
        |t| t.s(
            "쥐고기는 프리온: 평균 Immunity 30이면 감염 70%. 디스펜서에 들어갔다면 Empty로 칼로리를 버리세요.",
            "Rat meat = prions: ~70% catch at Immunity 30. If it hit the dispenser, Empty its calories.",
        ),
        |t| t.s(
            "평균 쥐 한 마리는 10일까지 약 950 kcal(Pilk ≈25 cr)를 먹고 고기 가치 ≈174 → 순이익 ≈149.",
            "One average rat eats ~950 kcal by day 10 (~25 cr of Pilk) for ~174 meat value → ~149 profit.",
        ),
        |t| t.s(
            "직업이 아니면 Mouse Trap으로 첫 쥐를 잡고, Wild’s Network Ranching(Mark Up 750)으로 주간 Rat Rancher를 엽니다.",
            "Without the start, bait a Mouse Trap, then buy Ranching in Wild’s Network (750 on Mark Up) for a weekly Rat Rancher.",
        ),
        |t| t.s(
            "수치 출처: probablystolen.gamertw.com rat ranching, Rat Wrangler wiki (v1.0). 패치로 바뀔 수 있습니다.",
            "Figures from the rat ranching guide and Rat Wrangler wiki (v1.0). Patches may change them.",
        ),
    ];
    let help = RwSignal::new(false);
    view! {
        <GuideShell
            help=help
            title=|t| t.s("쥐 사육사", "Rat Wrangler")
            blurb=|t| t.s(
                "케이지에서 쥐를 키워 고기로 팝니다. 시작 키트는 Animal Cage(+사료 디스펜서), 암수 3쌍, Meat Cleaver, 라벨러, 면역 세럼, Nutrifruit입니다.",
                "Breed rats in a cage for meat. The start kit is an Animal Cage (with feed dispenser), three pairs, a Meat Cleaver, labeler, immunity serum and Nutrifruit.",
            )
            icon="game/rat.png"
            note=|t| t.s(
                "목표: 먹이·위생·공간을 유지하고, 번식쌍을 남긴 채 400 g 전후에서 도축합니다.",
                "Goal: keep food, hygiene and space in check, spare breeders, and butcher around 400 g.",
            )
            steps=steps
            tips=tips
        >
            <RatRoster help=help />
        </GuideShell>
    }
}

struct GunCard {
    icon: &'static str,
    name: TxText,
    tag: TxText,
    items: &'static [FeedIcon],
    line: TxText,
    notes: TxText,
}

const GUN_FILAMENT: FeedIcon = FeedIcon {
    src: "game/gun-filament.png",
    label: |t| t.s("3D Filament", "3D Filament"),
};
const GUN_PARTS: FeedIcon = FeedIcon {
    src: "game/gun-parts.png",
    label: |t| t.s("Gun Parts", "Gun Parts"),
};
const GUN_METAL: FeedIcon = FeedIcon {
    src: "game/gun-mod-metal.png",
    label: |t| t.s("Metal Printer", "Metal Printer"),
};
const GUN_CNC: FeedIcon = FeedIcon {
    src: "game/gun-mod-cnc.png",
    label: |t| t.s("CNC Module", "CNC Module"),
};
const GUN_PERMIT: FeedIcon = FeedIcon {
    src: "game/gun-permit.png",
    label: |t| t.s("Weapon Permit", "Weapon Permit"),
};
const GUN_MAG22: FeedIcon = FeedIcon {
    src: "game/gun-mag22.png",
    label: |t| t.s(".22 Magazine", ".22 Magazine"),
};
const GUN_MAG10: FeedIcon = FeedIcon {
    src: "game/gun-mag10.png",
    label: |t| t.s("10mm Magazine", "10mm Magazine"),
};
const GUN_DRIVER: FeedIcon = FeedIcon {
    src: "game/gun-screwdriver.png",
    label: |t| t.s("Screwdriver", "Screwdriver"),
};

const GUN_CARDS: &[GunCard] = &[
    GunCard {
        icon: "game/gun-liberator.png",
        name: |t| t.s("Liberator", "Liberator"),
        tag: |t| t.s("필라멘트 권총", "Filament pistol"),
        items: &[GUN_FILAMENT, GUN_MAG22, GUN_PERMIT],
        line: |t| t.s(
            "모듈 없음. Filament ×2 → 1정(진행 50) 또는 ×3 → 2정(진행 60). 칩 ≈250/400 cr.",
            "No module. Filament ×2 → 1 pistol (progress 50) or ×3 → 2 (progress 60). Chip ≈250/400 cr.",
        ),
        notes: |t| t.s(
            ".22 탄창·하이캡·확장 탄창이 맞습니다. Permit I(Low)면 합법 판매. 시작 키트에도 Poor/New 각 1정이 있습니다.",
            "Takes .22 / high-cap / extended mags. Permit I (Low) makes sales legal. Start kit includes Poor and New copies.",
        ),
    },
    GunCard {
        icon: "game/gun-nestfire.png",
        name: |t| t.s("Nestfire Compact", "Nestfire Compact"),
        tag: |t| t.s("프레임 → Gun Part", "Frame → Gun Part"),
        items: &[GUN_METAL, GUN_CNC, GUN_PARTS, GUN_MAG22],
        line: |t| t.s(
            "Metal+CNC. Metal Ingot ×1 → Nestfire Frame(진행 60). 인벤에서 Gun Part를 프레임에 쓰면 완성총.",
            "Metal+CNC. Metal Ingot ×1 → Nestfire Frame (progress 60). Use a Gun Part on the frame in inventory to finish.",
        ),
        notes: |t| t.s(
            "프레임만으로는 총이 아닙니다. 탄창·개머리판 등 다른 출력물은 조립에 쓸 수 없습니다. 인쇄 품질이 기본 스탯에 남습니다.",
            "A frame is not a gun yet. Magazines and other prints will not assemble it. Print quality carries into base stats.",
        ),
    },
    GunCard {
        icon: "game/gun-ironcraft.png",
        name: |t| t.s("Ironcraft 10", "Ironcraft 10"),
        tag: |t| t.s("10mm 프레임", "10mm frame"),
        items: &[GUN_METAL, GUN_CNC, GUN_PARTS, GUN_MAG10],
        line: |t| t.s(
            "Metal+CNC. Metal Ingot ×1 + Scrap ×1 → Ironcraft Frame(진행 70). 역시 Gun Part로 조립.",
            "Metal+CNC. Metal Ingot ×1 + Scrap ×1 → Ironcraft Frame (progress 70). Assemble with a Gun Part.",
        ),
        notes: |t| t.s(
            "10mm / 하이캡 / 확장 탄창. Sentinel Mk. III와 탄창 호환. Metal Printer 모듈이 먼저 필요합니다.",
            "Takes 10mm / high-cap / extended mags (shared with Sentinel Mk. III). Needs the Metal Printer module first.",
        ),
    },
    GunCard {
        icon: "game/gun-parts.png",
        name: |t| t.s("Gun Parts", "Gun Parts"),
        tag: |t| t.s("수리 · 조립", "Refurbish · assemble"),
        items: &[GUN_PARTS, GUN_DRIVER, GUN_METAL, GUN_CNC],
        line: |t| t.s(
            "인쇄: Metal+CNC, Ingot ×1 → Parts ×3(진행 30). 또는 Screwdriver로 일반 총을 분해.",
            "Print: Metal+CNC, Ingot ×1 → Parts ×3 (progress 30). Or dismantle an ordinary gun with a Screwdriver.",
        ),
        notes: |t| t.s(
            "보관 중인 총에 Parts를 쓰면 컨디션 1단계 상승 시도(Poor→…→Excellent). 성공/실패 모두 Parts 소모, 반복하면 성공률↑.",
            "Use Parts on an owned gun to try one condition step (Poor→…→Excellent). Success or fail still spends Parts; repeats raise the chance.",
        ),
    },
    GunCard {
        icon: "game/gun-mod-metal.png",
        name: |t| t.s("프린터 모듈", "Printer modules"),
        tag: |t| t.s("Metal · CNC · Batch", "Metal · CNC · Batch"),
        items: &[GUN_METAL, GUN_CNC, GUN_FILAMENT],
        line: |t| t.s(
            "없음: 필라멘트/스크랩 칩(.22탄창·조준기). Metal(300): 전투칼·10mm탄창. Metal+CNC(400): 프레임·Parts.",
            "None: filament/scrap chips (.22 mags, sights). Metal (300): combat blades, 10mm mags. Metal+CNC (400): frames & Parts.",
        ),
        notes: |t| t.s(
            "Melee Batch(250)는 근접 칩에만 +1정, 총기/Parts에는 무효이고 전력·시간을 더 먹습니다. 목요일 Retired Gunsmith가 모듈을 팝니다.",
            "Melee Batch (250) adds one melee print only — ignored by firearm/Parts chips, and it burns extra power/time. Thursday Retired Gunsmith sells modules.",
        ),
    },
    GunCard {
        icon: "game/gun-permit.png",
        name: |t| t.s("허가증", "Weapon permits"),
        tag: |t| t.s("Security 평판", "Security reputation"),
        items: &[GUN_PERMIT],
        line: |t| t.s(
            "I: 300 cr · 전달 Security 20 · 회수 <0 · Low. II: 600/50/30 · Medium. III: 900/80/60 · High.",
            "I: 300 cr · deliver @ Security 20 · revoke <0 · Low. II: 600/50/30 · Medium. III: 900/80/60 · High.",
        ),
        notes: |t| t.s(
            "허가증이 있으면 해당 등급 총·탄약이 밀수품으로 안 잡히지만 밀수 할증은 절반. 쇼케이스에 두면 총기 손님 확률이 오릅니다.",
            "A permit stops that class counting as contraband, but you keep only half the contraband markup. Displaying one raises gun-buyer visits.",
        ),
    },
];

#[component]
fn GunRoster(help: RwSignal<bool>) -> impl IntoView {
    let tx = use_tx();
    let active = RwSignal::new(0usize);
    view! {
        <section class="panel fish-roster">
            <h3>{move || tx.with(|t| t.s("인쇄 · 올려서 상세", "Print jobs · hover for details"))}</h3>
            <p class="panel-help">{move || tx.with(|t| t.s(
                "아이콘에 마우스를 올리거나 탭/포커스하면, 아래 칸에 재료·모듈·주의사항이 나옵니다.",
                "Hover, tap or focus an icon — materials, modules and notes appear in the panel below.",
            ))}</p>
            <div class="fish-grid" role="list">
                {GUN_CARDS.iter().enumerate().map(|(i, card)| {
                    let icon = card.icon;
                    let name = card.name;
                    let tag = card.tag;
                    view! {
                        <button
                            type="button"
                            class="fish-item"
                            class:on=move || active.get() == i
                            role="listitem"
                            on:mouseenter=move |_| active.set(i)
                            on:focus=move |_| active.set(i)
                            on:click=move |_| { help.set(false); active.set(i); }
                        >
                            <img class="px fish-ico" src=icon width="88" height="50" alt="" />
                            <span class="fish-name">{move || tx.with(|t| name(t))}</span>
                            <span class="fish-diet">{move || tx.with(|t| tag(t))}</span>
                        </button>
                    }
                }).collect_view()}
                <HelpCard open=help />
            </div>
            <div class="fish-detail" aria-live="polite">
                {move || {
                    let i = active.get().min(GUN_CARDS.len().saturating_sub(1));
                    let card = &GUN_CARDS[i];
                    let icon = card.icon;
                    let name = card.name;
                    let tag = card.tag;
                    let line = card.line;
                    let notes = card.notes;
                    let items = card.items;
                    view! {
                        <div class="fish-detail-inner">
                            <div class="fish-pop-head">
                                <img class="px" src=icon width="112" height="63" alt="" />
                                <div>
                                    <b>{move || tx.with(|t| name(t))}</b>
                                    <span>{move || tx.with(|t| tag(t))}</span>
                                </div>
                            </div>
                            <p class="fish-pop-line">{move || tx.with(|t| line(t))}</p>
                            <div class="fish-feeds">
                                <span class="fish-feeds-lab">{move || tx.with(|t| t.s("관련 아이템", "Related items"))}</span>
                                <div class="fish-feed-row">
                                    {items.iter().map(|f| {
                                        let src = f.src;
                                        let label = f.label;
                                        view! {
                                            <span class="fish-feed">
                                                <img class="px" src=src width="36" height="28" alt="" />
                                                <span>{move || tx.with(|t| label(t))}</span>
                                            </span>
                                        }
                                    }).collect_view()}
                                </div>
                            </div>
                            <p class="fish-pop-note">{move || tx.with(|t| notes(t))}</p>
                        </div>
                    }
                }}
            </div>
        </section>
    }
}

/// 총기공 / Gunsmith · 3D print + permit loop.
#[component]
pub fn GunPage() -> impl IntoView {
    let steps: Vec<(TxText, TxText, Vec<GPic>)> = vec![
        (
            |t| t.s("프린터 전원·칩", "Power and chip the printer"),
            |t| t.s(
                "3D Printer 상태를 보고 Energy Cell을 넣으세요. 칩이 제품·재료·필요 모듈을 정합니다. 시작기는 Shabby에 Eco+Corrupted가 끼어 있을 수 있습니다.",
                "Check the 3D Printer, seat an Energy Cell, then insert a chip — it picks the product, materials and modules. Starters can be Shabby with stuck Eco + Corrupted modules.",
            ),
            vec![gp("game/gun-printer.png", "프린터", "Printer", true)],
        ),
        (
            |t| t.s("재료 넣고 밤새 인쇄", "Load materials and print overnight"),
            |t| t.s(
                "Filament / Scrap / Ingot과 출력 공간을 맞춘 뒤 밤을 넘기세요. 큰 작업은 진행도가 높아 여러 밤이 걸립니다. 멈추면 칩·수량·모듈·전력·공간을 다시 보세요.",
                "Load filament, scrap or ingots and leave output room, then wait nights. High progress jobs span multiple nights. If it stalls, recheck chip, amounts, modules, power and space.",
            ),
            vec![
                gp("game/gun-printer.png", "프린터", "Printer", true),
                gp("game/gun-filament.png", "필라멘트", "Filament", false),
                gp("game/junk-scrap.png", "스크랩", "Scrap", false),
                gp("game/junk-ingot.png", "잉곳", "Ingot", false),
            ],
        ),
        (
            |t| t.s("프레임은 Gun Part로 조립", "Assemble frames with Gun Parts"),
            |t| t.s(
                "Nestfire/Ironcraft 프레임은 총이 아닙니다. 인벤에서 Gun Part를 프레임에 쓰면 둘 다 소모되고 완성총이 나옵니다. 탄창으로는 안 됩니다.",
                "Nestfire/Ironcraft frames are not guns. Use a Gun Part on the frame in inventory — both are consumed and the firearm appears. Magazines will not assemble it.",
            ),
            vec![
                gp("game/gun-nestfire.png", "네스트파이어", "Nestfire", false),
                gp("game/gun-ironcraft.png", "아이언크래프트", "Ironcraft", false),
                gp("game/gun-parts.png", "총기 부품", "Gun parts", false),
            ],
        ),
        (
            |t| t.s("분해·수리", "Salvage and refurbish"),
            |t| t.s(
                "쓸모없는 일반 총에 Screwdriver → Gun Parts. 남길 총에는 Parts로 컨디션 1단계 시도(Poor→Fair→Good→Excellent). 반복할수록 성공률이 오릅니다.",
                "Screwdriver on an unwanted ordinary gun → Gun Parts. Parts on a keeper try one condition step (Poor→Fair→Good→Excellent). Repeats raise the success chance.",
            ),
            vec![
                gp("game/gun-screwdriver.png", "드라이버", "Screwdriver", true),
                gp("game/gun-parts.png", "총기 부품", "Gun parts", false),
                gp("game/gun-liberator.png", "리버레이터", "Liberator", false),
            ],
        ),
        (
            |t| t.s("모드 장착·주문 맞추기", "Fit mods for orders"),
            |t| t.s(
                "슬롯: Stock·Rail·Magazine·Underbarrel·Barrel·Special×3. 구경만 같다고 탄창이 맞는 건 아닙니다. 주문은 Firepower 등 수치가 ‘초과’여야 하고, 같은 값은 실패입니다.",
                "Slots: Stock, Rail, Magazine, Underbarrel, Barrel, Special×3. Matching caliber alone does not prove a mag fits. Order stats must be strictly above the number — equal fails.",
            ),
            vec![
                gp("game/gun-mod-metal.png", "메탈 프린터", "Metal printer", true),
                gp("game/gun-mod-cnc.png", "CNC", "CNC", true),
                gp("game/gun-mag22.png", ".22 탄창", ".22 mag", false),
                gp("game/gun-mag10.png", "10mm 탄창", "10mm mag", false),
            ],
        ),
        (
            |t| t.s("허가증·손님", "Permits and buyers"),
            |t| t.s(
                "허가증을 쇼케이스에 두면 총기 손님 확률이 오릅니다. Lower는 기본, 용병은 중급, Upper는 고급을 요구합니다. ‘베스트’ 주문은 시세+50%.",
                "Displaying a permit raises gun-buyer odds. Lower Levels want basics, mercenaries mid-tier, Upper Levels high-tier. “Best gun” orders pay market +50%.",
            ),
            vec![
                gp("game/gun-permit.png", "허가증", "Permit", false),
                gp("game/gun-liberator.png", "리버레이터", "Liberator", false),
            ],
        ),
    ];
    let tips: Vec<TxText> = vec![
        |t| t.s(
            "직업이 아니면 Wild’s Network Retired Gunsmith 650 cr. 목요일마다 칩·필라멘트·모드·모듈을 가져옵니다(허가증이 많을수록 희귀 칩↑).",
            "Without the start, buy Retired Gunsmith in Wild’s Network for 650 cr. Thursdays bring chips, filament, mods and modules (more permits → rarer chips).",
        ),
        |t| t.s(
            "잉곳은 용광로(고물 루프)에서 옵니다. Electronic Parts(Common)는 덤프/손님, Filament 기본가 12 cr.",
            "Metal Ingots come from the furnace (Junker loop). Electronic Parts (Common) from dumps/traders; filament base value is 12 cr.",
        ),
        |t| t.s(
            "수치 출처: probably-stolen.org gunsmithing, wiki.gg Gunsmith / Gun Parts / Gun mods. 패치로 바뀔 수 있습니다.",
            "Figures from the gunsmithing guide and wiki.gg Gunsmith / Gun Parts / Gun mods. Patches may change them.",
        ),
    ];
    let help = RwSignal::new(false);
    view! {
        <GuideShell
            help=help
            title=|t| t.s("총기공", "Gunsmith")
            blurb=|t| t.s(
                "3D 프린터로 총·부품·모드를 만들고 허가증 아래 판매합니다. 시작 키트는 프린터, Liberator/Nestfire, 모드·탄약, Screwdriver, Class I Permit입니다.",
                "Print guns, parts and mods on a 3D Printer, then sell under a weapon permit. The start kit is a printer, Liberator/Nestfire stock, mods and ammo, a Screwdriver and Class I Permit.",
            )
            icon="game/gun.png"
            note=|t| t.s(
                "목표: 칩·모듈·재료를 맞춰 인쇄하고, 프레임은 Parts로 조립한 뒤 주문 스탯에 맞게 모드를 끼웁니다.",
                "Goal: match chip, modules and materials, assemble frames with Parts, then fit mods to beat order stats.",
            )
            steps=steps
            tips=tips
        >
            <GunRoster help=help />
        </GuideShell>
    }
}
