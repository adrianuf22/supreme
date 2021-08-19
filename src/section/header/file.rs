use druid::widget::{Label};
use druid::{Widget, WidgetExt};

use crate::model::app;

pub fn build_file() -> impl Widget<app::AppState> {
    Label::new("File")
        .padding(5.)
        .center()
}