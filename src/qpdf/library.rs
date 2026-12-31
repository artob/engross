// This is free and unencumbered software released into the public domain.

//! Runs qpdf's jobs with qpdf's library, which the `qpdf` crate builds from
//! the sources that it bundles, in place of the `qpdf` program: the job API
//! (`qpdfjob-c.h`) takes the program's arguments, and does what the program
//! does with them, and the logger API (`qpdflogger-c.h`) collects what it
//! would write to stdout and stderr. The crate binds neither, but the
//! library that it builds has both.

use crate::Error;
use std::{
    ffi::{OsStr, c_char, c_int, c_void},
    io, ptr, slice,
};
use tracing::debug;

#[repr(C)]
struct Job {
    _private: [u8; 0],
}

#[repr(C)]
struct Logger {
    _private: [u8; 0],
}

/// Where a logger writes, `qpdf_log_dest_e` in `qpdflogger-c.h`: nowhere,
/// or to a function of the caller's.
type Destination = c_int;
const DISCARD: Destination = 3;
const CUSTOM: Destination = 4;

type LogFn = unsafe extern "C" fn(data: *const c_char, len: usize, udata: *mut c_void) -> c_int;

unsafe extern "C" {
    fn qpdfjob_init() -> *mut Job;
    fn qpdfjob_cleanup(job: *mut *mut Job);
    fn qpdfjob_set_logger(job: *mut Job, logger: *mut Logger);
    #[cfg(not(windows))]
    fn qpdfjob_initialize_from_argv(job: *mut Job, argv: *const *const c_char) -> c_int;
    #[cfg(windows)]
    fn qpdfjob_initialize_from_wide_argv(job: *mut Job, argv: *const *const u16) -> c_int;
    fn qpdfjob_run(job: *mut Job) -> c_int;

    fn qpdflogger_create() -> *mut Logger;
    fn qpdflogger_cleanup(logger: *mut *mut Logger);
    fn qpdflogger_set_info(
        logger: *mut Logger,
        destination: Destination,
        log: Option<LogFn>,
        udata: *mut c_void,
    );
    fn qpdflogger_set_warn(
        logger: *mut Logger,
        destination: Destination,
        log: Option<LogFn>,
        udata: *mut c_void,
    );
    fn qpdflogger_set_error(
        logger: *mut Logger,
        destination: Destination,
        log: Option<LogFn>,
        udata: *mut c_void,
    );
}

/// Appends what qpdf logs to the buffer that `udata` points to.
unsafe extern "C" fn append(data: *const c_char, len: usize, udata: *mut c_void) -> c_int {
    if len > 0 && !data.is_null() {
        // SAFETY: `udata` is the buffer that `run` gave the logger, which
        // outlives the job, and qpdf gives `len` bytes at `data`.
        let buffer = unsafe { &mut *udata.cast::<Vec<u8>>() };
        buffer.extend_from_slice(unsafe { slice::from_raw_parts(data.cast::<u8>(), len) });
    }
    0
}

/// Runs qpdf with the arguments `args`, as the `qpdf` program takes them,
/// and returns what it would write to stdout. Fails if it reports an error
/// or a warning, with what it would write to stderr.
pub(super) fn run(args: &[&OsStr]) -> Result<Vec<u8>, Error> {
    debug!(
        "Running qpdf {} with {args:?}...",
        qpdf::QPdf::library_version()
    );
    let mut argv = vec![OsStr::new("qpdf")];
    argv.extend_from_slice(args);
    let argv = Argv::new(&argv)?;

    let (mut stdout, mut stderr) = (Vec::<u8>::new(), Vec::<u8>::new());
    let status;
    // SAFETY: the job and the logger are made, used, and cleaned up here;
    // the logger writes into `stdout` and `stderr` only until it's told to
    // discard what it's given, before they go out of scope; and `argv`
    // holds the arguments, ending in a null pointer, for as long as the job
    // reads them.
    unsafe {
        let mut job = qpdfjob_init();
        let mut logger = qpdflogger_create();
        let out = (&raw mut stdout).cast::<c_void>();
        let err = (&raw mut stderr).cast::<c_void>();
        qpdflogger_set_info(logger, CUSTOM, Some(append), out);
        qpdflogger_set_warn(logger, CUSTOM, Some(append), err);
        qpdflogger_set_error(logger, CUSTOM, Some(append), err);
        qpdfjob_set_logger(job, logger);

        status = match argv.initialize(job) {
            0 => qpdfjob_run(job),
            status => status,
        };

        qpdflogger_set_info(logger, DISCARD, None, ptr::null_mut());
        qpdflogger_set_warn(logger, DISCARD, None, ptr::null_mut());
        qpdflogger_set_error(logger, DISCARD, None, ptr::null_mut());
        qpdfjob_cleanup(&raw mut job);
        qpdflogger_cleanup(&raw mut logger);
    }

    if status != 0 {
        return Err(Error::Failed {
            program: "qpdf",
            log: String::from_utf8_lossy(&stderr).trim_end().into(),
        });
    }
    Ok(stdout)
}

/// Arguments for qpdf's job API, as C strings, and a null-terminated array
/// of pointers to them.
#[cfg(not(windows))]
struct Argv {
    _strings: Vec<std::ffi::CString>,
    pointers: Vec<*const c_char>,
}

#[cfg(not(windows))]
impl Argv {
    fn new(args: &[&OsStr]) -> Result<Self, Error> {
        let strings = args
            .iter()
            .map(|arg| std::ffi::CString::new(arg.as_encoded_bytes()))
            .collect::<Result<Vec<_>, _>>()
            .map_err(|error| Error::Run {
                program: "qpdf",
                source: io::Error::new(io::ErrorKind::InvalidInput, error),
            })?;
        let mut pointers: Vec<*const c_char> = strings.iter().map(|arg| arg.as_ptr()).collect();
        pointers.push(ptr::null());
        Ok(Self {
            _strings: strings,
            pointers,
        })
    }

    /// Initializes the job from the arguments.
    unsafe fn initialize(&self, job: *mut Job) -> c_int {
        unsafe { qpdfjob_initialize_from_argv(job, self.pointers.as_ptr()) }
    }
}

/// Arguments for qpdf's job API, as wide strings, as Windows has them, and
/// a null-terminated array of pointers to them.
#[cfg(windows)]
struct Argv {
    _strings: Vec<Vec<u16>>,
    pointers: Vec<*const u16>,
}

#[cfg(windows)]
impl Argv {
    fn new(args: &[&OsStr]) -> Result<Self, Error> {
        use std::os::windows::ffi::OsStrExt;
        let strings: Vec<Vec<u16>> = args
            .iter()
            .map(|arg| arg.encode_wide().chain([0]).collect::<Vec<u16>>())
            .collect();
        if strings.iter().any(|arg| arg[..arg.len() - 1].contains(&0)) {
            return Err(Error::Run {
                program: "qpdf",
                source: io::Error::new(io::ErrorKind::InvalidInput, "nul in an argument"),
            });
        }
        let mut pointers: Vec<*const u16> = strings.iter().map(|arg| arg.as_ptr()).collect();
        pointers.push(ptr::null());
        Ok(Self {
            _strings: strings,
            pointers,
        })
    }

    /// Initializes the job from the arguments.
    unsafe fn initialize(&self, job: *mut Job) -> c_int {
        unsafe { qpdfjob_initialize_from_wide_argv(job, self.pointers.as_ptr()) }
    }
}
