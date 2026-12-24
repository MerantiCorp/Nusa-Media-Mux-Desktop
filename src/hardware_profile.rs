/*
 * Nusa Media Mux — Desktop Media Transcoder, YouTube Downloader, EXIF Inspector,
 * and Karaoke Vocal/Instrument Stem Separator.
 * by PT. Meranti Corporation
 * https://github.com/MerantiCorp/Nusa-Media-Nux-Desktop/
 * 
 * PolyForm Noncommercial License 1.0.0
 * https://polyformproject.org/licenses/noncommercial/1.0.0
 */

//! Hardware acceleration detection and audio-separation profile recommendation.
//!
//! Evaluates NVIDIA CUDA (`nvidia-smi`), AMD ROCm/DirectML, Intel Arc/XPU,
//! Apple Silicon MPS, and CPU capabilities when Vocal Remover is enabled,
//! recommending an optimal model and segment size to prevent VRAM/TDR bottlenecks.

use std::process::Command;

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

use crate::logviewer::{LogSource, LogStore};

/// Fast ONNX MDX-Net vocal/instrumental separation model identifier.
pub const MODEL_FAST_ID: &str = "UVR-MDX-NET-Inst_HQ_3.onnx";
/// High-quality BS-Roformer checkpoint model identifier (requires >= 4 GB VRAM in GPU mode).
pub const MODEL_ULTRA_ID: &str = "model_bs_roformer_ep_317_sdr_12.9755.ckpt";

/// Ordered model list for `MDX-NET (Fast)` (`mdx-net`).
/* pub const MDX_NET_MODELS: &[&str] = &[
    "UVR-MDX-NET_Main_406.onnx",
    "UVR-MDX-NET-Inst_HQ_3.onnx",
    "UVR-MDX-NET-Inst_HQ_4.onnx",
    "UVR-MDX-NET-Inst_HQ_5.onnx",
    "UVR-MDX-NET-Inst_full_292.onnx",
    "Kim_Vocal_2.onnx",
    "UVR_MDXNET_KARA_2.onnx",
    "Reverb_HQ_By_FoxJoy.onnx",
]; */

/// Ordered model list for `MDXC / Roformer (Ultra High Quality)` (`mdxc`).
pub const MDXC_MODELS: &[&str] = &["model_bs_roformer_ep_317_sdr_12.9755.ckpt"];

/// Ordered model list for `Demucs` (`demucs`).
pub const DEMUCS_MODELS: &[&str] = &["htdemucs_ft.yaml", "htdemucs_6s.yaml"];

/// Ordered model list for `VR Arch` (`vr`).
pub const VR_ARCH_MODELS: &[&str] = &[
    "UVR-DeEcho-DeReverb.pth",
    "UVR-DeNoise.pth",
    "5_HP-Karaoke-UVR.pth",
];

/// All supported separation model filenames across all 4 engines.
pub const ALL_MODELS: &[&str] = &[
    "UVR-MDX-NET_Main_406.onnx",
    "UVR-MDX-NET-Inst_HQ_3.onnx",
    "UVR-MDX-NET-Inst_HQ_4.onnx",
    "UVR-MDX-NET-Inst_HQ_5.onnx",
    "UVR-MDX-NET-Inst_full_292.onnx",
    "Kim_Vocal_2.onnx",
    "UVR_MDXNET_KARA_2.onnx",
    "Reverb_HQ_By_FoxJoy.onnx",
    "model_bs_roformer_ep_317_sdr_12.9755.ckpt",
    "htdemucs_ft.yaml",
    "htdemucs_6s.yaml",
    "UVR-DeEcho-DeReverb.pth",
    "UVR-DeNoise.pth",
    "5_HP-Karaoke-UVR.pth",
];

/// Returns the ordered model filenames available for the given Vocal Remover Engine label or INI key.
/* pub fn models_for_engine(engine_val: &str) -> &'static [&'static str] {
    let low = engine_val.trim().to_ascii_lowercase();
    if low == "mdxc" || low.starts_with("mdxc") || low.contains("roformer") {
        MDXC_MODELS
    } else if low == "demucs" {
        DEMUCS_MODELS
    } else if low == "vr" || low.starts_with("vr ") {
        VR_ARCH_MODELS
    } else {
        MDX_NET_MODELS
    }
} */

/// Returns the UI Vocal Remover Engine label corresponding to a model filename.
pub fn engine_label_for_model(model_id: &str) -> &'static str {
    let id = model_label_to_id(model_id);
    if MDXC_MODELS.contains(&id) || id.ends_with(".ckpt") {
        "MDXC / Roformer (Ultra High Quality)"
    } else if DEMUCS_MODELS.contains(&id) || id.ends_with(".yaml") {
        "Demucs"
    } else if VR_ARCH_MODELS.contains(&id) || id.ends_with(".pth") {
        "VR Arch"
    } else {
        "MDX-NET (Fast)"
    }
}

/// Extracts the canonical model filename/ID from a UI model label or `settings.ini` value.
pub fn model_label_to_id(val: &str) -> &'static str {
    let trimmed = val.trim();
    for &m in ALL_MODELS {
        if trimmed.eq_ignore_ascii_case(m) || trimmed.contains(m) {
            return m;
        }
    }
    if trimmed.eq_ignore_ascii_case("ultra") {
        MODEL_ULTRA_ID
    } else {
        MODEL_FAST_ID
    }
}

/// Converts a raw model filename/ID into its canonical UI dropdown value.
pub fn model_id_to_label(val: &str) -> &'static str {
    model_label_to_id(val)
}

/// Returns the recommended default segment size (or window size) for `model_id` given GPU/CPU mode and VRAM.
pub fn recommended_segment_size_for_model(model_id: &str, is_gpu: bool, vram_mb: u64) -> u32 {
    let id = model_label_to_id(model_id);
    if id.ends_with(".ckpt") {
        // MDXC / Roformer uses built-in YAML segment size without CLI override
        256
    } else if id.ends_with(".yaml") {
        // Demucs: segment size in seconds
        if !is_gpu {
            8
        } else if vram_mb <= 2048 {
            4
        } else if vram_mb < 6144 {
            8
        } else {
            10
        }
    } else if id.ends_with(".pth") {
        // VR Arch: window size (320, 512, 1024)
        if !is_gpu {
            512
        } else if vram_mb >= 6144 {
            320
        } else {
            512
        }
    } else {
        // MDX-NET (.onnx)
        if !is_gpu {
            256
        } else if vram_mb <= 2048 {
            128
        } else {
            256
        }
    }
}

/// Validates whether `seg` falls within the hardware-safe segment size range for `model_id`.
pub fn is_segment_size_valid_for_model(model_id: &str, seg: u32, is_gpu: bool, vram_mb: u64) -> bool {
    let id = model_label_to_id(model_id);
    if id.ends_with(".ckpt") {
        // MDXC / Roformer does not override segment size via CLI
        true
    } else if id.ends_with(".yaml") {
        if !is_gpu {
            seg == 8
        } else if vram_mb <= 2048 {
            seg == 4
        } else if vram_mb < 6144 {
            seg == 8
        } else {
            (10..=15).contains(&seg)
        }
    } else if id == "UVR-MDX-NET-Inst_HQ_5.onnx" || id == "UVR-MDX-NET-Inst_full_292.onnx" {
        if !is_gpu {
            seg == 256
        } else if vram_mb <= 2048 {
            seg == 64 || seg == 128
        } else if vram_mb < 6144 {
            (128..=256).contains(&seg)
        } else {
            (256..=512).contains(&seg)
        }
    } else if id.ends_with(".onnx") {
        if !is_gpu {
            seg == 256
        } else if vram_mb <= 2048 {
            seg == 128
        } else if vram_mb < 6144 {
            seg == 256
        } else {
            (256..=512).contains(&seg)
        }
    } else if id.ends_with(".pth") {
        if is_gpu && vram_mb <= 2048 {
            seg == 512 || seg == 1024
        } else {
            matches!(seg, 320 | 512 | 1024)
        }
    } else {
        seg >= 1
    }
}

/// Classified GPU vendor family used to choose the compute backend.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GpuVendor {
    Nvidia,
    Amd,
    IntelArc,
    IntelLegacyUhdHd,
    AppleSilicon,
    QualcommAdreno,
    ArmMaliImmortalis,
    SamsungXclipse,
    ImaginationPowerVr,
    Unknown,
}

#[allow(dead_code)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ComputeBackend {
    /// NVIDIA CUDA (x86_64 maupun ARM64 Blackwell/Grace-Blackwell)
    Cuda {
        device_name: String,
        current_vram_mb: u64,
        compute_cap: (u32, u32),
    },
    /// AMD ROCm (Linux dGPU/APU RDNA)
    Rocm {
        device_name: String,
        current_vram_mb: u64,
    },
    /// Intel XPU / OpenVINO (Intel Arc dGPU & Core Ultra Arc iGPU)
    IntelXpu {
        device_name: String,
        current_vram_mb: u64,
    },
    /// Windows DirectML (AMD dGPU/APU, Intel Arc, Qualcomm Adreno Windows on ARM)
    DirectMl {
        device_name: String,
        vendor: GpuVendor,
        current_vram_mb: u64,
    },
    /// macOS Apple Silicon (M1/M2/M3/M4 Metal MPS + CoreML)
    AppleMps {
        device_name: String,
    },
    /// Fallback CPU (Intel HD/UHD lawas, Mali/Immortalis/PowerVR/Xclipse Linux, atau tanpa GPU)
    Cpu {
        reason: String,
    },
}

impl ComputeBackend {
    pub fn is_gpu(&self) -> bool {
        !matches!(self, ComputeBackend::Cpu { .. })
    }

    pub fn device_summary(&self) -> String {
        match self {
            ComputeBackend::Cuda {
                device_name,
                current_vram_mb,
                compute_cap,
            } => format!(
                "{device_name} (CUDA sm_{}{}, {current_vram_mb} MB VRAM)",
                compute_cap.0, compute_cap.1
            ),
            ComputeBackend::Rocm {
                device_name,
                current_vram_mb,
            } => format!("{device_name} (ROCm, {current_vram_mb} MB VRAM)"),
            ComputeBackend::IntelXpu {
                device_name,
                current_vram_mb,
            } => format!("{device_name} (Intel XPU, {current_vram_mb} MB VRAM)"),
            ComputeBackend::DirectMl {
                device_name,
                current_vram_mb,
                ..
            } => format!("{device_name} (DirectML, {current_vram_mb} MB VRAM)"),
            ComputeBackend::AppleMps { device_name } => format!("{device_name} (Apple MPS)"),
            ComputeBackend::Cpu { reason } => format!("CPU Mode ({reason})"),
        }
    }
}

#[derive(Debug, Clone)]
pub struct SeparationProfile {
    pub backend: ComputeBackend,
    pub current_vram_mb: u64,
    pub recommended_model: String,
    pub segment_size: u32,
    #[allow(dead_code)]
    pub pip_index_hint: &'static str,
    pub env_overrides: Vec<(String, String)>,
}

fn log_profile_msg(log_store: Option<&LogStore>, msg: impl AsRef<str>) {
    if let Some(store) = log_store {
        store.append(LogSource::Separation, msg.as_ref());
    }
}

/// Evaluates the hardware separation profile ONLY when `enable_vocal_remover` is true.
/// Probes system GPU/CPU hardware and returns the recommended [`SeparationProfile`].
///
/// Returns `None` immediately when `enable_vocal_remover` is `false`.
pub fn detect_separation_profile(
    enable_vocal_remover: bool,
    user_enable_gpu: bool,
    log_store: Option<&LogStore>,
) -> Option<SeparationProfile> {
    if !enable_vocal_remover {
        return None;
    }

    let cpu_name = query_cpu_name(enable_vocal_remover).unwrap_or_else(|| "Unknown CPU".to_string());
    let adapters = enumerate_system_gpus(enable_vocal_remover);
    let detected_gpu_names = if adapters.is_empty() {
        "None detected".to_string()
    } else {
        adapters
            .iter()
            .map(|a| {
                if a.current_vram_mb > 0 {
                    format!("{} ({} MB)", a.name, a.current_vram_mb)
                } else {
                    a.name.clone()
                }
            })
            .collect::<Vec<_>>()
            .join(", ")
    };

    log_profile_msg(
        log_store,
        format!("Hardware Profile Check -> CPU: {cpu_name} | GPU(s): {detected_gpu_names}"),
    );

    // 1. Jika pengguna mematikan Hardware Acceleration (memilih mode CPU) di UI
    if !user_enable_gpu {
        let reason = "Hardware acceleration disabled (CPU mode selected)";
        log_profile_msg(log_store, format!("Separation Mode: CPU — {reason}"));
        return Some(cpu_fallback_profile(reason, 0));
    }

    // 2. macOS (Apple Silicon M-Series vs Intel Mac)
    #[cfg(target_os = "macos")]
    {
        #[cfg(target_arch = "aarch64")]
        {
            let chip = query_macos_chip_name(enable_vocal_remover)
                .unwrap_or_else(|| "Apple Silicon".to_string());
            log_profile_msg(
                log_store,
                format!("Separation Mode: GPU (Apple MPS) — Device: {chip}"),
            );
            return Some(SeparationProfile {
                backend: ComputeBackend::AppleMps { device_name: chip },
                current_vram_mb: 0,
                recommended_model: MODEL_FAST_ID.to_string(),
                segment_size: 256,
                pip_index_hint: "default-macos-arm64",
                env_overrides: vec![("PYTORCH_ENABLE_MPS_FALLBACK".into(), "1".into())],
            });
        }
        #[cfg(not(target_arch = "aarch64"))]
        {
            let reason = "macOS Intel tidak mendukung CUDA/MPS";
            log_profile_msg(log_store, format!("Separation Mode: CPU — {reason}"));
            return Some(cpu_fallback_profile(reason, 0));
        }
    }

    // 3. Cek GPU NVIDIA terlebih dahulu (hanya jika adapter NVIDIA terdeteksi & nvidia-smi tersedia)
    #[cfg(any(target_os = "windows", target_os = "linux"))]
    {
        let has_nvidia_adapter = adapters
            .iter()
            .any(|a| classify_gpu(&a.name) == GpuVendor::Nvidia);
        if has_nvidia_adapter && is_nvidia_smi_available(enable_vocal_remover) {
            if let Some((name, current_vram_mb, compute_cap)) =
                query_nvidia_gpu(enable_vocal_remover, has_nvidia_adapter)
            {
                if compute_cap.0 >= 5 {
                    let is_blackwell_or_newer = compute_cap.0 >= 10;
                    let is_turing_or_newer =
                        compute_cap.0 > 7 || (compute_cap.0 == 7 && compute_cap.1 >= 5);

                    let pip_hint = if cfg!(target_arch = "aarch64") || is_blackwell_or_newer {
                        "cu128"
                    } else if is_turing_or_newer {
                        "cu126"
                    } else {
                        "cu118"
                    };

                    log_profile_msg(
                        log_store,
                        format!(
                            "Separation Mode: GPU (NVIDIA CUDA {pip_hint}) — {name}, VRAM: {current_vram_mb} MB, Compute Capability: {}.{}",
                            compute_cap.0, compute_cap.1
                        ),
                    );

                    if current_vram_mb >= 4096 && is_turing_or_newer {
                        return Some(SeparationProfile {
                            backend: ComputeBackend::Cuda {
                                device_name: name,
                                current_vram_mb,
                                compute_cap,
                            },
                            current_vram_mb,
                            recommended_model: MODEL_ULTRA_ID.to_string(),
                            segment_size: 256,
                            pip_index_hint: pip_hint,
                            env_overrides: vec![],
                        });
                    } else {
                        let seg = recommended_segment_size_for_model(MODEL_FAST_ID, true, current_vram_mb);
                        return Some(SeparationProfile {
                            backend: ComputeBackend::Cuda {
                                device_name: name,
                                current_vram_mb,
                                compute_cap,
                            },
                            current_vram_mb,
                            recommended_model: MODEL_FAST_ID.to_string(),
                            segment_size: seg,
                            pip_index_hint: pip_hint,
                            env_overrides: vec![],
                        });
                    }
                }
            }
        }
    }

    // 4. Deteksi GPU Non-NVIDIA (AMD, Intel Arc, Intel HD/UHD, ARM SoC GPUs)
    #[cfg(any(target_os = "windows", target_os = "linux"))]
    {
        for adapter in adapters {
            match classify_gpu(&adapter.name) {
                GpuVendor::Nvidia => {
                    continue;
                }
                GpuVendor::Amd => {
                    if is_modern_amd_gpu(&adapter.name) {
                        #[cfg(target_os = "linux")]
                        {
                            log_profile_msg(
                                log_store,
                                format!(
                                    "Separation Mode: GPU (AMD ROCm) — {}, VRAM: {} MB",
                                    adapter.name, adapter.current_vram_mb
                                ),
                            );
                            return Some(SeparationProfile {
                                backend: ComputeBackend::Rocm {
                                    device_name: adapter.name,
                                    current_vram_mb: adapter.current_vram_mb,
                                },
                                current_vram_mb: adapter.current_vram_mb,
                                recommended_model: MODEL_FAST_ID.to_string(),
                                segment_size: 128,
                                pip_index_hint: "rocm6.2",
                                env_overrides: vec![],
                            });
                        }

                        #[cfg(target_os = "windows")]
                        {
                            log_profile_msg(
                                log_store,
                                format!(
                                    "Separation Mode: GPU (Windows DirectML AMD) — {}, VRAM: {} MB",
                                    adapter.name, adapter.current_vram_mb
                                ),
                            );
                            return Some(SeparationProfile {
                                backend: ComputeBackend::DirectMl {
                                    device_name: adapter.name,
                                    vendor: GpuVendor::Amd,
                                    current_vram_mb: adapter.current_vram_mb,
                                },
                                current_vram_mb: adapter.current_vram_mb,
                                recommended_model: MODEL_FAST_ID.to_string(),
                                segment_size: 128,
                                pip_index_hint: "directml",
                                env_overrides: vec![],
                            });
                        }
                    }
                }
                GpuVendor::IntelArc => {
                    #[cfg(target_os = "windows")]
                    {
                        log_profile_msg(
                            log_store,
                            format!(
                                "Separation Mode: GPU (Windows DirectML Intel Arc) — {}, VRAM: {} MB",
                                adapter.name, adapter.current_vram_mb
                            ),
                        );
                        return Some(SeparationProfile {
                            backend: ComputeBackend::DirectMl {
                                device_name: adapter.name,
                                vendor: GpuVendor::IntelArc,
                                current_vram_mb: adapter.current_vram_mb,
                            },
                            current_vram_mb: adapter.current_vram_mb,
                            recommended_model: MODEL_FAST_ID.to_string(),
                            segment_size: 128,
                            pip_index_hint: "directml",
                            env_overrides: vec![],
                        });
                    }

                    #[cfg(target_os = "linux")]
                    {
                        log_profile_msg(
                            log_store,
                            format!(
                                "Separation Mode: GPU (Intel XPU) — {}, VRAM: {} MB",
                                adapter.name, adapter.current_vram_mb
                            ),
                        );
                        return Some(SeparationProfile {
                            backend: ComputeBackend::IntelXpu {
                                device_name: adapter.name,
                                current_vram_mb: adapter.current_vram_mb,
                            },
                            current_vram_mb: adapter.current_vram_mb,
                            recommended_model: MODEL_FAST_ID.to_string(),
                            segment_size: 128,
                            pip_index_hint: "xpu",
                            env_overrides: vec![],
                        });
                    }
                }
                GpuVendor::IntelLegacyUhdHd => {
                    let reason = format!(
                        "iGPU {} dialihkan ke CPU demi stabilitas dan kecepatan",
                        adapter.name
                    );
                    log_profile_msg(log_store, format!("Separation Mode: CPU — {reason}"));
                    return Some(cpu_fallback_profile(&reason, adapter.current_vram_mb));
                }
                GpuVendor::QualcommAdreno => {
                    #[cfg(all(target_os = "windows", target_arch = "aarch64"))]
                    {
                        log_profile_msg(
                            log_store,
                            format!(
                                "Separation Mode: GPU (Windows DirectML Qualcomm Adreno) — {}",
                                adapter.name
                            ),
                        );
                        return Some(SeparationProfile {
                            backend: ComputeBackend::DirectMl {
                                device_name: adapter.name,
                                vendor: GpuVendor::QualcommAdreno,
                                current_vram_mb: adapter.current_vram_mb,
                            },
                            current_vram_mb: adapter.current_vram_mb,
                            recommended_model: MODEL_FAST_ID.to_string(),
                            segment_size: 128,
                            pip_index_hint: "directml",
                            env_overrides: vec![],
                        });
                    }

                    #[cfg(not(all(target_os = "windows", target_arch = "aarch64")))]
                    {
                        let reason = format!(
                            "GPU ARM {} tidak memiliki backend PyTorch/ORT di OS ini, beralih ke CPU",
                            adapter.name
                        );
                        log_profile_msg(log_store, format!("Separation Mode: CPU — {reason}"));
                        return Some(cpu_fallback_profile(&reason, adapter.current_vram_mb));
                    }
                }
                GpuVendor::ArmMaliImmortalis
                | GpuVendor::SamsungXclipse
                | GpuVendor::ImaginationPowerVr => {
                    let reason = format!(
                        "Chipset GPU ARM ({}) dialihkan otomatis ke mode CPU",
                        adapter.name
                    );
                    log_profile_msg(log_store, format!("Separation Mode: CPU — {reason}"));
                    return Some(cpu_fallback_profile(&reason, adapter.current_vram_mb));
                }
                GpuVendor::AppleSilicon | GpuVendor::Unknown => {}
            }
        }
    }

    // 5. Fallback terakhir jika tidak ada GPU yang dikenali
    let reason = "Tidak ditemukan GPU dengan akselerasi perangkat keras yang didukung";
    log_profile_msg(log_store, format!("Separation Mode: CPU — {reason}"));
    Some(cpu_fallback_profile(reason, 0))
}

fn cpu_fallback_profile(reason: &str, current_vram_mb: u64) -> SeparationProfile {
    SeparationProfile {
        backend: ComputeBackend::Cpu {
            reason: reason.to_string(),
        },
        current_vram_mb,
        recommended_model: MODEL_FAST_ID.to_string(),
        segment_size: 128,
        pip_index_hint: "cpu",
        env_overrides: vec![("CUDA_VISIBLE_DEVICES".into(), "-1".into())],
    }
}

struct RawGpuAdapter {
    name: String,
    current_vram_mb: u64,
}

/// Classifies a display adapter name into a [`GpuVendor`] variant.
pub fn classify_gpu(name: &str) -> GpuVendor {
    let lower = name.to_lowercase();
    if lower.contains("nvidia")
        || lower.contains("geforce")
        || lower.contains("rtx")
        || lower.contains("gtx")
        || lower.contains("quadro")
        || lower.contains("blackwell")
        || lower.contains("gb10")
        || lower.contains("tegra")
    {
        GpuVendor::Nvidia
    } else if lower.contains("amd") || lower.contains("radeon") {
        GpuVendor::Amd
    } else if lower.contains("intel") && lower.contains("arc") {
        GpuVendor::IntelArc
    } else if lower.contains("intel")
        && (lower.contains("hd graphics")
            || lower.contains("uhd graphics")
            || lower.contains("iris"))
    {
        GpuVendor::IntelLegacyUhdHd
    } else if lower.contains("adreno") || lower.contains("qualcomm") {
        GpuVendor::QualcommAdreno
    } else if lower.contains("mali") || lower.contains("immortalis") {
        GpuVendor::ArmMaliImmortalis
    } else if lower.contains("xclipse") {
        GpuVendor::SamsungXclipse
    } else if lower.contains("powervr") || lower.contains("imagination") {
        GpuVendor::ImaginationPowerVr
    } else if lower.contains("apple") {
        GpuVendor::AppleSilicon
    } else {
        GpuVendor::Unknown
    }
}

/// Returns `true` if the AMD GPU name corresponds to a modern RDNA dGPU or APU.
pub fn is_modern_amd_gpu(name: &str) -> bool {
    let lower = name.to_lowercase();
    lower.contains("rx ")
        || lower.contains("660m")
        || lower.contains("680m")
        || lower.contains("760m")
        || lower.contains("780m")
        || lower.contains("880m")
        || lower.contains("890m")
        || lower.contains("pro w")
}

/// Checks whether `nvidia-smi` is installed and callable (only when Vocal Remover is enabled).
fn is_nvidia_smi_available(enable_vocal_remover: bool) -> bool {
    if !enable_vocal_remover {
        return false;
    }
    let mut cmd = Command::new("nvidia-smi");
    cmd.arg("--version");
    #[cfg(target_os = "windows")]
    cmd.creation_flags(0x08000000); // CREATE_NO_WINDOW
    cmd.output().map(|o| o.status.success()).unwrap_or(false)
}

/// Queries NVIDIA GPU name, total VRAM (MB), and compute capability via `nvidia-smi`.
fn query_nvidia_gpu(
    enable_vocal_remover: bool,
    has_nvidia_adapter: bool,
) -> Option<(String, u64, (u32, u32))> {
    if !enable_vocal_remover || !has_nvidia_adapter || !is_nvidia_smi_available(enable_vocal_remover)
    {
        return None;
    }
    let mut cmd = Command::new("nvidia-smi");
    cmd.args([
        "--query-gpu=name,memory.total,compute_cap",
        "--format=csv,noheader,nounits",
    ]);
    #[cfg(target_os = "windows")]
    cmd.creation_flags(0x08000000); // CREATE_NO_WINDOW

    let output = cmd.output().ok()?;
    if !output.status.success() {
        return None;
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    let first_line = stdout.lines().next()?.trim();
    let mut parts = first_line.split(',');

    let name = parts.next()?.trim().to_string();
    let current_vram_mb: u64 = parts.next()?.trim().parse().ok()?;
    let cap_str = parts.next()?.trim();
    let mut cap_parts = cap_str.split('.');
    let major: u32 = cap_parts.next()?.parse().ok()?;
    let minor: u32 = cap_parts.next().unwrap_or("0").parse().ok()?;

    Some((name, current_vram_mb, (major, minor)))
}

/// Queries the host CPU model name for logging and diagnostics.
fn query_cpu_name(enable_vocal_remover: bool) -> Option<String> {
    if !enable_vocal_remover {
        return None;
    }
    #[cfg(target_os = "windows")]
    {
        let mut cmd = Command::new("powershell");
        cmd.args([
            "-NoProfile",
            "-Command",
            "(Get-CimInstance Win32_Processor | Select-Object -First 1).Name",
        ]);
        cmd.creation_flags(0x08000000); // CREATE_NO_WINDOW
        let out = cmd.output().ok()?;
        let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
        if !s.is_empty() {
            return Some(s);
        }
        std::env::var("PROCESSOR_IDENTIFIER").ok()
    }
    #[cfg(target_os = "linux")]
    {
        if let Ok(cpuinfo) = std::fs::read_to_string("/proc/cpuinfo") {
            for line in cpuinfo.lines() {
                if let Some((k, v)) = line.split_once(':') {
                    if k.trim() == "model name" || k.trim() == "Model" {
                        return Some(v.trim().to_string());
                    }
                }
            }
        }
        None
    }
    #[cfg(target_os = "macos")]
    {
        query_macos_chip_name(enable_vocal_remover)
    }
    #[cfg(not(any(target_os = "windows", target_os = "linux", target_os = "macos")))]
    {
        let out = Command::new("sysctl").args(["-n", "hw.model"]).output().ok()?;
        if !out.status.success() {
            return None;
        }
        let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
        if s.is_empty() { None } else { Some(s) }
    }
}

/// Enumerates installed display adapters on Windows via `Get-CimInstance Win32_VideoController`.
#[cfg(target_os = "windows")]
fn enumerate_system_gpus(enable_vocal_remover: bool) -> Vec<RawGpuAdapter> {
    if !enable_vocal_remover {
        return Vec::new();
    }
    let mut cmd = Command::new("powershell");
    cmd.args([
        "-NoProfile",
        "-Command",
        "Get-CimInstance Win32_VideoController | ForEach-Object { \"$($_.Name)|$($_.AdapterRAM)\" }",
    ]);
    cmd.creation_flags(0x08000000); // CREATE_NO_WINDOW

    let mut list = Vec::new();
    if let Ok(out) = cmd.output() {
        let text = String::from_utf8_lossy(&out.stdout);
        for line in text.lines() {
            let parts: Vec<&str> = line.trim().split('|').collect();
            if parts.len() == 2 {
                let name = parts[0].trim().to_string();
                let bytes: u64 = parts[1].trim().parse().unwrap_or(0);
                list.push(RawGpuAdapter {
                    name,
                    current_vram_mb: bytes / (1024 * 1024),
                });
            }
        }
    }
    list
}

#[cfg(target_os = "linux")]
fn enumerate_system_gpus(enable_vocal_remover: bool) -> Vec<RawGpuAdapter> {
    if !enable_vocal_remover {
        return Vec::new();
    }
    let mut list = Vec::new();
    if let Ok(out) = Command::new("lspci").output() {
        let text = String::from_utf8_lossy(&out.stdout);
        for line in text.lines() {
            if line.contains("VGA compatible controller")
                || line.contains("3D controller")
                || line.contains("Display controller")
            {
                if let Some((_, desc)) = line.split_once(": ") {
                    list.push(RawGpuAdapter {
                        name: desc.trim().to_string(),
                        current_vram_mb: 0,
                    });
                }
            }
        }
    }
    if let Ok(model_bytes) = std::fs::read_to_string("/sys/firmware/devicetree/base/compatible") {
        list.push(RawGpuAdapter {
            name: model_bytes.replace('\0', " "),
            current_vram_mb: 0,
        });
    }
    list
}

#[cfg(target_os = "macos")]
fn enumerate_system_gpus(_enable_vocal_remover: bool) -> Vec<RawGpuAdapter> {
    Vec::new()
}

#[cfg(not(any(target_os = "windows", target_os = "linux", target_os = "macos")))]
fn enumerate_system_gpus(enable_vocal_remover: bool) -> Vec<RawGpuAdapter> {
    if !enable_vocal_remover {
        return Vec::new();
    }
    let mut list = Vec::new();
    if let Ok(out) = Command::new("lspci").output() {
        let text = String::from_utf8_lossy(&out.stdout);
        for line in text.lines() {
            if line.contains("VGA compatible controller")
                || line.contains("3D controller")
                || line.contains("Display controller")
            {
                if let Some((_, desc)) = line.split_once(": ") {
                    list.push(RawGpuAdapter {
                        name: desc.trim().to_string(),
                        current_vram_mb: 0,
                    });
                }
            }
        }
    }
    list
}

#[cfg(target_os = "macos")]
fn query_macos_chip_name(enable_vocal_remover: bool) -> Option<String> {
    if !enable_vocal_remover {
        return None;
    }
    let out = Command::new("sysctl")
        .args(["-n", "machdep.cpu.brand_string"])
        .output()
        .ok()?;
    Some(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn profile_disabled_when_vocal_remover_off() {
        assert!(detect_separation_profile(false, true, None).is_none());
    }

    #[test]
    fn gpu_classification_and_model_mapping_work() {
        assert_eq!(classify_gpu("NVIDIA GeForce RTX 4060"), GpuVendor::Nvidia);
        assert_eq!(classify_gpu("Intel(R) UHD Graphics 620"), GpuVendor::IntelLegacyUhdHd);
        assert_eq!(classify_gpu("Intel(R) Arc(TM) A770 Graphics"), GpuVendor::IntelArc);
        assert!(is_modern_amd_gpu("AMD Radeon RX 7800 XT"));
        assert_eq!(model_label_to_id("Fast (Low VRAM) - UVR-MDX-NET-Inst_HQ_3.onnx"), MODEL_FAST_ID);
        assert_eq!(model_label_to_id(MODEL_ULTRA_ID), MODEL_ULTRA_ID);
        assert_eq!(model_id_to_label(MODEL_ULTRA_ID), MODEL_ULTRA_ID);
        // assert_eq!(models_for_engine("mdx-net").len(), 8);
        // assert_eq!(models_for_engine("mdxc"), &["model_bs_roformer_ep_317_sdr_12.9755.ckpt"]);
        // assert_eq!(models_for_engine("demucs"), &["htdemucs_ft.yaml", "htdemucs_6s.yaml"]);
        // assert_eq!(models_for_engine("vr").len(), 3);
        assert!(is_segment_size_valid_for_model("UVR-MDX-NET-Inst_HQ_5.onnx", 64, true, 2048));
        assert!(!is_segment_size_valid_for_model("UVR-MDX-NET-Inst_HQ_3.onnx", 64, true, 2048));
        assert!(is_segment_size_valid_for_model("htdemucs_ft.yaml", 12, true, 8192));
        assert!(!is_segment_size_valid_for_model("htdemucs_ft.yaml", 256, true, 8192));
    }
}
