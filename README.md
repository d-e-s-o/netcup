[![pipeline](https://github.com/d-e-s-o/netcup/actions/workflows/test.yml/badge.svg?branch=main)](https://github.com/d-e-s-o/netcup/actions/workflows/test.yml)
[![crates.io](https://img.shields.io/crates/v/netcup.svg)](https://crates.io/crates/netcup)

netcup
======

- [Changelog](CHANGELOG.md)

**netcup** is a command line utility for keeping a netcup DNS `A` record
up to date. It can discover your public IPv4 address or use a provided
address.


Usage
-----

Create an API token in the netcup control panel under **Master Data >
API**. Provide it with `--token-file` or the `NETCUP_API_TOKEN`
environment variable; the token file takes precedence.

```bash
export NETCUP_API_TOKEN='YOUR_TOKEN'
netcup --domain home.example.com
```

To use a specific IPv4 address and token file:

```bash
netcup --domain home.example.com --ip 192.0.2.10 \
  --token-file ~/.config/netcup/token
```

Use `--verbose` to print the selected address. Run `netcup --help` for
all options.
