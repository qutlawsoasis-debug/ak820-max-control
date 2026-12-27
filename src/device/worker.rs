//! Background HID worker thread so the egui UI always runs smoothly at 60 FPS with zero blocking I/O.

use std::sync::mpsc::{self, Receiver, Sender};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use super::protocol::{cmd, RegionDump, RegionKind, SensorSample};
use super::transport::{
    self, ConnectedDeviceMeta, DemoTransport, HidTransport, RealHidTransport,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StreamMode {
    Off,
    /// `0x66` / `0x67` live travel simulation stream (safe test mode).
    Simulation,
    /// `0x64` / `0x65` full 82-key calibration stream (disables typing until stopped).
    Calibration,
}

#[derive(Debug)]
pub enum WorkerCmd {
    ConnectAuto { demo: bool, target: Option<(u16, u16)> },
    #[allow(dead_code)]
    Disconnect,
    ReadAll,
    ReadRegion(RegionKind),
    WriteRegion { kind: RegionKind, data: Vec<u8>, commit: bool },
    ApplyFullProfile { dump: RegionDump },
    Reset { arg: u8 },
    SetStreamMode { mode: StreamMode, save_calibration: bool },
    SendRaw { packet: [u8; 64] },
    Shutdown,
}

#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct RawLogEntry {
    pub timestamp: String,
    pub tx: bool,
    pub summary: String,
    pub hex: String,
}

#[derive(Debug)]
pub enum WorkerEvent {
    Connected { meta: ConnectedDeviceMeta, dump: RegionDump },
    Disconnected { reason: Option<String> },
    RegionRead { kind: RegionKind, data: Vec<u8> },
    AllRead(RegionDump),
    WriteDone { kind: RegionKind, ok: bool, message: String },
    ProfileApplied { ok: bool, message: String },
    ResetDone { #[allow(dead_code)] arg: u8, ok: bool, message: String },
    StreamChanged(StreamMode),
    SensorBatch(Vec<SensorSample>),
    RawResult { ok: bool, summary: String, hex: String },
    Error(String),
}

pub struct HidWorker {
    tx: Sender<WorkerCmd>,
    pub rx: Receiver<WorkerEvent>,
    thread: Option<JoinHandle<()>>,
}

impl HidWorker {
    pub fn spawn(start_demo: bool) -> Self {
        let (cmd_tx, cmd_rx) = mpsc::channel();
        let (evt_tx, evt_rx) = mpsc::channel();
        let thread = thread::Builder::new()
            .name("ak820-hid-worker".into())
            .spawn(move || worker_loop(cmd_rx, evt_tx, start_demo))
            .expect("spawn hid worker");
        Self { tx: cmd_tx, rx: evt_rx, thread: Some(thread) }
    }

    pub fn send(&self, cmd: WorkerCmd) {
        let _ = self.tx.send(cmd);
    }
}

impl Drop for HidWorker {
    fn drop(&mut self) {
        let _ = self.tx.send(WorkerCmd::Shutdown);
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

fn stop_stream_if_active(tr: &mut dyn HidTransport, mode: &mut StreamMode, save_calib: bool) {
    match *mode {
        StreamMode::Off => {}
        StreamMode::Simulation => {
            let _ = tr.write_report(&super::protocol::build_command(cmd::SIM_STOP, &[]));
            // Drain brief tail packets
            for _ in 0..80 {
                match tr.read_report_timeout(5) {
                    Ok(Some(rx)) if rx[1] == 0x55 && rx[2] == cmd::SIM_STOP => break,
                    Ok(Some(_)) => {}
                    _ => break,
                }
            }
            *mode = StreamMode::Off;
        }
        StreamMode::Calibration => {
            let stop_cmd = cmd::CALIB_END;
            let _ = save_calib;
            let _ = tr.write_report(&super::protocol::build_command(stop_cmd, &[]));
            for _ in 0..120 {
                match tr.read_report_timeout(5) {
                    Ok(Some(rx)) if rx[1] == 0x55 && rx[2] == stop_cmd => break,
                    Ok(Some(_)) => {}
                    _ => break,
                }
            }
            *mode = StreamMode::Off;
        }
    }
}

fn worker_loop(cmd_rx: Receiver<WorkerCmd>, evt_tx: Sender<WorkerEvent>, start_demo: bool) {
    let mut transport: Option<Box<dyn HidTransport>> = None;
    let mut stream_mode = StreamMode::Off;
    let mut want_auto = !start_demo;
    let mut last_reconnect = Instant::now() - Duration::from_secs(10);

    if start_demo {
        let mut demo = DemoTransport::new();
        if let Ok(dump) = transport::read_all_regions(&mut demo) {
            let meta = demo.meta().clone();
            transport = Some(Box::new(demo));
            let _ = evt_tx.send(WorkerEvent::Connected { meta, dump });
        }
    }

    loop {
        // Drain pending commands first; block briefly only when idle.
        let next_cmd = if stream_mode != StreamMode::Off {
            cmd_rx.try_recv().ok()
        } else {
            match cmd_rx.recv_timeout(Duration::from_millis(200)) {
                Ok(c) => Some(c),
                Err(_) => None,
            }
        };

        if let Some(c) = next_cmd {
            match c {
                WorkerCmd::Shutdown => {
                    if let Some(tr) = transport.as_mut() {
                        stop_stream_if_active(tr.as_mut(), &mut stream_mode, true);
                    }
                    break;
                }
                WorkerCmd::ConnectAuto { demo, target } => {
                    if let Some(tr) = transport.as_mut() {
                        stop_stream_if_active(tr.as_mut(), &mut stream_mode, true);
                    }
                    transport = None;
                    let _ = evt_tx.send(WorkerEvent::StreamChanged(StreamMode::Off));
                    if demo {
                        want_auto = false;
                        let mut d = DemoTransport::new();
                        match transport::read_all_regions(&mut d) {
                            Ok(dump) => {
                                let meta = d.meta().clone();
                                transport = Some(Box::new(d));
                                let _ = evt_tx.send(WorkerEvent::Connected { meta, dump });
                            }
                            Err(e) => {
                                let _ = evt_tx.send(WorkerEvent::Error(e.to_string()));
                            }
                        }
                    } else {
                        want_auto = true;
                        match RealHidTransport::open_auto(target) {
                            Ok(mut real) => match transport::read_all_regions(&mut real) {
                                Ok(dump) => {
                                    let meta = real.meta().clone();
                                    transport = Some(Box::new(real));
                                    let _ = evt_tx.send(WorkerEvent::Connected { meta, dump });
                                }
                                Err(e) => {
                                    let _ = evt_tx.send(WorkerEvent::Disconnected {
                                        reason: Some(format!("Read failed: {e}")),
                                    });
                                }
                            },
                            Err(e) => {
                                let _ = evt_tx.send(WorkerEvent::Disconnected {
                                    reason: Some(e.to_string()),
                                });
                            }
                        }
                    }
                }
                WorkerCmd::Disconnect => {
                    want_auto = false;
                    if let Some(tr) = transport.as_mut() {
                        stop_stream_if_active(tr.as_mut(), &mut stream_mode, true);
                    }
                    transport = None;
                    let _ = evt_tx.send(WorkerEvent::StreamChanged(StreamMode::Off));
                    let _ = evt_tx.send(WorkerEvent::Disconnected { reason: None });
                }
                WorkerCmd::ReadAll => {
                    if let Some(tr) = transport.as_mut() {
                        let prev = stream_mode;
                        stop_stream_if_active(tr.as_mut(), &mut stream_mode, true);
                        if prev != StreamMode::Off {
                            let _ = evt_tx.send(WorkerEvent::StreamChanged(StreamMode::Off));
                        }
                        match transport::read_all_regions(tr.as_mut()) {
                            Ok(dump) => {
                                let _ = evt_tx.send(WorkerEvent::AllRead(dump));
                            }
                            Err(e) => {
                                let _ = evt_tx.send(WorkerEvent::Error(e.to_string()));
                                transport = None;
                                let _ = evt_tx.send(WorkerEvent::Disconnected {
                                    reason: Some(e.to_string()),
                                });
                            }
                        }
                    }
                }
                WorkerCmd::ReadRegion(kind) => {
                    if let Some(tr) = transport.as_mut() {
                        let prev = stream_mode;
                        stop_stream_if_active(tr.as_mut(), &mut stream_mode, true);
                        if prev != StreamMode::Off {
                            let _ = evt_tx.send(WorkerEvent::StreamChanged(StreamMode::Off));
                        }
                        match transport::read_region(tr.as_mut(), kind, None) {
                            Ok(data) => {
                                let _ = evt_tx.send(WorkerEvent::RegionRead { kind, data });
                            }
                            Err(e) => {
                                let _ = evt_tx.send(WorkerEvent::Error(e.to_string()));
                            }
                        }
                    }
                }
                WorkerCmd::WriteRegion { kind, data, commit } => {
                    if let Some(tr) = transport.as_mut() {
                        let prev = stream_mode;
                        stop_stream_if_active(tr.as_mut(), &mut stream_mode, true);
                        if prev != StreamMode::Off {
                            let _ = evt_tx.send(WorkerEvent::StreamChanged(StreamMode::Off));
                        }
                        match transport::write_region(tr.as_mut(), kind, &data, commit) {
                            Ok(()) => {
                                let _ = evt_tx.send(WorkerEvent::WriteDone {
                                    kind,
                                    ok: true,
                                    message: format!("Wrote {} ({} B)", kind.name(), data.len()),
                                });
                            }
                            Err(e) => {
                                let _ = evt_tx.send(WorkerEvent::WriteDone {
                                    kind,
                                    ok: false,
                                    message: e.to_string(),
                                });
                            }
                        }
                    } else {
                        let _ = evt_tx.send(WorkerEvent::Error("No keyboard connected".into()));
                    }
                }
                WorkerCmd::ApplyFullProfile { dump } => {
                    if let Some(tr) = transport.as_mut() {
                        let prev = stream_mode;
                        stop_stream_if_active(tr.as_mut(), &mut stream_mode, true);
                        if prev != StreamMode::Off {
                            let _ = evt_tx.send(WorkerEvent::StreamChanged(StreamMode::Off));
                        }
                        let order = [
                            (RegionKind::Keys, &dump.keys),
                            (RegionKind::Led, &dump.led),
                            (RegionKind::Colors, &dump.colors),
                            (RegionKind::Macros, &dump.macros),
                            (RegionKind::Rt, &dump.rt),
                            (RegionKind::Dks, &dump.dks),
                            (RegionKind::Settings, &dump.settings),
                        ];
                        let mut err = None;
                        for (kind, data) in order {
                            if let Err(e) = transport::write_region(tr.as_mut(), kind, data, false) {
                                err = Some(format!("{}: {e}", kind.name()));
                                break;
                            }
                        }
                        if err.is_none() {
                            if let Err(e) = transport::send_command(tr.as_mut(), cmd::COMMIT, &[]) {
                                err = Some(format!("commit: {e}"));
                            }
                        }
                        match err {
                            None => {
                                let _ = evt_tx.send(WorkerEvent::ProfileApplied {
                                    ok: true,
                                    message: "Profile applied and committed".into(),
                                });
                            }
                            Some(msg) => {
                                let _ = evt_tx.send(WorkerEvent::ProfileApplied { ok: false, message: msg });
                            }
                        }
                    }
                }
                WorkerCmd::Reset { arg } => {
                    if let Some(tr) = transport.as_mut() {
                        stop_stream_if_active(tr.as_mut(), &mut stream_mode, false);
                        let _ = evt_tx.send(WorkerEvent::StreamChanged(StreamMode::Off));
                        match transport::send_command(tr.as_mut(), cmd::RESET, &[arg]) {
                            Ok(_) => {
                                thread::sleep(Duration::from_millis(250));
                                let _ = evt_tx.send(WorkerEvent::ResetDone {
                                    arg,
                                    ok: true,
                                    message: format!("Reset 0x{arg:02X} complete"),
                                });
                                if let Ok(dump) = transport::read_all_regions(tr.as_mut()) {
                                    let _ = evt_tx.send(WorkerEvent::AllRead(dump));
                                }
                            }
                            Err(e) => {
                                let _ = evt_tx.send(WorkerEvent::ResetDone {
                                    arg,
                                    ok: false,
                                    message: e.to_string(),
                                });
                            }
                        }
                    }
                }
                WorkerCmd::SetStreamMode { mode, save_calibration } => {
                    if let Some(tr) = transport.as_mut() {
                        if stream_mode != StreamMode::Off {
                            stop_stream_if_active(tr.as_mut(), &mut stream_mode, save_calibration);
                        }
                        match mode {
                            StreamMode::Off => {
                                let _ = evt_tx.send(WorkerEvent::StreamChanged(StreamMode::Off));
                            }
                            StreamMode::Simulation => {
                                let pkt = super::protocol::build_command(cmd::SIM_START, &[]);
                                if let Err(e) = tr.write_report(&pkt) {
                                    let _ = evt_tx.send(WorkerEvent::Error(e.to_string()));
                                } else {
                                    stream_mode = StreamMode::Simulation;
                                    let _ = evt_tx.send(WorkerEvent::StreamChanged(mode));
                                }
                            }
                            StreamMode::Calibration => {
                                let pkt = super::protocol::build_command(cmd::CALIB_START, &[]);
                                if let Err(e) = tr.write_report(&pkt) {
                                    let _ = evt_tx.send(WorkerEvent::Error(e.to_string()));
                                } else {
                                    stream_mode = StreamMode::Calibration;
                                    let _ = evt_tx.send(WorkerEvent::StreamChanged(mode));
                                }
                            }
                        }
                    }
                }
                WorkerCmd::SendRaw { packet } => {
                    if let Some(tr) = transport.as_mut() {
                        let prev = stream_mode;
                        stop_stream_if_active(tr.as_mut(), &mut stream_mode, true);
                        if prev != StreamMode::Off {
                            let _ = evt_tx.send(WorkerEvent::StreamChanged(StreamMode::Off));
                        }
                        match transport::send_raw_report(tr.as_mut(), packet) {
                            Ok(rx) => {
                                let _ = evt_tx.send(WorkerEvent::RawResult {
                                    ok: true,
                                    summary: format!("RX cmd 0x{:02X}", rx[2]),
                                    hex: super::protocol::hex_bytes(&rx[1..]),
                                });
                            }
                            Err(e) => {
                                let _ = evt_tx.send(WorkerEvent::RawResult {
                                    ok: false,
                                    summary: e.to_string(),
                                    hex: String::new(),
                                });
                            }
                        }
                    } else {
                        let _ = evt_tx.send(WorkerEvent::RawResult {
                            ok: false,
                            summary: "No keyboard connected".into(),
                            hex: String::new(),
                        });
                    }
                }
            }
        }

        // Pull live sensor packets while streaming.
        if stream_mode != StreamMode::Off {
            if let Some(tr) = transport.as_mut() {
                match transport::parse_stream_batch(tr.as_mut(), 120, 8) {
                    Ok(samples) if !samples.is_empty() => {
                        let _ = evt_tx.send(WorkerEvent::SensorBatch(samples));
                    }
                    Ok(_) => {}
                    Err(e) => {
                        stream_mode = StreamMode::Off;
                        transport = None;
                        let _ = evt_tx.send(WorkerEvent::StreamChanged(StreamMode::Off));
                        let _ = evt_tx.send(WorkerEvent::Disconnected {
                            reason: Some(format!("Stream lost: {e}")),
                        });
                    }
                }
            }
        } else if transport.is_none() && want_auto && last_reconnect.elapsed() > Duration::from_secs(2) {
            last_reconnect = Instant::now();
            if let Ok(mut real) = RealHidTransport::open_auto(None) {
                if let Ok(dump) = transport::read_all_regions(&mut real) {
                    let meta = real.meta().clone();
                    transport = Some(Box::new(real));
                    let _ = evt_tx.send(WorkerEvent::Connected { meta, dump });
                }
            }
        }
    }
}
