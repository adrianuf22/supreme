use druid::widget::{Flex};
use druid::{Widget, WidgetExt};

mod status;

pub fn build_bottom() -> impl Widget<u32> {
    // Main Container
    let mut main_container = Flex::row();
    main_container.add_child(
        status::build_status(),
    );

    main_container.add_flex_spacer(1.0);
    main_container.fix_height(20.0)
}