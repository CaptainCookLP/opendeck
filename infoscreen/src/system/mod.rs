//! Auslastung von CPU, RAM und GPU. Gemessen wird in einem eigenen Thread und nur, solange
//! ein Drehregler sichtbar ist.

mod gpu;

use std::sync::{Arc, Mutex};
use std::time::Duration;
use sysinfo::System;

const INTERVAL: Duration = Duration::from_secs(1);

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sample {
    pub cpu: Option<f32>,
    /// (belegt, gesamt) in Byte
    pub ram: Option<(u64, u64)>,
    /// `None` = noch nicht gemessen, `Some(None)` = laesst sich nicht auslesen
    pub gpu: Option<Option<f32>>,
}

/// Was gerade gebraucht wird. Die GPU ist getrennt, weil die Abfrage eine schlafende Karte wecken kann.
#[derive(Clone, Copy, Default)]
struct Wanted {
    system: bool,
    gpu: bool,
}

pub struct Monitor {
    wanted: Arc<Mutex<Wanted>>,
    sample: Arc<Mutex<Sample>>,
    thread: std::thread::Thread,
}

impl Monitor {
    pub fn start() -> Self {
        let wanted = Arc::new(Mutex::new(Wanted::default()));
        let sample = Arc::new(Mutex::new(Sample::default()));
        let (w, s) = (wanted.clone(), sample.clone());
        let handle = std::thread::spawn(move || run(&w, &s));
        Monitor {
            wanted,
            sample,
            thread: handle.thread().clone(),
        }
    }

    pub fn want(&self, system: bool, gpu: bool) {
        let mut w = self.wanted.lock().unwrap();
        let started = (system && !w.system) || (gpu && !w.gpu);
        *w = Wanted { system, gpu };
        drop(w);
        if started {
            self.thread.unpark();
        }
    }

    pub fn sample(&self) -> Sample {
        *self.sample.lock().unwrap()
    }
}

fn run(wanted: &Mutex<Wanted>, out: &Mutex<Sample>) {
    let mut sys = System::new().expect("Windows und Linux werden unterstuetzt");
    let mut gpu: Option<gpu::Gpu> = None;
    let mut measured_cpu = false;
    loop {
        let w = *wanted.lock().unwrap();
        if !w.system && !w.gpu {
            *out.lock().unwrap() = Sample::default();
            measured_cpu = false;
            std::thread::park();
            continue;
        }
        let mut s = Sample::default();
        if w.system {
            if !measured_cpu {
                // Die Auslastung ergibt sich aus zwei Messungen.
                sys.refresh_cpu_usage();
                std::thread::sleep(sysinfo::MINIMUM_CPU_UPDATE_INTERVAL);
                measured_cpu = true;
            }
            sys.refresh_cpu_usage();
            sys.refresh_memory();
            s.cpu = Some(sys.global_cpu_usage().clamp(0.0, 100.0));
            let total = sys.total_memory();
            if total > 0 {
                s.ram = Some((total.saturating_sub(sys.available_memory()), total));
            }
        }
        if w.gpu {
            let g = gpu.get_or_insert_with(gpu::Gpu::open);
            s.gpu = Some(g.usage().map(|p| p.clamp(0.0, 100.0)));
        }
        *out.lock().unwrap() = s;
        std::thread::park_timeout(INTERVAL);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Instant;

    #[test]
    fn measures_cpu_and_ram_only_while_wanted() {
        let m = Monitor::start();
        assert_eq!(m.sample(), Sample::default());
        m.want(true, false);
        let start = Instant::now();
        while m.sample().cpu.is_none() {
            assert!(start.elapsed() < Duration::from_secs(20));
            std::thread::sleep(Duration::from_millis(20));
        }
        let s = m.sample();
        let (used, total) = s.ram.unwrap();
        assert!(used > 0 && used <= total);
        assert_eq!(s.gpu, None);
    }
}
