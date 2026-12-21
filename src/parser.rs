use alloc::string::String;
use core::str::FromStr;

use crate::errors::ErnError;
use crate::model::{Ern, Part};

/// A parser for converting ERN strings into structured `Ern` objects.
///
/// The `ErnParser` takes an ERN string in the format `ern:domain:category:account:root/part1/part2/...`
/// and parses it into its constituent components, performing validation on each part.
pub struct ErnParser {
    /// The ERN string to be parsed.
    ern: String,
}

impl ErnParser {
    /// Creates a new `ErnParser` for the given ERN string.
    ///
    /// # Arguments
    ///
    /// * `ern` - The ERN string to parse, in the format `ern:domain:category:account:root/part1/part2/...`
    ///
    /// # Example
    ///
    /// ```
    /// # use acton_ern::prelude::*;
    /// let parser = ErnParser::new("ern:my-app:users:tenant123:profile_01h455vb4pex5vsknk084sn02q/settings".to_string());
    /// ```
    pub fn new(ern: String) -> Self {
        Self { ern }
    }

    /// Parses the ERN string into a structured `Ern` object.
    ///
    /// This method validates the ERN format, extracts each component, and ensures
    /// all parts meet the validation requirements.
    ///
    /// # Returns
    ///
    /// * `Ok(Ern)` - A structured Ern object containing all the parsed components
    /// * `Err(ErnError)` - If the ERN string is invalid or any component fails validation
    ///
    /// # Example
    ///
    /// ```
    /// # use acton_ern::prelude::*;
    /// # fn main() -> Result<(), ErnError> {
    /// let parser = ErnParser::new("ern:my-app:users:tenant123:profile_01h455vb4pex5vsknk084sn02q/settings".to_string());
    /// let ern = parser.parse()?;
    ///
    /// assert_eq!(ern.domain().as_str(), "my-app");
    /// assert_eq!(ern.category().as_str(), "users");
    /// assert_eq!(ern.account().as_str(), "tenant123");
    /// assert_eq!(ern.parts().to_string(), "settings");
    /// # Ok(())
    /// # }
    /// ```
    pub fn parse(&self) -> Result<Ern, ErnError> {
        self.ern.parse()
    }
}

/// Parses a borrowed ERN, allocating only for the owned components and result.
///
/// A bare root requests automatic UUIDv7 generation and requires `std`.
///
/// ```
/// # use acton_ern::prelude::*;
/// # fn main() -> Result<(), ErnError> {
/// let text = "ern:fleet:devices:team:sensor_01h455vb4pex5vsknk084sn02q/zone/temp";
/// let ern: Ern = text.parse()?;
/// assert_eq!(ern.name(), "sensor");
/// assert_eq!(ern.to_string(), text);
/// # Ok(())
/// # }
/// ```
impl FromStr for Ern {
    type Err = ErnError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let mut fields = text.splitn(5, ':');
        let [
            Some("ern"),
            Some(domain),
            Some(category),
            Some(account),
            Some(root_path),
        ] = core::array::from_fn(|_| fields.next())
        else {
            return Err(ErnError::InvalidFormat);
        };

        let mut path = root_path.split('/');
        let root = path.next().ok_or(ErnError::InvalidFormat)?;
        Ok(Self::new(
            domain.parse()?,
            category.parse()?,
            account.parse()?,
            root.parse()?,
            path.map(Part::from_str).collect::<Result<_, _>>()?,
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::ToString;

    const POOL: &str = "pool_01h455vb4pex5vsknk084sn02q";

    #[test]
    fn test_valid_ern_parsing() {
        let ern_str =
            "ern:custom:service:account123:root_01h455vb4pex5vsknk084sn02q/resource/subresource"
                .to_string();
        let parser: ErnParser = ErnParser::new(ern_str);
        let result = parser.parse();

        assert!(result.is_ok());
        let ern = result.unwrap();
        assert_eq!(ern.domain().as_str(), "custom");
    }

    #[test]
    fn test_invalid_ern_format() {
        assert_eq!(
            "invalid:ern:format".parse::<Ern>(),
            Err(ErnError::InvalidFormat)
        );
    }

    #[test]
    fn empty_segments_are_not_discarded() {
        for path in ["/", "//item", "/item/", "/item//child"] {
            let text = alloc::format!("ern:app:queue:account:{POOL}{path}");
            assert!(matches!(
                text.parse::<Ern>(),
                Err(ErnError::ParseFailure("Part", _))
            ));
        }
    }

    #[test]
    fn test_ern_with_invalid_part() {
        let ern_str = "ern:domain:category:account:root_01h455vb4pex5vsknk084sn02q/invalid:part";
        let parser: ErnParser = ErnParser::new(ern_str.to_string());
        assert_eq!(parser.parse(), Err(ErnError::InvalidPartFormat));
    }

    #[test]
    fn test_parse_round_trips_display_output() -> anyhow::Result<()> {
        let ern = Ern::with_root(POOL)?;
        let reparsed = ErnParser::new(ern.to_string()).parse()?;

        assert_eq!(ern, reparsed);
        assert_eq!(ern.to_string(), reparsed.to_string());
        Ok(())
    }

    #[test]
    fn test_parse_round_trips_with_parts() -> anyhow::Result<()> {
        let ern = Ern::with_root(POOL)?
            .add_part("worker")?
            .add_part("inbox")?;
        let reparsed = ErnParser::new(ern.to_string()).parse()?;

        assert_eq!(ern, reparsed);
        Ok(())
    }

    #[test]
    fn test_parse_is_idempotent() -> anyhow::Result<()> {
        // Repeated parses previously grew the prefix and minted a new suffix each time.
        let expected = Ern::with_root(POOL)?.to_string();
        let mut current = expected.clone();

        for _ in 0..5 {
            current = ErnParser::new(current).parse()?.to_string();
            assert_eq!(current, expected);
        }
        Ok(())
    }

    #[cfg(feature = "std")]
    #[test]
    fn test_parse_mints_root_for_bare_name() -> anyhow::Result<()> {
        // A bare name is not a formed identifier, so it still receives a fresh suffix.
        let ern =
            ErnParser::new("ern:custom:service:account123:root/resource".to_string()).parse()?;

        assert!(ern.root().as_str().starts_with("root_"));
        assert_ne!(ern.root().as_str(), "root");
        Ok(())
    }

    #[test]
    fn test_ern_parsing_with_owned_string() {
        let ern_str =
            String::from("ern:custom:service:account123:root_01h455vb4pex5vsknk084sn02q/resource");
        let parser: ErnParser = ErnParser::new(ern_str);
        let result = parser.parse();
        assert!(result.is_ok());
    }
}
