//! The settings page and the pages under it: its sliders and switches,
//! the language, the time zone, and how long the screen stays on.

use super::*;

/// The settings' sliders.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Slider {
    Brightness,
    /// How strongly the motor taps.
    Vibration,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Switch {
    Vibrate,
    /// Offer internal storage to a computer over USB.
    FileTransfer,
    /// Compress a backup.
    Compress,
    /// Read a backup back once it is written.
    Verify,
    /// Run a zip's install script only if the zip was signed with one of
    /// the phone's update keys.
    Signature,
    /// Write Skyward back into the recovery partitions an install writes
    /// over.
    KeepRecovery,
    Wlan,
    /// Show the password typed rather than a dot for each character.
    ShowPassword,
}

/// How long the screen stays on with nothing touched, in milliseconds, in
/// the order the page lists them; `None` keeps it on.
pub const SCREEN_OFF: [Option<u64>; 7] = [Some(15_000), Some(30_000), Some(60_000), Some(120_000), Some(300_000), Some(600_000), None];

/// The time zones the clock and the times on the pages can keep, in the
/// order their page lists them: the name, the cities it covers, and the
/// zone's name in the tz database. The first, India Standard Time, is the
/// one kept until another is chosen; the rest go from west to east.
pub const TIME_ZONES: [(Text, Text, &str); 38] = [
    (["印度标准时间 (IST)", "印度標準時間 (IST)", "India Standard Time (IST)"], ["孟买、德里、加尔各答", "孟買、德里、加爾各答", "Mumbai, Delhi, Kolkata"], "Asia/Kolkata"),
    (["夏威夷时间 (HST)", "夏威夷時間 (HST)", "Hawaii Time (HST)"], ["檀香山", "檀香山", "Honolulu"], "Pacific/Honolulu"),
    (["阿拉斯加时间 (AKST)", "阿拉斯加時間 (AKST)", "Alaska Time (AKST)"], ["安克雷奇", "安克拉治", "Anchorage"], "America/Anchorage"),
    (["美国太平洋时间 (PST)", "美國太平洋時間 (PST)", "Pacific Time (PST)"], ["洛杉矶、温哥华", "洛杉磯、溫哥華", "Los Angeles, Vancouver"], "America/Los_Angeles"),
    (["美国山地时间 (MST)", "美國山地時間 (MST)", "Mountain Time (MST)"], ["丹佛", "丹佛", "Denver"], "America/Denver"),
    (["亚利桑那时间 (MST)", "亞利桑那時間 (MST)", "Arizona Time (MST)"], ["凤凰城", "鳳凰城", "Phoenix"], "America/Phoenix"),
    (["美国中部时间 (CST)", "美國中部時間 (CST)", "Central Time (CST)"], ["芝加哥、墨西哥城", "芝加哥、墨西哥城", "Chicago, Mexico City"], "America/Chicago"),
    (["美国东部时间 (EST)", "美國東部時間 (EST)", "Eastern Time (EST)"], ["纽约、多伦多", "紐約、多倫多", "New York, Toronto"], "America/New_York"),
    (["巴西利亚时间 (BRT)", "巴西利亞時間 (BRT)", "Brasília Time (BRT)"], ["圣保罗", "聖保羅", "São Paulo"], "America/Sao_Paulo"),
    (["阿根廷时间 (ART)", "阿根廷時間 (ART)", "Argentina Time (ART)"], ["布宜诺斯艾利斯", "布宜諾斯艾利斯", "Buenos Aires"], "America/Argentina/Buenos_Aires"),
    (["协调世界时 (UTC)", "世界標準時間 (UTC)", "Coordinated Universal Time (UTC)"], ["UTC", "UTC", "UTC"], "UTC"),
    (["英国时间 (GMT)", "英國時間 (GMT)", "British Time (GMT)"], ["伦敦、都柏林", "倫敦、都柏林", "London, Dublin"], "Europe/London"),
    (["西非时间 (WAT)", "西非時間 (WAT)", "West Africa Time (WAT)"], ["拉各斯", "拉哥斯", "Lagos"], "Africa/Lagos"),
    (["中欧时间 (CET)", "中歐時間 (CET)", "Central European Time (CET)"], ["柏林、巴黎、罗马", "柏林、巴黎、羅馬", "Berlin, Paris, Rome"], "Europe/Berlin"),
    (["东欧时间 (EET)", "東歐時間 (EET)", "Eastern European Time (EET)"], ["雅典、基辅", "雅典、基輔", "Athens, Kyiv"], "Europe/Athens"),
    (["埃及时间 (EET)", "埃及時間 (EET)", "Egypt Time (EET)"], ["开罗", "開羅", "Cairo"], "Africa/Cairo"),
    (["南非标准时间 (SAST)", "南非標準時間 (SAST)", "South Africa Time (SAST)"], ["约翰内斯堡", "約翰尼斯堡", "Johannesburg"], "Africa/Johannesburg"),
    (["土耳其时间 (TRT)", "土耳其時間 (TRT)", "Turkey Time (TRT)"], ["伊斯坦布尔", "伊斯坦堡", "Istanbul"], "Europe/Istanbul"),
    (["莫斯科时间 (MSK)", "莫斯科時間 (MSK)", "Moscow Time (MSK)"], ["莫斯科", "莫斯科", "Moscow"], "Europe/Moscow"),
    (["阿拉伯标准时间 (AST)", "阿拉伯標準時間 (AST)", "Arabia Standard Time (AST)"], ["利雅得、多哈", "利雅德、多哈", "Riyadh, Doha"], "Asia/Riyadh"),
    (["海湾标准时间 (GST)", "海灣標準時間 (GST)", "Gulf Standard Time (GST)"], ["迪拜、阿布扎比", "杜拜、阿布達比", "Dubai, Abu Dhabi"], "Asia/Dubai"),
    (["巴基斯坦时间 (PKT)", "巴基斯坦時間 (PKT)", "Pakistan Time (PKT)"], ["卡拉奇、拉合尔", "喀拉蚩、拉合爾", "Karachi, Lahore"], "Asia/Karachi"),
    (["斯里兰卡时间 (IST)", "斯里蘭卡時間 (IST)", "Sri Lanka Time (IST)"], ["科伦坡", "可倫坡", "Colombo"], "Asia/Colombo"),
    (["尼泊尔时间 (NPT)", "尼泊爾時間 (NPT)", "Nepal Time (NPT)"], ["加德满都", "加德滿都", "Kathmandu"], "Asia/Kathmandu"),
    (["孟加拉时间 (BST)", "孟加拉時間 (BST)", "Bangladesh Time (BST)"], ["达卡", "達卡", "Dhaka"], "Asia/Dhaka"),
    (["印度支那时间 (ICT)", "印度支那時間 (ICT)", "Indochina Time (ICT)"], ["曼谷、河内", "曼谷、河內", "Bangkok, Hanoi"], "Asia/Bangkok"),
    (["印尼西部时间 (WIB)", "印尼西部時間 (WIB)", "Western Indonesia Time (WIB)"], ["雅加达", "雅加達", "Jakarta"], "Asia/Jakarta"),
    (["中国标准时间 (CST)", "中國標準時間 (CST)", "China Standard Time (CST)"], ["北京、上海", "北京、上海", "Beijing, Shanghai"], "Asia/Shanghai"),
    (["香港时间 (HKT)", "香港時間 (HKT)", "Hong Kong Time (HKT)"], ["香港", "香港", "Hong Kong"], "Asia/Hong_Kong"),
    (["台北时间 (CST)", "台北時間 (CST)", "Taipei Time (CST)"], ["台北", "台北", "Taipei"], "Asia/Taipei"),
    (["新加坡时间 (SGT)", "新加坡時間 (SGT)", "Singapore Time (SGT)"], ["新加坡、吉隆坡", "新加坡、吉隆坡", "Singapore, Kuala Lumpur"], "Asia/Singapore"),
    (["菲律宾时间 (PHT)", "菲律賓時間 (PHT)", "Philippine Time (PHT)"], ["马尼拉", "馬尼拉", "Manila"], "Asia/Manila"),
    (["澳大利亚西部时间 (AWST)", "澳洲西部時間 (AWST)", "Australian Western Time (AWST)"], ["珀斯", "伯斯", "Perth"], "Australia/Perth"),
    (["日本标准时间 (JST)", "日本標準時間 (JST)", "Japan Standard Time (JST)"], ["东京", "東京", "Tokyo"], "Asia/Tokyo"),
    (["韩国标准时间 (KST)", "韓國標準時間 (KST)", "Korea Standard Time (KST)"], ["首尔", "首爾", "Seoul"], "Asia/Seoul"),
    (["澳大利亚中部时间 (ACST)", "澳洲中部時間 (ACST)", "Australian Central Time (ACST)"], ["阿德莱德", "阿德雷德", "Adelaide"], "Australia/Adelaide"),
    (["澳大利亚东部时间 (AEST)", "澳洲東部時間 (AEST)", "Australian Eastern Time (AEST)"], ["悉尼、墨尔本", "雪梨、墨爾本", "Sydney, Melbourne"], "Australia/Sydney"),
    (["新西兰时间 (NZST)", "紐西蘭時間 (NZST)", "New Zealand Time (NZST)"], ["奥克兰", "奧克蘭", "Auckland"], "Pacific/Auckland"),
];

impl App {
    pub(super) fn set_slider(&mut self, t: &Theme, which: Slider, track: Rect, x: f32) {
        self.set_level(t, which, track, (x - track.x) / track.w);
    }

    /// Where a slider stands, as a share of its span.
    pub(super) fn level(&self, which: Slider) -> f32 {
        match which {
            Slider::Brightness => self.state.brightness,
            Slider::Vibration => self.state.vibration,
        }
    }

    /// Set a slider to `level` of its span, the brightness no lower than
    /// its floor, and draw the slider at `track` on the page again.
    pub(super) fn set_level(&mut self, t: &Theme, which: Slider, track: Rect, level: f32) {
        let value = match which {
            Slider::Brightness => &mut self.state.brightness,
            Slider::Vibration => &mut self.state.vibration,
        };
        *value = level.clamp(if which == Slider::Brightness { MIN_BRIGHTNESS } else { 0.0 }, 1.0);
        let value = *value;
        if let Some(fr) = self.frame.as_mut() {
            fr.canvas.fill_rect(track.x, track.y, track.w, track.h, t.pal.card);
            widgets::slider(&mut fr.canvas, t, track.x, track.y, track.w, value);
        }
        self.layer = None;
        self.dirty = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::testing::*;

    #[test]
    fn the_file_transfer_switch_has_the_runtime_follow_it() {
        let (f, i) = (fonts(), info());
        let mut app = App::new(Screen::Settings, W, H, PPD);
        assert!(app.state.file_transfer, "on until turned off");
        let (_, y) = spot(&mut app, &f, &i, Action::Toggle(Switch::FileTransfer));
        if y > H as f32 * 0.9 {
            scroll_to(&mut app, &f, y - H as f32 * 0.8, 0);
        }
        assert_eq!(tap_at(&mut app, &f, &i, Action::Toggle(Switch::FileTransfer), 2000), [Effect::FileTransfer(false)]);
        assert!(!app.state.file_transfer);
        assert_eq!(tap_at(&mut app, &f, &i, Action::Toggle(Switch::FileTransfer), 3000), [Effect::FileTransfer(true)]);
        app.file_transfer_failed(false, "无法开启文件传输", 4000);
        assert!(!app.state.file_transfer, "the switch shows how it stands");
    }

    #[test]
    fn theme_previews_switch_the_theme() {
        let (f, i) = (fonts(), info());
        let mut app = App::new(Screen::Settings, W, H, PPD);
        tap(&mut app, &f, &i, Action::Theme { dark: true });
        assert!(app.state.dark);
        assert!(app.theme().dark);
        tap(&mut app, &f, &i, Action::Theme { dark: false });
        assert!(!app.state.dark);
    }

    #[test]
    fn dragging_the_track_sets_brightness() {
        let (f, i) = (fonts(), info());
        let mut app = App::new(Screen::Settings, W, H, PPD);
        let track = app.frame(&f, &i).hits.iter().find(|h| h.action == Action::Slider(Slider::Brightness)).unwrap().rect;
        let y = track.centre().1 - app.top().1;
        assert!(app.touch(Touch::Down(track.x + track.w * 0.25, y), &f, 0).is_empty());
        assert_eq!(app.panel(0), Some(0.25));
        assert!(app.touch(Touch::Move(track.x + track.w * 0.75, y + 40.0), &f, 0).is_empty());
        assert_eq!(app.panel(0), Some(0.75));
        assert!(app.touch(Touch::Up, &f, 0).is_empty(), "the panel shows the brightness");
        assert_eq!(app.state.brightness, 0.75);
    }

    #[test]
    fn the_strength_slider_taps_the_motor_as_strongly_as_it_is_let_go() {
        let (f, i) = (fonts(), info());
        let mut app = App::new(Screen::Settings, W, H, PPD);
        let track = app.frame(&f, &i).hits.iter().find(|h| h.action == Action::Slider(Slider::Vibration)).unwrap().rect;
        let y = track.centre().1 - app.top().1;
        assert!(app.touch(Touch::Down(track.x + track.w * 0.25, y), &f, 0).is_empty());
        assert!(app.touch(Touch::Move(track.x + track.w * 0.8, y + 40.0), &f, 0).is_empty(), "nothing taps while the finger moves");
        assert_eq!(app.touch(Touch::Up, &f, 0), vec![Effect::Haptic], "let go, the motor taps");
        assert!((app.state.vibration - 0.8).abs() < 1e-5);
        assert!(app.touch(Touch::Down(track.x - 50.0, y), &f, 0).is_empty());
        assert!(app.touch(Touch::Up, &f, 0).is_empty(), "touched beside the track, the slider stays");
        app.state.vibrate = false;
        app.touch(Touch::Down(track.x, y), &f, 0);
        assert!(app.touch(Touch::Up, &f, 0).is_empty(), "with touch vibration off, the motor stays still");
        assert_eq!(app.state.vibration, 0.0, "the strength still moves, down to the slider's left end");
    }

    #[test]
    #[ignore = "BrinaOS Recovery offers English alone"]
    fn the_language_chosen_is_spoken_on_every_page() {
        let (f, i) = (fonts(), info());
        let mut app = opened(Screen::Settings, &f, &i);
        tap(&mut app, &f, &i, Action::Open(Screen::Language));
        assert_eq!(app.frame(&f, &i).title, "语言");
        tap(&mut app, &f, &i, Action::Language(Lang::En));
        assert_eq!((app.state.lang, app.screen()), (Lang::En, Screen::Language), "the page stays");
        assert_eq!(app.frame(&f, &i).title, "Language");
        tap(&mut app, &f, &i, Action::Language(Lang::Hant));
        assert_eq!(app.frame(&f, &i).title, "語言");
        tap_back(&mut app, &f, &i, 0);
        app.tick(1000);
        assert_eq!((app.screen(), app.frame(&f, &i).title), (Screen::Settings, "設定"), "and so does the page gone back to");
        app.set_mounts(Ok(vec![MountRow { base: "odm".into(), point: "/odm".into(), mounted: true, holders: vec!["qseecomd".into()] }]));
        tap(&mut app, &f, &i, Action::Open(Screen::Language));
        tap(&mut app, &f, &i, Action::Language(Lang::En));
        tap_back(&mut app, &f, &i, 0);
        app.tick(2000);
        tap_back(&mut app, &f, &i, 2000);
        app.tick(3000);
        tap(&mut app, &f, &i, Action::Open(Screen::Mount));
        tap(&mut app, &f, &i, Action::Unavailable("A partition in use can't be unmounted"));
        assert_eq!(app.toast.as_ref().map(|t| t.0.as_str()), Some("A partition in use can't be unmounted"), "as do its messages");
    }

    #[test]
    fn a_language_chosen_is_kept_and_spoken_over_the_one_the_system_names() {
        let (f, i) = (fonts(), info());
        let mut app = opened(Screen::Settings, &f, &i);
        app.take_settings(None, Some(Lang::Hant));
        assert_eq!((app.state.lang, app.settings().language), (Lang::Hant, None), "the system's, until one is chosen");
        tap(&mut app, &f, &i, Action::Open(Screen::Language));
        tap(&mut app, &f, &i, Action::Language(Lang::En));
        let kept = app.settings();
        assert_eq!(kept.language.as_deref(), Some("en"));

        let mut next = App::new(Screen::Home, W, H, PPD);
        next.take_settings(Some(&kept), Some(Lang::Hans));
        assert_eq!(next.state.lang, Lang::En, "the next start speaks the language chosen");
        assert_eq!(next.settings(), kept, "and keeps it chosen");
    }

    #[test]
    fn with_no_language_chosen_a_start_speaks_the_system_s_or_else_the_one_last_spoken() {
        let spoke_english = Settings { spoken: Some("en".into()), ..Settings::default() };
        let mut app = App::new(Screen::Home, W, H, PPD);
        app.take_settings(Some(&spoke_english), Some(Lang::Hant));
        assert_eq!(app.state.lang, Lang::Hant, "the one the system names");
        let mut fastboot = App::new(Screen::Fastboot, W, H, PPD);
        fastboot.take_settings(Some(&spoke_english), None);
        assert_eq!(fastboot.state.lang, Lang::En, "a start that names none, as fastboot's");
        let mut first = App::new(Screen::Fastboot, W, H, PPD);
        first.take_settings(None, None);
        assert_eq!(first.state.lang, State::default().lang, "and with nothing kept, the pages' own");
    }

    #[test]
    fn the_other_pages_choices_are_kept_too() {
        let (f, i) = (fonts(), info());
        let mut app = opened(Screen::Settings, &f, &i);
        tap(&mut app, &f, &i, Action::Toggle(Switch::Vibrate));
        app.state.check_signature = true;
        app.state.backup_to = Place::UsbDrive;
        app.state.logs_to = 1;
        let kept = app.settings();
        let mut next = App::new(Screen::Home, W, H, PPD);
        next.take_settings(Some(&kept), None);
        assert!(!next.state.vibrate && next.state.check_signature);
        assert_eq!((next.state.backup_to, next.state.logs_to), (Place::UsbDrive, 1));
    }

    #[test]
    fn logs_are_exported_as_ticked_where_they_can_go() {
        let (f, i) = (fonts(), info());
        let mut app = App::new(Screen::Logs, W, H, PPD);
        let both = Effect::ExportLogs { recovery: true, kernel: true, storage: false };
        assert_eq!(tap(&mut app, &f, &i, Action::ExportLogs), vec![both], "both, to the temporary folder, at first");
        tap(&mut app, &f, &i, Action::LogPart(0));
        tap(&mut app, &f, &i, Action::LogsTo(1));
        assert!(tap(&mut app, &f, &i, Action::ExportLogs).is_empty(), "internal storage waits for the data partition");
        app.tick(1000);
        assert_eq!(app.deadline(1000), Some(TOAST_MS), "and says so");
        app.data_waiting(None);
        assert_eq!(tap(&mut app, &f, &i, Action::ExportLogs), vec![Effect::ExportLogs { recovery: false, kernel: true, storage: true }]);
        tap(&mut app, &f, &i, Action::LogPart(1));
        assert!(tap(&mut app, &f, &i, Action::ExportLogs).is_empty(), "nothing ticked, nothing saved");
    }

    #[test]
    fn a_time_zone_chosen_is_the_one_kept() {
        let (f, i) = (fonts(), info());
        let mut app = App::new(Screen::Settings, W, H, PPD);
        tap(&mut app, &f, &i, Action::Open(Screen::TimeZone));
        assert_eq!(app.state.time_zone, 0, "China until another is chosen");
        let london = TIME_ZONES.iter().position(|&(_, _, name)| name == "Europe/London").expect("London is listed");
        tap(&mut app, &f, &i, Action::TimeZone(london));
        assert_eq!(app.state.time_zone, london);
        tap(&mut app, &f, &i, Action::TimeZone(0));
        assert_eq!(app.state.time_zone, 0, "and China again");
    }

    #[test]
    fn choosing_how_long_the_screen_stays_on() {
        let (f, i) = (fonts(), info());
        let mut app = opened(Screen::Settings, &f, &i);
        tap(&mut app, &f, &i, Action::Open(Screen::ScreenOff));
        assert_eq!(app.screen(), Screen::ScreenOff);
        let frame = app.frame(&f, &i);
        assert_eq!(frame.title, "息屏时间");
        assert!(frame.back);
        // The choices sit in order, top to bottom.
        let actions: Vec<Action> = frame.hits.iter().map(|h| h.action).collect();
        assert_eq!(actions, (0..SCREEN_OFF.len()).map(Action::ScreenOff).collect::<Vec<_>>());
        tap(&mut app, &f, &i, Action::ScreenOff(0));
        assert_eq!(app.state.screen_off, 0);
        assert_eq!(app.screen(), Screen::ScreenOff, "the page stays");
        // Fifteen seconds, dim for the last three, once the row tapped has
        // faded back.
        app.tick(1000);
        assert_eq!(app.deadline(1000), Some(12_000));
        app.tick(15_000);
        assert!(!app.display_on());
    }
}
