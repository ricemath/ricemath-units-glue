//! The bulk call in C, the ctypes form and the compiled form: bits equal the core, a bad row,
//! unknown name, input kinds, no `NumPy`, and the interpreter lock.
//!
//! Each Python check runs a driver with `python3 -I`. A test prints SKIP and returns when
//! `python3` or the library it needs is missing.
#![cfg(test)]

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use ricemath_units_glue::UNITS;
use ricemath_units_glue::bulk::{BULK_FUNCTIONS, call_batch};
use ricemath_units_glue_capi::{
    rm_unitsglue_bulk_find, rm_unitsglue_bulk_shape, rm_unitsglue_call_batch,
};

const ROWS: usize = 300;

/// The input columns of a function of the table (test numbers; some rows are bad).
fn columns(function: usize) -> Vec<Vec<f64>> {
    let units = UNITS.len();
    let index = |i: usize| f64::from(u32::try_from(i % units).unwrap());
    let value: Vec<f64> = (0..ROWS)
        .map(|i| {
            if i == 7 {
                f64::NAN
            } else {
                f64::from(u32::try_from(i).unwrap()) * 0.37 - 50.0
            }
        })
        .collect();
    let spread: Vec<f64> = (0..ROWS)
        .map(|i| f64::from(u32::try_from(i % 5).unwrap()) * 0.1)
        .collect();
    let from: Vec<f64> = (0..ROWS).map(index).collect();
    let to: Vec<f64> = (0..ROWS).map(|i| index(i / 3)).collect();
    match function {
        0 => vec![value, from, to],
        1 => vec![value, spread, from, to],
        _ => vec![from],
    }
}

/// The result of the Rust core: output columns and the status.
fn core_result(function: usize) -> (Vec<Vec<f64>>, Vec<i32>) {
    let cols = columns(function);
    let refs: Vec<&[f64]> = cols.iter().map(Vec::as_slice).collect();
    let mut outs = vec![vec![0.0; ROWS]; BULK_FUNCTIONS[function].outputs.len()];
    let mut status = vec![-1; ROWS];
    let mut views: Vec<&mut [f64]> = outs.iter_mut().map(Vec::as_mut_slice).collect();
    call_batch(
        u32::try_from(function).unwrap(),
        &refs,
        &mut views,
        &mut status,
    )
    .unwrap();
    (outs, status)
}

/// The C call on the same columns.
fn c_result(function: usize) -> (Vec<Vec<f64>>, Vec<i32>, i32) {
    let cols = columns(function);
    let mut ptrs: Vec<*const f64> = cols.iter().map(Vec::as_ptr).collect();
    let lens: Vec<usize> = cols.iter().map(Vec::len).collect();
    let mut outs = vec![vec![0.0; ROWS]; BULK_FUNCTIONS[function].outputs.len()];
    let mut out_ptrs: Vec<*mut f64> = outs.iter_mut().map(Vec::as_mut_ptr).collect();
    let mut status = vec![-1; ROWS];
    // SAFETY: every pointer is valid for the length given; `outputs` and `status` are writable.
    let code = unsafe {
        rm_unitsglue_call_batch(
            u32::try_from(function).unwrap(),
            ROWS,
            ptrs.as_mut_ptr(),
            lens.as_ptr(),
            out_ptrs.as_mut_ptr(),
            status.as_mut_ptr(),
        )
    };
    (outs, status, code)
}

fn bits(columns: &[Vec<f64>]) -> Vec<Vec<u64>> {
    columns
        .iter()
        .map(|c| c.iter().map(|x| x.to_bits()).collect())
        .collect()
}

#[test]
fn c_bits_equal_core_for_every_function() {
    // Given every function of the table, when it runs through the C call, then the bits equal the core.
    for function in 0..BULK_FUNCTIONS.len() {
        let (want, want_status) = core_result(function);
        let (got, got_status, code) = c_result(function);
        assert_eq!(code, 0);
        assert_eq!(bits(&want), bits(&got), "function {function}");
        assert_eq!(want_status, got_status);
    }
}

#[test]
fn c_bad_row_has_nan_and_a_status() {
    // Given a column with one bad row (row 7 is NaN), when the C call runs, then that row has NaN
    // and a status that is not 0, and the other rows have the bits of the core.
    let (c, status, code) = c_result(0);
    assert_eq!(code, 0);
    assert!(c[0][7].is_nan());
    assert_ne!(status[7], 0);
    let (want, want_status) = core_result(0);
    for row in (0..ROWS).filter(|r| *r != 7 && want_status[*r] == 0) {
        assert_eq!(c[0][row].to_bits(), want[0][row].to_bits());
        assert_eq!(status[row], 0);
    }
}

/// The C lookup of a name.
fn find(name: &[u8]) -> i32 {
    // SAFETY: the pointer is valid for its length.
    unsafe { rm_unitsglue_bulk_find(name.as_ptr(), name.len()) }
}

/// Print a SKIP reason (the test then returns).
fn skip(reason: &str) {
    assert_ne!(
        std::env::var("RICEMATH_REPO_TESTS").as_deref(),
        Ok("1"),
        "{reason}"
    );
    let _ = writeln!(std::io::stderr(), "SKIP: {reason}");
}

#[test]
fn c_unknown_name_is_not_found_and_nothing_is_written() {
    // Given a name that is not in the table, when the C lookup runs, then it reports not found;
    // an unknown id, a wrong count and a wrong length are call errors that write nothing.
    assert_eq!(find(b"no_such_function"), -1);
    // SAFETY: a null name is allowed and gives -1.
    let null_name = unsafe { rm_unitsglue_bulk_find(core::ptr::null(), 0) };
    assert_eq!(null_name, -1);
    assert_eq!(find(b"convert"), 0);
    assert_eq!(rm_unitsglue_bulk_shape(0), 3 + 256);
    assert_eq!(rm_unitsglue_bulk_shape(99), -1);
    let (v, one) = ([1.0, 2.0, 3.0], [0.0]);
    let mut ptrs = [v.as_ptr(), one.as_ptr(), one.as_ptr()];
    let mut out = [42.0_f64; 3];
    let mut status = [-9_i32; 3];
    let mut out_ptrs = [out.as_mut_ptr()];
    let run = |function: u32,
               lens: [usize; 3],
               ptrs: &mut [*const f64; 3],
               outs: &mut [*mut f64; 1],
               s: &mut [i32; 3]| {
        // SAFETY: the pointers are valid for the lengths given, or the call stops first.
        unsafe {
            rm_unitsglue_call_batch(
                function,
                3,
                ptrs.as_mut_ptr(),
                lens.as_ptr(),
                outs.as_mut_ptr(),
                s.as_mut_ptr(),
            )
        }
    };
    assert_eq!(
        run(99, [3, 1, 1], &mut ptrs, &mut out_ptrs, &mut status),
        -1
    );
    assert_eq!(run(0, [3, 2, 1], &mut ptrs, &mut out_ptrs, &mut status), -4);
    assert_eq!(run(0, [2, 1, 1], &mut ptrs, &mut out_ptrs, &mut status), -4);
    assert_eq!(out, [42.0; 3]);
    assert_eq!(status, [-9; 3]);
}

#[test]
fn c_empty_column_and_length_one_input() {
    // Given zero rows, when the C call runs, then it succeeds; a length 1 input serves every row.
    let one = [0.0_f64];
    let mut ptrs = [one.as_ptr(), one.as_ptr(), one.as_ptr()];
    let lens = [0_usize, 1, 1];
    let mut outs = [core::ptr::null_mut::<f64>()];
    // SAFETY: zero rows: no column is read or written.
    let code = unsafe {
        rm_unitsglue_call_batch(
            0,
            0,
            ptrs.as_mut_ptr(),
            lens.as_ptr(),
            outs.as_mut_ptr(),
            core::ptr::null_mut(),
        )
    };
    assert_eq!(code, 0);
    let (_, status, code) = c_result(2);
    assert_eq!(code, 0);
    assert!(status.iter().all(|s| *s == 0));
}

// ---- Python forms ----

const DRIVER: &str = r#"
import array, sys, struct, threading, time
mode, package_dir = sys.argv[1], sys.argv[2]
sys.path.insert(0, package_dir)
if mode == "nonumpy":
    sys.modules["numpy"] = None
if mode == "kinds-nopandas":
    sys.modules["pandas"] = None
    mode = "kinds"
import pyrmathunitsglue as p
D = lambda xs: array.array("d", xs)
if mode == "batch":
    name = sys.stdin.readline().strip()
    cols = [D(float(x) for x in line.split()) for line in sys.stdin if line.strip()]
    n_out = p.bulk_shape(name)[2]
    rows = max(len(c) for c in cols if len(c) != 1)
    outs = [D([0.0] * rows) for _ in range(n_out)]
    status = array.array("i", [-1] * rows)
    p.call_batch(name, cols, outs, status)
    for o in outs:
        print(" ".join(format(struct.unpack("<Q", struct.pack("<d", x))[0], "x") for x in o))
    print(" ".join(str(s) for s in status))
elif mode == "nonumpy":
    o, s = D([0.0] * 3), array.array("i", [-1] * 3)
    p.call_batch("convert", [D([1.0, 2.0, 3.0]), D([0.0]), D([0.0])], [o], s)
    assert list(s) == [0, 0, 0], list(s)
    try:
        p.call_array("convert", [[1.0], [0.0], [0.0]])
    except ImportError as error:
        assert "pyrmathunitsglue[numpy]" in str(error), str(error)
    else:
        raise SystemExit("no ImportError")
    print("OK")
elif mode == "kinds":
    import numpy as np
    values = [1.5, -2.0, 10.0]
    kinds = [list, np.array]
    try:
        import pandas as pd
        kinds.append(pd.Series)
    except ImportError:
        print("NOPANDAS")
    results = []
    for kind in kinds:
        cols = [kind(values), kind([0.0] * 3), kind([0.0] * 3)]
        outs, status = p.call_array("convert", cols)
        results.append(([o.tobytes() for o in outs], status.tobytes()))
    assert all(r == results[0] for r in results), "kinds differ"
    print("EQUAL", len(kinds))
elif mode == "unknown":
    o, s = D([42.0] * 2), array.array("i", [-9] * 2)
    for call in (
        lambda: p.call_batch("no_such_function", [D([1.0])], [o], s),
        lambda: p.bulk_shape("no_such_function"),
        lambda: p.call_array("no_such_function", [[1.0]]),
    ):
        try:
            call()
        except ValueError:
            pass
        else:
            raise SystemExit("no error")
    assert list(o) == [42.0, 42.0] and list(s) == [-9, -9]
    print("OK")
elif mode == "gil":
    ticks = [0]
    stop = [False]
    def spin():
        while not stop[0]:
            ticks[0] += 1
    thread = threading.Thread(target=spin)
    thread.start()
    time.sleep(0.05)
    n = 3_000_000
    value, out, s = D([1.5]) * n, D([0.0]) * n, array.array("i", [0]) * n
    before = ticks[0]
    p.call_batch("convert", [value, D([0.0]), D([0.0])], [out], s)
    after = ticks[0]
    stop[0] = True
    thread.join()
    assert after - before > 1000, (before, after)
    print("OK", after - before)
"#;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .to_path_buf()
}

fn have_python() -> bool {
    let ok = Command::new("python3").arg("--version").output().is_ok();
    if !ok {
        skip("python3 cannot start");
    }
    ok
}

/// The C library, built by cargo now (the path comes from the build messages).
fn c_library() -> Option<PathBuf> {
    // The build script gives the host and the target (cargo does not give them to a test).
    if let (Some(host), Some(target)) =
        (option_env!("RM_BUILD_HOST"), option_env!("RM_BUILD_TARGET"))
    {
        if target != host {
            skip("Python runs on the build host, not the emulated test target");
            return None;
        }
    }
    let built = Command::new("cargo")
        .args([
            "build",
            "--offline",
            "--locked",
            "--message-format=json",
            "-p",
            "ricemath-units-glue-capi",
        ])
        .current_dir(root())
        .output()
        .ok()?;
    let text = String::from_utf8_lossy(&built.stdout).into_owned();
    let library_name = format!(
        "{}ricemath_units_glue_capi.{}",
        std::env::consts::DLL_PREFIX,
        std::env::consts::DLL_EXTENSION
    );
    let found = text.lines().rev().find_map(|line| {
        let end = line.find(&library_name)? + library_name.len();
        let start = line.get(..end)?.rfind('"')? + 1;
        let path = PathBuf::from(line.get(start..end)?);
        (path.file_name()?.to_str()? == library_name && path.is_file()).then_some(path)
    });
    if found.is_none() {
        skip("the C library did not build");
    }
    found
}

/// The package directory of a form: the repository `python/` (ctypes) or a copy with the compiled
/// module (compiled).
fn package_dir(compiled: bool, tag: &str) -> Option<PathBuf> {
    if !compiled {
        return Some(root().join("python"));
    }
    let manifest = root().join("python/pyo3/Cargo.toml");
    let built = Command::new("cargo")
        .args(["build", "--offline", "--locked", "--manifest-path"])
        .arg(&manifest)
        .output()
        .ok()?;
    if !built.status.success() {
        skip("the compiled module did not build");
        return None;
    }
    let module = root().join("python/pyo3/target/debug/lib_native_pyo3.so");
    let dir = std::env::temp_dir().join(format!("bulk-bindings-{}-{tag}", std::process::id()));
    let package = dir.join("pyrmathunitsglue");
    std::fs::create_dir_all(&package).ok()?;
    for entry in std::fs::read_dir(root().join("python/pyrmathunitsglue")).ok()? {
        let path = entry.ok()?.path();
        if path.is_file() {
            std::fs::copy(&path, package.join(path.file_name()?)).ok()?;
        }
    }
    std::fs::copy(module, package.join("_native_pyo3.abi3.so")).ok()?;
    Some(dir)
}

/// Run the driver; return its stdout, or None on SKIP.
fn drive(mode: &str, compiled: bool, input: &str) -> Option<String> {
    if !have_python() {
        return None;
    }
    let lib = c_library()?;
    let dir = package_dir(compiled, mode)?;
    let mut child = Command::new("python3")
        .args(["-I", "-c", DRIVER, mode])
        .arg(&dir)
        .env("RICEMATH_UNITS_GLUE_LIB", lib)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();
    let output = child.wait_with_output().unwrap();
    if compiled {
        let _ = std::fs::remove_dir_all(&dir);
    }
    assert!(
        output.status.success(),
        "{mode} compiled={compiled}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    Some(String::from_utf8(output.stdout).unwrap())
}

fn batch_input(function: usize) -> String {
    let mut text = format!("{}\n", BULK_FUNCTIONS[function].name);
    for column in columns(function) {
        let line: Vec<String> = column.iter().map(|x| format!("{x:?}")).collect();
        text.push_str(&line.join(" "));
        text.push('\n');
    }
    text
}

/// The expected driver output of the core.
fn batch_expected(function: usize) -> String {
    let (outs, status) = core_result(function);
    let mut lines: Vec<String> = outs
        .iter()
        .map(|o| {
            o.iter()
                .map(|x| format!("{:x}", x.to_bits()))
                .collect::<Vec<_>>()
                .join(" ")
        })
        .collect();
    lines.push(
        status
            .iter()
            .map(i32::to_string)
            .collect::<Vec<_>>()
            .join(" "),
    );
    lines.join("\n") + "\n"
}

fn bits_equal_in_python(compiled: bool) {
    for function in 0..BULK_FUNCTIONS.len() {
        let Some(got) = drive("batch", compiled, &batch_input(function)) else {
            return;
        };
        assert_eq!(
            got,
            batch_expected(function),
            "function {function} compiled={compiled}"
        );
    }
}

#[test]
fn ctypes_form_bits_equal_core_and_bad_row_has_nan() {
    // Given every function and a bad row, when the ctypes form runs, then the bits equal the core
    // (the bad row 7 has NaN and a status that is not 0).
    bits_equal_in_python(false);
    assert!(core_result(0).1[7] != 0);
}

#[test]
fn compiled_form_bits_equal_core_and_bad_row_has_nan() {
    // Given every function and a bad row, when the compiled form runs, then the bits equal the core.
    bits_equal_in_python(true);
}

#[test]
fn no_numpy_call_batch_works_and_call_array_names_the_extra() {
    // Given Python without NumPy, when call_batch runs on array.array data, then it works, and
    // call_array gives an ImportError that names the extra.
    for compiled in [false, true] {
        if let Some(out) = drive("nonumpy", compiled, "") {
            assert_eq!(out.trim(), "OK");
        }
    }
}

#[test]
fn input_kinds_give_equal_arrays_and_status() {
    // Given a list, a NumPy array and a pandas column with the same values, when call_array runs,
    // then the arrays and the status are equal (pandas is skipped when it is not installed).
    for compiled in [false, true] {
        let Some(out) = drive("kinds", compiled, "") else {
            return;
        };
        assert!(
            matches!(out.trim(), "EQUAL 3" | "NOPANDAS\nEQUAL 2"),
            "unexpected output: {out}"
        );
    }
}

#[test]
fn input_kinds_work_without_pandas() {
    // Given Python without pandas, when both bindings convert lists and NumPy arrays,
    // then both input kinds give equal arrays and status without requiring pandas.
    for compiled in [false, true] {
        let Some(out) = drive("kinds-nopandas", compiled, "") else {
            return;
        };
        assert_eq!(out.trim(), "NOPANDAS\nEQUAL 2");
    }
}

#[test]
fn python_unknown_name_raises_and_writes_nothing() {
    // Given a name that is not in the table, when call_batch or call_array runs, then Python
    // raises ValueError and nothing is written.
    for compiled in [false, true] {
        if let Some(out) = drive("unknown", compiled, "") {
            assert_eq!(out.trim(), "OK");
        }
    }
}

#[test]
fn lock_is_released_during_a_long_call() {
    // Given a long call from one Python thread, when another thread runs, then it is not blocked.
    for compiled in [false, true] {
        if let Some(out) = drive("gil", compiled, "") {
            assert!(out.starts_with("OK"), "{out}");
        }
    }
}
