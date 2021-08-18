use druid::widget::{Label};
use druid::{Widget, WidgetExt};

pub fn build_status() -> impl Widget<u32> {
    Label::new("[| ] - File is untracked, Line 7, Column 19")
        .padding(2.)
        .center()
}