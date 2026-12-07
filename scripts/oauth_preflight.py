"""Inspect public OAuth metadata only; never accepts or prints tokens."""
import argparse
import json
import ssl
import sys
import urllib.error
import urllib.parse
import urllib.request

MAX_BYTES = 64 * 1024

class NoRedirect(urllib.request.HTTPRedirectHandler):
    def redirect_request(self, req, fp, code, msg, headers, newurl):
        return None

def https(value):
    parsed = urllib.parse.urlsplit(value)
    if (parsed.scheme != "https" or not parsed.hostname or parsed.username
            or parsed.password or parsed.query or parsed.fragment):
        raise ValueError("expected HTTPS URL without userinfo, query or fragment")
    return parsed

def fetch(url):
    https(url)
    opener = urllib.request.build_opener(
        urllib.request.ProxyHandler({}), NoRedirect(),
        urllib.request.HTTPSHandler(context=ssl.create_default_context()))
    with opener.open(url, timeout=5) as response:
        data = response.read(MAX_BYTES + 1)
    if len(data) > MAX_BYTES:
        raise ValueError("metadata too large")
    result = json.loads(data)
    if not isinstance(result, dict):
        raise ValueError("invalid metadata")
    return result

def validate(doc, issuer, introspection):
    if doc.get("issuer") != issuer:
        raise ValueError("issuer mismatch")
    if doc.get("introspection_endpoint") != introspection:
        raise ValueError("introspection endpoint mismatch")
    origin = https(issuer).netloc
    for name in ("authorization_endpoint", "token_endpoint", "introspection_endpoint"):
        if https(doc.get(name, "")).netloc != origin:
            raise ValueError("endpoint origin mismatch")
    if "S256" not in doc.get("code_challenge_methods_supported", []):
        raise ValueError("PKCE S256 not advertised")
    if "authorization_code" not in doc.get("grant_types_supported", []):
        raise ValueError("authorization_code not advertised")
    if "zalo.read" not in doc.get("scopes_supported", []):
        raise ValueError("required read scope not advertised")
    return True

def self_test():
    issuer = "https://sso.example.invalid/application/o/pilot/"
    endpoint = "https://sso.example.invalid/application/o/introspect/"
    doc = dict(issuer=issuer, introspection_endpoint=endpoint,
               authorization_endpoint="https://sso.example.invalid/authorize",
               token_endpoint="https://sso.example.invalid/token",
               code_challenge_methods_supported=["S256"],
               grant_types_supported=["authorization_code"],
               scopes_supported=["zalo.read"])
    assert validate(doc, issuer, endpoint)
    for field, value in (("issuer", "https://other.invalid/"),
                         ("token_endpoint", "https://other.invalid/token"),
                         ("code_challenge_methods_supported", ["plain"]),
                         ("scopes_supported", ["openid"])):
        bad = dict(doc)
        bad[field] = value
        try:
            validate(bad, issuer, endpoint)
        except ValueError:
            continue
        raise AssertionError("invalid metadata accepted")
    print("OAuth metadata validation fixture: PASS")

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--self-test", action="store_true")
    parser.add_argument("--issuer")
    parser.add_argument("--discovery")
    parser.add_argument("--introspection")
    args = parser.parse_args()
    if args.self_test:
        self_test()
        return
    if not all((args.issuer, args.discovery, args.introspection)):
        parser.error("issuer, discovery and introspection required")
    try:
        origin = https(args.issuer).netloc
        if https(args.discovery).netloc != origin or https(args.introspection).netloc != origin:
            raise ValueError("discovery/introspection origin mismatch")
        validate(fetch(args.discovery), args.issuer, args.introspection)
    except (ValueError, TypeError, OSError, urllib.error.URLError):
        print("BLOCKED: OAuth discovery or metadata validation failed", file=sys.stderr)
        sys.exit(1)
    print("OAuth public metadata: PASS; token claims and live login NOT verified")

if __name__ == "__main__":
    main()
