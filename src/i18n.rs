/*
 * Nusa Media Mux — Desktop Media Transcoder, YouTube Downloader, EXIF Inspector,
 * and Karaoke Vocal/Instrument Stem Separator.
 * by PT. Meranti Corporation
 * https://github.com/MerantiCorp/Nusa-Media-Nux-Desktop/
 * 
 * PolyForm Noncommercial License 1.0.0
 * https://polyformproject.org/licenses/noncommercial/1.0.0
 */

//! Multi-language JSON localization (`lang/<code>.json`) and Slint `Lang` binding.
//!
//! Loads external JSON translation files from `lang/` next to the executable or
//! working directory (falling back to embedded `en.json` / `id.json` at compile time),
//! and detects the default OS UI language on first launch.

use std::fs;
use std::path::PathBuf;

use serde_json::Value;
use slint::ComponentHandle;

use crate::{AppWindow, Lang};

const EMBEDDED_EN: &str = include_str!("../lang/en.json");
const EMBEDDED_ID: &str = include_str!("../lang/id.json");

/// Normalizes a language label or code (e.g. `"Indonesia (id)"` or `"id"`) to `"en"` or `"id"`.
pub fn language_to_code(val: &str) -> &'static str {
    let low = val.trim().to_ascii_lowercase();
    if low == "id" || low.contains("(id)") || low.starts_with("indonesia") {
        "id"
    } else {
        "en"
    }
}

/// Maps a short language code (`"en"`, `"id"`) to the UI dropdown display label.
pub fn code_to_language_label(code: &str) -> &'static str {
    match language_to_code(code) {
        "id" => "Indonesia (id)",
        _ => "English (en)",
    }
}

/// Detects the Windows / OS UI language, returning `"id"` for Indonesian or `"en"` as default.
pub fn detect_os_language_code() -> &'static str {
    #[cfg(target_os = "windows")]
    {
        #[link(name = "kernel32")]
        unsafe extern "system" {
            fn GetUserDefaultUILanguage() -> u16;
        }
        let lang_id = unsafe { GetUserDefaultUILanguage() };
        let primary = lang_id & 0x03FF;
        // 0x21 = LANG_INDONESIAN (e.g. 0x0421 id-ID)
        if primary == 0x21 {
            return "id";
        }
        return "en";
    }
    #[cfg(not(target_os = "windows"))]
    {
        if let Ok(lang) = std::env::var("LANG") {
            let low = lang.to_ascii_lowercase();
            if low.starts_with("id") {
                return "id";
            }
        }
        "en"
    }
}

/// Searches `cwd/lang/` and ancestor directories of the executable for `<code>.json`.
fn find_lang_file(code: &str) -> Option<PathBuf> {
    let file_name = format!("{code}.json");
    let mut candidates = Vec::new();
    if let Ok(cwd) = std::env::current_dir() {
        candidates.push(cwd.join("lang").join(&file_name));
    }
    if let Ok(exe) = std::env::current_exe() {
        for anc in exe.ancestors() {
            candidates.push(anc.join("lang").join(&file_name));
        }
    }
    candidates.into_iter().find(|p| p.is_file())
}

/// Loads and parses `lang/<code>.json`, falling back to the embedded JSON string if missing/invalid.
pub fn load_language_json(code: &str) -> Value {
    let code = language_to_code(code);
    if let Some(path) = find_lang_file(code) {
        if let Ok(raw) = fs::read_to_string(&path) {
            if let Ok(v) = serde_json::from_str::<Value>(&raw) {
                return v;
            }
        }
    }
    let fallback_raw = match code {
        "id" => EMBEDDED_ID,
        _ => EMBEDDED_EN,
    };
    serde_json::from_str(fallback_raw).unwrap_or(Value::Null)
}

/// Resolves a dotted key path (e.g. `"queue.title"`) from `primary` JSON with `fallback` backup.
fn lookup_str<'a>(primary: &'a Value, fallback: &'a Value, path: &'a str) -> &'a str {
    let resolve = |root: &'a Value| -> Option<&'a str> {
        let mut cur = root;
        for seg in path.split('.') {
            cur = cur.get(seg)?;
        }
        cur.as_str()
    };
    resolve(primary).or_else(|| resolve(fallback)).unwrap_or(path)
}

/// Loads `lang/<code>.json` (with `en.json` fallback) and updates Slint's global `Lang`.
pub fn apply_language_to_ui(ui: &AppWindow, lang_setting: &str) {
    apply_language_to_global(ui.global::<Lang>(), lang_setting);
}

/// Applies `lang/<code>.json` (with `en.json` fallback) to any Slint window's `Lang` global.
pub fn apply_language_to_global(g: Lang<'_>, lang_setting: &str) {
    let code = language_to_code(lang_setting);
    let fallback: Value = serde_json::from_str(EMBEDDED_EN).unwrap_or(Value::Null);
    let primary = if code == "en" {
        load_language_json("en")
    } else {
        load_language_json(code)
    };
    let s = |path: &str| -> slint::SharedString { lookup_str(&primary, &fallback, path).into() };
    g.set_action(s("action"));
    g.set_add_sources(s("add.sources"));
    g.set_add_from_youtube(s("add.from-youtube"));
    g.set_add_photo(s("add.photo"));
    g.set_add_audio(s("add.audio"));
    g.set_add_video(s("add.video"));
    g.set_vcd_files(s("add.vcd-files"));
    g.set_clear_all(s("clear.all"));
    g.set_clear_done(s("clear.done"));
    g.set_file(s("file"));
    g.set_filename(s("filename"));
    g.set_instrumental_stem(s("instrumental-stem"));
    g.set_karaoke_lr_prefix(s("karaoke-lr-prefix"));
    g.set_language(s("language"));
    g.set_media_info(s("media-info"));
    g.set_media_info_empty_msg(s("media-info-empty-msg"));

    g.set_menu_file(s("menu.file"));
    g.set_menu_queue(s("menu.queue"));
    g.set_menu_view(s("menu.view"));
    g.set_menu_help(s("menu.help"));
    g.set_menu_show_config_folder(s("menu.show-config-folder"));
    g.set_menu_exit(s("menu.exit"));
    g.set_menu_main_workspace(s("menu.main-workspace"));
    g.set_menu_log_viewer(s("menu.log-viewer"));
    g.set_menu_settings(s("menu.settings"));
    g.set_menu_about(s("menu.about"));

    g.set_toolbar_start(s("toolbar.start"));
    g.set_toolbar_pause(s("toolbar.pause"));
    g.set_toolbar_resume(s("toolbar.resume"));
    g.set_toolbar_stop(s("toolbar.stop"));
    g.set_toolbar_settings(s("toolbar.settings"));
    g.set_toolbar_log_viewer(s("toolbar.log-viewer"));

    g.set_queue_title(s("queue.title"));
    g.set_queue_empty_msg(s("queue.empty-msg"));
    g.set_queue_preset(s("queue.preset"));
    g.set_queue_actions(s("queue.actions"));
    g.set_queue_status(s("queue.status"));
    g.set_queue_skip(s("queue.skip"));
    g.set_queue_unskip(s("queue.unskip"));
    g.set_queue_reset(s("queue.reset"));
    g.set_queue_edit(s("queue.edit"));
    g.set_queue_open_file(s("queue.open-file"));
    g.set_queue_open_source_location(s("queue.open-source-location"));
    g.set_queue_open_dest_location(s("queue.open-dest-location"));
    g.set_queue_delete_tooltip(s("queue.delete-tooltip"));
    g.set_queue_see_why_tooltip(s("queue.see-why-tooltip"));

    g.set_tab_summary(s("tabs.summary"));
    g.set_tab_photo(s("tabs.photo"));
    g.set_tab_video(s("tabs.video"));
    g.set_tab_audio(s("tabs.audio"));
    g.set_tab_media_category(s("tabs.media-category"));
    g.set_tab_status(s("tabs.status"));
    g.set_tab_source(s("tabs.source"));
    g.set_tab_destination(s("tabs.destination"));
    g.set_tab_format(s("tabs.format"));
    g.set_tab_video_encoder(s("tabs.video-encoder"));
    g.set_tab_video_bitrate(s("tabs.video-bitrate"));
    g.set_tab_resolution(s("tabs.resolution"));
    g.set_tab_aspect_ratio(s("tabs.aspect-ratio"));
    g.set_tab_fps(s("tabs.fps"));
    g.set_tab_color_space(s("tabs.color-space"));
    g.set_tab_audio_encoder(s("tabs.audio-encoder"));
    g.set_tab_audio_bitrate(s("tabs.audio-bitrate"));
    g.set_tab_sampling_rate(s("tabs.sampling-rate"));
    g.set_tab_karaoke_stemming(s("tabs.karaoke-stemming"));
    g.set_tab_dpi(s("tabs.dpi"));
    g.set_tab_bit_depth(s("tabs.bit-depth"));
    g.set_tab_hdr(s("tabs.hdr"));
    g.set_tab_photo_empty_msg(s("tabs.photo-empty-msg"));
    g.set_tab_video_empty_msg(s("tabs.video-empty-msg"));
    g.set_tab_audio_empty_msg(s("tabs.audio-empty-msg"));
    g.set_tab_photo_settings(s("tabs.photo-settings"));
    g.set_tab_video_settings(s("tabs.video-settings"));
    g.set_tab_audio_settings(s("tabs.audio-settings"));
    g.set_tab_exif_btn(s("tabs.exif-btn"));

    g.set_settings_title(s("settings.title"));
    g.set_settings_language_section(s("settings.language-section"));
    g.set_settings_language_label(s("settings.language-label"));
    g.set_settings_language_note(s("settings.language-note"));
    g.set_settings_output_location(s("settings.output-location"));
    g.set_settings_same_as_source(s("settings.same-as-source"));
    g.set_settings_custom_output_folder(s("settings.custom-output-folder"));
    g.set_settings_prefix_title(s("settings.prefix-title"));
    g.set_settings_prefix_note(s("settings.prefix-note"));
    g.set_settings_vocal_stem(s("settings.vocal-stem"));
    g.set_settings_default_prefix(s("settings.default-prefix"));
    g.set_settings_core_tools(s("settings.core-tools"));
    g.set_settings_ffmpeg_mode(s("settings.ffmpeg-mode"));
    g.set_settings_ffmpeg_exec(s("settings.ffmpeg-exec"));
    g.set_settings_ytdlp_mode(s("settings.ytdlp-mode"));
    g.set_settings_ytdlp_exec(s("settings.ytdlp-exec"));
    g.set_settings_system_path_note(s("settings.system-path-note"));
    g.set_settings_cookies_from(s("settings.cookies-from"));
    g.set_settings_cookies_val(s("settings.cookies-val"));
    g.set_settings_browser_profile(s("settings.browser-profile"));
    g.set_settings_vocal_remover_section(s("settings.vocal-remover-section"));
    g.set_settings_enable_vocal_remover(s("settings.enable-vocal-remover"));
    g.set_settings_vocal_remover_engine(s("settings.vocal-remover-engine"));
    g.set_settings_separation_machine(s("settings.separation-machine"));
    g.set_settings_mode(s("settings.mode"));
    g.set_settings_model(s("settings.model"));
    g.set_settings_segment_size(s("settings.segment-size"));
    g.set_settings_detected_vram(s("settings.detected-vram"));
    g.set_settings_model_mismatch_warning(s("settings.model-mismatch-warning"));
    g.set_settings_segment_mismatch_warning(s("settings.segment-mismatch-warning"));
    g.set_settings_audio_separator_path(s("settings.audio-separator-path"));
    g.set_settings_audio_sep_placeholder(s("settings.audio-sep-placeholder"));
    g.set_settings_host(s("settings.host"));
    g.set_settings_port(s("settings.port"));
    g.set_settings_token(s("settings.token"));
    g.set_settings_token_placeholder(s("settings.token-placeholder"));
    g.set_settings_remote_note(s("settings.remote-note"));
    g.set_settings_mcp_section(s("settings.mcp-section"));
    g.set_settings_enable_mcp(s("settings.enable-mcp"));
    g.set_settings_enable_debugging(s("settings.enable-debugging"));
    g.set_settings_browse(s("settings.browse"));
    g.set_settings_cancel(s("settings.cancel"));
    g.set_settings_save(s("settings.save"));

    g.set_dlg_youtube_title(s("dialogs.youtube-title"));
    g.set_dlg_youtube_notice(s("dialogs.youtube-notice"));
    g.set_dlg_youtube_invalid(s("dialogs.youtube-invalid"));
    g.set_dlg_paste(s("dialogs.paste"));
    g.set_dlg_next(s("dialogs.next"));
    g.set_dlg_close(s("dialogs.close"));
    g.set_dlg_open_settings(s("dialogs.open-settings"));
    g.set_dlg_open_log_viewer(s("dialogs.open-log-viewer"));
    g.set_dlg_ffmpeg_missing_title(s("dialogs.ffmpeg-missing-title"));
    g.set_dlg_ffmpeg_missing_msg(s("dialogs.ffmpeg-missing-msg"));
    g.set_dlg_locate_ffmpeg(s("dialogs.locate-ffmpeg"));
    g.set_dlg_ytdlp_missing_title(s("dialogs.ytdlp-missing-title"));
    g.set_dlg_ytdlp_missing_msg(s("dialogs.ytdlp-missing-msg"));
    g.set_dlg_locate_ytdlp(s("dialogs.locate-ytdlp"));
    g.set_dlg_sep_warning_title(s("dialogs.sep-warning-title"));
    g.set_dlg_sep_warning_body(s("dialogs.sep-warning-body"));
    g.set_dlg_use_suggestion(s("dialogs.use-suggestion"));
    g.set_dlg_continue(s("dialogs.continue"));

    g.set_about_title_prefix(s("about.title-prefix"));
    g.set_about_description(s("about.description"));
    g.set_about_version(s("about.version"));
    g.set_about_build_date(s("about.build-date"));
    g.set_about_developer(s("about.developer"));
    g.set_about_license(s("about.license"));
    g.set_about_powered_by(s("about.powered-by"));

    g.set_logviewer_title(s("logviewer.title"));
    g.set_logviewer_heading(s("logviewer.heading"));
    g.set_logviewer_empty(s("logviewer.empty"));
    g.set_logviewer_filter(s("logviewer.filter"));
    g.set_logviewer_save_log(s("logviewer.save-log"));
    g.set_logviewer_clear(s("logviewer.clear"));
    g.set_logviewer_close(s("logviewer.close"));

    g.set_out_photo_window_title(s("output.photo-window-title"));
    g.set_out_photo_window_edit_title(s("output.photo-window-edit-title"));
    g.set_out_photo_heading(s("output.photo-heading"));
    g.set_out_photo_edit_heading(s("output.photo-edit-heading"));
    g.set_out_audio_window_title(s("output.audio-window-title"));
    g.set_out_audio_window_edit_title(s("output.audio-window-edit-title"));
    g.set_out_audio_heading(s("output.audio-heading"));
    g.set_out_audio_edit_heading(s("output.audio-edit-heading"));
    g.set_out_video_window_title(s("output.video-window-title"));
    g.set_out_video_window_edit_title(s("output.video-window-edit-title"));
    g.set_out_video_heading(s("output.video-heading"));
    g.set_out_video_edit_heading(s("output.video-edit-heading"));
    g.set_out_vcd_window_title(s("output.vcd-window-title"));
    g.set_out_vcd_window_edit_title(s("output.vcd-window-edit-title"));
    g.set_out_vcd_heading(s("output.vcd-heading"));
    g.set_out_vcd_edit_heading(s("output.vcd-edit-heading"));
    g.set_out_yt_window_title(s("output.yt-window-title"));
    g.set_out_yt_window_edit_title(s("output.yt-window-edit-title"));
    g.set_out_yt_heading(s("output.yt-heading"));
    g.set_out_yt_edit_heading(s("output.yt-edit-heading"));
    g.set_out_source_file(s("output.source-file"));
    g.set_out_dest_file(s("output.dest-file"));
    g.set_out_media_category(s("output.media-category"));
    g.set_out_export_format(s("output.export-format"));
    g.set_out_quality(s("output.quality"));
    g.set_out_lossless(s("output.lossless"));
    g.set_out_configuration(s("output.configuration"));
    g.set_out_custom_size(s("output.custom-size"));
    g.set_out_width_px(s("output.width-px"));
    g.set_out_height_px(s("output.height-px"));
    g.set_out_video_encoding(s("output.video-encoding"));
    g.set_out_audio_encoding(s("output.audio-encoding"));
    g.set_out_hw_accel(s("output.hw-accel"));
    g.set_out_fps_framerate(s("output.fps-framerate"));
    g.set_repair_timestamps(s("output.repair-timestamps"));
    g.set_out_video_bitrate_kbps(s("output.video-bitrate-kbps"));
    g.set_out_audio_bitrate_kbps(s("output.audio-bitrate-kbps"));
    g.set_out_auto(s("output.auto"));
    g.set_out_karaoke_section(s("output.karaoke-section"));
    g.set_out_stem_vocal_inst(s("output.stem-vocal-inst"));
    g.set_out_karaoke_lr_label(s("output.karaoke-lr-label"));
    g.set_out_yt_video_info(s("output.yt-video-info"));
    g.set_out_thumbnail(s("output.thumbnail"));
    g.set_out_save_thumbnail(s("output.save-thumbnail"));
    g.set_out_yt_title(s("output.yt-title"));
    g.set_out_yt_channel(s("output.yt-channel"));
    g.set_out_yt_duration(s("output.yt-duration"));
    g.set_out_save_queue_item(s("output.save-queue-item"));
    g.set_out_add_to_queue(s("output.add-to-queue"));
    g.set_out_wave_title(s("output.wave-title"));
    g.set_out_wave_browse(s("output.wave-browse"));
    g.set_out_wave_analyze(s("output.wave-analyze"));
    g.set_out_wave_default_status(s("output.wave-default-status"));
    g.set_out_wave_left(s("output.wave-left"));
    g.set_out_wave_right(s("output.wave-right"));

    g.set_exif_window_title(s("exif.window-title"));
    g.set_exif_heading(s("exif.heading"));
    g.set_exif_ai_section(s("exif.ai-section"));
    g.set_exif_ai_status(s("exif.ai-status"));
    g.set_exif_ai_app(s("exif.ai-app"));
    g.set_exif_ai_evidence(s("exif.ai-evidence"));
    g.set_exif_camera_section(s("exif.camera-section"));
    g.set_exif_file_path(s("exif.file-path"));
    g.set_exif_file_size(s("exif.file-size"));
    g.set_exif_camera_make(s("exif.camera-make"));
    g.set_exif_camera_model(s("exif.camera-model"));
    g.set_exif_lens(s("exif.lens"));
    g.set_exif_iso(s("exif.iso"));
    g.set_exif_aperture(s("exif.aperture"));
    g.set_exif_shutter(s("exif.shutter"));
    g.set_exif_focal_length(s("exif.focal-length"));
    g.set_exif_flash(s("exif.flash"));
    g.set_exif_white_balance(s("exif.white-balance"));
    g.set_exif_date_taken(s("exif.date-taken"));
    g.set_exif_software_app(s("exif.software-app"));
    g.set_exif_artist(s("exif.artist"));
    g.set_exif_gps_section(s("exif.gps-section"));
    g.set_exif_gps_coords(s("exif.gps-coords"));
    g.set_exif_gps_altitude(s("exif.gps-altitude"));
    g.set_exif_gps_map(s("exif.gps-map"));
    g.set_exif_general_section(s("exif.general-section"));
    g.set_exif_format(s("exif.format"));
    g.set_exif_recorded_date(s("exif.recorded-date"));
    g.set_exif_encoded_date(s("exif.encoded-date"));
    g.set_exif_mastered_date(s("exif.mastered-date"));
    g.set_exif_recorded_location(s("exif.recorded-location"));
    g.set_exif_writing_app(s("exif.writing-app"));
    g.set_exif_writing_hw(s("exif.writing-hw"));
    g.set_exif_exposure_mode(s("exif.exposure-mode"));
    g.set_exif_exposure_bias(s("exif.exposure-bias"));
    g.set_exif_focal_35mm(s("exif.focal-35mm"));
    g.set_exif_hdr_format(s("exif.hdr-format"));
    g.set_exif_streams_section(s("exif.streams-section"));
    g.set_exif_c2pa_section(s("exif.c2pa-section"));
    g.set_exif_c2pa_status(s("exif.c2pa-status"));

    g.set_model_desc_mdx_main_406(s("models.mdx-main-406"));
    g.set_model_desc_mdx_inst_hq_3(s("models.mdx-inst-hq-3"));
    g.set_model_desc_mdx_inst_hq_4(s("models.mdx-inst-hq-4"));
    g.set_model_desc_mdx_inst_hq_5(s("models.mdx-inst-hq-5"));
    g.set_model_desc_mdx_inst_full_292(s("models.mdx-inst-full-292"));
    g.set_model_desc_mdx_kim_vocal_2(s("models.mdx-kim-vocal-2"));
    g.set_model_desc_mdx_kara_2(s("models.mdx-kara-2"));
    g.set_model_desc_mdx_reverb_foxjoy(s("models.mdx-reverb-foxjoy"));
    g.set_model_desc_mdxc_bs_roformer(s("models.mdxc-bs-roformer"));
    g.set_model_desc_demucs_ft(s("models.demucs-ft"));
    g.set_model_desc_demucs_6s(s("models.demucs-6s"));
    g.set_model_desc_vr_deecho_dereverb(s("models.vr-deecho-dereverb"));
    g.set_model_desc_vr_denoise(s("models.vr-denoise"));
    g.set_model_desc_vr_5hp_karaoke(s("models.vr-5hp-karaoke"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_lang_files_parse_and_resolve_keys() {
        let en = load_language_json("en");
        let id = load_language_json("id");
        assert_eq!(lookup_str(&en, &en, "add.sources"), "Add Sources");
        assert_eq!(lookup_str(&id, &en, "add.sources"), "Tambah Sumber");
        assert_eq!(lookup_str(&id, &en, "queue.title"), "Antrian");
    }
}
