// A touch goes to the click GUI while it is open, before the game sees it: Starling's touches never
// become mouse presses while playing, so without this the GUI hears no taps at all.
fn sunset_touch(game: &mut crate::game::Game<'_>, t: &winit::event::Touch) -> std::ops::ControlFlow<()> {
    if !horizon_protocol::connection::sunset_lifecycle::RUNTIME.running() { return std::ops::ControlFlow::Continue(()); }
    if crate::game::sunset::gui_touch(game, t) {
        return std::ops::ControlFlow::Break(());
    }
    std::ops::ControlFlow::Continue(())
}
