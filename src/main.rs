// Copyright (C) 2026 Daniel Mueller <deso@posteo.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! A command line utility for keeping a netcup DNS A record up to date.

mod args;
mod pubip;

use anyhow::Result;

use clap::Parser as _;

use crate::args::Args;


/// Determine the address to report to netcup and print it.
fn run(args: Args) -> Result<()> {
  let Args { ip, verbose } = args;

  let addr = match ip {
    Some(addr) => addr,
    None => pubip::retrieve()?,
  };

  if verbose > 0 {
    eprintln!("using address {addr}");
  }
  println!("{addr}");
  Ok(())
}

fn main() -> Result<()> {
  let args = Args::parse();
  run(args)
}
