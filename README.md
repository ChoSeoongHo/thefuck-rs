# thefuck-rs

A Rust port of [The Fuck](https://github.com/nvbn/thefuck), the app that corrects
your previous console command. It follows the original at commit
[`c7e7e1d`](https://github.com/nvbn/thefuck/commit/c7e7e1d884d3bb241ea6448f72a989434c2a35ec)
(version 3.32) and aims for the same observable behaviour: command-line interface,
messages, shell aliases, settings, the 169 bundled rules and their priorities, and
the instant mode / shell logger.

## Build and install

Requires a Rust toolchain (edition 2024).

```sh
cargo install --path .
```

This installs three binaries:

| Binary             | Original entry point          | Purpose                                     |
|--------------------|-------------------------------|---------------------------------------------|
| `thefuck`          | `thefuck`                     | main program                                |
| `fuck`             | `fuck` (POSIX)                | first-use helper that configures the alias  |
| `thefuck_firstuse` | `thefuck_firstuse` (Windows)  | same helper, as used by `scripts/fuck.*`    |

On Windows, `scripts/fuck.bat` and `scripts/fuck.ps1` (unchanged from the original)
can be placed next to the binaries, as the Python package does.

## Usage

Identical to the original: add the alias to your shell configuration, e.g.

```sh
eval "$(thefuck --alias)"            # bash, zsh
thefuck --alias | source             # fish
iex "$(thefuck --alias)"             # PowerShell
```

then type `fuck` after a failing command. `thefuck --help` lists all options;
`~/.config/thefuck/settings.py` and the `THEFUCK_*` environment variables are read
as documented in the original README.

## Differences from the Python version

- `thefuck --version` prints `The Fuck 3.32 using Rust <rustc version> and <shell>`.
- `settings.py` is not executed by a Python interpreter. It is evaluated as a
  subset of Python:
  - assignments (`=`, `+=`) of literals (`str`, numbers, `bool`, `None`, lists,
    tuples, dicts);
  - names assigned earlier;
  - `thefuck.const` imports such as `from thefuck.const import DEFAULT_RULES`.

  Any other statement makes loading fail with the same "Can't load settings from
  file" warning the original prints for a broken file.
- User rules (`~/.config/thefuck/rules/*.py`) and `thefuck_contrib_*` packages are
  Python code and cannot be loaded; the rules directory is still created.
- The cache file is `thefuck-rs.json` in the cache directory (the original uses a
  Python `shelve` database), so the two implementations never share a cache.
- Where the original orders equally prioritised corrections by Python's
  randomised set iteration, the Rust port uses a deterministic order.

Intentionally preserved quirks of the original include, among others, inverted
`Ctrl+N`/`Ctrl+P` handling in the selector, the timeout of commands whose output
does not fit in a pipe buffer, and the shell logger restoring the terminal only on
`OSError`.

## Development

`dev/Dockerfile` builds a Linux image with the Rust toolchain, the Windows GNU
cross target, bash/zsh/fish/tcsh and the original Python implementation:

```sh
docker build -t thefuck-rs-dev dev
docker run --rm -v "$PWD:/work" thefuck-rs-dev cargo test
docker run --rm -v "$PWD:/work" thefuck-rs-dev cargo build --target x86_64-pc-windows-gnu
```

The unit tests port the original test suite. In addition, `dev/differential/run.sh`
evaluates every rule of both implementations on a corpus built from every command
the original test suite constructs (plus variants without output, with empty output
and with a `sudo` prefix) and fails on any difference:

```sh
docker run --rm -v "$PWD:/work" thefuck-rs-dev sh dev/differential/run.sh
docker run --rm -v "$PWD:/work" -e SETUP=git thefuck-rs-dev sh dev/differential/run.sh
```

`dev/functional/run.sh` runs the original `tests/functional` suite (bash, zsh, fish
and tcsh, with and without instant mode) against the Rust binaries; `IMPL=python`
runs it against the original for comparison:

```sh
docker run --rm -v "$PWD:/work" thefuck-rs-dev sh dev/functional/run.sh
docker run --rm -v "$PWD:/work" -e IMPL=python thefuck-rs-dev sh dev/functional/run.sh
```

Windows-specific behaviour is checked by running the cross-compiled test binary
(`cargo test --target x86_64-pc-windows-gnu --no-run`) and the
`examples/differential.rs` harness natively on Windows; the harness reads the same
corpus as `dev/differential/rules_py.py`.

## License

MIT, like the original project.
