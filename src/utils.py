from collections.abc import Callable
from sys import argv


def run_solution[T](
  read_input_fn: Callable[[], T], parts: dict[str, Callable[[T], None]]
):
  part = argv[1] if len(argv) == 2 else None
  if part in ("1", "2"):
    parts[part](read_input_fn())
  else:
    data = read_input_fn()
    for part in ("1", "2"):
      print(f"Part {part}:")
      parts[part](data)
