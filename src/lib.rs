#[cfg(target_os = "linux")]
mod unix;

pub mod inputhandler;
pub mod misc;
pub mod rendertools;
pub mod ui_tools;

use inputhandler::*;
use rendertools::{TGBitmap, TGBitmapHeaderInfo};
use std::ptr::null_mut;

pub const FONT_NOTOSANS : &[u8] = std::include_bytes!("../assets/NotoSans-Regular.ttf"); //TODO better pathing maybe

//TODO
//I kinda feel like this should be a bmp
pub struct WindowCanvas {
    pub info: TGBitmapHeaderInfo,
    pub w: i32,
    pub h: i32,
    pub buffer: *mut std::ffi::c_void,
}

#[derive(PartialEq, Copy, Clone, Debug, Default)]
pub struct WindowInfo {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

pub static mut SETICON: Option<TGBitmap> = None;
static mut GLOBAL_WINDOWINFO: WindowInfo = WindowInfo {
    x: 0,
    y: 0,
    w: 0,
    h: 0,
};
static mut GLOBAL_BACKBUFFER: WindowCanvas = WindowCanvas {
    info: TGBitmapHeaderInfo {
        header_size: 0,
        width: 0,
        height: 0,
        planes: 0,
        bit_per_pixel: 0,
        compression: 0, //BI_RGB,
        image_size: 0,
        x_px_per_meter: 0,
        y_px_per_meter: 0,
        colors_used: 0,
        colors_important: 0,
    },
    w: 0,
    h: 0,
    buffer: null_mut(),
};

pub struct OsPackage {
    pub window_canvas: &'static mut WindowCanvas,
    pub window_info: &'static mut WindowInfo,
    // TODO
    // pub window_name: String,
}

impl OsPackage {
    pub fn in_window(&self, x: i32, y: i32) -> bool {
        misc::in_rect(x, y, [self.window_info.x, self.window_info.y, self.window_info.w, self.window_info.h])
    }
}

pub trait AppStruct {
    fn run(
        &mut self,
        os_package: &mut OsPackage,
        keyboardinfo: &KeyboardInfo,
        textinfo: &TextInfo,
        mouseinfo: &MouseInfo,
    ) -> i32;
}

pub fn run(app_struct: Box<dyn AppStruct>) {
    #[cfg(target_os = "linux")]
    unix::run_main(app_struct)
}
