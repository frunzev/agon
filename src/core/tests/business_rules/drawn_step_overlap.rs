use orchestration_core::workflow::CanvasPosition;

const DRAWN_STEP_WIDTH: f64 = 160.0;
const DRAWN_STEP_HEIGHT: f64 = 88.0;

pub fn do_steps_overlap(
    first: CanvasPosition,
    second: CanvasPosition,
) -> bool {
    let horizontal_distance = (first.horizontal - second.horizontal).abs();
    let vertical_distance = (first.vertical - second.vertical).abs();
    horizontal_distance < DRAWN_STEP_WIDTH
        && vertical_distance < DRAWN_STEP_HEIGHT
}
