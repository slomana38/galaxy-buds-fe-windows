# Galaxy Buds FE — Native Windows Control Center

A standalone, zero-dependency native Windows desktop application written in **Rust** (`eframe` / `egui`) for controlling **Samsung Galaxy Buds FE** earbuds over Bluetooth SPP (RFCOMM), inspired by Samsung's **Galaxy Wearable (One UI)** mobile interface.

No installation, no Python, no Node.js, no browser, no WebView2, and no `localhost` server required—everything is compiled into a single portable `Galaxy Buds FE.exe`.

## Features

- **Zero-dependency single executable:** Copy `Galaxy Buds FE.exe` to any Windows 10/11 PC and run it immediately with native non-selectable UI labels (no accidental text highlighting).
- **Automatic Bluetooth SPP discovery:** Reads the paired Galaxy Buds FE COM port directly from the Windows Registry (`advapi32.dll`) and communicates over Win32 Serial (`kernel32.dll`) with zero background subprocesses.
- **Live telemetry & smooth studio battery glow:**
  - Real-time Left (`L`), Right (`R`), and Charging Case (`C`) battery percentages and in-ear / out-of-ear placement detection.
  - Per-earbud **Green → Yellow → Red** Gaussian studio backlight reflecting each earbud's remaining charge.
  - **Hover battery timer:** Hover over the `L` or `R` battery card to see a live cursor tooltip estimating remaining playback time (automatically calibrates to your actual drain rate during use).
- **Noise Controls:** One-click switching between **Active Noise Cancelling (ANC)**, **Off**, and **Ambient Sound** (plus keyboard shortcuts `1`, `2`, `3`), 3-level Ambient Sound volume (`Low / Medium / High`), and **Noise controls with one earbud**.
- **Touch Controls & Audio Settings:** Master touchpad lock toggle, 6 hardware **Equalizer** presets (`Normal`, `Bass boost`, `Soft`, `Dynamic`, `Clear`, `Treble boost`), and low-latency **Gaming Mode**.
- **Find My Earbuds (in-ear & out-of-ear):** Uses Samsung's Buds FE `FmgRingWhileWearing` command (`166`) when worn and standard start (`160`) when out of ear so earbuds can be located reliably.
- **6-Language UI with Persistent Settings:** Launches in **English** by default. Click the floating bottom-left settings button (`⚙`) to switch between **English**, **Türkçe**, **Français**, **Deutsch**, **Русский**, and **中文** with crisp vector flag icons. Your chosen language is automatically saved and restored across restarts (stored cleanly in `HKCU\Software\GalaxyBudsFE` so no extra files are created).
- **Animated AMOLED Dark & Light Themes:** Smooth circular reveal transition (`650ms`) expanding from the top-right rotating Sun / Moon switch.
- **Unified Graphite Icon:** Matches the real dark graphite Galaxy Buds FE across the `.exe`, window title bar, and taskbar.

## Quick Start

1. Pair and connect your **Samsung Galaxy Buds FE** in Windows Bluetooth Settings.
2. Double-click **`Galaxy Buds FE.exe`**.
3. Use the controls directly or press **`1`** (ANC), **`2`** (Off), or **`3`** (Ambient Sound).
4. Click the floating **`⚙`** button in the bottom-left corner to change language at any time.

## Notes

- Only one app can hold the Bluetooth SPP COM port at a time. If the official Samsung Galaxy Buds app or another Buds client is open, close it and click the connection badge in the top bar to reconnect.
