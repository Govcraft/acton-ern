//! Public API properties shared by the std and no_std builds.

use acton_ern::prelude::*;
use mti::prelude::Uuid;
use proptest::prelude::*;

proptest! {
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
