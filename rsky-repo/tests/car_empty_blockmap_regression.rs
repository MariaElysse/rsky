use lexicon_cid::multihash::Multihash;
use lexicon_cid::Cid;
use rsky_repo::block_map::BlockMap;
use rsky_repo::car::{blocks_to_car_file, read_car_with_root};
use sha2::{Digest, Sha256};

const DAG_CBOR: u64 = 0x71;
const SHA256: u64 = 0x12;

fn runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
}

fn cid_for(bytes: &[u8]) -> Cid {
    let digest = Sha256::digest(bytes);
    Cid::new_v1(DAG_CBOR, Multihash::<64>::wrap(SHA256, &digest).unwrap())
}

fn arb_cid_single() -> Cid {
    cid_for(b"single-fixed-root-cid")
}

/// Serializing an empty BlockMap to a CAR yields a parseable header-only
/// CAR that preserves the root.
#[test]
fn confirmed_bug_empty_blockmap_must_serialize_to_a_header() {
    let rt = runtime();
    let root = arb_cid_single();
    let blocks = BlockMap::new();
    let car = rt
        .block_on(blocks_to_car_file(Some(&root), blocks))
        .unwrap();
    assert!(
        !car.is_empty(),
        "CONFIRMED BUG: empty BlockMap serialized to 0 bytes; a CAR must \
         at least contain its header"
    );
    let out = rt.block_on(read_car_with_root(car)).unwrap();
    assert_eq!(out.root, root);
    assert_eq!(out.blocks.size(), 0);
}
