/*
 * Nusa Media Mux — Desktop Media Transcoder, YouTube Downloader, EXIF Inspector,
 * and Karaoke Vocal/Instrument Stem Separator.
 * by PT. Meranti Corporation
 * https://github.com/MerantiCorp/Nusa-Media-Nux-Desktop/
 * 
 * PolyForm Noncommercial License 1.0.0
 * https://polyformproject.org/licenses/noncommercial/1.0.0
 */

//! Model Context Protocol (MCP) JSON-RPC 2.0 server over stdio (`--mcp`).
//!
//! Exposes Nusa Media Mux capabilities (hardware accel detection, format queries,
//! FFmpeg transcoding, YouTube probing/downloading, and live GUI queue control via
//! local TCP IPC at `127.0.0.1:47892`) to external AI agents.

use std::io::{self, BufRead, BufReader, Write};
use std::net::TcpStream;
use std::process::Command;
use std::time::Duration;

use serde_json::{json, Value};

use crate::{output, output_audio, output_photo, output_video, output_youtube, settings};

/// Localhost TCP address used by the `--mcp` process to control a running GUI instance.
pub const GUI_IPC_ADDR: &str = "127.0.0.1:47892";

/// Sends a JSON command to the running Nusa Media Mux GUI IPC listener and awaits its JSON reply.
fn send_gui_ipc(payload: Value) -> Result<Value, String> {
    let mut stream = TcpStream::connect(GUI_IPC_ADDR).map_err(|e| {
        format!(
            "Could not connect to running Nusa Media Mux GUI at {GUI_IPC_ADDR} ({e}). \
             Make sure the GUI app is running with MCP Server enabled in Settings."
        )
    })?;
    let _ = stream.set_read_timeout(Some(Duration::from_secs(60)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(10)));
    writeln!(stream, "{payload}").map_err(|e| format!("IPC write error: {e}"))?;
    stream.flush().map_err(|e| format!("IPC flush error: {e}"))?;

    let mut reader = BufReader::new(stream);
    let mut line = String::new();
    reader
        .read_line(&mut line)
        .map_err(|e| format!("IPC read error: {e}"))?;
    let v: Value =
        serde_json::from_str(line.trim()).map_err(|e| format!("Invalid IPC response: {e}"))?;
    if v["ok"].as_bool() == Some(true) {
        Ok(v)
    } else {
        Err(v["error"]
            .as_str()
            .unwrap_or("Unknown GUI IPC error")
            .to_string())
    }
}

/// Runs the Model Context Protocol (MCP) JSON-RPC 2.0 server over stdio.
pub fn run_mcp_server() -> Result<(), String> {
    let cfg = settings::load_settings();
    if !cfg.enable_mcp_server {
        return Err(
            "MCP Server is disabled in settings (Enable_MCP_Server=false). Enable it in Settings -> MCP Server."
                .to_string(),
        );
    }

    let stdin = io::stdin();
    let stdout = io::stdout();
    let mut out = stdout.lock();

    for line in stdin.lock().lines() {
        let line = match line {
            Ok(l) => l,
            Err(e) => return Err(format!("stdin read error: {e}")),
        };
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }

        let req: Value = match serde_json::from_str(trimmed) {
            Ok(v) => v,
            Err(e) => {
                let err_resp = json!({
                    "jsonrpc": "2.0",
                    "id": Value::Null,
                    "error": { "code": -32700, "message": format!("Parse error: {e}") }
                });
                let _ = writeln!(out, "{err_resp}");
                let _ = out.flush();
                continue;
            }
        };

        if let Some(resp) = handle_jsonrpc(&req) {
            let _ = writeln!(out, "{resp}");
            let _ = out.flush();
        }
    }

    Ok(())
}

/// Dispatches a single MCP JSON-RPC 2.0 request (`initialize`, `tools/list`, `tools/call`, etc.).
pub fn handle_jsonrpc(req: &Value) -> Option<Value> {
    let id = req.get("id").cloned();
    let method = req.get("method").and_then(|m| m.as_str()).unwrap_or("");
    let params = req.get("params").cloned().unwrap_or(Value::Null);

    // Notifications (no id) do not receive a JSON-RPC response
    let id = id?;

    let result = match method {
        "initialize" => Ok(json!({
            "protocolVersion": "2024-11-05",
            "capabilities": {
                "tools": {}
            },
            "serverInfo": {
                "name": "nusa-media-mux-mcp",
                "version": env!("CARGO_PKG_VERSION")
            }
        })),
        "ping" => Ok(json!({})),
        "tools/list" => Ok(json!({
            "tools": [
                {
                    "name": "detect_hardware_accel",
                    "description": "Detect available FFmpeg hardware acceleration (NVIDIA NVENC, AMD AMF, Apple VideoToolbox, Intel QSV, or Software only).",
                    "inputSchema": {
                        "type": "object",
                        "properties": {},
                        "additionalProperties": false
                    }
                },
                {
                    "name": "list_supported_formats",
                    "description": "List supported Photo, Audio, and Video output formats and compatible codecs for a given video format.",
                    "inputSchema": {
                        "type": "object",
                        "properties": {
                            "format": { "type": "string", "description": "Optional video format (e.g. mp4, mkv, mpg, webm) to query compatible encoders." }
                        }
                    }
                },
                {
                    "name": "get_settings",
                    "description": "Read current Nusa Media Mux settings from settings.ini.",
                    "inputSchema": {
                        "type": "object",
                        "properties": {},
                        "additionalProperties": false
                    }
                },
                {
                    "name": "convert_media",
                    "description": "Convert a photo, audio, or video file using FFmpeg.",
                    "inputSchema": {
                        "type": "object",
                        "properties": {
                            "source_path": { "type": "string", "description": "Absolute path to source media file." },
                            "media_kind": { "type": "string", "enum": ["Photo", "Audio", "Video"], "description": "Media category." },
                            "output_format": { "type": "string", "description": "Target file extension (e.g. mp4, mkv, mp3, jpg, png)." },
                            "destination_path": { "type": "string", "description": "Optional explicit destination path." },
                            "video_encoder": { "type": "string", "description": "Optional video encoder (e.g. H.264 (x264), Passthrough / Copy)." },
                            "audio_encoder": { "type": "string", "description": "Optional audio encoder." },
                            "resolution": { "type": "string", "description": "Optional resolution preset (e.g. 1080p (1920x1080))." },
                            "aspect_ratio": { "type": "string", "description": "Optional aspect ratio (Auto, Widescreen (16:9), 16:10, 4:3)." }
                        },
                        "required": ["source_path", "media_kind", "output_format"]
                    }
                },
                {
                    "name": "youtube_probe",
                    "description": "Probe a YouTube URL via yt-dlp (-F -j) to check availability, title, channel, duration, and available qualities.",
                    "inputSchema": {
                        "type": "object",
                        "properties": {
                            "url": { "type": "string", "description": "YouTube video URL." }
                        },
                        "required": ["url"]
                    }
                },
                {
                    "name": "youtube_download",
                    "description": "Download a YouTube video/audio headlessly via yt-dlp + ffmpeg.",
                    "inputSchema": {
                        "type": "object",
                        "properties": {
                            "url": { "type": "string", "description": "YouTube video URL." },
                            "media_kind": { "type": "string", "enum": ["Video", "Audio"], "description": "Media category (default Video)." },
                            "output_format": { "type": "string", "description": "Output format extension (e.g. mp4, mkv, webm, mp3, m4a)." },
                            "quality": { "type": "string", "description": "Quality label (e.g. Best Quality, 1080p)." },
                            "destination_path": { "type": "string", "description": "Optional explicit destination path." }
                        },
                        "required": ["url"]
                    }
                },
                {
                    "name": "gui_add_youtube",
                    "description": "Probe a YouTube URL and add it to the running Nusa Media Mux GUI Queue (equivalent to Add from YouTube -> Next -> Add to Queue).",
                    "inputSchema": {
                        "type": "object",
                        "properties": {
                            "url": { "type": "string", "description": "YouTube video URL." },
                            "media_kind": { "type": "string", "enum": ["Video", "Audio"], "description": "Optional media category (default Video)." },
                            "output_format": { "type": "string", "description": "Optional output format (default mp4)." },
                            "quality": { "type": "string", "description": "Optional quality (default Best Quality)." },
                            "destination_path": { "type": "string", "description": "Optional explicit destination path." }
                        },
                        "required": ["url"]
                    }
                },
                {
                    "name": "gui_start_queue",
                    "description": "Click Start on the running Nusa Media Mux GUI to begin processing pending Queue items.",
                    "inputSchema": {
                        "type": "object",
                        "properties": {},
                        "additionalProperties": false
                    }
                },
                {
                    "name": "gui_queue_status",
                    "description": "Get the current Queue items, statuses, progress, and encoding state from the running Nusa Media Mux GUI.",
                    "inputSchema": {
                        "type": "object",
                        "properties": {},
                        "additionalProperties": false
                    }
                }
            ]
        })),
        "tools/call" => {
            let tool_name = params.get("name").and_then(|n| n.as_str()).unwrap_or("");
            let args = params.get("arguments").cloned().unwrap_or_else(|| json!({}));
            match call_tool(tool_name, &args) {
                Ok(text) => Ok(json!({
                    "content": [{ "type": "text", "text": text }],
                    "isError": false
                })),
                Err(err) => Ok(json!({
                    "content": [{ "type": "text", "text": err }],
                    "isError": true
                })),
            }
        }
        _ => Err((-32601, format!("Method not found: {method}"))),
    };

    Some(match result {
        Ok(res) => json!({ "jsonrpc": "2.0", "id": id, "result": res }),
        Err((code, msg)) => json!({
            "jsonrpc": "2.0",
            "id": id,
            "error": { "code": code, "message": msg }
        }),
    })
}

/// Executes a named MCP tool (`convert_media`, `youtube_probe`, `gui_*`, etc.) and returns JSON text.
fn call_tool(name: &str, args: &Value) -> Result<String, String> {
    let app_settings = settings::load_settings();
    let ffmpeg_bin = settings::resolve_ffmpeg_bin(&app_settings);

    match name {
        "detect_hardware_accel" => {
            let hw = output::detect_default_hw_accel(&ffmpeg_bin);
            Ok(json!({ "default_hw_accel": hw }).to_string())
        }
        "list_supported_formats" => {
            let fmt = args.get("format").and_then(|v| v.as_str()).unwrap_or("mp4");
            let v_codecs = output_video::video_encoders_for_format(fmt);
            let a_codecs = output_video::audio_encoders_for_format(fmt);
            Ok(json!({
                "photo_formats": ["jpg", "jpeg", "png", "ico", "webp", "bmp", "gif", "heif", "avif", "jxl", "tiff", "tga", "dds", "ktx", "ktx2"],
                "audio_formats": ["mp3", "m4a", "aac", "wav", "flac", "ogg", "opus", "ac3", "amr"],
                "video_formats": ["mp4", "mov", "mpg", "3gp", "avi", "wmv", "mkv", "webm", "flv", "ts", "mts", "rmvb", "m4v", "ogv", "vob"],
                "queried_format": fmt,
                "compatible_video_encoders": v_codecs,
                "compatible_audio_encoders": a_codecs
            })
            .to_string())
        }
        "get_settings" => Ok(json!({
            "output_same_as_source": app_settings.output_same_as_source,
            "custom_output_dir": app_settings.custom_output_dir.as_str(),
            "ffmpeg_path": app_settings.ffmpeg_path.as_str(),
            "ytdlp_path": app_settings.ytdlp_path.as_str(),
            "vocal_remover_engine": app_settings.vocal_remover_engine.as_str(),
            "audio_separator_path": app_settings.audio_separator_path.as_str(),
            "Enable_MCP_Server": app_settings.enable_mcp_server
        })
        .to_string()),
        "convert_media" => {
            let source = args
                .get("source_path")
                .and_then(|v| v.as_str())
                .ok_or("Missing source_path")?;
            let kind = args
                .get("media_kind")
                .and_then(|v| v.as_str())
                .unwrap_or("Video");
            let fmt = args
                .get("output_format")
                .and_then(|v| v.as_str())
                .unwrap_or("mp4");
            let default_hw = output::detect_default_hw_accel(&ffmpeg_bin);

            let mut cfg = match kind {
                "Photo" => output_photo::default_photo_config(source, default_hw),
                "Audio" => output_audio::default_audio_config(source, default_hw),
                _ => output_video::default_video_config(source, default_hw),
            };
            cfg.output_format = fmt.into();

            if let Some(ve) = args.get("video_encoder").and_then(|v| v.as_str()) {
                cfg.video_encoder = ve.into();
            }
            if let Some(ae) = args.get("audio_encoder").and_then(|v| v.as_str()) {
                cfg.audio_encoder = ae.into();
            }
            if let Some(res) = args.get("resolution").and_then(|v| v.as_str()) {
                cfg.resolution = res.into();
            }
            if let Some(ar) = args.get("aspect_ratio").and_then(|v| v.as_str()) {
                cfg.aspect_ratio = ar.into();
            }
            if kind == "Video" {
                output_video::apply_format_compatibility(&mut cfg, default_hw);
            }

            let dest = args
                .get("destination_path")
                .and_then(|v| v.as_str())
                .filter(|s| !s.trim().is_empty())
                .map(ToString::to_string)
                .unwrap_or_else(|| output::resolve_output_path(&cfg, &app_settings, &[]));

            let ff_args = output::build_ffmpeg_args(source, &dest, &cfg);
            let out = Command::new(&ffmpeg_bin)
                .args(&ff_args)
                .output()
                .map_err(|e| format!("Failed to run {ffmpeg_bin}: {e}"))?;

            if out.status.success() {
                Ok(json!({
                    "status": "Done",
                    "destination_path": dest,
                    "ffmpeg_args": ff_args
                })
                .to_string())
            } else {
                let stderr = String::from_utf8_lossy(&out.stderr);
                Err(format!("FFmpeg failed: {}", stderr.lines().last().unwrap_or("unknown error")))
            }
        }
        "youtube_probe" => {
            let url = args.get("url").and_then(|v| v.as_str()).ok_or("Missing url")?;
            let probe = output_youtube::probe_youtube(url, &app_settings)?;
            Ok(json!({
                "url": probe.url,
                "title": probe.title,
                "channel": probe.channel,
                "duration": probe.duration,
                "thumbnail_url": probe.thumbnail_url,
                "video_qualities": probe.video_qualities,
                "audio_qualities": probe.audio_qualities
            })
            .to_string())
        }
        "youtube_download" => {
            let url = args.get("url").and_then(|v| v.as_str()).ok_or("Missing url")?;
            let kind = args.get("media_kind").and_then(|v| v.as_str()).unwrap_or("Video");
            let fmt = args.get("output_format").and_then(|v| v.as_str()).unwrap_or("mp4");
            let quality = args.get("quality").and_then(|v| v.as_str()).unwrap_or("Best Quality");
            let probe = output_youtube::probe_youtube(url, &app_settings)?;
            let mut cfg = output_youtube::default_youtube_config(url, &probe.title, &app_settings);
            cfg.media_kind = kind.into();
            cfg.output_format = fmt.into();
            let dest = args
                .get("destination_path")
                .and_then(|v| v.as_str())
                .filter(|s| !s.trim().is_empty())
                .map(ToString::to_string)
                .unwrap_or_else(|| {
                    output_youtube::resolve_youtube_destination(&probe.title, fmt, &app_settings, &[])
                });
            let dl_args = output_youtube::build_ytdlp_download_args(url, &dest, &cfg, quality, &app_settings);
            let ytdlp_bin = settings::resolve_ytdlp_bin(&app_settings);
            let out = Command::new(&ytdlp_bin)
                .args(&dl_args)
                .output()
                .map_err(|e| format!("Failed to run {ytdlp_bin}: {e}"))?;
            if out.status.success() {
                Ok(json!({
                    "status": "Done",
                    "title": probe.title,
                    "destination_path": dest
                })
                .to_string())
            } else {
                let stderr = String::from_utf8_lossy(&out.stderr);
                Err(format!("YT-DLP failed: {}", stderr.lines().last().unwrap_or("unknown error")))
            }
        }
        "gui_add_youtube" => {
            let url = args.get("url").and_then(|v| v.as_str()).ok_or("Missing url")?;
            let resp = send_gui_ipc(json!({
                "cmd": "gui_add_youtube",
                "url": url,
                "media_kind": args.get("media_kind").and_then(|v| v.as_str()).unwrap_or("Video"),
                "output_format": args.get("output_format").and_then(|v| v.as_str()).unwrap_or("mp4"),
                "quality": args.get("quality").and_then(|v| v.as_str()).unwrap_or("Best Quality"),
                "destination_path": args.get("destination_path").and_then(|v| v.as_str()).unwrap_or("")
            }))?;
            Ok(resp.to_string())
        }
        "gui_start_queue" => {
            let resp = send_gui_ipc(json!({ "cmd": "gui_start_queue" }))?;
            Ok(resp.to_string())
        }
        "gui_queue_status" => {
            let resp = send_gui_ipc(json!({ "cmd": "gui_queue_status" }))?;
            Ok(resp.to_string())
        }
        _ => Err(format!("Unknown tool: {name}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mcp_initialize_and_tools_list_work() {
        let init_req = json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "initialize",
            "params": {}
        });
        let init_resp = handle_jsonrpc(&init_req).expect("response");
        assert_eq!(init_resp["result"]["serverInfo"]["name"], "nusa-media-mux-mcp");

        let list_req = json!({
            "jsonrpc": "2.0",
            "id": 2,
            "method": "tools/list",
            "params": {}
        });
        let list_resp = handle_jsonrpc(&list_req).expect("response");
        let tools = list_resp["result"]["tools"].as_array().expect("tools array");
        assert!(tools.iter().any(|t| t["name"] == "convert_media"));
        assert!(tools.iter().any(|t| t["name"] == "detect_hardware_accel"));
    }
}
