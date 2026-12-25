mod install;
mod release;

pub use install::AFTER_UPDATE;
use install::Installation;
pub use release::Release;
use std::sync::Arc;
use std::time::Duration;

const CHECK_INTERVAL: Duration = Duration::from_secs(24 * 60 * 60);

pub enum Update {
    Available(Release),
    Installed,
    Failed,
}

type Report = Arc<dyn Fn(Update) + Send + Sync>;

pub struct Updater {
    installation: Option<Installation>,
    report: Report,
}

impl Updater {
    pub fn start(report: impl Fn(Update) + Send + Sync + 'static) -> Self {
        let updater = Self { installation: Installation::current(), report: Arc::new(report) };
        if let Some(installation) = updater.installation.clone() {
            let report = updater.report.clone();
            std::thread::spawn(move || {
                installation.clean_up();
                loop {
                    if let Ok(Some(release)) = release::newer() {
                        return report(Update::Available(release));
                    }
                    std::thread::sleep(CHECK_INTERVAL);
                }
            });
        }
        updater
    }

    pub fn install(&self, release: Release) {
        let Some(installation) = self.installation.clone() else { return };
        let report = self.report.clone();
        std::thread::spawn(move || {
            report(match installation.install(&release) {
                Ok(()) => Update::Installed,
                Err(_) => Update::Failed,
            });
        });
    }

    pub fn restart(&self) -> bool {
        self.installation.as_ref().is_some_and(|app| app.start_after_exit().is_ok())
    }
}
