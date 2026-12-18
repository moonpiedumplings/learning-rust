use std::{array, cell::RefCell, io, rc::Rc};

use ratatui::{
    Frame, Terminal,
    buffer::Buffer,
    layout::{Alignment, Constraint, Layout, Position, Rect},
    style::{Color, Style, Stylize},
    widgets::{Block, BorderType, Paragraph, StatefulWidget, Widget},
};

use ratzilla::{
    WebGl2Backend, WebRenderer,
    event::{KeyCode, KeyEvent, MouseButton, MouseEvent, MouseEventKind},
    web_sys,
};

mod events;

pub mod events {

    pub trait EventHandler {
        // do we need to feed the grid here?s
        fn handle_mouse_event(&self);
        // maybe we will add handle keyboard events?
    }
}
