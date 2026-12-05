import re
from collections.abc import Callable
from sys import stdin

from utils import run_solution

original_expr = []


def cutoff(x, fn):
  result = fn(x)
  return result if result <= 9999 else x


def part1(transformations: dict[int, Callable[[int], int]]):
  values = set()
  stack = [(0, 0)]

  while stack:
    value, depth = stack.pop()
    if depth == 3:
      values.add(value)
      continue
    for fn in transformations.values():
      stack.append((fn(value), depth + 1))

  print(sum(values))


def part2(transformations: dict[int, Callable[[int], int]]):
  seen = set()
  values = set()
  stack = [0]

  while stack:
    value = stack.pop()
    values.add(value)
    for i, fn in transformations.items():
      # Avoid cycles
      if (i, value) in seen:
        continue
      seen.add((i, value))
      stack.append(cutoff(value, fn))

  print(sum(values))


def get_functor(expression: str) -> Callable[[int], int]:
  append_match = re.search(r"\[(\d+)\]", expression)
  if append_match:
    to_append = append_match.group(1)
    return lambda x: int(to_append) if x == "0" else int(str(x) + to_append)

  binary_match = re.search(r"\[([\/\*])(\d+)\]", expression)
  if binary_match:
    operation = binary_match.group(1)
    operand = int(binary_match.group(2))
    return {"*": lambda x: operand * x, "/": lambda x: x // operand}[operation]

  replace_match = re.search(r"\[(\d+)->(\d+)\]", expression)
  if replace_match:
    to_find = replace_match.group(1)
    to_replace = replace_match.group(2)
    return lambda x: int(str(x).replace(to_find, to_replace))

  octal_match = re.search(r"\[oct\]", expression)
  if octal_match:
    return lambda x: int(f"{x:o}")

  # bksp operation is the only operation left, so no need to re.match it
  return lambda x: 0 if 0 <= x <= 9 else int(str(x)[:-1])


def read_input() -> dict[int, Callable[[int], int]]:
  global original_expr
  original_expr = stdin.readline().strip().split()
  return {i: get_functor(expr) for i, expr in enumerate(original_expr)}


run_solution(read_input, {"1": part1, "2": part2})
