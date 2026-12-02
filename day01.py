from collections import Counter
from functools import reduce
from sys import stdin


def read_input() -> list[int]:
  return [int(line) for line in stdin]


sorted_by_freq = [
  i for i, _ in sorted(Counter(read_input()).items(), key=lambda x: x[1])
]
prod = lambda arr: reduce(lambda acc, x: acc * x, arr, 1)

print("Part 1:")
print(prod(sorted_by_freq[-3:]))

print("Part 2:")
print(prod(sorted_by_freq[:3]))
