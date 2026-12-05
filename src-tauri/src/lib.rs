//! 叠池 (diechi) — Muse 多账号池管理。
//!
//! 聊天不走网关、不走 API key、不走分钥匙：
//! 点一个账号就打开 muse.ai 的会话（App 内 WebView，每号独立容器）。
//! 分钥匙、网关那套只留在服务端给 Telegram 机器人用，不进 App。
//! Cookie 一键导入由前端调用户配置的导入接口完成，不经过这里。

use tauri::{Manager, WebviewWindowBuilder};

/// 打开一个账号的 muse.ai 会话窗口（每号一个独立窗口/容器）。
/// 已打开就聚焦，不重复建窗口。
#[tauri::command]
async fn open_account(app: tauri::AppHandle, account_id: String) -> Result<(), String> {
    // 窗口 label 只允许字母数字/_/-，其余字符替换掉；标题仍用原始账号名。
    let safe: String = account_id
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect();
    let label = format!("chat-{}", safe);
    if let Some(w) = app.get_webview_window(&label) {
        w.set_focus().map_err(|e| e.to_string())?;
        return Ok(());
    }
    let url: url::Url = "https://muse.ai"
        .parse()
        .map_err(|e| format!("bad url: {}", e))?;
    WebviewWindowBuilder::new(&app, &label, tauri::WebviewUrl::External(url))
        .title(format!("muse-{}", account_id))
        .inner_size(390.0, 844.0)
        .build()
        .map_err(|e| e.to_string())?;
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![open_account])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
