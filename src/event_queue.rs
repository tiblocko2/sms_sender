use dashmap::DashMap;

#[derive(Clone)]
pub struct EventQueue {
    inner: DashMap<String, String>, // phone -> code
}

impl EventQueue {
    pub fn new() -> Self {
        Self {
            inner: DashMap::new(),
        }
    }

    pub fn insert(&self, phone: String, code: String) {
        self.inner.insert(phone, code);
    }

    pub fn pop_any(&self) -> Option<(String, String)> {
        if let Some(entry) = self.inner.iter().next() {
            let key = entry.key().clone();
            let value = entry.value().clone();
            self.inner.remove(&key);
            Some((key, value))
        } else {
            None
        }
    }

    pub fn len(&self) -> usize {
        self.inner.len()
    }
}