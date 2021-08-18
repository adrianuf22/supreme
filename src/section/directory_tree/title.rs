use druid::widget::{Label};
use druid::{Widget, WidgetExt};

pub fn build_title() -> impl Widget<u32> {
    Label::new("FOLDERS")
        .padding(5.)
}