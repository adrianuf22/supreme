use druid::widget::{Flex, CrossAxisAlignment};
use druid::{Color, Widget, WidgetExt};

use crate::model::app;

pub fn build_editor() -> impl Widget<app::AppState> {
    // Container
    let mut main_container = Flex::row();
    main_container.set_cross_axis_alignment(CrossAxisAlignment::Start);
    main_container.set_must_fill_main_axis(true);

    let mut foo = Flex::column();
    foo.set_must_fill_main_axis(true);

    main_container.add_flex_child(
        foo,
        1.0,
    );

    main_container.background(Color::rgb8(0x29, 0x2a, 0x3d))
}