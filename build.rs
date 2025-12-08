// Location: arpadata/build.rs

fn main() {
    // This file is needed for sqlx compile-time verification
    println!("cargo:rerun-if-changed=migrations");
}
