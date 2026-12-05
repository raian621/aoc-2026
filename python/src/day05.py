from collections.abc import Callable
from sys import stdin

from utils import run_solution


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
      new_value = cutoff(value, fn)
      if new_value != value:
        stack.append(new_value)

  print(sum(values))


def convert_to_octal(n: int) -> int:
  if n < 8:
    return n
  octal = 0
  power = 1
  while n > 0:
    octal += power * (n % 8)
    power *= 10
    n //= 8
  return octal

def replace_digits(n: int, to_find: int, to_replace: int) -> int:
  if n == 0 and to_find == 0:
    return to_replace
  replaced = 0
  power = 1
  while n > 0:
    digit = n % 10
    replaced += power * (to_replace if digit == to_find else digit)
    power *= 10
    n //= 10
  return replaced

def get_functor(expression: str) -> Callable[[int], int]:
  if expression == "oct":
    return convert_to_octal

  if expression == "bksp":
    return lambda x: x // 10

  if len(expression) == 1:
    return lambda x: x * 10 + int(expression)

  if expression[0] in "*/":
    operand = int(expression[1:])
    return {"*": lambda x: operand * x, "/": lambda x: x // operand}[
      expression[0]
    ]

  to_find = int(expression[0])
  to_replace = int(expression[3])
  return lambda x: replace_digits(x, to_find, to_replace)


def read_input() -> dict[int, Callable[[int], int]]:
  return {
    i: get_functor(expr[1:-1])
    for i, expr in enumerate(stdin.readline().strip().split())
  }


run_solution(read_input, {"1": part1, "2": part2})
