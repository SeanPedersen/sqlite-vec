fn main() {
    println!("cargo:rerun-if-changed=../../sqlite-vec.c");
    cc::Build::new().cargo_warnings(false).file("../../sqlite-vec.c").include(".").define("SQLITE_CORE", None).compile("sqlite_vec0");
}
