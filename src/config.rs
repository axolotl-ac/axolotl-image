use application::images::Limits;
use std::{net::SocketAddr, path::PathBuf};
#[derive(Clone)]
pub struct Settings {
    pub bind: SocketAddr,
    pub limits: Limits,
    pub worker: PathBuf,
    pub temp_root: PathBuf,
}
impl Settings {
    pub fn from_environment() -> anyhow::Result<Self> {
        let mut limits = Limits::default();
        macro_rules! setting {
            ($field:ident,$name:literal) => {
                if let Ok(value) = std::env::var($name)
                    .or_else(|_| std::env::var($name.replacen("AXOLOTL_", "HIRUNE_", 1)))
                {
                    limits.$field = value
                        .parse()
                        .map_err(|_| anyhow::anyhow!(concat!("invalid ", $name)))?
                }
            };
        }
        setting!(source_bytes, "AXOLOTL_SOURCE_BYTES");
        setting!(request_bytes, "AXOLOTL_REQUEST_BYTES");
        setting!(recipe_bytes, "AXOLOTL_RECIPE_BYTES");
        setting!(input_dimension, "AXOLOTL_INPUT_DIMENSION");
        setting!(canvas_pixels, "AXOLOTL_CANVAS_PIXELS");
        setting!(frames, "AXOLOTL_FRAMES");
        setting!(total_frame_pixels, "AXOLOTL_TOTAL_FRAME_PIXELS");
        setting!(decoded_bytes, "AXOLOTL_DECODED_BYTES");
        setting!(working_bytes, "AXOLOTL_WORKING_BYTES");
        setting!(duration_ms, "AXOLOTL_DURATION_MS");
        setting!(outputs, "AXOLOTL_OUTPUTS");
        setting!(output_bytes, "AXOLOTL_OUTPUT_BYTES");
        setting!(output_dimension, "AXOLOTL_OUTPUT_DIMENSION");
        setting!(concurrency, "AXOLOTL_CONCURRENCY");
        setting!(deadline_ms, "AXOLOTL_DEADLINE_MS");
        setting!(idle_ms, "AXOLOTL_IDLE_MS");
        setting!(child_memory_bytes, "AXOLOTL_CHILD_MEMORY_BYTES");
        setting!(child_cpu_seconds, "AXOLOTL_CHILD_CPU_SECONDS");
        limits.validate()?;
        let worker = std::env::var_os("AXOLOTL_WORKER")
            .or_else(|| std::env::var_os("HIRUNE_WORKER"))
            .map(PathBuf::from)
            .unwrap_or(std::env::current_exe()?.with_file_name(if cfg!(windows) {
                "image_worker.exe"
            } else {
                "image_worker"
            }));
        let temp_root = std::env::var_os("AXOLOTL_TEMP_ROOT")
            .or_else(|| std::env::var_os("HIRUNE_TEMP_ROOT"))
            .map(PathBuf::from)
            .unwrap_or_else(std::env::temp_dir);
        Ok(Self {
            bind: std::env::var("AXOLOTL_BIND")
                .or_else(|_| std::env::var("HIRUNE_BIND"))
                .unwrap_or_else(|_| "0.0.0.0:8080".into())
                .parse()?,
            limits,
            worker,
            temp_root,
        })
    }
}
