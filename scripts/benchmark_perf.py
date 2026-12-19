#!/usr/bin/env python3
# Copyright 2026 Google LLC
#
# Licensed under the Apache License, Version 2.0 (the "License");
# you may not use this file except in compliance with the License.
# You may obtain a copy of the License at
#
#     https://www.apache.org/licenses/LICENSE-2.0
#
# Unless required by applicable law or agreed to in writing, software
# distributed under the License is distributed on an "AS IS" BASIS,
# WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
# See the License for the specific language governing permissions and
# limitations under the License.
"""Cross-platform speed benchmark for Magika (Python library & Rust CLI).

Uses only the Python 3.8+ standard library. To benchmark a specific virtual
environment, invoke this script with that environment's Python interpreter.
"""

from __future__ import annotations

import argparse
import gc
import importlib
import json
import os
import platform
import shutil
import statistics
import subprocess
import sys
import sysconfig
import tempfile
import time
from collections.abc import Callable, Sequence
from pathlib import Path
from typing import Any

DEFAULT_REPO_CORPUS = Path(__file__).resolve().parent.parent / "tests_data" / "basic"
MAX_COPY_BYTES = 1_048_576  # 1 MiB cap per file copied to temp batch dir
MIN_BYTES_TRIAL_MS = 50.0

_FALLBACK_PY = b"def add(a: int, b: int) -> int:\n    return a + b\n" * 80
_FALLBACK_PNG = (
    b"\x89PNG\r\n\x1a\n\x00\x00\x00\rIHDR\x00\x00\x00\x01\x00\x00\x00\x01"
    b"\x08\x06\x00\x00\x00\x1f\x15\xc4\x89\x00\x00\x00\nIDATx\x9cc\x00\x01"
    b"\x00\x00\x05\x00\x01\r\n-\xb4\x00\x00\x00\x00IEND\xaeB`\x82"
)
_COLD_SNIPPET = """
import json, sys, time
from pathlib import Path
if sys.path and sys.path[0] == "":
    sys.path.pop(0)
t0 = time.perf_counter()
from magika import Magika
m = Magika()
t1 = time.perf_counter()
res = m.identify_path(Path(sys.argv[1]))
t2 = time.perf_counter()
if not res.ok:
    raise RuntimeError(f"identify_path failed: {res.status}")
print(json.dumps({"init_ms": (t1 - t0) * 1e3, "first_ms": (t2 - t0) * 1e3}))
"""


def _last_error(stderr: str, stdout: str = "", limit: int = 200) -> str:
    """Return the final non-empty line from stderr or stdout."""
    for text in (stderr, stdout):
        lines = [line.strip() for line in text.splitlines() if line.strip()]
        if lines:
            msg = " ".join(lines[-1].split())
            return msg if len(msg) <= limit else msg[: limit - 3] + "..."
    return "unknown error"


def _run(
    cmd: Sequence[str], *, timeout_s: float = 300.0, capture_stdout: bool = True
) -> subprocess.CompletedProcess[str]:
    """Run a command with stdin closed and text output decoded safely."""
    return subprocess.run(
        list(cmd),
        stdin=subprocess.DEVNULL,
        stdout=subprocess.PIPE if capture_stdout else subprocess.DEVNULL,
        stderr=subprocess.PIPE,
        text=True,
        errors="replace",
        timeout=timeout_s,
    )


def _measure(fn: Callable[[], Any], trials: int) -> tuple[list[float], Any]:
    """Run one warmup call followed by timed trials in milliseconds."""
    warm = fn()
    samples: list[float] = []
    for _ in range(trials):
        gc.collect()
        t0 = time.perf_counter()
        fn()
        samples.append((time.perf_counter() - t0) * 1e3)
    return samples, warm


def _row(
    label: str, samples_ms: list[float], n_files: int = 1, *, per_file: bool = False
) -> dict[str, Any]:
    """Build a summary row with median/min/max latency and optional throughput."""
    vals = [t / n_files for t in samples_ms] if per_file else samples_ms
    med = statistics.median(vals)
    row: dict[str, Any] = {
        "label": label,
        "median_ms": round(med, 4 if per_file else 3),
        "min_ms": round(min(vals), 4 if per_file else 3),
        "max_ms": round(max(vals), 4 if per_file else 3),
        "per_file": per_file,
    }
    if med > 0 and (per_file or n_files > 1):
        fps = (1000.0 / med) if per_file else (n_files / (med / 1000.0))
        row["files_per_sec"] = round(fps, 2)
    return row


def _is_exe(path: Path) -> bool:
    """Return True if path is a regular file (and executable on POSIX)."""
    return path.is_file() and (sys.platform == "win32" or os.access(path, os.X_OK))


def resolve_cli_binary(cli_arg: str | None) -> str | None:
    """Locate the magika CLI via explicit path, active env scripts, PATH, or user scripts."""
    if cli_arg:
        explicit = cli_arg.strip()
        cand = Path(explicit)
        return str(cand) if _is_exe(cand) else shutil.which(explicit)

    exe = "magika.exe" if sys.platform == "win32" else "magika"
    env_dirs = [Path(sys.executable).parent]
    scripts_dir = sysconfig.get_path("scripts")
    if scripts_dir:
        env_dirs.append(Path(scripts_dir))
    for d in dict.fromkeys(env_dirs):
        if _is_exe(d / exe):
            return str(d / exe)

    found = shutil.which("magika")
    if found:
        return found

    # Fall back to user-site scripts only outside a virtualenv so venvs stay isolated.
    if sys.prefix == sys.base_prefix:
        try:
            user_scripts = sysconfig.get_path("scripts", f"{os.name}_user")
            if user_scripts and _is_exe(Path(user_scripts) / exe):
                return str(Path(user_scripts) / exe)
        except KeyError:
            pass
    return None


def _prepare_corpus(
    corpus_arg: str | None, batch_files: int, tmp_dir: Path
) -> tuple[dict[str, Any], Path, list[Path]]:
    """Collect corpus files and materialize one capped temporary batch directory."""
    synthetic = False
    if corpus_arg:
        root = Path(corpus_arg).resolve()
        if not root.is_dir():
            raise FileNotFoundError(f"Corpus directory not found: {root}")
        label = str(root)
    elif DEFAULT_REPO_CORPUS.is_dir():
        root, label = DEFAULT_REPO_CORPUS, "tests_data/basic"
    else:
        synthetic, label = True, "built-in synthetic"
        root = tmp_dir / "fallback"
        root.mkdir()
        (root / "sample.py").write_bytes(_FALLBACK_PY)
        (root / "sample.png").write_bytes(_FALLBACK_PNG)

    base: list[Path] = []
    for path in sorted(root.rglob("*")):
        if path.is_symlink():
            continue
        try:
            if path.is_file() and path.stat().st_size <= MAX_COPY_BYTES:
                base.append(path)
        except OSError:
            continue
    if not base:
        raise RuntimeError(f"No readable files <= 1 MiB found in {root}")

    batch_dir = tmp_dir / "batch"
    batch_dir.mkdir()
    batch_paths: list[Path] = []
    total_bytes, idx, readable = 0, 0, list(base)
    while len(batch_paths) < batch_files and readable:
        src = readable[idx % len(readable)]
        stem = src.stem[:60].rstrip(" .") or "file"
        dst = batch_dir / f"{len(batch_paths):05d}_{stem}{src.suffix[:20].rstrip(' .')}"
        try:
            shutil.copyfile(src, dst)
            total_bytes += dst.stat().st_size
            batch_paths.append(dst)
            idx += 1
        except OSError:
            readable.remove(src)
    if not batch_paths:
        raise RuntimeError(f"Could not copy any readable files from {root}")

    meta = {
        "label": label,
        "synthetic": synthetic,
        "base_files": len(base),
        "batch_files": len(batch_paths),
        "batch_bytes": total_bytes,
    }
    return meta, batch_dir, batch_paths


def benchmark_python(
    batch_paths: list[Path], trials: int
) -> tuple[dict[str, Any], Path]:
    """Benchmark the Python magika library in-process plus fresh-process cold start."""
    try:
        mod: Any = importlib.import_module("magika")
    except ImportError:
        msg = f"magika not importable by {sys.executable}"
        return {"status": "skipped", "reason": msg, "benchmarks": []}, batch_paths[0]

    try:
        m = mod.Magika()
        version = str(
            m.get_module_version()
            if hasattr(m, "get_module_version")
            else getattr(mod, "__version__", "unknown")
        )
        batch_ms, warm_res = _measure(lambda: m.identify_paths(batch_paths), trials)
        bad = [r for r in warm_res if not r.ok]
        if bad:
            raise RuntimeError(f"{len(bad)} error(s), e.g. {bad[0].status}")
        ml_paths = [
            p for p, r in zip(batch_paths, warm_res) if str(r.dl.label) != "undefined"
        ]
        ml_sample = ml_paths[0] if ml_paths else batch_paths[0]

        src = ml_paths or batch_paths
        blobs = [p.read_bytes() for p in src[:: max(1, len(src) // 40)][:40]]
        t0 = time.perf_counter()
        for b in blobs:
            if not m.identify_bytes(b).ok:
                raise RuntimeError("identify_bytes returned non-ok result")
        warm_ms = (time.perf_counter() - t0) * 1e3
        reps = (
            1
            if warm_ms >= MIN_BYTES_TRIAL_MS
            else max(1, min(1000, int(MIN_BYTES_TRIAL_MS / max(warm_ms, 0.01)) + 1))
        )
        bytes_ms: list[float] = []
        for _ in range(trials):
            gc.collect()
            ts = time.perf_counter()
            for _ in range(reps):
                for b in blobs:
                    m.identify_bytes(b)
            bytes_ms.append((time.perf_counter() - ts) * 1e3)

        cold_init, cold_first = [], []
        cold_cmd = [sys.executable, "-c", _COLD_SNIPPET, str(ml_sample)]
        for i in range(1 + trials):
            proc = _run(cold_cmd, timeout_s=120.0)
            if proc.returncode != 0:
                raise RuntimeError(
                    f"Cold run failed: {_last_error(proc.stderr, proc.stdout)}"
                )
            data = json.loads(proc.stdout)
            if i > 0:
                cold_init.append(float(data["init_ms"]))
                cold_first.append(float(data["first_ms"]))

        non_ml = len(warm_res) - len(ml_paths)
        rows = [
            _row("Python cold import + Magika()", cold_init),
            _row(
                "Python cold -> 1st ML file" if ml_paths else "Python cold -> 1st file",
                cold_first,
            ),
            _row(
                "Python identify_bytes (ML, in-memory)"
                if ml_paths
                else "Python identify_bytes (in-memory)",
                bytes_ms,
                n_files=len(blobs) * reps,
                per_file=True,
            ),
            _row(
                f"Python identify_paths ({len(batch_paths)}: {len(ml_paths)} ML, {non_ml} non-ML)",
                batch_ms,
                n_files=len(batch_paths),
            ),
        ]
        n_types = (
            len(m.get_output_content_types())
            if hasattr(m, "get_output_content_types")
            else None
        )
        return (
            {
                "status": "ok",
                "python_version": platform.python_version(),
                "magika_version": version,
                "model": str(m.get_model_name()),
                "content_types": n_types,
                "benchmarks": rows,
            },
            ml_sample,
        )
    except Exception as exc:
        return {"status": "error", "reason": str(exc), "benchmarks": []}, batch_paths[0]


def benchmark_cli(
    cli_exe: str | None, batch_dir: Path, batch_count: int, ml_sample: Path, trials: int
) -> dict[str, Any]:
    """Benchmark the Rust magika CLI on cold single-file and recursive batch runs."""
    if not cli_exe:
        return {
            "status": "skipped",
            "reason": "magika CLI not found (pass --cli PATH)",
            "benchmarks": [],
        }

    def _exec(cmd: Sequence[str]) -> None:
        proc = _run(cmd, capture_stdout=False)
        if proc.returncode != 0:
            msg = _last_error(proc.stderr)
            if msg == "unknown error":
                diag = _run(cmd, capture_stdout=True, timeout_s=60.0)
                msg = _last_error(diag.stderr, diag.stdout)
            raise RuntimeError(f"CLI failed (exit {proc.returncode}): {msg}")

    try:
        vp = _run([cli_exe, "--version"], timeout_s=30.0)
        if vp.returncode != 0:
            raise RuntimeError(f"--version failed: {_last_error(vp.stderr, vp.stdout)}")
        version = _last_error(vp.stdout, vp.stderr)
        hp = _run([cli_exe, "--help"], timeout_s=30.0)
        has_no_res = "--no-resolvers" in (hp.stdout + hp.stderr)

        backend: str | None = None
        try:
            bp = _run([cli_exe, "--backend-info"], timeout_s=30.0)
            if bp.returncode == 0 and bp.stdout.strip():
                backend = bp.stdout.strip().splitlines()[0].strip()
        except (OSError, subprocess.SubprocessError):
            pass

        base = [cli_exe, "--no-colors"]
        word = "file" if batch_count == 1 else "files"
        specs: list[tuple[str, list[str], int]] = [
            ("CLI 1 file (cold)", [*base, "--", str(ml_sample)], 1),
            (
                f"CLI -r ({batch_count} {word})",
                [*base, "-r", "--", str(batch_dir)],
                batch_count,
            ),
        ]
        if has_no_res:
            specs.append(
                (
                    f"CLI -r --no-resolvers ({batch_count} {word})",
                    [*base, "--no-resolvers", "-r", "--", str(batch_dir)],
                    batch_count,
                )
            )

        rows = [
            _row(label, _measure(lambda c=cmd: _exec(c), trials)[0], n_files=n)
            for label, cmd, n in specs
        ]
        return {
            "status": "ok",
            "path": cli_exe,
            "version": version,
            "backend": backend,
            "benchmarks": rows,
        }
    except Exception as exc:
        return {
            "status": "error",
            "path": cli_exe,
            "reason": str(exc),
            "benchmarks": [],
        }


def _fmt_ms(val: float) -> str:
    """Format a millisecond duration with adaptive precision."""
    return (
        f"{val:.1f} ms"
        if val >= 100
        else (f"{val:.2f} ms" if val >= 1 else f"{val:.3f} ms")
    )


def format_markdown(report: dict[str, Any]) -> str:
    """Render the benchmark report as copy-pasteable GitHub Markdown."""
    s, py, cli, c = report["system"], report["python"], report["cli"], report["corpus"]
    cores = f"{s['logical_cores']} cores" if s["logical_cores"] else "unknown cores"
    lines = [
        "### Magika Performance Benchmark",
        "",
        f"- **System:** {s['os']} | `{s['arch']}` | {s['cpu']} ({cores})",
    ]

    if py["status"] == "ok":
        types_s = f", {py['content_types']} types" if py["content_types"] else ""
        lines.append(
            f"- **Python:** `magika {py['magika_version']}` (model `{py['model']}`{types_s}, Python {py['python_version']})"
        )
    else:
        lines.append(f"- **Python:** *{py['status']}* ({py['reason']})")

    if cli["status"] == "ok":
        b_s = f" (backend `{cli['backend']}`)" if cli["backend"] else ""
        lines.append(f"- **CLI:** `{cli['version']}`{b_s}")
    else:
        lines.append(f"- **CLI:** *{cli['status']}* ({cli['reason']})")

    mb = c["batch_bytes"] / 1_048_576
    word = "file" if c["batch_files"] == 1 else "files"
    t_word = "trial" if report["trials"] == 1 else "trials"
    note = (
        " — synthetic fallback; pass `--corpus` for real workloads"
        if c["synthetic"]
        else ""
    )
    lines.append(
        f"- **Corpus:** `{c['label']}` ({c['base_files']} base, {c['batch_files']} batch {word}, {mb:.1f} MiB; {report['trials']} {t_word} + 1 warmup{note})"
    )

    rows = [*py.get("benchmarks", []), *cli.get("benchmarks", [])]
    if rows:
        lines += [
            "",
            "| Benchmark | Median | Trial Min-Max | Throughput |",
            "|---|---:|---:|---:|",
        ]
        for r in rows:
            sfx = "/file" if r.get("per_file") else ""
            med = f"**{_fmt_ms(r['median_ms'])}{sfx}**"
            rng = f"{_fmt_ms(r['min_ms'])}-{_fmt_ms(r['max_ms'])}{sfx}"
            fps = r.get("files_per_sec")
            tput = (
                "-"
                if fps is None
                else (f"{fps:.2f} files/s" if fps < 1 else f"{fps:,.0f} files/s")
            )
            lines.append(f"| {r['label']} | {med} | {rng} | {tput} |")
        lines += [
            "",
            "_Note: Python cold timings measure inside the interpreter; CLI timings include process spawn._",
        ]
    return "\n".join(lines)


def main(argv: Sequence[str] | None = None) -> int:
    """Parse CLI arguments, run selected benchmarks, and print Markdown or JSON."""
    p = argparse.ArgumentParser(
        description="Speed benchmark for Magika (Python & CLI)."
    )
    p.add_argument("--only", choices=("all", "python", "cli"), default="all")
    p.add_argument("--cli", default=None, help="Path to magika CLI binary.")
    p.add_argument("--corpus", default=None, help="Corpus directory.")
    p.add_argument("--batch-files", type=int, default=500, help="Batch file count.")
    p.add_argument("--trials", type=int, default=5, help="Timed trials.")
    p.add_argument("--json", action="store_true", help="Output JSON.")
    args = p.parse_args(argv)
    if args.batch_files < 1 or args.trials < 1:
        p.error("--batch-files and --trials must be >= 1")

    with tempfile.TemporaryDirectory(prefix="magika_bench_") as tmp:
        corpus_meta, batch_dir, batch_paths = _prepare_corpus(
            args.corpus, args.batch_files, Path(tmp)
        )
        if args.only in ("all", "python"):
            py_res, ml_sample = benchmark_python(batch_paths, args.trials)
        else:
            py_res, ml_sample = (
                {"status": "skipped", "reason": "--only cli", "benchmarks": []},
                batch_paths[0],
            )
        if args.only in ("all", "cli"):
            cli_res = benchmark_cli(
                resolve_cli_binary(args.cli),
                batch_dir,
                corpus_meta["batch_files"],
                ml_sample,
                args.trials,
            )
        else:
            cli_res = {"status": "skipped", "reason": "--only python", "benchmarks": []}

    arch = platform.machine() or "unknown"
    report: dict[str, Any] = {
        "system": {
            "os": platform.platform(),
            "arch": arch,
            "cpu": platform.processor() or arch,
            "logical_cores": os.cpu_count(),
        },
        "corpus": corpus_meta,
        "trials": args.trials,
        "python": py_res,
        "cli": cli_res,
    }
    print(json.dumps(report, indent=2) if args.json else format_markdown(report))
    return 0 if (py_res["status"] == "ok" or cli_res["status"] == "ok") else 1


if __name__ == "__main__":
    raise SystemExit(main())
