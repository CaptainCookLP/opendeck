//! AMD ueber den Kernel (sysfs), NVIDIA ueber die Bibliothek des Treibers (NVML).
//! Intel stellt unter Linux keinen Gesamtwert ohne Root-Rechte bereit.

use nvml_wrapper::Nvml;
use std::path::{Path, PathBuf};

pub struct Gpu {
    amd: Vec<PathBuf>,
    nvidia: Option<Nvml>,
}

impl Gpu {
    pub fn open() -> Self {
        Gpu {
            amd: amd_files(Path::new("/sys/class/drm")),
            nvidia: Nvml::init().ok(),
        }
    }

    pub fn usage(&mut self) -> Option<f32> {
        let amd = self.amd.iter().filter_map(|f| read_percent(f));
        let nvidia = self.nvidia.iter().flat_map(|n| {
            (0..n.device_count().unwrap_or(0)).filter_map(|i| {
                let rates = n.device_by_index(i).ok()?.utilization_rates().ok()?;
                Some(rates.gpu as f32)
            })
        });
        amd.chain(nvidia).reduce(f32::max)
    }
}

fn amd_files(drm: &Path) -> Vec<PathBuf> {
    std::fs::read_dir(drm)
        .into_iter()
        .flatten()
        .flatten()
        // nur card0, nicht die Anschluesse (card0-DP-1), die auf dieselbe Karte zeigen
        .filter(|e| !e.file_name().to_string_lossy().contains('-'))
        .map(|e| e.path().join("device/gpu_busy_percent"))
        .filter(|f| f.is_file())
        .collect()
}

fn read_percent(file: &Path) -> Option<f32> {
    std::fs::read_to_string(file).ok()?.trim().parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn takes_the_busiest_amd_card() {
        let drm = std::env::temp_dir().join(format!("infoscreen_drm_{}", std::process::id()));
        for (card, value) in [("card0", "7\n"), ("card1", "42\n"), ("card1-DP-1", "99\n")] {
            let dir = drm.join(card).join("device");
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(dir.join("gpu_busy_percent"), value).unwrap();
        }
        let mut gpu = Gpu {
            amd: amd_files(&drm),
            nvidia: None,
        };
        assert_eq!(gpu.usage(), Some(42.0));
        std::fs::remove_dir_all(&drm).unwrap();
        assert_eq!(gpu.usage(), None);
    }
}
