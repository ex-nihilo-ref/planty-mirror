use std::collections::VecDeque;

const MAX_ENTRIES: usize = 200;

pub struct Entry {
    pub seq: u64,
    pub text: String,
}

#[derive(Default)]
pub struct ActivityLog {
    entries: VecDeque<Entry>,
    next_seq: u64,
}

impl ActivityLog {
    pub fn push(&mut self, text: impl Into<String>) {
        self.next_seq += 1;
        self.entries.push_back(Entry {
            seq: self.next_seq,
            text: text.into(),
        });
        if self.entries.len() > MAX_ENTRIES {
            self.entries.pop_front();
        }
    }

    pub fn clear(&mut self) {
        self.entries.clear();
    }

    pub fn iter(&self) -> impl Iterator<Item = &Entry> {
        self.entries.iter()
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

/// "1 plant" / "12 plants"
#[must_use]
pub fn n_plants(n: usize) -> String {
    if n == 1 {
        "1 plant".to_owned()
    } else {
        format!("{n} plants")
    }
}
