fn main() {
  let args: Vec<String> = std::env::args().collect();
  let part = if args.len() == 2 {
    Some(args[1].clone())
  } else {
    None
  };

  let codes: Vec<Vec<char>> = std::io::stdin()
    .lines()
    .map(|line| line.unwrap().chars().collect())
    .collect();

  match part {
    Some(s) => match s.as_str() {
      "1" => part1(&codes),
      "2" => part1(&codes),
      _ => both_parts(&codes),
    },
    None => both_parts(&codes),
  };
}

fn both_parts(codes: &[Vec<char>]) {
  println!("Part 1 solution:");
  part1(codes);
  println!("Part 2 solution:");
  part1(&vec![
    codes
      .into_iter()
      .fold(vec![], |acc, x| [acc.as_slice(), x.as_slice()].concat()),
  ]);
}

fn part1(codes: &[Vec<char>]) {
  let cost = codes
    .iter()
    .fold(0, |sum, code| sum + get_window_size(code));
  println!("{cost}");
}

fn get_window_size(code: &[char]) -> usize {
  (1..code.len())
    .find(|window_size| window_repeats(code, *window_size))
    .unwrap_or(code.len())
}

fn window_repeats(code: &[char], window_size: usize) -> bool {
  let mut window = code[0..window_size].to_vec();

  (0..code.len()).step_by(window_size).all(|offset| {
    let window_to_check = usize::min(window_size, code.len() - offset);
    (0..window_to_check).all(|i| {
      if window[i] == '?' {
        window[i] = code[offset + i];
        true
      } else {
        window[i] == code[offset + i] || code[offset + i] == '?'
      }
    })
  })
}
