use druid::widget::{Label};
use druid::{Widget, WidgetExt};

use crate::model::app;

pub fn build_title() -> impl Widget<app::AppState> {
    Label::new("FOLDERS")
        .padding(5.)
}