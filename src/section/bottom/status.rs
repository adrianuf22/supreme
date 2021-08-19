use druid::widget::{Label};
use druid::{Widget, WidgetExt};

use crate::model::app;

pub fn build_status() -> impl Widget<app::AppState> {
    Label::new("[| ] - File is untracked, Line 7, Column 19")
        .padding(2.)
        .center()
}