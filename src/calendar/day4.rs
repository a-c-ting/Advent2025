use std::fs;

pub fn run_day4() {
    let input_path = ".\\input\\4";
    println!("Reading file {}", input_path);

    let raw_input = fs::read_to_string(input_path).expect("Error in reading file");

    let mut data = Grid::new(raw_input);
    let first_run_rolls = data.count_obtainable_rolls_single_run(); // Run No. 1
    let remaining_runs_rolls = data.total_obtainable_rolls(); // Run No. 2 onwards
    println!("(Part 1) Accessible Roll Count: {}", first_run_rolls);
    println!("(Part 2) Total Accesible Rolls: {}", first_run_rolls + remaining_runs_rolls);
}

/** NOTES:
 * Implementing 2-d grid as a single vector. Random choice.
 * */
struct Grid {
    x_max: usize,
    y_max: usize,
    data: Vec<u8>,
}

impl Grid {
    fn new(input: String) -> Self {
        Grid {
            x_max: input.lines().next().unwrap().len(),
            y_max: input.lines().count(),
            data: input
                .as_bytes()
                .iter()
                .filter_map(|s| if *s != 10u8 { Some(*s) } else { None })
                .collect::<Vec<u8>>(),
        }
    }

    fn get_current_xy(&self, target: usize) -> (usize, usize) {
        (
            target % self.x_max,
            target / self.y_max
        )
    }

    fn get_index(&self, x: usize, y: usize) -> usize {
        y * self.x_max + x
    }

    fn count_nearby_rolls(&self, (x, y): (usize, usize)) -> usize {
        let mut nr_count = 0;

        let x_min = if x == 0 { 0 } else { x - 1 };
        let x_max = if x == self.x_max - 1 { self.x_max - 1 } else { x + 1 };
        let y_min = if y == 0 { 0 } else { y - 1 };
        let y_max = if y == self.y_max - 1 { self.y_max - 1 } else { y + 1 };

        for temp_x in x_min..=x_max {
            for temp_y in y_min..=y_max {
                if temp_x == x && temp_y == y {
                    continue;
                }
                if self.data[self.get_index(temp_x, temp_y)] == 64 {
                    nr_count += 1;
                }
            }
        }

        nr_count
    }

    fn count_obtainable_rolls_single_run(&mut self) -> usize {
        let mut or_count = 0;
        let mut updatelist: Vec<usize> = vec![];

        for (index, container) in self.data.iter().enumerate() {
            if *container == 64
            && self.count_nearby_rolls(self.get_current_xy(index)) < 4 {
                or_count += 1;
                updatelist.push(index); // Part 2
            }
        }

        // Part 2; mut self required since we need to update data
        for index in updatelist {
            self.data[index] = 46; //data update
        }

        or_count
    }

    // same here on mut self
    fn total_obtainable_rolls(&mut self) -> usize {
        let mut current_obtainable_rolls = 1;
        let mut total_rolls = 0;

        while current_obtainable_rolls != 0 {
            current_obtainable_rolls = self.count_obtainable_rolls_single_run();
            total_rolls += current_obtainable_rolls;
        }

        total_rolls
    }
}
