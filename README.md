# fmtna

[![Build status](https://img.shields.io/github/actions/workflow/status/yanns1/fmtna/build_and_test.yml?style=flat-square)](https://github.com/yanns1/fmtna/actions/workflows/build_and_test.yml?query=branch%3Amain)
[![Crates.io version](https://img.shields.io/crates/v/fmtna?style=flat-square&color=orange)](https://crates.io/crates/fmtna)
[![Crates.io downloads](https://img.shields.io/crates/d/fmtna?style=flat-square)](https://crates.io/crates/fmtna)
[![docs.rs docs](https://img.shields.io/badge/docs-latest-blue?style=flat-square)](https://docs.rs/fmtna)
[![License](https://img.shields.io/badge/license-GPL%203.0-blue?style=flat-square)](https://github.com/yanns1/fmtna/blob/main/LICENSE)

*fmtna* formats filenames according to a chosen naming convention, helping you
keep your filenames consistent.

Supported naming conventions are:

- snake_case
- kebab-case
- camelCase
- PascalCase
- lowercase
- UPPERCASE

The program is designed to be cross-platform, but has only been tested on Linux
(specifically Linux Mint 21.2) and Windows 11.

## Installation

There are three ways to install `fmtna`:

1. Download the executable from the [Release page](https://github.com/yanns1/fmtna/releases)
   and put it somewhere reachable from your PATH.
1. Download from `crates.io` with the command `cargo install fmtna`. You need
   Rust (including the build system cargo) installed on your system.
1. Build from source. You need Rust (including the build system cargo) and Git
   installed on your system. Clone this repository and run the `install.sh`
   script at the root of the project (after having given the script execute
   permission). The script requires GNU bash at `/bin/sh`, but should not be
   difficult to translate to other shells/systems. `install.sh` builds the project
   using cargo then copies the executable at `~/.local/bin/fmtna`.

## Usage

Everything is explained in `fmtna --help`.

```text
Format filenames according to a chosen naming convention.

For each path given as argument, change the file name
(i.e. the base of the path) according to the selected naming convention.

WARNING! This program is dangerous.
Changing paths may cause problems, potentially corrupting your system.
fmtna mitigates potential problems by:
- Asking you what to do when there is a conflict: the program
   wants to change a path to an already existing path.
- Backing up the changes to allow you to revert the changes
   partially or completely.
- Giving you ways to specify paths that should not be formatted.

Usage: fmtna [OPTIONS] [PATHS]...
       fmtna <COMMAND>

Commands:
  exclude  Exclude paths matching the given patterns when formatting.
  revert   Revert path changes.
  help     Print this message or the help of the given subcommand(s)

Arguments:
  [PATHS]...
          A list of paths for which to format the name.

          If no path is given, nothing will happen and the program will exit gracefully.

Options:
  -n, --naming-convention <NAMING_CONVENTION>
          The naming convention to use.

          The default is: snake_case.
          If one is specified in the config file, it will be used as the default instead.

          Possible values:
          - camelCase:  The camelCase naming convention
          - kebab-case: The kebab-case naming convention
          - snake_case: The snake_case naming convention
          - PascalCase: The PascalCase naming convention
          - lower:      The lowercase naming convention
          - UPPER:      The UPPERCASE naming convention

  -r, --recursive
          Recursively format paths within directories.

          For arguments that are directories, the default is to treat them like
          any other file, that is format their names.
          By using this flag, every path (directories included) within each of
          the directories will be formatted as well.

      --keep-dots
          Do not treat dots as separators, let them as is.

          A separator is a character separating words.
          The characters "_", "-", "." and spaces are considered separators
          and may change according to the chosen naming convention. Using
          this flag removes the dot from the list of separators, and thus
          keep dots unchanged.

      --keep-special-chars
          Keep special characters.

          By special characters we mean characters that are neither alphanumeric
          nor separators ("_", "-", "." and spaces).
          If not set, special characters are removed, with the exception of some
          accented letters that are replaced by their non-accented variants.

      --keep-unicode
          Keep Unicode (more precisely, non-ASCII) characters.

          When not set, unicode characters are converted to their closest ASCII
          counterparts using <https://crates.io/crates/unidecode>.

  -h, --help
          Print help (see a summary with '-h')

  -V, --version
          Print version
```
