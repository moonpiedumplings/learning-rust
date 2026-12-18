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
    widgets::{Block, BorderType, Paragraph, StatefulWidget, Widget},
};

use ratzilla::{
    WebGl2Backend, WebRenderer,
    event::{KeyCode, KeyEvent, MouseButton, MouseEvent, MouseEventKind},
    web_sys,
};

mod gridget;
use gridget::Grid;

mod cwidget;
use cwidget::{CustomWidget, EventHandler};
mod notakto;
mod overlay;

fn main() -> io::Result<()> {
    let backend = WebGl2Backend::new()?;
    let mut terminal = Terminal::new(backend)?;

    let state = Rc::new(App::default());
    let mut array = state.array.borrow_mut();

    array[1][1] = 1;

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

#[derive(Debug, Default, PartialEq)]
enum State {
    #[default]
    Init,
    Running,
    Lost,
}

#[derive(Default)]
struct App {
    counter: RefCell<u8>,
    array: RefCell<[[i32; 3]; 3]>,
    mouse_position: RefCell<Position>,
    cells_grid: RefCell<[[Rect; 3]; 3]>,
    game_lost: RefCell<bool>,
    game_state: RefCell<State>,
    widget_vec: RefCell<Vec<Box<dyn CustomWidget>>>,
}

impl App {
    fn render(&self, frame: &mut Frame) {
        let mut widget_vec = self.widget_vec.borrow_mut();
        widget_vec.clear();

        let grid = Grid {
            cols: 3,
            rows: 3,
            state: &self,
        };

        //(*widget_vec).push(Box::new(grid.clone()));

        //(*widget_vec).push(&grid);

        let block = Block::bordered()
            .title("Notakto Web")
            .title_alignment(Alignment::Center)
            .border_type(BorderType::Rounded);

        let overlay = overlay::Overlay::default();

        let lose_block =
            Paragraph::new("You lose!").block(Block::bordered().border_type(BorderType::Double));

        let inner = block.inner(frame.area());

        let game_state = self.game_state.borrow();

        if ((*game_state).eq(&State::Init)) {
            frame.render_widget(overlay, inner);
        } else if ((*game_state).eq(&State::Lost)) {
            frame.render_widget(lose_block, inner);
        } else {
            frame.render_widget(grid, inner);
        }

        frame.render_widget(block, frame.area());
    }

    fn handle_events(&self, key_event: &KeyEvent) {
        let mut array = self.array.borrow_mut();
        match key_event.code {
            // KeyCode::Left => (*array)[2][2] = (*array)[2][2] + 1,
            // KeyCode::Right => (*array)[2][2] = (*array)[2][2] - 1,
            _ => {}
        }
    }

    fn handle_mouse_events(&self, mouse_event: &MouseEvent) {
        let mut array = self.array.borrow_mut();
        let cells_grid = self.cells_grid.borrow();
        let mut mouse_position = self.mouse_position.borrow_mut();
        let mut game_state = self.game_state.borrow_mut();
        match mouse_event.kind {
            MouseEventKind::ButtonUp(MouseButton::Left) => {
                if ((*game_state).eq(&State::Init)) {
                    *game_state = State::Running;
                }
                for i in 0..3 {
                    for j in 0..3 {
                        if cells_grid[i][j].contains(*mouse_position) {
                            notakto::handle_player_move((&mut *array), i as i32, j as i32);
                            //(*array)[i][j] = 1;
                            // this is how to debug
                            //web_sys::console::log_1(&format!("{i} {j}").into());
                        }
                    }
                }
                if notakto::check_loss(*array) {
                    *game_state = State::Lost;
                    web_sys::console::log_1(&"You lose!".into());
                }
            }
            MouseEventKind::Moved => {
                *mouse_position = Position::new(mouse_event.col, mouse_event.row)
            }
            _ => {}
        }
    }
}
