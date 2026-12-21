#![cfg(feature = "alloc")]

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
    fn supplied_v7_roots_survive_building_and_serialization(
        prefix in "[a-z]([a-z_]{0,61}[a-z])?",
        millis in 0..(1_u64 << 48),
        bytes in any::<[u8; 10]>(),
        domain in "[a-z][a-z0-9.]{0,24}",
        category in "[a-z][a-z0-9]{0,24}",
        account in "[a-z][a-z0-9_-]{0,24}[a-z]",
        parts in path(),
    ) {
        let root = EntityRoot::new_v7(&prefix, millis, &bytes)?;
        let uuid = root.name().suffix().to_uuid();
        let timestamp = millis.to_be_bytes();
        prop_assert_eq!(&uuid.as_bytes()[..6], &timestamp[2..]);
        let mut payload = bytes;
        payload[0] = 0x70 | (bytes[0] & 0x0f);
        payload[2] = 0x80 | (bytes[2] & 0x3f);
        prop_assert_eq!(&uuid.as_bytes()[6..], &payload);

        let base = ErnBuilder::new()
            .with::<Domain>(&domain)?
            .with::<Category>(&category)?
            .with::<Account>(&account)?
            .with::<EntityRoot>(root.as_str())?
            .build()?;
        prop_assert!(base.parent().is_none());
        prop_assert_eq!(base.root(), &root);
        prop_assert_eq!(base.name(), prefix);
        let ern = base.with_parts(&parts)?;
        let mut expected = format!("ern:{domain}:{category}:{account}:{root}");
        for part in &parts {
            expected.push('/');
            expected.push_str(part);
        }
        prop_assert_eq!(ern.to_string(), expected.as_str());
        prop_assert_eq!(expected.parse::<Ern>()?, ern.clone());
        prop_assert_eq!(ErnParser::new(expected).parse()?, ern.clone());
        #[cfg(feature = "serde")]
        {
            let json = serde_json::to_string(&ern)?;
            prop_assert_eq!(serde_json::from_str::<Ern>(&json)?, ern);
        }
    }

    #[test]
    fn composition_obeys_both_segment_and_path_limits(
        left in path(),
        right in path(),
        prefix in "[a-z]{1,45}",
    ) {
        let parent = Ern::with_root("pool_01h455vb4pex5vsknk084sn02q")?.with_parts(&left)?;
        let root = EntityRoot::new_v7(&prefix, 42, &[0; 10])?;
        let child = Ern::with_root(root.as_str())?.with_parts(&right)?;
        let combined = parent.clone() + child;
        let fits = root.as_str().len() <= 63 && left.len() + 1 + right.len() <= DEFAULT_MAX_PARTS;
        prop_assert_eq!(combined.is_ok(), fits);
        if let Ok(combined) = combined {
            let mut expected = left;
            expected.push(root.to_string());
            expected.extend(right);
            prop_assert!(combined.is_child_of(&parent));
            prop_assert_eq!(combined.parts().to_string(), expected.join("/"));
        }
    }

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
