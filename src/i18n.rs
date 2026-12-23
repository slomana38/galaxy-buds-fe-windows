use eframe::egui::{
    Color32, Context, CornerRadius, FontData, FontDefinitions, FontFamily, Painter, Pos2, Rect,
    Shape, Stroke, StrokeKind, Vec2,
};
use std::f32::consts::PI;
use std::sync::Arc;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Lang {
    #[default]
    En,
    Tr,
    Fr,
    De,
    Ru,
    Zh,
}

pub const ALL_LANGS: [Lang; 6] = [Lang::En, Lang::Tr, Lang::Fr, Lang::De, Lang::Ru, Lang::Zh];

impl Lang {
    pub fn code(self) -> &'static str {
        match self {
            Lang::En => "en",
            Lang::Tr => "tr",
            Lang::Fr => "fr",
            Lang::De => "de",
            Lang::Ru => "ru",
            Lang::Zh => "zh",
        }
    }

    pub fn from_code(s: &str) -> Option<Self> {
        match s.trim() {
            "en" => Some(Lang::En),
            "tr" => Some(Lang::Tr),
            "fr" => Some(Lang::Fr),
            "de" => Some(Lang::De),
            "ru" => Some(Lang::Ru),
            "zh" => Some(Lang::Zh),
            _ => None,
        }
    }

    pub fn native_name(self) -> &'static str {
        match self {
            Lang::En => "English",
            Lang::Tr => "Türkçe",
            Lang::Fr => "Français",
            Lang::De => "Deutsch",
            Lang::Ru => "Русский",
            Lang::Zh => "中文",
        }
    }
}

const HKEY_CURRENT_USER: isize = 0x8000_0001_u32 as isize;
const KEY_READ: u32 = 0x20019;
const REG_SZ: u32 = 1;

#[link(name = "advapi32")]
extern "system" {
    fn RegOpenKeyExW(
        h_key: isize,
        lp_sub_key: *const u16,
        ul_options: u32,
        sam_desired: u32,
        phk_result: *mut isize,
    ) -> i32;
    fn RegCreateKeyExW(
        h_key: isize,
        lp_sub_key: *const u16,
        reserved: u32,
        lp_class: *const u16,
        dw_options: u32,
        sam_desired: u32,
        lp_security_attributes: *mut std::ffi::c_void,
        phk_result: *mut isize,
        lpdw_disposition: *mut u32,
    ) -> i32;
    fn RegQueryValueExW(
        h_key: isize,
        lp_value_name: *const u16,
        lp_reserved: *mut u32,
        lp_type: *mut u32,
        lp_data: *mut u8,
        lpcb_data: *mut u32,
    ) -> i32;
    fn RegSetValueExW(
        h_key: isize,
        lp_value_name: *const u16,
        reserved: u32,
        dw_type: u32,
        lp_data: *const u8,
        cb_data: u32,
    ) -> i32;
    fn RegCloseKey(h_key: isize) -> i32;
}

fn wide_z(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}

pub fn load_saved_lang() -> Lang {
    let sub = wide_z(r"Software\GalaxyBudsFE");
    let val = wide_z("Lang");
    let mut h_key: isize = 0;
    if unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, sub.as_ptr(), 0, KEY_READ, &mut h_key) } != 0 {
        return Lang::default();
    }
    let mut kind = 0u32;
    let mut buf = [0u8; 64];
    let mut len = buf.len() as u32;
    let rc = unsafe {
        RegQueryValueExW(
            h_key,
            val.as_ptr(),
            std::ptr::null_mut(),
            &mut kind,
            buf.as_mut_ptr(),
            &mut len,
        )
    };
    unsafe { RegCloseKey(h_key) };
    if rc != 0 || kind != REG_SZ || len < 2 {
        return Lang::default();
    }
    let words: Vec<u16> = buf[..len as usize]
        .chunks_exact(2)
        .map(|c| u16::from_le_bytes([c[0], c[1]]))
        .take_while(|&w| w != 0)
        .collect();
    Lang::from_code(&String::from_utf16_lossy(&words)).unwrap_or_default()
}

pub fn save_lang(lang: Lang) {
    let sub = wide_z(r"Software\GalaxyBudsFE");
    let val = wide_z("Lang");
    let data = wide_z(lang.code());
    let mut h_key: isize = 0;
    let mut disp = 0u32;
    const KEY_WRITE: u32 = 0x20006;
    if unsafe {
        RegCreateKeyExW(
            HKEY_CURRENT_USER,
            sub.as_ptr(),
            0,
            std::ptr::null(),
            0,
            KEY_WRITE,
            std::ptr::null_mut(),
            &mut h_key,
            &mut disp,
        )
    } == 0
    {
        unsafe {
            RegSetValueExW(
                h_key,
                val.as_ptr(),
                0,
                REG_SZ,
                data.as_ptr() as *const u8,
                (data.len() * 2) as u32,
            );
            RegCloseKey(h_key);
        }
    }
}

pub struct Strings {
    // Header
    pub connected: &'static str,
    pub disconnected: &'static str,
    pub connecting: &'static str,
    pub reconnecting_toast: &'static str,
    pub retry: &'static str,
    pub connection_waiting: &'static str,
    pub waiting_badge: &'static str,

    // Battery & placement
    pub charging_case: &'static str,

    // Noise controls
    pub noise_controls: &'static str,
    pub anc: &'static str,
    pub anc_multiline: &'static str,
    pub off: &'static str,
    pub ambient: &'static str,
    pub anc_short: &'static str,
    pub ambient_short: &'static str,
    pub off_short: &'static str,
    pub anc_off_toast: &'static str,
    pub ambient_volume: &'static str,
    pub vol_low: &'static str,
    pub vol_mid: &'static str,
    pub vol_high: &'static str,
    pub one_earbud_title: &'static str,
    pub one_earbud_desc: &'static str,
    pub one_earbud_on_toast: &'static str,
    pub one_earbud_off_toast: &'static str,

    // Touch controls
    pub touch_title: &'static str,
    pub touch_desc: &'static str,
    pub touch_on_toast: &'static str,
    pub touch_off_toast: &'static str,
    pub touch_chips: [&'static str; 4],

    // Equalizer
    pub equalizer: &'static str,
    pub eq_presets: [&'static str; 6],

    // Earbuds settings
    pub game_mode_title: &'static str,
    pub game_mode_desc: &'static str,
    pub game_on_toast: &'static str,
    pub game_off_toast: &'static str,

    // Find my earbuds
    pub find_title: &'static str,
    pub find_desc: &'static str,
    pub find_start: &'static str,
    pub find_stop: &'static str,
    pub find_ringing_toast: &'static str,
    pub find_stopped_toast: &'static str,
    pub find_wearing_hint: &'static str,

    // Settings popup
    pub settings_title: &'static str,
    pub language_section: &'static str,
}

static STRINGS_TR: Strings = Strings {
    connected: "Bağlı",
    disconnected: "Bağlı değil",
    connecting: "Bağlanıyor...",
    reconnecting_toast: "Yeniden bağlanılıyor...",
    retry: "Tekrar dene",
    connection_waiting: "Bağlantı bekleniyor",
    waiting_badge: "Bekleniyor",

    charging_case: "Şarj kutusu",

    noise_controls: "Gürültü kontrolleri",
    anc: "Aktif gürültü önleme",
    anc_multiline: "Aktif gürültü\nönleme",
    off: "Kapalı",
    ambient: "Ortam sesi",
    anc_short: "ANC Açık",
    ambient_short: "Ortam Sesi",
    off_short: "Kapalı",
    anc_off_toast: "Gürültü kontrolü kapatıldı",
    ambient_volume: "Ortam sesi seviyesi",
    vol_low: "Düşük",
    vol_mid: "Orta",
    vol_high: "Yüksek",
    one_earbud_title: "Tek kulaklıkla gürültü kontrolleri",
    one_earbud_desc: "Tek kulaklık takılıyken de ANC ve Ortam sesi açılabilir",
    one_earbud_on_toast: "Tek kulaklıkla ANC açıldı",
    one_earbud_off_toast: "Tek kulaklıkla ANC kapatıldı",

    touch_title: "Dokunmatik kontroller",
    touch_desc: "Kulaklık dokunma hareketlerini aç veya kilitle",
    touch_on_toast: "Dokunmatik kontroller açıldı",
    touch_off_toast: "Dokunmatik kontroller kilitlendi",
    touch_chips: [
        "1× Oynat / Duraklat",
        "2× Sonraki",
        "3× Önceki",
        "Basılı tut · ANC",
    ],

    equalizer: "Ekolayzır",
    eq_presets: [
        "Normal",
        "Bas güçlendirme",
        "Yumuşak",
        "Dinamik",
        "Net",
        "Tiz güçlendirme",
    ],

    game_mode_title: "Oyun modu",
    game_mode_desc: "Video ve oyunlarda ses gecikmesini azaltır",
    game_on_toast: "Oyun modu açıldı",
    game_off_toast: "Oyun modu kapatıldı",

    find_title: "Kulaklıklarımı bul",
    find_desc: "Kulaklıklardan yüksek sesli uyarı çalar",
    find_start: "Başlat",
    find_stop: "Durdur",
    find_ringing_toast: "Kulaklıklar çalıyor...",
    find_stopped_toast: "Durduruldu",
    find_wearing_hint: "Kulaklıkları kulağından çıkarıp başlat",

    settings_title: "Ayarlar",
    language_section: "Dil",
};

static STRINGS_EN: Strings = Strings {
    connected: "Connected",
    disconnected: "Disconnected",
    connecting: "Connecting...",
    reconnecting_toast: "Reconnecting...",
    retry: "Retry",
    connection_waiting: "Waiting for connection",
    waiting_badge: "Waiting",

    charging_case: "Charging case",

    noise_controls: "Noise controls",
    anc: "Active noise canceling",
    anc_multiline: "Active noise\ncanceling",
    off: "Off",
    ambient: "Ambient sound",
    anc_short: "ANC On",
    ambient_short: "Ambient",
    off_short: "Off",
    anc_off_toast: "Noise controls turned off",
    ambient_volume: "Ambient sound volume",
    vol_low: "Low",
    vol_mid: "Medium",
    vol_high: "High",
    one_earbud_title: "Noise controls with one earbud",
    one_earbud_desc: "Allow ANC and Ambient sound while wearing a single earbud",
    one_earbud_on_toast: "One-earbud ANC turned on",
    one_earbud_off_toast: "One-earbud ANC turned off",

    touch_title: "Touch controls",
    touch_desc: "Enable or lock earbud touch gestures",
    touch_on_toast: "Touch controls enabled",
    touch_off_toast: "Touch controls locked",
    touch_chips: ["1× Play / Pause", "2× Next", "3× Previous", "Hold · ANC"],

    equalizer: "Equalizer",
    eq_presets: [
        "Normal",
        "Bass boost",
        "Soft",
        "Dynamic",
        "Clear",
        "Treble boost",
    ],

    game_mode_title: "Game mode",
    game_mode_desc: "Reduces audio delay for videos and games",
    game_on_toast: "Game mode turned on",
    game_off_toast: "Game mode turned off",

    find_title: "Find my earbuds",
    find_desc: "Plays a loud beep from your earbuds",
    find_start: "Start",
    find_stop: "Stop",
    find_ringing_toast: "Earbuds are ringing...",
    find_stopped_toast: "Stopped",
    find_wearing_hint: "Remove earbuds before starting",

    settings_title: "Settings",
    language_section: "Language",
};

static STRINGS_FR: Strings = Strings {
    connected: "Connecté",
    disconnected: "Déconnecté",
    connecting: "Connexion...",
    reconnecting_toast: "Reconnexion...",
    retry: "Réessayer",
    connection_waiting: "En attente de connexion",
    waiting_badge: "En attente",

    charging_case: "Boîtier de charge",

    noise_controls: "Contrôle du bruit",
    anc: "Réduction active du bruit",
    anc_multiline: "Réduction\ndu bruit",
    off: "Désactivé",
    ambient: "Son environnant",
    anc_short: "RBA Activé",
    ambient_short: "Ambiant",
    off_short: "Désactivé",
    anc_off_toast: "Contrôle du bruit désactivé",
    ambient_volume: "Volume du son environnant",
    vol_low: "Bas",
    vol_mid: "Moyen",
    vol_high: "Élevé",
    one_earbud_title: "Contrôle du bruit avec un écouteur",
    one_earbud_desc: "Autoriser RBA et Son environnant avec un seul écouteur",
    one_earbud_on_toast: "RBA un écouteur activée",
    one_earbud_off_toast: "RBA un écouteur désactivée",

    touch_title: "Commandes tactiles",
    touch_desc: "Activer ou verrouiller les gestes tactiles",
    touch_on_toast: "Commandes tactiles activées",
    touch_off_toast: "Commandes tactiles verrouillées",
    touch_chips: ["1× Lecture / Pause", "2× Suivant", "3× Précédent", "Maintenir · RBA"],

    equalizer: "Égaliseur",
    eq_presets: [
        "Normal",
        "Amplification basses",
        "Doux",
        "Dynamique",
        "Clair",
        "Amplification aigus",
    ],

    game_mode_title: "Mode jeu",
    game_mode_desc: "Réduit la latence audio pour les vidéos et jeux",
    game_on_toast: "Mode jeu activé",
    game_off_toast: "Mode jeu désactivé",

    find_title: "Localiser mes écouteurs",
    find_desc: "Émet un signal sonore fort depuis les écouteurs",
    find_start: "Démarrer",
    find_stop: "Arrêter",
    find_ringing_toast: "Les écouteurs sonnent...",
    find_stopped_toast: "Arrêté",
    find_wearing_hint: "Retirez les écouteurs avant de démarrer",

    settings_title: "Paramètres",
    language_section: "Langue",
};

static STRINGS_DE: Strings = Strings {
    connected: "Verbunden",
    disconnected: "Getrennt",
    connecting: "Verbinden...",
    reconnecting_toast: "Verbindung wird hergestellt...",
    retry: "Wiederholen",
    connection_waiting: "Warte auf Verbindung",
    waiting_badge: "Wartet",

    charging_case: "Ladeetui",

    noise_controls: "Geräuschsteuerung",
    anc: "Aktive Geräuschunterdrückung",
    anc_multiline: "Aktive\nGeräuschunt.",
    off: "Aus",
    ambient: "Umgebungsgeräusche",
    anc_short: "ANC Ein",
    ambient_short: "Umgebung",
    off_short: "Aus",
    anc_off_toast: "Geräuschsteuerung ausgeschaltet",
    ambient_volume: "Lautstärke der Umgebung",
    vol_low: "Niedrig",
    vol_mid: "Mittel",
    vol_high: "Hoch",
    one_earbud_title: "Geräuschsteuerung mit einem Ohrhörer",
    one_earbud_desc: "ANC und Umgebung auch mit nur einem Ohrhörer nutzen",
    one_earbud_on_toast: "Einzel-Ohrhörer-ANC eingeschaltet",
    one_earbud_off_toast: "Einzel-Ohrhörer-ANC ausgeschaltet",

    touch_title: "Touch-Steuerung",
    touch_desc: "Touch-Gesten der Ohrhörer aktivieren oder sperren",
    touch_on_toast: "Touch-Steuerung aktiviert",
    touch_off_toast: "Touch-Steuerung gesperrt",
    touch_chips: ["1× Wiedergabe / Pause", "2× Weiter", "3× Zurück", "Halten · ANC"],

    equalizer: "Equalizer",
    eq_presets: [
        "Normal",
        "Bass-Boost",
        "Sanft",
        "Dynamisch",
        "Klar",
        "Höhen-Boost",
    ],

    game_mode_title: "Spielmodus",
    game_mode_desc: "Verringert Audioverzögerung bei Videos und Spielen",
    game_on_toast: "Spielmodus eingeschaltet",
    game_off_toast: "Spielmodus ausgeschaltet",

    find_title: "Meine Ohrhörer finden",
    find_desc: "Spielt einen lauten Ton über die Ohrhörer ab",
    find_start: "Start",
    find_stop: "Stopp",
    find_ringing_toast: "Ohrhörer klingeln...",
    find_stopped_toast: "Gestoppt",
    find_wearing_hint: "Ohrhörer vor dem Start herausnehmen",

    settings_title: "Einstellungen",
    language_section: "Sprache",
};

static STRINGS_RU: Strings = Strings {
    connected: "Подключено",
    disconnected: "Отключено",
    connecting: "Подключение...",
    reconnecting_toast: "Переподключение...",
    retry: "Повторить",
    connection_waiting: "Ожидание подключения",
    waiting_badge: "Ожидание",

    charging_case: "Зарядный чехол",

    noise_controls: "Управление шумом",
    anc: "Активное шумоподавление",
    anc_multiline: "Активное\nшумоподавл.",
    off: "Выкл",
    ambient: "Звуковой фон",
    anc_short: "ANC Вкл",
    ambient_short: "Фон",
    off_short: "Выкл",
    anc_off_toast: "Управление шумом выключено",
    ambient_volume: "Громкость звукового фона",
    vol_low: "Низкая",
    vol_mid: "Средняя",
    vol_high: "Высокая",
    one_earbud_title: "Управление шумом с одним наушником",
    one_earbud_desc: "Разрешить ANC и звуковой фон в одном наушнике",
    one_earbud_on_toast: "ANC для одного наушника включено",
    one_earbud_off_toast: "ANC для одного наушника выключено",

    touch_title: "Сенсорное управление",
    touch_desc: "Включить или заблокировать касания на наушниках",
    touch_on_toast: "Сенсорное управление включено",
    touch_off_toast: "Сенсорное управление заблокировано",
    touch_chips: ["1× Пауза / Пуск", "2× Далее", "3× Назад", "Удерж. · ANC"],

    equalizer: "Эквалайзер",
    eq_presets: [
        "Обычный",
        "Усиление басов",
        "Мягкий",
        "Динамичный",
        "Чёткий",
        "Усиление высоких",
    ],

    game_mode_title: "Игровой режим",
    game_mode_desc: "Снижает задержку звука в видео и играх",
    game_on_toast: "Игровой режим включён",
    game_off_toast: "Игровой режим выключен",

    find_title: "Поиск наушников",
    find_desc: "Воспроизводит громкий звуковой сигнал",
    find_start: "Начать",
    find_stop: "Стоп",
    find_ringing_toast: "Наушники звенят...",
    find_stopped_toast: "Остановлено",
    find_wearing_hint: "Снимите наушники перед запуском",

    settings_title: "Настройки",
    language_section: "Язык",
};

static STRINGS_ZH: Strings = Strings {
    connected: "已连接",
    disconnected: "未连接",
    connecting: "正在连接...",
    reconnecting_toast: "正在重新连接...",
    retry: "重试",
    connection_waiting: "等待连接",
    waiting_badge: "等待中",

    charging_case: "充电盒",

    noise_controls: "噪音控制",
    anc: "主动降噪",
    anc_multiline: "主动降噪",
    off: "关闭",
    ambient: "环境音",
    anc_short: "降噪开",
    ambient_short: "环境音",
    off_short: "关闭",
    anc_off_toast: "已关闭噪音控制",
    ambient_volume: "环境音音量",
    vol_low: "低",
    vol_mid: "中",
    vol_high: "高",
    one_earbud_title: "单耳佩戴时开启噪音控制",
    one_earbud_desc: "仅佩戴单只耳机时也可开启降噪和环境音",
    one_earbud_on_toast: "已开启单耳降噪",
    one_earbud_off_toast: "已关闭单耳降噪",

    touch_title: "触控操作",
    touch_desc: "开启或锁定耳机触控手势",
    touch_on_toast: "已开启触控操作",
    touch_off_toast: "已锁定触控操作",
    touch_chips: ["1× 播放 / 暂停", "2× 下一曲", "3× 上一曲", "长按 · 降噪"],

    equalizer: "均衡器",
    eq_presets: ["正常", "低音增强", "柔和", "动感", "清晰", "高音增强"],

    game_mode_title: "游戏模式",
    game_mode_desc: "降低视频和游戏时的音频延迟",
    game_on_toast: "已开启游戏模式",
    game_off_toast: "已关闭游戏模式",

    find_title: "查找我的耳机",
    find_desc: "从耳机发出响亮的提示音",
    find_start: "开始",
    find_stop: "停止",
    find_ringing_toast: "耳机正在响铃...",
    find_stopped_toast: "已停止",
    find_wearing_hint: "请先取下耳机再开始查找",

    settings_title: "设置",
    language_section: "语言",
};

pub fn strings(lang: Lang) -> &'static Strings {
    match lang {
        Lang::Tr => &STRINGS_TR,
        Lang::En => &STRINGS_EN,
        Lang::Fr => &STRINGS_FR,
        Lang::De => &STRINGS_DE,
        Lang::Ru => &STRINGS_RU,
        Lang::Zh => &STRINGS_ZH,
    }
}

pub fn placement_label(lang: Lang, code: u8) -> &'static str {
    match (lang, code) {
        (Lang::Tr, 0) => "Bağlı değil",
        (Lang::Tr, 1) => "Kulakta",
        (Lang::Tr, 2) => "Dışarıda",
        (Lang::Tr, 3) => "Kutuda",
        (Lang::Tr, _) => "Bilinmiyor",

        (Lang::En, 0) => "Disconnected",
        (Lang::En, 1) => "In ear",
        (Lang::En, 2) => "Out of ear",
        (Lang::En, 3) => "In case",
        (Lang::En, _) => "Unknown",

        (Lang::Fr, 0) => "Déconnecté",
        (Lang::Fr, 1) => "Dans l'oreille",
        (Lang::Fr, 2) => "Hors de l'oreille",
        (Lang::Fr, 3) => "Dans le boîtier",
        (Lang::Fr, _) => "Inconnu",

        (Lang::De, 0) => "Getrennt",
        (Lang::De, 1) => "Im Ohr",
        (Lang::De, 2) => "Außerhalb",
        (Lang::De, 3) => "Im Etui",
        (Lang::De, _) => "Unbekannt",

        (Lang::Ru, 0) => "Отключено",
        (Lang::Ru, 1) => "В ухе",
        (Lang::Ru, 2) => "Не в ухе",
        (Lang::Ru, 3) => "В чехле",
        (Lang::Ru, _) => "Неизвестно",

        (Lang::Zh, 0) => "已断开",
        (Lang::Zh, 1) => "已佩戴",
        (Lang::Zh, 2) => "已取下",
        (Lang::Zh, 3) => "在盒内",
        (Lang::Zh, _) => "未知",
    }
}

pub fn eta_remaining(lang: Lang, hours: u32, mins: u32, live: bool) -> String {
    match lang {
        Lang::Tr => {
            let tag = if live { "canlı hız" } else { "tahmini" };
            if hours > 0 {
                format!("~{hours} sa {mins} dk kaldı · {tag}")
            } else {
                format!("~{mins} dk kaldı · {tag}")
            }
        }
        Lang::En => {
            let tag = if live { "live rate" } else { "est." };
            if hours > 0 {
                format!("~{hours}h {mins}m left · {tag}")
            } else {
                format!("~{mins}m left · {tag}")
            }
        }
        Lang::Fr => {
            let tag = if live { "réel" } else { "est." };
            if hours > 0 {
                format!("~{hours} h {mins} min restantes · {tag}")
            } else {
                format!("~{mins} min restantes · {tag}")
            }
        }
        Lang::De => {
            let tag = if live { "live" } else { "gesch." };
            if hours > 0 {
                format!("~{hours} Std. {mins} Min. übrig · {tag}")
            } else {
                format!("~{mins} Min. übrig · {tag}")
            }
        }
        Lang::Ru => {
            let tag = if live { "текущ." } else { "оценка" };
            if hours > 0 {
                format!("~{hours} ч {mins} мин осталось · {tag}")
            } else {
                format!("~{mins} мин осталось · {tag}")
            }
        }
        Lang::Zh => {
            let tag = if live { "实时" } else { "预估" };
            if hours > 0 {
                format!("约剩余 {hours} 小时 {mins} 分钟 · {tag}")
            } else {
                format!("约剩余 {mins} 分钟 · {tag}")
            }
        }
    }
}

pub fn ambient_vol_toast(lang: Lang, vol_label: &str) -> String {
    match lang {
        Lang::Tr => format!("Ortam sesi: {vol_label}"),
        Lang::En => format!("Ambient sound: {vol_label}"),
        Lang::Fr => format!("Son environnant : {vol_label}"),
        Lang::De => format!("Umgebung: {vol_label}"),
        Lang::Ru => format!("Звуковой фон: {vol_label}"),
        Lang::Zh => format!("环境音：{vol_label}"),
    }
}

pub fn eq_toast(lang: Lang, preset_name: &str) -> String {
    match lang {
        Lang::Tr => format!("Ekolayzır: {preset_name}"),
        Lang::En => format!("Equalizer: {preset_name}"),
        Lang::Fr => format!("Égaliseur : {preset_name}"),
        Lang::De => format!("Equalizer: {preset_name}"),
        Lang::Ru => format!("Эквалайзер: {preset_name}"),
        Lang::Zh => format!("均衡器：{preset_name}"),
    }
}

/// Draws a 5-pointed star using strictly convex sub-polygons (pentagon + 5 points).
fn draw_star(
    painter: &Painter,
    center: Pos2,
    outer_r: f32,
    inner_r: f32,
    rot_rad: f32,
    color: Color32,
) {
    let mut outer = [Pos2::ZERO; 5];
    let mut inner = [Pos2::ZERO; 5];
    for i in 0..5 {
        let a_out = rot_rad + (i as f32) * (2.0_f32 * PI / 5.0_f32);
        let a_in = a_out + (PI / 5.0_f32);
        outer[i] = Pos2::new(center.x + a_out.cos() * outer_r, center.y + a_out.sin() * outer_r);
        inner[i] = Pos2::new(center.x + a_in.cos() * inner_r, center.y + a_in.sin() * inner_r);
    }
    painter.add(Shape::convex_polygon(inner.to_vec(), color, Stroke::NONE));
    for i in 0..5 {
        let prev_in = inner[(i + 4) % 5];
        painter.add(Shape::convex_polygon(
            vec![prev_in, outer[i], inner[i]],
            color,
            Stroke::NONE,
        ));
    }
}

/// Renders a crisp rounded-corner vector mini flag icon (~22×15px).
pub fn draw_flag(painter: &Painter, rect: Rect, lang: Lang) {
    let r = CornerRadius::same(3);
    let w = rect.width();
    let h = rect.height();

    match lang {
        Lang::Tr => {
            let red = Color32::from_rgb(0xE3, 0x0A, 0x17);
            painter.rect_filled(rect, r, red);
            // White crescent via overlapping red cutout circle
            let cy = rect.center().y;
            let outer_c = Pos2::new(rect.left() + w * 0.38_f32, cy);
            let outer_rad = h * 0.27_f32;
            painter.circle_filled(outer_c, outer_rad, Color32::WHITE);
            let inner_c = Pos2::new(outer_c.x + outer_rad * 0.28_f32, cy);
            painter.circle_filled(inner_c, outer_rad * 0.80_f32, red);
            let star_c = Pos2::new(outer_c.x + outer_rad * 1.18_f32, cy);
            draw_star(
                painter,
                star_c,
                outer_rad * 0.44_f32,
                outer_rad * 0.18_f32,
                PI,
                Color32::WHITE,
            );
        }
        Lang::En => {
            // UK Union Jack
            let navy = Color32::from_rgb(0x01, 0x21, 0x69);
            let red = Color32::from_rgb(0xC8, 0x10, 0x2E);
            painter.rect_filled(rect, r, navy);

            let inset_x = 1.2_f32;
            let inset_y = 1.0_f32;
            let tl = Pos2::new(rect.left() + inset_x, rect.top() + inset_y);
            let tr = Pos2::new(rect.right() - inset_x, rect.top() + inset_y);
            let bl = Pos2::new(rect.left() + inset_x, rect.bottom() - inset_y);
            let br = Pos2::new(rect.right() - inset_x, rect.bottom() - inset_y);

            let diag_w = (h * 0.16_f32).max(1.8_f32);
            let diag_r = (h * 0.08_f32).max(1.0_f32);
            painter.line_segment([tl, br], Stroke::new(diag_w, Color32::WHITE));
            painter.line_segment([bl, tr], Stroke::new(diag_w, Color32::WHITE));
            painter.line_segment([tl, br], Stroke::new(diag_r, red));
            painter.line_segment([bl, tr], Stroke::new(diag_r, red));

            let cross_w = (h * 0.28_f32).max(3.6_f32);
            let cross_r = (h * 0.16_f32).max(2.0_f32);
            let hbar_w = Rect::from_center_size(rect.center(), Vec2::new(w, cross_w));
            let vbar_w = Rect::from_center_size(rect.center(), Vec2::new(cross_w, h));
            painter.rect_filled(hbar_w, CornerRadius::ZERO, Color32::WHITE);
            painter.rect_filled(vbar_w, CornerRadius::ZERO, Color32::WHITE);

            let hbar_r = Rect::from_center_size(rect.center(), Vec2::new(w, cross_r));
            let vbar_r = Rect::from_center_size(rect.center(), Vec2::new(cross_r, h));
            painter.rect_filled(hbar_r, CornerRadius::ZERO, red);
            painter.rect_filled(vbar_r, CornerRadius::ZERO, red);
        }
        Lang::Fr => {
            let s = w / 3.0_f32;
            let left_r = CornerRadius {
                nw: 3,
                sw: 3,
                ne: 0,
                se: 0,
            };
            let right_r = CornerRadius {
                nw: 0,
                sw: 0,
                ne: 3,
                se: 3,
            };
            painter.rect_filled(
                Rect::from_min_max(rect.min, Pos2::new(rect.left() + s, rect.bottom())),
                left_r,
                Color32::from_rgb(0x00, 0x55, 0xA4),
            );
            painter.rect_filled(
                Rect::from_min_max(
                    Pos2::new(rect.left() + s, rect.top()),
                    Pos2::new(rect.left() + s * 2.0_f32, rect.bottom()),
                ),
                CornerRadius::ZERO,
                Color32::WHITE,
            );
            painter.rect_filled(
                Rect::from_min_max(
                    Pos2::new(rect.left() + s * 2.0_f32, rect.top()),
                    rect.max,
                ),
                right_r,
                Color32::from_rgb(0xEF, 0x41, 0x35),
            );
        }
        Lang::De => {
            let s = h / 3.0_f32;
            let top_r = CornerRadius {
                nw: 3,
                ne: 3,
                sw: 0,
                se: 0,
            };
            let bot_r = CornerRadius {
                nw: 0,
                ne: 0,
                sw: 3,
                se: 3,
            };
            painter.rect_filled(
                Rect::from_min_max(rect.min, Pos2::new(rect.right(), rect.top() + s)),
                top_r,
                Color32::from_rgb(0x11, 0x11, 0x11),
            );
            painter.rect_filled(
                Rect::from_min_max(
                    Pos2::new(rect.left(), rect.top() + s),
                    Pos2::new(rect.right(), rect.top() + s * 2.0_f32),
                ),
                CornerRadius::ZERO,
                Color32::from_rgb(0xDD, 0x00, 0x00),
            );
            painter.rect_filled(
                Rect::from_min_max(
                    Pos2::new(rect.left(), rect.top() + s * 2.0_f32),
                    rect.max,
                ),
                bot_r,
                Color32::from_rgb(0xFF, 0xCE, 0x00),
            );
        }
        Lang::Ru => {
            let s = h / 3.0_f32;
            let top_r = CornerRadius {
                nw: 3,
                ne: 3,
                sw: 0,
                se: 0,
            };
            let bot_r = CornerRadius {
                nw: 0,
                ne: 0,
                sw: 3,
                se: 3,
            };
            painter.rect_filled(
                Rect::from_min_max(rect.min, Pos2::new(rect.right(), rect.top() + s)),
                top_r,
                Color32::WHITE,
            );
            painter.rect_filled(
                Rect::from_min_max(
                    Pos2::new(rect.left(), rect.top() + s),
                    Pos2::new(rect.right(), rect.top() + s * 2.0_f32),
                ),
                CornerRadius::ZERO,
                Color32::from_rgb(0x00, 0x39, 0xA6),
            );
            painter.rect_filled(
                Rect::from_min_max(
                    Pos2::new(rect.left(), rect.top() + s * 2.0_f32),
                    rect.max,
                ),
                bot_r,
                Color32::from_rgb(0xD5, 0x2B, 0x1E),
            );
        }
        Lang::Zh => {
            let gold = Color32::from_rgb(0xFF, 0xDE, 0x00);
            painter.rect_filled(rect, r, Color32::from_rgb(0xDE, 0x29, 0x10));
            let big_c = Pos2::new(rect.left() + w * 0.22_f32, rect.top() + h * 0.30_f32);
            let big_r = h * 0.16_f32;
            draw_star(painter, big_c, big_r, big_r * 0.40_f32, -PI / 2.0_f32, gold);
            let small_r = h * 0.062_f32;
            for (fx, fy, rot) in [
                (0.42_f32, 0.16_f32, 0.4_f32),
                (0.49_f32, 0.29_f32, 0.8_f32),
                (0.49_f32, 0.44_f32, 0.0_f32),
                (0.42_f32, 0.56_f32, 0.4_f32),
            ] {
                let c = Pos2::new(rect.left() + w * fx, rect.top() + h * fy);
                draw_star(painter, c, small_r, small_r * 0.42_f32, rot, gold);
            }
        }
    }

    // Subtle crisp border so white/dark flag edges read cleanly on both themes.
    painter.rect_stroke(
        rect,
        r,
        Stroke::new(0.8_f32, Color32::from_rgba_unmultiplied(128, 128, 128, 70)),
        StrokeKind::Inside,
    );
}

/// Loads Windows Segoe UI (Latin/Turkish/Cyrillic) plus a CJK fallback (Microsoft YaHei / SimSun).
pub fn install_multilingual_fonts(ctx: &Context) {
    let mut fonts = FontDefinitions::default();
    let prop = fonts.families.entry(FontFamily::Proportional).or_default();

    if let Ok(bytes) = std::fs::read(r"C:\Windows\Fonts\segoeui.ttf") {
        fonts
            .font_data
            .insert("segoe_ui".to_owned(), Arc::new(FontData::from_owned(bytes)));
        prop.insert(0, "segoe_ui".to_owned());
    }

    for path in [
        r"C:\Windows\Fonts\msyh.ttc",
        r"C:\Windows\Fonts\simsun.ttc",
    ] {
        if let Ok(bytes) = std::fs::read(path) {
            fonts
                .font_data
                .insert("cjk_zh".to_owned(), Arc::new(FontData::from_owned(bytes)));
            prop.push("cjk_zh".to_owned());
            break;
        }
    }

    ctx.set_fonts(fonts);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_langs_have_complete_strings_and_formatters() {
        let mut names = Vec::new();
        assert_eq!(Lang::default(), Lang::En);
        assert_eq!(ALL_LANGS[0], Lang::En);
        for lang in ALL_LANGS {
            assert_eq!(Lang::from_code(lang.code()), Some(lang));
            let name = lang.native_name();
            assert!(!name.is_empty());
            assert!(!names.contains(&name));
            names.push(name);

            let s = strings(lang);
            assert!(!s.connected.is_empty());
            assert!(!s.noise_controls.is_empty());
            assert!(!s.find_wearing_hint.is_empty());
            assert!(s.touch_chips.iter().all(|c| !c.is_empty()));
            assert!(s.eq_presets.iter().all(|p| !p.is_empty()));

            for code in 0..=4 {
                assert!(!placement_label(lang, code).is_empty());
            }
            assert!(!eta_remaining(lang, 4, 12, true).is_empty());
            assert!(!eta_remaining(lang, 0, 25, false).is_empty());
            assert!(!ambient_vol_toast(lang, s.vol_mid).is_empty());
            assert!(!eq_toast(lang, s.eq_presets[0]).is_empty());
        }
    }
}
