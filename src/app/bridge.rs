use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace=academy)]
    pub fn t(key: &str) -> String;
    #[wasm_bindgen(js_namespace=academy)]
    pub fn locale() -> String;
    #[wasm_bindgen(js_namespace=academy)]
    pub fn signed() -> bool;
    #[wasm_bindgen(js_namespace=academy)]
    pub fn read() -> Option<String>;
    #[wasm_bindgen(js_namespace=academy)]
    pub fn save(raw: &str) -> bool;
    #[wasm_bindgen(js_namespace=academy,catch)]
    pub async fn language(code: &str) -> Result<JsValue, JsValue>;
    #[wasm_bindgen(js_namespace=academy,catch)]
    pub async fn login(name: &str, phone: &str, create: bool) -> Result<JsValue, JsValue>;
    #[wasm_bindgen(js_namespace=academy)]
    pub fn logout();
    #[wasm_bindgen(js_namespace=academy,catch)]
    pub async fn consult(raw: &str) -> Result<JsValue, JsValue>;
    #[wasm_bindgen(js_namespace=academy)]
    pub fn recommendations(raw: &str) -> String;
    #[wasm_bindgen(js_namespace=academy,catch,js_name=findVideos)]
    pub async fn find_videos(raw: &str) -> Result<JsValue, JsValue>;
    #[wasm_bindgen(js_namespace=academy)]
    pub fn connected() -> bool;
}

pub const LANGS: [(&str, &str, &str); 12] = [
    ("en", "English", "English"),
    ("hi", "हिन्दी", "Hindi"),
    ("te", "తెలుగు", "Telugu"),
    ("ta", "தமிழ்", "Tamil"),
    ("bn", "বাংলা", "Bengali"),
    ("mr", "मराठी", "Marathi"),
    ("kn", "ಕನ್ನಡ", "Kannada"),
    ("gu", "ગુજરાતી", "Gujarati"),
    ("ml", "മലയാളം", "Malayalam"),
    ("pa", "ਪੰਜਾਬੀ", "Punjabi"),
    ("or", "ଓଡ଼ିଆ", "Odia"),
    ("as", "অসমীয়া", "Assamese"),
];

pub fn lang_name() -> &'static str {
    let current = locale();
    LANGS
        .iter()
        .find(|l| l.0 == current)
        .map_or("English", |l| l.1)
}

pub fn minutes(n: u8) -> String {
    format!("{}{} {}", n, if n == 20 { "+" } else { "" }, t("min"))
}
pub fn link_to(route: &str) {
    let _ = web_sys::window().unwrap().location().set_hash(route);
}
