#![forbid(unexpected_cfgs)]

pub struct Flag(pub u8);

inventory::collect!(Flag);

inventory::submit! {
    Flag(1)
}

#[test]
fn submit_works_when_unexpected_cfgs_is_forbid() {
    let flags: Vec<u8> = inventory::iter::<Flag>
        .into_iter()
        .map(|flag| flag.0)
        .collect();
    assert_eq!(flags, [1]);
}
