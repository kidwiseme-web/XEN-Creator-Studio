use serde::Serialize;
use std::{
    path::Path,
    sync::{
        atomic::{AtomicU32, Ordering},
        Mutex,
    },
    time::{Instant, SystemTime, UNIX_EPOCH},
};

const CAPACITY: usize = 32;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
enum Component {
    Download,
    MediaProcessor,
    MediaInspector,
    Transcription,
    SpeechSynthesis,
    ProjectData,
    ArtifactCatalog,
    PortableProject,
    Identity,
    OtherWorker,
}

impl Component {
    fn from_path(path: &Path) -> Self {
        let name = path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("");
        [
            ("yt-dlp.exe", Self::Download),
            ("ffmpeg.exe", Self::MediaProcessor),
            ("ffprobe.exe", Self::MediaInspector),
            ("sherpa-onnx-offline.exe", Self::Transcription),
            ("xen-voice-worker.exe", Self::SpeechSynthesis),
        ]
        .into_iter()
        .find_map(|(known, component)| name.eq_ignore_ascii_case(known).then_some(component))
        .unwrap_or(Self::OtherWorker)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) enum Outcome {
    Completed,
    Cancelled,
    TimedOut,
    SetupFailed,
    StatusUnavailable,
    OutputFailed,
    ExitFailed,
    ResourceLimit,
    Interrupted,
    ValidationFailed,
    StorageFailed,
}

#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
struct Event {
    sequence: u64,
    unix_ms: u64,
    elapsed_ms: u64,
    component: Component,
    outcome: Outcome,
    #[serde(skip_serializing_if = "Option::is_none")]
    peak_job_commit_bytes: Option<u64>,
}

struct Ring {
    entries: [Option<Event>; CAPACITY],
    next: usize,
    sequence: u64,
}

impl Ring {
    const fn new() -> Self {
        Self {
            entries: [None; CAPACITY],
            next: 0,
            sequence: 0,
        }
    }

    fn push(&mut self, mut event: Event) {
        self.sequence += 1;
        event.sequence = self.sequence;
        self.entries[self.next] = Some(event);
        self.next = (self.next + 1) % CAPACITY;
    }

    fn recent(&self) -> Vec<Event> {
        (0..CAPACITY)
            .filter_map(|index| self.entries[(self.next + CAPACITY - index - 1) % CAPACITY])
            .collect()
    }
}

static EVENTS: Mutex<Ring> = Mutex::new(Ring::new());
static DROPPED: AtomicU32 = AtomicU32::new(0);

pub(crate) struct WorkerObservation {
    component: Component,
    start: Instant,
    pub(crate) outcome: Outcome,
    pub(crate) peak_job_commit_bytes: Option<u64>,
}

impl WorkerObservation {
    pub(crate) fn start(executable: &Path) -> Self {
        Self {
            component: Component::from_path(executable),
            start: Instant::now(),
            outcome: Outcome::SetupFailed,
            peak_job_commit_bytes: None,
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) enum DataOperation {
    Project,
    Artifact,
    Portable,
    Identity,
}

pub(crate) fn observe_data(
    operation: DataOperation, start: Instant, outcome: Outcome,
) {
    let component = match operation {
        DataOperation::Project => Component::ProjectData,
        DataOperation::Artifact => Component::ArtifactCatalog,
        DataOperation::Portable => Component::PortableProject,
        DataOperation::Identity => Component::Identity,
    };
    record(component, start, outcome, None);
}

impl Drop for WorkerObservation {
    fn drop(&mut self) {
        record(self.component, self.start, self.outcome, self.peak_job_commit_bytes);
    }
}

fn record(component: Component, start: Instant, outcome: Outcome, peak_job_commit_bytes: Option<u64>) {
    let Ok(mut ring) = EVENTS.try_lock() else {
        DROPPED.fetch_add(1, Ordering::Relaxed);
        return;
    };
    ring.push(Event {
            sequence: 0,
            unix_ms: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_millis() as u64,
        elapsed_ms: start.elapsed().as_millis() as u64,
        component,
        outcome,
        peak_job_commit_bytes,
    });
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Snapshot {
    application_version: &'static str,
    dropped: u32,
    events: Vec<Event>,
}

#[tauri::command]
pub(crate) fn guardian_worker_snapshot() -> Result<Snapshot, &'static str> {
    let ring = EVENTS
        .try_lock()
        .map_err(|_| "Worker diagnostics are temporarily unavailable. Try again.")?;
    Ok(Snapshot {
        application_version: env!("CARGO_PKG_VERSION"),
        dropped: DROPPED.load(Ordering::Relaxed),
        events: ring.recent(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ring_retains_only_the_latest_events_in_order() {
        let mut ring = Ring::new();
        assert!(ring.recent().is_empty());
        for elapsed_ms in 0..1000 {
            ring.push(Event {
                sequence: 0,
                unix_ms: 0,
                elapsed_ms,
                component: Component::MediaProcessor,
                outcome: Outcome::Completed,
                peak_job_commit_bytes: None,
            });
        }
        let events = ring.recent();
        assert_eq!(events.len(), CAPACITY);
        assert_eq!(events[0].sequence, 1000);
        assert_eq!(events[CAPACITY - 1].sequence, 969);
    }

    #[test]
    fn observation_drops_on_contention_without_exposing_paths() {
        let blocked = EVENTS.lock().unwrap();
        let dropped = DROPPED.load(Ordering::Relaxed);
        let mut attempt = WorkerObservation::start(Path::new("C:/private/story transcript.wav"));
        assert_eq!(attempt.component, Component::OtherWorker);
        attempt.outcome = Outcome::Cancelled;
        drop(attempt);
        assert!(guardian_worker_snapshot().is_err());
        assert!(DROPPED.load(Ordering::Relaxed) > dropped);
        drop(blocked);
        assert_eq!(
            Component::from_path(Path::new("C:/work/FFMPEG.EXE")),
            Component::MediaProcessor
        );
    }
}

#[cfg(test)]
impl Snapshot {
    pub(crate) fn latest_id(&self) -> u64 {
        self.events.first().map_or(0, |event| event.sequence)
    }

    pub(crate) fn peak_media_commit_after(&self, sequence: u64) -> Option<u64> {
        self.events
            .iter()
            .filter(|event| event.sequence > sequence && event.component == Component::MediaProcessor)
            .filter_map(|event| event.peak_job_commit_bytes)
            .max()
    }

    pub(crate) fn contains_outcome_after(&self, sequence: u64, outcome: Outcome) -> bool {
        self.events
            .iter()
            .any(|event| event.sequence > sequence && event.outcome == outcome)
    }
}
