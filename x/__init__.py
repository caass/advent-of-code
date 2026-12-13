"""CLI tool for managing Advent of Code solutions."""

import click
from dotenv import load_dotenv

from . import bench, completion, inputs, profile, run, test
from .paths import ROOT_DIR
from .types import Context


@click.group()
def cli() -> None:
    """Utility CLI for interacting with Advent of Code solutions."""


# Register all commands
bench.register(cli)
completion.register(cli)
inputs.register(cli)
profile.register(cli)
run.register(cli)
test.register(cli)


def main(args: list[str]) -> None:
    """Entry point for the CLI."""
    # Secrets (AOC_INPUTS_*) live in the gitignored .env at the repo root.
    # Variables already set in the environment take precedence over the file.
    load_dotenv(ROOT_DIR / ".env")

    extra_args: list[str] = []

    if "--" in args:
        extra_args = args[args.index("--") + 1 :]
        args = args[: args.index("--")]

    cli(args[1:], obj=Context(extra_args=extra_args))
