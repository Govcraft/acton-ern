//! These properties exercise the same borrowed API in all feature combinations.
use acton_ern::{ErnParseError, ErnRef};
use mti::prelude::{MagicTypeId, TypeIdSuffix, Uuid};
use proptest::prelude::*;

const SUFFIX: &str = "01h455vb4pex5vsknk084sn02q";

fn candidate_root() -> impl Strategy<Value = String> {
    prop_oneof![
        "[^/]{0,95}",
        "[0-9a-zA-Z]{26}",
        "[a-zA-Z_0-9é.-]{0,65}".prop_map(|prefix| format!("{prefix}_{SUFFIX}")),
        "[a-z_]{0,65}".prop_map(|prefix| format!("{prefix}_{SUFFIX}")),
        Just(SUFFIX.to_string()),
    ]
}

fn path() -> impl Strategy<Value = Vec<String>> {
    proptest::collection::vec("[a-zA-Z0-9é中._-]{1,10}", 0..=14)
}

fn text(prefix: &str, id: u128, path: &[String]) -> String {
    let suffix = TypeIdSuffix::from(Uuid::from_u128(id));
    let mut result = format!("ern:méxico:jobs:team:{prefix}_{suffix}");
    for part in path {
        result.push('/');
        result.push_str(part);
    }
    result
}

proptest! {
    #[test]
    fn accepts_exactly_the_roots_accepted_by_mti(root in candidate_root()) {
        let input = format!("ern:app:queue:team:{root}");
        let parsed = ErnRef::parse(&input);
        let reference = root.parse::<MagicTypeId>();
        prop_assert_eq!(parsed.is_ok(), reference.is_ok());
        if let Ok(view) = parsed {
            prop_assert_eq!(view.root(), root);
            prop_assert_eq!(view.name(), reference.as_ref().unwrap().prefix().as_str());
        } else {
            prop_assert_eq!(parsed, Err(ErnParseError::InvalidRoot));
        }
    }

    #[test]
    fn ordering_agrees_with_uuid_prefix_and_segments(
        left_id in any::<u128>(),
        right_id in proptest::option::of(any::<u128>()),
        left_prefix in "[a-z]{1,10}",
        right_prefix in proptest::option::of("[a-z]{1,10}"),
        left_path in path(),
        right_path in path(),
    ) {
        let right_id = right_id.unwrap_or(left_id);
        let right_prefix = right_prefix.as_ref().unwrap_or(&left_prefix);
        let expected = (left_id, &left_prefix, &left_path).cmp(&(right_id, right_prefix, &right_path));
        let a = text(&left_prefix, left_id, &left_path);
        let b = text(right_prefix, right_id, &right_path);
        let left = ErnRef::parse(&a)?;
        let right = ErnRef::parse(&b)?;
        prop_assert_eq!(left.cmp(&right), expected);
        prop_assert_eq!(right.cmp(&left), expected.reverse());
        prop_assert_eq!(left == right, expected.is_eq());
        prop_assert_eq!(left.as_str(), a.as_str());
        prop_assert!(left.parts().eq(left_path.iter().map(String::as_str)));
        #[cfg(feature = "alloc")]
        {
            let owned_a: acton_ern::Ern = a.parse()?;
            let owned_b: acton_ern::Ern = b.parse()?;
            prop_assert_eq!(owned_a.cmp(&owned_b), expected);
            prop_assert_eq!(left.partial_cmp(&owned_b), Some(expected));
            prop_assert_eq!(owned_a.partial_cmp(&right), Some(expected));
            prop_assert_eq!(left, owned_a);
        }
    }

    #[test]
    fn invalid_path_segments_report_their_position(
        preceding in path(),
        bad in prop_oneof![Just(String::new()), Just("a:b".to_owned()), Just("two words".to_owned()), Just("é".repeat(32))],
    ) {
        let base = text("queue", 0, &preceding);
        let input = format!("{base}/{bad}/leaf");
        prop_assert_eq!(ErnRef::parse(&input), Err(ErnParseError::InvalidPart(preceding.len())));
    }
}
