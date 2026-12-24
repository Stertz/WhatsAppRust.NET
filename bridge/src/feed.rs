//! The events of the session on their way to the app: one stream, in order, each one kept until the app stored it.

use std::collections::{HashMap, VecDeque};
use std::sync::Mutex;
use std::time::Duration;

use serde_json::Value;
use tokio::sync::{Notify, oneshot};

/// How long the app has to answer an event before it counts as failed.
const ANSWER_WITHIN: Duration = Duration::from_secs(120);
/// An event the app could not store is offered again this many times, with these pauses.
const PAUSES: [Duration; 2] = [Duration::from_secs(2), Duration::from_secs(10)];

/// One event in the shape the app reads.
#[derive(Debug, Clone, PartialEq)]
pub struct Signal {
    pub kind: &'static str,
    pub data: Value,
}

impl Signal {
    pub fn new(kind: &'static str, data: Value) -> Self {
        Self { kind, data }
    }

    /// Activity of the moment: worthless later, so it is not kept while nobody listens.
    fn is_momentary(&self) -> bool {
        matches!(self.kind, "Presence" | "ChatPresence")
    }

    /// Says only that names changed: one waiting signal covers any number of changes.
    fn is_reminder(&self) -> bool {
        matches!(self.kind, "Contact" | "PushName" | "BusinessName" | "AppStateSyncComplete")
    }
}

struct Entry {
    sequence: u64,
    signal: Signal,
    stored: Option<oneshot::Sender<bool>>,
}

#[derive(Default)]
struct State {
    waiting: VecDeque<Entry>,
    answers: HashMap<u64, oneshot::Sender<bool>>,
    sequence: u64,
    subscriber: u32,
    listening: bool,
}

#[derive(Default)]
pub struct Feed {
    state: Mutex<State>,
    changed: Notify,
}

/// What the subscriber gets: the number of the event, the event, and where its answer arrives.
pub struct Offer {
    entry: Entry,
    answer: oneshot::Receiver<bool>,
}

impl Offer {
    pub fn sequence(&self) -> u64 {
        self.entry.sequence
    }

    pub fn signal(&self) -> &Signal {
        &self.entry.signal
    }
}

impl Feed {
    fn state(&self) -> std::sync::MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    pub fn push(&self, signal: Signal) {
        self.add(signal, None);
    }

    /// Queues the event and waits until the app stored it. WhatsApp is only told the message arrived after that.
    pub async fn store(&self, signals: Vec<Signal>) -> bool {
        let answers: Vec<_> = signals
            .into_iter()
            .map(|signal| {
                let (stored, answer) = oneshot::channel();
                self.add(signal, Some(stored));
                answer
            })
            .collect();
        let mut all = true;
        for answer in answers {
            all &= answer.await.unwrap_or(false);
        }
        all
    }

    fn add(&self, signal: Signal, stored: Option<oneshot::Sender<bool>>) {
        {
            let mut state = self.state();
            if signal.is_momentary() && !state.listening
                || signal.is_reminder() && state.waiting.iter().any(|x| x.signal.kind == signal.kind)
            {
                return;
            }
            state.sequence += 1;
            let sequence = state.sequence;
            state.waiting.push_back(Entry { sequence, signal, stored });
        }
        self.changed.notify_waiters();
    }

    /// Starts a subscription. The newest one takes over: an app that lost its connection subscribes again.
    pub fn subscribe(&self) -> u32 {
        let id = {
            let mut state = self.state();
            state.subscriber += 1;
            state.listening = true;
            state.subscriber
        };
        self.changed.notify_waiters();
        id
    }

    pub fn unsubscribe(&self, id: u32) {
        let mut state = self.state();
        if state.subscriber == id {
            state.listening = false;
        }
    }

    /// The next event for the subscription, or `None` once another one took over.
    pub async fn next(&self, id: u32) -> Option<Offer> {
        loop {
            let changed = self.changed.notified();
            tokio::pin!(changed);
            changed.as_mut().enable();
            {
                let mut state = self.state();
                if state.subscriber != id {
                    return None;
                }
                if let Some(entry) = state.waiting.pop_front() {
                    let (sender, answer) = oneshot::channel();
                    state.answers.insert(entry.sequence, sender);
                    return Some(Offer { entry, answer });
                }
            }
            changed.await;
        }
    }

    /// Waits for the answer to the event. Returns the pause to make before offering it again, when it must be.
    pub async fn settle(&self, offer: &mut Offer, attempt: usize) -> Option<Duration> {
        let stored = matches!(tokio::time::timeout(ANSWER_WITHIN, &mut offer.answer).await, Ok(Ok(true)));
        let entry = &mut offer.entry;
        let mut state = self.state();
        state.answers.remove(&entry.sequence);
        if !stored && let Some(pause) = PAUSES.get(attempt) {
            let (sender, answer) = oneshot::channel();
            state.answers.insert(entry.sequence, sender);
            offer.answer = answer;
            return Some(*pause);
        }
        if !stored {
            log::warn!("The app did not store event {} ({}).", entry.sequence, entry.signal.kind);
        }
        if let Some(waiting) = entry.stored.take() {
            let _ = waiting.send(stored);
        }
        None
    }

    /// Puts back an event whose subscription ended before the answer: the next one gets it first.
    pub fn restore(&self, offer: Offer) {
        let mut state = self.state();
        state.answers.remove(&offer.entry.sequence);
        state.waiting.push_front(offer.entry);
        drop(state);
        self.changed.notify_waiters();
    }

    /// The answer of the app to an event; false when the event does not wait for one.
    pub fn answer(&self, id: u32, sequence: u64, success: bool) -> bool {
        let mut state = self.state();
        state.subscriber == id && state.answers.remove(&sequence).is_some_and(|waiting| waiting.send(success).is_ok())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::sync::Arc;

    fn signal(kind: &'static str) -> Signal {
        Signal::new(kind, json!({}))
    }

    #[tokio::test]
    async fn a_message_is_confirmed_only_after_the_app_stored_it() {
        let feed = Arc::new(Feed::default());
        let id = feed.subscribe();
        let storing = tokio::spawn({
            let feed = feed.clone();
            async move { feed.store(vec![signal("Message")]).await }
        });
        let mut offer = feed.next(id).await.unwrap();
        assert!(!storing.is_finished());
        assert!(feed.answer(id, offer.sequence(), true));
        assert!(feed.settle(&mut offer, 0).await.is_none());
        assert!(storing.await.unwrap());
    }

    #[tokio::test(start_paused = true)]
    async fn a_message_that_never_stores_is_offered_three_times_and_stays_unconfirmed() {
        let feed = Arc::new(Feed::default());
        let id = feed.subscribe();
        let storing = tokio::spawn({
            let feed = feed.clone();
            async move { feed.store(vec![signal("Message")]).await }
        });
        let mut offer = feed.next(id).await.unwrap();
        for attempt in 0..3 {
            assert!(feed.answer(id, offer.sequence(), false));
            if feed.settle(&mut offer, attempt).await.is_none() {
                assert_eq!(attempt, 2);
                assert!(!storing.await.unwrap());
                return;
            }
        }
        panic!("the event was offered more than three times");
    }

    #[tokio::test]
    async fn an_event_without_answer_goes_to_the_next_subscription_first() {
        let feed = Feed::default();
        let first = feed.subscribe();
        feed.push(signal("Receipt"));
        feed.push(signal("Pin"));
        let lost = feed.next(first).await.unwrap();
        feed.restore(lost);
        let second = feed.subscribe();
        assert!(feed.next(first).await.is_none());
        assert_eq!(feed.next(second).await.unwrap().signal().kind, "Receipt");
        assert_eq!(feed.next(second).await.unwrap().signal().kind, "Pin");
    }

    #[tokio::test]
    async fn activity_is_dropped_without_a_listener_and_reminders_are_joined() {
        let feed = Feed::default();
        feed.push(signal("ChatPresence"));
        feed.push(signal("Contact"));
        feed.push(signal("Contact"));
        feed.push(signal("Archive"));
        let id = feed.subscribe();
        assert_eq!(feed.next(id).await.unwrap().signal().kind, "Contact");
        assert_eq!(feed.next(id).await.unwrap().signal().kind, "Archive");
        assert!(tokio::time::timeout(Duration::from_millis(20), feed.next(id)).await.is_err());
    }
}
