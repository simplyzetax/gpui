gpui: Add `WindowBackgroundAppearance::LiquidGlass` for macOS 26 and later.
Other systems use the existing `Blurred` behavior. Add a `LiquidGlass` arm
to exhaustive matches on `WindowBackgroundAppearance`.
