use std::{array, cell::RefCell, io, rc::Rc};

use ratatui::{
    Frame, Terminal,
    buffer::Buffer,
    layout::{Alignment, Constraint, Layout, Rect},
    style::{Color, Style, Stylize},
    widgets::{Block, BorderType, Paragraph, StatefulWidget, Widget},
};

use ratzilla::{
    WebGl2Backend, WebRenderer,
    event::{KeyCode, KeyEvent, MouseButton, MouseEvent, MouseEventKind},
};

fn main() -> io::Result<()> {
    let backend = WebGl2Backend::new()?;
    let mut terminal = Terminal::new(backend)?;

    let state = Rc::new(App::default());

    let mouse_event_state = Rc::clone(&state);
    terminal.on_mouse_event(move |mouse_event| {
        mouse_event_state.handle_mouse_events(&mouse_event);
    })?;

    let key_event_state = Rc::clone(&state);
    terminal.on_key_event(move |key_event| {
        key_event_state.handle_events(&key_event);
    })?;

    let render_state = Rc::clone(&state);
    terminal.draw_web(move |frame| {
        render_state.render(frame);
    });

    Ok(())
}

#[derive(Default)]
struct App {
    counter: RefCell<u8>,
    array: [[u8; 3]; 3],
}

struct Grid<'state> {
    cols: usize,
    rows: usize,
    state: &'state App,
}

impl Grid<'_> {}

impl Widget for Grid<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let col_constraints = (0..self.cols).map(|_| Constraint::Length(9));
        let row_constraints = (0..self.rows).map(|_| Constraint::Length(3));
        let horizontal = Layout::horizontal(col_constraints).spacing(1);
        let vertical = Layout::vertical(row_constraints).spacing(1);

        // for x in (0..2) {
        //     for y in (0..2) {
        //         array[x][y] = 1;
        //     }
        // }

        let cells = area
            .layout_vec(&vertical)
            .into_iter()
            .flat_map(|row| row.layout_vec(&horizontal));

        // for i (cols) and j(rows) and then do that
        // but how to detect them?
        // How to make thema  perfect grid?
        // how to move them to the center?
        // I need to get counter into here as a test. How to do that? Take function input?

        for (i, cell) in cells.enumerate() {
            Paragraph::new(format!("Area {}", self.state.array[1][1]))
                .block(Block::bordered())
                .render(cell, buf);
        }
    }
}

impl App {
    fn render(&self, frame: &mut Frame) {
        let counter = self.counter.borrow();

        let grid = Grid {
            cols: 3,
            rows: 3,
            state: &self,
        };

        let block = Block::bordered()
            .title("Notakto Web")
            .title_alignment(Alignment::Center)
            .border_type(BorderType::Rounded);

        let text = format!(
            "This is a Ratzilla template.\n\
             Press left and right to increment and decrement the counter respectively.\n\
             Counter: {counter}",
        );

        let inner = block.inner(frame.area());

        frame.render_widget(grid, inner);

        frame.render_widget(block, frame.area());
    }

    fn handle_events(&self, key_event: &KeyEvent) {
        let mut counter = self.counter.borrow_mut();
        match key_event.code {
            KeyCode::Left => *counter = counter.saturating_sub(1),
            KeyCode::Right => *counter = counter.saturating_add(1),
            _ => {}
        }
    }

    fn handle_mouse_events(&self, mouse_event: &MouseEvent) {
        //let mut array = self.array.borrow_mut();
        let mut counter = self.counter.borrow_mut();
        let mut array = self.array;
        match mouse_event.kind {
            MouseEventKind::ButtonDown(MouseButton::Left) => *counter = counter.saturating_sub(1),
            MouseEventKind::Moved => {}
            _ => {}
        }
    }

    fn is_in_area(col: u16, row: u16, area: Rect) -> bool {
        col >= area.x && col < area.x + area.width && row >= area.y && row < area.y + area.height
    }
}
