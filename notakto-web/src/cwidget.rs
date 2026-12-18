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

// Custom widget stuff in here
//
pub trait EventHandler {
    fn handle_mouse_event(&self) {}
}

pub trait CustomWidget: EventHandler + Widget {}

impl<T: Widget + EventHandler> CustomWidget for T {}
