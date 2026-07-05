mod app;
mod backend;
mod config;

fn main() -> cosmic::iced::Result {
    cosmic::applet::run::<app::AppModel>(())
}
