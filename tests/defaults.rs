#![cfg(feature = "alloc")]

use acton_ern::prelude::*;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::hint::black_box;

fn hash(value: &impl Hash) -> u64 {
    let mut hasher = DefaultHasher::new();
    value.hash(&mut hasher);
    hasher.finish()
}

#[test]
fn default_components_never_allocate() {
    let allocations = allocation_counter::measure(|| {
        let defaults = (Domain::default(), Category::default(), Account::default());
        let copies = black_box(defaults.clone());
        assert_eq!(copies, defaults);
    });
    assert_eq!(allocations.count_total, 0);
}

#[test]
fn a_default_component_is_the_same_value_as_one_built_from_its_text() {
    let domain = Domain::new("acton").unwrap();
    assert_eq!(Domain::default(), domain);
    assert_eq!(hash(&Domain::default()), hash(&domain));
    assert_eq!(Domain::default().cmp(&domain), core::cmp::Ordering::Equal);
    assert!(Domain::default() < Domain::new("zeta").unwrap());

    let category = Category::new("reactive").unwrap();
    assert_eq!(Category::default(), category);
    assert_eq!(hash(&Category::default()), hash(&category));

    let account = Account::new("component").unwrap();
    assert_eq!(Account::default(), account);
    assert_eq!(hash(&Account::default()), hash(&account));
}

#[test]
fn components_convert_to_and_from_text() {
    assert_eq!(String::from(Domain::default()), "acton");
    assert_eq!(String::from(Category::default()), "reactive");
    assert_eq!(String::from(Account::default()), "component");
    assert_eq!(String::from(Domain::new("custom").unwrap()), "custom");

    assert_eq!(AsRef::<str>::as_ref(&Domain::default()), "acton");
    assert_eq!(AsRef::<str>::as_ref(&Category::default()), "reactive");
    assert_eq!(AsRef::<str>::as_ref(&Account::default()), "component");
    assert_eq!(Domain::from("custom".to_string()).as_str(), "custom");
    assert_eq!(Account::from("team".to_string()).as_str(), "team");
}
