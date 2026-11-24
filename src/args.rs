// Copyright (C) 2026 Daniel Mueller <deso@posteo.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The command line interface.

use std::fs;
use std::net::Ipv4Addr;

use anyhow::Context as _;
use anyhow::Result;
use anyhow::ensure;

use clap::Parser;


/// The name of the environment variable the netcup API token may be
/// read from.
const ENV_API_TOKEN: &str = "NETCUP_API_TOKEN";


/// Read a netcup API token from the file at `path`.
// TODO: `path` shouldn't be a `&str`.
fn read_token_file(path: &str) -> Result<String> {
  let contents =
    fs::read_to_string(path).with_context(|| format!("failed to read contents of `{path}`"))?;
  let token = contents.trim();
  ensure!(!token.is_empty(), "file `{path}` is empty");

  Ok(token.to_owned())
}

/// Retrieve the netcup API token from one of its two sources.
///
/// The token file supersedes the environment variable; a variable set
/// to the empty string counts as absent.
pub(crate) fn resolve_token(
  env_token: Option<String>,
  file_token: Option<String>,
) -> Result<String> {
  file_token
    .or(env_token)
    .filter(|token| !token.is_empty())
    .with_context(|| {
      format!(
        "missing netcup API token; create one in the control panel under \
         \"Master Data > API\" and pass it via '--token-file' or as \
         '{ENV_API_TOKEN}'"
      )
    })
}


/// A tiny command line utility for keeping a netcup DNS A record up to
/// date.
#[derive(Debug, Parser)]
#[command(version = env!("VERSION"))]
pub(crate) struct Args {
  /// The IPv4 address to hand to netcup.
  ///
  /// When omitted, the address is discovered by asking a set of public
  /// echo hosts.
  #[arg(short, long)]
  pub(crate) ip: Option<Ipv4Addr>,

  /// The fully qualified domain name to update.
  ///
  /// This is the name whose "A" record gets pointed at the address,
  /// e.g. "home.example.com".
  #[arg(short, long)]
  pub(crate) domain: String,

  /// The file to read the netcup API token from.
  ///
  /// The file contents are used verbatim, less any surrounding
  /// whitespace. This switch supersedes the `NETCUP_API_TOKEN`
  /// environment variable.
  #[arg(long = "token-file", value_name = "PATH", value_parser = read_token_file)]
  pub(crate) file_token: Option<String>,

  /// The netcup API token, if provided as environment variable.
  #[arg(long, env = ENV_API_TOKEN, hide = true)]
  pub(crate) env_token: Option<String>,

  /// Raise the verbosity level.
  #[arg(short, long, action = clap::ArgAction::Count)]
  pub(crate) verbose: u8,
}


#[cfg(test)]
mod tests {
  use super::*;

  use std::env;
  use std::io::Write as _;

  use tempfile::NamedTempFile;

  use test_fork::fork;


  /// Check that the [`resolve_token`] function works as intended.
  #[test]
  fn token_resolution() {
    let token = resolve_token(Some("sekrit".to_string()), None).unwrap();
    assert_eq!(token, "sekrit");

    let token = resolve_token(Some("from-env".to_string()), Some("sekrit".to_string())).unwrap();
    assert_eq!(token, "sekrit");

    let error = resolve_token(Some(String::new()), None).unwrap_err();
    assert!(error.to_string().contains("--token-file"), "{error}");

    let error = resolve_token(None, None).unwrap_err();
    assert!(error.to_string().contains("--token-file"), "{error}");
    assert!(error.to_string().contains(ENV_API_TOKEN), "{error}");
  }

  /// Make sure that token arguments are handled correctly.
  #[fork]
  #[test]
  fn token_args_parsing() {
    // SAFETY: The test runs us in a dedicated child process.
    unsafe { env::remove_var(ENV_API_TOKEN) };

    // Valid token.
    let mut file = NamedTempFile::new().unwrap();
    writeln!(file, "sekrit").unwrap();
    let args = Args::try_parse_from([
      "netcup",
      "-d",
      "x",
      "--token-file",
      file.path().to_str().unwrap(),
    ])
    .unwrap();
    assert_eq!(args.env_token, None);
    assert_eq!(args.file_token.as_deref(), Some("sekrit"));

    // Empty token file.
    let mut blank = NamedTempFile::new().unwrap();
    writeln!(blank, "   ").unwrap();
    let args = Args::try_parse_from([
      "netcup",
      "-d",
      "x",
      "--token-file",
      blank.path().to_str().unwrap(),
    ]);
    assert!(args.is_err());

    // Non-existent token file.
    let args = Args::try_parse_from(["netcup", "-d", "x", "--token-file", "/no/such/file"]);
    assert!(args.is_err());
  }
}
