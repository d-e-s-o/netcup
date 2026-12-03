// Copyright (C) 2026 Daniel Mueller <deso@posteo.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Client for netcup's `DynDNS` API.

use std::net::Ipv4Addr;
use std::time::Duration;

use anyhow::Context as _;
use anyhow::Result;
use anyhow::anyhow;
use anyhow::ensure;

use serde::Deserialize;


/// The `DynDNS` end points, as documented at
/// <https://www.netcup.com/en/helpcenter/documentation/domain/dyn-dns>.
///
/// Netcup serves the very same handler behind each of these hosts, and
/// we iterate them for redundancy.
const API_URLS: &[&str] = &[
  "https://customercontrolpanel.de/wsDynDns.php",
  "https://www.customercontrolpanel.de/wsDynDns.php",
  "https://ccp.netcup.net/wsDynDns.php",
];


/// The small JSON envelope netcup wraps every answer into.
#[derive(Debug, Deserialize)]
struct Envelope {
  /// Whether the request succeeded; either "success" or "error".
  status: String,
  /// A human readable account of what happened.
  message: String,
}


/// Turn an HTTP status code and response body into the outcome message
/// netcup reported.
///
/// We consider a reply successful only when the HTTP status and the
/// envelope's 'status' field agree, because the documentation leaves
/// open which of the two is authoritative.
fn interpret(code: u16, body: &str) -> Result<String> {
  let envelope = serde_json::from_str::<Envelope>(body)
    .with_context(|| format!("failed to parse netcup API response `{body}`"))?;
  ensure!(
    (200..=299).contains(&code) && envelope.status == "success",
    "netcup API reported an error (HTTP {code}): {}",
    envelope.message
  );
  Ok(envelope.message)
}

/// Send a single update request to `url` and return netcup's reply as
/// an HTTP status code and body.
fn request(url: &str, fqdn: &str, token: &str, addr: Ipv4Addr) -> Result<(u16, String)> {
  // On top of the "global" timeout we also set one for the resolve and
  // connect phases. This is mostly intended as a means of narrowing
  // down possible issues.
  const GLOBAL_TIMEOUT: Duration = Duration::from_secs(60);
  const RESOLVE_TIMEOUT: Duration = Duration::from_secs(10);
  const CONNECT_TIMEOUT: Duration = Duration::from_secs(15);

  let mut resp = ureq::get(url)
    .config()
    .timeout_global(Some(GLOBAL_TIMEOUT))
    .timeout_resolve(Some(RESOLVE_TIMEOUT))
    .timeout_connect(Some(CONNECT_TIMEOUT))
    .http_status_as_error(false)
    .build()
    .query("action", "update")
    .query("token", token)
    .query("fqdn", fqdn)
    .query("ipv4Address", addr.to_string())
    .call()
    .with_context(|| format!("failed to send update request for `{fqdn}`"))?;
  let code = resp.status().as_u16();
  let body = resp
    .body_mut()
    .read_to_string()
    .context("failed to read response body")?;

  Ok((code, body))
}

/// Update the "A" record of `fqdn` to point at `addr`.
///
/// Returns the message netcup reported upon success, e.g. whether a
/// record was actually saved or the update was a no-op. We try each
/// API host in turn, warning about every one that fails to answer.
pub(crate) fn update(fqdn: &str, token: &str, addr: Ipv4Addr) -> Result<String> {
  let mut last_err = None;

  for url in API_URLS {
    match request(url, fqdn, token, addr) {
      // Any answer is final, refusal included; another mirror would
      // only echo the same "Invalid token." back at us.
      Ok((code, body)) => return interpret(code, &body),
      Err(e) => {
        eprintln!("warning: `{url}` did not answer: {e:#}");
        last_err = Some(e);
      },
    }
  }

  Err(last_err.unwrap_or_else(|| anyhow!("no netcup API host answered for `{fqdn}`")))
}


#[cfg(test)]
mod tests {
  use super::*;


  /// Check that a successful reply yields its message.
  #[test]
  fn success_yields_message() {
    let body = r#"{"status":"success","message":"Record(s) have been saved."}"#;
    let message = interpret(200, body).unwrap();
    assert_eq!(message, "Record(s) have been saved.");
  }

  /// Ensure that a refusal is reported with both the HTTP status and
  /// netcup's own account of it.
  #[test]
  fn error_yields_status_and_message() {
    let body = r#"{"status":"error","message":"Invalid token."}"#;
    let error = interpret(401, body).unwrap_err();
    assert!(error.to_string().contains("401"), "{error}");
    assert!(error.to_string().contains("Invalid token."), "{error}");
  }

  /// Verify that a body which is not our envelope is reported as such.
  #[test]
  fn unparseable_body_errors() {
    assert!(interpret(500, "<html>oops</html>").is_err());
  }

  /// Make sure that a live request with an invalid token is refused.
  #[test]
  #[ignore = "requires internet access"]
  fn invalid_token_is_refused() {
    let addr = Ipv4Addr::new(203, 0, 113, 7);
    let result = update("example.com", "definitely-not-a-valid-token", addr);
    assert!(result.is_err());
  }
}
