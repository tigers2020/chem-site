//! Google AdSense.
//!
//! `CLIENT` is the AdSense publisher id. Leave `SLOT` empty for Auto ads,
//! or set it to a manual unit's numeric id. `ads.txt` must contain
//! `google.com, pub-…, DIRECT, f08c47fec0942fa0` (the id without `ca-`).
//!
//! Client only: Auto ads. Client and slot: one responsive unit as well.

/// `ca-pub-` plus the publisher number. Empty hides every ad.
pub const CLIENT: &str = "ca-pub-8656519147515821";
/// Manual unit id. Empty keeps Auto ads only.
pub const SLOT: &str = "";

pub fn enabled() -> bool {
    let rest = CLIENT.strip_prefix("ca-pub-").unwrap_or("");
    !rest.is_empty() && rest.chars().all(|c| c.is_ascii_digit())
}

pub fn install() {
    #[cfg(target_arch = "wasm32")]
    install_script();
}

#[cfg(target_arch = "wasm32")]
fn install_script() {
    if !enabled() {
        return;
    }
    let Some(doc) = web_sys::window().and_then(|w| w.document()) else {
        return;
    };
    if doc
        .query_selector("script[data-ps-ads], script[src*=\"adsbygoogle.js\"]")
        .ok()
        .flatten()
        .is_some()
    {
        return;
    }
    let Ok(script) = doc.create_element("script") else {
        return;
    };
    let _ = script.set_attribute("async", "");
    let _ = script.set_attribute("data-ps-ads", "1");
    let _ = script.set_attribute("crossorigin", "anonymous");
    let _ = script.set_attribute(
        "src",
        &format!("https://pagead2.googlesyndication.com/pagead/js/adsbygoogle.js?client={CLIENT}"),
    );
    if let Some(head) = doc.head() {
        let _ = head.append_child(&script);
    }
}

/// Ask Auto ads / the manual unit to fill. Safe to call once after mount.
pub fn push_unit() {
    #[cfg(target_arch = "wasm32")]
    {
        if !enabled() || SLOT.is_empty() {
            return;
        }
        let Some(window) = web_sys::window() else {
            return;
        };
        let key = leptos::wasm_bindgen::JsValue::from_str("adsbygoogle");
        let existing = js_sys::Reflect::get(&window, &key).unwrap_or(leptos::wasm_bindgen::JsValue::UNDEFINED);
        let list = if existing.is_undefined() || existing.is_null() {
            let fresh = js_sys::Array::new();
            let _ = js_sys::Reflect::set(&window, &key, &fresh);
            fresh
        } else {
            js_sys::Array::from(&existing)
        };
        list.push(&js_sys::Object::new());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ads_txt_stays_in_sync_with_the_client() {
        let txt = include_str!("../ads.txt");
        let sellers: Vec<_> = txt
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty() && !l.starts_with('#'))
            .collect();
        if enabled() {
            let pub_id = CLIENT.trim_start_matches("ca-");
            assert!(
                sellers.iter().any(|l| *l == format!("google.com, {pub_id}, DIRECT, f08c47fec0942fa0")),
                "ads.txt needs the publisher line for {CLIENT}"
            );
        } else {
            assert!(sellers.is_empty(), "ads.txt has a seller line but CLIENT is unset");
        }
    }
}
