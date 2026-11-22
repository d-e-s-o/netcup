// Copyright (C) 2026 Daniel Mueller <deso@posteo.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! A command line utility for keeping a netcup DNS A record up to date.

mod args;
mod netcup;
mod pubip;

use std::env;

use anyhow::Context as _;
use anyhow::Result;

use clap::Parser as _;

use crate::args::Args;


/// The name of the environment variable the netcup API token is read
/// from.
const ENV_API_TOKEN: &str = "NETCUP_API_TOKEN";


/// Point the "A" record of the given domain at the given or discovered
/// address.
fn run(args: Args) -> Result<()> {
  let Args {
    domain,
    ip,
    verbose,
  } = args;

  let token = env::var(ENV_API_TOKEN)
    .ok()
    .filter(|token| !token.is_empty())
    .with_context(|| {
      format!(
        "missing netcup API token; create one in the control panel under \
         \"Master Data > API\" and export it as {ENV_API_TOKEN}"
      )
    })?;
  let addr = match ip {
    Some(addr) => addr,
    None => pubip::retrieve()?,
  };

  if verbose > 0 {
    eprintln!("pointing `{domain}` at address {addr}");
  }
  let message = netcup::update(&domain, &token, addr)?;
  println!("{message}");
  Ok(())
}

fn main() -> Result<()> {
  let args = Args::parse();
  run(args)
}
