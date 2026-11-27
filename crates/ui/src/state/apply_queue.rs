/// Tracks user edits independently from requests that may finish out of order.
#[derive(Clone, Copy, Default)]
pub(super) struct ApplyQueue {
    pub revision: u64,
    pub pending: bool,
    pub blocked: bool,
}

impl ApplyQueue {
    pub fn request(&mut self) {
        self.revision += 1;
        self.pending = true;
    }

    pub fn ready(self) -> bool {
        self.pending && !self.blocked
    }

    pub fn complete(&mut self, revision: u64) -> bool {
        if self.revision != revision {
            return false;
        }
        self.pending = false;
        true
    }

    pub fn reset(&mut self) {
        self.revision += 1;
        self.pending = false;
        self.blocked = false;
    }
}

#[cfg(test)]
mod tests {
    use super::ApplyQueue;

    #[test]
    fn every_edit_is_ready_immediately() {
        let mut queue = ApplyQueue::default();
        queue.request();
        assert!(queue.ready());
        queue.request();
        assert!(queue.ready());
        assert_eq!(queue.revision, 2);
    }

    #[test]
    fn edits_during_a_write_remain_pending() {
        let mut queue = ApplyQueue::default();
        queue.request();
        let sent = queue.revision;
        queue.request();
        assert!(!queue.complete(sent));
        assert!(queue.ready());
        assert!(queue.complete(queue.revision));
        assert!(!queue.ready());
    }

    #[test]
    fn failure_blocks_later_edits_until_a_fresh_read() {
        let mut queue = ApplyQueue::default();
        queue.request();
        queue.blocked = true;
        queue.request();
        assert!(!queue.ready());
        let stale = queue.revision;
        queue.reset();
        queue.request();
        assert!(!queue.complete(stale));
        assert!(queue.ready());
    }
}
