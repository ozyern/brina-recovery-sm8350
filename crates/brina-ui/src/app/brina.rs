//! Brina's own update page: asking GitHub for its newest release and
//! updating to it.

use super::*;

/// How far asking GitHub for Brina's newest release has come.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum BrinaCheck {
    #[default]
    Idle,
    Asking,
    Failed(Unanswered),
    Answered(Newest),
}

/// Updating Brina, as its page shows it: downloading the newest release's
/// build for the phone, then writing it into the recovery partitions, how
/// far that has come, and how it ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BrinaJob {
    /// None until the download has begun.
    pub stage: Option<BrinaStage>,
    /// Bytes a second, while it downloads.
    pub rate: u64,
    pub outcome: Option<BrinaEnd>,
    /// Stopping the download was asked for and is under way.
    pub stopping: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BrinaStage {
    Download(Progress),
    /// The build is written into the recovery partitions and read back:
    /// bytes so far, of all.
    Write { done: u64, total: u64 },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BrinaEnd {
    /// The build is in the recovery partitions of these slots.
    Updated(Vec<Slot>),
    /// The download was stopped; what it downloaded is kept to go on from.
    Stopped,
    /// The download did not end with the build whole.
    Download(Failure),
    /// The build could not go in, or where it goes could not be told: why.
    /// Nothing was written.
    NotWritten(String),
    /// Writing it into the recovery partitions of these slots failed, after
    /// some of it was written: why.
    WriteFailed(Vec<Slot>, String),
}

impl App {
    /// What GitHub answered of Brina's newest release.
    pub fn brina_checked(&mut self, answer: Result<Newest, Unanswered>) {
        self.state.brina_check = match answer {
            Ok(newest) => BrinaCheck::Answered(newest),
            Err(why) => BrinaCheck::Failed(why),
        };
        if matches!(self.screen(), Screen::Settings | Screen::BrinaUpdate) {
            self.refresh();
        }
    }

    /// How far updating Brina has come, and how fast the download goes,
    /// in bytes a second.
    pub fn brina_progress(&mut self, stage: BrinaStage, rate: u64) {
        let job = self.state.brina_job.as_mut().expect("only an update under way moves on");
        job.stage = Some(stage);
        job.rate = rate;
        if self.screen() == Screen::BrinaUpdate {
            self.refresh();
        }
    }

    /// Updating Brina has ended: its page says how, lit for the user to
    /// read.
    pub fn brina_ended(&mut self, end: BrinaEnd, now: u64) {
        let job = self.state.brina_job.as_mut().expect("only an update under way ends");
        job.stopping = false;
        job.outcome = Some(end);
        self.wake(now);
        self.refresh();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::testing::*;

    fn brina_newest(newer: bool) -> Newest {
        Newest {
            version: "0.1.4".into(),
            newer,
            build: Some(Build {
                name: "brina-v0.1.4-ishtar-OS3.0.308.0.WMACNXM.zip".into(),
                url: "https://api.github.com/repos/kirklin/skyward/releases/assets/719751598".into(),
                link: "https://github.com/kirklin/skyward/releases/download/v0.1.4/brina-v0.1.4-ishtar-OS3.0.308.0.WMACNXM.zip".into(),
                size: 42_739_608,
                sha256: "62b66f7d13a0eb6c9af3359b5ec6f9c223fd9a86b1f8abab3e9d2646cb2ce534".into(),
            }),
        }
    }

    #[test]
    fn brina_updates_from_its_newest_release_and_its_page_stays_until_the_build_is_in() {
        let (f, i) = (fonts(), info());
        let mut app = App::new(Screen::Settings, W, H, PPD);
        app.refresh();
        let offered = |app: &mut App| app.frame(&f, &i).hits.iter().any(|h| h.action == Action::Open(Screen::BrinaUpdate));
        assert!(!offered(&mut app), "a phone whose WLAN the recovery does not bring up");
        app.state.wlan = Some(Wlan::default());
        app.refresh();
        assert!(!offered(&mut app), "a phone that keeps no recovery partition in each slot");
        app.state.recovery_partitions = true;
        app.refresh();
        assert!(tap(&mut app, &f, &i, Action::Open(Screen::BrinaUpdate)).is_empty(), "nothing is asked without a network");
        assert!(tap(&mut app, &f, &i, Action::CheckBrina).is_empty());
        assert_eq!(app.screen(), Screen::Wlan, "asking takes a network, which the WLAN page joins");
        app.key(Key::Back, 0);
        app.set_wlan(connected("Brina"));
        assert_eq!(tap(&mut app, &f, &i, Action::CheckBrina), vec![Effect::CheckBrina]);
        assert_eq!(app.state.brina_check, BrinaCheck::Asking);
        app.brina_checked(Ok(brina_newest(true)));
        let build = brina_newest(true).build.unwrap();
        app.state.install = Install::Waiting;
        assert!(tap(&mut app, &f, &i, Action::UpdateBrina).is_empty(), "an install under way goes first");
        app.state.install = Install::Idle;
        assert_eq!(tap(&mut app, &f, &i, Action::UpdateBrina), vec![Effect::UpdateBrina(build.clone())]);
        app.brina_progress(BrinaStage::Download(Progress::Downloading { done: 10_000_000, total: 42_739_608 }), 2_000_000);
        app.key(Key::Back, 0);
        assert_eq!(app.screen(), Screen::BrinaUpdate, "the page stays while the build downloads");
        assert_eq!(tap(&mut app, &f, &i, Action::StopBrinaUpdate), vec![Effect::StopBrinaUpdate]);
        assert!(!app.frame(&f, &i).hits.iter().any(|h| h.action == Action::StopBrinaUpdate), "stopping, it is not asked again");
        // An end lights the panel, and a touch just after only keeps it lit.
        app.brina_ended(BrinaEnd::Stopped, 0);
        assert_eq!(tap_at(&mut app, &f, &i, Action::UpdateBrina, 2000), vec![Effect::UpdateBrina(build.clone())], "a download stopped carries on");
        app.brina_progress(BrinaStage::Write { done: 1 << 20, total: 4 << 20 }, 0);
        assert!(!app.frame(&f, &i).hits.iter().any(|h| h.action == Action::StopBrinaUpdate), "writing goes on to its end");
        app.key(Key::Back, 2100);
        assert_eq!(app.screen(), Screen::BrinaUpdate, "nor is the page left while the build is written");
        app.brina_ended(BrinaEnd::Updated(vec![Slot::A, Slot::B]), 3000);
        assert_eq!(tap_at(&mut app, &f, &i, Action::RebootTo(Target::Recovery), 5000), vec![Effect::Reboot(Target::Recovery)]);
        app.key(Key::Back, 5100);
        assert_eq!(app.screen(), Screen::Settings);
    }

    #[test]
    fn the_brina_page_asks_github_as_it_opens_once_a_network_is_joined() {
        let (f, i) = (fonts(), info());
        let mut app = App::new(Screen::Settings, W, H, PPD);
        app.state.wlan = Some(connected("Brina"));
        app.state.recovery_partitions = true;
        app.refresh();
        assert_eq!(tap(&mut app, &f, &i, Action::Open(Screen::BrinaUpdate)), vec![Effect::CheckBrina]);
        app.brina_checked(Err(Unanswered::Failed("GitHub answered 403 Forbidden: API rate limit exceeded".into())));
        app.key(Key::Back, 0);
        assert_eq!(tap(&mut app, &f, &i, Action::Open(Screen::BrinaUpdate)), vec![Effect::CheckBrina], "a failed check is tried again");
        app.brina_checked(Ok(brina_newest(false)));
        assert!(!app.frame(&f, &i).hits.iter().any(|h| h.action == Action::UpdateBrina), "nothing newer to update to");
        app.key(Key::Back, 0);
        assert!(tap(&mut app, &f, &i, Action::Open(Screen::BrinaUpdate)).is_empty(), "an answer heard is not asked again");
    }
}
