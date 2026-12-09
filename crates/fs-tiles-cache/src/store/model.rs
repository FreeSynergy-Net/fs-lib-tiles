//! Model-based property test: the store behaves exactly like a reference list in the order of use and never exceeds
//! its limit (index and disk).
//!
//! Pattern: Test Oracle – a plain queue says what must be there.

use std::collections::VecDeque;

use fs_delivery::SourceId;
use proptest::prelude::*;

use super::Shelf;
use super::tests::{disk_bytes, id, open, tile};

const HEADER: usize = 8;

#[derive(Debug, Clone)]
enum Op {
    Put(u8, usize),
    Get(u8),
}

fn ops() -> impl Strategy<Value = Vec<Op>> {
    prop::collection::vec(
        prop_oneof![
            (0u8..8, 0usize..60).prop_map(|(k, n)| Op::Put(k, n)),
            (0u8..8).prop_map(Op::Get),
        ],
        1..80,
    )
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(48))]

    #[test]
    fn size_limit_and_order_of_use(ops in ops(), max in 20u64..300) {
        let d = tempfile::tempdir().unwrap();
        let c = open(&d.path().join("cache"), max, None);
        let s = Shelf::of(SourceId::local("s").unwrap().cache_key(), None);
        let at = |k: u8| id(3, u32::from(k), 0);
        let mut model: VecDeque<(u8, u64)> = VecDeque::new(); // oldest first
        for op in ops {
            match op {
                Op::Put(k, n) => {
                    let size = (HEADER + n) as u64;
                    let stored = c.put(s, at(k), &tile(&vec![k; n])).unwrap();
                    model.retain(|e| e.0 != k);
                    if size <= max {
                        prop_assert!(stored);
                        model.push_back((k, size));
                        while model.iter().map(|e| e.1).sum::<u64>() > max {
                            model.pop_front();
                        }
                    } else {
                        prop_assert!(!stored);
                    }
                }
                Op::Get(k) => {
                    let got = c.fresh(s, at(k), None);
                    let pos = model.iter().position(|e| e.0 == k);
                    prop_assert_eq!(got.is_some(), pos.is_some());
                    if let Some(p) = pos {
                        let e = model.remove(p).unwrap();
                        model.push_back(e);
                    }
                }
            }
            let bytes = c.stats().size().bytes();
            prop_assert!(bytes <= max);
            prop_assert_eq!(bytes, model.iter().map(|e| e.1).sum::<u64>());
            prop_assert_eq!(disk_bytes(d.path()), bytes);
        }
        let order: Vec<u32> = super::lock(&c.inner).order.values().map(|k| k.2).collect();
        let want: Vec<u32> = model.iter().map(|e| u32::from(e.0)).collect();
        prop_assert_eq!(order, want);
    }
}
