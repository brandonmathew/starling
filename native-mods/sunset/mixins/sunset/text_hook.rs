// Sunset's text, in Sunset's font.
fn sunset_text_hook(game: &Game<'_>, batch: &mut HudBatch, text: &str, at: [f32; 2], rgb: u32, shadow: bool) -> std::ops::ControlFlow<()> {
    if !horizon_protocol::connection::sunset_lifecycle::RUNTIME.running() { return std::ops::ControlFlow::Continue(()); }

    if !horizon_client::font::sunset_font::enabled() {
        // Sunset's callers pass plain RGB, and Starling's native_text skips a colour whose alpha byte
        // is 0 — handed on, the line would draw nothing. With Sunset's own font not installed, draw
        // the line with the game's font at full alpha instead.
        let [_, r, g, b] = rgb.to_be_bytes();
        batch.text_styled(&game.gui.atlas, &horizon_client::text::Text::literal(text), at[0], at[1], horizon_client::hud::rgba(r, g, b, 0xFF), shadow);
        return std::ops::ControlFlow::Break(());
    }
    horizon_client::font::sunset_font::sync(&game.gui.atlas.font, batch.scale);
    // Each glyph on whole screen pixels, and a soft shadow a screen pixel away in place of Minecraft's hard one.
    let snap = |v: f32| (v * batch.scale).round() / batch.scale;
    let (x, y) = (snap(at[0]), snap(at[1]));
    let [_, r, g, b] = rgb.to_be_bytes();
    let color = rgba(r, g, b, 0xFF);
    let styled = horizon_client::font::sunset_font::text(text);
    if shadow {
        batch.text_styled(&game.gui.atlas, &styled, x + 1.0 / batch.scale, y + 1.0 / batch.scale, rgba(0, 0, 0, 0x60), false);
    }
    batch.text_styled(&game.gui.atlas, &styled, x, y, color, false);
    std::ops::ControlFlow::Break(())
}
