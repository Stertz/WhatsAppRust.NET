//! Status updates ("Status"). WhatsApp leaves to who posts the choice of the people, so the bridge sends to the ones
//! the privacy set on the phone allows, among the contacts saved in its address book.

use std::collections::{HashMap, HashSet};

use whatsapp_rust::waproto::whatsapp::sync_action_value::StatusPrivacyAction;
use whatsapp_rust::waproto::whatsapp::sync_action_value::status_privacy_action::StatusDistributionMode as Mode;
use whatsapp_rust::{Jid, StatusPrivacySetting};

use crate::directory::Names;
use crate::session::Session;

pub struct Audience {
    pub privacy: StatusPrivacySetting,
    pub people: Vec<Jid>,
    /// Whether the phone already told the privacy it uses; until then it is the one WhatsApp starts with, all contacts.
    pub known: bool,
}

pub async fn audience(session: &Session) -> Audience {
    let action = session.client.status().audience();
    let mut saved = contacts(&session.names());
    // The privacy may name people by their private id, and the address book by the number.
    let mut numbers = HashMap::new();
    for jid in saved.iter().chain(&listed(action.as_deref())) {
        if let Ok(Some(entry)) = session.client.get_lid_pn_entry(jid).await {
            numbers.insert(entry.lid.to_string(), entry.phone_number.to_string());
        }
    }
    let me = session.client.persistence_manager().get_device_snapshot();
    let mine: HashSet<String> = [&me.pn, &me.lid].into_iter().flatten().map(|x| x.user.to_string()).collect();
    saved.retain(|x| !mine.contains(x.user.as_str()));
    choose(saved, action.as_deref(), &numbers)
}

/// The people saved on the phone; the others have only the name they chose for themselves.
fn contacts(names: &[Names]) -> Vec<Jid> {
    let named = |x: &Option<String>| x.as_deref().is_some_and(|x| !x.is_empty());
    names
        .iter()
        .filter(|x| named(&x.full_name) || named(&x.first_name))
        .filter_map(|x| x.jid.parse::<Jid>().ok())
        .filter(|x| x.is_pn() || x.is_lid())
        .collect()
}

/// The people the privacy names: in its own list, and in the lists chosen on the phone.
fn listed(action: Option<&StatusPrivacyAction>) -> Vec<Jid> {
    let Some(action) = action else { return Vec::new() };
    action
        .user_jid
        .iter()
        .chain(action.custom_lists.iter().filter(|x| x.is_selected == Some(true)).flat_map(|x| &x.user_jid))
        .filter_map(|x| x.parse::<Jid>().ok())
        .filter(|x| x.is_pn() || x.is_lid())
        .collect()
}

fn choose(saved: Vec<Jid>, action: Option<&StatusPrivacyAction>, numbers: &HashMap<String, String>) -> Audience {
    let person = |x: &Jid| numbers.get(x.user.as_str()).cloned().unwrap_or_else(|| x.user.to_string());
    let once = |people: Vec<Jid>| {
        let mut seen = HashSet::new();
        people.into_iter().filter(|x| seen.insert(person(x))).collect::<Vec<_>>()
    };
    let mode = action.and_then(|x| x.mode);
    let (privacy, people) = if action.is_none() || mode == Some(Mode::CONTACTS.into()) {
        (StatusPrivacySetting::Contacts, once(saved))
    } else if mode == Some(Mode::DENY_LIST.into()) {
        let denied: HashSet<String> = listed(action).iter().map(person).collect();
        (StatusPrivacySetting::DenyList, once(saved).into_iter().filter(|x| !denied.contains(&person(x))).collect())
    } else {
        // Chosen people, close friends and custom lists: only who is named. A mode not known here names nobody
        // rather than everybody.
        (StatusPrivacySetting::AllowList, once(listed(action)))
    };
    Audience { privacy, people, known: action.is_some() }
}

#[cfg(test)]
mod tests {
    use super::*;
    use whatsapp_rust::waproto::whatsapp::sync_action_value::status_privacy_action::CustomList;

    fn jid(text: &str) -> Jid {
        text.parse().unwrap()
    }

    fn privacy(mode: Mode, people: &[&str]) -> StatusPrivacyAction {
        let mut action = StatusPrivacyAction::default();
        action.mode = Some(mode.into());
        action.user_jid = people.iter().map(ToString::to_string).collect();
        action
    }

    fn chosen(action: Option<&StatusPrivacyAction>) -> (StatusPrivacySetting, Vec<String>) {
        // Ana is saved twice, by the number and by the private id.
        let saved = ["1@s.whatsapp.net", "91@lid", "2@s.whatsapp.net", "3@s.whatsapp.net"].map(jid).to_vec();
        let numbers = HashMap::from([("91".to_owned(), "1".to_owned()), ("92".to_owned(), "2".to_owned())]);
        let audience = choose(saved, action, &numbers);
        assert_eq!(audience.known, action.is_some());
        (audience.privacy, audience.people.iter().map(ToString::to_string).collect())
    }

    #[test]
    fn a_status_goes_only_to_the_people_the_phone_allows() {
        let everyone = vec!["1@s.whatsapp.net".to_owned(), "2@s.whatsapp.net".into(), "3@s.whatsapp.net".into()];
        assert_eq!(chosen(None), (StatusPrivacySetting::Contacts, everyone.clone()));
        assert_eq!(
            chosen(Some(&privacy(Mode::CONTACTS, &["2@s.whatsapp.net"]))),
            (StatusPrivacySetting::Contacts, everyone)
        );
        // Hidden from someone named by the private id.
        assert_eq!(
            chosen(Some(&privacy(Mode::DENY_LIST, &["92@lid", "3@s.whatsapp.net"]))),
            (StatusPrivacySetting::DenyList, vec!["1@s.whatsapp.net".to_owned()])
        );
        assert_eq!(
            chosen(Some(&privacy(Mode::ALLOW_LIST, &["92@lid"]))),
            (StatusPrivacySetting::AllowList, vec!["92@lid".to_owned()])
        );
        assert_eq!(chosen(Some(&StatusPrivacyAction::default())), (StatusPrivacySetting::AllowList, vec![]));
    }

    #[test]
    fn only_the_chosen_custom_lists_get_a_status() {
        let list = |selected, person: &str| {
            let mut list = CustomList::default();
            list.is_selected = Some(selected);
            list.user_jid = vec![person.to_owned()];
            list
        };
        let mut action = privacy(Mode::CUSTOM_LIST, &[]);
        action.custom_lists = vec![list(true, "2@s.whatsapp.net"), list(false, "3@s.whatsapp.net")];
        assert_eq!(chosen(Some(&action)), (StatusPrivacySetting::AllowList, vec!["2@s.whatsapp.net".to_owned()]));
    }

    #[test]
    fn only_people_saved_on_the_phone_are_contacts() {
        let saved = Names { full_name: Some("Ana".into()), ..Names::of("1@s.whatsapp.net") };
        let removed =
            Names { full_name: Some(String::new()), push_name: Some("Bia".into()), ..Names::of("2@s.whatsapp.net") };
        let group = Names { full_name: Some("Equipe".into()), ..Names::of("3@g.us") };
        assert_eq!(contacts(&[saved, removed, group]), [jid("1@s.whatsapp.net")]);
    }
}
