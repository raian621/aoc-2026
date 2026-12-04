use std::collections::HashMap;

fn main() {
  let args: Vec<String> = std::env::args().collect();
  let part = if args.len() == 2 {
    Some(args[1].clone())
  } else {
    None
  };

  let order: HashMap<char, i32> =
    HashMap::from_iter("roygbv".chars().enumerate().map(|(i, c)| (c, i as i32)));
  let instructions: Vec<i32> = std::io::stdin()
    .lines()
    .next()
    .unwrap()
    .unwrap()
    .chars()
    .map(|c| *order.get(&c).unwrap_or(&0))
    .collect();

  match part {
    Some(s) => match s.as_str() {
      "1" => part1(&instructions),
      "2" => part2(&instructions),
      _ => both_parts(&instructions),
    },
    None => both_parts(&instructions),
  };
}

fn part1(instructions: &[i32]) {
  println!(
    "{}",
    instructions
      .iter()
      .fold((0, 0), |(curr, total_distance), dest| {
        (*dest, total_distance + distance(curr, *dest))
      })
      .1
  );
}

fn both_parts(instructions: &[i32]) {
  println!("Part 1 solution:");
  part1(instructions);
  println!("Part 2 solution:");
  part2(instructions);
}

fn part2(instructions: &[i32]) {
  let mut new_instructions = instructions.to_vec().clone();
  let mut destinations = HashMap::from_iter(instructions.iter().map(|i| (*i, true)));
  let instruction_ordering: HashMap<i32, usize> =
    find_max_hop_distance_order(&mut destinations, 0, 0)
      .0
      .into_iter()
      .rev()
      .enumerate()
      .map(|(i, dest)| (dest, i))
      .collect();

  new_instructions.sort_by_key(|instruction| instruction_ordering.get(instruction).unwrap());
  part1(&new_instructions);
}

fn distance(curr: i32, dest: i32) -> i32 {
  6 - (6 - dest + curr) % 6
}

fn find_max_hop_distance_order(
  destinations: &mut HashMap<i32, bool>,
  depth: usize,
  source: i32,
) -> (Vec<i32>, i32) {
  if depth > destinations.len() {
    return (vec![], 0);
  }

  let mut max_distance = 0;
  let mut max_order = vec![];

  for (dest, _) in destinations.clone().iter().filter(|(_, present)| **present) {
    destinations.insert(*dest, false);
    let (next_order, next_distance) = find_max_hop_distance_order(destinations, depth + 1, *dest);
    destinations.insert(*dest, true);
    let curr_distance = distance(source, *dest) + next_distance;
    if curr_distance > max_distance {
      max_order = next_order;
      max_distance = curr_distance;
    }
  }

  max_order.push(source);
  (max_order, max_distance)
}
