use rustfiles::listing::Listing;
use std::{
    path::PathBuf,
    thread,
    time::{Duration, Instant},
};

pub struct Timing {
    start: Instant,
    first: Option<Duration>,
    total: Option<Duration>,
}

impl Default for Timing {
    fn default() -> Self {
        Self {
            start: Instant::now(),
            first: None,
            total: None,
        }
    }
}

impl Timing {
    pub fn record(&mut self, listing: &Listing) -> String {
        let elapsed = self.start.elapsed();
        if !listing.entries.is_empty() {
            self.first.get_or_insert(elapsed);
        }
        if !listing.loading {
            self.total = Some(elapsed);
        }
        self.label()
    }

    pub fn label(&self) -> String {
        let mut parts = Vec::new();
        if let Some(first) = self.first {
            parts.push(rustfiles::localized!(
                "Primeiros {} ms",
                "First {} ms",
                first.as_millis()
            ));
        }
        if let Some(total) = self.total {
            parts.push(format!("Total {} ms", total.as_millis()));
        }
        parts.join("  ·  ")
    }
}

// Mede a mesma fila do aplicativo sem incluir a inicialização da janela.
pub fn benchmark() -> Result<(), String> {
    let folder = PathBuf::from(
        std::env::args_os()
            .nth(2)
            .ok_or("Uso: rustfiles --bench PASTA")?,
    );
    let mut totals = Vec::new();
    println!("rodada,itens,primeiro_lote_ms,total_ms");
    for run in 0..=11 {
        let mut listing = Listing::default();
        let mut timing = Timing::default();
        listing.load(folder.clone());
        while listing.loading {
            if listing.poll() {
                timing.record(&listing);
            } else {
                thread::sleep(Duration::from_micros(100));
            }
        }
        if let Some(error) = listing.error {
            return Err(error);
        }
        let total = timing.total.unwrap().as_secs_f64() * 1000.;
        let first = timing
            .first
            .map(|time| format!("{:.3}", time.as_secs_f64() * 1000.))
            .unwrap_or_default();
        println!("{run},{},{first},{total:.3}", listing.entries.len());
        if run > 0 {
            totals.push(total);
        }
    }
    totals.sort_by(f64::total_cmp);
    eprintln!(
        "Mediana de 11 leituras após aquecimento: {:.3} ms",
        totals[5]
    );
    Ok(())
}
