#!/usr/bin/env python3
"""Read-only probe of legacy-shaped paths on FMP's /stable base: 26 GETs.

Key only from env FMP_API_KEY. Prints path, status, byte count and the first
80 bytes, with the key redacted. Redirects are not followed.

    python -I scripts/legacy_probe.py
"""
import os
import sys
import urllib.error
import urllib.parse
import urllib.request

BASE = "https://financialmodelingprep.com/stable"
PROBES = [
    ("/quote", {"symbol": "AAPL"}),  # control: a /stable route
    ("/quote/EURUSD", {}),
    ("/historical-price-full/EURUSD", {}),
    ("/symbol/available-forex-currency-pairs", {}),
    ("/sp500_constituent", {}),
    ("/%5EGSPC_constituent", {}),
    ("/stock-screener", {"limit": "1"}),
    ("/stock_news", {"tickers": "AAPL", "limit": "1"}),
    ("/grade/AAPL", {}),
    ("/price-target", {"symbol": "AAPL"}),
    ("/v3/quotes/nyse", {}),
    ("/v4/financial-statements-list", {}),
    ("/v4/etf-holdings", {}),
    ("/v4/insider-trading-list", {}),
    ("/v4/institutional-holdings-list", {}),
    ("/v4/earnings-estimates", {}),
    ("/v4/bulk-data-info", {}),
    ("/v4/bulk-historical-metadata", {}),
    ("/v4/senate-trading", {}),
    ("/v4/senate-trading-rss", {}),
    ("/v4/insider-trading", {}),
    ("/v4/insider-trading-transaction-type", {}),
    ("/v4/mapper-cik-company", {}),
    ("/v4/senate-disclosure", {}),
    ("/v4/insider-trading-statistics", {}),
    ("/rating/AAPL", {}),
]


class NoRedirect(urllib.request.HTTPRedirectHandler):
    def redirect_request(self, *args, **kwargs):
        return None


def main():
    key = os.environ.get("FMP_API_KEY", "")
    if not key:
        sys.exit("FMP_API_KEY is not set; nothing was requested")
    secrets = {key.encode(), urllib.parse.quote_plus(key).encode()}
    opener = urllib.request.build_opener(NoRedirect)
    for path, params in PROBES:
        url = BASE + path + "?" + urllib.parse.urlencode({**params, "apikey": key})
        shown = path + ("?" + urllib.parse.urlencode(params) if params else "")
        try:
            try:
                response = opener.open(url, timeout=30)
            except urllib.error.HTTPError as error:
                response = error
            with response:
                status, body = response.status, response.read()
        except Exception as error:  # the message may carry the URL: print the type only
            print(f"{shown} error={type(error).__name__}")
            continue
        # redact before cutting, so a key cannot survive as a truncated prefix
        redacted = body
        for secret in secrets:
            redacted = redacted.replace(secret, b"<key>")
        print(f"{shown} status={status} bytes={len(body)} head={redacted[:80]!r}")


if __name__ == "__main__":
    main()
