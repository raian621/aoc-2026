use std::collections::HashMap;

fn main() {
  let args: Vec<String> = std::env::args().collect();
  let part = if args.len() == 2 {
    Some(args[1].clone())
  } else {
    None
  };

  let arr: Vec<i32> = std::io::stdin()
    .lines()
    .map(|line| line.unwrap().parse().unwrap())
    .collect();

  match part {
    Some(s) => match s.as_str() {
      "1" => part1(&arr, true),
      "2" => part2(&arr),
      _ => both_parts(&arr),
    },
    None => both_parts(&arr),
  };
}

fn both_parts(arr: &[i32]) {
  println!("Part 1 solution:");
  part1(arr, true);
  println!("Part 2 solution:");
  part2(arr);
}

fn part1(arr: &[i32], desc: bool) {
  let mut counts: Vec<(&i32, isize)> = arr
    .iter()
    .fold(HashMap::new(), |mut acc, id| {
      acc.entry(id).and_modify(|count| *count += 1).or_insert(1);
      acc
    })
    .into_iter()
    .collect();
  counts.sort_by_key(|(_, count)| if desc { -(*count) } else { *count });

  println!(
    "{}",
    counts.into_iter().take(3).fold(1, |acc, (id, _)| acc * id)
  )
}

fn part2(arr: &[i32]) {
  part1(arr, false);
}
