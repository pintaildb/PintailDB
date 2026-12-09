//! The loader of PintailDB's extensions: it checks a `.pintaildb_extension` file's footer, opens the library, calls
//! its entry point with the host's function table ([`HostApi`]), and turns what the extension registers into the
//! engine's own user-defined functions, copy functions, replacement scans and settings.
//!
//! `LOAD` runs in `pintaildb-main`, which gives the loader a [`Registrar`] of the database being loaded into. A loaded
//! library is never unloaded. [`load_static`] runs the entry point of an extension linked into PintailDB itself, so
//! that a compiled-in extension registers through the same ABI as a loaded one.
//!
//! `unsafe` in this crate is the FFI boundary only (CLAUDE.md §3): opening the library, calling through the ABI's
//! function pointers, and turning the pointers that cross the ABI into safe types.

mod files;
mod vector;
mod wrap;

use parking_lot::Mutex;
use pintaildb_common::types::LogicalType;
use pintaildb_common::value::Value;
use pintaildb_common::{Error, ErrorKind, Result};
use pintaildb_core::function::udf::{
    ScalarUdfOverload, ScalarUdfSet, TableUdfOverload, TableUdfSet, UserCopyFunction, UserFunctions,
    user_aggregate_function,
};
use pintaildb_core::planner::binder::{Replacement, ReplacementScan};
use pintaildb_extension::host::{ErrorSlot, report};
use pintaildb_extension::types::texts;
use pintaildb_extension_abi::footer::{FOOTER_SIZE, Footer};
use pintaildb_extension_abi::{
    ABI_VERSION, ExtensionInfo, ExtensionInitFn, HostApi, PtAggregateFunction, PtCopyFunction, PtError,
    PtReplacement, PtReplacementScan, PtScalarFunction, PtSetting, PtStr, PtTableFunction, PtVector,
    replacement_result, scalar_flags, setting_flags, split_abi_version, table_flags,
};
use std::collections::HashMap;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};
use wrap::{ExtAggregate, ExtCopy, ExtCopyTo, ExtData, ExtPtr, ExtScalar, ExtTable, TableCallbacks};

pub use pintaildb_extension_abi::footer;

/// The suffix of an extension file's name.
pub const FILE_SUFFIX: &str = ".pintaildb_extension";

/// A setting an extension adds.
#[derive(Debug, Clone)]
pub struct ExtensionSetting {
    pub name: String,
    pub description: String,
    /// the value it starts with, whose type is the setting's
    pub default_value: Value,
    /// a SET without a scope sets it for the database
    pub global_default: bool,
}

/// Where an extension's registrations go: the functions of the database it is loaded into, and what adds a
/// replacement scan or a setting to it.
pub struct Registrar {
    pub functions: Arc<UserFunctions>,
    pub add_replacement_scan: Box<dyn Fn(ReplacementScan) + Send + Sync>,
    pub add_setting: Box<dyn Fn(ExtensionSetting) -> Result<()> + Send + Sync>,
}

/// An extension that was loaded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoadedExtension {
    pub name: String,
    pub version: String,
    /// the file it was loaded from; none for one linked into PintailDB
    pub path: Option<PathBuf>,
}

/// Runs a host function for the extension: a panic is the `default` result, never an unwind into the extension.
pub(crate) fn guarded<T>(default: T, f: impl FnOnce() -> T) -> T {
    catch_unwind(AssertUnwindSafe(f)).unwrap_or(default)
}

/// The text of a view the extension gives.
///
/// # Safety
///
/// `text` views `len` readable bytes (or is null with 0) for the call.
pub(crate) unsafe fn text(text: PtStr) -> String {
    if text.ptr.is_null() || text.len == 0 {
        return String::new();
    }
    // SAFETY: the caller's promise.
    String::from_utf8_lossy(unsafe { std::slice::from_raw_parts(text.ptr, text.len as usize) }).into_owned()
}

fn io_error(message: String) -> Error {
    Error::new(ErrorKind::Io, message)
}

// ----------------------------------------------------------------------------------------------------------------
// The file
// ----------------------------------------------------------------------------------------------------------------

/// Reads and checks the footer of the file at `path`: that it is an extension, for this ABI and platform, and
/// signed unless `allow_unsigned`. No code of the file runs.
pub fn check_file(path: &Path, allow_unsigned: bool) -> Result<Footer> {
    use std::io::{Read, Seek, SeekFrom};
    let shown = path.display();
    let mut file = std::fs::File::open(path)
        .map_err(|e| io_error(format!("Extension \"{shown}\" not found: {e}")))?;
    let size = file
        .metadata()
        .map_err(|e| io_error(format!("Extension \"{shown}\" could not be read: {e}")))?
        .len();
    let mut bytes = vec![0u8; FOOTER_SIZE.min(size as usize)];
    file.seek(SeekFrom::End(-(bytes.len() as i64)))
        .and_then(|_| file.read_exact(&mut bytes))
        .map_err(|e| io_error(format!("Extension \"{shown}\" could not be read: {e}")))?;
    let footer = Footer::decode(&bytes)
        .map_err(|why| io_error(format!("Extension \"{shown}\" could not be loaded: {why}")))?;
    let (major, minor) = split_abi_version(footer.abi_version);
    if !pintaildb_extension_abi::compatible(ABI_VERSION, footer.abi_version) {
        let (host_major, host_minor) = split_abi_version(ABI_VERSION);
        return Err(io_error(format!(
            "Extension \"{shown}\" could not be loaded: it was built for the extension ABI {major}.{minor}, \
             but this PintailDB loads extensions of ABI {host_major}.0 to {host_major}.{host_minor}"
        )));
    }
    let platform = pintaildb_extension_abi::platform();
    if footer.platform != platform {
        return Err(io_error(format!(
            "Extension \"{shown}\" could not be loaded: it was built for the platform '{}', \
             but this PintailDB loads extensions built for '{platform}'",
            footer.platform
        )));
    }
    if footer.is_unsigned() && !allow_unsigned {
        return Err(Error::new(
            ErrorKind::Io,
            format!(
                "Extension \"{shown}\" could not be loaded because its signature is either missing or invalid and \
                 unsigned extensions are disabled by configuration (allow_unsigned_extensions)"
            ),
        ));
    }
    if !footer.is_unsigned() {
        return Err(io_error(format!(
            "Extension \"{shown}\" could not be loaded: it is signed, and this PintailDB does not check signatures yet"
        )));
    }
    Ok(footer)
}

/// Writes `output`: the shared library at `library` with the footer of the extension `name` at `version` for this
/// platform and ABI appended.
pub fn pack(library: &Path, output: &Path, name: &str, version: &str) -> Result<()> {
    let footer = Footer::new(name, version)
        .encode()
        .map_err(|why| Error::new(ErrorKind::InvalidInput, why))?;
    let mut bytes = std::fs::read(library)
        .map_err(|e| io_error(format!("could not read \"{}\": {e}", library.display())))?;
    bytes.extend_from_slice(&footer);
    std::fs::write(output, bytes).map_err(|e| io_error(format!("could not write \"{}\": {e}", output.display())))
}

// ----------------------------------------------------------------------------------------------------------------
// Loading
// ----------------------------------------------------------------------------------------------------------------

/// The libraries opened, by canonical path: never closed.
fn libraries() -> &'static Mutex<HashMap<PathBuf, ExtensionInitFn>> {
    static LIBRARIES: OnceLock<Mutex<HashMap<PathBuf, ExtensionInitFn>>> = OnceLock::new();
    LIBRARIES.get_or_init(Default::default)
}

/// Loads the extension in the file at `path` into the database of `registrar`, after [`check_file`].
pub fn load(path: &Path, registrar: &Registrar, allow_unsigned: bool) -> Result<LoadedExtension> {
    let footer = check_file(path, allow_unsigned)?;
    let shown = path.display().to_string();
    let canonical = path
        .canonicalize()
        .map_err(|e| io_error(format!("Extension \"{shown}\" not found: {e}")))?;
    let entry = {
        let mut libraries = libraries().lock();
        match libraries.get(&canonical) {
            Some(entry) => *entry,
            None => {
                // SAFETY: opening the library runs its initializers: the footer said it is a PintailDB extension for
                // this platform and ABI, and loading it is what `LOAD` (with unsigned extensions allowed) asks for.
                let library = unsafe { libloading::Library::new(&canonical) }
                    .map_err(|e| io_error(format!("Extension \"{shown}\" could not be loaded: {e}")))?;
                // SAFETY: the entry point an extension exports has this signature (the ABI).
                let entry: ExtensionInitFn = unsafe {
                    *library
                        .get::<ExtensionInitFn>(pintaildb_extension_abi::ENTRY_POINT.as_bytes())
                        .map_err(|e| {
                            io_error(format!(
                                "Extension \"{shown}\" could not be loaded: it has no entry point {}: {e}",
                                pintaildb_extension_abi::ENTRY_POINT
                            ))
                        })?
                };
                // a library is never unloaded: its functions stay registered
                std::mem::forget(library);
                libraries.insert(canonical.clone(), entry);
                entry
            }
        }
    };
    let loaded = run_entry(entry, registrar, &shown, Some(&footer.name))?;
    if loaded.name != footer.name {
        return Err(io_error(format!(
            "Extension \"{shown}\" could not be loaded: its footer names \"{}\", its code \"{}\"",
            footer.name, loaded.name
        )));
    }
    Ok(LoadedExtension {
        path: Some(canonical),
        ..loaded
    })
}

/// Runs the entry point of an extension linked into PintailDB (`pintaildb_extension::static_extension!`).
pub fn load_static(entry: ExtensionInitFn, registrar: &Registrar) -> Result<LoadedExtension> {
    run_entry(entry, registrar, "(compiled in)", None)
}

/// What the registering functions reach through `ExtensionInfo::context`.
struct RegisterContext<'a> {
    registrar: &'a Registrar,
    /// the name the file's footer gives, which the code's must be before it registers anything
    expected_name: Option<&'a str>,
}

fn run_entry(
    entry: ExtensionInitFn,
    registrar: &Registrar,
    shown: &str,
    expected_name: Option<&str>,
) -> Result<LoadedExtension> {
    let mut context = RegisterContext {
        registrar,
        expected_name,
    };
    let mut slot = ErrorSlot::default();
    let mut info = ExtensionInfo {
        size: size_of::<ExtensionInfo>() as u64,
        context: std::ptr::from_mut(&mut context).cast(),
        error: slot.sink(),
        abi_version: 0,
        reserved: 0,
        name: PtStr::EMPTY,
        version: PtStr::EMPTY,
    };
    // SAFETY: the extension's entry point, called as the ABI says, with the host's table (which lives for the
    // process) and an info that lives for the call.
    let ok = guarded(false, || unsafe { entry(&HOST_API.0, &mut info) });
    if !ok {
        let error = slot.take("its entry point failed");
        return Err(Error::new(
            error.kind,
            format!("Extension \"{shown}\" could not be loaded: {}", error.message),
        ));
    }
    if !pintaildb_extension_abi::compatible(ABI_VERSION, info.abi_version) {
        let (major, minor) = split_abi_version(info.abi_version);
        return Err(io_error(format!(
            "Extension \"{shown}\" could not be loaded: its code is of the extension ABI {major}.{minor}"
        )));
    }
    // SAFETY: the extension's name and version live as long as its library, which is never unloaded.
    let (name, version) = unsafe { (text(info.name), text(info.version)) };
    Ok(LoadedExtension {
        name,
        version,
        path: None,
    })
}

// ----------------------------------------------------------------------------------------------------------------
// Registering
// ----------------------------------------------------------------------------------------------------------------

/// Runs a registering function: the registrar of the entry point that runs, and the definition the extension gives;
/// an error lands in the info's error. `f` first wraps the extension's data in an [`ExtData`], which frees it when the
/// registration fails, as the ABI says.
///
/// # Safety
///
/// `info` and `definition` are what the extension passes during its entry point.
unsafe fn register<T>(
    info: *mut ExtensionInfo,
    definition: *const T,
    f: impl FnOnce(&Registrar, &T) -> Result<()>,
) -> bool {
    // SAFETY: the caller's promise.
    let (Some(info), Some(definition)) = (unsafe { info.as_mut() }, unsafe { definition.as_ref() }) else {
        return false;
    };
    // SAFETY: the context is the `RegisterContext` of the entry point that runs (`run_entry`).
    let Some(context) = (unsafe { info.context.cast::<RegisterContext<'_>>().as_ref() }) else {
        return false;
    };
    if let Some(expected) = context.expected_name {
        // SAFETY: the extension's name, which it set before its init ran, lives as long as its library.
        let name = unsafe { text(info.name) };
        if name != expected {
            let error = Error::new(
                ErrorKind::Io,
                format!("its footer names \"{expected}\", its code \"{name}\""),
            );
            // SAFETY: the info's error is the host's own sink.
            unsafe { report(&info.error, &error) };
            return false;
        }
    }
    let result = catch_unwind(AssertUnwindSafe(|| f(context.registrar, definition))).unwrap_or_else(|_| {
        Err(Error::new(ErrorKind::Internal, "registering what the extension gave panicked"))
    });
    match result {
        Ok(()) => true,
        Err(error) => {
            // SAFETY: the info's error is the host's own sink.
            unsafe { report(&info.error, &error) };
            false
        }
    }
}

fn required<T>(callback: Option<T>, what: &str) -> Result<T> {
    callback.ok_or_else(|| Error::new(ErrorKind::InvalidInput, format!("the extension gave no {what}")))
}

/// The types of an array the extension gives.
///
/// # Safety
///
/// `types` points to `count` valid types (or is null with 0).
unsafe fn types(types: *const pintaildb_extension_abi::PtType, count: u64) -> Result<Vec<LogicalType>> {
    // SAFETY: the caller's promise.
    unsafe { pintaildb_extension::types::logical_types(types, count) }
}

unsafe extern "C" fn register_scalar(info: *mut ExtensionInfo, function: *const PtScalarFunction) -> bool {
    // SAFETY: the extension's info and definition, during its entry point.
    unsafe {
        register(
            info,
            function,
            |registrar, f| {
                let data = Arc::new(ExtData {
                    data: ExtPtr(f.data),
                    destroy: f.destroy,
                });
                let name = text(f.name);
                let arguments = types(f.arguments, f.argument_count)?;
                let varargs = if f.varargs.is_null() {
                    None
                } else {
                    Some(vector::logical_type_of(f.varargs)?)
                };
                let return_type = vector::logical_type_of(f.return_type)?;
                let execute = required(f.execute, "execute")?;
                let function = ExtScalar {
                    data,
                    bind: f.bind,
                    execute,
                    destroy_bound: f.destroy_bound,
                };
                registrar.functions.register_scalar(ScalarUdfSet {
                    name: name.clone(),
                    functions: vec![ScalarUdfOverload {
                        name,
                        arguments,
                        varargs,
                        return_type,
                        special_handling: f.flags & scalar_flags::SPECIAL_NULL_HANDLING != 0,
                        volatile: f.flags & scalar_flags::VOLATILE != 0,
                        function: Arc::new(function),
                    }],
                })
            },
        )
    }
}

/// The engine's overload of a table function the extension gives.
///
/// # Safety
///
/// `f` is the extension's valid definition, during its entry point.
unsafe fn table_overload(f: &PtTableFunction) -> Result<TableUdfOverload> {
    let data = Arc::new(ExtData {
        data: ExtPtr(f.data),
        destroy: f.destroy,
    });
    // SAFETY: the caller's promise.
    let (name, arguments, named_names, named_types) = unsafe {
        (
            text(f.name),
            types(f.arguments, f.argument_count)?,
            texts(f.named_names, f.named_count),
            types(f.named_types, f.named_count)?,
        )
    };
    let callbacks = TableCallbacks {
        bind: required(f.bind, "bind")?,
        init: required(f.init, "init")?,
        next: required(f.next, "next")?,
        destroy_run: f.destroy_run,
        destroy_bound: f.destroy_bound,
    };
    Ok(TableUdfOverload {
        name,
        arguments,
        named_parameters: named_names.into_iter().zip(named_types).collect(),
        projection_pushdown: f.flags & table_flags::PROJECTION_PUSHDOWN != 0,
        function: Arc::new(ExtTable { data, callbacks
        }),
    })
}

unsafe extern "C" fn register_table(info: *mut ExtensionInfo, function: *const PtTableFunction) -> bool {
    // SAFETY: the extension's info and definition, during its entry point.
    unsafe {
        register(
            info,
            function,
            |registrar, f| {
                let overload = table_overload(f)?;
                registrar.functions.register_table(TableUdfSet {
                    name: overload.name.clone(),
                    functions: vec![Arc::new(overload)],
                })
            },
        )
    }
}

unsafe extern "C" fn register_aggregate(info: *mut ExtensionInfo, function: *const PtAggregateFunction) -> bool {
    // SAFETY: the extension's info and definition, during its entry point.
    unsafe {
        register(
            info,
            function,
            |registrar, f| {
                let data = Arc::new(ExtData {
                    data: ExtPtr(f.data),
                    destroy: f.destroy,
                });
                let name = text(f.name);
                let arguments = types(f.arguments, f.argument_count)?;
                let return_type = vector::logical_type_of(f.return_type)?;
                let aggregate = ExtAggregate {
                    data,
                    state_new: required(f.state_new, "state_new")?,
                    state_destroy: required(f.state_destroy, "state_destroy")?,
                    update: required(f.update, "update")?,
                    combine: required(f.combine, "combine")?,
                    finalize: required(f.finalize, "finalize")?,
                };
                registrar
                    .functions
                    .add_aggregate_overload(user_aggregate_function(name, arguments, return_type, Arc::new(aggregate)))
            },
        )
    }
}

unsafe extern "C" fn register_copy(info: *mut ExtensionInfo, function: *const PtCopyFunction) -> bool {
    // SAFETY: the extension's info and definition, during its entry point.
    unsafe {
        register(
            info,
            function,
            |registrar, f| {
                let data = Arc::new(ExtData {
                    data: ExtPtr(f.data),
                    destroy: f.destroy,
                });
                let name = text(f.name);
                let copy_to = match f.to_bind {
                    None => None,
                    Some(bind) => Some(Arc::new(ExtCopy(Arc::new(ExtCopyTo {
                        data,
                        bind,
                        init: required(f.to_init, "to_init")?,
                        sink: required(f.to_sink, "to_sink")?,
                        finalize: required(f.to_finalize, "to_finalize")?,
                        destroy_sink: f.to_destroy_sink,
                        destroy_bound: f.to_destroy_bound,
                    })))
                        as Arc<dyn pintaildb_core::function::udf::CopyToUdf>),
                };
                let copy_from = match f.copy_from.as_ref() {
                    None => None,
                    Some(table) => Some(Arc::new(table_overload(table)?)),
                };
                registrar.functions.register_copy(UserCopyFunction {
                    name,
                    copy_to,
                    copy_from,
                });
                Ok(())
            },
        )
    }
}

/// What a replacement scan sets.
#[derive(Default)]
struct ReplacementOut {
    function: Option<(String, Vec<Value>)>,
    error: Option<Error>,
}

unsafe extern "C" fn replacement_set_function(
    replacement: *mut PtReplacement,
    name: PtStr,
    parameters: *const *mut PtVector,
    count: u64,
) {
    guarded((), || {
        // SAFETY: the `ReplacementOut` the host passed to the scan that calls this.
        let Some(out) = (unsafe { replacement.cast::<ReplacementOut>().as_mut() }) else {
            return;
        };
        let vectors: &[*mut PtVector] = if count == 0 || parameters.is_null() {
            &[]
        } else {
            // SAFETY: `count` vectors of the extension's, for the call.
            unsafe { std::slice::from_raw_parts(parameters, count as usize) }
        };
        // SAFETY: as above, each a live vector of the host.
        match vectors.iter().map(|&v| unsafe { vector::value_of(v) }).collect() {
            // SAFETY: a name that lives for the call.
            Ok(values) => out.function = Some((unsafe { text(name) }, values)),
            Err(error) => out.error = Some(error),
        }
    })
}

/// The engine's replacement scan over the extension's `scan` and its data.
fn replacement_scan(callback: pintaildb_extension_abi::ReplacementScanFn, data: Arc<ExtData>) -> ReplacementScan {
    Arc::new(move |name: &str| {
        let mut out = ReplacementOut::default();
        let mut slot = ErrorSlot::default();
        let sink = slot.sink();
        let out_raw = std::ptr::from_mut(&mut out).cast::<PtReplacement>();
        // SAFETY: the extension's scan, with its data, a name, the out and a sink for the call.
        let result = guarded(replacement_result::ERROR, || unsafe {
            callback(data.data.0, PtStr::new(name), out_raw, &sink)
        });
        match result {
            replacement_result::NONE => None,
            replacement_result::REPLACED => Some(match (out.error, out.function) {
                (Some(error), _) => Err(error),
                (None, Some((name, parameters))) => Ok(Replacement::TableFunction { name, parameters }),
                (None, None) => Err(Error::new(
                    ErrorKind::Internal,
                    "the extension's replacement scan replaced the table with nothing",
                )),
            }),
            _ => Some(Err(slot.take("the extension's replacement scan failed"))),
        }
    })
}

unsafe extern "C" fn register_replacement_scan(info: *mut ExtensionInfo, scan: *const PtReplacementScan) -> bool {
    // SAFETY: the extension's info and definition, during its entry point.
    unsafe {
        register(
            info,
            scan,
            |registrar, s| {
                let data = Arc::new(ExtData {
                    data: ExtPtr(s.data),
                    destroy: s.destroy,
                });
                let callback = required(s.scan, "scan")?;
                let scan = replacement_scan(callback, data);
                (registrar.add_replacement_scan)(scan);
                Ok(())
            },
        )
    }
}

unsafe extern "C" fn register_setting(info: *mut ExtensionInfo, setting: *const PtSetting) -> bool {
    // SAFETY: the extension's info and definition, during its entry point.
    unsafe {
        register(
            info,
            setting,
            |registrar, s| {
                let default_value = vector::value_of(s.default_value)?;
                (registrar.add_setting)(ExtensionSetting {
                    name: text(s.name),
                    description: text(s.description),
                    default_value,
                    global_default: s.flags & setting_flags::GLOBAL_DEFAULT != 0,
                })
            },
        )
    }
}

// ----------------------------------------------------------------------------------------------------------------
// Settings and keywords
// ----------------------------------------------------------------------------------------------------------------

unsafe extern "C" fn setting_get(name: PtStr, value: *mut *mut PtVector, error: *const PtError) -> bool {
    let result = guarded(None, || {
        // SAFETY: a name that lives for the call.
        let name = unsafe { text(name) };
        pintaildb_core::planner::binder::user_function_setting(&name)
    });
    match result {
        None => false,
        Some(Err(e)) => {
            // SAFETY: the extension's sink for this call.
            unsafe { report(error, &e) };
            false
        }
        Some(Ok(found)) => {
            let mut column = pintaildb_common::vector::Vector::constant(&found);
            vector::deep_flatten(&mut column, 1);
            match vector::HostVector::owned(column, 1) {
                Ok(handle) => {
                    // SAFETY: the extension's out pointer for the call.
                    if let Some(value) = unsafe { value.as_mut() } {
                        *value = Box::into_raw(handle).cast();
                    }
                    true
                }
                Err(e) => {
                    // SAFETY: as above.
                    unsafe { report(error, &e) };
                    false
                }
            }
        }
    }
}

unsafe extern "C" fn keyword_categories(word: PtStr) -> u32 {
    guarded(0, || {
        // SAFETY: a word that lives for the call.
        u32::from(pintaildb_parser::keywords::categories(&unsafe { text(word) }))
    })
}

// ----------------------------------------------------------------------------------------------------------------
// The table
// ----------------------------------------------------------------------------------------------------------------

/// The host's table, which lives for the process.
/// The host's function table, which lives for the process: for tests of an extension's code that reach the host
/// without loading the extension (`pintaildb_extension::host::set_host(pintaildb_ext_host::host_api())`).
pub fn host_api() -> &'static HostApi {
    &HOST_API.0
}

struct SyncHostApi(HostApi);

// SAFETY: the table is never changed, and its pointers are to static text.
unsafe impl Sync for SyncHostApi {}

const PLATFORM: &str = pintaildb_extension_abi::platform();
const HOST_VERSION: &str = env!("CARGO_PKG_VERSION");

const fn static_str(text: &'static str) -> PtStr {
    PtStr {
        ptr: text.as_ptr(),
        len: text.len() as u64,
    }
}

static HOST_API: SyncHostApi = SyncHostApi(HostApi {
    size: size_of::<HostApi>() as u64,
    abi_version: ABI_VERSION,
    reserved: 0,
    platform: static_str(PLATFORM),
    host_version: static_str(HOST_VERSION),
    register_scalar,
    register_table,
    register_aggregate,
    register_copy,
    register_replacement_scan,
    register_setting,
    vector_new: vector::vector_new,
    vector_free: vector::vector_free,
    vector_view: vector::vector_view,
    vector_child: vector::vector_child,
    vector_set_null: vector::vector_set_null,
    vector_set_strings: vector::vector_set_strings,
    vector_list_reserve: vector::vector_list_reserve,
    vector_list_set_size: vector::vector_list_set_size,
    vector_cast: vector::vector_cast,
    table_binding_add_column: wrap::table_binding_add_column,
    table_binding_set_cardinality: wrap::table_binding_set_cardinality,
    replacement_set_function,
    setting_get,
    keyword_categories,
    file_open: files::file_open,
    file_size: files::file_size,
    file_read_at: files::file_read_at,
    file_create: files::file_create,
    file_write: files::file_write,
    file_finish: files::file_finish,
    file_close: files::file_close,
    file_glob: files::file_glob,
    file_exists: files::file_exists,
});
