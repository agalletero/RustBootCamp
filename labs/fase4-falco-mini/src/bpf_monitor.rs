use anyhow::{Context, Result};
use libbpf_rs::skel::{OpenSkel, SkelBuilder};
use libbpf_rs::RingBufferBuilder;
use std::time::Duration;
use tokio::sync::mpsc::Sender;
use tracing::{debug, info};

// Importar skeleton generado por build.rs
mod minimal {
    include!(concat!(env!("OUT_DIR"), "/minimal.skel.rs"));
}

pub use minimal::types::event as RawEvent;

#[derive(Debug, Clone)]
pub struct KernelEvent {
    pub pid: u32,
    pub uid: u32,
    pub gid: u32,
    pub timestamp_ns: u64,
    pub comm: String,
    pub filename: String,
}

impl KernelEvent {
    unsafe fn from_raw(raw: &RawEvent) -> Self {
        Self {
            pid: raw.pid,
            uid: raw.uid,
            gid: raw.gid,
            timestamp_ns: raw.timestamp,
            comm: std::str::from_utf8_unchecked(
                std::slice::from_raw_parts(raw.comm.as_ptr() as *const u8, 16)
            )
            .trim_end_matches('\0')
            .to_string(),
            filename: std::str::from_utf8_unchecked(
                std::slice::from_raw_parts(raw.filename.as_ptr() as *const u8, 256)
            )
            .trim_end_matches('\0')
            .to_string(),
        }
    }
}

pub struct BpfMonitor {
    skel: minimal::MinimalSkel<'static>,
}

impl BpfMonitor {
    pub fn new() -> Result<Self> {
        let mut skel_builder = minimal::MinimalSkelBuilder::default();

        let open_skel = skel_builder
            .open()
            .context("No se pudo abrir el skeleton BPF")?;

        let skel = open_skel
            .load()
            .context("No se pudo cargar el programa BPF. Verifica CAP_BPF")?;

        info!("Programas BPF cargados");
        Ok(Self { skel })
    }

    pub fn attach(&mut self) -> Result<()> {
        self.skel.attach()
            .context("Fallo al adjuntar BPF")?;
        info!("Tracepoints adjuntados");
        Ok(())
    }

    pub fn poll(&mut self, tx: Sender<KernelEvent>, timeout_ms: u64) -> Result<()> {
        let mut builder = RingBufferBuilder::new();

        let tx_cb = tx.clone();
        builder.add(&self.skel.maps().rb(), move |data: &[u8]| {
            if data.len() >= std::mem::size_of::<RawEvent>() {
                let raw = unsafe { &*(data.as_ptr() as *const RawEvent) };
                let event = unsafe { KernelEvent::from_raw(raw) };

                debug!("Evento: pid={} file={}", event.pid, event.filename);

                match tx_cb.try_send(event) {
                    Ok(_) => {}
                    Err(_) => return 1, // Channel cerrado
                }
            }
            0
        })?;

        let ring = builder.build()?;

        loop {
            match ring.poll(Duration::from_millis(timeout_ms)) {
                Ok(_) => {}
                Err(e) => {
                    break;
                }
            }
            if tx.is_closed() {
                break;
            }
        }

        Ok(())
    }
}
