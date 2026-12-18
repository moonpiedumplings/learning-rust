use std::{
    array,
    cell::{Ref, RefCell},
    io,
    rc::Rc,
};

// I think everything I was going to put in here ended up as dead code instead

// deprecated because of Rect.contains
fn is_in_area(col: u16, row: u16, area: Rect) -> bool {
    col >= area.x && col < area.x + area.width && row >= area.y && row < area.y + area.height
}
