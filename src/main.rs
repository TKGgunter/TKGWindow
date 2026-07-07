// This is a test of the window creation and input handling code.

use tkgwindow::{
    FONT_NOTOSANS,
    AppStruct, 
    OsPackage,
    run,
    inputhandler::{KeyboardInfo, MouseInfo, TextInfo},
    rendertools::{change_font, draw_rect, C4_DGREEN},
};

struct App {
    initialized: bool,
}

impl App {
    fn new() -> Self {
        Self {
            initialized: false
        }
    }
}

impl AppStruct for App {
    fn run(
        &mut self,
        os_package: &mut OsPackage,
        keyboardinfo: &KeyboardInfo,
        textinfo: &TextInfo,
        mouseinfo: &MouseInfo,
    ) -> i32 {

        let window_w = os_package.window_canvas.w;
        let window_h = os_package.window_canvas.h;

        if !self.initialized {
            self.initialized = true;
        }
        draw_rect(&mut os_package.window_canvas, [0, 0, window_w, window_h], C4_DGREEN, true);
        std::thread::sleep(std::time::Duration::from_millis(16));
        return 0;
    }

}

fn main() {
    println!("Hello, world!");
    change_font(FONT_NOTOSANS);
    let app = App::new();
    run(Box::new(app))
}
