from sys import stdin

from utils import run_solution

ORDINAL = {letter: i for i, letter in enumerate("roygbv")}


def read_input() -> list[int]:
  return [ORDINAL[instruction] for instruction in stdin.readline().strip()]


def distance(curr: int, dest: int) -> int:
  return 6 - (6 - dest + curr) % 6


def part1(instructions: list[int]):
  curr = 0
  total_distance = 0
  for dest in instructions:
    total_distance += distance(curr, dest)
    curr = dest
  print(total_distance)


def find_max_hop_distance(
  destinations: set[int], acc: list[int], dist: int = 0
) -> tuple[list[int], int]:
  if not destinations:
    return list(acc), dist

  max_result_distance = dist
  max_result = []

  for dest in set(destinations):
    curr = acc[-1]
    destinations.remove(dest)
    acc.append(dest)
    result, result_distance = find_max_hop_distance(
      destinations, acc, dist + distance(curr, dest)
    )
    if result_distance > max_result_distance:
      max_result_distance = result_distance
      max_result = result
    acc.pop()
    destinations.add(dest)

  return max_result, max_result_distance


def part2(instructions: list[int]):
  destinations = set(instructions)
  new_instructions = []
  if len(destinations) == 1:
    new_instructions = instructions
  else:
    max_hop_order, _ = find_max_hop_distance(destinations, [0])
    ordering = {val: i for i, val in enumerate(max_hop_order[1:])}
    new_instructions = sorted(instructions, key=lambda x: ordering[x])
  part1(new_instructions)


run_solution(lambda: read_input(), {"1": part1, "2": part2})
