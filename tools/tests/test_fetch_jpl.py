# SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute
# SPDX-License-Identifier: Apache-2.0
"""Offline tests of tools/fetch_jpl.py (no network: the downloader is replaced)."""

from __future__ import annotations

import hashlib
import http.server
import json
import subprocess
import threading
from pathlib import Path

import pytest

import fetch_jpl

ROOT = Path(__file__).resolve().parents[2]
PAYLOAD = b"not a real ephemeris\n"
PAYLOAD_SHA = hashlib.sha256(PAYLOAD).hexdigest()


def _product(sha: str = PAYLOAD_SHA) -> fetch_jpl.Product:
    return fetch_jpl.Product("toy", "https://example.invalid/toy.bin", "toy.bin", sha)


def _fake(calls: list[str]) -> fetch_jpl.Downloader:
    def download(url: str, dest: Path) -> fetch_jpl.Download:
        calls.append(url)
        dest.write_bytes(PAYLOAD)
        return fetch_jpl.Download(dest, "Tue, 22 Dec 2020 00:56:26 GMT")

    return download


# Verifies: REF-001
def test_manifest_pins_every_jpl_product() -> None:
    products = fetch_jpl.load_manifest()
    for name in fetch_jpl.DEFAULT_PRODUCTS:
        assert name in products
    for p in products.values():
        # JPL SSD, NAIF generic kernels (ADR-0019 Q8, owner decision 2026-12-13), and the IERS
        # Earth Orientation Centre's C04 directory (ADR-0018 section 3, owner decision 2026-12-13;
        # founder decision 2026-12-18, OREKIT-PORT-PLAN.md section 7), and USNO's IERS Rapid
        # Service/Prediction Center ser7 directory (USNO leap seconds and EOP finals, founder
        # decision 2026-12-18, OREKIT-PORT-PLAN.md section 7).
        assert p.url.startswith(
            (
                "https://ssd.jpl.nasa.gov/",
                "https://naif.jpl.nasa.gov/pub/naif/generic_kernels/",
                "https://hpiers.obspm.fr/iers/eop/eopc04/",
                "https://maia.usno.navy.mil/ser7/",
                # ADR-0022 B1 (NEA-002): MPC APIs, download-only.
                "https://data.minorplanetcenter.net/api/",
            )
        )
        assert len(p.sha256) == 64


# Verifies: REF-001
def test_all_leaves_out_dated_snapshots() -> None:
    # A snapshot of a live file (ADR-0018 section 3) cannot be fetched again once the publisher
    # rewrites it, so `--all` (tools/run_long_local.sh data tier) must not ask for it.
    products = fetch_jpl.load_manifest()
    for name in fetch_jpl.SNAPSHOT_PRODUCTS:
        assert name in products
    every = fetch_jpl.select(products, [], every=True)
    assert not set(every) & set(fetch_jpl.SNAPSHOT_PRODUCTS)
    assert set(every) | set(fetch_jpl.SNAPSHOT_PRODUCTS) == set(products)
    assert fetch_jpl.select(products, ["iers-eop-20-c04"], every=False) == ["iers-eop-20-c04"]
    assert fetch_jpl.select(products, [], every=False) == list(fetch_jpl.DEFAULT_PRODUCTS)


# Verifies: LIC-003
def test_fetch_verifies_pin_and_writes_sidecar(tmp_path: Path) -> None:
    calls: list[str] = []
    assert fetch_jpl.fetch(_product(), tmp_path, _fake(calls)) == "downloaded"
    assert (tmp_path / "toy.bin").read_bytes() == PAYLOAD
    side = (tmp_path / "toy.bin.provenance.toml").read_text()
    assert f'sha256 = "{PAYLOAD_SHA}"' in side
    assert 'url = "https://example.invalid/toy.bin"' in side
    assert "last_modified" in side
    # A matching cached copy is reused without a download.
    assert fetch_jpl.fetch(_product(), tmp_path, _fake(calls)) == "hit"
    assert len(calls) == 1
    assert fetch_jpl.verify(_product(), tmp_path) == "ok"


# Verifies: LIC-003
def test_checksum_mismatch_is_refused(tmp_path: Path) -> None:
    with pytest.raises(fetch_jpl.FetchError, match="FA-E0201"):
        fetch_jpl.fetch(_product("0" * 64), tmp_path, _fake([]))
    assert not (tmp_path / "toy.bin").exists()
    assert list(tmp_path.iterdir()) == []
    assert fetch_jpl.verify(_product(), tmp_path) == "MISSING"


# Verifies: CI-005, REF-002
def test_verify_only_refuses_wrong_content_under_fa_data_dir(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    """``--verify-only`` re-hashes ``$FA_DATA_DIR``: substituted bytes fail with exit 1."""
    cache = tmp_path / "cache"
    cache.mkdir()
    m = tmp_path / "MANIFEST.toml"
    m.write_text(
        'schema_version = 1\n[[product]]\nname = "toy"\nurl = "https://example.invalid/toy.bin"\n'
        f'file = "toy.bin"\nsha256 = "{PAYLOAD_SHA}"\n'
    )
    monkeypatch.setenv("FA_DATA_DIR", str(cache))
    assert fetch_jpl.main(["--verify-only", "--manifest", str(m), "toy"]) == 1
    assert "MISSING" in capsys.readouterr().out
    (cache / "toy.bin").write_bytes(b"substituted content\n")
    assert fetch_jpl.main(["--verify-only", "--manifest", str(m), "toy"]) == 1
    out = capsys.readouterr().out
    assert "MISMATCH" in out
    assert str(cache) in out
    (cache / "toy.bin").write_bytes(PAYLOAD)
    assert fetch_jpl.main(["--verify-only", "--manifest", str(m), "toy"]) == 0
    assert " ok " in capsys.readouterr().out


# Verifies: LIC-003
def test_non_https_and_bad_pins_are_rejected(tmp_path: Path) -> None:
    m = tmp_path / "MANIFEST.toml"
    m.write_text(
        'schema_version = 1\n[[product]]\nname = "x"\nurl = "http://x"\nfile = "x"\n'
        f'sha256 = "{PAYLOAD_SHA}"\n'
    )
    with pytest.raises(fetch_jpl.FetchError, match="https"):
        fetch_jpl.load_manifest(m)
    m.write_text(
        'schema_version = 1\n[[product]]\nname = "x"\nurl = "https://x"\nfile = "x"\n'
        'sha256 = "ABC"\n'
    )
    with pytest.raises(fetch_jpl.FetchError, match="hex"):
        fetch_jpl.load_manifest(m)


# Verifies: LIC-003, REF-001, DEP-017
def test_no_jpl_sofa_or_novas_file_is_tracked() -> None:
    files = subprocess.run(
        ["git", "ls-files"],  # noqa: S607
        cwd=ROOT,
        check=True,
        capture_output=True,
        text=True,
    ).stdout.splitlines()
    banned = []
    for f in files:
        name = Path(f).name.lower()
        if (
            name.endswith((".bsp", ".bpc", ".tpc", ".tf", ".tls"))
            or name.startswith(("header.4", "testpo.4", "ascp", "ascm", "sofa", "novas"))
            or name in ("testeph.f", "jplsubs.f")
        ):
            banned.append(f)
    assert banned == []
    # The data crate never ships: it is test infrastructure only (DEP-017).
    cargo = (ROOT / "crates" / "ferroastro-testdata" / "Cargo.toml").read_text()
    assert "publish = false" in cargo


# Verifies: REF-001
def test_usno_products_are_snapshots() -> None:
    # The USNO ser7 files (OREKIT-PORT-PLAN.md O0 pins) are live files that USNO rewrites (finals
    # weekly), so each must stay a dated snapshot: never in `--all` or the default set. This
    # guards a merge resolution of SNAPSHOT_PRODUCTS that drops them.
    products = fetch_jpl.load_manifest()
    usno = sorted(n for n, p in products.items() if p.url.startswith("https://maia.usno.navy.mil/"))
    assert usno == ["usno-finals-all", "usno-finals2000a-all", "usno-tai-utc"]
    every = fetch_jpl.select(products, [], every=True)
    for name in usno:
        assert name in fetch_jpl.SNAPSHOT_PRODUCTS
        assert name not in fetch_jpl.DEFAULT_PRODUCTS
        assert name not in every


# Verifies: LIC-003, REF-001, DEP-017
def test_no_usno_eop_data_file_is_tracked() -> None:
    # The USNO leap-second and EOP files are download-only (MANIFEST.toml terms), never committed.
    files = subprocess.run(
        ["git", "ls-files"],  # noqa: S607
        cwd=ROOT,
        check=True,
        capture_output=True,
        text=True,
    ).stdout.splitlines()
    banned = [
        f
        for f in files
        if (name := Path(f).name.lower()).startswith(("usno-", "finals", "tai-utc"))
        or name in ("leapsec.dat", "ser7.dat")
    ]
    assert banned == []


# Verifies: NEA-002
def test_mpc_products_are_snapshots_with_a_json_body() -> None:
    # The MPC answers are live (ADR-0022 B1): every MPC product is a dated snapshot, never in
    # `--all` or the PR-fast set, and carries the JSON body its API requires.
    products = fetch_jpl.load_manifest()
    mpc = [p for p in products.values() if "minorplanetcenter.net" in p.url]
    assert [p.name for p in mpc] == [
        "mpc-obscodes",
        *(f"mpc-obs-{d}" for d in fetch_jpl.NEA_DESIGNATIONS),
    ]
    for p in mpc:
        assert p.name in fetch_jpl.SNAPSHOT_PRODUCTS
        assert p.name not in fetch_jpl.DEFAULT_PRODUCTS
        assert p.request_body is not None


# Verifies: NEA-001
def test_nea_observation_pins_match_the_approved_list() -> None:
    # B2 (founder 2026-12-24): one get-obs snapshot per approved designation, each asking for
    # exactly that object in ADES 2022 XML, and no other per-object MPC product.
    products = fetch_jpl.load_manifest()
    assert len(fetch_jpl.NEA_DESIGNATIONS) == len(set(fetch_jpl.NEA_DESIGNATIONS))
    obs = {n: p for n, p in products.items() if n.startswith("mpc-obs-")}
    assert sorted(obs) == sorted(f"mpc-obs-{d}" for d in fetch_jpl.NEA_DESIGNATIONS)
    for d in fetch_jpl.NEA_DESIGNATIONS:
        p = obs[f"mpc-obs-{d}"]
        assert p.url == "https://data.minorplanetcenter.net/api/get-obs"
        assert p.file == f"mpc-obs-{d}.json"
        assert p.request_body is not None
        assert json.loads(p.request_body) == {
            "desigs": [d],
            "output_format": ["XML"],
            "ades_version": "2022",
        }


# Verifies: NEA-001
def test_nea_designations_match_the_approved_proposal_table() -> None:
    # The designation tuple is tied to the approved list in the proposal (founder 2026-12-24),
    # parsed from its table independently of fetch_jpl.py and the MANIFEST.
    text = (ROOT / "docs" / "strategy" / "NEA-OBJECT-SELECTION-PROPOSAL.md").read_text()
    section = text.split("## Approved list (26 objects)", 1)[1].split("\n## ", 1)[0]
    rows = [line.split("|") for line in section.splitlines() if line.startswith("| ")]
    listed = [cells[2].split()[0] for cells in rows if cells[1].strip().isdigit()]
    assert [int(cells[1]) for cells in rows if cells[1].strip().isdigit()] == list(
        range(1, len(listed) + 1)
    )
    assert tuple(listed) == fetch_jpl.NEA_DESIGNATIONS


# Verifies: NEA-002
def test_debias_table_is_a_snapshot_and_not_tracked() -> None:
    # B1 (founder 2026-12-24, "2018 Gaia-era"): the JPL debiasing archive is a dated snapshot,
    # never in `--all`, and neither it nor its members are under version control.
    products = fetch_jpl.load_manifest()
    debias = [n for n, p in products.items() if "/ftp/ssd/debias/" in p.url]
    assert debias == ["jpl-debias-2018"]
    assert "jpl-debias-2018" in fetch_jpl.SNAPSHOT_PRODUCTS
    assert "jpl-debias-2018" not in fetch_jpl.DEFAULT_PRODUCTS
    files = subprocess.run(
        ["git", "ls-files"],  # noqa: S607
        cwd=ROOT,
        check=True,
        capture_output=True,
        text=True,
    ).stdout.splitlines()
    names = {Path(f).name.lower() for f in files}
    assert not names & {"debias_2018.tgz", "debias_2014.tgz", "bias.dat", "tiles.dat"}
    assert not [n for n in names if n.startswith("debias")]


# Verifies: NEA-002
def test_request_body_is_passed_to_the_downloader(tmp_path: Path) -> None:
    seen: list[tuple[str, str | None]] = []

    def download(url: str, dest: Path, body: str | None = None) -> fetch_jpl.Download:
        seen.append((url, body))
        dest.write_bytes(PAYLOAD)
        return fetch_jpl.Download(dest, None)

    with_body = fetch_jpl.Product(
        "toy-api", "https://example.invalid/api", "toy.json", PAYLOAD_SHA, "{}"
    )
    assert fetch_jpl.fetch(with_body, tmp_path, download) == "downloaded"
    assert fetch_jpl.fetch(_product(), tmp_path / "plain", download) == "downloaded"
    assert seen == [
        ("https://example.invalid/api", "{}"),
        ("https://example.invalid/toy.bin", None),
    ]
    side = (tmp_path / "toy.json.provenance.toml").read_text()
    assert "last_modified" not in side


# Verifies: NEA-002
def test_no_mpc_data_file_is_tracked() -> None:
    # D-3: MPC files are download-only. No manifest MPC file name, and no MPC-style data file
    # (ADES XML/PSV, obs80 text, the X05 dump), is under version control.
    files = subprocess.run(
        ["git", "ls-files"],  # noqa: S607
        cwd=ROOT,
        check=True,
        capture_output=True,
        text=True,
    ).stdout.splitlines()
    products = fetch_jpl.load_manifest()
    mpc_files = {p.file for p in products.values() if "minorplanetcenter.net" in p.url}
    banned = [
        f
        for f in files
        if Path(f).name in mpc_files
        or Path(f).name.lower().startswith(("mpc-", "obs_sbn"))
        or Path(f).name.lower().endswith((".ades", ".psv", ".obs80"))
        # No ADES XML or SBDB answer under tests/ either (ADR-0022 D-3; JPL terms open).
        or (
            f.startswith("tests/")
            and (f.lower().endswith(".xml") or Path(f).name.lower().startswith("sbdb"))
        )
    ]
    assert banned == []


# Verifies: NEA-002
def test_http_download_sends_get_with_the_json_body(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    # Loopback server: the request must be a GET carrying the body and Content-Type the MPC
    # APIs require (ADR-0022 B1); a plain download sends neither.
    seen: list[tuple[str, bytes, str | None]] = []

    class Handler(http.server.BaseHTTPRequestHandler):
        def do_GET(self) -> None:
            n = int(self.headers.get("Content-Length") or 0)
            seen.append((self.command, self.rfile.read(n), self.headers.get("Content-Type")))
            self.send_response(200)
            self.send_header("Content-Length", str(len(PAYLOAD)))
            self.end_headers()
            self.wfile.write(PAYLOAD)

        def log_message(self, *args: object) -> None:
            pass

    server = http.server.HTTPServer(("127.0.0.1", 0), Handler)
    thread = threading.Thread(target=server.serve_forever, daemon=True)
    thread.start()
    try:
        url = f"http://127.0.0.1:{server.server_address[1]}/api/obscodes"
        got = fetch_jpl.http_download(url, tmp_path / "a.json", '{"a": 1}')
        assert got.path.read_bytes() == PAYLOAD
        fetch_jpl.http_download(url, tmp_path / "b.json")
    finally:
        server.shutdown()
        server.server_close()
    assert seen == [
        ("GET", b'{"a": 1}', "application/json"),
        ("GET", b"", None),
    ]


def _serve(handler: type[http.server.BaseHTTPRequestHandler]) -> http.server.HTTPServer:
    server = http.server.HTTPServer(("127.0.0.1", 0), handler)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    return server


# Verifies: REF-001
def test_redirect_off_the_allowlist_is_refused(tmp_path: Path) -> None:
    # A redirect to a host that is not a manifest publisher is refused before it is followed.
    class Handler(http.server.BaseHTTPRequestHandler):
        def do_GET(self) -> None:
            self.send_response(302)
            self.send_header("Location", "https://example.invalid/elsewhere.bin")
            self.send_header("Content-Length", "0")
            self.end_headers()

        def log_message(self, *args: object) -> None:
            pass

    server = _serve(Handler)
    try:
        url = f"http://127.0.0.1:{server.server_address[1]}/toy.bin"
        with pytest.raises(fetch_jpl.FetchError, match="refused redirect"):
            fetch_jpl.http_download(url, tmp_path / "toy.bin")
    finally:
        server.shutdown()
        server.server_close()


# Verifies: REF-001
def test_truncated_body_is_a_fetch_error(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> None:
    # A body shorter than its Content-Length (http.client.IncompleteRead) is retried and then
    # reported as a FetchError, not an uncaught traceback.
    monkeypatch.setattr("fetch_jpl.time.sleep", lambda _s: None)

    class Handler(http.server.BaseHTTPRequestHandler):
        def do_GET(self) -> None:
            self.send_response(200)
            self.send_header("Content-Length", str(len(PAYLOAD) + 100))
            self.end_headers()
            self.wfile.write(PAYLOAD)
            self.close_connection = True

        def log_message(self, *args: object) -> None:
            pass

    server = _serve(Handler)
    try:
        url = f"http://127.0.0.1:{server.server_address[1]}/toy.bin"
        with pytest.raises(fetch_jpl.FetchError, match="failed after"):
            fetch_jpl.http_download(url, tmp_path / "toy.bin")
    finally:
        server.shutdown()
        server.server_close()
