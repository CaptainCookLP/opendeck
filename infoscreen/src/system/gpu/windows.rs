//! Leistungsindikatoren von Windows, dieselbe Quelle wie im Task-Manager. Funktioniert mit
//! NVIDIA, AMD und Intel (WDDM 2.0, ab Windows 10 1709).

use std::collections::HashMap;
use windows::core::{w, PCWSTR};
use windows::Win32::System::Performance::{
    PdhAddEnglishCounterW, PdhCloseQuery, PdhCollectQueryData, PdhGetFormattedCounterArrayW,
    PdhOpenQueryW, PDH_CSTATUS_NEW_DATA, PDH_CSTATUS_VALID_DATA, PDH_FMT_COUNTERVALUE_ITEM_W,
    PDH_FMT_DOUBLE, PDH_HCOUNTER, PDH_HQUERY, PDH_MORE_DATA,
};

pub struct Gpu(Option<Query>);

impl Gpu {
    pub fn open() -> Self {
        Gpu(Query::open(w!(r"\GPU Engine(*)\Utilization Percentage")))
    }

    pub fn usage(&mut self) -> Option<f32> {
        busiest_engine(&self.0.as_ref()?.read()?)
    }
}

/// Jede Instanz ist ein Prozess auf einer Einheit der GPU, z. B.
/// `pid_4711_luid_0x00000000_0x0000D1F2_phys_0_eng_0_engtype_3D`. Wie der Task-Manager:
/// Prozesse je Einheit addieren, dann die am staerksten ausgelastete Einheit nehmen.
fn busiest_engine(items: &[(String, f64)]) -> Option<f32> {
    let mut engines: HashMap<&str, f64> = HashMap::new();
    for (name, value) in items {
        let engine = name.find("luid_").map_or(name.as_str(), |i| &name[i..]);
        *engines.entry(engine).or_default() += value;
    }
    engines.into_values().reduce(f64::max).map(|v| v as f32)
}

struct Query {
    query: PDH_HQUERY,
    counter: PDH_HCOUNTER,
}

impl Query {
    fn open(path: PCWSTR) -> Option<Self> {
        let mut q = Query {
            query: PDH_HQUERY::default(),
            counter: PDH_HCOUNTER::default(),
        };
        // SAFETY: Die Zeiger gelten fuer die Dauer der Aufrufe; Drop schliesst die Abfrage.
        unsafe {
            if PdhOpenQueryW(PCWSTR::null(), 0, &mut q.query) != 0 {
                return None;
            }
            if PdhAddEnglishCounterW(q.query, path, 0, &mut q.counter) != 0 {
                return None;
            }
            // Prozentwerte ergeben sich aus zwei Messungen, das hier ist die erste.
            PdhCollectQueryData(q.query);
        }
        std::thread::sleep(std::time::Duration::from_millis(200));
        Some(q)
    }

    /// Neue Messung: (Instanz, Wert) fuer alle Instanzen mit gueltigem Wert.
    fn read(&self) -> Option<Vec<(String, f64)>> {
        // SAFETY: Der Puffer hat die von PDH verlangte Groesse und die Ausrichtung der Eintraege.
        // Die Namen zeigen in diesen Puffer und werden vor dessen Freigabe kopiert.
        unsafe {
            if PdhCollectQueryData(self.query) != 0 {
                return None;
            }
            let (mut size, mut count) = (0u32, 0u32);
            let status = PdhGetFormattedCounterArrayW(
                self.counter,
                PDH_FMT_DOUBLE,
                &mut size,
                &mut count,
                None,
            );
            if status != PDH_MORE_DATA {
                return None;
            }
            let item = std::mem::size_of::<PDH_FMT_COUNTERVALUE_ITEM_W>();
            let mut buffer: Vec<PDH_FMT_COUNTERVALUE_ITEM_W> =
                Vec::with_capacity((size as usize).div_ceil(item));
            let status = PdhGetFormattedCounterArrayW(
                self.counter,
                PDH_FMT_DOUBLE,
                &mut size,
                &mut count,
                Some(buffer.as_mut_ptr()),
            );
            if status != 0 {
                return None;
            }
            let items = std::slice::from_raw_parts(buffer.as_ptr(), count as usize);
            Some(
                items
                    .iter()
                    .filter(|i| {
                        matches!(
                            i.FmtValue.CStatus,
                            PDH_CSTATUS_VALID_DATA | PDH_CSTATUS_NEW_DATA
                        )
                    })
                    .filter_map(|i| {
                        Some((i.szName.to_string().ok()?, i.FmtValue.Anonymous.doubleValue))
                    })
                    .collect(),
            )
        }
    }
}

impl Drop for Query {
    fn drop(&mut self) {
        // SAFETY: Die Abfrage wurde von PdhOpenQueryW geoeffnet und nur hier geschlossen.
        unsafe {
            PdhCloseQuery(self.query);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sums_processes_per_engine() {
        let item = |pid: u32, eng: u32, v: f64| {
            (
                format!("pid_{pid}_luid_0x0_0xD1F2_phys_0_eng_{eng}_engtype_3D"),
                v,
            )
        };
        let items = [item(1, 0, 20.0), item(2, 0, 25.0), item(1, 1, 40.0)];
        assert_eq!(busiest_engine(&items), Some(45.0));
        assert_eq!(busiest_engine(&[]), None);
    }

    /// CI-Rechner haben keine GPU; die CPU-Kerne laufen ueber denselben Weg.
    #[test]
    fn reads_wildcard_counters() {
        let q = Query::open(w!(r"\Processor(*)\% Processor Time")).unwrap();
        let items = q.read().unwrap();
        assert!(items.iter().any(|(name, _)| name == "_Total"), "{items:?}");
        assert!(items.iter().all(|(_, v)| (0.0..=100.0).contains(v)));
    }
}
