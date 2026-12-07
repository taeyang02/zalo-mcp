#![forbid(unsafe_code)]

pub const MAX_MESSAGES: u32 = 50;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Read,
    Send,
    Export,
}

#[derive(Clone, Debug)]
pub struct Policy {
    allowed_conversations: Vec<String>,
}

impl Policy {
    pub fn new(allowed_conversations: Vec<String>) -> Self {
        Self {
            allowed_conversations,
        }
    }

    pub fn authorize(&self, action: Action, conversation: &str) -> bool {
        action == Action::Read
            && !conversation.is_empty()
            && self
                .allowed_conversations
                .iter()
                .any(|id| id == conversation)
    }

    pub fn permits_limit(limit: u32) -> bool {
        (1..=MAX_MESSAGES).contains(&limit)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_to_deny() {
        let policy = Policy::new(vec![]);
        assert!(!policy.authorize(Action::Read, "test"));
    }

    #[test]
    fn explicit_acl_only() {
        let policy = Policy::new(vec!["test".into()]);
        assert!(policy.authorize(Action::Read, "test"));
        for id in ["", "*", "TEST", "test/other", "other"] {
            assert!(!policy.authorize(Action::Read, id));
        }
        assert!(!policy.authorize(Action::Send, "test"));
        assert!(!policy.authorize(Action::Export, "test"));
    }

    #[test]
    fn bounds() {
        assert!(!Policy::permits_limit(0));
        assert!(Policy::permits_limit(1));
        assert!(Policy::permits_limit(50));
        assert!(!Policy::permits_limit(51));
        assert!(!Policy::permits_limit(u32::MAX));
    }
}
