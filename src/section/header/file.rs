use druid::widget::{Label};
use druid::{Widget, WidgetExt};

pub fn build_file() -> impl Widget<u32> {
    Label::new("File")
        .padding(5.)
        .center()
}