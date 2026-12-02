//accent can change at runtime later (settings app), atomic so no unsafe in de :3
use core::sync::atomic::{AtomicU32, Ordering};
use crate::de::config;

static ACCENT: AtomicU32 = AtomicU32::new(config::PINK);

pub fn accent() -> u32 { ACCENT.load(Ordering::Relaxed) }
pub fn set_accent(c: u32) { ACCENT.store(c, Ordering::Relaxed); }