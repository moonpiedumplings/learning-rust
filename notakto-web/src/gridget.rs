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

use crate::cwidget::CustomWidget;
use crate::notakto;
use crate::{State, cwidget::EventHandler};

// uses App from main
use super::App;

#[derive(Clone, Copy)]
pub struct Grid<'state> {
    pub cols: usize,
    pub rows: usize,
    pub state: &'state App,
}

impl Grid<'_> {
    pub fn highlight_if_in_cell(&self, cell: Rect) -> Color {
        let position = self.state.mouse_position.borrow();
        if cell.contains(*position) {
            return Color::Red;
        } else {
            return Color::White;
        }
    }
    fn array_y(&self, i: usize) -> usize {
        if (i < 3) {
            return 0;
        } else if (i < 6) {
            return 1;
        } else {
            return 2;
        }
    }

    fn one_to_x(&self, i: i32) -> String {
        if i == 0 {
            return String::new();
        } else {
            return String::from("X");
        }
    }
}

impl EventHandler for Grid<'_> {
    fn handle_mouse_event(&self) {
        let cells_grid = self.state.cells_grid.borrow();
        let mouse_position = self.state.mouse_position.borrow();
        let mut array = self.state.array.borrow_mut();
        let mut game_state = self.state.game_state.borrow_mut();
        for i in 0..3 {
            for j in 0..3 {
                if cells_grid[i][j].contains(*mouse_position) {
                    notakto::handle_player_move((&mut *array), i as i32, j as i32);
                    //(*array)[i][j] = 1;
                    // this is how to debug
                    //web_sys::console::log_1(&format!("{i} {j}").into());i
                }
            }
        }
        if notakto::check_loss(*array) {
            *game_state = State::Lost;
            //web_sys::console::log_1(&"You lose!".into());
        }
    }
}

impl Widget for Grid<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let centered_area = area.centered(
            Constraint::Percentage(20), // horizontal
            Constraint::Percentage(30), // vertical
        );
        let col_constraints = (0..self.cols).map(|_| Constraint::Length(9));
        let row_constraints = (0..self.rows).map(|_| Constraint::Length(6));
        let horizontal = Layout::horizontal(col_constraints).spacing(1);
        let vertical = Layout::vertical(row_constraints).spacing(1);

        let array = self.state.array.borrow();

        let cells = centered_area
            .layout_vec(&vertical)
            .into_iter()
            .flat_map(|row| row.layout_vec(&horizontal));

        // for i (cols) and j(rows) and then do that
        // but how to detect them?
        // How to make thema  perfect grid?
        // how to move them to the center?

        let mut array_grid = self.state.cells_grid.borrow_mut();

        for (i, cell) in cells.enumerate() {
            Paragraph::new(format!(
                "{}",
                self.one_to_x((*array)[i % 3][self.array_y(i)])
            ))
            .centered()
            .block(Block::bordered().border_style(self.highlight_if_in_cell(cell)))
            .render(cell, buf);
            (*array_grid)[(i % 3)][self.array_y(i)] = cell;
        }
    }
}
