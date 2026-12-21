//! The counting allocator is linked only into this test executable.
use acton_ern::{ErnParseError, ErnRef};
use core::hash::{Hash, Hasher};
use std::hash::DefaultHasher;
use std::hint::black_box;

const BASE: &str = "ern:fleet:devices:team:air_sensor_01h455vb4pex5vsknk084sn02q";
const READING: &str = "ern:fleet:devices:team:air_sensor_01h455vb4pex5vsknk084sn02q/zone/temp";
const OTHER: &str = "ern:fleet:devices:team:air_sensor_01h455vb4pex5vsknk084sn02q/zone/temp-room";
const SUFFIX: &str = "01h455vb4pex5vsknk084sn02q";

fn hash(value: &impl Hash) -> u64 {
    let mut hasher = DefaultHasher::new();
    value.hash(&mut hasher);
    hasher.finish()
}

#[test]
fn parsing_comparison_and_traversal_never_allocate() {
    let allocations = allocation_counter::measure(|| {
        let root = ErnRef::parse(black_box(BASE)).unwrap();
        let reading = ErnRef::try_from(black_box(READING)).unwrap();
        let other = ErnRef::parse(black_box(OTHER)).unwrap();
        assert!(reading > root);
        assert!(reading < other);
        assert_ne!(reading, other);
        assert!(reading.is_child_of(&root));
        assert!(!other.is_child_of(&reading));
        assert_eq!(reading.parent().unwrap().parent(), Some(root));
        assert_eq!(reading.name(), "air_sensor");
        assert!(reading.parts().rev().eq(["temp", "zone"]));
        assert_ne!(hash(&reading), hash(&root));
        for text in [
            "ern:app:jobs:team:worker",
            "ern:app:jobs:team:BAD_01h455vb4pex5vsknk084sn02q",
            "ern:app:jobs:team:worker_81h455vb4pex5vsknk084sn02q",
            "ern:app:jobs:team:worker_01h455vb4pex5vsknk084sn02q/a/",
        ] {
            assert!(ErnRef::parse(black_box(text)).is_err());
        }
    });
    assert_eq!(allocations.count_total, 0);
}

#[test]
fn accessors_borrow_the_original_input() -> Result<(), ErnParseError> {
    let text = String::from(READING);
    let view = ErnRef::parse(&text)?;
    assert!(core::ptr::eq(view.as_str(), text.as_str()));
    assert_eq!(view.as_ref(), READING);
    assert_eq!(view.to_string(), READING);
    assert_eq!(view.domain(), "fleet");
    assert_eq!(view.category(), "devices");
    assert_eq!(view.account(), "team");
    assert_eq!(view.name(), "air_sensor");
    assert_eq!(view.root(), format!("air_sensor_{SUFFIX}"));
    assert_eq!(view.path(), "zone/temp");
    let zone = view.parent().unwrap();
    assert_eq!(zone.path(), "zone");
    let root = zone.parent().unwrap();
    assert_eq!(root.as_str(), BASE);
    assert_eq!(root.path(), "");
    assert!(root.parts().next().is_none());
    assert!(root.parent().is_none());
    assert!(!root.is_child_of(&root));
    assert!(!root.is_child_of(&view));
    assert!(view.is_child_of(&zone));
    assert!(!ErnRef::parse(OTHER)?.is_child_of(&view));
    let plain = ErnRef::parse("ern:app:jobs:one:01h455vb4pex5vsknk084sn02q")?;
    assert_eq!(plain.name(), "");
    assert_eq!(plain.root(), SUFFIX);
    Ok(())
}

#[test]
fn invalid_fields_and_empty_segments_are_identified() {
    use ErnParseError::*;
    for (input, issue) in [
        ("urn:a:b:c:01h455vb4pex5vsknk084sn02q", InvalidFormat),
        ("ern:a:b:c", InvalidFormat),
        ("ern::b:c:01h455vb4pex5vsknk084sn02q", InvalidDomain),
        ("ern:a:_b:c:01h455vb4pex5vsknk084sn02q", InvalidCategory),
        ("ern:a:b:c_:01h455vb4pex5vsknk084sn02q", InvalidAccount),
        ("ern:a:b:c:root", InvalidRoot),
        ("ern:a:b:c:01h455vb4pex5vsknk084sn02q/", InvalidPart(0)),
        ("ern:a:b:c:01h455vb4pex5vsknk084sn02q/x//y", InvalidPart(1)),
        (
            "ern:a:b:c:01h455vb4pex5vsknk084sn02q/x/y/z:",
            InvalidPart(2),
        ),
    ] {
        assert_eq!(ErnRef::parse(input), Err(issue));
        assert!(!issue.to_string().is_empty());
    }
}

#[test]
fn prefixes_follow_typeid_boundaries() {
    for prefix in ["a", "a__b", &"a".repeat(63)] {
        let text = format!("ern:a:b:c:{prefix}_{SUFFIX}");
        assert_eq!(ErnRef::parse(&text).unwrap().name(), prefix);
    }
    for prefix in ["", "_a", "a_", "A", "a1", "é", "a-b", &"a".repeat(64)] {
        let text = format!("ern:a:b:c:{prefix}_{SUFFIX}");
        assert_eq!(ErnRef::parse(&text), Err(ErnParseError::InvalidRoot));
    }
}

#[test]
fn borrowing_has_no_path_depth_limit() -> Result<(), ErnParseError> {
    let text = format!("{BASE}{}", "/é".repeat(1024));
    let view = ErnRef::parse(&text)?;
    assert_eq!(view.parts().count(), 1024);
    assert_eq!(view.parent().unwrap().parts().count(), 1023);
    assert!(view.is_child_of(&ErnRef::parse(BASE)?));
    Ok(())
}

#[test]
fn ordering_uses_the_suffix_then_prefix_scope_and_individual_segments() {
    // In text order a slash follows a dot. In path order "a" precedes "a.b".
    let ordered = [
        "ern:z:z:z:z_01h455vb4pex5vsknk084sn02p",
        "ern:z:z:z:01h455vb4pex5vsknk084sn02q",
        "ern:a:a:a:a_01h455vb4pex5vsknk084sn02q",
        "ern:a:a:a:a_01h455vb4pex5vsknk084sn02q/a",
        "ern:a:a:a:a_01h455vb4pex5vsknk084sn02q/a/b",
        "ern:a:a:a:a_01h455vb4pex5vsknk084sn02q/a.b",
        "ern:a:a:b:a_01h455vb4pex5vsknk084sn02q",
        "ern:a:b:a:a_01h455vb4pex5vsknk084sn02q",
        "ern:b:a:a:a_01h455vb4pex5vsknk084sn02q",
        "ern:a:a:a:b_01h455vb4pex5vsknk084sn02q",
    ]
    .map(|text| ErnRef::parse(text).unwrap());
    for (i, left) in ordered.iter().enumerate() {
        for (j, right) in ordered.iter().enumerate() {
            assert_eq!(left.cmp(right), i.cmp(&j));
            assert_eq!(left.partial_cmp(right), Some(i.cmp(&j)));
            assert_eq!(left == right, i == j);
            #[cfg(feature = "alloc")]
            {
                let owned = acton_ern::Ern::try_from(*right).unwrap();
                assert_eq!(*left == owned, i == j);
                assert_eq!(owned == *left, i == j);
                assert_eq!(left.partial_cmp(&owned), Some(i.cmp(&j)));
                assert_eq!(owned.partial_cmp(left), Some(j.cmp(&i)));
            }
        }
    }
}

#[cfg(feature = "alloc")]
#[test]
fn comparing_borrowed_and_owned_erns_never_allocates() -> Result<(), acton_ern::prelude::ErnError> {
    use acton_ern::Ern;
    let reading = ErnRef::parse(READING).unwrap();
    let owned = Ern::try_from(reading)?;
    let other: Ern = OTHER.parse()?;
    let allocations = allocation_counter::measure(|| {
        assert_eq!(reading, owned);
        assert_eq!(owned, reading);
        assert_ne!(reading, other);
        assert!(reading < other);
        assert!(other > reading);
    });
    assert_eq!(allocations.count_total, 0);
    Ok(())
}

#[cfg(feature = "serde")]
#[test]
fn serde_borrows_a_validated_string() {
    let json = format!("\"{READING}\"");
    let view: ErnRef<'_> = serde_json::from_str(&json).unwrap();
    assert!(core::ptr::eq(view.as_str(), &json[1..json.len() - 1]));
    assert_eq!(serde_json::to_string(&view).unwrap(), json);
    assert!(serde_json::from_str::<ErnRef<'_>>(r#""ern:a:b:c:worker""#).is_err());
    let escaped = json.replace("temp", r"\u0074emp");
    assert!(serde_json::from_str::<ErnRef<'_>>(&escaped).is_err());
}
