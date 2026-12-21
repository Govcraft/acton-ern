/// Slices of the original input before component validation. A missing path
/// and a trailing slash are different: the latter has an empty, invalid part.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Fields<'a> {
    pub domain: &'a str,
    pub category: &'a str,
    pub account: &'a str,
    pub root: &'a str,
    pub path: Option<&'a str>,
}

impl<'a> Fields<'a> {
    pub fn split(text: &'a str) -> Option<Self> {
        let mut fields = text.splitn(5, ':');
        if fields.next()? != "ern" {
            return None;
        }
        let domain = fields.next()?;
        let category = fields.next()?;
        let account = fields.next()?;
        let root_path = fields.next()?;
        let (root, path) = match root_path.split_once('/') {
            Some((root, path)) => (root, Some(path)),
            None => (root_path, None),
        };
        Some(Self {
            domain,
            category,
            account,
            root,
            path,
        })
    }

    pub fn parts(&self) -> impl DoubleEndedIterator<Item = &'a str> + Clone + use<'a> {
        self.path.into_iter().flat_map(|path| path.split('/'))
    }
}
