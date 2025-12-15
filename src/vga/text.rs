use crate::status::{VgaMode, STATUS};

const VGA_TEXT_BUFFER: *mut u8 = 0xb8000 as *mut u8;
const VGA_WIDTH: isize = 80;
const VGA_HEIGHT: isize = 25;
const WHITE_ON_BLACK: u8 = 0x0F;

pub fn init() {
    unsafe { STATUS.vga_mode = VgaMode::Text; }
}

pub const BLACK: u8 = 0;
pub const BLUE: u8 = 1;
pub const GREEN: u8 = 2;
pub const CYAN: u8 = 3;
pub const RED: u8 = 4;
pub const MAGENTA: u8 = 5;
pub const BROWN: u8 = 6;
pub const GRAY: u8 = 7;
pub const DARK_GRAY: u8 = 8;
pub const LIGHT_BLUE: u8 = 9;
pub const LIGHT_GREEN: u8 = 10;
pub const LIGHT_CYAN: u8 = 11;
pub const LIGHT_RED: u8 = 12;
pub const LIGHT_MAGENTA: u8 = 13;
pub const YELLOW: u8 = 14;
pub const WHITE: u8 = 15;

#[inline]
pub const fn color(fg: u8, bg: u8) -> u8 {
    (fg & 0xF) | ((bg & 0xF) << 4)
}


#[inline]
pub fn set_character(row: u8, col: u8, ch: char) {
    set_character_and_color(row, col, ch, WHITE_ON_BLACK);
}

#[inline]
pub fn set_character_and_color(row: u8, col: u8, ch: char, color: u8) {
    unsafe {
        *VGA_TEXT_BUFFER.offset((row as isize * VGA_WIDTH + col as isize) * 2) = ch as u8;
        *VGA_TEXT_BUFFER.offset((row as isize * VGA_WIDTH + col as isize) * 2 + 1) = color;
    }
}

pub fn fill(ch: char, color: u8) {
    for row in 0..VGA_HEIGHT {
        for col in 0..VGA_WIDTH {
            set_character_and_color(row as u8, col as u8, ch, color);
        }
    }
}

pub fn write_text_at(row: u8, col: u8, text: &str, color: u8) {
    for (i, c) in text.chars().enumerate() {
        let (x, car) = (col as isize).overflowing_add_unsigned(i);
        set_character_and_color(row + (car as u8), x as u8, c, color);
    }
}

pub fn write_text_centered(text: &str, color: u8) {
    const CENTER_ROW: u8 = 12;
    if text.len() > VGA_WIDTH as usize {
        let rows = text.len().div_ceil(VGA_WIDTH as usize);
        let top_row = CENTER_ROW - (rows >> 1) as u8;
        let per_row = text.len() / rows;
        let extra_top = text.len() % rows;
        let rows_with_extra = extra_top.div_ceil(2).div_ceil(extra_top);
        let mut start = 0;
        let mut remaining_extra = extra_top;
        for r in 0..rows {
            let row = r as u8 + top_row;
            if r < rows_with_extra {
                if remaining_extra == 1 {
                    write_text_centered_singleline_row(&text[start..start + per_row + 1], color, row);
                    remaining_extra = 0;
                    start += per_row + 1;
                } else {
                    write_text_centered_singleline_row(&text[start..start + per_row + 2], color, row);
                    remaining_extra -= 2;
                    start += per_row + 2;
                }
            } else {
                write_text_centered_singleline_row(&text[start..start + per_row], color, row);
                start += per_row;
            }
        }
    } else {
        write_text_centered_singleline_row(text, color, CENTER_ROW);
    }
}

#[inline]
fn write_text_centered_singleline_row(text: &str, color: u8, row: u8) {
    let col_left = (VGA_WIDTH - text.len() as isize) as u8 >> 1;
    write_text_at(row, col_left, text, color);
}