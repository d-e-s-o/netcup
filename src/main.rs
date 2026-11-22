// Copyright (C) 2026 Daniel Mueller <deso@posteo.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! A command line utility for keeping a netcup DNS A record up to date.


mod pubip;

use anyhow::Result;

fn main() -> Result<()> {
  let addr = pubip::retrieve()?;
  println!("{addr}");
  Ok(())
}
