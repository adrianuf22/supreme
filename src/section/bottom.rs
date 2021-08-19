use druid::widget::{Flex};
use druid::{Widget, WidgetExt};

mod status;

use crate::model::app;

pub fn build_bottom() -> impl Widget<app::AppState> {
    // Main Container
    let mut main_container = Flex::row();
    main_container.add_child(
        status::build_status(),
    );

    main_container.add_flex_spacer(1.0);
    main_container.fix_height(20.0)
}