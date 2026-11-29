use crate::app::Screen;
use crate::lang::{Lang, Text};

/// A feature or partition the search finds, and the page it opens.
pub struct Entry {
    pub title: Text,
    /// Where it lives, shown under the title.
    pub place: Text,
    pub screen: Screen,
    /// What it answers to besides its title: pinyin in full and by
    /// initials, and English, since the keyboard types Latin letters.
    pub keys: &'static [&'static str],
}

const fn entry(title: Text, place: Text, screen: Screen, keys: &'static [&'static str]) -> Entry {
    Entry { title, place, screen, keys }
}

/// A partition, named the same in every language.
const fn partition(name: &'static str, place: Text, screen: Screen) -> Entry {
    Entry { title: name, place, screen, keys: &[] }
}

const HOME: Text = "Home";
const INSTALL: Text = "Install";
const ADVANCED: Text = "Advanced";
const SETTINGS: Text = "Settings";
const MOUNT: Text = "Mount";

pub const ENTRIES: &[Entry] = &[
    entry("Wi-Fi", HOME, Screen::Wlan, &["wuxianwangluo", "wxwl", "wangluo", "wl", "lianwang", "wifi", "wlan"]),
    entry(
        "Dual boot",
        HOME,
        Screen::Systems,
        &["shuangxitong", "sxt", "qiehuanxitong", "qhxt", "duoxitong", "dxt", "dualboot", "multiboot", "linux"],
    ),
    entry(INSTALL, HOME, Screen::Install, &["anzhuang", "az", "install", "shuaji", "sj"]),
    entry("Install from internal storage", INSTALL, Screen::Install, &["congneibucunchuanzhuang", "cnbccaz", "neicun", "sdcard", "zip"]),
    entry("Install from a USB drive", INSTALL, Screen::Install, &["congupananzhuang", "cupaz", "upan", "usb", "otg"]),
    entry("Install from a computer", INSTALL, Screen::Install, &["tongguodiannaoanzhuang", "tgdnaz", "sideload", "adb"]),
    entry("Backup", HOME, Screen::Backup, &["backup"]),
    entry("Restore", HOME, Screen::Restore, &["restore"]),
    entry(MOUNT, HOME, Screen::Mount, &["guazai", "gz", "mount", "umount"]),
    entry("Wipe data", HOME, Screen::Wipe, &["qingchushuju", "qcsj", "wipe", "format", "geshihua", "gsh"]),
    entry(ADVANCED, HOME, Screen::Advanced, &["advanced"]),
    entry("File manager", ADVANCED, Screen::Files, &["wenjianguanli", "wjgl", "files", "file"]),
    entry("Terminal", ADVANCED, Screen::Terminal, &["zhongduan", "zd", "terminal", "shell"]),
    entry(
        "Fix SELinux contexts",
        ADVANCED,
        Screen::Relabel,
        &["xiufuselinuxshangxiawen", "xfsxw", "xiufu", "xf", "shangxiawen", "context", "restorecon", "label"],
    ),
    entry(
        "Filesystems",
        ADVANCED,
        Screen::Filesystems,
        &["wenjianxitong", "wjxt", "genghuan", "gh", "fsck", "filesystem", "f2fs", "ext4"],
    ),
    entry("Export logs", ADVANCED, Screen::Logs, &["daochurizhi", "dcrz", "rizhi", "rz", "logs", "dmesg"]),
    entry(
        "System update",
        ADVANCED,
        Screen::Update,
        &["xitonggengxin", "xtgx", "hebing", "hb", "xiazai", "xz", "wanzhenggengxinbao", "wzgxb", "update", "ota", "merge", "snapshot", "download"],
    ),
    entry(SETTINGS, HOME, Screen::Settings, &["settings"]),
    entry("Dark mode", SETTINGS, Screen::Settings, &["shensemoshi", "ssms", "dark", "theme"]),
    entry("Screen brightness", SETTINGS, Screen::Settings, &["pingmuliangdu", "pmld", "liangdu", "ld", "brightness"]),
    entry("Screen timeout", SETTINGS, Screen::ScreenOff, &["timeout"]),
    entry("Vibration intensity", SETTINGS, Screen::Settings, &["zhendongqiangdu", "zdqd", "qiangdu", "qd", "intensity", "strength"]),
    entry("Touch vibration", SETTINGS, Screen::Settings, &["chumozhendong", "cmzd", "zhendong", "vibrate", "haptic"]),
    entry("File transfer", SETTINGS, Screen::Settings, &["wenjianchuanshu", "wjcs", "chuanshu", "mtp", "usb"]),
    entry("Language", SETTINGS, Screen::Language, &["yuyan", "yy", "language", "fanti", "jianti", "english"]),
    entry("Time zone", SETTINGS, Screen::TimeZone, &["timezone"]),
    entry("Reboot", HOME, Screen::Reboot, &["chongqi", "cq", "reboot", "fastboot", "bootloader", "edl", "guanji"]),
    entry("Boot slot", "Reboot", Screen::Slot, &["qidongcaowei", "qdcw", "caowei", "cw", "slot"]),
    entry("About phone", SETTINGS, Screen::About, &["guanyubenji", "gybj", "about", "banben", "version"]),
    entry(
        "BrinaOS Recovery update",
        SETTINGS,
        Screen::SkywardUpdate,
        &["skywardgengxin", "skywardgx", "shengji", "xiazai", "update", "upgrade", "release", "github"],
    ),
    entry(
        "All specs",
        "Settings > About phone",
        Screen::Specs,
        &["quanbucanshuyuxinxi", "qbcsyxx", "canshu", "specs"],
    ),
    entry(
        "Open source licenses",
        "Settings > About phone > All specs",
        Screen::License,
        &["kaiyuanxuke", "kyxk", "license", "gpl"],
    ),
    entry(
        "UI fonts",
        "Settings > About phone > All specs",
        Screen::FontLicense,
        &["jiemianziti", "jmzt", "ziti", "font", "misans", "kirkmono", "dengkuan"],
    ),
    partition("boot", INSTALL, Screen::Install),
    partition("init_boot", INSTALL, Screen::Install),
    partition("vendor_boot", INSTALL, Screen::Install),
    partition("recovery", INSTALL, Screen::Install),
    partition("dtbo", INSTALL, Screen::Install),
    partition("vbmeta", INSTALL, Screen::Install),
    partition("system", MOUNT, Screen::Mount),
    partition("system_ext", MOUNT, Screen::Mount),
    partition("product", MOUNT, Screen::Mount),
    partition("vendor", MOUNT, Screen::Mount),
    partition("odm", MOUNT, Screen::Mount),
    partition("vendor_dlkm", MOUNT, Screen::Mount),
    partition("system_dlkm", MOUNT, Screen::Mount),
    partition("odm_dlkm", MOUNT, Screen::Mount),
];

/// The entries `query` finds, best first: a title in `l` holding it, then a
/// key starting with it, then a key holding it.
pub fn find(query: &str, l: Lang) -> Vec<&'static Entry> {
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return Vec::new();
    }
    let rank = |e: &Entry| {
        if l.pick(e.title).to_lowercase().contains(&q) {
            Some(0)
        } else if e.keys.iter().any(|k| k.starts_with(&q)) {
            Some(1)
        } else if e.keys.iter().any(|k| k.contains(&q)) {
            Some(2)
        } else {
            None
        }
    };
    let mut found: Vec<(u8, usize, &Entry)> = ENTRIES.iter().enumerate().filter_map(|(k, e)| rank(e).map(|r| (r, k, e))).collect();
    found.sort_by_key(|&(r, k, _)| (r, k));
    found.into_iter().map(|(_, _, e)| e).collect()
}

/// What [`find`] finds that the phone has, as `offers` tells of each page:
/// a phone whose WLAN the recovery does not bring up has no WLAN page.
pub fn find_on(query: &str, l: Lang, offers: impl Fn(Screen) -> bool) -> Vec<&'static Entry> {
    find(query, l).into_iter().filter(|e| offers(e.screen)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn titles(query: &str) -> Vec<&'static str> {
        find(query, Lang::En).iter().map(|e| Lang::En.pick(e.title)).collect()
    }


    #[test]
    fn a_title_holding_the_query_comes_before_keys_that_do() {
        // vendor_boot holds "boot" in its title; the reboot page only in a key.
        let found = titles("boot");
        assert_eq!(&found[..3], ["Dual boot", "Reboot", "Boot slot"]);
    }



    #[test]
    fn the_wlan_is_found_where_the_phone_has_it() {
        assert_eq!(titles("wifi"), ["Wi-Fi"]);
    }

    #[test]
    fn the_second_system_is_found_where_the_phone_can_hold_one() {
        assert_eq!(find("dual", Lang::En).iter().map(|e| e.title).collect::<Vec<_>>(), ["Dual boot"]);
    }


    #[test]
    fn a_title_is_found_in_the_language_the_pages_speak() {
        let english = |query| find(query, Lang::En).iter().map(|e| e.title).collect::<Vec<_>>();
        assert_eq!(english("brightness"), ["Screen brightness"]);
        assert_eq!(english("about"), ["About phone"]);
        assert_eq!(english("wi-fi"), ["Wi-Fi"]);
    }

    #[test]
    fn nothing_typed_finds_nothing() {
        assert!(find("   ", Lang::En).is_empty());
    }
}
