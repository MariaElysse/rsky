use lexicon_cid::multihash::Multihash;
use lexicon_cid::Cid;
use rsky_repo::block_map::BlockMap;
use rsky_repo::car::{blocks_to_car_file, read_car};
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

fn read_varint(bytes: &[u8], pos: usize) -> Option<(usize, usize)> {
    let mut result: usize = 0;
    let mut shift = 0u32;
    let mut i = pos;
    loop {
        let b = *bytes.get(i)?;
        result |= ((b & 0x7f) as usize).checked_shl(shift)?;
        i += 1;
        if b & 0x80 == 0 {
            return Some((result, i));
        }
        shift += 7;
        if shift > 63 {
            return None;
        }
    }
}

struct CarLayout {
    #[allow(dead_code)]
    header: (usize, usize),
    blocks: Vec<(usize, usize)>,
    block_data_len: Vec<usize>,
}

fn parse_car_layout(car: &[u8]) -> CarLayout {
    let (header_len, after_header_varint) = read_varint(car, 0).expect("header varint");
    let header = (after_header_varint, after_header_varint + header_len);
    let mut blocks = Vec::new();
    let mut block_data_len = Vec::new();
    let mut pos = header.1;
    while pos < car.len() {
        let (len, after_len) = read_varint(car, pos).expect("block varint");
        let cid_start = after_len;
        let data_start = cid_start + 36;
        blocks.push((cid_start, data_start));
        block_data_len.push(len.saturating_sub(36));
        pos = data_start + block_data_len[block_data_len.len() - 1];
    }
    CarLayout {
        header,
        blocks,
        block_data_len,
    }
}

fn build_three_block_car() -> (Vec<u8>, CarLayout, Cid) {
    let root = cid_for(b"layout-root");
    let mut blocks = BlockMap::new();
    let payloads: Vec<Vec<u8>> = vec![
        b"first-payload".to_vec(),
        b"second-payload".to_vec(),
        vec![7u8; 64],
    ];
    for p in &payloads {
        blocks.set(cid_for(p), p.clone());
    }
    let car = runtime()
        .block_on(blocks_to_car_file(Some(&root), blocks))
        .unwrap();
    let layout = parse_car_layout(&car);
    assert_eq!(layout.blocks.len(), 3);
    (car, layout, root)
}

/// read_car returns an error for a CAR truncated mid-block.
#[test]
fn confirmed_bug_truncated_car_must_error() {
    let rt = runtime();
    let (car, layout, _root) = build_three_block_car();
    let last_data = layout.blocks[2].1;
    let cut = last_data + layout.block_data_len[2] / 2;
    assert!(cut < car.len());
    let truncated = car[..cut].to_vec();
    let res = rt.block_on(read_car(truncated));
    assert!(
        res.is_err(),
        "CONFIRMED BUG: read_car accepted a truncated CAR and returned \
         {:?} block(s) instead of an error",
        res.as_ref().map(|o| o.blocks.size())
    );
}
