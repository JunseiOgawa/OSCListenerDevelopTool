use eframe::egui;
use rosc::decoder;
use rosc::OscPacket;
use std::net::UdpSocket;
use std::sync::{Arc, Mutex};
use std::thread;
use std::fs::File;
use std::io::Write;
use chrono::Local;
use serde_json::json;

fn main() -> Result<(), eframe::Error> {
    let options = eframe::NativeOptions::default();
    eframe::run_native(
        "OSC Listener Development Tool",
        options,
        Box::new(|_cc| Ok(Box::new(OscListenerApp::default()))),
    )
}

struct OscMessage {
    timestamp: String,
    address: String,
    arguments: String,
}

#[derive(Default)]
struct OscListenerApp {
    port_input: String,
    messages: Arc<Mutex<Vec<OscMessage>>>,
    is_listening: bool,
    is_recording: bool,
    receiver_thread_handle: Option<std::thread::JoinHandle<()>>,
    should_stop: Arc<Mutex<bool>>,
}

impl eframe::App for OscListenerApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("🎵 OSC Listener Development Tool");

            ui.separator();

            // ポート入力セクション
            ui.horizontal(|ui| {
                ui.label("Port:");
                ui.text_edit_singleline(&mut self.port_input);

                if ui.button(if self.is_listening { "Stop Listening" } else { "Start Listening" }) {
                    if self.is_listening {
                        // リスニング停止
                        *self.should_stop.lock().unwrap() = true;
                        if let Some(handle) = self.receiver_thread_handle.take() {
                            let _ = handle.join();
                        }
                        self.is_listening = false;
                        self.is_recording = false;
                    } else {
                        // リスニング開始
                        if !self.port_input.is_empty() {
                            self.start_listening();
                        }
                    }
                }
            });

            ui.separator();

            // ロギングセクション
            ui.horizontal(|ui| {
                if ui.button(if self.is_recording { "Stop Recording" } else { "Start Recording" }) {
                    if self.is_recording {
                        // ロギング停止
                        self.is_recording = false;
                        self.save_logs();
                    } else if self.is_listening {
                        // ロギング開始
                        self.is_recording = true;
                    }
                }

                if self.is_recording {
                    ui.label("🔴 Recording...");
                } else if self.is_listening {
                    ui.label("✅ Listening (not recording)");
                } else {
                    ui.label("⏹️ Not listening");
                }
            });

            ui.separator();

            // メッセージ表示エリア
            ui.label(format!("Messages ({} total)", self.messages.lock().unwrap().len()));
            
            let messages = self.messages.lock().unwrap();
            let text = messages
                .iter()
                .map(|msg| format!("[{}] {} {}", msg.timestamp, msg.address, msg.arguments))
                .collect::<Vec<_>>()
                .join("\n");

            ui.text_edit_multiline(&mut text.as_str());

            ui.separator();

            // クリアボタン
            if ui.button("Clear Messages") {
                self.messages.lock().unwrap().clear();
            }
        });

        ctx.request_repaint_after(std::time::Duration::from_millis(100));
    }
}

impl OscListenerApp {
    fn start_listening(&mut self) {
        let port_str = self.port_input.clone();
        let messages = Arc::clone(&self.messages);
        let should_stop = Arc::clone(&self.should_stop);

        *should_stop.lock().unwrap() = false;

        let handle = thread::spawn(move || {
            if let Ok(port) = port_str.parse::<u16>() {
                let addr = format!("127.0.0.1:{}", port);
                match UdpSocket::bind(&addr) {
                    Ok(socket) => {
                        let mut buf = [0u8; 1024];
                        while !*should_stop.lock().unwrap() {
                            match socket.recv_from(&mut buf) {
                                Ok((size, _)) => {
                                    if let Ok(packet) = decoder::decode(&buf[0..size]) {
                                        let msg_str = format_packet(&packet);
                                        let timestamp = Local::now().format("%H:%M:%S%.3f").to_string();
                                        
                                        // アドレスと引数を分離
                                        let (address, arguments) = if let Some(space_idx) = msg_str.find(' ') {
                                            let (addr, args) = msg_str.split_at(space_idx);
                                            (addr.to_string(), args.trim().to_string())
                                        } else {
                                            (msg_str.clone(), String::new())
                                        };

                                        messages.lock().unwrap().push(OscMessage {
                                            timestamp,
                                            address,
                                            arguments,
                                        });
                                    }
                                }
                                Err(_) => {
                                    if *should_stop.lock().unwrap() {
                                        break;
                                    }
                                    thread::sleep(std::time::Duration::from_millis(10));
                                }
                            }
                        }
                    }
                    Err(e) => {
                        eprintln!("Failed to bind socket: {}", e);
                    }
                }
            }
        });

        self.receiver_thread_handle = Some(handle);
        self.is_listening = true;
    }

    fn save_logs(&self) {
        let messages = self.messages.lock().unwrap();
        let timestamp = Local::now().format("%Y%m%d_%H%M%S").to_string();
        let filename = format!("osc_log_{}.json", timestamp);

        let log_entries: Vec<_> = messages
            .iter()
            .map(|msg| {
                json!({
                    "timestamp": msg.timestamp,
                    "address": msg.address,
                    "arguments": msg.arguments
                })
            })
            .collect();

        if let Ok(mut file) = File::create(&filename) {
            let json = json!(log_entries);
            if let Ok(json_str) = serde_json::to_string_pretty(&json) {
                let _ = file.write_all(json_str.as_bytes());
                println!("Log saved to: {}", filename);
            }
        }
    }
}

fn format_packet(packet: &OscPacket) -> String {
    match packet {
        OscPacket::Message(msg) => {
            let args_str = msg.args.iter()
                .map(|arg| format!("{:?}", arg))
                .collect::<Vec<_>>()
                .join(", ");
            format!("{} [{}]", msg.addr, args_str)
        }
        OscPacket::Bundle(_bundle) => {
            "Bundle received".to_string()
        }
    }
}
