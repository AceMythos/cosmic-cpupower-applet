use crate::backend::{self, CpuInfo};
use crate::config::Config;
use cosmic::cosmic_config::{self, CosmicConfigEntry};
use cosmic::iced::futures::SinkExt;
use cosmic::iced::platform_specific::shell::wayland::commands::popup::{destroy_popup, get_popup};
use cosmic::iced::widget::pick_list;
use cosmic::iced::{futures, window::Id, Limits, Subscription, Length};
use cosmic::prelude::*;
use cosmic::widget;

#[derive(Debug, Clone)]
pub enum Message {
    TogglePopup,
    PopupClosed(Id),
    SetMinFreq(u32),
    SetMaxFreq(u32),
    SetTurbo(bool),
    SetGovernor(String),
    Tick,
    ConfigChanged(Config),
    WriteError(String),
}

pub struct AppModel {
    core: cosmic::Core,
    popup: Option<Id>,
    config: Config,
    cpu_info: Option<CpuInfo>,
    error: Option<String>,
    min_percent: u32,
    max_percent: u32,
    turbo_enabled: bool,
    cur_freq_ghz: f64,
    governor: String,
    available_governors: Vec<String>,
    scaling_min_mhz: u64,
    scaling_max_mhz: u64,
}

impl Default for AppModel {
    fn default() -> Self {
        Self {
            core: cosmic::Core::default(),
            popup: None,
            config: Config::default(),
            cpu_info: None,
            error: None,
            min_percent: 0,
            max_percent: 100,
            turbo_enabled: true,
            cur_freq_ghz: 0.0,
            governor: String::new(),
            available_governors: Vec::new(),
            scaling_min_mhz: 0,
            scaling_max_mhz: 0,
        }
    }
}

impl cosmic::Application for AppModel {
    type Executor = cosmic::executor::Default;
    type Flags = ();
    type Message = Message;
    const APP_ID: &'static str = "com.system76.CosmicCpupowerApplet";

    fn core(&self) -> &cosmic::Core {
        &self.core
    }

    fn core_mut(&mut self) -> &mut cosmic::Core {
        &mut self.core
    }

    fn init(core: cosmic::Core, _flags: ()) -> (Self, Task<cosmic::Action<Self::Message>>) {
        let config = cosmic_config::Config::new(Self::APP_ID, Config::VERSION)
            .map(|context| match Config::get_entry(&context) {
                Ok(config) => config,
                Err((_errors, config)) => config,
            })
            .unwrap_or_default();

        let mut app = AppModel {
            core,
            config,
            ..Default::default()
        };

        let cpu_info = backend::get_cpu_info().ok();
        if let Some(ref info) = cpu_info {
            app.min_percent = info.min_percent;
            app.max_percent = info.max_percent;
            app.turbo_enabled = info.turbo_enabled;
            app.cur_freq_ghz = info.cur_freq_ghz;
            app.governor = info.governor.clone();
            app.available_governors = info.available_governors.clone();
            app.scaling_min_mhz = info.scaling_min_khz / 1000;
            app.scaling_max_mhz = info.scaling_max_khz / 1000;
        }
        app.cpu_info = cpu_info;

        (app, Task::none())
    }

    fn on_close_requested(&self, id: Id) -> Option<Message> {
        Some(Message::PopupClosed(id))
    }

    fn view(&self) -> Element<'_, Self::Message> {
        self.core
            .applet
            .icon_button("processor-symbolic")
            .on_press(Message::TogglePopup)
            .into()
    }

    fn view_window(&self, _id: Id) -> Element<'_, Self::Message> {
        let freq_display = format!("{:.2} GHz", self.cur_freq_ghz);
        let verify_display = format!(
            "Set: {}% ({} MHz) / {}% ({} MHz)",
            self.min_percent, self.scaling_min_mhz,
            self.max_percent, self.scaling_max_mhz,
        );

        let slider_min = widget::slider(0..=100u32, self.min_percent, Message::SetMinFreq)
            .step(1u32)
            .width(Length::Fill);
        let slider_max = widget::slider(0..=100u32, self.max_percent, Message::SetMaxFreq)
            .step(1u32)
            .width(Length::Fill);

        let min_percent_text = widget::text(format!("{}%", self.min_percent)).width(50);
        let max_percent_text = widget::text(format!("{}%", self.max_percent)).width(50);

        let governor_widget: Element<'_, Message> = if self.available_governors.is_empty() {
            widget::text(&self.governor).into()
        } else {
            pick_list(
                &self.available_governors[..],
                Some(self.governor.clone()),
                Message::SetGovernor,
            )
            .into()
        };
        let governor_item = widget::settings::item("Governor", governor_widget);

        let mut content = widget::list_column()
            .add(governor_item)
            .add(widget::settings::item(
                "Min Frequency",
                widget::row![slider_min, min_percent_text],
            ))
            .add(widget::settings::item(
                "Max Frequency",
                widget::row![slider_max, max_percent_text],
            ))
            .add(widget::settings::item(
                "Turbo Boost",
                widget::toggler(self.turbo_enabled).on_toggle(Message::SetTurbo),
            ))
            .add(widget::settings::item("Current", widget::text(freq_display)))
            .add(widget::settings::item("Verified", widget::text(verify_display)));

        if let Some(ref err) = self.error {
            content = content.add(widget::settings::item("Error", widget::text(err)));
        }

        self.core.applet.popup_container(content).into()
    }

    fn subscription(&self) -> Subscription<Self::Message> {
        Subscription::batch(vec![
            Subscription::run(|| {
                cosmic::iced::stream::channel(
                    4,
                    move |mut channel: futures::channel::mpsc::Sender<Message>| async move {
                        loop {
                            tokio::time::sleep(tokio::time::Duration::from_secs(2)).await;
                            _ = channel.send(Message::Tick).await;
                        }
                    },
                )
            }),
            self.core()
                .watch_config::<Config>(Self::APP_ID)
                .map(|update| Message::ConfigChanged(update.config)),
        ])
    }

    fn update(&mut self, message: Self::Message) -> Task<cosmic::Action<Self::Message>> {
        match message {
            Message::TogglePopup => {
                return if let Some(p) = self.popup.take() {
                    destroy_popup(p)
                } else {
                    let new_id = Id::unique();
                    self.popup.replace(new_id);
                    let mut popup_settings = self.core.applet.get_popup_settings(
                        self.core.main_window_id().unwrap(),
                        new_id,
                        None,
                        None,
                        None,
                    );
                    popup_settings.positioner.size_limits = Limits::NONE
                        .max_width(372.0)
                        .min_width(380.0)
                        .min_height(200.0)
                        .max_height(1080.0);
                    get_popup(popup_settings)
                }
            }
            Message::PopupClosed(id) => {
                if self.popup.as_ref() == Some(&id) {
                    self.popup = None;
                }
            }
            Message::SetMinFreq(percent) => {
                self.min_percent = percent;
                if let Some(info) = self.cpu_info.clone() {
                    let p = percent;
                    return Task::perform(
                        async move { backend::set_min_percent(p, &info) },
                        |r| match r {
                            Ok(()) => Message::Tick,
                            Err(e) => Message::WriteError(e),
                        },
                    )
                    .map(cosmic::Action::App);
                }
            }
            Message::SetMaxFreq(percent) => {
                self.max_percent = percent;
                if let Some(info) = self.cpu_info.clone() {
                    let p = percent;
                    return Task::perform(
                        async move { backend::set_max_percent(p, &info) },
                        |r| match r {
                            Ok(()) => Message::Tick,
                            Err(e) => Message::WriteError(e),
                        },
                    )
                    .map(cosmic::Action::App);
                }
            }
            Message::SetTurbo(enabled) => {
                self.turbo_enabled = enabled;
                return Task::perform(
                    async move { backend::set_turbo(enabled) },
                    |r| match r {
                        Ok(()) => Message::Tick,
                        Err(e) => Message::WriteError(e),
                    },
                )
                .map(cosmic::Action::App);
            }
            Message::SetGovernor(governor) => {
                self.governor = governor.clone();
                return Task::perform(
                    async move { backend::set_governor(&governor) },
                    |r| match r {
                        Ok(()) => Message::Tick,
                        Err(e) => Message::WriteError(e),
                    },
                )
                .map(cosmic::Action::App);
            }
            Message::Tick => {
                if let Ok(info) = backend::get_cpu_info() {
                    self.cur_freq_ghz = info.cur_freq_ghz;
                    self.governor = info.governor.clone();
                    self.available_governors = info.available_governors.clone();
                    self.scaling_min_mhz = info.scaling_min_khz / 1000;
                    self.scaling_max_mhz = info.scaling_max_khz / 1000;
                }
            }
            Message::ConfigChanged(config) => {
                self.config = config;
            }
            Message::WriteError(e) => {
                self.error = Some(e);
            }
        }
        Task::none()
    }

    fn style(&self) -> Option<cosmic::iced::theme::Style> {
        Some(cosmic::applet::style())
    }
}
