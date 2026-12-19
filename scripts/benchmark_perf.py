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
import errno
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
from typing import Any, TypeVar

T = TypeVar("T")

DEFAULT_REPO_CORPUS = Path(__file__).resolve().parent.parent / "tests_data" / "basic"
MAX_COPY_BYTES = 1_048_576  # 1 MiB cap per file copied into temp batch dir
MIN_BYTES_TRIAL_MS = 50.0
_GENERIC_CPUS = {"", "arm", "arm64", "aarch64", "amd64", "i386", "x86_64"}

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


def _one_line(text: str, limit: int = 200) -> str:
    """Collapse whitespace to a single bounded line."""
    collapsed = " ".join(text.split())
    if len(collapsed) <= limit:
        return collapsed
    return collapsed[: limit - 3] + "..."


def _extract_error(stderr: str, stdout: str = "") -> str:
    """Extract a useful single-line error message from stderr or stdout."""
    err_lines = [line.strip() for line in stderr.splitlines() if line.strip()]
    if err_lines:
        return _one_line(err_lines[-1])
    out_lines = [line.strip() for line in stdout.splitlines() if line.strip()]
    for line in out_lines:
        if "error" in line.lower():
            return _one_line(line)
    if out_lines:
        return _one_line(out_lines[-1])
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


def _time_trials(fn: Callable[[], Any], trials: int) -> list[float]:
    """Run `trials` timed calls (caller handles warmup) and return ms list."""
    samples: list[float] = []
    for _ in range(trials):
        gc.collect()
        t0 = time.perf_counter()
        fn()
        samples.append((time.perf_counter() - t0) * 1e3)
    return samples


def _evenly_spaced(items: Sequence[T], limit: int) -> list[T]:
    """Return up to `limit` evenly spaced items across `items`."""
    n = len(items)
    if n <= limit:
        return list(items)
    return [items[i * n // limit] for i in range(limit)]


def _row(
    label: str, samples_ms: list[float], n_files: int = 1, *, per_file: bool = False
) -> dict[str, Any]:
    """Build a summary row with median/min/max latency and optional throughput."""
    vals = [t / n_files for t in samples_ms] if per_file else samples_ms
    med = statistics.median(vals)
    decimals = 4 if per_file else 3
    row: dict[str, Any] = {
        "label": label,
        "median_ms": round(med, decimals),
        "min_ms": round(min(vals), decimals),
        "max_ms": round(max(vals), decimals),
        "per_file": per_file,
    }
    if med > 0 and (per_file or n_files > 1):
        fps = (1000.0 / med) if per_file else (n_files / (med / 1000.0))
        row["files_per_sec"] = round(fps, 2)
    return row


def _get_cpu_name() -> str:
    """Best-effort CPU model name without ctypes or third-party packages."""
    if sys.platform == "darwin":
        for sysctl in ("/usr/sbin/sysctl", "sysctl"):
            try:
                proc = _run([sysctl, "-n", "machdep.cpu.brand_string"], timeout_s=5.0)
                if proc.returncode == 0 and proc.stdout.strip():
                    return _one_line(proc.stdout)
            except (OSError, subprocess.SubprocessError):
                continue
    elif sys.platform.startswith("linux"):
        try:
            for line in Path("/proc/cpuinfo").read_text(errors="replace").splitlines():
                key, sep, value = line.partition(":")
                if sep and key.strip() in ("model name", "Model"):
                    name = value.strip()
                    if name:
                        return _one_line(name)
        except OSError:
            pass
    return _one_line(platform.processor())


def _is_exe(path: Path) -> bool:
    """Return True if path is a regular file (and executable on POSIX)."""
    return path.is_file() and (sys.platform == "win32" or os.access(path, os.X_OK))


def resolve_cli_binary(cli_arg: str | None) -> str | None:
    """Locate the magika CLI via explicit path, active env scripts, PATH, or user scripts."""
    if cli_arg is not None:
        explicit = cli_arg.strip()
        if not explicit:
            return None
        cand = Path(explicit)
        return str(cand) if _is_exe(cand) else shutil.which(explicit)

    exe = "magika.exe" if sys.platform == "win32" else "magika"
    env_dirs = [Path(sys.executable).parent]
    scripts_dir = sysconfig.get_path("scripts")
    if scripts_dir:
        env_dirs.append(Path(scripts_dir))
    for directory in dict.fromkeys(env_dirs):
        if _is_exe(directory / exe):
            return str(directory / exe)

    found = shutil.which("magika")
    if found:
        return found

    # Check user-site scripts only outside virtualenvs to avoid picking up an
    # unrelated user install when benchmarking inside a venv without a CLI.
    if sys.prefix == sys.base_prefix:
        try:
            user_scripts = sysconfig.get_path("scripts", f"{os.name}_user")
            if user_scripts and _is_exe(Path(user_scripts) / exe):
                return str(Path(user_scripts) / exe)
        except KeyError:
            pass
    return None


def _redact_home(path: Path) -> str:
    """Replace the user's home directory prefix with `~` for safe sharing."""
    try:
        rel = path.relative_to(Path.home())
        return f"~/{rel.as_posix()}"
    except (OSError, RuntimeError, ValueError):
        return str(path)


def _prepare_corpus(
    corpus_arg: str | None, batch_files: int, tmp_dir: Path
) -> tuple[dict[str, Any], Path, list[Path]]:
    """Collect corpus files and materialize one capped temporary batch directory."""
    synthetic = False
    if corpus_arg:
        root = Path(corpus_arg).expanduser().resolve()
        if not root.is_dir():
            raise FileNotFoundError(f"Corpus directory not found: {root}")
        label = _redact_home(root)
    elif DEFAULT_REPO_CORPUS.is_dir():
        root = DEFAULT_REPO_CORPUS
        label = "tests_data/basic"
    else:
        synthetic = True
        label = "built-in synthetic"
        root = tmp_dir / "fallback"
        root.mkdir()
        (root / "00_sample.py").write_bytes(_FALLBACK_PY)
        (root / "01_sample.png").write_bytes(_FALLBACK_PNG)

    base_files: list[Path] = []
    for path in sorted(root.rglob("*")):
        if path.is_symlink() or ".git" in path.relative_to(root).parts:
            continue
        try:
            if path.is_file() and path.stat().st_size <= MAX_COPY_BYTES:
                base_files.append(path)
        except OSError:
            continue
    if not base_files:
        raise RuntimeError(f"No readable files <= 1 MiB found in {root}")

    batch_dir = tmp_dir / "batch"
    batch_dir.mkdir()
    batch_paths: list[Path] = []
    total_bytes = 0
    idx = 0
    readable = list(base_files)
    while len(batch_paths) < batch_files and readable:
        src = readable[idx % len(readable)]
        stem = src.stem[:60].rstrip(" .") or "file"
        ext = src.suffix[:20].rstrip(" .")
        dst = batch_dir / f"{len(batch_paths):05d}_{stem}{ext}"
        try:
            shutil.copyfile(src, dst)
            total_bytes += dst.stat().st_size
            batch_paths.append(dst)
            idx += 1
        except OSError as exc:
            dst.unlink(missing_ok=True)
            if exc.errno == errno.ENOSPC:
                raise RuntimeError(f"Temp directory ran out of space: {exc}") from exc
            readable.remove(src)
    if len(batch_paths) < batch_files:
        raise RuntimeError(
            f"Could only copy {len(batch_paths)} of {batch_files} files from {root}"
        )

    meta = {
        "label": label,
        "synthetic": synthetic,
        "base_files": len(base_files),
        "batch_files": len(batch_paths),
        "batch_bytes": total_bytes,
    }
    return meta, batch_dir, batch_paths


def benchmark_python(batch_paths: list[Path], trials: int) -> dict[str, Any]:
    """Benchmark the Python magika library in-process plus fresh-process cold start."""
    try:
        mod: Any = importlib.import_module("magika")
    except ModuleNotFoundError as exc:
        if exc.name == "magika":
            reason = f"magika not installed for {sys.executable}"
            return {"status": "skipped", "reason": reason, "benchmarks": []}
        return {"status": "error", "reason": _one_line(str(exc)), "benchmarks": []}
    except ImportError as exc:
        return {"status": "error", "reason": _one_line(str(exc)), "benchmarks": []}

    try:
        magika = mod.Magika()
        version = str(
            magika.get_module_version()
            if hasattr(magika, "get_module_version")
            else getattr(mod, "__version__", "unknown")
        )

        # Warm up and validate batch before running timed trials.
        warm_res = magika.identify_paths(batch_paths)
        bad = [res for res in warm_res if not res.ok]
        if bad:
            raise RuntimeError(f"{len(bad)} error(s), e.g. {bad[0].status}")
        batch_ms = _time_trials(lambda: magika.identify_paths(batch_paths), trials)

        ml_paths = [
            path
            for path, res in zip(batch_paths, warm_res)
            if str(res.dl.label) != "undefined"
        ]
        ml_sample = ml_paths[0] if ml_paths else batch_paths[0]

        # Warm up main-thread identify_bytes (triggers PyO3 thread-local init on
        # pass 1), then measure pass 2 to calibrate inner repeat count accurately.
        blobs = [
            path.read_bytes() for path in _evenly_spaced(ml_paths or batch_paths, 40)
        ]
        for blob in blobs:
            res = magika.identify_bytes(blob)
            if not res.ok:
                raise RuntimeError(f"identify_bytes failed: {res.status}")
        t0 = time.perf_counter()
        for blob in blobs:
            magika.identify_bytes(blob)
        warm_ms = (time.perf_counter() - t0) * 1e3
        if warm_ms >= MIN_BYTES_TRIAL_MS:
            reps = 1
        else:
            reps = max(1, min(1000, int(MIN_BYTES_TRIAL_MS / max(warm_ms, 0.01)) + 1))

        def _run_bytes() -> None:
            for _ in range(reps):
                for blob in blobs:
                    magika.identify_bytes(blob)

        bytes_ms = _time_trials(_run_bytes, trials)

        cold_init: list[float] = []
        cold_first: list[float] = []
        cold_cmd = [sys.executable, "-c", _COLD_SNIPPET, str(ml_sample)]
        for run_idx in range(1 + trials):
            proc = _run(cold_cmd, timeout_s=120.0)
            if proc.returncode != 0:
                msg = _extract_error(proc.stderr, proc.stdout)
                raise RuntimeError(f"Cold run failed: {msg}")
            out_lines = [line for line in proc.stdout.splitlines() if line.strip()]
            data = json.loads(out_lines[-1])
            if run_idx > 0:
                cold_init.append(float(data["init_ms"]))
                cold_first.append(float(data["first_ms"]))

        non_ml = len(warm_res) - len(ml_paths)
        cold_label = (
            "Python cold -> 1st ML file" if ml_paths else "Python cold -> 1st file"
        )
        bytes_label = (
            "Python identify_bytes (ML, in-memory)"
            if ml_paths
            else "Python identify_bytes (in-memory)"
        )
        rows = [
            _row("Python cold import + Magika()", cold_init),
            _row(cold_label, cold_first),
            _row(bytes_label, bytes_ms, n_files=len(blobs) * reps, per_file=True),
            _row(
                f"Python identify_paths ({len(batch_paths)}: "
                f"{len(ml_paths)} ML, {non_ml} non-ML)",
                batch_ms,
                n_files=len(batch_paths),
            ),
        ]
        n_types = (
            len(magika.get_output_content_types())
            if hasattr(magika, "get_output_content_types")
            else None
        )
        return {
            "status": "ok",
            "python_version": platform.python_version(),
            "magika_version": version,
            "model": str(magika.get_model_name()),
            "content_types": n_types,
            "benchmarks": rows,
        }
    except Exception as exc:
        return {"status": "error", "reason": _one_line(str(exc)), "benchmarks": []}


def _pick_cli_ml_sample(cli_exe: str, batch_paths: list[Path]) -> tuple[Path, bool]:
    """Probe a subset of batch files with CLI --jsonl to find an ML-routed sample."""
    candidates = _evenly_spaced(batch_paths, 40)
    cmd = [cli_exe, "--jsonl", "--no-colors", "--", *(str(p) for p in candidates)]
    try:
        proc = _run(cmd, timeout_s=60.0)
    except (OSError, subprocess.SubprocessError):
        return batch_paths[0], False
    if proc.returncode != 0:
        return batch_paths[0], False
    for line in proc.stdout.splitlines():
        if not line.strip():
            continue
        try:
            entry = json.loads(line)
            dl_label = entry["result"]["value"]["dl"]["label"]
            if str(dl_label) != "undefined":
                return Path(entry["path"]), True
        except (KeyError, TypeError, ValueError):
            continue
    return batch_paths[0], False


def benchmark_cli(
    cli_exe: str | None, batch_dir: Path, batch_paths: list[Path], trials: int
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
            msg = _extract_error(proc.stderr)
            if msg == "unknown error":
                diag = _run(cmd, capture_stdout=True, timeout_s=60.0)
                msg = _extract_error(diag.stderr, diag.stdout)
            raise RuntimeError(f"CLI failed (exit {proc.returncode}): {msg}")

    try:
        vp = _run([cli_exe, "--version"], timeout_s=30.0)
        if vp.returncode != 0:
            raise RuntimeError(
                f"--version failed: {_extract_error(vp.stderr, vp.stdout)}"
            )
        version = _extract_error(vp.stdout, vp.stderr)

        hp = _run([cli_exe, "--help"], timeout_s=30.0)
        has_no_resolvers = hp.returncode == 0 and "--no-resolvers" in (
            hp.stdout + hp.stderr
        )

        backend: str | None = None
        try:
            bp = _run([cli_exe, "--backend-info"], timeout_s=30.0)
            if bp.returncode == 0 and bp.stdout.strip():
                backend = _one_line(bp.stdout.splitlines()[0])
        except (OSError, subprocess.SubprocessError):
            pass

        sample_path, sample_is_ml = _pick_cli_ml_sample(cli_exe, batch_paths)
        base = [cli_exe, "--no-colors"]
        batch_count = len(batch_paths)
        word = "file" if batch_count == 1 else "files"
        one_label = "CLI 1 file (cold, ML)" if sample_is_ml else "CLI 1 file (cold)"
        specs: list[tuple[str, list[str], int]] = [
            (one_label, [*base, "--", str(sample_path)], 1),
            (
                f"CLI -r ({batch_count} {word})",
                [*base, "-r", "--", str(batch_dir)],
                batch_count,
            ),
        ]
        if has_no_resolvers:
            specs.append(
                (
                    f"CLI -r --no-resolvers ({batch_count} {word})",
                    [*base, "--no-resolvers", "-r", "--", str(batch_dir)],
                    batch_count,
                )
            )

        rows: list[dict[str, Any]] = []
        for label, cmd, count in specs:
            _exec(cmd)  # Warmup
            samples = _time_trials(lambda c=cmd: _exec(c), trials)
            rows.append(_row(label, samples, n_files=count))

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
            "reason": _one_line(str(exc)),
            "benchmarks": [],
        }


def _fmt_ms(val: float) -> str:
    """Format a millisecond duration with adaptive precision."""
    if val >= 100:
        return f"{val:.1f} ms"
    if val >= 1:
        return f"{val:.2f} ms"
    return f"{val:.3f} ms"


def _fmt_size(n_bytes: int) -> str:
    """Format byte size in MiB (or KiB for small synthetic batches)."""
    mib = n_bytes / 1_048_576
    if mib >= 0.1:
        return f"{mib:.1f} MiB"
    return f"{n_bytes / 1024:.0f} KiB"


def _fmt_throughput(fps: float | None) -> str:
    """Format throughput in files/s."""
    if fps is None:
        return "-"
    if fps < 1.0:
        return f"{fps:.2f} files/s"
    return f"{fps:,.0f} files/s"


def format_markdown(report: dict[str, Any]) -> str:
    """Render the benchmark report as copy-pasteable GitHub Markdown (pure ASCII)."""
    sys_info = report["system"]
    py_res = report["python"]
    cli_res = report["cli"]
    corpus = report["corpus"]

    cores = (
        f"{sys_info['logical_cores']} cores"
        if sys_info["logical_cores"]
        else "unknown cores"
    )
    cpu = str(sys_info["cpu"])
    sys_parts = [sys_info["os"], f"`{sys_info['arch']}`"]
    if (
        cpu.lower() not in _GENERIC_CPUS
        and cpu.lower() != str(sys_info["arch"]).lower()
    ):
        sys_parts.append(f"{cpu} ({cores})")
    else:
        sys_parts.append(cores)

    lines = [
        "### Magika Performance Benchmark",
        "",
        f"- **System:** {' | '.join(sys_parts)}",
    ]

    if py_res["status"] == "ok":
        types_s = (
            f", {py_res['content_types']} types" if py_res["content_types"] else ""
        )
        lines.append(
            f"- **Python:** `magika {py_res['magika_version']}` "
            f"(model `{py_res['model']}`{types_s}, Python {py_res['python_version']})"
        )
    else:
        lines.append(f"- **Python:** *{py_res['status']}* ({py_res['reason']})")

    if cli_res["status"] == "ok":
        backend_s = f" (backend `{cli_res['backend']}`)" if cli_res["backend"] else ""
        lines.append(f"- **CLI:** `{cli_res['version']}`{backend_s}")
    else:
        lines.append(f"- **CLI:** *{cli_res['status']}* ({cli_res['reason']})")

    file_word = "file" if corpus["batch_files"] == 1 else "files"
    trial_word = "trial" if report["trials"] == 1 else "trials"
    size_str = _fmt_size(corpus["batch_bytes"])
    fallback_note = (
        "; synthetic fallback, pass `--corpus` for real workloads"
        if corpus["synthetic"]
        else ""
    )
    lines.append(
        f"- **Corpus:** `{corpus['label']}` ({corpus['base_files']} base, "
        f"{corpus['batch_files']} batch {file_word}, {size_str}; "
        f"{report['trials']} {trial_word} + 1 warmup{fallback_note})"
    )

    rows = [*py_res.get("benchmarks", []), *cli_res.get("benchmarks", [])]
    if rows:
        lines += [
            "",
            "| Benchmark | Median | Trial Min-Max | Throughput |",
            "|---|---:|---:|---:|",
        ]
        for row in rows:
            suffix = "/file" if row.get("per_file") else ""
            med = f"**{_fmt_ms(row['median_ms'])}{suffix}**"
            rng = f"{_fmt_ms(row['min_ms'])}-{_fmt_ms(row['max_ms'])}{suffix}"
            tput = _fmt_throughput(row.get("files_per_sec"))
            lines.append(f"| {row['label']} | {med} | {rng} | {tput} |")
        lines += [
            "",
            "_Note: Python cold timings measure inside the interpreter; "
            "CLI timings include process spawn._",
        ]
    return "\n".join(lines)


def main(argv: Sequence[str] | None = None) -> int:
    """Parse CLI arguments, run selected benchmarks, and print Markdown or JSON."""
    parser = argparse.ArgumentParser(
        description="Speed benchmark for Magika (Python & CLI)."
    )
    parser.add_argument("--only", choices=("all", "python", "cli"), default="all")
    parser.add_argument("--cli", default=None, help="Path to magika CLI binary.")
    parser.add_argument("--corpus", default=None, help="Corpus directory.")
    parser.add_argument(
        "--batch-files", type=int, default=500, help="Batch file count."
    )
    parser.add_argument("--trials", type=int, default=5, help="Timed trials.")
    parser.add_argument("--json", action="store_true", help="Output JSON.")
    args = parser.parse_args(argv)

    if args.batch_files < 1 or args.trials < 1:
        parser.error("--batch-files and --trials must be >= 1")

    cli_exe: str | None = None
    if args.only in ("all", "cli"):
        cli_exe = resolve_cli_binary(args.cli)
        if args.cli is not None and not cli_exe:
            parser.error(f"CLI binary not found or not executable: {args.cli}")

    with tempfile.TemporaryDirectory(prefix="magika_bench_") as tmp:
        try:
            corpus_meta, batch_dir, batch_paths = _prepare_corpus(
                args.corpus, args.batch_files, Path(tmp)
            )
        except (FileNotFoundError, OSError, RuntimeError) as exc:
            parser.error(str(exc))

        if args.only in ("all", "python"):
            py_res = benchmark_python(batch_paths, args.trials)
        else:
            py_res = {"status": "skipped", "reason": "--only cli", "benchmarks": []}

        if args.only in ("all", "cli"):
            cli_res = benchmark_cli(cli_exe, batch_dir, batch_paths, args.trials)
        else:
            cli_res = {"status": "skipped", "reason": "--only python", "benchmarks": []}

    arch = platform.machine() or "unknown"
    report: dict[str, Any] = {
        "system": {
            "os": platform.platform(),
            "arch": arch,
            "cpu": _get_cpu_name() or arch,
            "logical_cores": os.cpu_count(),
        },
        "corpus": corpus_meta,
        "trials": args.trials,
        "python": py_res,
        "cli": cli_res,
    }
    print(json.dumps(report, indent=2) if args.json else format_markdown(report))
    has_ok = py_res["status"] == "ok" or cli_res["status"] == "ok"
    has_err = py_res["status"] == "error" or cli_res["status"] == "error"
    return 0 if (has_ok and not has_err) else 1


if __name__ == "__main__":
    raise SystemExit(main())
