//! 순수 계산 로직. UI와 분리되어 있어서 네이티브에서 `cargo test`로 검증할 수 있다.
//! 수치 출처: probablystolen.wiki.gg/wiki/Chemistry (주), xpjournal.com, treyexgaming.com 등.
//! 게임 패치로 바뀌면 이 파일의 상수만 고치면 된다.
//! 화면에 나가는 문구는 모두 Tx(언어 + 용어)를 거친다.

use crate::i18n::Tx;
use crate::tr;

// ───────────── 장비 / 등급 ─────────────

/// Blender 모듈 수(0~4)별 Mush 손실률
pub const BLENDER_LOSS: [f64; 5] = [0.35, 0.20, 0.10, 0.05, 0.0];
/// Chem Finisher 모듈 수(0~4)별 오염률 → 최대 순도 = 1 - 오염률
pub const FINISHER_CONTAM: [f64; 5] = [0.12, 0.06, 0.03, 0.01, 0.0];

/// (최소 순도, 등급 용어 키, 가격 배수) — 오름차순
pub const GRADES: [(f64, &str, f64); 7] = [
    (0.00, "g_starch", 0.05),
    (0.30, "g_junk", 0.25),
    (0.45, "g_cut", 0.55),
    (0.60, "g_street", 1.00),
    (0.80, "g_near", 1.40),
    (0.90, "g_pharma", 1.85),
    (0.99, "g_lab", 2.35),
];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Equip {
    pub blender: usize,
    pub finisher: usize,
    pub heating: usize,
    /// 0 이하이면 Finisher 최대 순도를 사용
    pub purity_override: f64,
}

impl Equip {
    pub fn loss(&self) -> f64 {
        BLENDER_LOSS[self.blender.min(4)]
    }
    pub fn max_purity(&self) -> f64 {
        1.0 - FINISHER_CONTAM[self.finisher.min(4)]
    }
    pub fn purity(&self) -> f64 {
        if self.purity_override > 0.0 {
            self.purity_override.min(self.max_purity())
        } else {
            self.max_purity()
        }
    }
    /// 가열판 High 속도. 모듈 3개는 4배, 4개는 16배. 0~2개는 1배.
    pub fn heat_rate(self) -> f64 {
        match self.heating.min(4) {
            3 => 4.0,
            4 => 16.0,
            _ => 1.0,
        }
    }
    /// 모듈 0개는 99°C에 고정, 1개는 160°C에 고정, 2개 이상은 160°C까지 직접 설정.
    pub fn heat_setpoint_c(self, recipe_c: f64) -> f64 {
        match self.heating {
            0 => 99.0,
            1 => 160.0,
            _ => recipe_c.clamp(26.0, 160.0),
        }
    }
    /// High로 26°C에서 레시피 온도에 닿기까지 초. 설정 온도가 그보다 낮으면 None.
    pub fn heat_seconds(self, recipe_c: f64) -> Option<i64> {
        let setpoint = self.heat_setpoint_c(recipe_c);
        if recipe_c > setpoint + 1e-9 {
            return None;
        }
        if recipe_c <= 26.0 {
            return Some(0);
        }
        let factor = 30.0 * self.heat_rate();
        let mut temp = 26.0;
        let mut secs = 0i64;
        while temp + 1e-6 < recipe_c && secs < 100_000 {
            let step = (setpoint - temp) * (factor / 350.0) + 1.0;
            temp = (temp + step).min(setpoint);
            secs += 1;
            if temp + 1e-6 >= setpoint && temp + 1e-6 < recipe_c {
                return None;
            }
        }
        Some(secs)
    }
}

/// 가열판 모듈 수에 따라 목표 온도까지 걸리는 시간과 속도 배수를 결과에 넣는다.
fn note_heat(out: &mut Output, tx: &Tx, e: &Equip, recipe_c: f64) {
    let rate = e.heat_rate() as i64;
    match e.heat_seconds(recipe_c) {
        Some(secs) => out.results.push(line(
            tx.s("가열 시간", "Heat-up"),
            tr!(tx, "{secs}초 · ×{rate}", "{secs}s · ×{rate}"),
        )),
        None => out.results.push(line(
            tx.s("가열 시간", "Heat-up"),
            tx.s("도달 불가", "Out of range"),
        )),
    }
    if e.heating == 1 {
        out.warnings.push(tr!(
            tx,
            "{} 모듈 1개는 목표가 160°C로 고정됩니다. {}°C에서 멈추지 못하고 지나칩니다. 온도를 맞추려면 모듈 2개가 필요합니다.",
            "One {} module locks the target at 160°C. It will not stop at {}°C. Set the temperature with 2 modules.",
            tx.t("heating_plate"),
            live(recipe_c as i64)
        ));
    }
}

/// 순도 → (등급 용어 키, 가격 배수)
pub fn grade(purity: f64) -> (&'static str, f64) {
    let mut g = (GRADES[0].1, GRADES[0].2);
    for (th, key, mult) in GRADES {
        if purity + 1e-9 >= th {
            g = (key, mult);
        }
    }
    g
}

// ───────────── 출력 구조 ─────────────

#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    pub label: String,
    pub value: String,
    pub strong: bool,
}

/// 한 단계에서 쓰는 기계 또는 재료. 아이콘이 없으면 이름만 칩으로 보인다.
#[derive(Clone, Debug, PartialEq)]
pub struct Used {
    pub icon: Option<&'static str>,
    pub label: String,
    pub amount: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Step {
    pub title: String,
    pub detail: String,
    /// 온도 배지 (예: "40~49°C")
    pub temp: Option<&'static str>,
    /// 이 단계 바로 아래에 붙는 체크. 비어 있으면 기존처럼 한 줄이다.
    pub children: Vec<Step>,
    /// 설명 옆에 붙는 기계.
    pub machines: Vec<Used>,
    /// 이 단계에서 넣거나 걸러 내는 재료.
    pub materials: Vec<Used>,
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Output {
    pub reagents: Vec<Line>,
    pub results: Vec<Line>,
    pub steps: Vec<Step>,
    pub warnings: Vec<String>,
    pub units: u32,
    pub value: f64,
}

fn ml(v: f64) -> String {
    format!("{:.1} mL", v)
}
/// 입력에 따라 바뀌는 수량. 화면에서만 강조하고, 문자열 검색은 그대로 된다.
fn live(s: impl std::fmt::Display) -> String {
    format!("\u{E000}{s}\u{E001}")
}
/// 개수 표기. 정수면 소수점을 붙이지 않는다.
fn count_label(v: f64) -> String {
    let r = (v * 10.0).round() / 10.0;
    if (r - r.round()).abs() < 1e-6 {
        format!("{}", r.round() as i64)
    } else {
        format!("{:.1}", r)
    }
}
fn line(label: String, value: String) -> Line {
    Line { label, value, strong: false }
}
fn strong(label: String, value: String) -> Line {
    Line { label, value, strong: true }
}
const ICO_BLENDER: &str = "game/chem-blender.png";
const ICO_HEAT: &str = "game/chem-heater.png";
const ICO_EVAP: &str = "game/chem-evaporator.png";
const ICO_FIN: &str = "game/chem-finisher-ico.png";
const ICO_SCAN: &str = "game/chem-scan.png";
const ICO_ALC: &str = "game/chem-alcohol.png";
const ICO_CAP: &str = "game/dream-cap.png";
const ICO_NCAP: &str = "game/nightmare-cap.png";
const ICO_BEAN: &str = "game/chem-caffeine.png";
const ICO_KOT: &str = "game/grow-kotton.png";
const ICO_FILT: &str = "game/grow-reed.png";

fn step(title: String, detail: String, temp: Option<&'static str>) -> Step {
    Step {
        title,
        detail,
        temp,
        children: Vec::new(),
        machines: Vec::new(),
        materials: Vec::new(),
    }
}
fn mac(icon: &'static str, label: String) -> Used {
    Used { icon: Some(icon), label, amount: String::new() }
}
fn mat(icon: Option<&'static str>, label: String, amount: String) -> Used {
    Used { icon, label, amount }
}
fn gear(mut s: Step, machines: Vec<Used>, materials: Vec<Used>) -> Step {
    s.machines = machines;
    s.materials = materials;
    s
}
/// 0 이하 실측값은 "입력 안 함"으로 보고 추정치를 쓴다
fn pick(measured: f64, estimate: f64) -> f64 {
    if measured > 0.0 { measured } else { estimate }
}
fn units(total: f64, per: f64) -> u32 {
    if total <= 0.0 { 0 } else { ((total + 1e-9) / per).floor() as u32 }
}
/// "산 또는 염기" / "Acid or Base"
fn acid_or_base(tx: &Tx) -> String {
    tr!(tx, "{} 또는 {}", "{} or {}", tx.t("acid"), tx.t("base"))
}

/// 실측 Mush가 있을 때 추정치와 비교한 결과를 결과 표/경고에 추가
fn calibrate(o: &mut Output, tx: &Tx, mush_key: &str, est: f64, measured: f64, count: f64) {
    let mush = tx.t(mush_key);
    o.results.push(line(tr!(tx, "추정 {} (참고)", "Estimated {} (ref.)", mush), ml(est)));
    if measured > 0.0 && est > 0.0 {
        let diff = (measured - est) / est * 100.0;
        o.results.push(line(tx.s("실측 ÷ 추정", "Measured ÷ estimate"), format!("{:+.0}%", diff)));
        if count > 0.0 {
            o.results.push(line(
                tx.s("1개당 실측", "Measured per item"),
                format!("{:.1} mL", measured / count),
            ));
        }
        if diff.abs() > 10.0 {
            o.warnings.push(tr!(
                tx,
                "실측이 추정과 {} 다름. 가능한 원인: ① 개체마다 무게가 다름({}은 무게에 비례 — '총 무게' 칸 사용 권장) ② {}의 '{}' 줄이 아니라 용기 총량({} 등 포함)을 넣음 ③ {} 모듈 수 설정이 실제와 다름 ④ 직접 키운 개체의 유전 형질 차이. 계산은 실측값 기준으로 진행됨.",
                "Measured differs from estimate by {}. Likely causes: (1) items differ in weight ({} scales with weight — use the 'Total weight' field) (2) you entered the container total (incl. {} etc.) instead of the {} '{}' line (3) {} module count differs from your setup (4) genetic traits of home-grown items. Calculation uses the measured value.",
                live(format!("{:+.0}%", diff)),
                mush,
                if tx.ko() { tx.t("scanner") } else { tx.t("protein") },
                if tx.ko() { mush.clone() } else { tx.t("scanner") },
                if tx.ko() { tx.t("protein") } else { mush.clone() },
                tx.t("blender")
            ));
        }
    }
}

fn grade_lines(out: &mut Output, tx: &Tx, purity: f64, units: u32, base: f64, unit_word: String) {
    let (gkey, mult) = grade(purity);
    out.units = units;
    out.value = units as f64 * base * mult;
    out.results.push(line(
        tx.s("예상 순도 / 등급", "Expected purity / grade"),
        format!("{:.1}% · {}", purity * 100.0, tx.t(gkey)),
    ));
    out.results.push(strong(tx.s("생산 개수", "Units produced"), format!("{} {}", units, unit_word)));
    out.results.push(strong(
        tx.s("예상 가치", "Estimated value"),
        tr!(tx, "{:.0} c  (기본 {} × {:.2})", "{:.0} c  (base {} × {:.2})", out.value, base, mult),
    ));
}

fn finisher_warning(out: &mut Output, tx: &Tx, e: &Equip) {
    if e.finisher < 4 {
        out.warnings.push(tr!(
            tx,
            "{} 모듈이 {}개이면 최대 순도는 {}입니다. {}(99%)에는 모듈 4개가 필요합니다.",
            "A {} with {} module(s) reaches at most {} purity. {} (99%) needs 4 modules.",
            tx.t("chem_finisher"),
            live(e.finisher),
            live(format!("{:.0}%", e.max_purity() * 100.0)),
            tx.t("g_lab")
        ));
    }
}

fn evap_warning(out: &mut Output, tx: &Tx, liquid: f64) {
    const EVAP_CAP: f64 = 300.0; // 기본 Evaporator 1회 처리량 (정확도 낮음)
    if liquid > EVAP_CAP {
        out.warnings.push(tr!(
            tx,
            "증발할 액체가 약 {}입니다. 모듈이 없는 {}는 하룻밤에 300 mL까지입니다. 넘으면 여러 밤으로 나누세요.",
            "About {} to evaporate. A {} with no modules removes 300 mL a night. Split the rest across nights.",
            live(format!("{:.0} mL", liquid)),
            tx.t("evaporator")
        ));
    }
}

/// 공통 단계: 여과 / 증발
fn filter_step(tx: &Tx) -> Step {
    gear(
        step(
            tx.s("여과", "Filter"),
            tr!(
                tx,
                "반응이 끝난 뒤에만 거르세요. {}은 {}과 찌꺼기를 잡고, {}는 {}과 미네랄을 잡습니다.",
                "Filter only after the reaction is done. {} catches {} and debris, and {} catches {} and minerals.",
                tx.t("kotton"),
                tx.t("plant_matter"),
                tx.t("water_filter"),
                tx.t("microbes")
            ),
            None,
        ),
        vec![],
        vec![
            mat(Some(ICO_KOT), tx.t("kotton"), String::new()),
            mat(Some(ICO_FILT), tx.t("water_filter"), String::new()),
        ],
    )
}
fn evap_step(tx: &Tx, materials: Vec<Used>) -> Step {
    gear(
        step(
            tx.s("증발", "Evaporate"),
            tr!(
                tx,
                "{}에 넣고 하룻밤 말리세요. {}과 {}과 {}를 합친 양이 0.1 mL 이하여야 포장할 수 있습니다.",
                "Dry it in the {} overnight. The {}, {} and {} together must be 0.1 mL or less before you can package.",
                tx.t("evaporator"),
                tx.t("water"),
                tx.t("alcohol"),
                tx.t("lipobond")
            ),
            None,
        ),
        vec![mac(ICO_EVAP, tx.t("evaporator"))],
        materials,
    )
}

// ───────────── ① Dream Dust ─────────────

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CapSize {
    Small,
    Normal,
    Large,
}
impl CapSize {
    /// 게임 Create*DreamCap 무게 (g).
    pub fn weight_g(self) -> f64 {
        match self { CapSize::Small => 20.5, CapSize::Normal => 32.5, CapSize::Large => 75.0 }
    }
    pub fn label(self, tx: &Tx) -> String {
        match self {
            CapSize::Small => tx.s("작음", "Small"),
            CapSize::Normal => tx.s("보통", "Normal"),
            CapSize::Large => tx.s("큼", "Large"),
        }
    }
}

pub const DREAM_ALC: f64 = 5.0;
/// 분할 투입 때 냄비에 한 번에 두는 머시. 알코올은 소모되지 않는다.
pub const DREAM_PORTION_ML: f64 = 25.0;
pub const DREAM_YIELD: f64 = 0.5;
pub const DREAM_ML: f64 = 2.0;
pub const DREAM_BASE: f64 = 18.0;
/// Mini Alcohol Bottle = 알코올 175 mL + 물 75 mL. 붓는 양 = 필요 알코올 × 250/175.
pub const MINI_ALC_FACTOR: f64 = 250.0 / 175.0;
/// SetDreamCapComposition: 기준 32.5 g에 머시 27.333 mL, 단백질 2 mL.
const DREAM_REF_G: f64 = 32.5;
const DREAM_BASE_MUSH_ML: f64 = 27.333;
/// 씨앗 고유 형질. production_dream_cap_mush 랭크 1 = +2 mL, 그 다음 weak 랭크 1 = 유효 성분 ×0.75.
const DREAM_PROD_UL: i64 = 2_000;
const DREAM_WEAK: f64 = 0.75;

fn trunc_ul(ml: f64) -> i64 {
    (ml * 1000.0).trunc() as i64
}

/// 블렌더에 넣기 직전 캡 1개의 (머시 μl, 단백질 μl).
/// 상점·수확 캡은 Create*DreamCap → ApplyFactoryGenetics 를 항상 탄다.
fn dream_cap_ul(weight_g: f64) -> (i64, i64) {
    let scale = weight_g / DREAM_REF_G;
    let mush = trunc_ul(DREAM_BASE_MUSH_ML * scale) + DREAM_PROD_UL;
    let mush = ((mush as f64) * DREAM_WEAK).round() as i64;
    let prot = trunc_ul(2.0 * scale);
    (mush, prot)
}

fn blend_ul(ul: i64, loss: f64) -> i64 {
    ((ul as f64) * (1.0 - loss)).round() as i64
}

/// (개수, 블렌딩 후 머시 mL, 블렌딩 후 단백질 mL).
/// loss 는 캡마다 AwayFromZero 반올림한 뒤 더한다 (BlendInto).
/// weight_g > 0 이면 개수로 나눈 무게를 크기 표 대신 쓴다.
fn dream_batch(small: f64, normal: f64, large: f64, weight_g: f64, loss: f64) -> (f64, f64, f64) {
    let count = small + normal + large;
    if weight_g > 0.0 {
        let n = if count > 0.0 { count } else { 1.0 };
        let (m, p) = dream_cap_ul(weight_g / n);
        return (n, blend_ul(m, loss) as f64 * n / 1000.0, blend_ul(p, loss) as f64 * n / 1000.0);
    }
    let mut mush = 0.0;
    let mut prot = 0.0;
    for (n, size) in [(small, CapSize::Small), (normal, CapSize::Normal), (large, CapSize::Large)] {
        if n > 0.0 {
            let (m, p) = dream_cap_ul(size.weight_g());
            mush += blend_ul(m, loss) as f64 * n;
            prot += blend_ul(p, loss) as f64 * n;
        }
    }
    (count, mush / 1000.0, prot / 1000.0)
}

fn mix_phrase(tx: &Tx, small: f64, normal: f64, large: f64) -> String {
    let mut parts = Vec::new();
    for (n, size) in [(small, CapSize::Small), (normal, CapSize::Normal), (large, CapSize::Large)] {
        if n > 0.0 {
            parts.push(if tx.ko() {
                format!("{} {}개", size.label(tx), count_label(n))
            } else {
                format!("{} × {}", count_label(n), size.label(tx))
            });
        }
    }
    live(if parts.is_empty() {
        if tx.ko() { "0개".to_string() } else { "0".to_string() }
    } else {
        parts.join(", ")
    })
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DreamIn {
    pub small: f64,
    pub normal: f64,
    pub large: f64,
    /// 총 무게(g). 0보다 크면 크기 표 대신 무게로 추정 (Mush는 무게에 비례)
    pub weight_g: f64,
    pub mush_measured: f64,
    pub protein_measured: f64,
    /// 가열 후 추출물 실측. 0이면 머시의 50%. DNA를 바꾼 캡은 이 값이 달라질 수 있다.
    pub extract_measured: f64,
    pub portion: bool,
}

pub fn dream(i: &DreamIn, e: &Equip, tx: &Tx) -> Output {
    let mut o = Output::default();
    let (count, mush_est, prot_est) = dream_batch(i.small, i.normal, i.large, i.weight_g, e.loss());
    let (_, held_mush, _) = dream_batch(i.small, i.normal, i.large, i.weight_g, 0.0);
    let mush = pick(i.mush_measured, mush_est);
    let prot = pick(i.protein_measured, prot_est);
    // 알코올은 반응에 줄지 않는다. 한 번에 넣는 머시의 5배만 있으면 수율 50%가 유지된다.
    let in_pot = if i.portion { mush.min(DREAM_PORTION_ML) } else { mush };
    let alc = in_pot * DREAM_ALC;
    let extract_est = mush * DREAM_YIELD;
    let extract = pick(i.extract_measured, extract_est);
    let n = units(extract, DREAM_ML);
    let (cap, m, ex) = (tx.t("dream_cap"), tx.t("dream_mush"), tx.t("dream_extract"));
    let one_size = ((i.small > 0.0) as u8) + ((i.normal > 0.0) as u8) + ((i.large > 0.0) as u8) == 1;
    let each_cap = if count > 0.0 { held_mush / count } else { 0.0 };
    if count > 0.0 && one_size {
        o.results.push(line(tx.s("캡 하나", "Each cap"), ml(each_cap)));
    }

    o.reagents.push(line(m.clone(), ml(mush)));
    o.reagents.push(strong(tx.t("alcohol"), ml(alc)));
    o.reagents.push(strong(acid_or_base(tx), ml(prot)));
    o.results.push(line(tr!(tx, "생성 {}", "{} produced", ex), ml(extract)));
    grade_lines(&mut o, tx, e.purity(), n, DREAM_BASE, tx.t("vial"));
    if i.extract_measured > 0.0 {
        o.results.push(line(
            tx.s("추정 추출물 (머시의 50%)", "Estimated extract (50% of mush)"),
            ml(extract_est),
        ));
        if extract_est > 0.0 {
            let diff = (extract - extract_est) / extract_est * 100.0;
            if diff.abs() > 10.0 {
                o.warnings.push(tr!(
                    tx,
                    "추출물 실측이 머시 50%와 {} 다릅니다. DNA를 바꾼 캡은 유효 성분이 달라질 수 있습니다. 개수는 실측 추출물로 셉니다.",
                    "Measured extract differs from 50% of the mush by {}. DNA-edited caps can change the active ingredient. Units use the measured extract.",
                    live(format!("{:+.0}%", diff))
                ));
            }
        }
    }
    calibrate(&mut o, tx, "dream_mush", mush_est, i.mush_measured, count);

    let alc_mats = vec![
        mat(Some(ICO_ALC), tx.t("alcohol"), live(ml(alc))),
        mat(Some(ICO_ALC), tx.t("mini_alcohol"), live(ml(alc * MINI_ALC_FACTOR))),
    ];
    let alc_step = if i.portion {
        gear(
            step(
                tr!(tx, "{} (분할)", "{} (in portions)", tx.t("alcohol")),
                tr!(
                    tx,
                    "{}는 한 번에 25 mL만 냄비에 두세요. {}은 반응에 줄지 않으니, 냄비에 있는 {}의 5배인 {}면 충분합니다. {}은 내용물의 70%만 {}이라 {}를 붓습니다.",
                    "Put only 25 mL of {} in the pot at a time. {} is not used up, so 5× the {} in the pot is {}, which is enough. A {} is only 70% {}, so pour {}.",
                    m,
                    tx.t("alcohol"),
                    m,
                    live(ml(alc)),
                    tx.t("mini_alcohol"),
                    tx.t("alcohol"),
                    live(ml(alc * MINI_ALC_FACTOR))
                ),
                None,
            ),
            vec![mac(ICO_HEAT, tx.t("heating_plate"))],
            alc_mats,
        )
    } else {
        gear(
            step(
                tx.t("alcohol"),
                tr!(
                    tx,
                    "{} {}를 넣으세요. 이는 {}의 5배라서 수율은 50%입니다. {}은 내용물의 70%만 {}이라 {}를 붓습니다.",
                    "Add {} {}. That is 5× the {}, so the yield is 50%. A {} is only 70% {}, so pour {}.",
                    tx.t("alcohol"), live(ml(alc)), m, tx.t("mini_alcohol"), tx.t("alcohol"), live(ml(alc * MINI_ALC_FACTOR))
                ),
                None,
            ),
            vec![mac(ICO_HEAT, tx.t("heating_plate"))],
            alc_mats,
        )
    };

    o.steps = vec![
        gear(
            step(
                tx.s("블렌딩", "Blend"),
                if tx.ko() {
                    let holds = if one_size {
                        format!("{}는 하나당 {}를 가지고 있습니다. ", cap, live(ml(each_cap)))
                    } else {
                        format!("캡이 가진 {}는 합쳐서 {}입니다. ", m, live(ml(held_mush)))
                    };
                    format!(
                        "{holds}{} {}를 {}에 넣고 가세요. {}가 약 {} 나옵니다. {}로 {}와 {}을 확인하세요.",
                        cap, mix_phrase(tx, i.small, i.normal, i.large), tx.t("blender"), m, live(ml(mush)), tx.t("scanner"), m, tx.t("protein")
                    )
                } else {
                    let holds = if one_size {
                        format!("Each {} holds {}. ", cap, live(ml(each_cap)))
                    } else {
                        format!("The caps hold {} of {} together. ", live(ml(held_mush)), m)
                    };
                    format!(
                        "{holds}Put {} ({}) in the {} and blend. You get about {} of {}. Check the {} and the {} with the {}.",
                        cap, mix_phrase(tx, i.small, i.normal, i.large), tx.t("blender"), live(ml(mush)), m, m, tx.t("protein"), tx.t("scanner")
                    )
                },
                None,
            ),
            vec![mac(ICO_BLENDER, tx.t("blender")), mac(ICO_SCAN, tx.s("스캐너", "Scanner"))],
            vec![mat(Some(ICO_CAP), cap.clone(), mix_phrase(tx, i.small, i.normal, i.large))],
        ),
        alc_step,
        gear(
            step(
                tx.s("가열 · 추출", "Heat · extract"),
                tr!(
                    tx,
                    "{}에서 44~46°C로 맞추세요. {}는 초당 10%씩 반응하고, 한 번에 최소 2 mL는 반응합니다. 0이 되면 바로 끄세요. 50°C부터 {}는 {}이 되고, 60°C부터 {}이 분해됩니다.",
                    "On the {}, hold 44–46°C. {} reacts at 10% a second, and at least 2 mL reacts each time. Switch off at 0. From 50°C {} becomes {}, and from 60°C {} breaks down.",
                    tx.t("heating_plate"), m, m, tx.t("plant_matter"), ex
                ),
                Some("40~49°C"),
            ),
            vec![mac(ICO_HEAT, tx.t("heating_plate"))],
            vec![mat(Some("game/chem-dream.png"), m.clone(), live(ml(mush)))],
        ),
        gear(
            step(
                tr!(tx, "{} 중화", "Neutralize {}", tx.t("protein")),
                tr!(
                    tx,
                    "{} {}만 넣으세요. 둘 중 하나만 쓰고, 1 mL씩 넣은 뒤 매번 스캔하세요. 넘치면 반대쪽을 같은 양 넣으세요. 같은 양만큼 지워지고, 초당 최대 10%, 최소 1 mL입니다.",
                    "Add only {} {}. Use just one of them, 1 mL at a time, and scan each time. If it overflows, add the same amount of the other. They cancel equally, up to 10% a second and at least 1 mL.",
                    acid_or_base(tx), live(ml(prot))
                ),
                None,
            ),
            vec![mac(ICO_HEAT, tx.t("heating_plate")), mac(ICO_SCAN, tx.s("스캐너", "Scanner"))],
            vec![mat(None, acid_or_base(tx), live(ml(prot)))],
        ),
        filter_step(tx),
        evap_step(tx, vec![
            mat(Some(ICO_ALC), tx.t("alcohol"), live(ml(alc))),
            mat(None, acid_or_base(tx), live(ml(prot))),
        ]),
        gear(
            step(
                tx.s("포장", "Package"),
                tr!(
                    tx,
                    "{}에서 '{}'를 고르세요. {} {}를 넣으면 {} {}개가 나옵니다.",
                    "On the {}, choose '{}'. Putting in {} {} gives {} {}.",
                    tx.t("chem_finisher"), tx.t("dream_dust"), ex, live(ml(extract)), tx.t("vial"), live(n)
                ),
                None,
            ),
            vec![mac(ICO_FIN, tx.t("chem_finisher"))],
            vec![
                mat(Some("game/vial-dream.png"), ex.clone(), live(ml(extract))),
                mat(Some("game/vial-dream.png"), tx.t("vial"), live(n)),
            ],
        ),
    ];
    finisher_warning(&mut o, tx, e);
    evap_warning(&mut o, tx, alc + prot);
    note_heat(&mut o, tx, e, 45.0);
    o
}

// ───────────── ② Nightmare Dust ─────────────

/// 집어 든 악몽 캡 1개의 머시. 기준 18 mL에 악몽 모듈이 생산 +2 mL를 머시로 바꾸고, 허약이 ×0.75.
pub const NIGHT_MUSH: f64 = 15.0;
pub const NIGHT_PROT: f64 = 2.0;
pub const NIGHT_MICROBE: f64 = 5.0;
const NIGHT_MUSH_UL: i64 = 15_000;

/// (블렌딩 후 머시, 단백질, 미생물) mL. 캡마다 AwayFromZero 로 손실을 반올림한 뒤 더한다.
fn night_batch(count: f64, loss: f64) -> (f64, f64, f64) {
    if count <= 0.0 {
        return (0.0, 0.0, 0.0);
    }
    let ml = |ul: i64| blend_ul(ul, loss) as f64 * count / 1000.0;
    (ml(NIGHT_MUSH_UL), ml((NIGHT_PROT * 1000.0) as i64), ml((NIGHT_MICROBE * 1000.0) as i64))
}
pub const NIGHT_ML: f64 = 4.0;
pub const NIGHT_BASE: f64 = 36.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NightIn {
    pub count: f64,
    pub mush_measured: f64,
    pub protein_measured: f64,
}

pub fn nightmare(i: &NightIn, e: &Equip, tx: &Tx) -> Output {
    let mut o = Output::default();
    let (mush_est, prot_caps, micro) = night_batch(i.count, e.loss());
    let mush = pick(i.mush_measured, mush_est);
    let prot = pick(i.protein_measured, prot_caps);
    let alc = mush * DREAM_ALC;
    let extract = mush * DREAM_YIELD;
    let n = units(extract, NIGHT_ML);
    let m = tx.t("nightmare_mush");

    o.reagents.push(line(m.clone(), ml(mush)));
    o.reagents.push(strong(tx.t("alcohol"), ml(alc)));
    o.reagents.push(strong(acid_or_base(tx), ml(prot)));
    if i.count > 0.0 {
        o.results.push(line(tx.s("캡 하나", "Each cap"), ml(NIGHT_MUSH)));
    }
    o.results.push(line(tr!(tx, "생성 {}", "{} produced", tx.t("extract")), ml(extract)));
    grade_lines(&mut o, tx, e.purity(), n, NIGHT_BASE, tx.t("vial"));
    calibrate(&mut o, tx, "nightmare_mush", mush_est, i.mush_measured, i.count);

    o.steps = vec![
        gear(
            step(
                tx.s("블렌딩", "Blend"),
                tr!(
                    tx,
                    "{}는 하나당 {}를 가지고 있습니다. {} {}개를 갈면 {}가 약 {} 나옵니다. {} {}와 {} {}가 들어 있습니다.",
                    "Each {} holds {}. Blend {} × {} and you get about {} of {}. It holds {} of {} and {} of {}.",
                    tx.t("nightmare_cap"), live(ml(NIGHT_MUSH)),
                    tx.t("nightmare_cap"), live(count_label(i.count)),
                    if tx.ko() { m.clone() } else { live(ml(mush)) },
                    if tx.ko() { live(ml(mush)) } else { m.clone() },
                    if tx.ko() { tx.t("protein") } else { live(ml(prot_caps)) },
                    if tx.ko() { live(ml(prot_caps)) } else { tx.t("protein") },
                    if tx.ko() { tx.t("microbes") } else { live(ml(micro)) },
                    if tx.ko() { live(ml(micro)) } else { tx.t("microbes") }
                ),
                None,
            ),
            vec![mac(ICO_BLENDER, tx.t("blender"))],
            vec![mat(Some(ICO_NCAP), tx.t("nightmare_cap"), live(count_label(i.count)))],
        ),
        gear(
            step(
                tx.t("alcohol"),
                tr!(
                    tx,
                    "{} {}를 넣으세요. {}의 5배입니다.",
                    "Add {} {}. That is 5× the {}.",
                    tx.t("alcohol"), live(ml(alc)), m
                ),
                None,
            ),
            vec![mac(ICO_HEAT, tx.t("heating_plate"))],
            vec![mat(Some(ICO_ALC), tx.t("alcohol"), live(ml(alc)))],
        ),
        gear(
            step(
                tx.s("가열 · 추출", "Heat · extract"),
                tr!(
                    tx,
                    "40~49°C로 맞추고, 가운데는 44~46°C로 두세요. {}이 50°C를 넘으면 깨집니다. 55°C에서는 초당 25%, 60°C에서는 초당 50%가 사라집니다. {}보다 열에 훨씬 약합니다.",
                    "Hold 40–49°C, around 44–46°C. {} breaks down above 50°C: 25% a second at 55°C, and 50% a second at 60°C. It handles heat much worse than {}.",
                    tx.t("extract"), tx.t("dream_dust")
                ),
                Some("40~49°C"),
            ),
            vec![mac(ICO_HEAT, tx.t("heating_plate"))],
            vec![mat(Some("game/chem-nightmare.png"), m.clone(), live(ml(mush)))],
        ),
        gear(
            step(
                tr!(tx, "{} 중화", "Neutralize {}", tx.t("protein")),
                tr!(
                    tx,
                    "{} {}를 조금씩 넣고, 넣을 때마다 스캔하세요.",
                    "Add {} {} a little at a time, and scan after each addition.",
                    acid_or_base(tx), live(ml(prot))
                ),
                None,
            ),
            vec![mac(ICO_HEAT, tx.t("heating_plate")), mac(ICO_SCAN, tx.s("스캐너", "Scanner"))],
            vec![mat(None, acid_or_base(tx), live(ml(prot)))],
        ),
        gear(
            step(
                tx.s("여과", "Filter"),
                tr!(
                    tx,
                    "반응이 끝난 뒤에 {}으로 거르고, 이어서 {}로 거르세요. {}이 약 {} 빠집니다.",
                    "After the reaction, strain with {}, then {}. About {} of {} is removed.",
                    tx.t("kotton"), tx.t("water_filter"),
                    if tx.ko() { tx.t("microbes") } else { live(ml(micro)) },
                    if tx.ko() { live(ml(micro)) } else { tx.t("microbes") }
                ),
                None,
            ),
            vec![],
            vec![
                mat(Some(ICO_KOT), tx.t("kotton"), String::new()),
                mat(Some(ICO_FILT), tx.t("water_filter"), String::new()),
                mat(None, tx.t("microbes"), live(ml(micro))),
            ],
        ),
        evap_step(tx, vec![
            mat(Some(ICO_ALC), tx.t("alcohol"), live(ml(alc))),
            mat(None, acid_or_base(tx), live(ml(prot))),
        ]),
        gear(
            step(
                tx.s("포장", "Package"),
                tr!(
                    tx,
                    "{}에서 '{}'를 고르세요. {} {}를 넣으면 {} {}개가 나오고, 하나당 4 mL입니다.",
                    "On the {}, choose '{}'. {} {} fills {} {}, at 4 mL each.",
                    tx.t("chem_finisher"), tx.t("nightmare_dust"), tx.t("extract"), live(ml(extract)), tx.t("vial"), live(n)
                ),
                None,
            ),
            vec![mac(ICO_FIN, tx.t("chem_finisher"))],
            vec![
                mat(Some("game/vial-nightmare.png"), tx.t("extract"), live(ml(extract))),
                mat(Some("game/vial-nightmare.png"), tx.t("vial"), live(n)),
            ],
        ),
    ];
    if e.purity() + 1e-9 >= 0.0625 {
        o.warnings.push(tr!(
            tx,
            "{}은 4 mL {} 중 0.25 mL(순도 6.25%)부터 치명적입니다.",
            "{} is lethal from 0.25 mL in a 4 mL {} (6.25% purity).",
            tx.t("extract"), tx.t("vial")
        ));
    }
    finisher_warning(&mut o, tx, e);
    evap_warning(&mut o, tx, alc + prot);
    note_heat(&mut o, tx, e, 45.0);
    o
}

// ───────────── ③ Caffeine Pill ─────────────

pub const CAF_BEAN_G: f64 = 80.0;
/// 집어 든 80 g 콩의 머시·자체 카페인. 기준 25.84 / 4.4 mL에 생산 +10 / +2 mL, 강함 ×1.25.
pub const CAF_MUSH: f64 = 44.8;
pub const CAF_NATIVE: f64 = 8.0;
pub const CAF_ALC: f64 = 0.75;
pub const CAF_PROT: f64 = 8.0;
pub const CAF_FAT: f64 = 8.0;

/// 블렌더 전 콩 1개의 (머시, 자체 카페인, 지방, 단백질) μl.
/// 상점·수확 콩은 SetCoffeeBeanComposition(80 g) 다음 ApplyFactoryGenetics("coffee_bean") 을 탄다.
fn coffee_bean_ul(weight_g: f64) -> (i64, i64, i64, i64) {
    if (weight_g - CAF_BEAN_G).abs() < 1e-6 {
        return (
            (CAF_MUSH * 1000.0) as i64,
            (CAF_NATIVE * 1000.0) as i64,
            (CAF_FAT * 1000.0) as i64,
            (CAF_PROT * 1000.0) as i64,
        );
    }
    let scale = weight_g as f32 / 50.0;
    let trunc = |ml: f32| (f64::from(ml) * 1000.0) as i64;
    let mut mush = trunc(16.15 * scale) + 10_000;
    let mut caf = trunc(2.75 * scale) + 2_000;
    mush = (mush as f64 * 1.25).round() as i64;
    caf = (caf as f64 * 1.25).round() as i64;
    (mush, caf, trunc(5.0 * scale), trunc(5.0 * scale))
}

/// (콩 수, 블렌딩 후 머시, 자체 카페인, 지방, 단백질) mL.
fn coffee_batch(count: f64, weight_g: f64, loss: f64) -> (f64, f64, f64, f64, f64) {
    let beans = if weight_g > 0.0 { weight_g / CAF_BEAN_G } else { count };
    if beans <= 0.0 {
        return (0.0, 0.0, 0.0, 0.0, 0.0);
    }
    let each = if weight_g > 0.0 && count > 0.0 { weight_g / count } else { CAF_BEAN_G };
    let n = if weight_g > 0.0 && count > 0.0 { count } else { beans };
    let (m, c, f, p) = coffee_bean_ul(each);
    let ml = |ul: i64| blend_ul(ul, loss) as f64 * n / 1000.0;
    (n, ml(m), ml(c), ml(f), ml(p))
}
pub const CAF_LIPO: f64 = 1.0 / 8.0;
pub const CAF_YIELD: f64 = 0.75;
pub const CAF_ML: f64 = 5.0;
pub const CAF_BASE: f64 = 10.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CafIn {
    pub count: f64,
    /// 총 무게(g). 0보다 크면 80 g/개 기준 비례 추정
    pub weight_g: f64,
    pub mush_measured: f64,
    pub fat_measured: f64,
    pub protein_measured: f64,
}

pub fn caffeine(i: &CafIn, e: &Equip, tx: &Tx) -> Output {
    let mut o = Output::default();
    let (beans, mush_est, native_est, fat_est, prot_est) = coffee_batch(i.count, i.weight_g, e.loss());
    let (_, held_mush, held_native, _, _) = coffee_batch(i.count, i.weight_g, 0.0);
    let mush = pick(i.mush_measured, mush_est);
    let fat = pick(i.fat_measured, fat_est);
    let prot = pick(i.protein_measured, prot_est);
    let lipo = fat * CAF_LIPO;
    let alc = mush * CAF_ALC;
    // 콩 자체 카페인도 같이 갈린다. 머시 실측이 있으면 같은 비율로 환산한다.
    let native = if i.mush_measured > 0.0 && mush_est > 0.0 { mush * native_est / mush_est } else { native_est };
    let caf = mush * CAF_YIELD + native;
    let n = units(caf, CAF_ML);
    let m = tx.t("coffee_mush");
    let pill = tx.s("알", "pills");

    o.reagents.push(line(m.clone(), ml(mush)));
    o.reagents.push(strong(tx.t("lipobond"), ml(lipo)));
    o.reagents.push(strong(tx.t("alcohol"), ml(alc)));
    o.reagents.push(strong(acid_or_base(tx), ml(prot)));
    if beans > 0.0 {
        o.results.push(line(tx.s("콩 하나", "Each bean"), ml(held_mush / beans)));
        o.results.push(line(tx.s("콩 하나 카페인", "Caffeine in each bean"), ml(held_native / beans)));
    }
    o.results.push(line(tr!(tx, "생성 {}", "{} produced", tx.t("caffeine")), ml(caf)));
    grade_lines(&mut o, tx, e.purity(), n, CAF_BASE, pill.clone());
    calibrate(&mut o, tx, "coffee_mush", mush_est, i.mush_measured, i.count);

    o.steps = vec![
        gear(
            step(
                tx.s("블렌딩", "Blend"),
                tr!(
                    tx,
                    "{}는 하나당 {}의 {}와 {}의 {}를 가지고 있습니다. {} {}개를 갈면 {}가 약 {} 나옵니다. {}은 약 {}이고, {}은 약 {}입니다.",
                    "Each {} holds {} of {} and {} of {}. Blend {} × {} and you get about {} of {}. {} is about {}, and {} is about {}.",
                    tx.t("coffee_bean"), live(ml(if beans > 0.0 { held_mush / beans } else { 0.0 })), tx.t("coffee_mush"),
                    live(ml(if beans > 0.0 { held_native / beans } else { 0.0 })), tx.t("caffeine"),
                    tx.t("coffee_bean"), live(count_label(i.count)),
                    if tx.ko() { m.clone() } else { live(ml(mush)) },
                    if tx.ko() { live(ml(mush)) } else { m.clone() },
                    tx.t("fat"), live(ml(fat)), tx.t("protein"), live(ml(prot))
                ),
                None,
            ),
            vec![mac(ICO_BLENDER, tx.t("blender"))],
            vec![mat(Some(ICO_BEAN), tx.t("coffee_bean"), live(count_label(i.count)))],
        ),
        gear(
            step(
                tr!(tx, "{} (가열 전)", "{} (before heating)", tx.t("lipobond")),
                tr!(
                    tx,
                    "가열하기 전에 {} {}를 넣으세요. {}의 1/8입니다. 남은 양은 나중에 {}에서 빠집니다.",
                    "Before heating, add {} {}. That is 1/8 of the {}. What is left comes out later in the {}.",
                    tx.t("lipobond"), live(ml(lipo)), tx.t("fat"), tx.t("evaporator")
                ),
                None,
            ),
            vec![mac(ICO_HEAT, tx.t("heating_plate"))],
            vec![mat(None, tx.t("lipobond"), live(ml(lipo)))],
        ),
        gear(
            step(
                tx.t("alcohol"),
                tr!(
                    tx,
                    "{} {}를 넣으세요. {}의 0.75배입니다. 물로 하려면 {}을 {}의 0.25배로 넣고 80°C 이상으로 올리세요. 그때 수율은 12.5%입니다.",
                    "Add {} {}. That is 0.75× the {}. If you use {} instead, add 0.25× the {} and heat to at least 80°C. The yield is then 12.5%.",
                    tx.t("alcohol"), live(ml(alc)), m, tx.t("water"), m
                ),
                None,
            ),
            vec![mac(ICO_HEAT, tx.t("heating_plate"))],
            vec![mat(Some(ICO_ALC), tx.t("alcohol"), live(ml(alc)))],
        ),
        gear(
            step(
                tx.s("가열 · 추출", "Heat · extract"),
                tr!(
                    tx,
                    "50~78°C로 맞추세요. 78.37°C부터 {}이 끓습니다. {}는 초당 약 15% 반응합니다.",
                    "Hold 50–78°C. {} boils from 78.37°C. {} reacts at about 15% a second.",
                    tx.t("alcohol"), m
                ),
                Some("50~78°C"),
            ),
            vec![mac(ICO_HEAT, tx.t("heating_plate"))],
            vec![mat(Some(ICO_BEAN), m.clone(), live(ml(mush)))],
        ),
        gear(
            step(
                tr!(tx, "{} 중화", "Neutralize {}", tx.t("protein")),
                tr!(
                    tx,
                    "{} {}를 조금씩 넣고, 넣을 때마다 스캔하세요.",
                    "Add {} {} a little at a time, and scan after each addition.",
                    acid_or_base(tx), live(ml(prot))
                ),
                None,
            ),
            vec![mac(ICO_HEAT, tx.t("heating_plate")), mac(ICO_SCAN, tx.s("스캐너", "Scanner"))],
            vec![mat(None, acid_or_base(tx), live(ml(prot)))],
        ),
        gear(
            step(
                tx.s("여과", "Filter"),
                tr!(
                    tx,
                    "반응이 끝난 뒤에 {}으로 거르고, 이어서 {}로 거르세요.",
                    "After the reaction, strain with {}, then {}.",
                    tx.t("kotton"), tx.t("water_filter")
                ),
                None,
            ),
            vec![],
            vec![
                mat(Some(ICO_KOT), tx.t("kotton"), String::new()),
                mat(Some(ICO_FILT), tx.t("water_filter"), String::new()),
            ],
        ),
        evap_step(tx, vec![
            mat(Some(ICO_ALC), tx.t("alcohol"), live(ml(alc))),
            mat(None, tx.t("lipobond"), live(ml(lipo))),
            mat(None, acid_or_base(tx), live(ml(prot))),
        ]),
        gear(
            step(
                tx.s("포장", "Package"),
                tr!(
                    tx,
                    "{}에서 '{}'를 고르세요. {} {}를 넣으면 {}알이 나오고, 한 알은 5 mL입니다.",
                    "On the {}, choose '{}'. {} {} makes {} pills, and each pill is 5 mL.",
                    tx.t("chem_finisher"), tx.t("caffeine_pill"), tx.t("caffeine"), live(ml(caf)), live(n)
                ),
                None,
            ),
            vec![mac(ICO_FIN, tx.t("chem_finisher"))],
            vec![
                mat(Some("game/vial-caffeine.png"), tx.t("caffeine"), live(ml(caf))),
                mat(Some("game/chem-caf-pill.png"), pill.clone(), live(n)),
            ],
        ),
    ];
    finisher_warning(&mut o, tx, e);
    evap_warning(&mut o, tx, alc + prot + lipo);
    note_heat(&mut o, tx, e, 64.0);
    o
}

// ───────────── ④ Nomore Injector ─────────────

pub const NOM_RED: f64 = 1.0;
pub const NOM_LIPO_MIN: f64 = 0.25; // 추출물 4 mL당 1 mL면 최대 속도. 더 넣어도 빨라지지 않음.
pub const NOM_YIELD: f64 = 0.6;
pub const NOM_ML: f64 = 4.0;
pub const NOM_BASE: f64 = 50.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NomIn {
    /// 섞어서 넣는 드림 캡. 실측이 0일 때 머시·단백질 추정에만 쓴다.
    pub small: f64,
    pub normal: f64,
    pub large: f64,
    /// 드림 캡 머시 실측. 0 이하면 개수 추정.
    pub mush_measured: f64,
    /// 단백질 실측. 0 이하면 개수 추정.
    pub protein_measured: f64,
    /// 가열 후 추출물 실측. 0이면 머시의 50%.
    pub extract_measured: f64,
}

pub fn nomore(i: &NomIn, e: &Equip, tx: &Tx) -> Output {
    let mut o = Output::default();
    // 드림 더스트와 같다. 크기를 더하고, 실측이 있으면 그 머시·단백질·추출물을 쓴다.
    let (_count, mush_est, prot_est) = dream_batch(i.small, i.normal, i.large, 0.0, e.loss());
    let mush = pick(i.mush_measured, mush_est);
    let prot = pick(i.protein_measured, prot_est);
    let extract = pick(i.extract_measured, mush * DREAM_YIELD);
    let caps_txt = mix_phrase(tx, i.small, i.normal, i.large);
    let red = extract * NOM_RED;
    let lipo_min = extract * NOM_LIPO_MIN;
    let nom = extract * NOM_YIELD;
    let n = units(nom, NOM_ML);
    let ex = tx.t("dream_extract");

    o.reagents.push(line(tr!(tx, "추출용 {}", "{} for extraction", tx.t("alcohol")), ml(mush * DREAM_ALC)));
    o.reagents.push(line(tr!(tx, "추출용 {}", "{} for extraction", acid_or_base(tx)), ml(prot)));
    o.reagents.push(line(ex.clone(), ml(extract)));
    o.reagents.push(strong(tx.t("reducing"), ml(red)));
    o.reagents.push(strong(tx.t("lipobond"), ml(lipo_min)));
    o.results.push(line(tr!(tx, "생성 {}", "{} produced", tx.t("nomore")), ml(nom)));
    grade_lines(&mut o, tx, e.purity(), n, NOM_BASE, tx.s("개", "injectors"));

    let mut steps = Vec::new();
    {
        steps.push(Step {
            title: tr!(tx, "{} 만들기", "Make {}", ex),
            detail: tr!(
                tx,
                "{}을 {}으로 만드는 앞부분입니다. 크기는 섞어도 됩니다. 아래 다섯 칸을 순서대로 하세요.",
                "This is the first part of making {} from {}. Sizes can be mixed. Do the five checks below, in order.",
                ex,
                tx.t("dream_cap"),
            ),
            temp: None,
            machines: vec![mac(ICO_BLENDER, tx.t("blender")), mac(ICO_HEAT, tx.t("heating_plate"))],
            materials: vec![mat(Some(ICO_CAP), tx.t("dream_cap"), caps_txt.clone())],
            children: vec![
                gear(
                    step(
                        tx.s("갈기", "Blend"),
                        tr!(
                            tx,
                            "{} {}를 {}에 넣고 가세요. {}가 약 {} 나옵니다.",
                            "Put {} ({}) in the {} and blend. {} comes out to about {}.",
                            tx.t("dream_cap"),
                            caps_txt,
                            tx.t("blender"),
                            tx.t("dream_mush"),
                            live(ml(mush)),
                        ),
                        None,
                    ),
                    vec![mac(ICO_BLENDER, tx.t("blender"))],
                    vec![
                        mat(Some(ICO_CAP), tx.t("dream_cap"), mix_phrase(tx, i.small, i.normal, i.large)),
                        mat(Some("game/chem-dream.png"), tx.t("dream_mush"), live(ml(mush))),
                    ],
                ),
                gear(
                    step(
                        tx.t("alcohol"),
                        tr!(
                            tx,
                            "{} {}를 넣으세요. {} 1 mL당 5 mL라서 수율은 50%이고, {}은 반응에 줄지 않습니다.",
                            "Add {} {}. That is 5 mL per 1 mL of {}, so the yield stays 50%. {} is not used up.",
                            tx.t("alcohol"),
                            live(ml(mush * DREAM_ALC)),
                            tx.t("dream_mush"),
                            tx.t("alcohol"),
                        ),
                        None,
                    ),
                    vec![mac(ICO_HEAT, tx.t("heating_plate"))],
                    vec![mat(Some(ICO_ALC), tx.t("alcohol"), live(ml(mush * DREAM_ALC)))],
                ),
                gear(
                    step(
                        tx.s("가열", "Heat"),
                        tr!(
                            tx,
                            "{}에서 40~49°C를 유지하세요. {} {}는 초당 약 10%씩 반응하고, 한 번에 최소 2 mL는 반응합니다. 0이 되면 바로 끄세요. 50°C부터 {}는 {}이 되고, 60°C부터 {}이 깨집니다.",
                            "On the {}, hold 40–49°C. {} {} reacts at about 10% a second, and at least 2 mL reacts each time. Switch off at 0. From 50°C {} becomes {}, and from 60°C {} breaks down.",
                            tx.t("heating_plate"),
                            tx.t("dream_mush"),
                            live(ml(mush)),
                            tx.t("dream_mush"),
                            tx.t("plant_matter"),
                            ex.clone(),
                        ),
                        Some("40~49°C"),
                    ),
                    vec![mac(ICO_HEAT, tx.t("heating_plate"))],
                    vec![mat(Some("game/chem-dream.png"), tx.t("dream_mush"), live(ml(mush)))],
                ),
                gear(
                    step(
                        tx.s("단백질 맞추기", "Neutralize protein"),
                        tr!(
                            tx,
                            "{} {}를 1 mL씩 넣고, 넣을 때마다 스캔하세요. 둘 중 하나만 쓰고, 넘치면 반대쪽을 같은 양 넣으세요. 같은 양만큼 지워지고, 초당 최대 10%, 최소 1 mL입니다.",
                            "Add {} {}, 1 mL at a time, and scan after each addition. Use only one of them. If it overflows, add the same amount of the other. They cancel equally, up to 10% a second and at least 1 mL.",
                            acid_or_base(tx),
                            live(ml(prot)),
                        ),
                        None,
                    ),
                    vec![mac(ICO_HEAT, tx.t("heating_plate")), mac(ICO_SCAN, tx.s("스캐너", "Scanner"))],
                    vec![mat(None, acid_or_base(tx), live(ml(prot)))],
                ),
                gear(
                    step(
                        tx.s("거르기", "Strain"),
                        tr!(
                            tx,
                            "반응이 끝난 뒤에 {}으로 거르고, 이어서 {}로 거르세요. 그러면 {}이 약 {} 나옵니다.",
                            "After the reaction finishes, strain with {}, then {}. You get {} of about {}.",
                            tx.t("kotton"),
                            tx.t("water_filter"),
                            ex.clone(),
                            live(ml(extract)),
                        ),
                        None,
                    ),
                    vec![],
                    vec![
                        mat(Some(ICO_KOT), tx.t("kotton"), String::new()),
                        mat(Some(ICO_FILT), tx.t("water_filter"), String::new()),
                        mat(None, ex.clone(), live(ml(extract))),
                    ],
                ),
            ],
        });
    }
    steps.extend([
        gear(
            step(
                tr!(tx, "{} 제거", "Remove {}", tx.t("alcohol")),
                tr!(
                    tx,
                    "먼저 {}에서 하룻밤 말리세요. {}이 전체의 10%를 넘으면 반응이 안 됩니다.",
                    "Dry it in the {} overnight first. If {} is over 10% of the mix, nothing reacts.",
                    tx.t("evaporator"), tx.t("alcohol")
                ),
                None,
            ),
            vec![mac(ICO_EVAP, tx.t("evaporator"))],
            vec![mat(Some(ICO_ALC), tx.t("alcohol"), live(ml(mush * DREAM_ALC)))],
        ),
        gear(
            step(
                tx.t("reducing"),
                tr!(
                    tx,
                    "{} {}를 넣으세요. {}과 1:1입니다. 모자라면 수율이 떨어지고, 넘치면 빼낼 수 없습니다.",
                    "Add {} {}. That is 1:1 with the {}. Too little lowers the yield, and you cannot remove the excess.",
                    tx.t("reducing"), live(ml(red)), tx.t("extract")
                ),
                None,
            ),
            vec![mac(ICO_HEAT, tx.t("heating_plate"))],
            vec![mat(None, tx.t("reducing"), live(ml(red)))],
        ),
        gear(
            step(
                tx.t("lipobond"),
                tr!(
                    tx,
                    "{} {} ({}의 1/4)이면 최대 속도입니다. 더 적으면 느리고, 더 많아도 빨라지지 않습니다. 반응에 줄지 않습니다.",
                    "{} {} (1/4 of the {}) is full speed. Less is slower, and more is not faster. It is not used up.",
                    tx.t("lipobond"), live(ml(lipo_min)), tx.t("extract")
                ),
                None,
            ),
            vec![mac(ICO_HEAT, tx.t("heating_plate"))],
            vec![mat(None, tx.t("lipobond"), live(ml(lipo_min)))],
        ),
        gear(
            step(
                tx.s("가열 · 반응", "Heat · react"),
                tr!(
                    tx,
                    "50~55°C를 유지하세요. 이 구간은 초당 10%이고, 45~49°C는 초당 5%입니다. 55°C를 넘으면 반응이 멈추고 {}이 끓습니다.",
                    "Hold 50–55°C (10% a second). 45–49°C is 5% a second. Above 55°C it stops and {} boils.",
                    tx.t("lipobond")
                ),
                Some("50~55°C"),
            ),
            vec![mac(ICO_HEAT, tx.t("heating_plate"))],
            vec![
                mat(None, tx.t("reducing"), live(ml(red))),
                mat(None, tx.t("lipobond"), live(ml(lipo_min))),
            ],
        ),
        gear(
            step(
                tx.s("잔여 확인", "Check leftovers"),
                tr!(
                    tx,
                    "스캔해서 {}가 남아 있으면, 같은 양의 깨끗한 {}을 더 넣고 다시 반응시키세요.",
                    "Scan it. If {} is still left, add the same amount of clean {} and run the reaction again.",
                    tx.t("reducing"), tx.t("extract")
                ),
                None,
            ),
            vec![mac(ICO_SCAN, tx.s("스캐너", "Scanner"))],
            vec![
                mat(None, tx.t("reducing"), String::new()),
                mat(None, tx.t("extract"), String::new()),
            ],
        ),
        gear(
            step(
                tx.s("여과", "Filter"),
                tr!(
                    tx,
                    "{}으로 찌꺼기를 거르세요. {} 1 mL마다 찌꺼기 0.4 mL와 {} 0.6 mL가 나옵니다.",
                    "Filter the debris with {}. Each 1 mL of {} becomes 0.4 mL of debris and 0.6 mL of {}.",
                    tx.t("kotton"), tx.t("extract"), tx.t("nomore")
                ),
                None,
            ),
            vec![],
            vec![
                mat(Some(ICO_KOT), tx.t("kotton"), String::new()),
                mat(None, tx.t("nomore"), live(ml(nom))),
            ],
        ),
        gear(
            step(
                tx.s("증발", "Evaporate"),
                tr!(
                    tx,
                    "{}에 넣고 하룻밤 말리세요. {}과 남은 {}이 빠집니다.",
                    "Dry it in the {} overnight. This removes {} and the leftover {}.",
                    tx.t("evaporator"), tx.t("lipobond"), tx.t("alcohol")
                ),
                None,
            ),
            vec![mac(ICO_EVAP, tx.t("evaporator"))],
            vec![
                mat(None, tx.t("lipobond"), live(ml(lipo_min))),
                mat(Some(ICO_ALC), tx.t("alcohol"), String::new()),
            ],
        ),
        gear(
            step(
                tx.s("포장", "Package"),
                tr!(
                    tx,
                    "{}에서 '{}'를 고르세요. Oxymore가 아닙니다. {} {}를 넣으면 {}개가 나오고, 하나당 4 mL입니다.",
                    "On the {}, choose '{}' (not Oxymore). {} {} makes {} injectors, at 4 mL each.",
                    tx.t("chem_finisher"), tx.t("nomore_injector"), tx.t("nomore"), live(ml(nom)), live(n)
                ),
                None,
            ),
            vec![mac(ICO_FIN, tx.t("chem_finisher"))],
            vec![
                mat(Some("game/nomore.png"), tx.t("nomore"), live(ml(nom))),
                mat(Some("game/nomore.png"), tx.s("개", "injectors"), live(n)),
            ],
        ),
    ]);
    o.steps = steps;
    finisher_warning(&mut o, tx, e);
    note_heat(&mut o, tx, e, 52.0);
    o
}

// ───────────── ⑤ Phanta Pill ─────────────

pub const PH_METH: f64 = 125.0;
/// 안정제 125 mL를 없애는 산. 게임은 μl 정수로 27.888 mL이고, 화면은 0.1 mL 올림.
pub const PH_ACID: f64 = 27.9;
pub const PH_RED: f64 = 0.75;
pub const PH_YIELD: f64 = 0.1;
pub const PH_ML: f64 = 0.5;
pub const PH_BASE: f64 = 12.0;
/// 0.5 mL 알약에 판타 0.375 mL. 이 값 이상이면 독성, 100%면 치명.
pub const PH_TOXIC: f64 = 0.75;

/// 안정제 `stab` mL를 없애려고 넣을 산(또는 염기).
/// HandleStabilizingAgentSedimentation 과 같이 μl 정수로 계산하고, 화면은 0.1 mL 단위로 올린다.
/// 매초 min(산, 안정제)의 20%(최소 1000 μl)가 찌꺼기가 되고, 산은 5%(최소 100 μl)씩 준다.
fn acid_for_stabilizer(stab_ml: f64) -> f64 {
    if stab_ml <= 0.0 {
        return 0.0;
    }
    if (stab_ml - PH_METH).abs() < 1e-6 {
        return PH_ACID;
    }
    let stab = (stab_ml * 1000.0).round() as i64;
    let cleared = |acid: i64| -> bool {
        let mut a = acid;
        let mut s = stab;
        for _ in 0..200_000 {
            if s <= 0 {
                return true;
            }
            if a <= 0 {
                return false;
            }
            let pool = a.min(s);
            let conv = pool.min(((pool as f64) * 0.2) as i64).max(1000).min(pool);
            s -= conv;
            let rem = a.min((((a as f64) * 0.05) as i64).max(100));
            a -= rem;
        }
        s <= 0
    };
    let mut lo = 0i64;
    let mut hi = stab.max(1000);
    while !cleared(hi) {
        hi = hi.saturating_mul(2);
    }
    while lo + 1 < hi {
        let mid = (lo + hi) / 2;
        if cleared(mid) { hi = mid; } else { lo = mid; }
    }
    let ml = hi as f64 / 1000.0;
    (ml * 10.0 - 1e-9).ceil() / 10.0
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PhantaIn {
    pub bottles: f64,
    pub meth_measured: f64,
    /// 판매 목표 순도 (0~1)
    pub sell_purity: f64,
}

pub fn phanta(i: &PhantaIn, e: &Equip, tx: &Tx) -> Output {
    let mut o = Output::default();
    let meth = pick(i.meth_measured, i.bottles * PH_METH);
    // 안정제는 메틸올과 같은 양. 산 소모는 선형이 아니다.
    let acid = acid_for_stabilizer(meth);
    let red = meth * PH_RED;
    let ph = meth * PH_YIELD;
    let p = if i.sell_purity > 0.0 { i.sell_purity.min(e.max_purity()) } else { e.max_purity() };
    // 모듈 0개는 99°C라 120°C에 닿지 못한다. 레시피 양은 단계에 남기고, 나온 알약은 0이다.
    let reachable = e.heat_seconds(125.0).is_some();
    let ph_out = if reachable { ph } else { 0.0 };
    let n_pure = units(ph_out, PH_ML);
    let n_pure_step = units(ph, PH_ML);
    // 순도 p로 희석하면 알약 1개(0.5 mL)에 Phanta 0.5·p mL — 추정
    let n_diluted = units(ph_out, PH_ML * p);
    let n_diluted_step = units(ph, PH_ML * p);
    let nm = tx.t("nmethylol");

    o.reagents.push(line(nm.clone(), ml(meth)));
    o.reagents.push(strong(tr!(tx, "{} ({} 제거)", "{} (removes {})", tx.t("acid"), tx.t("stabilizer")), tr!(tx, "약 {}", "~{}", ml(acid))));
    o.reagents.push(strong(tx.t("reducing"), ml(red)));
    o.results.push(line(tr!(tx, "생성 {}", "{} produced", tx.t("phanta")), ml(ph_out)));
    o.results.push(line(tx.s("순수 상태 알약 수", "Pills if undiluted"), tr!(tx, "{} 알", "{}", n_pure)));
    grade_lines(&mut o, tx, p, n_diluted, PH_BASE, tx.s("알 (희석 기준, 추정)", "pills (diluted, estimate)"));

    o.steps = vec![
        gear(
            step(
                tx.s("개봉 · 측정", "Open · measure"),
                tr!(
                    tx,
                    "{} {}병을 여세요. {}가 약 {} 나오고, {}도 같은 양이 들어 있습니다.",
                    "Open {} bottle(s) of {}. You get about {} of {}, plus the same amount of {}.",
                    if tx.ko() { tx.t("restricted_pack") } else { live(count_label(i.bottles)) },
                    if tx.ko() { live(count_label(i.bottles)) } else { tx.t("restricted_pack") },
                    if tx.ko() { nm.clone() } else { live(ml(meth)) },
                    if tx.ko() { live(ml(meth)) } else { nm.clone() },
                    tx.t("stabilizer")
                ),
                None,
            ),
            vec![],
            vec![
                mat(None, tx.t("restricted_pack"), live(count_label(i.bottles))),
                mat(None, nm.clone(), live(ml(meth))),
                mat(None, tx.t("stabilizer"), live(ml(meth))),
            ],
        ),
        gear(
            step(
                tr!(tx, "{} 제거", "Remove {}", tx.t("stabilizer")),
                tr!(
                    tx,
                    "{}을 약 {} 넣으세요. {}가 0이 될 때까지 조금씩 넣습니다. 남아 있으면 그 양만큼 {}는 반응하지 못합니다.",
                    "Add {} of about {}. Add a little at a time until {} reads 0. Whatever is left stops that much {} from reacting.",
                    tx.t("acid"), live(ml(acid)), tx.t("stabilizer"), nm.clone()
                ),
                None,
            ),
            vec![mac(ICO_HEAT, tx.t("heating_plate")), mac(ICO_SCAN, tx.s("스캐너", "Scanner"))],
            vec![
                mat(None, tx.t("acid"), live(ml(acid))),
                mat(None, tx.t("stabilizer"), live(ml(meth))),
            ],
        ),
        gear(
            step(
                tx.s("남은 산 지우기", "Clear leftover acid"),
                tr!(
                    tx,
                    "남은 {}은 같은 양의 {}로 지우세요. {}를 더 넣었으면 같은 양의 {}으로 지우세요. 찌꺼기는 반응이 끝난 뒤에 {}으로 거르세요.",
                    "Cancel leftover {} with the same amount of {}. Extra {} is removed by the same amount of {}. After the reaction, filter the debris with {}.",
                    tx.t("acid"), tx.t("base"), tx.t("base"), tx.t("acid"), tx.t("kotton")
                ),
                None,
            ),
            vec![],
            vec![
                mat(None, tx.t("base"), String::new()),
                mat(None, tx.t("acid"), String::new()),
                mat(Some(ICO_KOT), tx.t("kotton"), String::new()),
            ],
        ),
        gear(
            step(
                tx.t("reducing"),
                tr!(
                    tx,
                    "{} {}를 넣으세요. {}의 0.75배입니다. 넘치면 빼낼 수 없습니다.",
                    "Add {} {}. That is 0.75× the {}. You cannot remove the excess.",
                    tx.t("reducing"), live(ml(red)), nm.clone()
                ),
                None,
            ),
            vec![mac(ICO_HEAT, tx.t("heating_plate"))],
            vec![mat(None, tx.t("reducing"), live(ml(red)))],
        ),
        gear(
            step(
                tx.s("가열 · 반응", "Heat · react"),
                tr!(
                    tx,
                    "120~129°C로 맞추세요. 110~119°C에서는 6배 느립니다. 130°C부터는 초당 2%가 사라집니다. {} 모듈이 1개 이상 있어야 합니다.",
                    "Hold 120–129°C. At 110–119°C it is 6× slower. From 130°C you lose 2% a second. The {} needs at least 1 module.",
                    tx.t("heating_plate")
                ),
                Some("120~129°C"),
            ),
            vec![mac(ICO_HEAT, tx.t("heating_plate"))],
            vec![mat(None, nm.clone(), live(ml(meth)))],
        ),
        gear(
            step(
                tx.s("여과", "Filter"),
                tr!(tx, "{}으로 {}를 거르세요.", "Remove the {} with the {}.",
                    if tx.ko() { tx.t("kotton") } else { tx.t("debris") },
                    if tx.ko() { tx.t("debris") } else { tx.t("kotton") }),
                None,
            ),
            vec![],
            vec![
                mat(Some(ICO_KOT), tx.t("kotton"), String::new()),
                mat(None, tx.t("debris"), String::new()),
            ],
        ),
        gear(
            step(
                tx.s("증발", "Evaporate"),
                tr!(tx, "{}에 넣고 하룻밤 말리세요.", "Dry it in the {} overnight.", tx.t("evaporator")),
                None,
            ),
            vec![mac(ICO_EVAP, tx.t("evaporator"))],
            vec![mat(None, tx.t("phanta"), live(ml(ph)))],
        ),
        gear(
            step(
                tx.s("포장", "Package"),
                tr!(
                    tx,
                    "{}에서 '{}'를 고르세요. {} {}를 넣으면, 희석하지 않았을 때 {}알이 나옵니다. 순도 {}로 희석하면 약 {}알입니다.",
                    "On the {}, choose '{}'. {} {} makes {} pills undiluted, and about {} pills diluted to {} purity.",
                    tx.t("chem_finisher"), tx.t("phanta_pill"), tx.t("phanta"), live(ml(ph)),
                    live(n_pure_step),
                    live(if tx.ko() { format!("{:.0}%", p * 100.0) } else { n_diluted_step.to_string() }),
                    live(if tx.ko() { n_diluted_step.to_string() } else { format!("{:.0}%", p * 100.0) })
                ),
                None,
            ),
            vec![mac(ICO_FIN, tx.t("chem_finisher"))],
            vec![
                mat(Some("game/vial-phanta.png"), tx.t("phanta"), live(ml(ph))),
                mat(Some("game/phanta.png"), tx.t("phanta_pill"), live(n_diluted_step)),
            ],
        ),
    ];
    if e.heating < 1 {
        o.warnings.push(tr!(
            tx,
            "{} 모듈이 0개이면 99°C까지만 올라가서 {}를 만들 수 없습니다. 모듈이 1개 이상 필요합니다.",
            "A {} with 0 modules only reaches 99°C, so you cannot make {}. Install at least 1 module.",
            tx.t("heating_plate"), tx.t("phanta")
        ));
    }
    if p + 1e-9 >= PH_TOXIC {
        o.warnings.push(tr!(
            tx,
            "판매 순도 {}: {}는 0.5 mL 알약 기준 75%부터 독성, 100%면 치명입니다. 60%대(길거리 등급)로 희석하세요.",
            "Selling purity {}: {} is toxic from 75% of a 0.5 mL pill, and lethal at 100%. Dilute into the 60s (street grade).",
            live(format!("{:.0}%", p * 100.0)), tx.t("phanta")
        ));
    }
    o.warnings.push(tx.s(
        "희석 알약 수는 '알약 1개 = 혼합물 0.5 mL' 규칙에서 계산한 추정치. 희석 재료·방법은 가이드에 명시 없음.",
        "Diluted pill count is an estimate from the '1 pill = 0.5 mL mixture' rule. Guides don't say what to dilute with.",
    ));
    note_heat(&mut o, tx, e, 125.0);
    o
}

// ───────────── 입력 파싱 ─────────────

/// 입력칸 문자열 → 숫자. 쉼표 소수점(12,5), 끝의 점(12.), 앞의 점(.5), 공백 허용.
/// 빈 칸은 0. 숫자로 읽을 수 없으면 None (계산값은 직전 값 유지).
pub fn parse_num(s: &str) -> Option<f64> {
    let t: String = s.trim().replace(',', ".").chars().filter(|c| !c.is_whitespace()).collect();
    if t.is_empty() || t == "." {
        return Some(0.0);
    }
    let t = if t.ends_with('.') { &t[..t.len() - 1] } else { &t[..] };
    let t = if t.starts_with('.') { format!("0{}", t) } else { t.to_string() };
    match t.parse::<f64>() {
        Ok(v) if v.is_finite() && v >= 0.0 => Some(v),
        _ => None,
    }
}

/// 성능·효능처럼 음수가 되는 입력. 빈 칸과 부호만 있는 칸은 0.
pub fn parse_signed(s: &str) -> Option<f64> {
    let t: String = s.trim().replace(',', ".").chars().filter(|c| !c.is_whitespace()).collect();
    if t.is_empty() || t == "." || t == "-" || t == "-." {
        return Some(0.0);
    }
    let neg = t.starts_with('-');
    let rest = if neg { &t[1..] } else { &t[..] };
    if rest.is_empty() || rest.starts_with('-') {
        return None;
    }
    let rest = if rest.ends_with('.') { &rest[..rest.len() - 1] } else { rest };
    let rest = if rest.starts_with('.') { format!("0{rest}") } else { rest.to_string() };
    match rest.parse::<f64>() {
        Ok(v) if v.is_finite() => Some(if neg { -v } else { v }),
        _ => None,
    }
}

// ───────────── 수경: 성능 · 효능 · 품질 · 이익 ─────────────
// 출처: nicokobo Hydroponic System / machine modules (0.46D).
// 작업 = truncate_toward_zero(8 + truncate(8×성능÷2)÷100). 성능·품질 배율은 1/2.
// 전력 = max(1, 8 − truncate(8×효능÷100)). 효능은 배율을 쓰지 않는다.
// 개수 = round_away_from_zero(기본 × (1 + truncate(품질÷2)÷100)).
// 그 다음 종별 모듈을 더하고, 건강 배율은 가까운 정수(0.5는 짝수)로 맞춘다. 최소 1개.
// 이익 = 수확 기본값 + 씨앗 회수 기대값 − 씨앗값 − 전력비.
// 전력 단가 기본은 전류 변환기 1.5 cr/kJ. 물과 기계 값 300 cr는 빼지 않는다.

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum GrowCrop {
    Dream,
    Coffee,
    Kotton,
    Bloom,
    Nutri,
    Filler,
    Reed,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum GrowKind {
    Dream,
    Meal,
    Nightmare,
    Coffee,
    Fiber,
    Fabric,
    Berry,
    Nutri,
    Filler,
    Filter,
}

#[derive(Clone, Copy, Debug)]
pub struct GrowIn {
    pub crop: GrowCrop,
    pub perf: i64,
    pub eff: i64,
    pub qual: i64,
    pub machines: i64,
    pub health: i64,
    pub neutralizer: i64,
    pub nightmare: i64,
    pub loom: i64,
    pub nutri_mod: i64,
    pub filler_prod: i64,
    pub filters: i64,
    pub cr_per_kj: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GrowOut {
    pub speed: i64,
    pub nights: i64,
    pub nights_next: i64,
    pub kj_night: i64,
    pub ml_night: i64,
    pub adj_quality: i64,
    pub before_health: i64,
    /// 기계 1대 분량
    pub count: i64,
    pub small: i64,
    pub normal: i64,
    pub large: i64,
    pub huge: i64,
    pub kind: GrowKind,
    /// 아래 금액은 기계 수를 곱한 값
    pub revenue: f64,
    pub seed_cost: f64,
    pub seed_back: f64,
    pub power_cost: f64,
    pub profit: f64,
    pub per_night: f64,
    /// 블룸베리 첫 수확은 씨앗 40 cr와 더 긴 밤을 뺀다. 다른 작물은 profit과 같다.
    pub first_profit: f64,
    pub machines: i64,
    pub stalled: bool,
    /// 기계 1대당 돌아올 씨앗의 기대 개수
    pub seed_each: f64,
}

fn grow_speed(perf: i64) -> i64 {
    let inner = (8.0 * perf as f64 / 2.0).trunc();
    (8.0 + inner / 100.0).trunc().max(0.0) as i64
}

fn grow_kj(eff: i64) -> i64 {
    let sub = (8.0 * eff as f64 / 100.0).trunc() as i64;
    (8 - sub).max(1)
}

fn nights_for(work: i64, speed: i64) -> i64 {
    if speed <= 0 { 0 } else { (work + speed - 1) / speed }
}

fn apply_quality(base: i64, qual: i64) -> i64 {
    let adj = qual / 2;
    let num = base.saturating_mul(100i64.saturating_add(adj));
    if num <= 0 {
        return 0;
    }
    let q = num / 100;
    let r = num % 100;
    if r * 2 >= 100 { q + 1 } else { q }
}

/// 건강 배율. 0.5는 짝수로 맞추고, 원래 개수가 있으면 최소 1.
fn mul_even(count: i64, num: i64, den: i64) -> i64 {
    if count <= 0 || den <= 0 {
        return 0;
    }
    let prod = count.saturating_mul(num);
    let q = prod / den;
    let r = prod % den;
    let rounded = if r * 2 < den {
        q
    } else if r * 2 > den {
        q + 1
    } else if q % 2 == 0 {
        q
    } else {
        q + 1
    };
    rounded.max(1)
}

fn dream_factor(h: i64) -> (i64, i64) {
    if h <= 15 { (1, 2) } else if h <= 30 { (13, 20) } else if h <= 50 { (4, 5) } else if h <= 70 { (9, 10) } else { (1, 1) }
}

fn coffee_factor(h: i64) -> (i64, i64) {
    if h <= 15 { (1, 2) } else if h <= 30 { (3, 5) } else if h <= 50 { (7, 10) } else if h <= 70 { (4, 5) } else { (1, 1) }
}

/// (작음, 보통, 큼). 비율은 버리고 나머지는 다른 크기로 보낸다.
fn size_split(count: i64, health: i64) -> (i64, i64, i64) {
    if count <= 0 {
        return (0, 0, 0);
    }
    if health >= 91 {
        return (0, 0, count);
    }
    if health >= 81 {
        let large = count * 70 / 100;
        return (0, count - large, large);
    }
    if health >= 71 {
        let large = count * 20 / 100;
        return (0, count - large, large);
    }
    if health >= 51 {
        return (0, count, 0);
    }
    if health >= 31 {
        let small = count * 50 / 100;
        return (small, count - small, 0);
    }
    if health >= 16 {
        let small = count * 80 / 100;
        return (small, count - small, 0);
    }
    (count, 0, 0)
}

fn nutri_pack(count: i64, health: i64, qual: i64) -> (i64, i64, i64, i64) {
    if count <= 0 {
        return (0, 0, 0, 0);
    }
    if health >= 100 || (health >= 96 && qual > 50) {
        return (0, 0, 0, count);
    }
    if health >= 96 {
        let huge = count / 2;
        return (0, 0, count - huge, huge);
    }
    let (s, n, l) = size_split(count, health);
    (s, n, l, 0)
}

/// 전용 모듈은 그 작물 기계에만 성능·효능을 더한다. 개수만큼 합산된다.
fn specialist_mods(i: &GrowIn) -> (i64, i64) {
    match i.crop {
        GrowCrop::Dream => {
            let neu = i.neutralizer.max(0);
            let night = i.nightmare.max(0);
            (15 * neu - 33 * night, 15 * neu - 50 * night)
        }
        GrowCrop::Kotton => {
            let n = i.loom.max(0);
            (-50 * n, -100 * n)
        }
        GrowCrop::Nutri => {
            let n = i.nutri_mod.max(0);
            (-10 * n, -10 * n)
        }
        GrowCrop::Filler => (0, -25 * i.filler_prod.max(0)),
        GrowCrop::Reed => (0, -15 * i.filters.max(0)),
        GrowCrop::Coffee | GrowCrop::Bloom => (0, 0),
    }
}

pub fn grow(i: &GrowIn) -> GrowOut {
    let machines = i.machines.max(0);
    let health = i.health.clamp(0, 100);
    let (extra_perf, extra_eff) = specialist_mods(i);
    let speed = grow_speed(i.perf.saturating_add(extra_perf));
    let kj = grow_kj(i.eff.saturating_add(extra_eff));
    let stalled = speed <= 0;
    let adj = i.qual / 2;
    let cr = if i.cr_per_kj.is_finite() && i.cr_per_kj > 0.0 { i.cr_per_kj } else { 0.0 };
    let m = machines as f64;

    let (work, work_next, ml, base) = match i.crop {
        GrowCrop::Dream => (28, 28, 100, 8),
        GrowCrop::Coffee => (21, 21, 100, 8),
        GrowCrop::Kotton => (43, 43, 250, 13),
        GrowCrop::Bloom => (22, 12, 100, 6),
        GrowCrop::Nutri => (16, 16, 100, 7),
        GrowCrop::Filler => (8, 8, 451, 5),
        GrowCrop::Reed => (18, 18, 20, 0),
    };
    let nights = nights_for(work, speed);
    let nights_next = nights_for(work_next, speed);

    let mut before = if i.crop == GrowCrop::Reed { i.filters.max(0) } else { apply_quality(base, i.qual) };
    let mut kind = match i.crop {
        GrowCrop::Dream => GrowKind::Dream,
        GrowCrop::Coffee => GrowKind::Coffee,
        GrowCrop::Kotton => GrowKind::Fiber,
        GrowCrop::Bloom => GrowKind::Berry,
        GrowCrop::Nutri => GrowKind::Nutri,
        GrowCrop::Filler => GrowKind::Filler,
        GrowCrop::Reed => GrowKind::Filter,
    };
    match i.crop {
        GrowCrop::Dream => {
            let neu = i.neutralizer.max(0);
            before += 2 * neu;
            if neu > 0 {
                kind = GrowKind::Meal;
            } else if i.nightmare.max(0) > 0 {
                kind = GrowKind::Nightmare;
            }
        }
        GrowCrop::Nutri => before += i.nutri_mod.max(0),
        GrowCrop::Filler => {
            if i.filler_prod.max(0) > 0 {
                before += 4;
            }
        }
        GrowCrop::Kotton => {
            if i.loom.max(0) > 0 {
                kind = GrowKind::Fabric;
            }
        }
        _ => {}
    }
    let before_health = before.max(0);

    let grown = if stalled {
        0
    } else {
        match i.crop {
            GrowCrop::Dream | GrowCrop::Kotton => {
                let (n, d) = dream_factor(health);
                mul_even(before_health, n, d)
            }
            GrowCrop::Coffee => {
                let (n, d) = coffee_factor(health);
                mul_even(before_health, n, d)
            }
            _ => before_health,
        }
    };

    let (count, small, normal, large, huge) = if stalled || grown <= 0 {
        (0, 0, 0, 0, 0)
    } else if kind == GrowKind::Filler {
        let regular = (grown - 1).max(1);
        (regular + 1, 1, regular, 0, 0)
    } else if kind == GrowKind::Nutri {
        let (s, n, l, h) = nutri_pack(grown, health, i.qual);
        (grown, s, n, l, h)
    } else if matches!(kind, GrowKind::Dream | GrowKind::Meal | GrowKind::Fiber) {
        let (s, n, l) = size_split(grown, health);
        (grown, s, n, l, 0)
    } else {
        (grown, 0, grown, 0, 0)
    };

    let (ps, pn, pl, ph) = match kind {
        GrowKind::Dream => (17.0, 23.0, 31.0, 0.0),
        GrowKind::Meal => (13.0, 19.0, 27.0, 0.0),
        GrowKind::Nightmare => (0.0, 26.0, 0.0, 0.0),
        GrowKind::Coffee => (0.0, 28.0, 0.0, 0.0),
        GrowKind::Fiber => (36.0, 46.0, 60.0, 0.0),
        GrowKind::Fabric => (0.0, 65.0, 0.0, 0.0),
        GrowKind::Berry => (0.0, 14.0, 0.0, 0.0),
        GrowKind::Nutri => (8.0, 12.0, 18.0, 32.0),
        GrowKind::Filler => (7.0, 11.0, 0.0, 0.0),
        GrowKind::Filter => (0.0, 20.0, 0.0, 0.0),
    };
    let per_rev = small as f64 * ps + normal as f64 * pn + large as f64 * pl + huge as f64 * ph;

    let (seed_price, seed_each) = match i.crop {
        GrowCrop::Dream => (24.0, 1.25),
        GrowCrop::Coffee => (28.0, 0.0),
        GrowCrop::Kotton => {
            let n = if health > 80 { 2.0 } else if health > 50 { 1.5 } else { 1.0 };
            (20.0, n)
        }
        GrowCrop::Bloom => (0.0, 0.0),
        GrowCrop::Nutri => (0.0, 0.0),
        GrowCrop::Filler => (9.0, if i.filler_prod.max(0) > 0 { 0.0 } else { 1.5 }),
        GrowCrop::Reed => (20.0, 1.5),
    };

    let cycles = if i.crop == GrowCrop::Bloom { nights_next } else { nights };
    let revenue = per_rev * m;
    let seed_cost = if stalled { 0.0 } else { seed_price * m };
    let seed_back = if stalled { 0.0 } else { seed_price * seed_each * m };
    let power_cost = if stalled { 0.0 } else { kj as f64 * cycles as f64 * m * cr };
    let profit = if stalled { 0.0 } else { revenue + seed_back - seed_cost - power_cost };
    let per_night = if stalled || cycles <= 0 { 0.0 } else { profit / cycles as f64 };
    let first_profit = if stalled {
        0.0
    } else if i.crop == GrowCrop::Bloom {
        let first_power = kj as f64 * nights as f64 * m * cr;
        revenue - first_power - 40.0 * m
    } else {
        profit
    };

    GrowOut {
        speed,
        nights,
        nights_next,
        kj_night: kj,
        ml_night: ml,
        adj_quality: adj,
        before_health,
        count,
        small,
        normal,
        large,
        huge,
        kind,
        revenue,
        seed_cost,
        seed_back,
        power_cost,
        profit,
        per_night,
        first_profit,
        machines,
        stalled,
        seed_each,
    }
}

// ───────────── 양조: 점수 · 등급 · 숙성 · 이익 ─────────────
// 출처: nicokobo Brewing / Wine Bottle / AgeWell (0.46D).
// 점수 = 베리 합 + (두 줌 이상이면 1) + (효모가 있으면 1) + 물.
// 며칠 = ceil(4 / 효모 힘). 합성 효모는 글룸베리 와인(기본값 44)이고 숙성되지 않습니다.
// 진짜 와인 기본값 100. 숙성 1단마다 +3. 등급 %를 그 기본값에 곱합니다.
// 에이지웰은 밤마다 자연 숙성 1단에 더해 1 + floor(품질/125)단. 전력 기본 24 kJ.
// 성능·효능은 각각 배율 1/2로 전력을 줄이고, 최소 1 kJ. 전력은 병마다가 아니라 기계마다 한 번.
// 이익 = 판매 − 베리 14 cr × 줌 − 효모값 − 전력비. 물과 빈 병 12 cr, 바이오리액터 250 cr, 에이지웰 350 cr는 빼지 않습니다.

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum BrewYeast {
    None,
    Normal,
    Super,
    Reactor,
    Synthetic,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum BrewWater {
    Pure,
    High,
    Base,
    Ghost,
    Rust,
    Gutter,
}

#[derive(Clone, Copy, Debug)]
pub struct BrewIn {
    pub small: i64,
    pub normal: i64,
    pub plain: i64,
    pub moldy: i64,
    pub yeast: BrewYeast,
    pub water: BrewWater,
    pub bottles: i64,
    /// 발효가 끝난 뒤 병이 앉아 있는 밤
    pub age_nights: i64,
    /// 0이면 선반 숙성. 1 이상이면 그 밤을 에이지웰 안에서 보냅니다.
    pub racks: i64,
    pub age_qual: i64,
    pub age_perf: i64,
    pub age_eff: i64,
    pub cr_per_kj: f64,
    /// 합성 효모 가격. 위키 항목에 없어서 화면 기본값은 0.
    pub synthetic_cr: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BrewOut {
    pub started: bool,
    pub gloom: bool,
    pub score: i64,
    /// 0 못 마심, 1 버킷, 2 홈브루, 3 프로덕션, 4 리저브, 5 마스터. 글룸은 gloom.
    pub grade: u8,
    pub nights: i64,
    pub age_steps: i64,
    pub revenue: f64,
    pub berry_cost: f64,
    pub yeast_cost: f64,
    pub power_cost: f64,
    pub profit: f64,
    pub per_night: f64,
    pub bottles: i64,
    pub kj_night: i64,
}

fn water_points(w: BrewWater) -> i64 {
    match w {
        BrewWater::Pure | BrewWater::High => 1,
        BrewWater::Base => 0,
        BrewWater::Ghost => -1,
        BrewWater::Rust => -2,
        BrewWater::Gutter => -3,
    }
}

fn yeast_power(y: BrewYeast) -> i64 {
    match y {
        BrewYeast::None => 1,
        BrewYeast::Super => 4,
        BrewYeast::Normal | BrewYeast::Reactor | BrewYeast::Synthetic => 2,
    }
}

fn yeast_price(y: BrewYeast, synthetic_cr: f64) -> f64 {
    match y {
        BrewYeast::None | BrewYeast::Reactor => 0.0,
        BrewYeast::Normal => 10.0,
        BrewYeast::Super => 20.0,
        BrewYeast::Synthetic => {
            if synthetic_cr.is_finite() && synthetic_cr > 0.0 { synthetic_cr } else { 0.0 }
        }
    }
}

fn wine_pct(score: i64) -> i64 {
    if score <= 0 { 0 }
    else if score == 1 { 85 }
    else if score == 2 { 100 }
    else if score <= 4 { 125 }
    else if score == 5 { 150 }
    else { 175 }
}

fn wine_grade(score: i64) -> u8 {
    if score <= 0 { 0 }
    else if score == 1 { 1 }
    else if score == 2 { 2 }
    else if score <= 4 { 3 }
    else if score == 5 { 4 }
    else { 5 }
}

/// 에이지웰 전력. 기본 24 kJ. 성능과 효능이 각각 배율 2로 깎고, 최소 1.
fn agewell_kj(perf: i64, eff: i64) -> i64 {
    let cut = |stat: i64| {
        let inner = (24.0 * stat as f64 / 2.0).trunc();
        (inner / 100.0).trunc()
    };
    (24.0 - cut(perf) - cut(eff)).max(1.0) as i64
}

pub fn brew(i: &BrewIn) -> BrewOut {
    let small = i.small.max(0);
    let normal = i.normal.max(0);
    let plain = i.plain.max(0);
    let moldy = i.moldy.max(0);
    let bottles = i.bottles.max(0);
    let age_nights = i.age_nights.max(0);
    let racks = i.racks.max(0);
    let handfuls = small + normal + plain + moldy;
    let gloom = matches!(i.yeast, BrewYeast::Synthetic);
    let started = bottles > 0 && (gloom || handfuls > 0);
    let cr = if i.cr_per_kj.is_finite() && i.cr_per_kj > 0.0 { i.cr_per_kj } else { 0.0 };

    let mut score = small * 2 + normal - moldy;
    if handfuls >= 2 { score += 1; }
    if !matches!(i.yeast, BrewYeast::None) { score += 1; }
    score += water_points(i.water);

    let nights = if started {
        let power = yeast_power(i.yeast);
        (4 + power - 1) / power
    } else {
        0
    };
    let (grade, shown_score) = if gloom { (0, 3) } else { (wine_grade(score), score) };
    let steps = if !started || gloom || age_nights == 0 {
        0
    } else if racks > 0 {
        let extra = 1 + i.age_qual.max(0) / 125;
        age_nights * (1 + extra)
    } else {
        age_nights
    };
    let per = if !started {
        0.0
    } else if gloom {
        44.0
    } else {
        (100 + 3 * steps) as f64 * wine_pct(score) as f64 / 100.0
    };
    let m = if started { bottles as f64 } else { 0.0 };
    let revenue = per * m;
    let berry_cost = 14.0 * handfuls as f64 * m;
    let yeast_cost = yeast_price(i.yeast, i.synthetic_cr) * m;
    let kj = agewell_kj(i.age_perf, i.age_eff);
    let power_cost = if started && !gloom && racks > 0 && age_nights > 0 {
        kj as f64 * age_nights as f64 * racks as f64 * cr
    } else {
        0.0
    };
    let profit = if started { revenue - berry_cost - yeast_cost - power_cost } else { 0.0 };
    // 글룸베리는 숙성되지 않으므로 발효 밤만 나눈다.
    let span = if !started { 0 } else if gloom { nights } else { nights + age_nights };
    let per_night = if span > 0 { profit / span as f64 } else { 0.0 };

    BrewOut {
        started,
        gloom,
        score: if started { shown_score } else { 0 },
        grade,
        nights,
        age_steps: steps,
        revenue,
        berry_cost,
        yeast_cost,
        power_cost,
        profit,
        per_night,
        bottles,
        kj_night: kj,
    }
}

// ───────────── 테스트: 위키 수치와 대조 ─────────────

#[cfg(test)]
mod tests {
    use super::*;
    const FULL: Equip = Equip { blender: 4, finisher: 4, heating: 1, purity_override: 0.0 };

    fn approx(a: f64, b: f64, tol: f64) -> bool {
        (a - b).abs() <= tol
    }
    fn ko() -> Tx {
        Tx::default()
    }

    #[test]
    fn parse_inputs() {
        assert_eq!(parse_num("12."), Some(12.0));
        assert_eq!(parse_num("12.5"), Some(12.5));
        assert_eq!(parse_num("12,5"), Some(12.5));
        assert_eq!(parse_num(".5"), Some(0.5));
        assert_eq!(parse_num(""), Some(0.0));
        assert_eq!(parse_num("."), Some(0.0));
        assert_eq!(parse_num(" 79.0 "), Some(79.0));
        assert_eq!(parse_num("1.2.3"), None);
        assert_eq!(parse_num("abc"), None);
        assert_eq!(parse_num("-3"), None);
    }

    #[test]
    fn grades() {
        assert_eq!(grade(1.0).0, "g_lab");
        assert_eq!(grade(0.99).0, "g_lab");
        assert_eq!(grade(0.97).0, "g_pharma");
        assert_eq!(grade(0.88).0, "g_near");
        assert_eq!(grade(0.61).0, "g_street");
        assert_eq!(grade(0.1).0, "g_starch");
    }

    fn d(count: f64, weight: f64, measured: f64) -> DreamIn {
        DreamIn {
            small: 0.0, normal: count, large: 0.0, weight_g: weight,
            mush_measured: measured, protein_measured: 0.0, extract_measured: 0.0, portion: false,
        }
    }
    fn nom(caps: f64, mush: f64, prot: f64) -> NomIn {
        NomIn { small: 0.0, normal: caps, large: 0.0, mush_measured: mush, protein_measured: prot, extract_measured: 0.0 }
    }

    #[test]
    fn dream_matches_picked_up_cap() {
        // 보통 캡: (trunc(27.333ml)+2ml)×0.75 = 22.0 mL. 모듈 4면 손실 0.
        let one = dream(&d(1.0, 0.0, 0.0), &FULL, &ko());
        assert_eq!(one.reagents[0].value, "22.0 mL");
        assert_eq!(one.units, 5);
        // 3개 · 모듈 0 (손실 35%): 22×0.65×3 = 42.9 mL
        let bare = dream(&d(3.0, 0.0, 0.0), &Equip { blender: 0, ..FULL }, &ko());
        assert!(bare.results.iter().any(|l| l.label == "캡 하나" && l.value == "22.0 mL"));
        assert_eq!(bare.reagents[0].value, "42.9 mL");
        let o3 = dream(&d(3.0, 0.0, 0.0), &FULL, &ko());
        assert_eq!(o3.reagents[0].value, "66.0 mL");
        assert_eq!(o3.units, 16);
        assert!(approx(o3.value, 676.8, 1e-6));
    }

    #[test]
    fn nightmare_matches_wiki() {
        let o = nightmare(&NightIn { count: 4.0, mush_measured: 0.0, protein_measured: 0.0 }, &FULL, &ko());
        assert_eq!(NIGHT_MUSH, 15.0);
        assert_eq!(NIGHT_PROT, 2.0);
        assert_eq!(NIGHT_MICROBE, 5.0);
        assert_eq!(o.reagents[0].value, "60.0 mL");
        assert!(o.results.iter().any(|l| l.label == "캡 하나" && l.value == "15.0 mL"));
        assert_eq!(o.units, 7);
    }

    #[test]
    fn nightmare_protein_and_microbes_scale_with_caps() {
        let one = nightmare(&NightIn { count: 1.0, mush_measured: 0.0, protein_measured: 0.0 }, &FULL, &ko());
        let two = nightmare(&NightIn { count: 2.0, mush_measured: 0.0, protein_measured: 0.0 }, &FULL, &ko());
        assert_eq!(one.reagents[2].value, "2.0 mL");
        assert_eq!(two.reagents[2].value, "4.0 mL");
        assert!(one.steps[0].detail.contains("\u{E000}2.0 mL\u{E001}"), "{}", one.steps[0].detail);
        assert!(one.steps[0].detail.contains("\u{E000}5.0 mL\u{E001}"), "{}", one.steps[0].detail);
        assert!(two.steps[0].detail.contains("\u{E000}4.0 mL\u{E001}"), "{}", two.steps[0].detail);
        assert!(two.steps[0].detail.contains("\u{E000}10.0 mL\u{E001}"), "{}", two.steps[0].detail);
        assert!(one.steps[3].detail.contains("2.0 mL"), "{}", one.steps[3].detail);
        assert!(two.steps[3].detail.contains("4.0 mL"), "{}", two.steps[3].detail);
        assert!(one.steps[4].detail.contains("5.0 mL"), "{}", one.steps[4].detail);
        assert!(two.steps[4].detail.contains("10.0 mL"), "{}", two.steps[4].detail);
        assert!(one.steps[4].materials.iter().any(|m| m.label == "미생물" && m.amount.contains("5.0 mL")));
        assert!(two.steps[4].materials.iter().any(|m| m.amount.contains("10.0 mL")));
    }

    #[test]
    fn steps_list_the_machine_and_the_materials() {
        let o = dream(&d(1.0, 0.0, 0.0), &FULL, &ko());
        assert_eq!(o.steps[0].machines[0].icon, Some("game/chem-blender.png"));
        assert_eq!(o.steps[0].machines[1].icon, Some("game/chem-scan.png"));
        assert!(o.steps[0].materials.iter().any(|m| m.icon == Some("game/dream-cap.png") && m.amount.contains("보통")));
        assert_eq!(o.steps[1].machines[0].icon, Some("game/chem-heater.png"));
        assert!(o.steps[1].materials.iter().any(|m| m.label == "알코올" && m.amount.contains("110.0 mL")));
        assert!(o.steps[1].materials.iter().any(|m| m.label == "미니 알코올 병" && m.amount.contains("157.1")));
        assert_eq!(o.steps[2].machines[0].label, "가열판");
        assert!(o.steps[3].materials.iter().any(|m| m.amount.contains("2.0 mL")));
        assert!(o.steps[4].materials.iter().any(|m| m.label == "코튼 천"));
        assert_eq!(o.steps[5].machines[0].icon, Some("game/chem-evaporator.png"));
        assert_eq!(o.steps[6].machines[0].icon, Some("game/chem-finisher-ico.png"));
        assert!(o.steps[6].materials.iter().any(|m| m.amount.contains("11.0 mL")));
        let en = dream(&d(1.0, 0.0, 0.0), &FULL, &Tx::en());
        assert_eq!(en.steps[0].machines[0].label, "Blender");
        assert!(en.steps[1].materials.iter().any(|m| m.label == "Alcohol"));
        let nom = nomore(&nom(2.0, 0.0, 0.0), &FULL, &ko());
        assert!(nom.steps[0].materials.iter().any(|m| m.icon == Some("game/dream-cap.png")));
        assert_eq!(nom.steps[0].children[0].machines[0].icon, Some("game/chem-blender.png"));
        assert!(nom.steps[0].children[1].materials.iter().any(|m| m.amount.contains("220.0 mL")));
        assert_eq!(nom.steps.last().unwrap().machines[0].icon, Some("game/chem-finisher-ico.png"));
    }

    #[test]
    fn caffeine_matches_wiki() {
        let o = caffeine(&CafIn { count: 2.0, weight_g: 0.0, mush_measured: 0.0, fat_measured: 0.0, protein_measured: 0.0 }, &FULL, &ko());
        assert_eq!(CAF_MUSH, 44.8);
        assert_eq!(CAF_NATIVE, 8.0);
        assert_eq!(CAF_FAT, 8.0);
        assert_eq!(CAF_PROT, 8.0);
        assert!(o.results.iter().any(|l| l.label == "콩 하나" && l.value == "44.8 mL"));
        assert!(o.results.iter().any(|l| l.label == "콩 하나 카페인" && l.value == "8.0 mL"));
        assert_eq!(o.reagents[0].value, "89.6 mL");
        assert_eq!(o.units, 16);
        let one = caffeine(&CafIn { count: 1.0, weight_g: 0.0, mush_measured: 0.0, fat_measured: 0.0, protein_measured: 0.0 }, &Equip { blender: 0, ..FULL }, &ko());
        assert_eq!(one.reagents[0].value, "29.1 mL");
        let weighed = caffeine(&CafIn { count: 0.0, weight_g: 160.0, mush_measured: 0.0, fat_measured: 0.0, protein_measured: 0.0 }, &FULL, &ko());
        assert_eq!(weighed.reagents[0].value, o.reagents[0].value);
    }

    #[test]
    fn nomore_matches_wiki() {
        assert_eq!(nomore(&nom(1.0, 0.0, 0.0), &FULL, &ko()).units, 1);
        // 머시 20 mL의 50%가 추출물 10 mL → 노모어 6 mL → 주사기 1개
        assert_eq!(nomore(&nom(0.0, 20.0, 0.0), &FULL, &ko()).units, 1);
    }

    #[test]
    fn nomore_extract_is_parent_with_five_checks() {
        let o = nomore(&nom(2.0, 0.0, 0.0), &FULL, &ko());
        let g = &o.steps[0];
        assert_eq!(g.title, "드림 캡 추출물 만들기");
        assert_eq!(g.children.len(), 5);
        let titles: Vec<_> = g.children.iter().map(|c| c.title.as_str()).collect();
        assert_eq!(titles, vec!["갈기", "알코올", "가열", "단백질 맞추기", "거르기"]);
        assert!(g.children[2].temp == Some("40~49°C"));
        let blob = format!("{} {}", g.detail, g.children.iter().map(|c| c.detail.as_str()).collect::<Vec<_>>().join(" "));
        assert!(!blob.contains("1~5"));
        assert!(!blob.contains("포장"));
        assert!(!blob.contains("말리"));
        assert!(o.steps[0].children[0].detail.contains("2개"));
        assert!(o.steps[0].children[0].detail.contains("44.0 mL"));
        assert!(o.steps[0].children[1].detail.contains("220.0 mL"));
        assert!(o.steps[0].children[3].detail.contains("4.0 mL"));
        let typed = nomore(&nom(7.0, 154.0, 14.0), &FULL, &ko());
        let kids = &typed.steps[0].children;
        assert!(kids[0].detail.contains("7개"), "{}", kids[0].detail);
        assert!(kids[0].detail.contains("154.0 mL"), "{}", kids[0].detail);
        assert!(!kids[0].detail.contains("11.3"), "{}", kids[0].detail);
        assert!(!kids[0].detail.contains("308"), "{}", kids[0].detail);
        assert!(kids[1].detail.contains("770.0 mL"), "{}", kids[1].detail);
        assert!(kids[3].detail.contains("14.0 mL"), "{}", kids[3].detail);
        assert!(kids[4].detail.contains("77.0 mL"), "{}", kids[4].detail);
    }

    #[test]
    fn portion_alcohol_is_five_times_one_charge() {
        let o = dream(&DreamIn { portion: true, ..d(3.0, 0.0, 0.0) }, &FULL, &ko());
        assert_eq!(o.reagents[1].value, "125.0 mL");
        assert!(o.steps[1].detail.contains("178.6"), "{}", o.steps[1].detail);
        let small = dream(&DreamIn { portion: true, ..d(1.0, 0.0, 10.0) }, &FULL, &ko());
        assert_eq!(small.reagents[1].value, "50.0 mL");
    }

    #[test]
    fn mini_alcohol_pour_matches_bottle() {
        let o = dream(&d(1.0, 0.0, 0.0), &FULL, &ko());
        assert!(o.steps.iter().any(|s| s.detail.contains("157.1")), "{:?}", o.steps.iter().map(|s| &s.detail).collect::<Vec<_>>());
    }

    #[test]
    fn phanta_acid_follows_stabilizer_curve() {
        let one = phanta(&PhantaIn { bottles: 1.0, meth_measured: 0.0, sell_purity: 1.0 }, &FULL, &ko());
        assert_eq!(PH_ACID, 27.9);
        assert_eq!(one.reagents[1].value, "약 27.9 mL");
        assert!(one.warnings.iter().any(|w| w.contains("75%")));
        let two = phanta(&PhantaIn { bottles: 2.0, meth_measured: 0.0, sell_purity: 1.0 }, &FULL, &ko());
        assert_eq!(two.reagents[1].value, "약 59.2 mL");
        let partial = phanta(&PhantaIn { bottles: 1.0, meth_measured: 62.5, sell_purity: 0.61 }, &FULL, &ko());
        assert_eq!(partial.reagents[1].value, "약 12.3 mL");
    }

    #[test]
    fn nomore_lipobond_is_one_quarter() {
        let o = nomore(&nom(0.0, 24.0, 0.0), &FULL, &ko());
        assert!(o.reagents.iter().any(|l| l.label.contains("리포본드") && l.value == "3.0 mL"));
        assert!(o.steps.iter().any(|s| s.detail.contains("0.4 mL")));
    }

    #[test]
    fn nightmare_warns_when_lethal() {
        let o = nightmare(&NightIn { count: 1.0, mush_measured: 0.0, protein_measured: 0.0 }, &FULL, &ko());
        assert!(o.warnings.iter().any(|w| w.contains("6.25%")));
    }

    #[test]
    fn phanta_matches_wiki() {
        let o = phanta(&PhantaIn { bottles: 1.0, meth_measured: 0.0, sell_purity: 1.0 }, &FULL, &ko());
        assert_eq!(o.units, 25);
        let low = phanta(&PhantaIn { bottles: 1.0, meth_measured: 0.0, sell_purity: 0.61 }, &Equip { heating: 0, ..FULL }, &ko());
        assert_eq!(low.warnings.len(), 2); // 가열판 + 희석 안내
        assert_eq!(low.units, 0);
        assert!(low.results.iter().any(|l| l.label == "가열 시간" && l.value == "도달 불가"));
        let held = Equip { heating: 2, ..FULL };
        let fast = Equip { heating: 4, ..FULL };
        let slow_s = held.heat_seconds(45.0).unwrap();
        let fast_s = fast.heat_seconds(45.0).unwrap();
        assert!(fast_s < slow_s);
        assert_eq!(held.heat_rate(), 1.0);
        assert_eq!(fast.heat_rate(), 16.0);
        assert!(Equip { heating: 1, ..FULL }.heat_seconds(125.0).is_some());
        let cooked = dream(&d(1.0, 0.0, 0.0), &FULL, &ko());
        assert!(cooked.results.iter().any(|l| l.label == "가열 시간" && l.value.contains("×1")));
        assert!(cooked.warnings.iter().any(|w| w.contains("160")));
    }

    #[test]
    fn weight_estimate_matches_size_table() {
        let a = dream(&d(1.0, 32.5, 0.0), &FULL, &ko());
        let b = dream(&d(1.0, 0.0, 0.0), &FULL, &ko());
        assert_eq!(a.reagents[0].value, b.reagents[0].value);
        assert_eq!(a.reagents[0].value, "22.0 mL");
        let large = dream(&DreamIn { small: 0.0, normal: 0.0, large: 1.0, ..d(0.0, 0.0, 0.0) }, &FULL, &ko());
        assert_eq!(large.reagents[0].value, "48.8 mL");
    }

    #[test]
    fn mixed_sizes_add_and_measured_extract_overrides_yield() {
        let mix = dream(&DreamIn { small: 1.0, normal: 1.0, large: 1.0, ..d(0.0, 0.0, 0.0) }, &FULL, &ko());
        assert_eq!(mix.reagents[0].value, "85.2 mL");
        assert_eq!(mix.reagents[2].value, "7.9 mL");
        assert_eq!(mix.units, 21);
        assert!(mix.steps[0].detail.contains("작음 1개"), "{}", mix.steps[0].detail);
        assert!(mix.steps[0].detail.contains("큼 1개"), "{}", mix.steps[0].detail);
        let dna = dream(&DreamIn { extract_measured: 15.0, ..d(1.0, 0.0, 0.0) }, &FULL, &ko());
        assert_eq!(dna.units, 7);
        assert_eq!(dna.reagents[1].value, "110.0 mL");
        assert!(dna.warnings.iter().any(|w| w.contains("DNA")));
    }

    #[test]
    fn calibration_warns_on_mismatch() {
        // 4 × 14.3 = 57.2 → 79 는 +38%
        let o = dream(&d(4.0, 0.0, 79.0), &Equip { blender: 0, ..FULL }, &ko());
        assert!(o.warnings.iter().any(|w| w.contains("+38%")));
    }

    #[test]
    fn purity_override_capped() {
        let e = Equip { finisher: 2, purity_override: 0.995, ..FULL };
        assert!(approx(e.purity(), 0.97, 1e-9));
    }

    /// 언어 통일: 영어 모드 출력에 한글이 섞이지 않고, 한국어 모드에 게임 원문 용어가 남지 않는지
    #[test]
    fn language_is_consistent() {
        let en = Tx::en();
        let k = ko();
        let e = Equip { blender: 0, finisher: 2, heating: 0, purity_override: 0.0 };
        let outs_en = [
            dream(&d(4.0, 0.0, 79.0), &e, &en),
            nightmare(&NightIn { count: 2.0, mush_measured: 0.0, protein_measured: 0.0 }, &e, &en),
            caffeine(&CafIn { count: 2.0, weight_g: 0.0, mush_measured: 0.0, fat_measured: 0.0, protein_measured: 0.0 }, &e, &en),
            nomore(&nom(2.0, 0.0, 0.0), &e, &en),
            phanta(&PhantaIn { bottles: 1.0, meth_measured: 0.0, sell_purity: 0.9 }, &e, &en),
        ];
        let outs_ko = [
            dream(&d(4.0, 0.0, 79.0), &e, &k),
            nightmare(&NightIn { count: 2.0, mush_measured: 0.0, protein_measured: 0.0 }, &e, &k),
            caffeine(&CafIn { count: 2.0, weight_g: 0.0, mush_measured: 0.0, fat_measured: 0.0, protein_measured: 0.0 }, &e, &k),
            nomore(&nom(2.0, 0.0, 0.0), &e, &k),
            phanta(&PhantaIn { bottles: 1.0, meth_measured: 0.0, sell_purity: 0.9 }, &e, &k),
        ];
        fn push_steps(v: &mut Vec<String>, steps: &[Step]) {
            for s in steps {
                v.push(s.title.clone());
                v.push(s.detail.clone());
                for u in s.machines.iter().chain(s.materials.iter()) {
                    v.push(u.label.clone());
                    v.push(u.amount.clone());
                }
                push_steps(v, &s.children);
            }
        }
        let all = |o: &Output| {
            let mut v: Vec<String> = Vec::new();
            for l in o.reagents.iter().chain(o.results.iter()) { v.push(l.label.clone()); v.push(l.value.clone()); }
            push_steps(&mut v, &o.steps);
            v.extend(o.warnings.iter().cloned());
            v
        };
        let hangul = |s: &str| s.chars().any(|c| ('\u{AC00}'..='\u{D7A3}').contains(&c));
        for o in &outs_en {
            for s in all(o) {
                assert!(!hangul(&s), "Korean text in EN mode: {s}");
            }
        }
        // 한국어 모드: 용어 원문(긴 이름)이 그대로 남지 않아야 함. 'Oxymore'는 의도적 원문.
        let originals = ["Dream Cap", "Blender", "Heating Plate", "Evaporator", "Chem Finisher", "Alcohol", "Protein", "Reducing Agent", "Lipobond", "Kotton", "Water Filter", "Extract", "Mush"];
        for o in &outs_ko {
            for s in all(o) {
                for w in originals {
                    assert!(!s.contains(w), "English term '{w}' in KO mode: {s}");
                }
            }
        }
    }

    fn plain(crop: GrowCrop) -> GrowIn {
        GrowIn {
            crop,
            perf: 0,
            eff: 0,
            qual: 0,
            machines: 1,
            health: 100,
            neutralizer: 0,
            nightmare: 0,
            loom: 0,
            nutri_mod: 0,
            filler_prod: 0,
            filters: 0,
            cr_per_kj: 1.5,
        }
    }

    #[test]
    fn parse_signed_numbers() {
        assert_eq!(parse_signed("-3"), Some(-3.0));
        assert_eq!(parse_signed("-12."), Some(-12.0));
        assert_eq!(parse_signed("-.5"), Some(-0.5));
        assert_eq!(parse_signed("-12,5"), Some(-12.5));
        assert_eq!(parse_signed(""), Some(0.0));
        assert_eq!(parse_signed("-"), Some(0.0));
        assert_eq!(parse_signed("4"), Some(4.0));
        assert_eq!(parse_signed("--3"), None);
        assert_eq!(parse_num("-3"), None);
    }

    #[test]
    fn hydro_defaults_match_the_stock_table() {
        let d = grow(&plain(GrowCrop::Dream));
        assert_eq!((d.speed, d.nights, d.count, d.large), (8, 4, 8, 8));
        assert!(approx(d.revenue, 248.0, 1e-6));
        assert!(approx(d.seed_cost, 24.0, 1e-6));
        assert!(approx(d.seed_back, 30.0, 1e-6));
        assert!(approx(d.power_cost, 48.0, 1e-6));
        assert!(approx(d.profit, 206.0, 1e-6));
        assert!(approx(d.per_night, 51.5, 1e-6));

        let c = grow(&plain(GrowCrop::Coffee));
        assert_eq!((c.nights, c.count), (3, 8));
        assert!(approx(c.profit, 160.0, 1e-6));

        let k = grow(&plain(GrowCrop::Kotton));
        assert_eq!((k.nights, k.count, k.large), (6, 13, 13));
        assert!(approx(k.profit, 728.0, 1e-6));

        let b = grow(&plain(GrowCrop::Bloom));
        assert_eq!((b.nights, b.nights_next, b.count), (3, 2, 6));
        assert!(approx(b.profit, 60.0, 1e-6));
        assert!(approx(b.first_profit, 8.0, 1e-6));
        assert!(approx(b.per_night, 30.0, 1e-6));

        let n = grow(&plain(GrowCrop::Nutri));
        assert_eq!((n.nights, n.count, n.huge), (2, 7, 7));
        assert!(approx(n.profit, 200.0, 1e-6));

        let f = grow(&plain(GrowCrop::Filler));
        assert_eq!((f.nights, f.count, f.small, f.normal, f.ml_night), (1, 5, 1, 4, 451));
        assert!(approx(f.profit, 43.5, 1e-6));

        let r = grow(&plain(GrowCrop::Reed));
        assert_eq!((r.nights, r.count, r.ml_night), (3, 0, 20));
        assert!(approx(r.profit, -26.0, 1e-6));
    }

    #[test]
    fn hydro_stats_follow_the_machine_formulas() {
        let mut g = plain(GrowCrop::Dream);
        g.perf = 16;
        assert_eq!(grow(&g).speed, 8);
        g.perf = 25;
        assert_eq!(grow(&g).speed, 9);
        g.perf = 50;
        assert_eq!((grow(&g).speed, grow(&g).nights), (10, 3));
        g.perf = 100;
        assert_eq!((grow(&g).speed, grow(&g).nights), (12, 3));
        g.perf = 200;
        assert_eq!(grow(&plain_perf(GrowCrop::Nutri, 200)).speed, 16);
        assert_eq!(grow(&plain_perf(GrowCrop::Nutri, 200)).nights, 1);
        g.perf = -175;
        assert_eq!(grow(&g).speed, 1);
        g.perf = -176;
        let stalled = grow(&g);
        assert!(stalled.stalled);
        assert_eq!(stalled.speed, 0);
        assert_eq!(stalled.profit, 0.0);

        g = plain(GrowCrop::Dream);
        g.eff = 16;
        assert_eq!(grow(&g).kj_night, 7);
        g.eff = 100;
        assert_eq!(grow(&g).kj_night, 1);
        g.eff = -100;
        assert_eq!(grow(&g).kj_night, 16);

        g = plain(GrowCrop::Coffee);
        g.perf = 75;
        assert_eq!((grow(&g).speed, grow(&g).nights), (11, 2));

        g = plain(GrowCrop::Bloom);
        g.perf = 100;
        let b = grow(&g);
        assert_eq!((b.speed, b.nights, b.nights_next), (12, 2, 1));
        assert!(approx(b.profit, 72.0, 1e-6));
        assert!(approx(b.first_profit, 20.0, 1e-6));

        g = plain(GrowCrop::Dream);
        g.qual = 8;
        assert_eq!(grow(&g).count, 8);
        g.qual = 100;
        let q = grow(&g);
        assert_eq!((q.adj_quality, q.count, q.large), (50, 12, 12));
        assert!(approx(q.profit, 330.0, 1e-6));
        g.qual = -20;
        assert_eq!(grow(&g).count, 7);

        g = plain(GrowCrop::Nutri);
        g.qual = 50;
        let n = grow(&g);
        assert_eq!((n.count, n.huge), (9, 9));
        assert!(approx(n.profit, 264.0, 1e-6));
        g.health = 97;
        g.qual = 50;
        let half = grow(&g);
        assert_eq!((half.count, half.huge, half.large), (9, 4, 5));
        g.qual = 51;
        assert_eq!(grow(&g).huge, 9);
    }

    fn plain_perf(crop: GrowCrop, perf: i64) -> GrowIn {
        let mut g = plain(crop);
        g.perf = perf;
        g
    }

    #[test]
    fn hydro_health_modules_and_machines() {
        let mut g = plain(GrowCrop::Dream);
        g.health = 50;
        let d = grow(&g);
        assert_eq!((d.count, d.small, d.normal), (6, 3, 3));
        assert!(approx(d.profit, 78.0, 1e-6));
        g.health = 100;
        g.neutralizer = 1;
        let meal = grow(&g);
        assert_eq!((meal.kind, meal.count, meal.large), (GrowKind::Meal, 10, 10));
        assert_eq!((meal.nights, meal.kj_night), (4, 7));
        assert!(approx(meal.profit, 234.0, 1e-6));
        g.neutralizer = 0;
        g.nightmare = 1;
        let night = grow(&g);
        assert_eq!((night.kind, night.count), (GrowKind::Nightmare, 8));
        assert_eq!((night.nights, night.kj_night), (5, 12));
        assert!(approx(night.revenue, 208.0, 1e-6));
        assert!(approx(night.profit, 124.0, 1e-6));
        g.neutralizer = 1;
        let both = grow(&g);
        assert_eq!(both.kind, GrowKind::Meal);
        assert_eq!((both.nights, both.kj_night), (4, 10));
        assert!(approx(both.profit, 216.0, 1e-6));

        g = plain(GrowCrop::Kotton);
        g.health = 15;
        assert_eq!(grow(&g).count, 6);
        g.health = 70;
        assert_eq!((grow(&g).count, grow(&g).normal), (12, 12));
        g.health = 80;
        let k = grow(&g);
        assert_eq!((k.count, k.large, k.normal), (13, 2, 11));
        assert!(approx(k.seed_back, 30.0, 1e-6));
        assert!(approx(k.profit, 564.0, 1e-6));
        g.health = 100;
        g.loom = 1;
        let cloth = grow(&g);
        assert_eq!((cloth.kind, cloth.count), (GrowKind::Fabric, 13));
        assert_eq!((cloth.nights, cloth.kj_night), (8, 16));
        assert!(approx(cloth.profit, 673.0, 1e-6));

        g = plain(GrowCrop::Coffee);
        g.health = 50;
        assert_eq!(grow(&g).count, 6);
        assert!(approx(grow(&g).profit, 104.0, 1e-6));

        g = plain(GrowCrop::Filler);
        g.filler_prod = 1;
        let f = grow(&g);
        assert_eq!((f.count, f.small, f.normal), (9, 1, 8));
        assert_eq!(f.seed_each, 0.0);
        assert_eq!((f.nights, f.kj_night), (1, 10));
        assert!(approx(f.profit, 71.0, 1e-6));
        g.filler_prod = 0;
        g.qual = -160;
        assert_eq!((grow(&g).count, grow(&g).small, grow(&g).normal), (2, 1, 1));

        g = plain(GrowCrop::Reed);
        g.filters = 2;
        let r = grow(&g);
        assert_eq!(r.count, 2);
        assert!(approx(r.revenue, 40.0, 1e-6));
        assert_eq!((r.nights, r.kj_night), (3, 10));
        assert!(approx(r.profit, 5.0, 1e-6));

        g = plain(GrowCrop::Dream);
        g.machines = 2;
        assert!(approx(grow(&g).profit, 412.0, 1e-6));
        g.machines = 0;
        assert_eq!(grow(&g).profit, 0.0);
        assert_eq!(grow(&g).count, 8);
        g.machines = 1;
        g.cr_per_kj = 0.0;
        assert!(approx(grow(&g).profit, 254.0, 1e-6));
    }

    fn batch(yeast: BrewYeast) -> BrewIn {
        BrewIn {
            small: 0,
            normal: 2,
            plain: 0,
            moldy: 0,
            yeast,
            water: BrewWater::Pure,
            bottles: 1,
            age_nights: 0,
            racks: 0,
            age_qual: 0,
            age_perf: 0,
            age_eff: 0,
            cr_per_kj: 1.5,
            synthetic_cr: 0.0,
        }
    }

    #[test]
    fn brew_score_grade_and_profit() {
        let yeast = brew(&batch(BrewYeast::Normal));
        assert!(yeast.started);
        assert_eq!((yeast.score, yeast.grade, yeast.nights), (5, 4, 2));
        assert!(approx(yeast.revenue, 150.0, 1e-6));
        assert!(approx(yeast.berry_cost, 28.0, 1e-6));
        assert!(approx(yeast.yeast_cost, 10.0, 1e-6));
        assert!(approx(yeast.profit, 112.0, 1e-6));
        assert!(approx(yeast.per_night, 56.0, 1e-6));

        let none = brew(&batch(BrewYeast::None));
        assert_eq!((none.score, none.grade, none.nights), (4, 3, 4));
        assert!(approx(none.profit, 97.0, 1e-6));

        let super_y = brew(&batch(BrewYeast::Super));
        assert_eq!(super_y.nights, 1);
        assert!(approx(super_y.profit, 102.0, 1e-6));

        let reactor = brew(&batch(BrewYeast::Reactor));
        assert_eq!(reactor.nights, 2);
        assert_eq!(reactor.yeast_cost, 0.0);
        assert!(approx(reactor.profit, 122.0, 1e-6));

        let mut small = batch(BrewYeast::Normal);
        small.normal = 0;
        small.small = 2;
        let master = brew(&small);
        assert_eq!((master.score, master.grade), (7, 5));
        assert!(approx(master.revenue, 175.0, 1e-6));
        assert!(approx(master.profit, 137.0, 1e-6));

        let mut one = batch(BrewYeast::None);
        one.normal = 1;
        one.water = BrewWater::Base;
        let bucket = brew(&one);
        assert_eq!((bucket.score, bucket.grade, bucket.nights), (1, 1, 4));
        assert!(approx(bucket.revenue, 85.0, 1e-6));
        assert!(approx(bucket.profit, 71.0, 1e-6));

        let mut ghost = batch(BrewYeast::Normal);
        ghost.water = BrewWater::Ghost;
        assert_eq!(brew(&ghost).score, 3);
        assert!(approx(brew(&ghost).profit, 87.0, 1e-6));

        let mut bad = batch(BrewYeast::None);
        bad.normal = 0;
        bad.moldy = 4;
        bad.water = BrewWater::Gutter;
        let dead = brew(&bad);
        assert_eq!(dead.grade, 0);
        assert_eq!(dead.revenue, 0.0);
        assert!(approx(dead.profit, -56.0, 1e-6));

        let mut empty = batch(BrewYeast::Normal);
        empty.normal = 0;
        assert!(!brew(&empty).started);
        assert_eq!(brew(&empty).profit, 0.0);
    }

    #[test]
    fn brew_aging_agewell_and_gloom() {
        let mut g = batch(BrewYeast::Normal);
        g.age_nights = 2;
        let shelf = brew(&g);
        assert_eq!(shelf.age_steps, 2);
        assert!(approx(shelf.revenue, 159.0, 1e-6));
        assert!(approx(shelf.profit, 121.0, 1e-6));

        g.age_nights = 1;
        g.racks = 1;
        let rack = brew(&g);
        assert_eq!((rack.age_steps, rack.kj_night), (2, 24));
        assert!(approx(rack.revenue, 159.0, 1e-6));
        assert!(approx(rack.power_cost, 36.0, 1e-6));
        assert!(approx(rack.profit, 85.0, 1e-6));

        g.age_qual = 125;
        let fast = brew(&g);
        assert_eq!(fast.age_steps, 3);
        assert!(approx(fast.revenue, 163.5, 1e-6));

        g.age_qual = 0;
        g.age_eff = 100;
        let saved = brew(&g);
        assert_eq!(saved.kj_night, 12);
        assert!(approx(saved.power_cost, 18.0, 1e-6));
        assert!(approx(saved.profit, 103.0, 1e-6));

        g.age_eff = 0;
        g.bottles = 2;
        g.age_nights = 0;
        g.racks = 0;
        assert!(approx(brew(&g).profit, 224.0, 1e-6));

        let mut fake = batch(BrewYeast::Synthetic);
        fake.normal = 0;
        fake.age_nights = 5;
        fake.racks = 1;
        let gloom = brew(&fake);
        assert!(gloom.gloom && gloom.started);
        assert_eq!((gloom.nights, gloom.age_steps), (2, 0));
        assert!(approx(gloom.revenue, 44.0, 1e-6));
        assert_eq!(gloom.power_cost, 0.0);
        assert!(approx(gloom.profit, 44.0, 1e-6));
        assert!(approx(gloom.per_night, 22.0, 1e-6));

        fake.normal = 2;
        fake.synthetic_cr = 8.0;
        let with_berries = brew(&fake);
        assert!(approx(with_berries.profit, 44.0 - 28.0 - 8.0, 1e-6));
    }
}
