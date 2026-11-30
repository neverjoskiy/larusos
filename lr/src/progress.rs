//! Прогресс-бар (indicatif) — тонкая обёртка для единообразия.

pub use indicatif::{ProgressBar, ProgressStyle};

/// Создать стиль прогресс-бара в стиле pacman.
pub fn default_style() -> ProgressStyle {
    ProgressStyle::with_template("{spinner:.green} [{bar:40.cyan/blue}] {pos}/{len} {msg}")
        .unwrap()
        .progress_chars("=>-")
}