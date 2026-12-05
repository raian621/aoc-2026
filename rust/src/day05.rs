use std::collections::HashSet;

fn main() {
  let args: Vec<String> = std::env::args().collect();
  let part = if args.len() == 2 {
    Some(args[1].clone())
  } else {
    None
  };

  let transformations: Vec<Box<dyn Fn(i64) -> i64>> = std::io::stdin()
    .lines()
    .next()
    .unwrap()
    .unwrap()
    .split(' ')
    .map(|expr| get_functor(&expr[1..expr.len() - 1]))
    .collect();

  match part {
    Some(s) => match s.as_str() {
      "1" => part1(&transformations),
      "2" => part2(&transformations),
      _ => both_parts(&transformations),
    },
    None => both_parts(&transformations),
  };
}

fn get_functor(expr: &str) -> Box<dyn Fn(i64) -> i64> {
  match expr {
    "bksp" => return Box::new(|x| x / 10),
    "oct" => return Box::new(|x| convert_to_octal(x)),
    _ => (),
  };

  if expr.len() == 1 {
    let to_append: i64 = expr.parse().unwrap();
    return Box::new(move |x| x * 10 + to_append);
  }

  if expr.starts_with('*') {
    let operand: i64 = expr[1..].parse().unwrap();
    return Box::new(move |x| x * operand);
  }

  if expr.starts_with('/') {
    let operand: i64 = expr[1..].parse().unwrap();
    return Box::new(move |x| x / operand);
  }

  let to_find = expr[0..=0].parse().unwrap();
  let to_replace = expr[3..=3].parse().unwrap();
  Box::new(move |x| replace_digits(x, to_find, to_replace))
}

fn convert_to_octal(mut num: i64) -> i64 {
  if num < 8 {
    return num;
  } else {
    let mut octal = 0;
    let mut power = 1;
    while num > 0 {
      octal += power * (num % 8);
      power *= 10;
      num /= 8;
    }
    octal
  }
}

fn replace_digits(mut num: i64, to_find: i64, to_replace: i64) -> i64 {
  if num == 0 && to_find == 0 {
    return to_replace;
  }
  let mut new_num = 0;
  let mut power = 1;
  while num > 0 {
    let digit = num % 10;
    let new_digit = if digit == to_find { to_replace } else { digit };
    new_num += power * new_digit;
    power *= 10;
    num /= 10;
  }
  new_num
}

fn both_parts(transformations: &[Box<dyn Fn(i64) -> i64>]) {
  println!("Part 1 solution:");
  part1(transformations);
  println!("Part 2 solution:");
  part2(transformations);
}

fn part1(transformations: &[Box<dyn Fn(i64) -> i64>]) {
  let mut values = HashSet::new();
  let mut stack = vec![(0, 0)];

  while !stack.is_empty() {
    let (value, depth) = stack.pop().unwrap();
    if depth == 3 {
      values.insert(value);
      continue;
    }
    transformations
      .iter()
      .for_each(|fnc| stack.push((fnc(value), depth + 1)));
  }

  println!("{}", values.iter().sum::<i64>())
}

fn part2(transformations: &[Box<dyn Fn(i64) -> i64>]) {
  let mut seen_expr = HashSet::<(i64, usize)>::new();
  let mut stack = vec![0];
  let mut values = HashSet::new();

  while !stack.is_empty() {
    let value = stack.pop().unwrap();
    values.insert(value);
    transformations.iter().enumerate().for_each(|(i, fnc)| {
      let expr = (value, i);
      if seen_expr.contains(&expr) {
        return;
      }
      seen_expr.insert(expr);
      let next_value = fnc(value);
      let new_value = if next_value <= 9999 {
        next_value
      } else {
        value
      };
      if new_value == value {
        return;
      }
      stack.push(new_value);
    });
  }

  println!("{}", values.iter().sum::<i64>());
}
