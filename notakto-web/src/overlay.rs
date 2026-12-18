use std::{
    array,
    cell::{Ref, RefCell},
    io,
    rc::Rc,
};

use ratatui::{
    Frame, Terminal,
    buffer::Buffer,
    layout::{Alignment, Constraint, Flex, Layout, Position, Rect},
    style::{Color, Style, Stylize},
    text::{Line, Text},
    widgets::{Block, BorderType, Borders, Clear, Paragraph, StatefulWidget, Widget, Wrap},
};

use ratzilla::{
    WebGl2Backend, WebRenderer,
    event::{KeyCode, KeyEvent, MouseButton, MouseEvent, MouseEventKind},
    web_sys,
};

#[derive(Debug, Default)]
pub struct Overlay<'a> {
    title: Line<'a>,
    content: Text<'a>,
    border_style: Style,
    title_style: Style,
    style: Style,
}

impl Overlay<'_> {
    fn title_text(&self) -> String {
        return String::from("Welcome to Notakto!");
    }

    fn paragraph_content(&self) -> String {
        return String::from("Welcome to Notakto paragraph!");
    }
}

impl Widget for Overlay<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        // ensure that all cells under the popup are cleared to avoid leaking content
        Clear.render(area, buf);
        let block = Block::new()
            .title(Line::from(self.title_text()))
            .title_style(Style::new().white().bold())
            .borders(Borders::ALL)
            .border_style(Style::new().red());
        Paragraph::new(self.paragraph_content())
            .wrap(Wrap { trim: true })
            .style(self.style)
            .block(block)
            .render(area, buf);
    }
}
