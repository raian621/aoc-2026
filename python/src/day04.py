from sys import stdin

from utils import run_solution


def read_input():
  return [line.strip() for line in stdin]


def window_repeats(code: str, window_size: int) -> bool:
  window = list(code[:window_size])
  for i in range(1, 1 + len(code) // window_size):
    offset = window_size * i
    for j in range(min(window_size, len(code) - offset)):
      if window[j] == "?":
        window[j] = code[j + offset]
      elif window[j] != code[j + offset] and code[j + offset] != "?":
        return False
  return True


def get_window_size(code: str) -> int:
  for window_size in range(1, len(code)):
    if window_repeats(code, window_size):
      return window_size
  return len(code)


def part1(codes: list[str]):
  print(sum(get_window_size(code) for code in codes))


def part2(codes: list[str]):
  return part1(["".join(codes)])


run_solution(read_input, {"1": part1, "2": part2})
