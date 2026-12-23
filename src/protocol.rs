use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

pub const SOM: u8 = 0xFD;
pub const EOM: u8 = 0xDD;

pub const MSG_STATUS_UPDATED: u8 = 96;
pub const MSG_EXTENDED_STATUS_UPDATED: u8 = 97;
pub const MSG_SET_ANC_WITH_ONE_EARBUD: u8 = 111;
pub const MSG_NOISE_CONTROLS_UPDATE: u8 = 119;
pub const MSG_NOISE_CONTROLS: u8 = 120;
pub const MSG_AMBIENT_VOLUME: u8 = 132;
pub const MSG_ADJUST_SOUND_SYNC: u8 = 133;
pub const MSG_EQUALIZER: u8 = 134;
pub const MSG_LOCK_TOUCHPAD: u8 = 144;
pub const MSG_FIND_MY_EARBUDS_START: u8 = 160;
pub const MSG_FIND_MY_EARBUDS_STOP: u8 = 161;
pub const MSG_FIND_MY_EARBUDS_ON_WEARING_START: u8 = 166;

const GENERIC_READ: u32 = 0x8000_0000;
const GENERIC_WRITE: u32 = 0x4000_0000;
const OPEN_EXISTING: u32 = 3;
const INVALID_HANDLE_VALUE: isize = -1;

const HKEY_LOCAL_MACHINE: isize = 0x8000_0002_u32 as isize;
const KEY_READ: u32 = 0x20019;
const REG_SZ: u32 = 1;

#[repr(C)]
struct CommTimeouts {
    read_interval_timeout: u32,
    read_total_timeout_multiplier: u32,
    read_total_timeout_constant: u32,
    write_total_timeout_multiplier: u32,
    write_total_timeout_constant: u32,
}

#[link(name = "kernel32")]
extern "system" {
    fn CreateFileW(
        lp_file_name: *const u16,
        dw_desired_access: u32,
        dw_share_mode: u32,
        lp_security_attributes: *mut c_void,
        dw_creation_disposition: u32,
        dw_flags_and_attributes: u32,
        h_template_file: isize,
    ) -> isize;
    fn ReadFile(
        h_file: isize,
        lp_buffer: *mut u8,
        n_number_of_bytes_to_read: u32,
        lp_number_of_bytes_read: *mut u32,
        lp_overlapped: *mut c_void,
    ) -> i32;
    fn WriteFile(
        h_file: isize,
        lp_buffer: *const u8,
        n_number_of_bytes_to_write: u32,
        lp_number_of_bytes_written: *mut u32,
        lp_overlapped: *mut c_void,
    ) -> i32;
    fn SetCommTimeouts(h_file: isize, lp_comm_timeouts: *const CommTimeouts) -> i32;
    fn CloseHandle(h_object: isize) -> i32;
}

#[link(name = "advapi32")]
extern "system" {
    fn RegOpenKeyExW(
        h_key: isize,
        lp_sub_key: *const u16,
        ul_options: u32,
        sam_desired: u32,
        phk_result: *mut isize,
    ) -> i32;
    fn RegEnumKeyExW(
        h_key: isize,
        dw_index: u32,
        lp_name: *mut u16,
        lpcch_name: *mut u32,
        lp_reserved: *mut u32,
        lp_class: *mut u16,
        lpcch_class: *mut u32,
        lpft_last_write_time: *mut c_void,
    ) -> i32;
    fn RegQueryValueExW(
        h_key: isize,
        lp_value_name: *const u16,
        lp_reserved: *mut u32,
        lp_type: *mut u32,
        lp_data: *mut u8,
        lpcb_data: *mut u32,
    ) -> i32;
    fn RegCloseKey(h_key: isize) -> i32;
}

fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}

fn reg_enum_subkeys(parent: isize) -> Vec<String> {
    let mut keys = Vec::new();
    let mut idx = 0u32;
    loop {
        let mut buf = [0u16; 256];
        let mut len = buf.len() as u32;
        let rc = unsafe {
            RegEnumKeyExW(
                parent,
                idx,
                buf.as_mut_ptr(),
                &mut len,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
            )
        };
        if rc != 0 {
            break;
        }
        keys.push(String::from_utf16_lossy(&buf[..len as usize]));
        idx += 1;
    }
    keys
}

fn reg_read_string(h_key: isize, value_name: &str) -> Option<String> {
    let name = to_wide(value_name);
    let mut kind = 0u32;
    let mut buf = [0u8; 256];
    let mut len = buf.len() as u32;
    let rc = unsafe {
        RegQueryValueExW(
            h_key,
            name.as_ptr(),
            std::ptr::null_mut(),
            &mut kind,
            buf.as_mut_ptr(),
            &mut len,
        )
    };
    if rc != 0 || kind != REG_SZ || len < 2 {
        return None;
    }
    let words: Vec<u16> = buf[..len as usize]
        .chunks_exact(2)
        .map(|c| u16::from_le_bytes([c[0], c[1]]))
        .take_while(|&w| w != 0)
        .collect();
    Some(String::from_utf16_lossy(&words))
}

/// Pure Win32 Registry lookup for Samsung Galaxy Buds FE Bluetooth SPP COM port (zero subprocesses).
pub fn find_buds_port() -> Option<String> {
    let base = to_wide(r"SYSTEM\CurrentControlSet\Enum\BTHENUM");
    let mut root: isize = 0;
    if unsafe { RegOpenKeyExW(HKEY_LOCAL_MACHINE, base.as_ptr(), 0, KEY_READ, &mut root) } != 0 {
        return None;
    }
    let mut fallback = None;
    for service in reg_enum_subkeys(root) {
        let upper = service.to_ascii_uppercase();
        if !upper.contains("00001101-0000-1000-8000-00805F9B34FB") || !upper.contains("VID&00010075") {
            continue;
        }
        let mut svc_key: isize = 0;
        let svc_w = to_wide(&service);
        if unsafe { RegOpenKeyExW(root, svc_w.as_ptr(), 0, KEY_READ, &mut svc_key) } != 0 {
            continue;
        }
        for inst in reg_enum_subkeys(svc_key) {
            let dp_w = to_wide(&format!(r"{inst}\Device Parameters"));
            let mut dp_key: isize = 0;
            if unsafe { RegOpenKeyExW(svc_key, dp_w.as_ptr(), 0, KEY_READ, &mut dp_key) } == 0 {
                if let Some(port) = reg_read_string(dp_key, "PortName") {
                    if port.starts_with("COM") {
                        unsafe {
                            RegCloseKey(dp_key);
                            RegCloseKey(svc_key);
                        }
                        if upper.contains("PID&A013") {
                            unsafe { RegCloseKey(root) };
                            return Some(port);
                        }
                        if fallback.is_none() {
                            fallback = Some(port);
                        }
                        continue;
                    }
                }
                unsafe { RegCloseKey(dp_key) };
            }
        }
        unsafe { RegCloseKey(svc_key) };
    }
    unsafe { RegCloseKey(root) };
    fallback
}

pub fn crc16_ccitt(data: &[u8]) -> u16 {
    let mut crc: u16 = 0;
    for &b in data {
        crc ^= (b as u16) << 8;
        for _ in 0..8 {
            if (crc & 0x8000) != 0 {
                crc = (crc << 1) ^ 0x1021;
            } else {
                crc <<= 1;
            }
        }
    }
    crc
}

pub fn encode_frame(msg_id: u8, payload: &[u8]) -> Vec<u8> {
    let size = (1 + payload.len() + 2) as u16;
    let mut crc_input = Vec::with_capacity(1 + payload.len());
    crc_input.push(msg_id);
    crc_input.extend_from_slice(payload);
    let crc = crc16_ccitt(&crc_input);

    let mut frame = Vec::with_capacity(1 + 2 + 1 + payload.len() + 2 + 1);
    frame.push(SOM);
    frame.push((size & 0xFF) as u8);
    frame.push((size >> 8) as u8);
    frame.push(msg_id);
    frame.extend_from_slice(payload);
    frame.push((crc & 0xFF) as u8);
    frame.push((crc >> 8) as u8);
    frame.push(EOM);
    frame
}

pub fn parse_frames(buf: &mut Vec<u8>) -> Vec<(u8, Vec<u8>)> {
    let mut frames = Vec::new();
    loop {
        let Some(start) = buf.iter().position(|&b| b == SOM) else {
            buf.clear();
            break;
        };
        if start > 0 {
            buf.drain(..start);
        }
        if buf.len() < 4 {
            break;
        }
        let size = ((buf[1] as usize) | ((buf[2] as usize) << 8)) & 0x3FF;
        let total = 3 + size + 1;
        if size < 3 || total > 512 {
            buf.remove(0);
            continue;
        }
        if buf.len() < total {
            break;
        }
        if buf[total - 1] != EOM {
            buf.remove(0);
            continue;
        }
        let body = &buf[3..total - 3];
        let recv_crc = (buf[total - 3] as u16) | ((buf[total - 2] as u16) << 8);
        let parsed = if !body.is_empty() && crc16_ccitt(body) == recv_crc {
            Some((body[0], body[1..].to_vec()))
        } else {
            None
        };
        buf.drain(..total);
        if let Some(item) = parsed {
            frames.push(item);
        }
    }
    frames
}

pub fn placement_label(code: u8) -> &'static str {
    match code {
        0 => "Bağlı değil",
        1 => "Kulakta",
        2 => "Dışarıda",
        3 => "Kutuda",
        _ => "Bilinmiyor",
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum NoiseMode {
    Off = 0,
    Anc = 1,
    Ambient = 2,
}

impl NoiseMode {
    pub fn from_u8(v: u8) -> Self {
        match v {
            1 => Self::Anc,
            2 => Self::Ambient,
            _ => Self::Off,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Anc => "Aktif gürültü önleme",
            Self::Off => "Kapalı",
            Self::Ambient => "Ortam sesi",
        }
    }

    pub fn short_label(self) -> &'static str {
        match self {
            Self::Anc => "ANC Açık",
            Self::Off => "Kapalı",
            Self::Ambient => "Ortam Sesi",
        }
    }
}

pub const EQ_PRESETS: [&str; 6] = [
    "Normal",
    "Bas güçlendirme",
    "Yumuşak",
    "Dinamik",
    "Net",
    "Tiz güçlendirme",
];

#[derive(Clone)]
pub struct BudsState {
    pub connected: bool,
    pub port: Option<String>,
    pub error: Option<String>,
    pub battery_l: Option<u8>,
    pub battery_r: Option<u8>,
    pub battery_case: Option<u8>,
    pub placement_l: u8,
    pub placement_r: u8,
    pub noise_mode: NoiseMode,
    pub ambient_volume: u8,
    pub one_earbud_anc: bool,
    pub eq_preset: u8,
    pub touch_enabled: bool,
    pub game_mode: bool,
    pub finding: bool,
    pub updated_at: f64,
}

impl Default for BudsState {
    fn default() -> Self {
        Self {
            connected: false,
            port: None,
            error: Some("Bağlanıyor...".into()),
            battery_l: None,
            battery_r: None,
            battery_case: None,
            placement_l: 0,
            placement_r: 0,
            noise_mode: NoiseMode::Off,
            ambient_volume: 1,
            one_earbud_anc: false,
            eq_preset: 0,
            touch_enabled: true,
            game_mode: false,
            finding: false,
            updated_at: 0.0,
        }
    }
}

fn now_secs() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs_f64())
        .unwrap_or(0.0)
}

pub struct BudsController {
    inner: Arc<Mutex<(BudsState, Option<isize>)>>,
    on_change: Arc<dyn Fn() + Send + Sync>,
    stop: Arc<AtomicBool>,
}

impl BudsController {
    pub fn start(on_change: Arc<dyn Fn() + Send + Sync>) -> Self {
        let inner = Arc::new(Mutex::new((BudsState::default(), None)));
        let stop = Arc::new(AtomicBool::new(false));

        let inner_bg = Arc::clone(&inner);
        let cb_bg = Arc::clone(&on_change);
        let stop_bg = Arc::clone(&stop);
        thread::spawn(move || Self::worker_loop(inner_bg, cb_bg, stop_bg));

        Self {
            inner,
            on_change,
            stop,
        }
    }

    pub fn snapshot(&self) -> BudsState {
        self.inner.lock().unwrap().0.clone()
    }

    fn close_handle_locked(handle: &mut Option<isize>) {
        if let Some(h) = handle.take() {
            unsafe { CloseHandle(h) };
        }
    }

    fn open_port(port: &str) -> Option<isize> {
        let wide = to_wide(&format!(r"\\.\{port}"));
        let h = unsafe {
            CreateFileW(
                wide.as_ptr(),
                GENERIC_READ | GENERIC_WRITE,
                0,
                std::ptr::null_mut(),
                OPEN_EXISTING,
                0,
                0,
            )
        };
        if h == INVALID_HANDLE_VALUE || h == 0 {
            return None;
        }
        let timeouts = CommTimeouts {
            read_interval_timeout: 40,
            read_total_timeout_multiplier: 0,
            read_total_timeout_constant: 250,
            write_total_timeout_multiplier: 0,
            write_total_timeout_constant: 1000,
        };
        unsafe { SetCommTimeouts(h, &timeouts) };
        Some(h)
    }

    fn apply_frame(state: &mut BudsState, msg_id: u8, payload: &[u8]) -> bool {
        match msg_id {
            MSG_EXTENDED_STATUS_UPDATED if payload.len() >= 29 => {
                state.battery_l = Some(payload[2]);
                state.battery_r = Some(payload[3]);
                state.placement_l = (payload[6] & 0xF0) >> 4;
                state.placement_r = payload[6] & 0x0F;
                state.battery_case = (1..=100).contains(&payload[7]).then_some(payload[7]);
                state.game_mode = payload[8] == 1;
                state.eq_preset = if payload[9] < 6 { payload[9] } else { 0 };
                state.touch_enabled = (payload[10] & 0x80) == 0x80;
                state.noise_mode = NoiseMode::from_u8(payload[12]);
                state.ambient_volume = payload[23].min(2);
                state.one_earbud_anc = payload[28] == 1;
                true
            }
            MSG_STATUS_UPDATED if payload.len() >= 7 => {
                // StatusUpdateDecoder: [0]=Rev, [1]=BatL, [2]=BatR, [3]=IsCoupled, [4]=Main, [5]=Placement, [6]=BatCase
                if payload[1] <= 100 {
                    state.battery_l = Some(payload[1]);
                }
                if payload[2] <= 100 {
                    state.battery_r = Some(payload[2]);
                }
                state.placement_l = (payload[5] & 0xF0) >> 4;
                state.placement_r = payload[5] & 0x0F;
                state.battery_case = (1..=100).contains(&payload[6]).then_some(payload[6]);
                true
            }
            MSG_NOISE_CONTROLS_UPDATE if !payload.is_empty() => {
                state.noise_mode = NoiseMode::from_u8(payload[0]);
                true
            }
            MSG_FIND_MY_EARBUDS_STOP => {
                state.finding = false;
                true
            }
            _ => false,
        }
    }

    fn worker_loop(
        inner: Arc<Mutex<(BudsState, Option<isize>)>>,
        on_change: Arc<dyn Fn() + Send + Sync>,
        stop: Arc<AtomicBool>,
    ) {
        let mut raw = Vec::with_capacity(1024);
        let mut chunk = [0u8; 1024];

        while !stop.load(Ordering::Relaxed) {
            let (handle, existing_port) = {
                let g = inner.lock().unwrap();
                (g.1, g.0.port.clone())
            };

            if handle.is_none() {
                let Some(port) = existing_port.or_else(find_buds_port) else {
                    {
                        let mut g = inner.lock().unwrap();
                        g.0.connected = false;
                        g.0.error = Some("Galaxy Buds FE Bluetooth bağlantısı bulunamadı.".into());
                        g.0.updated_at = now_secs();
                    }
                    on_change();
                    thread::sleep(Duration::from_millis(2000));
                    continue;
                };

                if let Some(h) = Self::open_port(&port) {
                    raw.clear();
                    {
                        let mut g = inner.lock().unwrap();
                        g.1 = Some(h);
                        g.0.connected = true;
                        g.0.port = Some(port);
                        g.0.error = None;
                        g.0.updated_at = now_secs();
                    }
                    on_change();
                } else {
                    {
                        let mut g = inner.lock().unwrap();
                        g.0.connected = false;
                        g.0.port = None;
                        g.0.error = Some(format!(
                            "{port} açılamadı. Kulaklığın bağlı olduğundan emin ol."
                        ));
                        g.0.updated_at = now_secs();
                    }
                    on_change();
                    thread::sleep(Duration::from_millis(2000));
                    continue;
                }
            }

            let h = match inner.lock().unwrap().1 {
                Some(h) => h,
                None => continue,
            };

            let mut read_n: u32 = 0;
            let ok = unsafe {
                ReadFile(
                    h,
                    chunk.as_mut_ptr(),
                    chunk.len() as u32,
                    &mut read_n,
                    std::ptr::null_mut(),
                )
            };
            if ok == 0 {
                {
                    let mut g = inner.lock().unwrap();
                    Self::close_handle_locked(&mut g.1);
                    g.0.connected = false;
                    g.0.error = Some("Bağlantı koptu, yeniden bağlanılıyor...".into());
                    g.0.updated_at = now_secs();
                }
                on_change();
                thread::sleep(Duration::from_millis(1500));
                continue;
            }
            if read_n > 0 {
                raw.extend_from_slice(&chunk[..read_n as usize]);
                let frames = parse_frames(&mut raw);
                if !frames.is_empty() {
                    let mut changed = false;
                    {
                        let mut g = inner.lock().unwrap();
                        for (id, payload) in frames {
                            if Self::apply_frame(&mut g.0, id, &payload) {
                                changed = true;
                            }
                        }
                        if changed {
                            g.0.updated_at = now_secs();
                        }
                    }
                    if changed {
                        on_change();
                    }
                }
            }
        }

        let mut g = inner.lock().unwrap();
        Self::close_handle_locked(&mut g.1);
    }

    pub fn send(&self, msg_id: u8, payload: &[u8]) -> bool {
        let frame = encode_frame(msg_id, payload);
        let h = match self.inner.lock().unwrap().1 {
            Some(h) => h,
            None => return false,
        };
        let mut written: u32 = 0;
        let ok = unsafe {
            WriteFile(
                h,
                frame.as_ptr(),
                frame.len() as u32,
                &mut written,
                std::ptr::null_mut(),
            )
        };
        ok != 0 && written as usize == frame.len()
    }

    pub fn reconnect(&self) {
        {
            let mut g = self.inner.lock().unwrap();
            Self::close_handle_locked(&mut g.1);
            g.0.port = None;
            g.0.connected = false;
            g.0.error = Some("Bağlanıyor...".into());
            g.0.updated_at = now_secs();
        }
        (self.on_change)();
    }

    pub fn set_noise_mode(&self, mode: NoiseMode) -> bool {
        let st = self.snapshot();
        if !st.connected {
            return false;
        }
        let one_in = (st.placement_l == 1) ^ (st.placement_r == 1);
        if mode != NoiseMode::Off && one_in && !st.one_earbud_anc {
            let _ = self.send(MSG_SET_ANC_WITH_ONE_EARBUD, &[1]);
            self.inner.lock().unwrap().0.one_earbud_anc = true;
            thread::sleep(Duration::from_millis(120));
        }
        if !self.send(MSG_NOISE_CONTROLS, &[mode as u8]) {
            return false;
        }
        {
            let mut g = self.inner.lock().unwrap();
            g.0.noise_mode = mode;
            g.0.updated_at = now_secs();
        }
        (self.on_change)();
        true
    }

    pub fn set_ambient_volume(&self, vol: u8) -> bool {
        let vol = vol.min(2);
        if !self.send(MSG_AMBIENT_VOLUME, &[vol]) {
            return false;
        }
        {
            let mut g = self.inner.lock().unwrap();
            g.0.ambient_volume = vol;
            g.0.updated_at = now_secs();
        }
        (self.on_change)();
        true
    }

    pub fn set_one_earbud_anc(&self, on: bool) -> bool {
        if !self.send(MSG_SET_ANC_WITH_ONE_EARBUD, &[u8::from(on)]) {
            return false;
        }
        {
            let mut g = self.inner.lock().unwrap();
            g.0.one_earbud_anc = on;
            g.0.updated_at = now_secs();
        }
        (self.on_change)();
        true
    }

    pub fn set_eq_preset(&self, preset: u8) -> bool {
        let preset = preset.min(5);
        if !self.send(MSG_EQUALIZER, &[preset]) {
            return false;
        }
        {
            let mut g = self.inner.lock().unwrap();
            g.0.eq_preset = preset;
            g.0.updated_at = now_secs();
        }
        (self.on_change)();
        true
    }

    pub fn set_touch_enabled(&self, on: bool) -> bool {
        let payload = [u8::from(on), 1, 1, 1, 1, 1, 1];
        if !self.send(MSG_LOCK_TOUCHPAD, &payload) {
            return false;
        }
        {
            let mut g = self.inner.lock().unwrap();
            g.0.touch_enabled = on;
            g.0.updated_at = now_secs();
        }
        (self.on_change)();
        true
    }

    pub fn set_game_mode(&self, on: bool) -> bool {
        if !self.send(MSG_ADJUST_SOUND_SYNC, &[u8::from(on)]) {
            return false;
        }
        {
            let mut g = self.inner.lock().unwrap();
            g.0.game_mode = on;
            g.0.updated_at = now_secs();
        }
        (self.on_change)();
        true
    }

    pub fn set_finding(&self, on: bool) -> bool {
        let st = self.snapshot();
        let ok = if on {
            // Buds FE supports FmgRingWhileWearing (166): rings even while worn, unlike 160 which is muted in-ear.
            let wearing = st.placement_l == 1 || st.placement_r == 1;
            if wearing {
                self.send(MSG_FIND_MY_EARBUDS_ON_WEARING_START, &[])
            } else {
                self.send(MSG_FIND_MY_EARBUDS_START, &[])
            }
        } else {
            self.send(MSG_FIND_MY_EARBUDS_STOP, &[])
        };
        if !ok {
            return false;
        }
        {
            let mut g = self.inner.lock().unwrap();
            g.0.finding = on;
            g.0.updated_at = now_secs();
        }
        (self.on_change)();
        true
    }

    pub fn stop(&self) {
        self.stop.store(true, Ordering::Relaxed);
        let mut g = self.inner.lock().unwrap();
        Self::close_handle_locked(&mut g.1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_and_parses_live_buds_fe_packet() {
        let frame = encode_frame(MSG_NOISE_CONTROLS, &[1]);
        assert_eq!(frame, [0xFD, 0x04, 0x00, 0x78, 0x01, 0xD1, 0x91, 0xDD]);

        let hex = "FD33086103064948010111000001BD6601004A014A01030004660001001000000100110200000000D0A30F00A0030F00E8000000ADABDD";
        let mut bytes: Vec<u8> = (0..hex.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap())
            .collect();
        let frames = parse_frames(&mut bytes);
        assert_eq!(frames.len(), 1);
        let mut st = BudsState::default();
        assert!(BudsController::apply_frame(&mut st, frames[0].0, &frames[0].1));
        assert_eq!(st.battery_l, Some(0x49));
        assert_eq!(st.battery_r, Some(0x48));
        assert_eq!(st.noise_mode, NoiseMode::Anc);
        assert!(st.one_earbud_anc);
        assert!(st.touch_enabled);

        // Verify MSG_STATUS_UPDATED (0x60) does not mistake IsCoupled (payload[3]=1) for BatteryR
        let status_payload = [0x03, 88, 64, 1, 0, 0x11, 0, 0];
        assert!(BudsController::apply_frame(&mut st, MSG_STATUS_UPDATED, &status_payload));
        assert_eq!(st.battery_l, Some(88));
        assert_eq!(st.battery_r, Some(64));
        assert_eq!(st.placement_l, 1);
        assert_eq!(st.placement_r, 1);
    }
}
