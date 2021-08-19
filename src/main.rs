mod section;
mod model;

use druid::{AppLauncher, LocalizedString, WindowDesc, PlatformError};

use section::app;
use model::app as app_model;

const WINDOW_TITLE: &str = "Sup?!";
const WINDOW_WIDTH: f64 = 800.0;
const WINDOW_HEIGHT: f64 = 600.0;

pub fn main() -> Result<(), PlatformError> {
    let window = WindowDesc::new(app::build_app)
        .title(LocalizedString::new("window_title").with_placeholder(WINDOW_TITLE))
        .window_size((WINDOW_WIDTH, WINDOW_HEIGHT));

    let app_state: app_model::AppState = app_model::AppState {
        app_title: "Sup?!".into()
    };

    AppLauncher::with_window(window)
        .use_simple_logger() // Debug Propouse
        .launch(app_state)
        .expect("Failed to launch application");

    Ok(())
}