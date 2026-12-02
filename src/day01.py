from collections import Counter
from collections.abc import Callable
from functools import reduce
from sys import stdin

from .utils import run_solution

type PairSortKeyFn = Callable[[tuple[int, int]], int]


def read_input() -> list[int]:
  return [int(line) for line in stdin]


def sort_by_freq(arr: list[int], key: PairSortKeyFn) -> list[int]:
  return [i for i, _ in sorted(Counter(arr).items(), key=key)]


def part1(arr: list[int], key: PairSortKeyFn):
  print(reduce(lambda acc, x: acc * x, sort_by_freq(arr, key)[-3:], 1))


run_solution(
  read_input,
  {
    # Part 1 asks for the 3 most frequent, part 2 asks for the 3 least frequent,
    # so we can just reverse the order of the frequency sort to get the answer
    # for part 2
    "1": lambda data: part1(data, key=lambda x: x[1]),
    "2": lambda data: part1(data, key=lambda x: -x[1]),
  },
)
