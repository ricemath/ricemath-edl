"""Print the state of the GIL before and after the import of pyrmathedl, as JSON. Run in a fresh process."""
import json
import sys


def state() -> bool:
    """Return True when the GIL is on (a Python without the call always has it)."""
    check = getattr(sys, "_is_gil_enabled", None)
    return True if check is None else bool(check())


def main() -> None:
    """Read the state, import the package, read the state again."""
    before = state()
    import pyrmathedl  # noqa: F401, PLC0415

    print(json.dumps({"before": before, "after": state()}))


if __name__ == "__main__":
    main()
