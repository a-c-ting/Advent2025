use std::{collections::HashSet, fs};

pub fn run_day5() {
    let input_path = ".\\input\\5";
    println!("Reading file {}", input_path);

    let raw_input = fs::read_to_string(input_path).expect("Error in reading file");

    let sc = SpoilChecker::new(raw_input);
    println!("(Part 1) Fresh Count: {}", sc.check_spoilage());
    println!("(Part 2) Fresh Count: {}", sc.check_fresh_ids_count());
}

struct SpoilChecker {
    ranges: Vec<(usize, usize)>,
    id_list: Vec<usize>,
}

impl SpoilChecker {
    fn new(input: String) -> Self {
        let mut ri_iter = input.split("\n\n");
        let ranges_raw = ri_iter.next().expect("Input validation failed");
        let id_list_raw = ri_iter.next().expect("Input Validation failed");

        SpoilChecker {
            ranges: ranges_raw
                .lines()
                .map(|x| {
                    let mut l_iter = x.split('-');
                    (l_iter.next().expect("Range validation failed").parse().expect("Parse failed"),
                    l_iter.next().expect("Range validation failed").parse().expect("Parse failed"))
                })
                .collect(),
            id_list: id_list_raw
                .lines()
                .map(|x| x.parse().expect("ID validation failed"))
                .collect(),
        }
    }

    fn check_spoilage(&self) -> usize {
        let mut fresh_counter = 0;

        for id in &self.id_list {
            let mut id_fresh_flg = false;
            for (min, max) in &self.ranges {
                if id >= min && id <= max {
                    id_fresh_flg = true;
                }
            }

            if id_fresh_flg {
                fresh_counter += 1;
            }
        }

        fresh_counter
    }

    /** NOTES:
     * Takes too much compute time and memory. Left as history record.
     * */
    fn _check_fresh_ids_count_old(&self) -> usize {
        let mut fresh_ids: HashSet<usize> = HashSet::new();

        for (min_id, max_id) in &self.ranges {
            for id in *min_id..=*max_id {
                fresh_ids.insert(id);
            }
        }

        fresh_ids.len()
    }

    fn check_fresh_ids_count(&self) -> usize {
        let mut temp_ranges = self.ranges.clone();
        temp_ranges.sort_by(|a, b| a.0.cmp(&b.0));

        temp_ranges = Self::run_combine_ranges(temp_ranges);

        let mut ctr = 0;
        for (x, y) in temp_ranges {
            ctr += y - x + 1;
        }
        ctr
    }

    fn run_combine_ranges(arranged: Vec<(usize, usize)>) -> Vec<(usize, usize)> {
        let mut temp: Vec<(usize, usize)> = Vec::new();
        let mut a_iter = arranged.iter();

        let mut c_p: (usize, usize) = *a_iter.next().unwrap();

        for p in a_iter {
            if let Some(new_range) = Self::combine_range(c_p, *p) {
                //keep combining until next range has no overlap
                c_p = new_range;
            } else {
                //store current pair and start next combinable range
                temp.push(c_p);
                c_p = *p;
            }

        }

        temp.push(c_p); //last pair

        temp
    }

    /** NOTES:
     *      a.0 is always lower than b.0 due to the sort
     * */
    fn combine_range(a: (usize, usize), b: (usize, usize)) -> Option<(usize, usize)> {
        if Self::is_mergable(a, b) {
            let new_max = if a.1 >= b.1 { a.1 } else { b.1 };
            return Some((a.0, new_max));
        }

        None
    }

    /** NOTES:
     *      1..3 and 4..6 should be considered mergeable
     * */
    fn is_mergable(a: (usize, usize), b: (usize, usize)) -> bool {
        if (a.1 + 1) >= b.0 {
            return true;
        }
        false
    }
}
