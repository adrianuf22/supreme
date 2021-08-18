use druid::widget::{CrossAxisAlignment, Flex, Label};
use druid::{Color, Widget, WidgetExt};

pub fn build_editor() -> impl Widget<u32> {
    /*
     * it should looks like:
     * ------------------------------------
     * <|> [file1 x][file2 x][file3 -]  +v|
     * | 1                        |SAME AS|
     * | 2                        |SUBLYME|
     * | 3                        |       |
     * | 4                        |       |
     * | 5                        |       |
     * | 6                        |       |
     * | 7                        |       |
     * | 8                        |       |
     * | 9                        |       |
     * |10                        |       |
     * |11                        |       |
     * |12                        |       |
     * |13                        |       |
     * ------------------------------------
     */

    // Container
    let mut container = Flex::column();
    container.set_cross_axis_alignment(CrossAxisAlignment::Start);
    container.set_must_fill_main_axis(true);

    container.add_child(
        Label::new("Editor")
            .padding(5.),
    );

    container.background(Color::rgb8(0, 0xff, 0))
}