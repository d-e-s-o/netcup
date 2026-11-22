// Copyright (C) 2026 Daniel Mueller <deso@posteo.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The command line interface.

use std::net::Ipv4Addr;

use clap::Parser;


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

  /// Raise the verbosity level.
  #[arg(short, long, action = clap::ArgAction::Count)]
  pub(crate) verbose: u8,
}
