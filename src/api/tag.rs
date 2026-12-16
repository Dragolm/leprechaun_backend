use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_TAG_ID: AtomicU64 = AtomicU64::new(1);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TagId {
    id: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tag {
    id: TagId,
    name: String,
    // description: Option<String>,
}

impl Tag {
    fn new(name: String) -> Self {
        Tag {
            id: TagId {
                id: NEXT_TAG_ID.fetch_add(1, Ordering::Relaxed),
            },
            name,
        }
    }

    pub fn get_id(&self) -> TagId {
        self.id
    }

    pub fn get_name(&self) -> String {
        self.name.clone()
    }

    pub fn set_name(&mut self, name: String) {
        self.name = name;
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn check_tag_constructor() {
        let tag = Tag::new("name".to_string());
        assert_eq!(tag.name, "name");
    }

    #[test]
    fn check_getter_functions() {
        let tag = Tag::new("name".to_string());
        assert_eq!(tag.get_name(), "name");
    }

    #[test]
    fn check_budget_setter_functions() {
        let mut tag = Tag::new("name".to_string());
        tag.set_name("namy".to_string());
        assert_eq!(tag.name, "namy")
    }
}
