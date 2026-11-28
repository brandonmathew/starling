// A touch goes to the click GUI while it is open, before the game routes it: Starling's touches
// never become mouse presses while playing, so without this the GUI hears no taps at all.
fn sunset_touch(game: &mut crate::game::Game<'_>, event: &winit::event::WindowEvent) -> std::ops::ControlFlow<bool> {
    if !horizon_protocol::connection::sunset_lifecycle::RUNTIME.running() { return std::ops::ControlFlow::Continue(()); }
    let winit::event::WindowEvent::Touch(t) = event else {
        return std::ops::ControlFlow::Continue(());
    };
    if crate::game::sunset::gui_touch(game, t) {
        return std::ops::ControlFlow::Break(true);
    }
    std::ops::ControlFlow::Continue(())
}
