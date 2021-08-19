use druid::widget::{Flex, Label, CrossAxisAlignment};
use druid::{Color, Widget, WidgetExt};

use crate::model::app;

pub fn build_header() -> impl Widget<app::AppState> {
    // Container
    let mut main_container = Flex::row();
    main_container.set_cross_axis_alignment(CrossAxisAlignment::Start);
    main_container.set_must_fill_main_axis(true);

    main_container.add_child(
        Label::new("<> [file1 x][file2 x][file3 -][file4 x]")
            .padding(5.),
    );

    main_container.background(Color::rgb8(0x65, 0x65, 0x7a))
}