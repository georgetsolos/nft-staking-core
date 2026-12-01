use litesvm::LiteSVM;

#[test]
fn test_load_metaplex_core() {
    let mut svm = LiteSVM::new();

    let bytes = include_bytes!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/mpl_core.so"
    ));

    svm.add_program(mpl_core::ID, bytes)
        .expect("Failed to load Metaplex Core");

    println!("Metaplex Core loaded successfully");
}
