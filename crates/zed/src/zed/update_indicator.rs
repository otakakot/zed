use std::{path::PathBuf, sync::Arc};

use fs::Fs;
use futures::StreamExt;
use gpui::{App, Task};
use ui::{Tooltip, prelude::*};
use workspace::{HideStatusItem, ItemHandle, StatusItemView};

use super::UpdateStatus;

#[derive(serde::Deserialize)]
struct Report {
    phase: String,
    message: String,
    time: String,
    progress: Option<u8>,
}

pub(super) struct UpdateIndicator {
    icon: IconName,
    color: Color,
    label: SharedString,
    progress: Option<u8>,
    _watch: Task<()>,
}

impl UpdateIndicator {
    pub(super) fn new(fs: Arc<dyn Fs>, path: PathBuf, cx: &mut Context<Self>) -> Self {
        let (mut reports, watcher) =
            settings::watch_config_file(cx.background_executor(), fs, path);
        let watch = cx.spawn(async move |this, cx| {
            let _watcher = watcher;
            while let Some(contents) = reports.next().await {
                if this
                    .update(cx, |indicator, cx| {
                        indicator.set_report(&contents);
                        cx.notify();
                    })
                    .is_err()
                {
                    break;
                }
            }
        });
        Self {
            icon: IconName::Clock,
            color: Color::Muted,
            label: "Zedz の更新状況は未確認です".into(),
            progress: None,
            _watch: watch,
        }
    }

    fn set_report(&mut self, contents: &str) {
        self.progress = None;
        if contents.is_empty() {
            return;
        }
        let Ok(report) = serde_json::from_str::<Report>(contents) else {
            self.icon = IconName::Warning;
            self.color = Color::Warning;
            self.label = "Zedz の更新状況を読み取れませんでした".into();
            return;
        };
        if report.phase == "building" {
            self.progress = report.progress.filter(|percent| *percent <= 100);
        }
        (self.icon, self.color) = match report.phase.as_str() {
            "current" => (IconName::Check, Color::Success),
            "available" => (IconName::CloudDownload, Color::Accent),
            "checking" | "merging" => (IconName::ArrowCircle, Color::Accent),
            "building" => (IconName::ToolHammer, Color::Accent),
            "installed" => (IconName::CheckDouble, Color::Success),
            "failed" => (IconName::Warning, Color::Error),
            _ => (IconName::Clock, Color::Muted),
        };
        self.label = format!("Zedz — {}\n{}", report.message, report.time).into();
    }
}

impl Render for UpdateIndicator {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        if let Some(percent) = self.progress {
            return Button::new("zedz-update-status", format!("{percent}%"))
                .label_size(LabelSize::Small)
                .start_icon(Icon::new(self.icon).size(IconSize::Small).color(self.color))
                .tab_index(0isize)
                .aria_label(self.label.clone())
                .tooltip(Tooltip::text(self.label.clone()))
                .on_click(|_, window, cx| window.dispatch_action(Box::new(UpdateStatus), cx))
                .into_any_element();
        }
        IconButton::new("zedz-update-status", self.icon)
            .icon_size(IconSize::Small)
            .icon_color(self.color)
            .tab_index(0isize)
            .aria_label(self.label.clone())
            .tooltip(Tooltip::text(self.label.clone()))
            .on_click(|_, window, cx| window.dispatch_action(Box::new(UpdateStatus), cx))
            .into_any_element()
    }
}

impl StatusItemView for UpdateIndicator {
    fn set_active_pane_item(
        &mut self,
        _: Option<&dyn ItemHandle>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) {
    }

    fn hide_setting(&self, _: &App) -> Option<HideStatusItem> {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::TestAppContext;

    #[gpui::test]
    async fn test_zedz_update_indicator(cx: &mut TestAppContext) {
        let fs = fs::FakeFs::new(cx.executor());
        let path = PathBuf::from("/status.json");
        let indicator = cx.new(|cx| UpdateIndicator::new(fs.clone(), path.clone(), cx));
        cx.run_until_parked();
        assert_eq!(
            indicator.read_with(cx, |view, _| view.icon),
            IconName::Clock
        );

        for (phase, icon) in [
            ("checking", IconName::ArrowCircle),
            ("available", IconName::CloudDownload),
            ("merging", IconName::ArrowCircle),
            ("building", IconName::ToolHammer),
            ("failed", IconName::Warning),
            ("installed", IconName::CheckDouble),
            ("current", IconName::Check),
        ] {
            let progress = (phase == "building").then_some(42);
            let report = serde_json::json!({"phase": phase, "message": phase, "time": "12:00", "progress": progress});
            fs.insert_file(&path, report.to_string().into_bytes()).await;
            // Missing files are polled until the first report is created.
            cx.executor().advance_clock(fs::fs_watcher::poll_interval());
            cx.run_until_parked();
            indicator.read_with(cx, |view, _| {
                assert_eq!(view.icon, icon);
                assert_eq!(view.progress, progress);
                assert!(view.label.contains(phase));
                assert!(view.label.contains("12:00"));
            });
        }
    }
}
