use serde::Serialize;

const FIREFOX_STORE_URL: &str = "https://addons.mozilla.org/firefox/addon/libreget/";
const EDGE_STORE_URL: &str =
    "https://microsoftedge.microsoft.com/addons/detail/idgicdkhanahmhplpeamffngojdjjgdm";
const CHROME_RELEASE_URL: &str = "https://github.com/OpenSelena/libreget-extension/releases/latest";

#[derive(Debug, Clone, Serialize)]
pub struct BrowserExtensionStatus {
    pub browser: String,
    pub supported: bool,
    pub store_url: Option<String>,
    pub action_kind: String,
}

#[tauri::command]
pub async fn browser_extension_status() -> Result<Vec<BrowserExtensionStatus>, String> {
    Ok(vec![
        BrowserExtensionStatus {
            browser: "firefox".into(),
            supported: true,
            store_url: Some(FIREFOX_STORE_URL.into()),
            action_kind: "store".into(),
        },
        BrowserExtensionStatus {
            browser: "edge".into(),
            supported: true,
            store_url: Some(EDGE_STORE_URL.into()),
            action_kind: "store".into(),
        },
        BrowserExtensionStatus {
            browser: "chrome".into(),
            supported: true,
            store_url: Some(CHROME_RELEASE_URL.into()),
            action_kind: "download".into(),
        },
        BrowserExtensionStatus {
            browser: "safari".into(),
            supported: false,
            store_url: None,
            action_kind: "unavailable".into(),
        },
    ])
}
