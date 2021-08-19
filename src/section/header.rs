mod file;

use druid::widget::{Flex};
use druid::{Color, Widget, WidgetExt};

use crate::model::app;

pub fn build_header() -> impl Widget<app::AppState> {
    // Main Container
    let mut main_container = Flex::row();
    main_container.set_must_fill_main_axis(true);

    // File menu
    main_container.add_child(
        file::build_file(),
    );

    main_container.fix_height(25.0)
        .background(Color::rgb8(0x5b, 0x5b, 0x5b))
}