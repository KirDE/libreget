#![allow(unused_imports)]

pub mod catalog;
pub mod commands;
pub mod platforms;
pub mod settings_helper;
pub mod state;

pub mod models {
    pub use libreget_core::models::*;
}

use libreget_plugin_sdk::{LibregetPlugin, PluginHost};
use state::CoursesState;
use std::sync::Arc;

#[inline]
fn wrap_state<'a>(state: &'a CoursesState) -> tauri::State<'a, CoursesState> {
    unsafe { std::mem::transmute(state) }
}

fn extract_payload(args: &serde_json::Value) -> Result<String, String> {
    if let Some(v) = args
        .get("course_json")
        .or(args.get("courseJson"))
        .or(args.get("product_json"))
        .or(args.get("productJson"))
        .or(args.get("course"))
        .or(args.get("product"))
    {
        if let Some(s) = v.as_str() {
            Ok(s.to_string())
        } else {
            serde_json::to_string(v).map_err(|e| e.to_string())
        }
    } else {
        Err("missing 'course_json'".to_string())
    }
}

fn extract_output_dir(args: &serde_json::Value) -> String {
    args.get("output_dir")
        .or(args.get("outputDir"))
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string()
}

pub struct CoursesPlugin {
    host: Option<Arc<dyn PluginHost>>,
    state: Arc<CoursesState>,
    pub app: Option<tauri::AppHandle>,
}

impl CoursesPlugin {
    pub fn new() -> Self {
        Self {
            host: None,
            state: Arc::new(CoursesState::default()),
            app: None,
        }
    }

    pub fn with_app(mut self, app: tauri::AppHandle) -> Self {
        self.app = Some(app);
        self
    }

    pub fn supported_commands(&self) -> Vec<String> {
        self.commands()
    }
}

pub fn manifest() -> libreget_plugin_sdk::PluginManifest {
    serde_json::from_str(include_str!("../plugin.json")).expect("valid courses manifest")
}

impl LibregetPlugin for CoursesPlugin {
    fn id(&self) -> &str {
        "courses"
    }

    fn name(&self) -> &str {
        "Course Downloader"
    }

    fn version(&self) -> &str {
        env!("CARGO_PKG_VERSION")
    }

    fn initialize(&mut self, host: Arc<dyn PluginHost>) -> anyhow::Result<()> {
        self.host = Some(host);
        Ok(())
    }

    fn handle_command(
        &self,
        command: String,
        args: serde_json::Value,
    ) -> std::pin::Pin<
        Box<dyn std::future::Future<Output = Result<serde_json::Value, String>> + Send + 'static>,
    > {
        let _host = self.host.clone();
        let state = self.state.clone();
        let app = self.app.clone();
        Box::pin(async move {
            macro_rules! dispatch_download {
                ($cmd_fn:expr) => {{
                    let course_json = extract_payload(&args)?;
                    let output_dir = extract_output_dir(&args);
                    let app_handle = app.ok_or_else(|| {
                        "Tauri AppHandle not available on CoursesPlugin".to_string()
                    })?;
                    let res =
                        $cmd_fn(app_handle, wrap_state(&state), course_json, output_dir).await?;
                    serde_json::to_value(res).map_err(|e| e.to_string())
                }};
            }

            match command.as_str() {
                "get_platforms" => {
                    let res = catalog::all_platforms();
                    serde_json::to_value(res).map_err(|e| e.to_string())
                }
                "get_platform_config" => {
                    let platform_id: String = serde_json::from_value(
                        args.get("platform")
                            .cloned()
                            .ok_or_else(|| "missing 'platform'".to_string())?,
                    )
                    .map_err(|e| e.to_string())?;
                    let cfg = catalog::get_platform_config(&platform_id)
                        .ok_or_else(|| format!("Platform '{}' not found", platform_id))?;
                    serde_json::to_value(cfg).map_err(|e| e.to_string())
                }
                "hotmart_check_session" => {
                    let res = commands::auth::hotmart_check_session(wrap_state(&state)).await?;
                    serde_json::to_value(res).map_err(|e| e.to_string())
                }
                "hotmart_logout" => {
                    commands::auth::hotmart_logout(wrap_state(&state)).await?;
                    Ok(serde_json::Value::Null)
                }
                "hotmart_list_courses" => {
                    let res = commands::courses::hotmart_list_courses(wrap_state(&state)).await?;
                    serde_json::to_value(res).map_err(|e| e.to_string())
                }
                "hotmart_refresh_courses" => {
                    let res =
                        commands::courses::hotmart_refresh_courses(wrap_state(&state)).await?;
                    serde_json::to_value(res).map_err(|e| e.to_string())
                }
                "hotmart_get_modules" => {
                    let course_id: u64 = serde_json::from_value(
                        args.get("course_id")
                            .or(args.get("courseId"))
                            .cloned()
                            .ok_or_else(|| "missing 'course_id'".to_string())?,
                    )
                    .map_err(|e| e.to_string())?;
                    let slug: String = serde_json::from_value(
                        args.get("slug")
                            .cloned()
                            .unwrap_or_else(|| serde_json::Value::String(String::new())),
                    )
                    .unwrap_or_default();
                    let res =
                        commands::courses::hotmart_get_modules(wrap_state(&state), course_id, slug)
                            .await?;
                    serde_json::to_value(res).map_err(|e| e.to_string())
                }
                "cancel_course_download" => {
                    let course_id: u64 = serde_json::from_value(
                        args.get("course_id")
                            .or(args.get("courseId"))
                            .cloned()
                            .ok_or_else(|| "missing 'course_id'".to_string())?,
                    )
                    .map_err(|e| e.to_string())?;
                    let res =
                        commands::downloads::cancel_course_download(wrap_state(&state), course_id)
                            .await?;
                    serde_json::to_value(res).map_err(|e| e.to_string())
                }
                "get_active_downloads" => {
                    let res = commands::downloads::get_active_downloads(wrap_state(&state)).await?;
                    serde_json::to_value(res).map_err(|e| e.to_string())
                }
                "udemy_check_session" => {
                    let res = commands::udemy_auth::udemy_check_session(wrap_state(&state)).await?;
                    serde_json::to_value(res).map_err(|e| e.to_string())
                }
                "udemy_logout" => {
                    commands::udemy_auth::udemy_logout(wrap_state(&state)).await?;
                    Ok(serde_json::Value::Null)
                }
                "udemy_get_portal" => {
                    let res = commands::udemy_auth::udemy_get_portal(wrap_state(&state)).await?;
                    serde_json::to_value(res).map_err(|e| e.to_string())
                }
                "cancel_udemy_course_download" => {
                    let course_id: u64 = serde_json::from_value(
                        args.get("course_id")
                            .or(args.get("courseId"))
                            .cloned()
                            .ok_or_else(|| "missing 'course_id'".to_string())?,
                    )
                    .map_err(|e| e.to_string())?;
                    commands::udemy_downloads::cancel_udemy_course_download(
                        wrap_state(&state),
                        course_id,
                    )
                    .await?;
                    Ok(serde_json::Value::Null)
                }
                "udemy_login_cookies" => {
                    let cookie_json: String = if let Some(v) = args
                        .get("cookie_json")
                        .or(args.get("cookieJson"))
                        .or(args.get("cookies"))
                    {
                        if let Some(s) = v.as_str() {
                            s.to_string()
                        } else {
                            v.to_string()
                        }
                    } else {
                        return Err("missing 'cookie_json'".to_string());
                    };
                    let res =
                        commands::udemy_auth::udemy_login_cookies(wrap_state(&state), cookie_json)
                            .await?;
                    serde_json::to_value(res).map_err(|e| e.to_string())
                }
                "skool_login" => {
                    let email: String = serde_json::from_value(
                        args.get("email").cloned().ok_or("missing 'email'")?,
                    )
                    .map_err(|e| e.to_string())?;
                    let password: String = serde_json::from_value(
                        args.get("password").cloned().ok_or("missing 'password'")?,
                    )
                    .map_err(|e| e.to_string())?;
                    let res =
                        commands::skool::skool_login(wrap_state(&state), email, password).await?;
                    serde_json::to_value(res).map_err(|e| e.to_string())
                }
                "skool_login_token" => {
                    let token: String = serde_json::from_value(
                        args.get("token").cloned().ok_or("missing 'token'")?,
                    )
                    .map_err(|e| e.to_string())?;
                    let res = commands::skool::skool_login_token(wrap_state(&state), token).await?;
                    serde_json::to_value(res).map_err(|e| e.to_string())
                }
                "kiwify_login" => {
                    let email: String = serde_json::from_value(
                        args.get("email").cloned().ok_or("missing 'email'")?,
                    )
                    .map_err(|e| e.to_string())?;
                    let password: String = serde_json::from_value(
                        args.get("password").cloned().ok_or("missing 'password'")?,
                    )
                    .map_err(|e| e.to_string())?;
                    let res =
                        commands::kiwify::kiwify_login(wrap_state(&state), email, password).await?;
                    serde_json::to_value(res).map_err(|e| e.to_string())
                }
                "kiwify_login_token" => {
                    let token: String = serde_json::from_value(
                        args.get("token").cloned().ok_or("missing 'token'")?,
                    )
                    .map_err(|e| e.to_string())?;
                    let res =
                        commands::kiwify::kiwify_login_token(wrap_state(&state), token).await?;
                    serde_json::to_value(res).map_err(|e| e.to_string())
                }
                "kiwify_check_session" => {
                    let res = commands::kiwify::kiwify_check_session(wrap_state(&state)).await?;
                    serde_json::to_value(res).map_err(|e| e.to_string())
                }
                "kiwify_logout" => {
                    commands::kiwify::kiwify_logout(wrap_state(&state)).await?;
                    Ok(serde_json::Value::Null)
                }
                "kiwify_list_courses" => {
                    let res = commands::kiwify::kiwify_list_courses(wrap_state(&state)).await?;
                    serde_json::to_value(res).map_err(|e| e.to_string())
                }
                "kiwify_refresh_courses" => {
                    let res = commands::kiwify::kiwify_refresh_courses(wrap_state(&state)).await?;
                    serde_json::to_value(res).map_err(|e| e.to_string())
                }
                "skool_check_session" => {
                    let res = commands::skool::skool_check_session(wrap_state(&state)).await?;
                    serde_json::to_value(res).map_err(|e| e.to_string())
                }
                "skool_logout" => {
                    commands::skool::skool_logout(wrap_state(&state)).await?;
                    Ok(serde_json::Value::Null)
                }
                "skool_list_groups" => {
                    let res = commands::skool::skool_list_groups(wrap_state(&state)).await?;
                    serde_json::to_value(res).map_err(|e| e.to_string())
                }
                "skool_refresh_groups" => {
                    let res = commands::skool::skool_refresh_groups(wrap_state(&state)).await?;
                    serde_json::to_value(res).map_err(|e| e.to_string())
                }

                // --- Downloads (4 platforms) ---
                "start_course_download" => {
                    dispatch_download!(commands::downloads::start_course_download)
                }
                "start_udemy_course_download" => {
                    let course_json = extract_payload(&args)?;
                    let output_dir = extract_output_dir(&args);
                    let chapter_filter: Option<String> = args
                        .get("chapterFilter")
                        .or_else(|| args.get("chapter_filter"))
                        .and_then(|v| v.as_str())
                        .map(|s| s.to_string());
                    let section_ids: Option<Vec<u64>> =
                        match args.get("sectionIds").or_else(|| args.get("section_ids")) {
                            Some(v) if !v.is_null() => Some(
                                serde_json::from_value(v.clone())
                                    .map_err(|e| format!("invalid 'sectionIds': {}", e))?,
                            ),
                            _ => None,
                        };
                    let app_handle = app.ok_or_else(|| {
                        "Tauri AppHandle not available on CoursesPlugin".to_string()
                    })?;
                    let res = commands::udemy_downloads::start_udemy_course_download(
                        app_handle,
                        wrap_state(&state),
                        course_json,
                        output_dir,
                        chapter_filter,
                        section_ids,
                    )
                    .await?;
                    serde_json::to_value(res).map_err(|e| e.to_string())
                }
                "udemy_get_curriculum" => {
                    let course_id: u64 = serde_json::from_value(
                        args.get("course_id")
                            .or(args.get("courseId"))
                            .cloned()
                            .ok_or_else(|| "missing 'course_id'".to_string())?,
                    )
                    .map_err(|e| e.to_string())?;
                    let res = commands::udemy_downloads::udemy_get_curriculum(
                        app,
                        wrap_state(&state),
                        course_id,
                    )
                    .await?;
                    serde_json::to_value(res).map_err(|e| e.to_string())
                }
                "start_kiwify_course_download" => {
                    dispatch_download!(commands::kiwify::start_kiwify_course_download)
                }
                "start_skool_course_download" => {
                    dispatch_download!(commands::skool::start_skool_course_download)
                }

                // --- Udemy Listing & Auth ---
                "udemy_list_courses" => {
                    let res = if let Some(app_handle) = app {
                        commands::udemy_courses::udemy_list_courses(app_handle, wrap_state(&state))
                            .await?
                    } else {
                        commands::udemy_courses::fetch_courses_via_api(&wrap_state(&state)).await?
                    };
                    serde_json::to_value(res).map_err(|e| e.to_string())
                }
                "udemy_refresh_courses" => {
                    let res = if let Some(app_handle) = app {
                        commands::udemy_courses::udemy_refresh_courses(
                            app_handle,
                            wrap_state(&state),
                        )
                        .await?
                    } else {
                        commands::udemy_courses::fetch_courses_via_api(&wrap_state(&state)).await?
                    };
                    serde_json::to_value(res).map_err(|e| e.to_string())
                }
                "udemy_login" => {
                    let email: String = serde_json::from_value(
                        args.get("email")
                            .cloned()
                            .unwrap_or(serde_json::Value::String(String::new())),
                    )
                    .unwrap_or_default();
                    let app_handle = app.ok_or_else(|| {
                        "Tauri AppHandle not available on CoursesPlugin".to_string()
                    })?;
                    commands::udemy_auth::udemy_login(app_handle, wrap_state(&state), email)
                        .await?;
                    Ok(serde_json::Value::Null)
                }

                // --- Login Methods ---
                "hotmart_login" => {
                    let email: String = serde_json::from_value(
                        args.get("email")
                            .cloned()
                            .ok_or_else(|| "missing 'email'".to_string())?,
                    )
                    .map_err(|e| e.to_string())?;
                    let password: String = serde_json::from_value(
                        args.get("password")
                            .cloned()
                            .ok_or_else(|| "missing 'password'".to_string())?,
                    )
                    .map_err(|e| e.to_string())?;
                    let app_handle = app.ok_or_else(|| {
                        "Tauri AppHandle not available on CoursesPlugin".to_string()
                    })?;
                    let res = commands::auth::hotmart_login(
                        app_handle,
                        wrap_state(&state),
                        email,
                        password,
                    )
                    .await?;
                    serde_json::to_value(res).map_err(|e| e.to_string())
                }
                "hotmart_login_token" => {
                    let token: String = serde_json::from_value(
                        args.get("token")
                            .cloned()
                            .ok_or_else(|| "missing 'token'".to_string())?,
                    )
                    .map_err(|e| e.to_string())?;
                    let res =
                        commands::auth::hotmart_login_token(wrap_state(&state), token).await?;
                    serde_json::to_value(res).map_err(|e| e.to_string())
                }
                "hotmart_set_cookies" => {
                    let cookies_val = args.get("cookies").ok_or("missing 'cookies'")?;
                    let cookies_json = match cookies_val {
                        serde_json::Value::String(s) => s.clone(),
                        other => serde_json::to_string(other).map_err(|e| e.to_string())?,
                    };
                    let res =
                        commands::auth::hotmart_set_cookies(wrap_state(&state), cookies_json)
                            .await?;
                    serde_json::to_value(res).map_err(|e| e.to_string())
                }

                _ => Err(format!("Unknown command: {}", command)),
            }
        })
    }

    fn commands(&self) -> Vec<String> {
        vec![
            "cancel_course_download".into(),
            "cancel_udemy_course_download".into(),
            "get_active_downloads".into(),
            "get_platform_config".into(),
            "get_platforms".into(),
            "hotmart_check_session".into(),
            "hotmart_get_modules".into(),
            "hotmart_list_courses".into(),
            "hotmart_login".into(),
            "hotmart_login_token".into(),
            "hotmart_logout".into(),
            "hotmart_refresh_courses".into(),
            "hotmart_set_cookies".into(),
            "kiwify_check_session".into(),
            "kiwify_list_courses".into(),
            "kiwify_login".into(),
            "kiwify_login_token".into(),
            "kiwify_logout".into(),
            "kiwify_refresh_courses".into(),
            "skool_check_session".into(),
            "skool_list_groups".into(),
            "skool_login".into(),
            "skool_login_token".into(),
            "skool_logout".into(),
            "skool_refresh_groups".into(),
            "start_course_download".into(),
            "start_kiwify_course_download".into(),
            "start_skool_course_download".into(),
            "start_udemy_course_download".into(),
            "udemy_check_session".into(),
            "udemy_get_curriculum".into(),
            "udemy_get_portal".into(),
            "udemy_list_courses".into(),
            "udemy_login".into(),
            "udemy_login_cookies".into(),
            "udemy_logout".into(),
            "udemy_refresh_courses".into(),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_all_catalog_commands_supported() {
        let plugin = CoursesPlugin::new();
        let supported: std::collections::HashSet<String> =
            plugin.supported_commands().into_iter().collect();
        let platforms = catalog::all_platforms();

        let mut missing = Vec::new();
        for p in &platforms {
            for m in &p.login_methods {
                if !supported.contains(&m.command) {
                    missing.push(format!("[{}] login method '{}'", p.id, m.command));
                }
            }
            let cmds = [
                ("check_session", Some(&p.commands.check_session)),
                ("logout", Some(&p.commands.logout)),
                ("list", Some(&p.commands.list)),
                ("refresh", Some(&p.commands.refresh)),
                ("download", Some(&p.commands.download)),
                ("cancel", p.commands.cancel.as_ref()),
                ("search", p.commands.search.as_ref()),
                ("curriculum", p.commands.curriculum.as_ref()),
            ];
            for (kind, cmd_opt) in cmds {
                if let Some(cmd) = cmd_opt {
                    if !supported.contains(cmd) {
                        missing.push(format!("[{}] {} '{}'", p.id, kind, cmd));
                    }
                }
            }
        }

        assert!(
            missing.is_empty(),
            "Catalog commands missing from supported_commands:\n{}",
            missing.join("\n")
        );
    }

    #[tokio::test]
    async fn test_catalog_download_commands_reject_empty_payload_without_auth_side_effects() {
        let plugin = CoursesPlugin::new();
        let platforms = catalog::all_platforms();

        let mut unknown_cmds = Vec::new();

        for p in &platforms {
            // Calling every catalog handler also calls real logout and session
            // loading functions against the developer's AppData. Only exercise
            // the download boundary here: an absent payload must fail before
            // authentication, filesystem work, or network requests.
            let cmd = &p.commands.download;
            let error = plugin
                .handle_command(cmd.clone(), serde_json::json!({}))
                .await
                .expect_err("empty download payload must be rejected");
            if error.contains("Unknown command") {
                unknown_cmds.push(format!("[{}] {}", p.id, cmd));
            }
            assert!(
                error.contains("missing 'course_json'"),
                "[{}] download reached past the payload boundary: {}",
                p.id,
                error
            );
        }

        assert!(
            unknown_cmds.is_empty(),
            "Catalog download commands not dispatched in handle_command:\n{}",
            unknown_cmds.join("\n")
        );
    }
}
