# fmtna

[![Build status](https://img.shields.io/github/actions/workflow/status/yanns1/fmtna/build_and_test.yml?style=flat-square)](https://github.com/yanns1/fmtna/actions/workflows/build_and_test.yml?query=branch%3Amain)
[![Crates.io version](https://img.shields.io/crates/v/fmtna?style=flat-square&color=orange)](https://crates.io/crates/fmtna)
[![Crates.io downloads](https://img.shields.io/crates/d/fmtna?style=flat-square)](https://crates.io/crates/fmtna)
[![docs.rs docs](https://img.shields.io/badge/docs-latest-blue?style=flat-square)](https://docs.rs/fmtna)
[![License](https://img.shields.io/badge/license-GPL%203.0-blue?style=flat-square)](https://github.com/yanns1/fmtna/blob/main/LICENSE)

A CLI app to format filenames according to a chosen naming convention.

This is for people that want to make their filenames as consistent as possible.

Supported naming conventions are:

- snake_case
- kebab-case
- camelCase
- PascalCase
- lowercase
- UPPERCASE

It should be cross-platform, but has only been tested on Linux (more specifically Linux Mint 21.2) and Windows 11.

## Installation

There are three ways to install fmtna:

1. Download the executable from the [Release page](https://github.com/yanns1/fmtna/releases)
   and put it somewhere reachable from your PATH.
1. Download from crates.io with the command `cargo install fmtna`. You need
   Rust (including the build system cargo) installed on your system.
1. Build from source. You need Rust (including the build system cargo) and Git
   installed on your system. Clone this repository and run the `install.sh`
   script at the root of the project (after having given the script execute
   permission). The script requires GNU bash at `/bin/sh`, but should not be
   difficult to translate to other shells/systems. `install.sh` builds the project
   using cargo then makes a symlink at `~/.local/bin/fmtna` targeting the produced
   executable.

## Usage

Everything is explained in `fmtna --help`.

```text
Format filenames according to a chosen naming convention.

For each file/path (of any kind) given as argument, change the filename
(i.e. the base of the path) according to the selected naming convention.

WARNING! This program is dangerous.
Changing filenames is error prone and may cause undesired consequences
(some files are expected to have the name they have and not something else!).
fmtna's solves these problems by:
    1. Asking you what to do when conflicts happen (the program
       wants to change a path to an already existing path).
    2. Backing up the filename changes and allowing you to revert
       the changes partially or completely.
    3. Giving you ways to exclude some filenames from formatting.
Still, fmtna can't stop you from shooting yourself in the foot.
It can go as far as corrupting your system.

Usage: fmtna [OPTIONS] [FILES]...
       fmtna <COMMAND>

Commands:
  exclude  Exclude filenames matching the given patterns when formatting.
  revert   Revert filename changes.
  help     Print this message or the help of the given subcommand(s)

Arguments:
  [FILES]...
          A list of files (of any kind) for which to format the name.

          If no file is given, nothing will happen and the program will exit gracefully.

Options:
  -n, --naming-convention <NAMING_CONVENTION>
          The naming convention to use.

          The default is "snake_case".
          If one is specified in the config file, it will be used instead.

          Possible values:
          - camelCase:  The camelCase naming convention
          - kebab-case: The kebab-case naming convention
          - snake_case: The snake_case naming convention
          - PascalCase: The PascalCase naming convention
          - lower:      The lowercase naming convention
          - UPPER:      The UPPERCASE naming convention

  -r, --recursive
          Recursively format filenames within directories.

          For arguments that are directories, the default is to treat them like
          any other file, that is format their names.
          By using this flag, every file (directories included) within each of
          the directories will be formatted as well.

      --keep-dots
          Don't treat dots as separators, let them as is.

          A separator is a character indicating a break between words.
          The characters "_", "-", "." and spaces are considered separators
          and may change according to the chosen naming convention, unless
          this flag is used.

      --keep-special-chars
          Keep special characters.

          By special characters we mean characters that are neither alphanumeric
          nor separators ("_", "-", "." and spaces).
          If not set, special characters are removed with the exception of some
          accented letters that are replaced by their non-accented variants.

      --keep-unicode
          Keep Unicode (more precisely, non-ASCII) characters.

          When not set, convert unicode characters to their closest ASCII
          counterparts using <https://crates.io/crates/unidecode>.

  -h, --help
          Print help (see a summary with '-h')

  -V, --version
          Print version
```
