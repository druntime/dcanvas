#[cfg(not(target_arch = "wasm32"))]
fn main() {
    todo!()
}

#[cfg(target_arch = "wasm32")]
fn main() {
    panic!("not supported on wasm");
}
