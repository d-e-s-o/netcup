// Copyright (C) 2026 Daniel Mueller <deso@posteo.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Retrieval of the machine's public facing IPv4 address.

use std::net::Ipv4Addr;
use std::time::Duration;

use anyhow::Context as _;
use anyhow::Result;
use anyhow::bail;


/// The hosts we ask, in order, for our public facing IPv4 address.
///
/// We picked all of them so that each one reports purely IPv4 and hands
/// back nothing but the bare address in plain text.
const DISCOVERY_HOSTS: &[&str] = &[
  "https://api.ipify.org",
  "https://ipv4.icanhazip.com",
  "https://checkip.amazonaws.com",
  "https://v4.ident.me",
];


/// Parse an IPv4 address out of a discovery host's response body.
fn parse_ipv4(body: &str) -> Option<Ipv4Addr> {
  body.trim().parse().ok()
}

/// Retrieve the IPv4 address reported back by a single discovery host.
///
/// # Errors
///
/// Errors if the host could not be reached, did not respond successfully,
/// or reported something that is not an IPv4 address.
fn fetch(host: &str) -> Result<Ipv4Addr> {
  const TIMEOUT: Duration = Duration::from_secs(5);

  let mut resp = ureq::get(host)
    .config()
    .timeout_global(Some(TIMEOUT))
    .build()
    .call()?;
  let body = resp.body_mut().read_to_string()?;
  let addr =
    parse_ipv4(&body).with_context(|| format!("failed to parse address reported by `{host}`"))?;
  Ok(addr)
}

/// Iterate over `hosts`, asking each one for the public IPv4 address,
/// and return the first answer we get.
///
/// We keep going across failures, warning about each one along the way,
/// because the whole point of consulting multiple hosts is to not depend
/// on any single one of them.
fn retrieve_from<F>(hosts: &[&str], fetch: F) -> Result<Ipv4Addr>
where
  F: Fn(&str) -> Result<Ipv4Addr>,
{
  for host in hosts {
    match fetch(host) {
      Ok(addr) => return Ok(addr),
      Err(e) => eprintln!("warning: failed to retrieve address from {host}: {e:#}"),
    }
  }

  bail!("all {} discovery hosts failed", hosts.len())
}

/// Retrieve the machine's public facing IPv4 address.
///
/// # Errors
///
/// Errors if none of the configured discovery hosts could be reached or
/// reported a valid IPv4 address.
pub(crate) fn retrieve() -> Result<Ipv4Addr> {
  retrieve_from(DISCOVERY_HOSTS, fetch)
}


#[cfg(test)]
mod tests {
  use super::*;


  /// Test that a bare address, as reported by our discovery hosts,
  /// parses.
  #[test]
  fn parses_bare_address() {
    let addr = parse_ipv4("203.0.113.10\n").unwrap();
    assert_eq!(addr, Ipv4Addr::new(203, 0, 113, 10));
  }

  /// Check that bodies which do not contain an IPv4 address are turned
  /// into `None` instead of an error.
  #[test]
  fn rejects_bodies_without_ipv4() {
    assert_eq!(parse_ipv4("2001:db8::1"), None);
    assert_eq!(parse_ipv4("some html body"), None);
    assert_eq!(parse_ipv4(""), None);
  }

  /// Make sure that a host failing to answer falls back to the next one
  /// in line.
  #[test]
  fn falls_back_to_next_host() {
    let hosts = &["host1", "host2"];
    let addr = retrieve_from(hosts, |host| {
      if host == "host1" {
        bail!("unreachable")
      } else {
        Ok(Ipv4Addr::new(198, 51, 100, 2))
      }
    })
    .unwrap();

    assert_eq!(addr, Ipv4Addr::new(198, 51, 100, 2));
  }

  /// Verify that we error out once every host had its chance and failed.
  #[test]
  fn errors_when_all_hosts_fail() {
    let result = retrieve_from(&["host1", "host2"], |_host| bail!("unreachable"));
    assert!(result.is_err());
  }

  /// Check that retrieval works against the live discovery hosts.
  #[test]
  fn live_retrieval() {
    let _addr = retrieve().unwrap();
  }
}
