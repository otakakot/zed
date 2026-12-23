fn main() {
    // The embed macro tracks existing files, but adding a new icon also changes the directory.
    println!("cargo::rerun-if-changed=../../assets/icons");
}
