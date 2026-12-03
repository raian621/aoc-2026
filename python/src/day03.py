from sys import stdin

from utils import run_solution


def read_input() -> list[str]:
  return [line.strip() for line in stdin]


def part1(grid: list[str], enable_rotation=False):
  kernel_size = 2
  rows = len(grid)
  cols = len(grid[0])
  min_len = min(rows, cols)
  square_count = 0

  for kernel_size in range(2, min_len + 1):
    for row in range(rows - kernel_size + 1):
      for col in range(cols - kernel_size + 1):
        for rotation in range(kernel_size - 1 if enable_rotation else 1):
          if all(
            x == "#"
            for x in [
              grid[row][col + rotation],
              grid[row + rotation][col + kernel_size - 1],
              grid[row + kernel_size - 1][col + kernel_size - 1 - rotation],
              grid[row + kernel_size - 1 - rotation][col],
            ]
          ):
            square_count += 1

  print(square_count)


run_solution(
  read_input, {"1": part1, "2": lambda grid: part1(grid, enable_rotation=True)}
)
