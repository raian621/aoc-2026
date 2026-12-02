from collections.abc import Callable
from sys import argv
from typing import Any


def run_solution(
  read_input_fn: Callable[[], Any], parts: dict[str, Callable[[Any], None]]
):
  part = argv[1] if len(argv) == 2 else None
  if part in ("1", "2"):
    parts[part](read_input_fn())
  else:
    data = read_input_fn()
    for part in ("1", "2"):
      print(f"Part {part}:")
      parts[part](data)
