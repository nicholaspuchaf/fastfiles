//! O worker dorme na variável de condição quando precisa de uma decisão.
//! A interface só lê snapshots pequenos e nunca espera por uma operação de disco.
use crate::locale::tr;
use crate::operations::{Progress, Stage};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::time::Instant;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Choice {
    Skip,
    KeepBoth,
    Replace,
}

#[derive(Clone, Debug)]
pub struct Conflict {
    pub target: PathBuf,
    pub can_replace: bool,
}

#[derive(Clone, Default, Debug)]
pub struct Status {
    pub bytes: u64,
    pub total: u64,
    pub bytes_per_second: f64,
    pub phase: &'static str,
    pub paused: bool,
    pub cancelled: bool,
    pub conflict: Option<Conflict>,
    pub item: usize,
    pub count: usize,
    pub name: String,
    pub destination: String,
}

impl Status {
    /// Para lotes de árvores independentes o total em bytes só é conhecido
    /// por árvore. O percentual do lote pondera igualmente cada item.
    pub fn fraction(&self) -> f32 {
        let portion = if self.total == 0 {
            0.
        } else {
            self.bytes as f64 / self.total as f64
        };
        ((self.item.saturating_sub(1) as f64 + portion) / self.count.max(1) as f64).clamp(0., 1.)
            as f32
    }

    pub fn seconds_left(&self) -> Option<u64> {
        if self.bytes_per_second > 0. && self.bytes < self.total && !self.paused {
            Some(((self.total - self.bytes) as f64 / self.bytes_per_second).ceil() as u64)
        } else {
            None
        }
    }
}

#[derive(Default)]
struct State {
    status: Status,
    sample: Option<(Instant, u64)>,
    answer: Option<Choice>,
    all: Option<Choice>,
}

#[derive(Default)]
struct Shared {
    state: Mutex<State>,
    wake: Condvar,
}

#[derive(Clone, Default)]
pub struct Control(Arc<Shared>);

impl Control {
    fn lock(&self) -> MutexGuard<'_, State> {
        self.0.state.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub fn status(&self) -> Status {
        self.lock().status.clone()
    }

    pub fn pause_or_resume(&self) {
        let mut state = self.lock();
        if !state.status.cancelled && state.status.conflict.is_none() {
            state.status.paused = !state.status.paused;
            state.status.bytes_per_second = 0.;
            state.sample = None;
            self.0.wake.notify_all();
        }
    }

    pub fn cancel(&self) {
        let mut state = self.lock();
        state.status.cancelled = true;
        state.status.paused = false;
        state.status.conflict = None;
        self.0.wake.notify_all();
    }

    pub fn answer(&self, choice: Choice, all: bool) {
        let mut state = self.lock();
        if let Some(conflict) = &state.status.conflict {
            if choice == Choice::Replace && !conflict.can_replace {
                return;
            }
            state.answer = Some(choice);
            if all {
                state.all = Some(choice);
            }
            state.status.conflict = None;
            self.0.wake.notify_all();
        }
    }

    pub(super) fn begin_item(
        &self,
        index: usize,
        count: usize,
        path: &Path,
        target: Option<&Path>,
    ) {
        let mut state = self.lock();
        state.status = Status {
            name: path
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned(),
            destination: target
                .and_then(Path::parent)
                .map(|p| {
                    p.file_name()
                        .unwrap_or(p.as_os_str())
                        .to_string_lossy()
                        .into_owned()
                })
                .unwrap_or_default(),
            item: index + 1,
            count,
            phase: tr("Preparando"),
            paused: state.status.paused,
            cancelled: state.status.cancelled,
            ..Default::default()
        };
        state.sample = None;
    }

    pub(super) fn wait(&self) -> Result<(), String> {
        let mut state = self.lock();
        while state.status.paused && !state.status.cancelled {
            state = self.0.wake.wait(state).unwrap_or_else(|e| e.into_inner());
        }
        if state.status.cancelled {
            Err(tr("Cancelado.").into())
        } else {
            Ok(())
        }
    }

    pub(super) fn resolve(&self, target: &Path, can_replace: bool) -> Result<Choice, String> {
        let mut state = self.lock();
        if state.status.cancelled {
            return Err(tr("Cancelado.").into());
        }
        if let Some(choice) = state.all {
            if choice != Choice::Replace || can_replace {
                return Ok(choice);
            }
        }
        state.status.conflict = Some(Conflict {
            target: target.to_owned(),
            can_replace,
        });
        loop {
            if state.status.cancelled {
                return Err(tr("Cancelado.").into());
            }
            if let Some(answer) = state.answer.take() {
                return Ok(answer);
            }
            state = self.0.wake.wait(state).unwrap_or_else(|e| e.into_inner());
        }
    }

    pub(super) fn advance(&self, progress: &Progress) -> Result<(), String> {
        self.wait()?;
        let mut state = self.lock();
        state.status.phase = match progress.stage {
            Stage::Scanning => tr("Calculando tamanho"),
            Stage::Staging(_) => tr("Preparando"),
            Stage::Copying => tr("Copiando"),
            Stage::Verifying => tr("Verificando integridade"),
            Stage::Publishing | Stage::Published => tr("Finalizando"),
            Stage::RemovingSource(_) => tr("Concluindo movimento"),
        };
        state.status.bytes = progress.bytes;
        state.status.total = progress.total;
        if progress.stage == Stage::Copying {
            let (time, bytes) = *state.sample.get_or_insert((Instant::now(), progress.bytes));
            let seconds = time.elapsed().as_secs_f64();
            if seconds >= 0.15 {
                state.status.bytes_per_second =
                    progress.bytes.saturating_sub(bytes) as f64 / seconds;
                state.sample = Some((Instant::now(), progress.bytes));
            }
        } else {
            state.sample = None;
            state.status.bytes_per_second = 0.;
        }
        Ok(())
    }

    #[cfg(feature = "screenshot")]
    pub fn example(status: Status) -> Self {
        let control = Self::default();
        control.lock().status = status;
        control
    }
}
