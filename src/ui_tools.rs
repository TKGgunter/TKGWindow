use crate::{WindowCanvas, OsPackage};
use crate::rendertools::*;
use crate::inputhandler::*;
use crate::misc::*;

//NOTE this is not thread safe.
//Every thing is in global space, not too nice when working with canvases of multiple sizes

//TODO offsets are needed if drawing to something that is not the main canvas

static mut CANVAS : Option<&mut WindowCanvas> = None;
static mut BUTTON_BG_COLOR1 : [f32; 4] = C4_DGREY;
static mut BUTTON_BG_COLOR2 : [f32; 4] = C4_GREY;
static mut BUTTON_TEXT_COLOR  : [f32; 4] = C4_LGREY;
static mut BUTTON_TEXT_FONT_SIZE : f32 = 30f32;

#[derive(PartialEq, Clone, Copy)]
pub enum HorizontalAlign{
    Left,
    Right,
    Center
}

#[derive(PartialEq, Clone, Copy)]
pub enum VerticalAlign{
    Top,
    Bottom,
    Center
}

#[derive(PartialEq, Clone, Copy)]
pub enum Align{
    Vertical,
    Horizontal 
}

#[derive(Clone, Copy)]
pub struct Button{
    pub bkg_color_no_active : [f32;4],
    pub bkg_color_active    : [f32;4],
    pub text_color_no_active: [f32;4],
    pub text_color_active   : [f32;4],

    pub button_x_align: HorizontalAlign,
    pub button_y_align: VerticalAlign,

    pub text_padding: i32,
    pub active_time: u128,

    pub offset_x: i32,
    pub offset_y: i32,

    pub width: i32,
}

impl Default for Button {
    fn default()-> Self {unsafe{
        let b = Button {
            bkg_color_no_active : BUTTON_BG_COLOR1,
            bkg_color_active    : BUTTON_BG_COLOR2,
            text_color_no_active: BUTTON_TEXT_COLOR,
            text_color_active   : BUTTON_TEXT_COLOR,

            button_x_align: HorizontalAlign::Left,
            button_y_align: VerticalAlign::Center,

            text_padding        : 5,
            active_time         : 0,

            offset_x: 0i32,
            offset_y: 0i32,

            width: 0,
        };
        return b;
    }}
}


#[derive(Default, Debug)]
pub struct ButtonResult{
    pub in_rect: bool,

    pub lclicked: bool,
    pub ldown: bool,

    pub rclicked: bool,
    pub rdown: bool,

    pub width: i32,
    pub height: i32,
}

pub fn set_canvas(wc: &'static mut WindowCanvas){unsafe{
    //TODO set offsets?
    CANVAS = Some(wc);
}}
pub fn set_button_bg_color1(c: [f32; 4]){unsafe{
    BUTTON_BG_COLOR1 = c;
}}
pub fn set_button_bg_color2(c: [f32; 4]){unsafe{
    BUTTON_BG_COLOR2 = c;
}}
pub fn set_button_text_color(c: [f32; 4]){unsafe{
    BUTTON_TEXT_COLOR = c;
}}
pub fn calc_button_height(size: f32)->i32{
    (size*1.28) as i32
}

// TODO  fix buttons that have a text length larger the button width
pub fn basic_button( canvas: &mut WindowCanvas, text: &str, x: i32, y:i32, font_size: f32, mouseinfo: &MouseInfo, button_prop: Button )->ButtonResult{
    let mut rt = ButtonResult::default();

    let mut text_color = button_prop.text_color_no_active;
    let mut color_bg = button_prop.bkg_color_no_active;

    let text_len = get_advance_string(text, font_size);

    let mut button_width = text_len + 2*button_prop.text_padding;
    if button_prop.width > 0 {
        button_width = button_prop.width;
    }
    let button_height = calc_button_height(font_size);
    rt.width = button_width;
    rt.height = button_height;

    let rect =  [x, y, button_width, button_height];

    let text_x;
    let text_y;
    match  button_prop.button_x_align {
        HorizontalAlign::Right => {
            text_x = x + button_width - text_len - 8;
        }, 
        HorizontalAlign::Left => {
            text_x = x;
        }, 
        HorizontalAlign::Center => {
            text_x = x + button_width/2 - text_len / 2 - 4;
        }, 
    };
    match button_prop.button_y_align {
        VerticalAlign::Top => {
            text_y = y + button_height - font_size as i32;
        }, 
        VerticalAlign::Bottom => {
            text_y = y;
        }, 
        VerticalAlign::Center => {
            text_y = (y + button_height / 2 - font_size as i32).max(y);
        }, 
    }

    rt.in_rect = in_rect(mouseinfo.x - button_prop.offset_x, mouseinfo.y - button_prop.offset_y, rect);
    if rt.in_rect {
        color_bg = button_prop.bkg_color_active;
        text_color = button_prop.text_color_active;
        rt.lclicked = mouseinfo.lclicked();
        rt.rclicked = mouseinfo.rclicked();
        rt.ldown    = mouseinfo.lbutton == ButtonStatus::Down;
        rt.rdown    = mouseinfo.rbutton == ButtonStatus::Down;
    }

    draw_rect(canvas, rect, color_bg, true);
    draw_string(canvas, text, text_x, text_y, text_color, font_size);
    return rt;
}



pub fn gb_basic_button( text: &str, x: i32, y:i32, mouseinfo: &MouseInfo )->ButtonResult{unsafe{
    let mut rt = ButtonResult::default();
    if CANVAS.is_none() { 
        println!("Canvas has not been set");
        return rt; 
    }

    rt = basic_button(CANVAS.as_mut().unwrap(), text, x, y, BUTTON_TEXT_FONT_SIZE, mouseinfo, Default::default());
    return rt;
}}


//TODO there should be a setting were buttons are aligned vertically to the initial x, y
//coordinates given.
pub struct ButtonPanel{
    pub bkg_color : [f32;4],

    pub bkg_color_no_active : [f32;4],
    pub bkg_color_active    : [f32;4],
    pub text_color_no_active: [f32;4],
    pub text_color_active   : [f32;4],


    pub button_x_align : HorizontalAlign,
    pub button_y_align : VerticalAlign,
    pub stack_align : Align,

    pub text_padding: i32,
    pub active_time: u128,
    pub width: i32,

}

impl Default for ButtonPanel {
    fn default()-> Self {unsafe{
        let b = ButtonPanel {
            bkg_color : BUTTON_BG_COLOR1,

            bkg_color_no_active : BUTTON_BG_COLOR1,
            bkg_color_active    : BUTTON_BG_COLOR2,
            text_color_no_active: BUTTON_TEXT_COLOR,
            text_color_active   : BUTTON_TEXT_COLOR,

            button_x_align : HorizontalAlign::Left,
            button_y_align : VerticalAlign::Center,
            stack_align : Align::Vertical,

            text_padding        : 5,
            active_time         : 0,
            width: 0i32,
        };
        return b;
    }}
}

//TODO there needs to be a way to differ buttons using more than index
pub struct ButtonPanelResult{
    pub out_rect_and_activated: bool,
    pub buttons: Vec<ButtonResult>,
    pub lclicked_button_index: Option<usize>
    //pub rect: //TODO we need the final rectangle dimensions
}

// FIXME:
// There is a small amount of overlap between two buttons that are stacked vertically.
pub fn basic_button_panel<S: AsRef<str>>( canvas: &mut WindowCanvas, button_text: &[S], x: i32, y:i32, font_size: f32, mouseinfo: &MouseInfo, button_prop: ButtonPanel )->ButtonPanelResult{


    let mut rt_buttons = vec![];
    let button_height = calc_button_height(font_size);
    let mut width = {
        let mut _w = 0;
        for i in 0..button_text.len(){
            let w =  get_advance_string(button_text[i].as_ref(), font_size) + 2*button_prop.text_padding;
            if w > _w{
                _w = w
            }
        }
        _w
    };

    let rect = match button_prop.stack_align{
        Align::Vertical => { 
            if width < button_prop.width {
                width = button_prop.width;
                
            }
            let height = button_height*button_text.len() as i32;
            [x, y-height, width, height] 
        },
        Align::Horizontal => { 
            if width < button_prop.width/button_text.len() as i32 {
                width = button_prop.width/button_text.len() as i32;
                
            }
            [x, y, width * button_text.len() as i32, button_height] 
        },
    };
    draw_rect(canvas, rect, button_prop.bkg_color, true);

    // TODO: do we need `_x`? If so why?
    let mut _x = x;
    let mut lclicked_button_index = None;
    for (_i, it) in button_text.iter().enumerate(){
        let i = _i as i32;
        let button = Button{

            bkg_color_no_active : button_prop.bkg_color_no_active,
            bkg_color_active    : button_prop.bkg_color_active,
            text_color_no_active: button_prop.text_color_no_active,
            text_color_active   : button_prop.text_color_active,

            button_x_align : button_prop.button_x_align,
            button_y_align : button_prop.button_y_align,

            text_padding        : button_prop.text_padding,
            active_time         : 0u128,

            offset_x         : 0i32,
            offset_y         : 0i32,

            width            : width,

        };
        let _y;
        match button_prop.stack_align {
            // TODO: 
            // all other rects start at the bottom left this starts at top left.
            // We should be consistent.
            Align::Vertical => {
                _x = x;
                _y = y - (i+1) * button_height ;
            },
            Align::Horizontal => {
                _x = x + i*width;
                _y = y;
            }
        }
        let rt = basic_button(canvas, it.as_ref(), _x, _y, font_size, mouseinfo, button);
        if rt.in_rect && rt.lclicked {
            lclicked_button_index = Some(_i);
        }
        rt_buttons.push(rt);
    }
    let mut out_rect_and_activated = false;
    if !in_rect(mouseinfo.x, mouseinfo.y, rect) && (
        mouseinfo.lclicked() 
        || mouseinfo.rclicked()
    ) {
        out_rect_and_activated = true;   
    }

    ButtonPanelResult {
        out_rect_and_activated, 
        buttons: rt_buttons,
        lclicked_button_index
    }
}

/*
struct UiCanvas{
    elements: HashMap<TinyString, ENUM>,
    rect: [i32;4],
    block_w: i32,
    block_h: i32,
    fill_map: Vec<>,
    //blocks of unit size with array of bools that contain info on if block is filled or empty.
}
*/


static mut SLIDER_BAR_COLOR : [f32; 4] = C4_WHITE;
static mut SLIDER_BUTTON_COLOR : [f32; 4] = C4_LGREY;

#[derive(Default, Debug)]
pub struct SliderResult{
    pub selected: bool, 
    pub percentage: f32,
}

// TODO 
// - for horizontal slider the bar and button are not centered with each other
// - no testing done for vertical slider
// - we calculate the x coordinate multiple times and the equation is easy to get wrong. Lets make
// things a bit simpler by using a function
pub fn basic_slider(canvas: &mut WindowCanvas, x: i32, y: i32, length: i32, mouseinfo: &MouseInfo, mut slider: Slider) -> SliderResult {

    let bar_rect: [i32; 4];
    let mut button_rect: [i32; 4];
    { // Setting up button and bar rect
        let button_x;
        let button_y;
        let button_w;
        let button_h;

        let bar_w;
        let bar_h;
        match slider.style { 
            SliderStyle::Horizontal => {
                button_w = slider.button_length;
                button_h = slider.button_thickness;

                bar_w = length;
                bar_h = slider.bar_thinkness;

                button_x = x + (slider.percentage * length as f32) as i32 - button_w / 2;
                button_y = y - button_h / 2 + bar_h / 2;
            },
            SliderStyle::Vertical => {
                button_w = slider.button_thickness;
                button_h = slider.button_length;

                bar_w = slider.bar_thinkness;
                bar_h = length;

                button_x = x - button_h / 2 + bar_w / 2;
                button_y = y + (slider.percentage * length as f32) as i32 - button_h / 2;
            },
        }

        bar_rect = [x, y, bar_w, bar_h];
        button_rect = [button_x, button_y, button_w, button_h];
    }

    {//UPDATE
        if mouseinfo.lbutton == ButtonStatus::Up{
            slider.button_selected = false;
        }

        // Set slider button selected so that the state can persist between frames.
        if in_rect(mouseinfo.x - slider.offset_x, mouseinfo.y - slider.offset_y, button_rect) {
            // Debug
            if true {
                // TODO out of date and doesn't align with the actual button.
                draw_rect(canvas, button_rect, C4_RED, false);
            }
            if mouseinfo.lbutton == ButtonStatus::Down {
                slider.button_selected = true;
            }
        }

        if slider.button_selected {
            let percentage = match slider.style {
                SliderStyle::Horizontal => {
                    (( mouseinfo.x - slider.offset_x - bar_rect[0]) as f32 / bar_rect[2] as f32).clamp(0.0, 1.0)
                },
                SliderStyle::Vertical => {
                    (( mouseinfo.y - slider.offset_y - bar_rect[1]) as f32 / bar_rect[3] as f32).clamp(0.0, 1.0)
                },
            };
            slider.percentage = percentage;
        }

        match slider.style {
            // TODO
            // center the button rect.
            SliderStyle::Horizontal => {
                button_rect[0] = bar_rect[0] + (bar_rect[2] as f32 * slider.percentage) as i32 - button_rect[2] / 2;
                button_rect[1] = bar_rect[1] - button_rect[3]/2;
            },
            SliderStyle::Vertical => {
                button_rect[0] = bar_rect[0] - button_rect[2]/2;
                button_rect[1] = bar_rect[1] + (bar_rect[3] as f32 * slider.percentage) as i32 - button_rect[3] / 2;
            },
        }
    }

    // TODO
    // make this a separate function
    {//DRAW
        // Slider bar.
        draw_rect(canvas, bar_rect, slider.bar_color, true);

        // Slider button
        let button_color = if slider.button_selected { slider.button_color_highlight } else { slider.button_color };
        draw_rect(canvas, button_rect, button_color, true);
    }

    SliderResult{selected: slider.button_selected, percentage: slider.percentage}
}



pub enum SliderStyle{
    Vertical,
    Horizontal
}
pub struct Slider{

    pub button_length: i32,
    pub button_thickness: i32,
    pub button_selected: bool, 
    pub bar_thinkness: i32,
    pub percentage: f32,

    pub bar_color: [f32; 4],
    pub button_color: [f32; 4],
    pub bar_color_highlight: [f32; 4],
    pub button_color_highlight: [f32; 4],
    pub style: SliderStyle, 

    pub offset_x: i32,
    pub offset_y: i32,
}

impl Default for Slider {
    fn default()->Self {unsafe{
        Slider{

            button_length: 20i32,
            button_thickness: 40i32,
            button_selected: false, 
            bar_thinkness: 10i32,
            percentage: 0.0f32,

            bar_color: SLIDER_BAR_COLOR,
            button_color: SLIDER_BUTTON_COLOR,
            bar_color_highlight: SLIDER_BAR_COLOR,
            button_color_highlight: SLIDER_BUTTON_COLOR,
            style: SliderStyle::Horizontal, 

            offset_x: 0i32,
            offset_y: 0i32,

        }
    }}
}



pub struct TextBoxResult{
    pub active: bool,
    pub returned: bool,
    pub cursor: usize
}

pub struct TextBoxProperties {
    pub label: String,
    pub text_cursor: usize,
    pub max_char: i32,
    pub max_render_length: i32,
    pub text_size: f32,
    pub text_color:[f32;4],
    pub bg_color:[f32;4],
    pub cursor_color:[f32;4],
    pub omega: f32,
    pub time: f32,
    pub active: bool,
}
impl Default for TextBoxProperties{
    fn default()->Self{
        TextBoxProperties{
            label: String::new(),
            text_cursor: 0,
            max_char: 30,
            max_render_length: 200,
            text_size: 24.0,
            text_color:[0.8;4],
            cursor_color:[0.8;4],
            bg_color:[1.0, 1.0, 1.0, 0.1],
            omega: 1.0f32,
            time: 0f32,
            active: false,
        }
    }
}

// TODO
// why are we implementing functions inside of this function.
// Isn't this redundant?
//
// Think about removing this.
pub fn basic_textbox(canvas: &mut WindowCanvas, input: &mut String, x: i32, y: i32, mouseinfo: &MouseInfo, textinfo: &TextInfo, keyboardinfo: &KeyboardInfo, mut tbp: &mut TextBoxProperties)->TextBoxResult{

    pub fn update(x: i32, y: i32, _self: &mut TextBoxProperties, text_buffer: &mut String, keyboardinfo : &KeyboardInfo, textinfo: &TextInfo, mouseinfo: &MouseInfo)->bool{
        fn place_cursor(x:i32, y:i32, _self: &mut TextBoxProperties, text_buffer: &mut String, mouseinfo: &MouseInfo){
            // Look for where to place cursor
            let mut position = 0;
            for (i, it) in text_buffer.chars().enumerate() {
                // If mouse is between old position and new position then we place cursor
                // behind the current character
                let adv = get_advance(it, _self.text_size);
                if i < text_buffer.len() - 1{
                    if mouseinfo.x >= position + x + 2 && mouseinfo.x < position + adv + x + 2 {
                        _self.text_cursor = i;
                        break;
                    }
                } else{
                    if mouseinfo.x >= position + x + 2 {
                        _self.text_cursor = i + 1;
                        break;
                    }
                }

                position += adv;
            }
        }


        if _self.active == false {
            if in_rect(mouseinfo.x, mouseinfo.y,
               [x+4, y + 4, _self.max_render_length , _self.text_size as i32]) &&
               mouseinfo.lbutton == ButtonStatus::Down{
                _self.active = true;

                place_cursor(x, y, _self, text_buffer, mouseinfo);
            }
            return false ;
        }


        if  _self.active {
            if in_rect(mouseinfo.x, mouseinfo.y,
                [x+4, y + 4, _self.max_render_length , _self.text_size as i32]) == false &&
                mouseinfo.lbutton == ButtonStatus::Down{
                _self.active = false;
                return false;
            } else { //IS THIS A GOOD ELSE STATEMENT I DON'T THINK THIS MAKES SENSE
                if in_rect(mouseinfo.x, mouseinfo.y,
                   [x+4, y + 4, _self.max_render_length, _self.text_size as i32]) &&
                   mouseinfo.lbutton == ButtonStatus::Down
                {//Look for where to place cursor
                    place_cursor(x, y, _self, text_buffer, mouseinfo);

                }

                for i in 0..keyboardinfo.key.len(){
                    if  keyboardinfo.key[i] == KeyboardEnum::Enter &&
                       keyboardinfo.status[i] == ButtonStatus::Down {
                        _self.active = false;
                        return true;
                    }
                }
            }
        }

        for i in 0..keyboardinfo.key.len(){
            if keyboardinfo.status[i] == ButtonStatus::Down{
                if keyboardinfo.key[i] == KeyboardEnum::Leftarrow{
                    if _self.text_cursor > 0 {
                        _self.text_cursor -= 1;
                    }
                }
                if keyboardinfo.key[i] == KeyboardEnum::Rightarrow{
                    if (_self.text_cursor as usize) < text_buffer.len() {
                        _self.text_cursor += 1;
                    }
                }
                if keyboardinfo.key[i] == KeyboardEnum::Delete{
                    let _cursor = _self.text_cursor;
                    if text_buffer.len() > _cursor {
                        text_buffer.remove(_cursor);
                    }
                }
            }
        }

        for character in &textinfo.character{
            let _cursor = _self.text_cursor as usize;

            //NOTE character with u8 of 8 is the backspace code on windows
            let u8_char = *character as u8;
            if (u8_char == 8 )  && (text_buffer.len() > 0){
                text_buffer.remove(_cursor-1);
                _self.text_cursor -= 1;
            } else if u8_char  >= 239 || u8_char == 127{
            //mac is 127 for delete
            } else {
                if text_buffer.len() < _self.max_char as usize {
                    text_buffer.insert(_cursor, *character);
                    _self.text_cursor += 1;
                }
            }
            if _self.text_cursor as usize > text_buffer.len() {
                _self.text_cursor = text_buffer.len();
            }
        }
        return false;

    }

    pub fn draw(x: i32, y: i32, _self: &mut TextBoxProperties, text_buffer: &String, canvas: &mut WindowCanvas){
        draw_rect(canvas,
             [x+4, y + 4, _self.max_render_length , _self.text_size as i32],
             _self.bg_color, true);
        draw_string(canvas, text_buffer, x, y, _self.text_color, _self.text_size);


        if _self.active {
            let mut adv = 0;
            let mut cursor_color = _self.cursor_color;
            cursor_color[3] = cursor_color[3] * ( 0.5*(_self.omega*_self.time).cos() + 0.7).min(1.0);

            for (i, it) in text_buffer.chars().enumerate(){

                if i == _self.text_cursor as usize {
                    draw_rect(canvas, [x+adv+4, y+4, 2, _self.text_size as i32],
                         cursor_color, true);
                    break;
                }
                adv += get_advance(it, _self.text_size);
            }
            if text_buffer.len() == 0 || _self.text_cursor == text_buffer.len(){
                draw_rect(canvas, [x+adv+4, y+4, 2, _self.text_size as i32],
                     cursor_color, true);
            }
        }
    }

    
    let returned = update(x, y, tbp, input, keyboardinfo, textinfo, mouseinfo);
    draw(x, y, tbp, input, canvas);

    let rt = TextBoxResult{
        active: tbp.active,
        returned: returned,
        cursor: 0,
    };
    return rt;
}

//TODO redundant with TextBoxProperties and what not. I should combine the two approaches and give users the options to do both.
#[derive(Clone)]
pub struct TextBox{
    pub text_buffer: String,//TODO should this be a tiny string?
    pub text_cursor: usize,
    pub max_char: i32,
    pub max_render_length: i32,
    pub text_size: f32,
    pub x: i32,
    pub y: i32,
    pub text_color:[f32;4],
    pub bg_color:[f32;4],
    pub cursor_color:[f32;4],
    pub omega: f32,
    pub active: bool,
}
impl TextBox{
    pub fn new()->TextBox{
        TextBox{
            text_buffer: String::new(),
            text_cursor: 0,
            max_char: 30,
            max_render_length: 200,
            text_size: 24.0,
            x: 0,
            y: 0,
            text_color:[0.8;4],
            cursor_color:[0.8;4],
            bg_color:[1.0, 1.0, 1.0, 0.1],
            omega: 1.0f32,
            active: false,
        }
    }
    pub fn update(&mut self, keyboardinfo : &KeyboardInfo, textinfo: &TextInfo, mouseinfo: &MouseInfo){
        fn place_cursor(_self: &mut TextBox, mouseinfo: &MouseInfo){//Look for where to place cursor
            let mut position = 0;
            for (i, it) in _self.text_buffer.chars().enumerate() {
                //IF mouse is between old position and new position then we place cursor
                //behind the current character
                let adv = get_advance(it, _self.text_size);
                if i < _self.text_buffer.len() - 1{
                    if mouseinfo.x >= position + _self.x+2 && mouseinfo.x < position + adv + _self.x + 2 {
                        _self.text_cursor = i;
                        break;
                    }
                } else{
                    if mouseinfo.x >= position + _self.x+2 {
                        _self.text_cursor = i + 1;
                        break;
                    }
                }

                position += adv;
            }
        }


        if self.active == false {
            if in_rect(mouseinfo.x, mouseinfo.y,
               [self.x+4, self.y + 4, self.max_render_length , self.text_size as i32]) &&
               mouseinfo.lbutton == ButtonStatus::Down{
                self.active = true;

                place_cursor(self, mouseinfo);
            }
            return;
        }


        if  self.active {
            if in_rect(mouseinfo.x, mouseinfo.y,
                [self.x+4, self.y + 4, self.max_render_length , self.text_size as i32]) == false &&
                mouseinfo.lbutton == ButtonStatus::Down{
                self.active = false;
                return;
            } else { //IS THIS A GOOD ELSE STATEMENT I DON'T THINK THIS MAKES SENSE
                if in_rect(mouseinfo.x, mouseinfo.y,
                   [self.x+4, self.y + 4, self.max_render_length , self.text_size as i32]) &&
                   mouseinfo.lbutton == ButtonStatus::Down
                {//Look for where to place cursor
                    place_cursor(self, mouseinfo);

                }

                for i in 0..keyboardinfo.key.len(){
                    if  keyboardinfo.key[i] == KeyboardEnum::Enter &&
                       keyboardinfo.status[i] == ButtonStatus::Down {
                        self.active = false;
                        return;
                    }
                }
            }
        }

        for i in 0..keyboardinfo.key.len(){
            if keyboardinfo.status[i] == ButtonStatus::Down{
                if keyboardinfo.key[i] == KeyboardEnum::Leftarrow{
                    if self.text_cursor > 0 {
                        self.text_cursor -= 1;
                    }
                }
                if keyboardinfo.key[i] == KeyboardEnum::Rightarrow{
                    if (self.text_cursor as usize) < self.text_buffer.len() {
                        self.text_cursor += 1;
                    }
                }
                if keyboardinfo.key[i] == KeyboardEnum::Delete{
                    let _cursor = self.text_cursor;
                    if self.text_buffer.len() > _cursor {
                        self.text_buffer.remove(_cursor);
                    }
                }
            }
        }

        for character in &textinfo.character{
            let _cursor = self.text_cursor as usize;

            //NOTE character with u8 of 8 is the backspace code on windows
            let u8_char = *character as u8;
            if (u8_char == 8 )  && (self.text_buffer.len() > 0){
                self.text_buffer.remove(_cursor-1);
                self.text_cursor -= 1;
            } else if u8_char  >= 239 || u8_char == 127{
            //mac is 127 for delete
            } else {
                if self.text_buffer.len() < self.max_char as usize {
                    self.text_buffer.insert(_cursor, *character);
                    self.text_cursor += 1;
                }
            }
            if self.text_cursor as usize > self.text_buffer.len() {
                self.text_cursor = self.text_buffer.len();
            }
        }

    }
    pub fn draw(&self, canvas: &mut WindowCanvas, time: f32){
        draw_rect(canvas,
             [self.x+4, self.y + 4, self.max_render_length , self.text_size as i32],
             self.bg_color, true);
        draw_string(canvas, &self.text_buffer, self.x, self.y, self.text_color, self.text_size);


        if self.active {
            let mut adv = 0;
            let mut cursor_color = self.cursor_color;
            cursor_color[3] = cursor_color[3] * ( 0.5*(self.omega*time).cos() + 0.7).min(1.0);

            for (i, it) in self.text_buffer.chars().enumerate(){

                if i == self.text_cursor as usize {
                    draw_rect(canvas, [self.x+adv+4, self.y+4, 2, self.text_size as i32],
                         cursor_color, true);
                    break;
                }
                adv += get_advance(it, self.text_size);
            }
            if self.text_buffer.len() == 0 || self.text_cursor == self.text_buffer.len(){
                draw_rect(canvas, [self.x+adv+4, self.y+4, 2, self.text_size as i32],
                     cursor_color, true);
            }
        }
    }
}

pub struct ScrollBar{
    pub ishorizontal: bool, 
    pub thickness: i32, 
    pub main_color: [f32; 4],
    pub sub_color : [f32; 4],
}

impl Default for ScrollBar{
    fn default()->Self{unsafe{
        ScrollBar{
            ishorizontal: false, 
            thickness: 10i32, 
            main_color: BUTTON_BG_COLOR1,
            sub_color : BUTTON_BG_COLOR2,
        }
    }}
}
pub struct ScrollBarResult{
    pub position_frac: f32,
    pub offset_frac: f32,
    pub activated: bool
}
pub fn basic_scrollbar(canvas: &mut WindowCanvas, x: i32, y: i32, length: i32, mut frac_of_tot: f32, mut _position_frac: f32, activated: bool, mouseinfo: &MouseInfo, scrollbar: ScrollBar)->ScrollBarResult{
    let width;
    let height;
    let s_length;
    let s_rect;


    //TODO doesn't work should think about this carefully when I have time.

    frac_of_tot = frac_of_tot.min(1.0f32);

    let mut position_frac = _position_frac*(1f32-frac_of_tot);

    if activated//TODO why is activated passed?
    && mouseinfo.lbutton == ButtonStatus::Down{
        if scrollbar.ishorizontal{
            position_frac += mouseinfo.delta_x as f32 / (length as f32 * frac_of_tot * 2.0);
        } else {
            position_frac += mouseinfo.delta_y as f32 / (length as f32 * frac_of_tot * 2.0);
        }
    }
    position_frac = position_frac.max(0f32).min(1f32);


    let _rt_position_frac = (position_frac/(1f32-frac_of_tot).max(0.0001)).min(1.0);
    let offset_frac = match scrollbar.ishorizontal {
        true => {
            _rt_position_frac * (1f32 - frac_of_tot)
        },
        false => {
            (1f32 -  _rt_position_frac) * (1f32 - frac_of_tot)
        }
    };
    let mut rt = ScrollBarResult{
                    position_frac: _rt_position_frac,
                    offset_frac: offset_frac,
                    //offset_frac: _rt_position_frac * (1f32 - frac_of_tot),
                    //offset_frac: (1f32 -  _rt_position_frac) * (1f32 - frac_of_tot),
                    activated: activated,
                };

    let mut s_pos = ((position_frac).min(1f32 - frac_of_tot) * length as f32).round() as i32;


    if scrollbar.ishorizontal {
        width  = length;
        height = scrollbar.thickness;
        s_pos = x + s_pos;

        s_length = (width as f32 * frac_of_tot).round() as i32;
        s_rect   = [s_pos, y, s_length, height];

    } else {
        width  = scrollbar.thickness;
        height = length;
        s_pos = y + s_pos;

        s_length = (height as f32 * frac_of_tot).round() as i32;
        s_rect   = [x, s_pos, width, s_length];
    }

    let m_rect = [x-1, y-1, width+2, height+2];

    if in_rect(mouseinfo.x, mouseinfo.y, s_rect){
        if mouseinfo.lbutton == ButtonStatus::Down{
            rt.activated = true;
        }
    } else {
        if in_rect(mouseinfo.x, mouseinfo.y, m_rect){
            //TODO maybe high light or pulse
            //println!("TODO");
        }
    }

    if mouseinfo.lbutton == ButtonStatus::Up{
        rt.activated = false;
    }



    draw_rect(canvas, m_rect, scrollbar.main_color, true);
    draw_rect(canvas, s_rect, scrollbar.sub_color, true);

    return rt;
}

pub fn basic_vertical_scrollbar(canvas: &mut WindowCanvas, x: i32, y: i32, length: i32, mut frac_of_tot: f32, mut _position_frac: f32, activated: bool, mouseinfo: &MouseInfo, mut scrollbar: ScrollBar)->ScrollBarResult{
    scrollbar.ishorizontal = false;
    return basic_scrollbar(canvas, x, y, length, frac_of_tot, _position_frac, activated, mouseinfo, scrollbar);
}

pub fn basic_horizontal_scrollbar(canvas: &mut WindowCanvas, x: i32, y: i32, length: i32, mut frac_of_tot: f32, mut _position_frac: f32, activated: bool, mouseinfo: &MouseInfo, mut scrollbar: ScrollBar)->ScrollBarResult{
    scrollbar.ishorizontal = true;
    return basic_scrollbar(canvas, x, y, length, frac_of_tot, _position_frac, activated, mouseinfo, scrollbar);
}


struct Storage{
    init: bool,
    char_arr: [char; 100],
    cursor: usize,
    active: bool,
    f: f32,
    scroll_active: bool,
    scroll_frac: f32,

    horz_scroll_active: bool,
    horz_scroll_frac: f32,

    sub_canvas: Option<SubCanvas>,
    horz_sub_canvas: Option<SubCanvas>,
}
static mut storage : Storage = Storage{ init: false, 
                                        char_arr: ['\0';100], 
                                        f: 0f32, 
                                        cursor: 0, 
                                        active: false, 

                                        scroll_active: false, 
                                        scroll_frac: 1f32, 

                                        horz_scroll_active: false,
                                        horz_scroll_frac: 0f32,

                                        sub_canvas: None, 
                                        horz_sub_canvas: None};
//TODO
pub fn ui_test(os_package: &mut OsPackage, keyboardinfo: &KeyboardInfo, textinfo: &TextInfo, mouseinfo: &MouseInfo)->i32{unsafe{
    let w = os_package.window_canvas.w;
    let h = os_package.window_canvas.h;

    if storage.init == false {
        storage.init = true;
        unsafe{ set_canvas(&mut crate::GLOBAL_BACKBUFFER); }
        change_font(&crate::FONT_NOTOSANS);
        storage.scroll_active = false;

        storage.sub_canvas = Some(SubCanvas::new(120, h));
        storage.horz_sub_canvas = Some(SubCanvas::new(240, 70));
    }
    draw_rect(os_package.window_canvas, [0, 0, w, h], C4_BLACK, true);
    draw_string(os_package.window_canvas, "Ui tools", w/2-50, h-50, C4_WHITE, 40.0);

    draw_string(os_package.window_canvas, "Buttons:", 20, h-80, C4_WHITE, 30.0);
    if gb_basic_button("Global button!", 10, h-150, mouseinfo).lclicked {
        println!("global basic button has been clicked.");
    }

    basic_button( os_package.window_canvas, "Testing Center", 10, 350, 24f32, mouseinfo, Button{ width: 200, button_x_align: HorizontalAlign::Center, ..Default::default()});
    basic_button( os_package.window_canvas, "Testing Left"  , 10, 320, 24f32, mouseinfo, Button{ width: 200, button_x_align: HorizontalAlign::Left, ..Default::default()});
    basic_button( os_package.window_canvas, "Testing Right" , 10, 290, 24f32, mouseinfo, Button{ width: 200, button_x_align: HorizontalAlign::Right, ..Default::default()});


    draw_string(os_package.window_canvas, "Button Panel:", 30, 190, C4_WHITE, 32.0);
    let texts = ["Abc", "123", "qrs"];
    let rt = basic_button_panel(os_package.window_canvas, &texts, 50, 180, 24f32, mouseinfo, Default::default());
    for (i, it) in rt.buttons.iter().enumerate(){
        if it.lclicked {
            println!("{}", texts[i]);
        }
    }

    /*{
        draw_string(os_package.window_canvas, "Sliders:", 330, h-80, C4_WHITE, 34.0);
        storage.f = gb_horizontal_slider(storage.f, [300, 300, 150, 15], mouseinfo).percentage;
        storage.f = basic_vertical_slider(os_package.window_canvas, storage.f, [500, 300, 15, 150], mouseinfo, Default::default()).percentage;
        

        //NOTE scroll bar
        let scrollbar_contents = ["a", "b", "c", "d", "e", "f", "g", "h", "i", "j", "k", "l", "m", "n", "o", "p", "q", "r", "s", "t", "u", "v"];
        let scrollbar_font_size = 30.0;
        {
            let sub_canvas_h = storage.sub_canvas.as_mut().unwrap().canvas.h;
            let scrollbar_sublength_frac =  sub_canvas_h as f32 / (scrollbar_contents.len() as f32 * scrollbar_font_size);

            let sb = basic_vertical_scrollbar(os_package.window_canvas, 600, 0, sub_canvas_h, scrollbar_sublength_frac, storage.scroll_frac, storage.scroll_active, mouseinfo, Default::default());
            storage.scroll_active = sb.activated;
            storage.scroll_frac = sb.position_frac;



            {
                let mut_subcanvas  = storage.sub_canvas.as_mut().unwrap();

                let sub_w = mut_subcanvas.canvas.w;
                let sub_h = mut_subcanvas.canvas.h;

                draw_rect(&mut mut_subcanvas.canvas, [0, 0, sub_w, sub_h], [0.5, 0.01, 0.01, 1.0], true);
                for (i, it) in scrollbar_contents.iter().rev().enumerate(){

                    let y = i as i32 * scrollbar_font_size as i32 - 120 + ((sub_h + 120) as f32 * sb.offset_frac) as i32;
                    draw_string(&mut mut_subcanvas.canvas, it, 5, y, C4_WHITE, scrollbar_font_size);
                }
                draw_subcanvas( os_package.window_canvas, mut_subcanvas, 610, 0, 1.0);
            }
        }
        {
            let sub_canvas_w = storage.horz_sub_canvas.as_mut().unwrap().canvas.w;
            let scrollbar_sublength =  (scrollbar_contents.len() as f32 * scrollbar_font_size);
            let scrollbar_sublength_frac =  sub_canvas_w as f32 / (scrollbar_contents.len() as f32 * scrollbar_font_size);

            let sb = basic_horizontal_scrollbar(os_package.window_canvas, 750, 100, sub_canvas_w, scrollbar_sublength_frac, storage.horz_scroll_frac, storage.horz_scroll_active, mouseinfo, Default::default());
            storage.horz_scroll_active = sb.activated;
            storage.horz_scroll_frac = sb.position_frac;
            {
                let mut_subcanvas  = storage.horz_sub_canvas.as_mut().unwrap();

                let sub_w = sub_canvas_w;
                let sub_h = mut_subcanvas.canvas.h;

                draw_rect(&mut mut_subcanvas.canvas, [0, 0, sub_w, sub_h], [0.01, 0.01, 0.5, 1.0], true);
                for (i, it) in scrollbar_contents.iter().enumerate(){
                    //TODO offset_frac is broken here not sure why.
                    let x = i as i32 * scrollbar_font_size as i32 + ( (-sb.offset_frac) * (scrollbar_sublength) as f32) as i32;

                    draw_string(&mut mut_subcanvas.canvas, it, x, 5, C4_WHITE, scrollbar_font_size);
                }
                draw_subcanvas( os_package.window_canvas, mut_subcanvas, 750, 110, 1.0);
            }
        }
    }*/
    return 0;
}}



