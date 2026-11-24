// Copyright (C) 2026 Daniel Mueller <deso@posteo.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The command line interface.

use std::net::Ipv4Addr;

use anyhow::Context as _;
use anyhow::Result;

use clap::Parser;


/// The name of the environment variable the netcup API token is read
/// from.
const ENV_API_TOKEN: &str = "NETCUP_API_TOKEN";


/// Retrieve the netcup API token.
pub(crate) fn resolve_token(env_token: Option<String>) -> Result<String> {
  env_token
    .filter(|token| !token.is_empty())
    .with_context(|| {
      format!(
        "missing netcup API token; create one in the control panel under \
         \"Master Data > API\" and export it as {ENV_API_TOKEN}"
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

  /// The netcup API token, if provided as environment variable.
  #[arg(long, env = ENV_API_TOKEN, hide = true)]
  pub(crate) env_token: Option<String>,

  /// Raise the verbosity level.
  #[arg(short, long, action = clap::ArgAction::Count)]
  pub(crate) verbose: u8,
}
