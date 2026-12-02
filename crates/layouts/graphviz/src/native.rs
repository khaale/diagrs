//! Graphviz owns the context, graphs, layouts and render buffers. Keep the ABI
//! here and serialize calls because the libraries and plugins use global state.

use std::{
    ffi::{c_char, c_int, c_void, CStr, CString, OsStr},
    os::unix::ffi::OsStrExt,
    path::Path,
    ptr::{self, NonNull},
    slice,
    sync::Mutex,
};

use diagrs_graphics::LayoutIssue;
use serde_json::Value;

static RUNTIME: Mutex<Option<Runtime>> = Mutex::new(None);

pub fn geometry(dot: &str) -> Result<Value, LayoutIssue> {
    let mut runtime = RUNTIME
        .lock()
        .map_err(|_| LayoutIssue::new("Graphviz runtime lock is poisoned"))?;
    if runtime.is_none() {
        *runtime = Some(Runtime::open()?);
    }
    runtime.as_ref().expect("runtime initialized").geometry(dot)
}

struct Library(NonNull<c_void>);

impl Library {
    fn open(path: &OsStr) -> Result<Self, LayoutIssue> {
        let name = CString::new(path.as_bytes())
            .map_err(|_| LayoutIssue::new("Graphviz library path contains a NUL byte"))?;
        // SAFETY: The path is a C string. The caller's installation owns this library.
        let handle = unsafe { libc::dlopen(name.as_ptr(), libc::RTLD_NOW | libc::RTLD_LOCAL) };
        NonNull::new(handle).map(Self).ok_or_else(|| {
            // SAFETY: dlerror returns a thread-local C string until the next loader call.
            let reason = unsafe {
                let error = libc::dlerror();
                if error.is_null() {
                    "loader did not return a reason".into()
                } else {
                    CStr::from_ptr(error).to_string_lossy()
                }
            };
            LayoutIssue::new(format!(
                "Graphviz unavailable: could not load {} ({reason})",
                path.to_string_lossy()
            ))
        })
    }

    fn symbol(&self, name: &CStr) -> Result<NonNull<c_void>, LayoutIssue> {
        // SAFETY: The handle and symbol name are valid for the call.
        let address = unsafe { libc::dlsym(self.0.as_ptr(), name.as_ptr()) };
        NonNull::new(address).ok_or_else(|| {
            LayoutIssue::new(format!(
                "Graphviz unavailable: the selected installation is missing {}",
                name.to_string_lossy()
            ))
        })
    }
}

impl Drop for Library {
    fn drop(&mut self) {
        // SAFETY: This handle was returned by dlopen and is owned here.
        unsafe { libc::dlclose(self.0.as_ptr()) };
    }
}

type Context = *mut c_void;
type CGraph = *mut c_void;

struct Runtime {
    _library: Library,
    context: Context,
    close_context: unsafe extern "C" fn(Context) -> c_int,
    read: unsafe extern "C" fn(*const c_char) -> CGraph,
    close_graph: unsafe extern "C" fn(CGraph) -> c_int,
    layout: unsafe extern "C" fn(Context, CGraph, *const c_char) -> c_int,
    free_layout: unsafe extern "C" fn(Context, CGraph) -> c_int,
    render:
        unsafe extern "C" fn(Context, CGraph, *const c_char, *mut *mut c_char, *mut usize) -> c_int,
    free_render: unsafe extern "C" fn(*mut c_char),
}

// SAFETY: The runtime is initialized and used only under RUNTIME's mutex.
// No native objects or borrowed buffers escape a call.
unsafe impl Send for Runtime {}

impl Runtime {
    fn open() -> Result<Self, LayoutIssue> {
        if let Some(path) = std::env::var_os("DIAGRS_GRAPHVIZ_LIBRARY") {
            if !Path::new(&path).is_absolute() {
                return Err(LayoutIssue::new(
                    "Graphviz unavailable: DIAGRS_GRAPHVIZ_LIBRARY must be an absolute libgvc path",
                ));
            }
            return Self::load(Library::open(&path)?);
        }
        #[cfg(target_os = "macos")]
        let candidates = [
            "libgvc.dylib",
            "/opt/homebrew/opt/graphviz/lib/libgvc.dylib",
            "/usr/local/opt/graphviz/lib/libgvc.dylib",
            "/opt/local/lib/libgvc.dylib",
        ];
        #[cfg(target_os = "linux")]
        let candidates = ["libgvc.so", "libgvc.so.7", "libgvc.so.6"];

        let mut errors = Vec::new();
        for candidate in candidates {
            match Library::open(OsStr::new(candidate)).and_then(Self::load) {
                Ok(runtime) => return Ok(runtime),
                Err(error) => errors.push(error.message),
            }
        }
        Err(LayoutIssue::new(format!(
            "Graphviz unavailable: install Graphviz 13 or newer with its plugins, or set DIAGRS_GRAPHVIZ_LIBRARY. {}",
            errors.join("; ")
        )))
    }

    fn load(library: Library) -> Result<Self, LayoutIssue> {
        // The libgvc handle also searches its own libcgraph dependency, so the
        // Agraph_t passed to libgvc comes from the exact associated installation.
        macro_rules! symbol {
            ($name:literal, $signature:ty) => {{
                let address = library.symbol($name)?;
                // SAFETY: All types below are the corresponding Graphviz C ABI
                // signatures. gvRenderData is invoked only after the version check.
                unsafe { std::mem::transmute::<*mut c_void, $signature>(address.as_ptr()) }
            }};
        }
        let create = symbol!(c"gvContext", unsafe extern "C" fn() -> Context);
        let version = symbol!(
            c"gvcVersion",
            unsafe extern "C" fn(Context) -> *const c_char
        );
        let mut runtime = Self {
            context: ptr::null_mut(),
            close_context: symbol!(c"gvFreeContext", unsafe extern "C" fn(Context) -> c_int),
            read: symbol!(c"agmemread", unsafe extern "C" fn(*const c_char) -> CGraph),
            close_graph: symbol!(c"agclose", unsafe extern "C" fn(CGraph) -> c_int),
            layout: symbol!(
                c"gvLayout",
                unsafe extern "C" fn(Context, CGraph, *const c_char) -> c_int
            ),
            free_layout: symbol!(
                c"gvFreeLayout",
                unsafe extern "C" fn(Context, CGraph) -> c_int
            ),
            render: symbol!(
                c"gvRenderData",
                unsafe extern "C" fn(
                    Context,
                    CGraph,
                    *const c_char,
                    *mut *mut c_char,
                    *mut usize,
                ) -> c_int
            ),
            free_render: symbol!(c"gvFreeRenderData", unsafe extern "C" fn(*mut c_char)),
            _library: library,
        };
        // SAFETY: gvContext takes no arguments and creates an owned context.
        runtime.context = unsafe { create() };
        if runtime.context.is_null() {
            return Err(LayoutIssue::new("Graphviz unavailable: gvContext failed"));
        }
        // SAFETY: The version string belongs to the live Graphviz context.
        let version = unsafe {
            let value = version(runtime.context);
            if value.is_null() {
                return Err(LayoutIssue::new(
                    "Graphviz unavailable: missing runtime version",
                ));
            }
            CStr::from_ptr(value).to_string_lossy()
        };
        // Graphviz 13 changed gvRenderData's length parameter from unsigned int*
        // to size_t*. Reject older installations before making that call.
        let major = version
            .split('.')
            .next()
            .and_then(|major| major.parse::<u32>().ok())
            .unwrap_or_default();
        if major < 13 {
            return Err(LayoutIssue::new(format!(
                "Graphviz unavailable: version {version} has an unsupported ABI (requires 13 or newer)"
            )));
        }
        Ok(runtime)
    }

    fn geometry(&self, dot: &str) -> Result<Value, LayoutIssue> {
        let dot = CString::new(dot).map_err(|_| LayoutIssue::new("Invalid generated DOT"))?;
        // SAFETY: The generated DOT is a NUL-terminated C string.
        let graph = unsafe { (self.read)(dot.as_ptr()) };
        let graph = NonNull::new(graph)
            .ok_or_else(|| LayoutIssue::new("Graphviz rejected the generated DOT"))?;
        let mut graph = Graph {
            runtime: self,
            graph,
            laid_out: false,
        };
        // SAFETY: Both pointers are live and all Graphviz calls here are serialized.
        if unsafe { (self.layout)(self.context, graph.graph.as_ptr(), c"dot".as_ptr()) } != 0 {
            return Err(LayoutIssue::new(
                "Graphviz unavailable: dot layout failed. Check the installation's dot layout plugin and GVBINDIR",
            ));
        }
        graph.laid_out = true;

        let mut buffer = RenderBuffer {
            runtime: self,
            data: ptr::null_mut(),
        };
        let mut length = 0;
        // SAFETY: This graph has an active layout. The checked version uses size_t
        // and Graphviz returns the owned data and byte length through the two pointers.
        let status = unsafe {
            (self.render)(
                self.context,
                graph.graph.as_ptr(),
                c"json".as_ptr(),
                &mut buffer.data,
                &mut length,
            )
        };
        if status != 0 || buffer.data.is_null() {
            return Err(LayoutIssue::new(
                "Graphviz unavailable: JSON geometry rendering failed. Check the installation's core output plugin and GVBINDIR",
            ));
        }
        // SAFETY: Successful gvRenderData guarantees length initialized bytes.
        let bytes = unsafe { slice::from_raw_parts(buffer.data.cast::<u8>(), length) };
        serde_json::from_slice(bytes)
            .map_err(|error| LayoutIssue::new(format!("Invalid Graphviz JSON geometry: {error}")))
    }
}

impl Drop for Runtime {
    fn drop(&mut self) {
        if !self.context.is_null() {
            // SAFETY: Context is owned here and the library remains loaded.
            unsafe { (self.close_context)(self.context) };
        }
    }
}

struct Graph<'a> {
    runtime: &'a Runtime,
    graph: NonNull<c_void>,
    laid_out: bool,
}

impl Drop for Graph<'_> {
    fn drop(&mut self) {
        // SAFETY: Release layout records before closing their graph.
        unsafe {
            if self.laid_out {
                (self.runtime.free_layout)(self.runtime.context, self.graph.as_ptr());
            }
            (self.runtime.close_graph)(self.graph.as_ptr());
        }
    }
}

struct RenderBuffer<'a> {
    runtime: &'a Runtime,
    data: *mut c_char,
}

impl Drop for RenderBuffer<'_> {
    fn drop(&mut self) {
        if !self.data.is_null() {
            // SAFETY: The buffer was allocated by gvRenderData.
            unsafe { (self.runtime.free_render)(self.data) };
        }
    }
}
