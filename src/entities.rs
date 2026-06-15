use crate::{
    frame::{self, Drawable, Frame},
    NUM_COLS, NUM_ROWS,
};

use rusty_time::Timer;
use std::{time::Duration};

/* Reglas */
/***
 * 1. Superpoblacion
 *  Una celula viva con mas de tres vecinas muere
 * 2. Aislamiento
 *  Una celula viva con menos de dos vecinas vivas muere
 * 3. Reproduccion
 *  Una celula muerta que tiene exactamente 3 vecinas vivas nace
 * 4. Supervivencia
 *  Una celula viva con 2 o 3 vecinas vivas sobrevive a la siguiente generacion
 */

pub struct Cell {
    pub x: usize,
    pub y: usize,
    pub status: bool,
}

pub struct Entity {
    pub cells: Vec<Cell>,
    //pub status: bool,
}

pub struct World {
    pub entities: Vec<Entity>,
    pub total_count: usize,
    move_timer: Timer,
}

impl Entity {
    pub fn update(&mut self) {
        self.apply_rules();
    }

    pub fn apply_rules(&mut self) {
        let (min_x, max_x, min_y, max_y) = self.get_boundaries();
        let mut new_positions = Vec::new();
        for x in min_x..=max_x {
            for y in min_y..=max_y {
                let current_cell_active = self
                    .cells
                    .iter()
                    .any(|cell| cell.x == x && cell.y == y && cell.status);
                if current_cell_active {
                    let temp_cell = Cell { x, y, status: true };
                    let neighbours = self.get_active_neighbours(&temp_cell);
                    let neighbour_count = neighbours.len();
                    if neighbour_count == 2 || neighbour_count == 3 {
                        //rulers 1. 2. 4.
                        new_positions.push(Cell { x, y, status: true });
                    }
                } else {
                    let temp_cell = Cell {
                        x,
                        y,
                        status: false,
                    };
                    let neighbours = self.get_active_neighbours(&temp_cell);
                    if neighbours.len() == 3 {
                        //ruler 3.
                        new_positions.push(Cell { x, y, status: true });
                    }
                }
            }
        }
        self.cells = new_positions;
    }

    pub fn get_active_neighbours(&self, cell: &Cell) -> Vec<Cell> {
        let mut neighbours = Vec::new();
        let min_x = if cell.x > 0 { cell.x - 1 } else { 0 };
        let min_y = if cell.y > 0 { cell.y - 1 } else { 0 };
        let max_x = std::cmp::min(cell.x + 1, NUM_COLS - 1);
        let max_y = std::cmp::min(cell.y + 1, NUM_ROWS - 1);
        for x in min_x..=max_x {
            for y in min_y..=max_y {
                if x == cell.x && y == cell.y {
                    continue;
                }
                if let Some(neighbor) = self
                    .cells
                    .iter()
                    .find(|&pos| pos.x == x && pos.y == y && pos.status)
                {
                    neighbours.push(Cell {
                        x: neighbor.x,
                        y: neighbor.y,
                        status: neighbor.status,
                    });
                }
            }
        }
        neighbours
    }

    /**
     * return min x max x min y max y
     */
    pub fn get_boundaries(&self) -> (usize, usize, usize, usize) {
    if self.cells.is_empty() {
        return (0, 0, 0, 0);
    }
    let min_x = self.cells.iter().map(|pos| pos.x).min().unwrap().saturating_sub(1);
    let max_x = std::cmp::min(
        self.cells.iter().map(|pos| pos.x).max().unwrap() + 1, 
        NUM_COLS - 1
    );
    let min_y = self.cells.iter().map(|pos| pos.y).min().unwrap().saturating_sub(1);
    let max_y = std::cmp::min(
        self.cells.iter().map(|pos| pos.y).max().unwrap() + 1, 
        NUM_ROWS - 1
    );
    (min_x, max_x, min_y, max_y)
}
}

impl World {
    pub fn new() -> Self {
        let mut entities: Vec<Entity> = Vec::new();
        let new_cells = vec![
            Cell {
                x: NUM_COLS / 2,
                y: (NUM_ROWS / 2),
                status: true,
            },
            Cell {
                x: (NUM_COLS / 2) + 1,
                y: NUM_ROWS / 2,
                status: true,
            },
            Cell {
                x: (NUM_COLS / 2) - 1,
                y: (NUM_ROWS / 2),
                status: true,
            },
             Cell {
                x: NUM_COLS / 2,
                y: (NUM_ROWS / 2)+1,
                status: true,
            },
             Cell {
                x: NUM_COLS / 2,
                y: (NUM_ROWS / 2)-1,
                status: true,
            },

            Cell {
                x: (NUM_COLS / 2) + 1,
                y: (NUM_ROWS / 2) + 4,
                status: true,
            },
            Cell {
                x: (NUM_COLS / 2),
                y: (NUM_ROWS / 2) + 5,
                status: true,
            },
             Cell {
                x: NUM_COLS / 2-6,
                y: (NUM_ROWS / 2)+1+4,
                status: true,
            },
             Cell {
                x: NUM_COLS / 2+1,
                y: (NUM_ROWS / 2)-1+4,
                status: true,
            },

            Cell {
                x: (NUM_COLS / 2)-4,
                y: (NUM_ROWS / 2) - 6,
                status: true,
            },
             Cell {
                x: NUM_COLS / 2 + 5,
                y: (NUM_ROWS / 2)-3,
                status: true,
            },
             Cell {
                x: NUM_COLS / 2,
                y: (NUM_ROWS / 2)-1-4+2,
                status: true,
            },
            Cell {
                x: NUM_COLS / 2+6,
                y: (NUM_ROWS / 2)-4,
                status: true,
            },

            Cell {
                x: (NUM_COLS / 2) + 4 + 1,
                y: (NUM_ROWS / 2),
                status: true,
            },
             Cell {
                x: (NUM_COLS / 2) + 1,
                y: (NUM_ROWS / 2)-4,
                status: true,
            },
             Cell {
                x: (NUM_COLS / 2) + 4,
                y: (NUM_ROWS / 2),
                status: true,
            },
            Cell {
                x: (NUM_COLS / 2) + 4,
                y: (NUM_ROWS / 2) - 1,
                status: true,
            },
        ];
        entities.push(Entity {
            cells: new_cells,
        });
        let total_count = entities.len();
        Self {
            entities,
            total_count: total_count,
            move_timer: Timer::new(Duration::from_millis(200)),
        }
    }

    pub fn update(&mut self, delta: Duration) -> bool {
        self.move_timer.tick(delta);
        if self.move_timer.finished() {
            self.move_timer.reset();
            //entity actions timed by delta
            self.entities.iter_mut().for_each(|entity| {
                entity.update();
            });
            return true;
        }
        false
    }
}

impl Default for World{
    fn default() -> Self {
        Self::new()
    }
}


impl Drawable for World{
    fn draw(&self, frame: &mut Frame) {
        for entity in self.entities.iter() {
            for cell in entity.cells.iter(){
                frame[cell.x][cell.y] = if cell.status {
                    'O'
                }else{
                    ' '
                }
            }
        }
    }
}

