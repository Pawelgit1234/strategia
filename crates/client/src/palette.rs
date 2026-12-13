// https://lospec.com/palette-list/miyazaki-16

use bevy::color::Color;

#[repr(u32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Palette {
    Black = 0x232228,
    DarkGray = 0x5f5854,
    Gray = 0x878573,
    LightGray = 0xb8b095,
    PastelSage = 0xc3d5c7,
    White = 0xebecdc,
    DarkBlue = 0x284261,
    Blue = 0x2485a6,
    LightBlue = 0x54bad2,
    Brown = 0x754d45,
    Red = 0xc65046,
    LightRed = 0xe6928a,
    DarkGreen = 0x1e7453,
    Green = 0x55a058,
    LightGreen = 0xa1bf41,
    Yellow = 0xe3c054,
}

pub const HOVER_COLOR: Color = Color::srgba(1.0, 1.0, 1.0, 0.25);
pub const SELECTION_COLOR: Color = Color::srgba(0.0, 1.0, 0.0, 0.35);
pub const PRESSING_COLOR: Color = Color::srgba(1.0, 0.0, 0.0, 0.5);
