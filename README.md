# OSC Listener Development Tool

A real-time OSC (Open Sound Control) message receiver and logger built with Rust and egui.

## Features

✨ **Real-time OSC Reception**
- Listen to OSC messages on a specified port
- Display incoming messages in real-time
- Millisecond-precision timestamps

📝 **Message Logging**
- Record OSC messages to JSON format logs
- Start/Stop recording with dedicated buttons
- Timestamped log files

🎨 **Clean GUI**
- Simple and intuitive interface built with egui
- Port configuration input
- Live message display area
- Recording status indicator

## Requirements

- Rust 1.70+
- Cargo

## Building

```bash
cargo build --release
```

## Running

```bash
cargo run --release
```

## How to Use

1. **Start Listening**
   - Enter the port number where OSC messages will be received
   - Click "Start Listening" button
   - The status will show "✅ Listening"

2. **View Live Messages**
   - Messages will appear in the display area in real-time
   - Format: `[HH:MM:SS.ms] /address [arg1, arg2, ...]`

3. **Record Messages**
   - Click "Start Recording" while listening
   - Status will show "🔴 Recording..."
   - Click "Stop Recording" to save
   - Log file will be saved as `osc_log_YYYYMMDD_HHMMSS.json`

4. **Clear Messages**
   - Click "Clear Messages" to clear the display area

## Log Format

Logs are saved in JSON format:

```json
[
  {
    "timestamp": "14:30:45.123",
    "address": "/some/osc/path",
    "arguments": "Float(0.5), Int(42)"
  }
]
```

## Dependencies

- `egui` - Immediate mode GUI library
- `eframe` - egui integration framework
- `rosc` - OSC protocol implementation
- `tokio` - Async runtime
- `serde_json` - JSON serialization
- `chrono` - Date/time utilities

## License

MIT
