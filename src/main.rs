// Copyright (C) 2026 Daniel Mueller <deso@posteo.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! A command line utility for keeping a netcup DNS A record up to date.

mod args;
mod netcup;
mod pubip;

use anyhow::Result;

use clap::Parser as _;

use crate::args::Args;


/// Point the "A" record of the given domain at the given or discovered
/// address.
fn run(args: Args) -> Result<()> {
  let Args {
    domain,
    ip,
    env_token,
    file_token,
    verbose,
  } = args;

  let token = args::resolve_token(env_token, file_token)?;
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
