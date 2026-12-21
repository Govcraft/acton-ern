#![cfg(feature = "alloc")]

use acton_ern::prelude::*;
use std::collections::BTreeSet;
use std::hash::{DefaultHasher, Hash, Hasher};

const POOL: &str = "pool_01h455vb4pex5vsknk084sn02q";
const WORKER: &str = "worker_01h455vb4pex5vsknk084sn02q";

#[test]
fn errors_expose_the_component_and_underlying_typeid_failure() {
    use core::error::Error;

    let empty = Domain::new("").unwrap_err();
    assert_eq!(empty.to_string(), "Failed to parse Domain: cannot be empty");
    assert!(empty.source().is_none());

    let invalid = EntityRoot::new_v7("bad prefix", 0, &[0; 10]).unwrap_err();
    let cause = invalid.source().unwrap();
    assert!(cause.is::<mti::prelude::MagicTypeIdError>());
    assert_eq!(invalid.to_string(), format!("Entity Root Error: {cause}"));
}

#[test]
fn builder_component_hooks_select_the_root_and_path() -> Result<(), ErnError> {
    assert!(Domain::build_root(POOL).is_none());
    assert_eq!(EntityRoot::build_root(POOL), Some(POOL.parse()));
    assert_eq!(Parts::prefix(), ":");
    let ern = ErnBuilder::new()
        .with::<Domain>("fleet")?
        .with::<Category>("devices")?
        .with::<Account>("tenant")?
        .with::<EntityRoot>(POOL)?
        .with::<Part>("history")?
        .with::<Parts>("today")?
        .build()?;
    assert_eq!(
        ern.to_string(),
        format!("ern:fleet:devices:tenant:{POOL}/history/today")
    );
    Ok(())
}

#[cfg(feature = "std")]
#[test]
fn convenience_constructors_validate_and_keep_the_supplied_component() -> Result<(), ErnError> {
    assert_eq!(Ern::with_domain("fleet")?.domain().as_str(), "fleet");
    assert_eq!(
        Ern::with_category("devices")?.category().as_str(),
        "devices"
    );
    assert_eq!(Ern::with_account("tenant")?.account().as_str(), "tenant");
    assert!(Ern::with_domain("").is_err());
    assert!(Ern::with_category("").is_err());
    assert!(Ern::with_account("").is_err());
    Ok(())
}

#[test]
fn owned_components_preserve_nondefault_values() -> Result<(), ErnError> {
    assert_eq!(Domain::new("fleet")?.into_owned().as_str(), "fleet");
    assert_eq!(Category::new("devices")?.into_owned().as_str(), "devices");
    assert_eq!(Account::new("tenant")?.into_owned().as_str(), "tenant");
    assert_eq!(Part::new("history")?.into_owned().as_str(), "history");
    Ok(())
}

#[test]
fn root_input_limits_are_inclusive() {
    let at_limit = "a".repeat(255).parse::<EntityRoot>();
    #[cfg(feature = "std")]
    assert!(at_limit.is_ok());
    #[cfg(not(feature = "std"))]
    assert!(matches!(at_limit, Err(ErnError::IdGenerationFailure(_))));
    assert!(matches!(
        "a".repeat(256).parse::<EntityRoot>(),
        Err(ErnError::ParseFailure("EntityRoot", _))
    ));
    assert!("é".repeat(512).parse::<SHA1Name>().is_ok());
    assert!(matches!(
        "a".repeat(1025).parse::<SHA1Name>(),
        Err(ErnError::ParseFailure("SHA1Name", _))
    ));
}

#[test]
fn parser_requires_the_scheme_and_all_fields() {
    for invalid in [
        format!("urn:app:events:team:{POOL}"),
        "ern:app:events:team".to_string(),
    ] {
        assert_eq!(
            ErnParser::new(invalid).parse(),
            Err(ErnError::InvalidFormat)
        );
    }
}

#[test]
fn ordered_collections_distinguish_every_component() -> Result<(), ErnError> {
    let base = Ern::with_root(POOL)?;
    let child = base.add_part("child")?;
    let mut keys = BTreeSet::new();
    for text in [
        format!("ern:other:reactive:component:{POOL}"),
        format!("ern:acton:other:component:{POOL}"),
        format!("ern:acton:reactive:other:{POOL}"),
        format!("ern:acton:reactive:component:{WORKER}"),
        format!("ern:acton:reactive:component:{POOL}/sibling"),
    ] {
        let other = ErnParser::new(text).parse()?;
        assert!(!child.is_child_of(&other));
        assert!(!child.add_part("leaf")?.is_child_of(&other));
        assert!(keys.insert(other));
    }
    assert!(keys.insert(base.clone()));
    assert!(keys.insert(child));
    assert!(!keys.insert(ErnParser::new(base.to_string()).parse()?));
    Ok(())
}

#[test]
fn hashes_preserve_identity_and_include_the_path() -> Result<(), ErnError> {
    fn hash(value: &impl Hash) -> u64 {
        let mut state = DefaultHasher::new();
        value.hash(&mut state);
        state.finish()
    }
    let base = Ern::with_root(POOL)?;
    let child = base.add_part("child")?;
    let sibling = base.add_part("sibling")?;
    assert_eq!(
        hash(&child),
        hash(&ErnParser::new(child.to_string()).parse()?)
    );
    assert_ne!(hash(&child), hash(&sibling));
    assert_ne!(hash(child.parts()), hash(sibling.parts()));
    Ok(())
}

#[test]
fn builder_preserves_a_formed_root() -> anyhow::Result<()> {
    // Create an ERN (Entity Resource Name) using the ErnBuilder with specified components
    let ern: Result<Ern, ErnError> = ErnBuilder::new()
        .with::<Domain>("acton-internal")?
        .with::<Category>("hr")?
        .with::<Account>("company123")?
        .with::<EntityRoot>("root_01h455vb4pex5vsknk084sn02q")?
        .with::<Part>("departmentA")?
        .with::<Part>("team1")?
        .build();

    // Verify the constructed ERN (Entity Resource Name) matches the expected value
    assert!(
        ern.is_ok(),
        "ern:acton-internal:hr:company123:root_01h455vb4pex5vsknk084sn02q/departmentA/team1"
    );
    let ern = ern?;
    assert_eq!(ern.domain().to_string(), "acton-internal");
    assert_eq!(ern.category().to_string(), "hr");
    assert_eq!(ern.account().to_string(), "company123");
    assert_eq!(ern.parts().to_string(), "departmentA/team1");
    assert_eq!(ern.root().as_str(), "root_01h455vb4pex5vsknk084sn02q");
    Ok(())
}

#[cfg(not(feature = "std"))]
#[test]
fn bare_names_require_a_source_of_time_and_entropy() -> Result<(), ErnError> {
    let builder = ErnBuilder::new()
        .with::<Domain>("acton")?
        .with::<Category>("service")?
        .with::<Account>("tenant")?;
    assert!(matches!(
        builder.with::<EntityRoot>("worker"),
        Err(ErnError::IdGenerationFailure(_))
    ));
    let parent = Ern::with_root(POOL)?;
    for result in [
        Ern::with_root("worker"),
        parent.with_new_root("worker"),
        ErnParser::new("ern:acton:service:tenant:worker/inbox".into()).parse(),
    ] {
        assert!(matches!(result, Err(ErnError::IdGenerationFailure(_))));
    }
    Ok(())
}

#[cfg(feature = "std")]
#[test]
fn test_v7() -> anyhow::Result<()> {
    // Create an ERN (Entity Resource Name) using the ErnBuilder with specified components
    let ern_left: Result<Ern, ErnError> = ErnBuilder::new()
        .with::<Domain>("acton-internal".to_string())?
        .with::<Category>("hr".to_string())?
        .with::<Account>("company123".to_string())?
        .with::<EntityRoot>("root".to_string())?
        .with::<Part>("departmentA".to_string())?
        .with::<Part>("team1".to_string())?
        .build();

    let ern_right: Result<Ern, ErnError> = ErnBuilder::new()
        .with::<Domain>("acton-internal".to_string())?
        .with::<Category>("hr".to_string())?
        .with::<Account>("company123".to_string())?
        .with::<EntityRoot>("root".to_string())?
        .with::<Part>("departmentA".to_string())?
        .with::<Part>("team1".to_string())?
        .build();

    // Verify the constructed ERN (Entity Resource Name) matches the expected value
    assert!(ern_left.is_ok());
    assert!(ern_right.is_ok());
    assert_ne!(ern_left?, ern_right?);
    Ok(())
}

#[test]
fn test_v5() -> anyhow::Result<()> {
    // Create an ERN (Entity Resource Name) using the ErnBuilder with specified components
    let ern_left: Result<Ern, ErnError> = ErnBuilder::new()
        .with::<Domain>("acton-internal".to_string())?
        .with::<Category>("hr".to_string())?
        .with::<Account>("company123".to_string())?
        .with::<SHA1Name>("same")?
        .with::<Part>("departmentA".to_string())?
        .with::<Part>("team1".to_string())?
        .build();

    let ern_right: Result<Ern, ErnError> = ErnBuilder::new()
        .with::<Domain>("acton-internal".to_string())?
        .with::<Category>("hr".to_string())?
        .with::<Account>("company123".to_string())?
        .with::<SHA1Name>("same")?
        .with::<Part>("departmentA".to_string())?
        .with::<Part>("team1".to_string())?
        .build();

    // Verify the constructed ERN (Entity Resource Name) matches the expected value
    assert!(ern_left.is_ok());
    assert!(ern_right.is_ok());
    // Compare individual components instead of the full string
    let left = ern_left?;
    let right = ern_right?;
    assert_eq!(left.domain(), right.domain());
    assert_eq!(left.category(), right.category());
    assert_eq!(left.account(), right.account());
    assert_eq!(left.parts(), right.parts());
    assert_eq!(left.root(), right.root());
    Ok(())
}

/// Regression test for https://github.com/govcraft/acton-ern/issues/5.
///
/// This is the call sequence `acton-reactive`'s `ActorConfig::new` uses to derive a
/// supervised child's identity from its parent.
#[test]
fn test_ern_round_trip_and_add() -> anyhow::Result<()> {
    let parent = Ern::with_root(POOL)?;
    let reparsed = ErnParser::new(parent.to_string()).parse()?;
    assert_eq!(parent, reparsed, "parser should round-trip Display output");

    let child = (parent.clone() + Ern::with_root(WORKER)?)?;
    assert!(
        child.to_string().contains("worker"),
        "child should carry its own name"
    );
    Ok(())
}

/// Deriving a child from a parent must go through the parent's real root, so the child
/// is recognizably descended from it rather than from a corrupted copy.
#[test]
fn test_derived_child_keeps_parent_identity() -> anyhow::Result<()> {
    let parent = Ern::with_root(POOL)?;
    let parent_id = ErnParser::new(parent.to_string()).parse()?;
    let child = (parent_id + Ern::with_root(WORKER)?)?;

    assert_eq!(child.root(), parent.root());
    assert!(child.is_child_of(&parent));
    assert_eq!(child.parent().as_ref(), Some(&parent));
    Ok(())
}

/// The name accessor is what makes a supervision-style child identity deterministic:
/// derive from the parent's ERN plus the child's *name*, never the child's minted root.
#[cfg(feature = "std")]
#[test]
fn test_deterministic_child_by_name() -> anyhow::Result<()> {
    let parent = Ern::with_root("pool")?;

    // Two independently minted "worker" ERNs differ, but share a name
    let a = Ern::with_root("worker")?;
    let b = Ern::with_root("worker")?;
    assert_ne!(a, b);
    assert_eq!(a.name(), "worker");
    assert_eq!(a.name(), b.name());

    // Deriving by name is stable across both of them
    let child_a = parent.add_part(a.name())?;
    let child_b = parent.add_part(b.name())?;
    assert_eq!(child_a, child_b);
    assert!(child_a.is_child_of(&parent));
    assert!(child_a.to_string().ends_with("/worker"));

    // Folding the whole root is not stable, which is why Add is the wrong tool here
    assert_ne!((parent.clone() + a)?, (parent + b)?);
    Ok(())
}

#[cfg(feature = "std")]
#[test]
fn test_name_is_empty_for_default_root() {
    assert_eq!(Ern::default().name(), "");
}

#[test]
fn test_add_part_with_limit_allows_deep_hierarchies() -> anyhow::Result<()> {
    let mut ern = Ern::with_root(POOL)?;

    // The default bound stops at DEFAULT_MAX_PARTS
    for i in 0..DEFAULT_MAX_PARTS {
        ern = ern.add_part(format!("level{i}"))?;
    }
    assert!(ern.add_part("one_too_many").is_err());

    // A caller-chosen bound carries on from there
    for i in DEFAULT_MAX_PARTS..32 {
        ern = ern.add_part_with_limit(format!("level{i}"), 64)?;
    }
    assert_eq!(ern.parts().len(), 32);

    // And the deeper ERN still round-trips, since parsing imposes no depth limit
    assert_eq!(ErnParser::new(ern.to_string()).parse()?, ern);
    Ok(())
}

#[test]
fn test_add_part_with_limit_still_bounds() -> anyhow::Result<()> {
    let ern = Ern::with_root(POOL)?.add_part("a")?;

    let err = ern.add_part_with_limit("b", 1).unwrap_err();
    assert!(err.to_string().contains("cannot exceed maximum of 1 parts"));
    Ok(())
}

#[test]
fn test_parser() -> anyhow::Result<()> {
    // Create an ErnParser with a specific ERN (Entity Resource Name) string
    let parser: ErnParser = ErnParser::new(
        "ern:acton-internal:hr:company123:root_01h455vb4pex5vsknk084sn02q/departmentA/team1"
            .to_string(),
    );

    // Parse the ERN (Entity Resource Name) string into its components
    let result = parser.parse();

    // Verify the parser returns a successful result
    assert!(
        result.is_ok(),
        "Parser should return Ok, but returned Err with message: {:?}",
        result.err()
    );

    // Extract the components from the result
    let ern = result.unwrap();

    // Verify each component matches the expected value
    assert_eq!(
        ern.domain().to_string(),
        "acton-internal",
        "Domain should be 'acton-internal'"
    );
    assert_eq!(ern.category().to_string(), "hr", "Category should be 'hr'");
    assert_eq!(
        ern.account().to_string(),
        "company123",
        "Account should be 'company123'"
    );
    assert_eq!(
        ern.parts().to_string(),
        "departmentA/team1",
        "Parts should match expected values"
    );
    Ok(())
}
