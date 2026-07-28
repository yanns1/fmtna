//! Everything related to the app's CLI.

use crate::default::DefaultArgs;
use crate::exclude::ExcludeCli;
use crate::revert::RevertCli;
use clap::{Parser, Subcommand};
use std::fmt::Debug;

// See https://github.com/clap-rs/clap/issues/975#issuecomment-1426424232
// for the issue of having a default subcommand.

#[derive(Parser, Debug)]
#[command(version)]
#[command(propagate_version = true)]
#[command(args_conflicts_with_subcommands = true)]
#[clap(verbatim_doc_comment)]
/// Format filenames according to a chosen naming convention.
///
/// For each path given as argument, change the file name
/// (i.e. the base of the path) according to the selected naming convention.
///
/// WARNING! This program is dangerous.
/// Changing paths may cause problems, potentially corrupting your system.
/// fmtna mitigates potential problems by:
/// - Asking you what to do when there is a conflict: the program
///    wants to change a path to an already existing path.
/// - Backing up the changes to allow you to revert the changes
///    partially or completely.
/// - Giving you ways to specify paths that should not be formatted.
pub struct Cli {
    #[command(subcommand)]
    /// The subcommand.
    pub command: Option<Command>,

    #[clap(flatten)]
    /// Arguments of the default command (fmtna), i.e. when no subcommand is used.
    pub args: DefaultArgs,
}

#[derive(Subcommand, Clone, Debug, PartialEq, Eq)]
#[clap(verbatim_doc_comment)]
/// Subcommands.
pub enum Command {
    #[allow(missing_docs)]
    Exclude(ExcludeCli),
    #[allow(missing_docs)]
    Revert(RevertCli),
}
