use std::{array, cell::RefCell, io, rc::Rc};

pub fn check_loss(grid: [[i32; 3]; 3]) -> bool {
    for i in 0..3 {
        if (grid[i] == [1, 1, 1]) {
            return true;
        }
    }
    for i in 0..3 {
        let mut count = 0;
        for j in 0..3 {
            if (grid[j][i] == 1) {
                count = count + 1;
            }
        }
        if (count == 3) {
            return true;
        }
    }
    if ([grid[0][0], grid[1][1], grid[2][2]] == [1, 1, 1]) {
        return true;
    }
    if ([grid[0][2], grid[1][1], grid[2][0]] == [1, 1, 1]) {
        return true;
    }

    return false;
}

pub fn handle_player_move(grid: &mut [[i32; 3]; 3], x: i32, y: i32) {
    // needs to skip if lost

    grid[x as usize][y as usize] = 1;
    if check_loss(*grid) {
        return;
    }
    // try -2, -1 first

    let mut clone_grid = grid.clone();

    if (grid[(x - 2).abs() as usize][(y - 1).abs() as usize] != 1) {
        clone_grid[(x - 2).abs() as usize][(y - 1).abs() as usize] = 1;
        if (!check_loss(clone_grid)) {
            grid[(x - 2).abs() as usize][(y - 1).abs() as usize] = 1;
        } else {
            grid[(x - 1).abs() as usize][(y - 2).abs() as usize] = 1;
        }
    } else {
        grid[(x - 1).abs() as usize][(y - 2).abs() as usize] = 1;
    }
    // then try -1, -2
}
