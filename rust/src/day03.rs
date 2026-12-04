fn main() {
  let args: Vec<String> = std::env::args().collect();
  let part = if args.len() == 2 {
    Some(args[1].clone())
  } else {
    None
  };

  let grid: Vec<Vec<char>> = std::io::stdin()
    .lines()
    .map(|line| line.unwrap().chars().collect::<Vec<char>>())
    .collect();

  match part {
    Some(s) => match s.as_str() {
      "1" => part1(&grid, false),
      "2" => part1(&grid, true),
      _ => both_parts(&grid),
    },
    None => both_parts(&grid),
  };
}

fn part1(grid: &[Vec<char>], enable_rotation: bool) {
  let rows = grid.len();
  let cols = grid[0].len();
  let min_len = usize::min(rows, cols);
  let mut square_count = 0;

  for kernel_size in 2..min_len + 1 {
    for row in 0..rows - kernel_size + 1 {
      for col in 0..cols - kernel_size + 1 {
        let rotations = if enable_rotation { kernel_size - 1 } else { 1 };
        for rotation in 0..rotations {
          if grid[row][col + rotation] == '#'
            && grid[row + rotation][col + kernel_size - 1] == '#'
            && grid[row + kernel_size - 1][col + kernel_size - 1 - rotation] == '#'
            && grid[row + kernel_size - 1 - rotation][col] == '#'
          {
            square_count += 1
          }
        }
      }
    }
  }

  println!("{square_count}");
}

fn both_parts(grid: &[Vec<char>]) {
  println!("Part 1 solution:");
  part1(grid, false);
  println!("Part 2 solution:");
  part1(grid, true);
}
