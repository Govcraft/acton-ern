//! Public API properties shared by the std and no_std builds.

use acton_ern::prelude::*;
use mti::prelude::Uuid;
use proptest::prelude::*;

fn path() -> impl Strategy<Value = Vec<String>> {
    proptest::collection::vec("[A-Za-z0-9_.-]{1,20}", 0..=16)
}

fn component_input() -> impl Strategy<Value = String> {
    prop_oneof![
        "[a-zA-Z0-9]{0,70}",
        "[a-zA-Z0-9_./:-]{0,70}",
        "[é中a._-]{1,32}",
        ".{0,80}",
    ]
}

proptest! {
    #[test]
    fn component_validation_matches_the_wire_rules(value in component_input()) {
        let fits = (1..=63).contains(&value.len());
        let valid = |punctuation: &str| {
            fits && value.chars().all(|c| c.is_alphanumeric() || punctuation.contains(c))
        };
        let edge = |chars: &[char]| value.starts_with(chars) || value.ends_with(chars);
        prop_assert_eq!(value.parse::<Domain>().is_ok(), valid("-.") && !edge(&['-']));
        prop_assert_eq!(value.parse::<Category>().is_ok(), valid("-") && !edge(&['-']));
        prop_assert_eq!(value.parse::<Account>().is_ok(), valid("-_") && !edge(&['-', '_']));
        prop_assert_eq!(value.parse::<Part>().is_ok(), valid("-_."));
    }

    #[cfg(feature = "serde")]
    #[test]
    fn deserialization_enforces_component_validation(value in component_input()) {
        let json = serde_json::to_string(&value)?;
        prop_assert_eq!(serde_json::from_str::<Domain>(&json).ok(), Domain::new(&value).ok());
        prop_assert_eq!(serde_json::from_str::<Category>(&json).ok(), Category::new(&value).ok());
        prop_assert_eq!(serde_json::from_str::<Account>(&json).ok(), Account::new(&value).ok());
        prop_assert_eq!(serde_json::from_str::<Part>(&json).ok(), Part::new(&value).ok());
    }

    #[test]
    fn extending_a_path_creates_a_distinct_descendant(
        parts in path(),
        leaf in "[a-z]{1,12}",
    ) {
        let parent = Ern::with_root("pool_01h455vb4pex5vsknk084sn02q")?.with_parts(&parts)?;
        let depth = parts.len();
        prop_assert_eq!(parent.parts().is_empty(), depth == 0);
        prop_assert_eq!(parent.parts().len(), depth);
        prop_assert_eq!(parent.parts().to_string(), parts.join("/"));
        prop_assert!(parent.add_part_with_limit(&leaf, depth).is_err());
        let child = parent.add_part_with_limit(&leaf, depth + 1)?;
        prop_assert!(child.is_child_of(&parent));
        prop_assert!(!parent.is_child_of(&child));
        prop_assert!(!parent.is_child_of(&parent));
        prop_assert_eq!(child.parent(), Some(parent.clone()));
        prop_assert!(parent < child);
        prop_assert_eq!(child.parts().len(), depth + 1);
        prop_assert_eq!(ErnParser::new(child.to_string()).parse()?, child);
    }

    #[test]
    fn v5_hashes_the_original_bytes(
        content in prop_oneof!["report-[0-9]{1,15}", ".{0,100}!", "[a-z]{64,128}"]
    ) {
        let expected = Uuid::new_v5(&Uuid::NAMESPACE_DNS, content.as_bytes());
        let name: SHA1Name = content.parse()?;
        prop_assert_eq!(name.name().suffix().to_uuid(), expected);
        prop_assert_eq!(SHA1Name::new(content)?, name.clone());
        prop_assert_eq!(name.as_str().parse::<SHA1Name>()?, name);
    }
}
