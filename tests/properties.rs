//! Public API properties shared by the std and no_std builds.

use acton_ern::prelude::*;
use mti::prelude::Uuid;
use proptest::prelude::*;

fn path() -> impl Strategy<Value = Vec<String>> {
    proptest::collection::vec("[A-Za-z0-9_.-]{1,20}", 0..=16)
}

proptest! {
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
