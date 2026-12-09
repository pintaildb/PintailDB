//! `pintaildb-pack LIBRARY OUTPUT NAME VERSION`: makes a `.pintaildb_extension` file of a shared library, appending the
//! footer of the extension `NAME` at `VERSION` for this platform and ABI (unsigned).

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [library, output, name, version] = args.as_slice() else {
        eprintln!("usage: pintaildb-pack LIBRARY OUTPUT NAME VERSION");
        std::process::exit(2);
    };
    if let Err(error) = pintaildb_ext_host::pack(library.as_ref(), output.as_ref(), name, version) {
        eprintln!("pintaildb-pack: {}", error.message);
        std::process::exit(1);
    }
}
