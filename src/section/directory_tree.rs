use druid::widget::{CrossAxisAlignment, Flex, Label};
use druid::{Color, Widget, WidgetExt};

pub fn build_directory_tree() -> impl Widget<u32> {
    // Container
    let mut container = Flex::column();
    container.set_cross_axis_alignment(CrossAxisAlignment::Start);
    container.set_must_fill_main_axis(true);

    container.add_child(
        Label::new("FOLDERS")
            .padding(5.),
    );

    container.background(Color::rgb8(0, 0, 0xff))
        .fix_width(250.0)
}