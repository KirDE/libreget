use std::sync::Arc;

use serde::Serialize;
use tauri::Emitter;
use tokio::sync::mpsc;
use tokio_util::sync::CancellationToken;

use crate::platforms::udemy::api::{self, UdemyCourse, UdemyCurriculum};
use crate::platforms::udemy::downloader::UdemyDownloader;
use crate::platforms::udemy::webview_api;
use crate::settings_helper;
use crate::state::CoursesState;

#[derive(Clone, Serialize)]
struct UdemyDownloadCompleteEvent {
    course_name: String,
    success: bool,
    error: Option<String>,
    drm_skipped: u32,
    videos_downloaded: u32,
    videos_already_present: u32,
    no_media: u32,
    failed: u32,
    lectures_processed: u32,
    skipped: UdemySkippedLectures,
}

#[derive(Clone, Serialize, Default)]
struct UdemySkippedLectures {
    drm: Vec<String>,
    no_media: Vec<String>,
    failed: Vec<String>,
}

async fn fetch_curriculum_via_webview(
    app: &tauri::AppHandle,
    api_webview: &Arc<tokio::sync::Mutex<Option<tauri::WebviewWindow>>>,
    result_store: &Arc<std::sync::Mutex<Option<String>>>,
    course_id: u64,
    portal_name: &str,
) -> Result<UdemyCurriculum, String> {
    let window = {
        let mut wv_guard = api_webview.lock().await;
        match &*wv_guard {
            Some(w) => w.clone(),
            None => {
                let w = webview_api::ensure_api_webview(app, result_store, portal_name)
                    .await
                    .map_err(|e| e.to_string())?;
                *wv_guard = Some(w.clone());
                w
            }
        }
    };

    let url = format!(
        "https://{}.udemy.com/api-2.0/courses/{}/subscriber-curriculum-items/?fields[lecture]=title,object_index,asset,supplementary_assets&fields[quiz]=title,object_index,type&fields[practice]=title,object_index&fields[chapter]=title,object_index&fields[asset]=title,filename,asset_type,status,is_external,media_license_token,course_is_drmed,media_sources,captions,stream_urls,download_urls,external_url,body&page_size=200",
        portal_name, course_id
    );

    tracing::info!(
        "[udemy-api] fetching curriculum via webview for course {}",
        course_id
    );

    let body = webview_api::webview_get(&window, &url, result_store)
        .await
        .map_err(|e| e.to_string())?;

    let mut data: serde_json::Value =
        serde_json::from_str(&body).map_err(|e| format!("JSON parse error: {}", e))?;

    let mut all_results = match data.get("results").and_then(|r| r.as_array()) {
        Some(arr) => arr.clone(),
        None => {
            if let Some(detail) = data.get("detail").and_then(|d| d.as_str()) {
                return Err(format!("Udemy authorization error: {}", detail));
            }
            return Err("Invalid API response: missing 'results' array".to_string());
        }
    };

    loop {
        let next_url = data
            .get("next")
            .and_then(|n| n.as_str())
            .map(|s| s.to_string());
        match next_url {
            Some(next) if !next.is_empty() => {
                tracing::info!("[udemy-api] fetching next curriculum page via webview");
                tokio::time::sleep(std::time::Duration::from_millis(200)).await;

                let page_body = webview_api::webview_get(&window, &next, result_store)
                    .await
                    .map_err(|e| e.to_string())?;

                let page_data: serde_json::Value = serde_json::from_str(&page_body)
                    .map_err(|e| format!("JSON parse error on page: {}", e))?;

                if let Some(new_results) = page_data.get("results").and_then(|r| r.as_array()) {
                    all_results.extend(new_results.iter().cloned());
                }

                data = page_data;
            }
            _ => break,
        }
    }

    tracing::info!(
        "[udemy-api] curriculum fetched: {} items total",
        all_results.len()
    );

    api::parse_curriculum(course_id, &all_results).map_err(|e| e.to_string())
}

async fn fetch_curriculum_via_api(
    state: &tauri::State<'_, CoursesState>,
    course_id: u64,
    portal_name: &str,
) -> Result<UdemyCurriculum, String> {
    let session = {
        let guard = state.udemy_session.lock().await;
        guard.clone().ok_or("not_authenticated")?
    };

    api::get_course_curriculum(&session, portal_name, course_id)
        .await
        .map_err(|e| e.to_string())
}

pub async fn udemy_get_curriculum(
    app: Option<tauri::AppHandle>,
    state: tauri::State<'_, CoursesState>,
    course_id: u64,
) -> Result<api::UdemyCurriculumSummary, String> {
    let portal = {
        let guard = state.udemy_session.lock().await;
        guard
            .as_ref()
            .map(|s| s.portal_name.clone())
            .unwrap_or_else(|| "www".into())
    };
    let curriculum = match fetch_curriculum_via_api(&state, course_id, &portal).await {
        Ok(c) => c,
        Err(e) => {
            let Some(app_handle) = app else {
                return Err(e);
            };
            tracing::warn!(
                "[udemy-api] direct API curriculum failed for portal={}, falling back to webview: {}",
                portal,
                e
            );
            let api_webview = state.udemy_api_webview.clone();
            let result_store = state.udemy_api_result.clone();
            fetch_curriculum_via_webview(
                &app_handle,
                &api_webview,
                &result_store,
                course_id,
                &portal,
            )
            .await
            .map_err(|e2| {
                format!(
                    "Failed to fetch curriculum: {} (direct API error: {})",
                    e2, e
                )
            })?
        }
    };
    Ok(api::summarize_curriculum(&curriculum))
}

#[tauri::command]
pub async fn start_udemy_course_download(
    app: tauri::AppHandle,
    state: tauri::State<'_, CoursesState>,
    course_json: String,
    output_dir: String,
    chapter_filter_raw: Option<String>,
    section_ids: Option<Vec<u64>>,
) -> Result<String, String> {
    let course: UdemyCourse =
        serde_json::from_str(&course_json).map_err(|e| format!("Invalid JSON: {}", e))?;

    let course_name = course.title.clone();
    let course_id = course.id;
    let session = state.udemy_session.clone();
    let active = state.active_downloads.clone();

    let cancel_token = CancellationToken::new();

    {
        let mut map = active.lock().await;
        if map.contains_key(&course_id) {
            return Err("Download already in progress for this course".to_string());
        }
        map.insert(course_id, cancel_token.clone());
    }

    let portal = {
        let guard = state.udemy_session.lock().await;
        guard
            .as_ref()
            .map(|s| s.portal_name.clone())
            .unwrap_or_else(|| "www".into())
    };

    let curriculum = match fetch_curriculum_via_api(&state, course_id, &portal).await {
        Ok(c) => c,
        Err(e) => {
            tracing::warn!(
                "[udemy-api] direct API curriculum failed for portal={}, falling back to webview: {}",
                portal,
                e
            );
            let api_webview = state.udemy_api_webview.clone();
            let result_store = state.udemy_api_result.clone();
            match fetch_curriculum_via_webview(
                &app,
                &api_webview,
                &result_store,
                course_id,
                &portal,
            )
            .await
            {
                Ok(c) => c,
                Err(e2) => {
                    active.lock().await.remove(&course_id);
                    return Err(format!(
                        "Failed to fetch curriculum: {} (direct API error: {})",
                        e2, e
                    ));
                }
            }
        }
    };

    if curriculum.drm_video_lectures > 0
        && curriculum.drm_video_lectures == curriculum.total_video_lectures
        && curriculum.total_video_lectures > 0
    {
        active.lock().await.remove(&course_id);
        return Err("drm_protected".to_string());
    }

    let settings = settings_helper::load_settings();
    let target_quality =
        crate::platforms::udemy::downloader::parse_quality_pref(&settings.download.video_quality);
    let continuous_lecture_numbers = settings.download.continuous_lecture_numbers;
    let chapter_filter = chapter_filter_raw
        .as_deref()
        .map(crate::platforms::udemy::api::parse_chapter_filter)
        .unwrap_or_default();
    let section_ids: std::collections::HashSet<u64> =
        section_ids.unwrap_or_default().into_iter().collect();
    if !section_ids.is_empty() {
        let known: Vec<u64> = curriculum.chapters.iter().map(|c| c.id).collect();
        let unknown: Vec<u64> = section_ids
            .iter()
            .copied()
            .filter(|id| !known.contains(id))
            .collect();
        if !unknown.is_empty() {
            active.lock().await.remove(&course_id);
            return Err(format!(
                "unknown section ids for this course: {:?}",
                unknown
            ));
        }
        tracing::info!(
            "[udemy] downloading {} of {} sections",
            section_ids.len(),
            known.len()
        );
    }

    let download_captions = settings.download.download_subtitles;
    let caption_locale = settings.download.caption_locale.clone();

    let course_locale = if download_captions {
        match course.locale.clone().filter(|l| !l.trim().is_empty()) {
            Some(l) => Some(l),
            None => {
                let session_snapshot = { state.udemy_session.lock().await.clone() };
                match session_snapshot {
                    Some(s) => match api::get_course_locale(&s, &portal, course_id).await {
                        Ok(l) => l,
                        Err(e) => {
                            tracing::warn!(
                                "[udemy] failed to fetch course locale for {}: {}",
                                course_id,
                                e
                            );
                            None
                        }
                    },
                    None => None,
                }
            }
        }
    } else {
        None
    };

    if download_captions {
        tracing::info!(
            "[udemy] caption selection inputs: requested='{}', course_locale='{}'",
            caption_locale,
            course_locale.as_deref().unwrap_or("unknown")
        );
    }

    tokio::spawn(async move {
        let downloader = UdemyDownloader::new(
            session,
            settings.advanced.max_concurrent_segments,
            settings.advanced.max_retries,
            settings.download.keep_vtt,
            target_quality,
            continuous_lecture_numbers,
            chapter_filter,
            section_ids,
            download_captions,
            caption_locale,
            course_locale,
        );
        let (tx, mut rx) = mpsc::channel(32);

        let app_clone = app.clone();
        let progress_forwarder = tokio::spawn(async move {
            while let Some(progress) = rx.recv().await {
                let _ = app_clone.emit("udemy-download-progress", &progress);
            }
        });

        let result = downloader
            .download_full_course(&course, &output_dir, curriculum, tx, cancel_token)
            .await;

        let _ = progress_forwarder.await;

        {
            let mut map = active.lock().await;
            map.remove(&course_id);
        }

        match result {
            Ok(summary) => {
                let _ = app.emit(
                    "udemy-download-complete",
                    &UdemyDownloadCompleteEvent {
                        course_name: course.title,
                        success: true,
                        error: None,
                        drm_skipped: summary.drm_skipped,
                        videos_downloaded: summary.videos_downloaded,
                        videos_already_present: summary.videos_already_present,
                        no_media: summary.no_media,
                        failed: summary.failed,
                        lectures_processed: summary.lectures_processed,
                        skipped: UdemySkippedLectures {
                            drm: summary.drm_skipped_titles,
                            no_media: summary.no_media_titles,
                            failed: summary.failed_titles,
                        },
                    },
                );
            }
            Err(e) => {
                tracing::error!("[udemy] download error for '{}': {}", course.title, e);
                let _ = app.emit(
                    "udemy-download-complete",
                    &UdemyDownloadCompleteEvent {
                        course_name: course.title,
                        success: false,
                        error: Some(e.to_string()),
                        drm_skipped: 0,
                        videos_downloaded: 0,
                        videos_already_present: 0,
                        no_media: 0,
                        failed: 0,
                        lectures_processed: 0,
                        skipped: UdemySkippedLectures::default(),
                    },
                );
            }
        }
    });

    Ok(format!("Download started: {}", course_name))
}

#[tauri::command]
pub async fn cancel_udemy_course_download(
    state: tauri::State<'_, CoursesState>,
    course_id: u64,
) -> Result<(), String> {
    let map = state.active_downloads.lock().await;
    if let Some(token) = map.get(&course_id) {
        token.cancel();
        Ok(())
    } else {
        Err("No active download for this course".to_string())
    }
}
