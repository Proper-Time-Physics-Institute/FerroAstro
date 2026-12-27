# SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute
# SPDX-License-Identifier: Apache-2.0
"""Fetch pinned external data products into the FerroAstro data cache (REF-001, LIC-003, DEP-017).

The products, their URLs and their pinned SHA-256 digests are listed in
``tests/data/MANIFEST.toml`` (human-owned). Files are written to ``$FA_DATA_DIR``, else
``$CARGO_TARGET_DIR/fa-data``, else ``<repo>/target/fa-data`` -- the same lookup as the Rust crate
``ferroastro-testdata``, which locates and re-verifies them. Each download writes a
``<file>.provenance.toml`` sidecar (URL, UTC retrieval date, SHA-256, size, ``Last-Modified``) in
the format the Rust crate reads. Nothing is ever committed to git.

A cached copy whose SHA-256 matches its pin is reused; a mismatching cached copy is downloaded
again; a download that does not match its pin is discarded and the script exits with status 1.

Usage::

    uv run python fetch_jpl.py                 # the PR-fast set: header.440, de440.bsp, testpo.440
    uv run python fetch_jpl.py de440-ascp01950 # named products
    uv run python fetch_jpl.py --all           # every non-snapshot product (about 1.2 GB)
    uv run python fetch_jpl.py iers-eop-20-c04 # a dated snapshot: by name only (see below)
    uv run python fetch_jpl.py --verify-only   # no network: check the cache against the pins
    uv run python fetch_jpl.py --list

``SNAPSHOT_PRODUCTS`` are pins of a dated snapshot of a live file that the publisher rewrites
(ADR-0018 section 3: the IERS C04 file; OREKIT-PORT-PLAN.md O0: the USNO tai-utc.dat and EOP
finals files; ADR-0022 B1: the MPC API answers and the JPL debiasing table, whose directory
JPL may update). Once the publisher has rewritten it, a fresh
download cannot match the pin, so ``--all`` leaves these out and a run on an empty cache stays
green; they are fetched or verified only when named.

A product may carry a ``request_body`` (a JSON text): the MPC APIs answer a GET request only when
it carries a JSON body (ADR-0022, NEA-002), so the body is sent with ``Content-Type:
application/json``. Products without it are plain GET downloads.
"""

from __future__ import annotations

import argparse
import hashlib
import http.client
import os
import sys
import time
import tomllib
import urllib.error
import urllib.request
from collections.abc import Callable, Sequence
from dataclasses import dataclass
from datetime import UTC, datetime
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
MANIFEST = ROOT / "tests" / "data" / "MANIFEST.toml"
DATA_DIR_ENV = "FA_DATA_DIR"
# The PR-fast cache of CI-005: products the non-ignored ephemeris tests read.
DEFAULT_PRODUCTS = ("de440-header", "de440-bsp", "de440-testpo")
# The 26 NEAs of the approved B2 list (NEA-OBJECT-SELECTION-PROPOSAL.md, founder 2026-12-24),
# longest arc first; their MPC observations are the ``mpc-obs-<designation>`` snapshots.
NEA_DESIGNATIONS = (
    "1566",
    "162004",
    "85953",
    "3200",
    "85989",
    "152742",
    "137924",
    "137052",
    "333889",
    "66391",
    "437844",
    "369986",
    "491007",
    "455176",
    "217837",
    "302169",
    "141495",
    "276033",
    "139359",
    "153201",
    "247517",
    "747011",
    "452639",
    "388188",
    "468540",
    "364136",
)
# Pins of a dated snapshot of a live upstream file (ADR-0018 section 3): never in ``--all``.
SNAPSHOT_PRODUCTS = (
    "iers-eop-20-c04",
    "usno-tai-utc",
    "usno-finals-all",
    "usno-finals2000a-all",
    "mpc-obscodes",
    "jpl-debias-2018",
    *(f"mpc-obs-{d}" for d in NEA_DESIGNATIONS),
)
# Hosts a download may be redirected to: the manifest's publishers (as the manifest allowlist test
# in tools/tests/test_fetch_jpl.py). A redirect anywhere else is refused before it is followed.
REDIRECT_ALLOWED = (
    "https://ssd.jpl.nasa.gov/",
    "https://naif.jpl.nasa.gov/pub/naif/generic_kernels/",
    "https://hpiers.obspm.fr/iers/eop/eopc04/",
    "https://maia.usno.navy.mil/ser7/",
    "https://data.minorplanetcenter.net/api/",
)
RETRIES = 3
TIMEOUT_S = 300
CHUNK = 1 << 20


@dataclass(frozen=True)
class Product:
    """One ``[[product]]`` entry of the manifest."""

    name: str
    url: str
    file: str
    sha256: str
    request_body: str | None = None


@dataclass(frozen=True)
class Download:
    """The bytes of one HTTP answer and its ``Last-Modified`` header."""

    path: Path
    last_modified: str | None


# ``(url, dest)``, or ``(url, dest, request_body)`` for a product with a request body.
Downloader = Callable[..., Download]


class FetchError(Exception):
    """A product could not be fetched or does not match its pin."""


def load_manifest(path: Path = MANIFEST) -> dict[str, Product]:
    """Parse the manifest into products keyed by name."""
    data = tomllib.loads(path.read_text(encoding="utf-8"))
    if data.get("schema_version") != 1:
        msg = f"{path}: unsupported schema_version {data.get('schema_version')!r}"
        raise FetchError(msg)
    products: dict[str, Product] = {}
    for raw in data.get("product", []):
        p = Product(raw["name"], raw["url"], raw["file"], raw["sha256"], raw.get("request_body"))
        if not p.url.startswith("https://"):
            msg = f"{p.name}: only https URLs are fetched, got {p.url!r}"
            raise FetchError(msg)
        if len(p.sha256) != 64 or any(c not in "0123456789abcdef" for c in p.sha256):
            msg = f"{p.name}: sha256 must be 64 lowercase hex digits"
            raise FetchError(msg)
        if p.name in products:
            msg = f"duplicate product {p.name!r}"
            raise FetchError(msg)
        products[p.name] = p
    return products


def data_dir() -> Path:
    """Return the cache directory (same lookup order as ``ferroastro_testdata::data_dir``)."""
    if env := os.environ.get(DATA_DIR_ENV):
        return Path(env)
    if target := os.environ.get("CARGO_TARGET_DIR"):
        return Path(target) / "fa-data"
    return ROOT / "target" / "fa-data"


def sha256_file(path: Path) -> str:
    """Lowercase hex SHA-256 of a file, read in chunks."""
    h = hashlib.sha256()
    with path.open("rb") as f:
        while chunk := f.read(CHUNK):
            h.update(chunk)
    return h.hexdigest()


class _AllowlistRedirects(urllib.request.HTTPRedirectHandler):
    """Follow a redirect only to a host on ``REDIRECT_ALLOWED``."""

    def redirect_request(  # noqa: PLR0913, PLR0917
        self,
        req: urllib.request.Request,
        fp: object,
        code: int,
        msg: str,
        headers: object,
        newurl: str,
    ) -> urllib.request.Request | None:
        if not newurl.startswith(REDIRECT_ALLOWED):
            text = f"refused redirect from {req.full_url} to {newurl}: host not on the allowlist"
            raise FetchError(text)
        return super().redirect_request(req, fp, code, msg, headers, newurl)  # type: ignore[arg-type]


_OPENER = urllib.request.build_opener(_AllowlistRedirects)


def http_download(url: str, dest: Path, body: str | None = None) -> Download:
    """Download ``url`` to ``dest`` with retries on network errors (never on a checksum).

    With ``body``, the request is a GET carrying that JSON text (the MPC API form).
    """
    last: Exception | None = None
    for attempt in range(1, RETRIES + 2):
        try:
            req = urllib.request.Request(url, method="GET")  # noqa: S310
            if body is not None:
                req.data = body.encode("utf-8")
                req.add_header("Content-Type", "application/json")
            # The scheme is restricted to https in load_manifest.
            with _OPENER.open(req, timeout=TIMEOUT_S) as r, dest.open("wb") as f:
                got = 0
                while chunk := r.read(CHUNK):
                    f.write(chunk)
                    got += len(chunk)
                want = r.headers.get("Content-Length")
                if want is not None and want.isdigit() and got < int(want):
                    # A body cut short (the server closed early): retried like a network error.
                    raise http.client.IncompleteRead(b"", int(want) - got)
                return Download(dest, r.headers.get("Last-Modified"))
        except (
            urllib.error.URLError,
            TimeoutError,
            ConnectionError,
            http.client.IncompleteRead,
        ) as e:
            last = e
            print(f"  attempt {attempt} failed: {e}", file=sys.stderr)
            time.sleep(min(2.0**attempt, 30.0))
    msg = f"download of {url} failed after {RETRIES + 1} attempts: {last}"
    raise FetchError(msg)


def sidecar_text(p: Product, sha: str, size: int, last_modified: str | None, day: str) -> str:
    """Render the provenance sidecar in the ``key = "value"`` form ``ferroastro-testdata`` reads."""
    lines = [
        f"url = {_toml_str(p.url)}",
        f"retrieved = {_toml_str(day)}",
        f"sha256 = {_toml_str(sha)}",
        f"bytes = {size}",
    ]
    if last_modified is not None:
        lines.append(f"last_modified = {_toml_str(last_modified)}")
    return "\n".join(lines) + "\n"


def _toml_str(s: str) -> str:
    return '"' + s.replace("\\", "\\\\").replace('"', '\\"') + '"'


def fetch(p: Product, directory: Path, download: Downloader = http_download) -> str:
    """Make ``directory/p.file`` match its pin; return ``"hit"`` or ``"downloaded"``."""
    directory.mkdir(parents=True, exist_ok=True)
    path = directory / p.file
    if path.is_file() and sha256_file(path) == p.sha256:
        return "hit"
    part = directory / f"{p.file}.{os.getpid()}.part"
    try:
        got = (
            download(p.url, part)
            if p.request_body is None
            else download(p.url, part, p.request_body)
        )
        sha = sha256_file(part)
        if sha != p.sha256:
            msg = (
                f"FA-E0201: {p.url} has SHA-256 {sha}, but tests/data/MANIFEST.toml pins "
                f"{p.sha256}; the upstream product changed: review it and re-pin deliberately"
            )
            raise FetchError(msg)
        size = part.stat().st_size
        part.replace(path)
    finally:
        part.unlink(missing_ok=True)
    day = datetime.now(UTC).strftime("%Y-%m-%d")
    side = directory / f"{p.file}.provenance.toml"
    tmp = directory / f"{p.file}.{os.getpid()}.provenance.part"
    tmp.write_text(sidecar_text(p, sha, size, got.last_modified, day), encoding="utf-8")
    tmp.replace(side)
    return "downloaded"


def verify(p: Product, directory: Path) -> str:
    """Check the cached copy without network access; return a status word."""
    path = directory / p.file
    if not path.is_file():
        return "MISSING"
    return "ok" if sha256_file(path) == p.sha256 else "MISMATCH"


def select(products: dict[str, Product], named: Sequence[str], every: bool) -> list[str]:
    """Return the products a run covers: ``--all`` minus snapshots, the named ones, else PR-fast."""
    if every:
        return [n for n in products if n not in SNAPSHOT_PRODUCTS]
    return list(named) or list(DEFAULT_PRODUCTS)


def main(argv: Sequence[str] | None = None) -> int:
    """Command-line entry point."""
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0] if __doc__ else None)
    ap.add_argument("products", nargs="*", help="manifest product names (default: PR-fast set)")
    ap.add_argument(
        "--all",
        action="store_true",
        help="every manifest product except dated snapshots (SNAPSHOT_PRODUCTS)",
    )
    ap.add_argument("--list", action="store_true", help="list the manifest and exit")
    ap.add_argument("--verify-only", action="store_true", help="no network; check the cache")
    ap.add_argument("--manifest", type=Path, default=MANIFEST)
    args = ap.parse_args(argv)

    products = load_manifest(args.manifest)
    if args.list:
        for p in products.values():
            print(f"{p.name:<20} {p.sha256[:12]}…  {p.url}")
        return 0
    names = select(products, args.products, args.all)
    unknown = [n for n in names if n not in products]
    if unknown:
        print(f"unknown product(s): {', '.join(unknown)} (see --list)", file=sys.stderr)
        return 2
    directory = data_dir()
    print(f"data cache: {directory}")
    status = 0
    for n in names:
        p = products[n]
        try:
            word = verify(p, directory) if args.verify_only else fetch(p, directory)
        except FetchError as e:
            print(f"{n}: {e}", file=sys.stderr)
            status = 1
            continue
        if word in ("MISSING", "MISMATCH"):
            status = 1
        print(f"{n:<20} {word:<10} sha256={p.sha256} {p.url}")
    return status


if __name__ == "__main__":
    sys.exit(main())
