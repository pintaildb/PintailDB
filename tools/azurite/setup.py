#!/usr/bin/env python3
"""Fills an Azurite blob service with the azure extension's test data, as its
scripts/upload_test_files_to_azurite.sh does with the Azure CLI, but with the standard library only (Shared Key).

Usage: setup.py <data directory> [blob endpoint]
The endpoint defaults to http://127.0.0.1:28000/devstoreaccount1 (Azurite's well-known account and key).
Containers: testing-private, testing-public (public read of blobs) and writes; every file of the data directory is
uploaded to both testing-* containers under its path relative to it.
"""

import base64
import hashlib
import hmac
import os
import sys
import urllib.error
import urllib.parse
import urllib.request
from email.utils import formatdate

ACCOUNT = "devstoreaccount1"
KEY = "Eby8vdM02xNOcqFlqUwJPLlmEtlCDXJ1OUzFT50uSRZ6IFsuFq2UVErCz4I6tq/K1SZFPTOtr/KBHBeksoGMGw=="
VERSION = "2020-10-02"


def sign(method, url, headers, length):
    parsed = urllib.parse.urlsplit(url)
    canonical_headers = "".join(
        f"{name}:{value}\n" for name, value in sorted((k.lower(), v) for k, v in headers.items() if k.lower().startswith("x-ms-"))
    )
    resource = f"/{ACCOUNT}{parsed.path}"
    query = urllib.parse.parse_qs(parsed.query, keep_blank_values=True)
    for name in sorted(query):
        resource += f"\n{name.lower()}:{','.join(sorted(query[name]))}"
    get = lambda name: headers.get(name, "")
    to_sign = "\n".join(
        [
            method,
            get("Content-Encoding"),
            get("Content-Language"),
            str(length) if length else "",
            get("Content-MD5"),
            get("Content-Type"),
            "",
            get("If-Modified-Since"),
            get("If-Match"),
            get("If-None-Match"),
            get("If-Unmodified-Since"),
            get("Range"),
        ]
    ) + "\n" + canonical_headers + resource
    digest = hmac.new(base64.b64decode(KEY), to_sign.encode(), hashlib.sha256).digest()
    return f"SharedKey {ACCOUNT}:{base64.b64encode(digest).decode()}"


def send(method, url, body=b"", extra=None):
    headers = {"x-ms-date": formatdate(usegmt=True), "x-ms-version": VERSION}
    headers.update(extra or {})
    # urllib would add a form Content-Type to a PUT; one that is signed
    headers["Content-Type"] = "application/octet-stream"
    headers["Authorization"] = sign(method, url, headers, len(body))
    request = urllib.request.Request(url, data=body if method in ("PUT", "POST") else None, method=method, headers=headers)
    try:
        with urllib.request.urlopen(request) as response:
            return response.status
    except urllib.error.HTTPError as error:
        return error.code


def main():
    data = sys.argv[1]
    endpoint = sys.argv[2] if len(sys.argv) > 2 else f"http://127.0.0.1:28000/{ACCOUNT}"
    for container, public in [("testing-private", False), ("testing-public", True), ("writes", False)]:
        extra = {"x-ms-blob-public-access": "blob"} if public else {}
        status = send("PUT", f"{endpoint}/{container}?restype=container", extra=extra)
        if status not in (201, 409):
            sys.exit(f"creating {container}: HTTP {status}")
    for root, _, files in os.walk(data):
        for name in files:
            path = os.path.join(root, name)
            blob = os.path.relpath(path, data).replace(os.sep, "/")
            with open(path, "rb") as file:
                body = file.read()
            for container in ("testing-private", "testing-public"):
                url = f"{endpoint}/{container}/{urllib.parse.quote(blob)}"
                status = send("PUT", url, body, {"x-ms-blob-type": "BlockBlob"})
                if status != 201:
                    sys.exit(f"uploading {blob} to {container}: HTTP {status}")
    print("ok")


if __name__ == "__main__":
    main()
