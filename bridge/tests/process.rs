//! Runs the executable as the app does, without reaching WhatsApp.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::time::{Duration, Instant};

const TOKEN: &str = "00112233445566778899aabbccddeeff00112233445566778899aabbccddeeff";

struct Bridge {
    process: Child,
    input: Option<ChildStdin>,
    address: String,
}

impl Bridge {
    fn start(directory: &Path) -> Self {
        let mut process = Command::new(env!("CARGO_BIN_EXE_whatsapp-bridge"))
            .args(["-port", "0", "-state-dir"])
            .arg(directory)
            .env("WHATSAPP_BRIDGE_TOKEN", TOKEN)
            .stdin(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let input = process.stdin.take();
        let address = BufReader::new(process.stderr.take().unwrap())
            .lines()
            .map_while(Result::ok)
            .find_map(|x| x.split_once("listening on http://").map(|x| x.1.to_owned()))
            .expect("the bridge should tell its address");
        assert!(address.starts_with("127.0.0.1:"));
        Self { process, input, address }
    }

    fn open(&self, method: &str, path: &str, token: &str, body: &str) -> BufReader<TcpStream> {
        let mut stream = TcpStream::connect(&self.address).unwrap();
        stream.set_read_timeout(Some(Duration::from_secs(20))).unwrap();
        write!(
            stream,
            "{method} {path} HTTP/1.1\r\nHost: bridge\r\nAuthorization: Bearer {token}\r\nConnection: close\r\n\
             Content-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}",
            body.len()
        )
        .unwrap();
        BufReader::new(stream)
    }

    fn call(&self, method: &str, path: &str, body: &str) -> (u16, String) {
        let mut answer = String::new();
        self.open(method, path, TOKEN, body).read_to_string(&mut answer).unwrap();
        let (head, body) = answer.split_once("\r\n\r\n").unwrap();
        (head[9..12].parse().unwrap(), body.to_owned())
    }

    /// Closes the standard input, as when the app ends, and waits for the process.
    fn stop(mut self) {
        drop(self.input.take());
        let limit = Instant::now() + Duration::from_secs(20);
        while self.process.try_wait().unwrap().is_none() {
            assert!(Instant::now() < limit, "the bridge outlived the app");
            std::thread::sleep(Duration::from_millis(20));
        }
    }
}

impl Drop for Bridge {
    fn drop(&mut self) {
        let _ = self.process.kill();
        let _ = self.process.wait();
    }
}

fn folder(name: &str) -> PathBuf {
    let folder = std::env::temp_dir().join(format!("whatsapp-bridge-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    folder
}

#[test]
fn an_unlinked_session_answers_the_app_and_refuses_what_needs_whatsapp() {
    let directory = folder("offline");
    let bridge = Bridge::start(&directory);
    let mut refused = String::new();
    bridge.open("GET", "/v1/status", &TOKEN.replace('0', "1"), "").read_line(&mut refused).unwrap();
    assert!(refused.starts_with("HTTP/1.1 401"), "{refused}");
    let unlinked = r#"{"isConnected":false,"isLoggedIn":false,"isPaired":false}"#;
    assert_eq!(bridge.call("GET", "/v1/status", ""), (200, unlinked.into()));
    assert_eq!(bridge.call("GET", "/v1/contacts", ""), (200, "[]".into()));
    assert_eq!(bridge.call("POST", "/v1/messages/generate-id", "").0, 200);

    let nobody = r#"{"lid":null,"name":null,"phoneNumber":null}"#;
    assert_eq!(bridge.call("GET", "/v1/profile", ""), (200, nobody.into()));
    assert_eq!(bridge.call("GET", "/v1/labels", ""), (200, "[]".into()));
    assert_eq!(bridge.call("GET", "/v1/settings/link-previews", ""), (200, r#"{"disabled":null}"#.into()));

    let chat = "1555550100000@s.whatsapp.net";
    let key = "AQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQE=";
    // The bodies are the ones the app sends. Each is understood, and refused only for the missing connection.
    for (method, path, body) in [
        ("POST", "/v1/connect", String::new()),
        ("POST", "/v1/session/logout", String::new()),
        (
            "POST",
            "/v1/messages/raw",
            format!(r#"{{"recipient":"{chat}","message":"CgJvaQ==","options":{{"id":"M1"}}}}"#),
        ),
        ("POST", "/v1/messages/raw", format!(r#"{{"recipient":"{chat}","message":"CgJvaQ=="}}"#)),
        (
            "POST",
            "/v1/messages/read",
            format!(
                r#"{{"chatJid":"{chat}","senderJid":"{chat}","ids":["M1"],"timestamp":"2025-12-23T10:00:00+00:00"}}"#
            ),
        ),
        (
            "POST",
            "/v1/history/request",
            format!(
                r#"{{"chatJid":"{chat}","id":"M1","isFromMe":false,"timestamp":"2025-12-23T10:00:00+00:00","count":50}}"#
            ),
        ),
        ("POST", "/v1/media/upload?type=WhatsApp%20Image%20Keys", "bytes".into()),
        (
            "POST",
            "/v1/media/download-to-file",
            r#"{"protobufType":"WAWebProtobufsE2E.ImageMessage","protobuf":""}"#.into(),
        ),
        (
            "POST",
            "/v1/receipts/media-retry",
            format!(r#"{{"chatJid":"{chat}","senderJid":null,"isFromMe":false,"id":"M1","mediaKey":"{key}"}}"#),
        ),
        ("POST", "/v1/app-state/fetch", r#"{"name":"regular_low","fullSync":false,"onlyIfNotSynced":true}"#.into()),
        ("POST", "/v1/app-state/recover", r#"{"name":"regular_high"}"#.into()),
        (
            "POST",
            "/v1/app-state/send",
            format!(
                r#"{{"type":"regular_low","mutations":[{{"index":["pin_v1","{chat}"],"version":5,"value":"CAE="}}]}}"#
            ),
        ),
        ("POST", "/v1/users/info", format!(r#"{{"jids":["{chat}"]}}"#)),
        ("POST", "/v1/users/profile-picture", format!(r#"{{"jid":"{chat}","preview":false}}"#)),
        ("POST", "/v1/users/on-whatsapp", r#"{"phones":["+1555550100000"]}"#.into()),
        ("POST", "/v1/users/presence/subscribe", format!(r#"{{"jid":"{chat}"}}"#)),
        ("PUT", "/v1/profile/photo", "bytes".into()),
        ("GET", "/v1/groups", String::new()),
        ("POST", "/v1/groups", format!(r#"{{"name":"Obra","participants":["{chat}"]}}"#)),
        ("POST", "/v1/groups/leave", r#"{"jid":"444@g.us"}"#.into()),
        (
            "POST",
            "/v1/polls/vote",
            format!(r#"{{"chatJid":"{chat}","id":"P1","creatorJid":null,"secret":"{key}","options":["Sim"]}}"#),
        ),
        ("GET", "/v1/privacy", String::new()),
        ("PUT", "/v1/privacy", r#"{"category":"last","value":"contacts"}"#.into()),
        ("GET", "/v1/blocked", String::new()),
        ("PUT", "/v1/blocked", format!(r#"{{"jid":"{chat}","blocked":true}}"#)),
        ("GET", "/v1/groups/info?jid=444%40g.us", String::new()),
        ("POST", "/v1/groups/participants?jid=444%40g.us", format!(r#"{{"participants":["{chat}"],"action":"add"}}"#)),
        (
            "POST",
            "/v1/groups/participants?jid=444%40g.us",
            format!(r#"{{"participants":["{chat}"],"action":"demote"}}"#),
        ),
        ("PUT", "/v1/groups/photo?jid=444%40g.us", "bytes".into()),
        ("POST", "/v1/presence", r#"{"state":"available"}"#.into()),
        ("POST", "/v1/chats/presence", format!(r#"{{"chatJid":"{chat}","state":"composing","media":"audio"}}"#)),
        ("POST", "/v1/calls/reject", r#"{"callerJid":"77@lid","callId":"C1"}"#.into()),
        ("PUT", "/v1/groups/settings?jid=444%40g.us", r#"{"name":"Obra","onlyAdminsSend":true}"#.into()),
        ("GET", "/v1/groups/invite?jid=444%40g.us", String::new()),
        ("POST", "/v1/groups/invite?jid=444%40g.us", String::new()),
        ("GET", "/v1/groups/invite/info?code=AbC123", String::new()),
        ("POST", "/v1/groups/join", r#"{"code":"https://chat.whatsapp.com/AbC123"}"#.into()),
        ("GET", "/v1/groups/requests?jid=444%40g.us", String::new()),
        ("POST", "/v1/groups/requests?jid=444%40g.us", r#"{"participants":["77@lid"],"approve":true}"#.into()),
        ("DELETE", "/v1/groups/photo?jid=444%40g.us", String::new()),
        ("PUT", "/v1/profile/name", r#"{"text":"Ana"}"#.into()),
        ("PUT", "/v1/profile/about", r#"{"text":""}"#.into()),
        ("DELETE", "/v1/profile/photo", String::new()),
        ("PUT", "/v1/profile/disappearing", r#"{"seconds":86400}"#.into()),
        ("PUT", "/v1/contacts", format!(r#"{{"jid":"{chat}","fullName":"Ana","firstName":null,"onPhone":true}}"#)),
        ("DELETE", "/v1/contacts?jid=1555550100000%40s.whatsapp.net", String::new()),
        ("POST", "/v1/users/presence/unsubscribe", format!(r#"{{"jid":"{chat}"}}"#)),
        ("POST", "/v1/messages/played", format!(r#"{{"chatJid":"{chat}","senderJid":"","ids":["M1"]}}"#)),
        ("POST", "/v1/calls/link", r#"{"video":false}"#.into()),
        ("GET", "/v1/business/profile?jid=77%40lid", String::new()),
        ("GET", "/v1/business/catalog?jid=77%40lid&after=x", String::new()),
        ("PUT", "/v1/labels", r#"{"id":"4","name":"Orçamento","color":3}"#.into()),
        ("DELETE", "/v1/labels?id=4", String::new()),
        ("PUT", "/v1/labels/use", format!(r#"{{"id":"4","chatJid":"{chat}","messageId":null,"on":true}}"#)),
        ("PUT", "/v1/quick-replies", r#"{"id":"1","shortcut":"oi","message":"Olá"}"#.into()),
        ("DELETE", "/v1/quick-replies?id=1", String::new()),
        ("GET", "/v1/account/restriction", String::new()),
        ("GET", "/v1/account/new-chats", String::new()),
        ("POST", "/v1/media/upload?type=WhatsApp%20Chat%20Wallpaper%20Keys", "bytes".into()),
        (
            "POST",
            "/v1/messages/scheduled",
            format!(r#"{{"recipient":"{chat}","message":"CgJvaQ==","sendAt":4102444800}}"#),
        ),
        ("POST", "/v1/messages/scheduled/cancel", format!(r#"{{"chatJid":"{chat}","id":"M1","keyId":"K1"}}"#)),
        ("PUT", "/v1/profile/text-status", r#"{"text":"Busy","emoji":null,"expiresInSeconds":3600}"#.into()),
        ("DELETE", "/v1/profile/text-status", String::new()),
        ("PUT", "/v1/settings/link-previews", r#"{"disabled":true}"#.into()),
        ("PUT", "/v1/settings/keep-archived", r#"{"keep":true}"#.into()),
        ("PUT", "/v1/favorites", format!(r#"{{"chats":["{chat}","444@g.us"]}}"#)),
        ("POST", "/v1/chats/clear", format!(r#"{{"jid":"{chat}","deleteStarred":false,"deleteMedia":true}}"#)),
        ("POST", "/v1/chats/delete", format!(r#"{{"jid":"{chat}","deleteMedia":true}}"#)),
        ("PUT", "/v1/chats/lock", format!(r#"{{"jid":"{chat}","locked":true}}"#)),
        ("PUT", "/v1/status-updates/mute", format!(r#"{{"jid":"{chat}","muted":true}}"#)),
        ("POST", "/v1/users/username", r#"{"username":"alice","key":null}"#.into()),
        ("POST", "/v1/communities/leave", r#"{"jid":"444@g.us"}"#.into()),
        (
            "POST",
            "/v1/communities/subgroups/join",
            r#"{"communityJid":"444@g.us","subgroupJid":"555@g.us","kind":"regular"}"#.into(),
        ),
        ("PUT", "/v1/communities/suggestions", r#"{"jid":"444@g.us","enabled":true}"#.into()),
        ("GET", "/v1/newsletters/capabilities?jid=123%40newsletter", String::new()),
        ("GET", "/v1/newsletters/capabilities/all", String::new()),
    ] {
        let (status, answer) = bridge.call(method, path, &body);
        assert_eq!(status, 409, "{method} {path}: {answer}");
    }
    for (path, body) in [
        ("/v1/messages/raw", r#"{"recipient":"nobody","message":"CgJvaQ=="}"#),
        ("/v1/messages/scheduled", r#"{"recipient":"77@lid","message":"","sendAt":4102444800}"#),
        ("/v1/messages/scheduled/cancel", r#"{"chatJid":"77@lid","id":"M1","keyId":""}"#),
        ("/v1/app-state/send", r#"{"type":"regular_low","mutations":[{"index":["other"],"version":1,"value":""}]}"#),
        ("/v1/presence", r#"{"state":"away"}"#),
        ("/v1/groups", r#"{"name":" ","participants":["1@s.whatsapp.net"]}"#),
        ("/v1/groups/leave", r#"{"jid":"1@s.whatsapp.net"}"#),
        ("/v1/pair?phone=0123", ""),
        ("/v1/groups/join", r#"{"code":"not a link"}"#),
        ("/v1/groups/invite?jid=1%40s.whatsapp.net", ""),
        (
            "/v1/polls/open-vote",
            r#"{"pollId":"P1","creatorJid":"77@lid","voterJid":"88@lid","secret":"AQ==","payload":"AQ==","iv":"AQ=="}"#,
        ),
        ("/v1/polls/vote", r#"{"chatJid":"444@g.us","id":"P1","secret":"AQ==","options":[]}"#),
        (
            "/v1/polls/aggregate-votes",
            r#"{"pollId":"P1","creatorJid":"77@lid","secret":"AQ==","options":["Yes"],"votes":[]}"#,
        ),
        ("/v1/users/username", r#"{"username":"@"}"#),
        ("/v1/communities/leave", r#"{"jid":"1@s.whatsapp.net"}"#),
        ("/v1/communities/subgroups/join", r#"{"communityJid":"444@g.us","subgroupJid":"555@g.us","kind":"other"}"#),
    ] {
        assert_eq!(bridge.call("POST", path, body).0, 400, "{path}");
    }
    assert_eq!(bridge.call("PUT", "/v1/profile/text-status", r#"{"text":"","emoji":null}"#).0, 400);
    assert_eq!(bridge.call("PUT", "/v1/profile/text-status", r#"{"text":"Hi","expiresInSeconds":0}"#).0, 400);
    assert_eq!(bridge.call("PUT", "/v1/favorites", r#"{"chats":["status@broadcast"]}"#).0, 400);
    assert_eq!(bridge.call("GET", "/v1/newsletters/capabilities?jid=444%40g.us", "").0, 400);
    bridge.stop();
    std::fs::remove_dir_all(directory).unwrap();
}

#[test]
fn a_call_is_refused_before_its_socket_opens() {
    let directory = folder("calls");
    let bridge = Bridge::start(&directory);
    for (path, token, expected) in [
        ("/v1/calls/place?jid=1555550100000%40s.whatsapp.net&video=false", TOKEN, "409"),
        ("/v1/calls/place?jid=444%40g.us&video=true", TOKEN, "400"),
        ("/v1/calls/answer?id=C1&video=true", TOKEN, "409"),
        ("/v1/calls/answer?id=C1&video=true", "", "401"),
    ] {
        let mut stream = TcpStream::connect(&bridge.address).unwrap();
        stream.set_read_timeout(Some(Duration::from_secs(20))).unwrap();
        write!(
            stream,
            "GET {path} HTTP/1.1\r\nHost: bridge\r\nAuthorization: Bearer {token}\r\nConnection: Upgrade\r\n\
             Upgrade: websocket\r\nSec-WebSocket-Version: 13\r\nSec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==\r\n\r\n"
        )
        .unwrap();
        let mut answer = String::new();
        BufReader::new(stream).read_line(&mut answer).unwrap();
        assert_eq!(&answer[9..12], expected, "{path}");
    }
    bridge.stop();
    std::fs::remove_dir_all(directory).unwrap();
}

#[test]
fn a_subscription_starts_with_its_number_and_ends_with_the_bridge() {
    let directory = folder("events");
    let bridge = Bridge::start(&directory);
    let mut stream = bridge.open("GET", "/v1/events/handlers?ack=true", TOKEN, "");
    let mut line = String::new();
    while !line.starts_with('{') {
        line.clear();
        assert_ne!(stream.read_line(&mut line).unwrap(), 0);
    }
    assert_eq!(line, "{\"handlerId\":1}\n");
    let unknown = bridge.call("POST", "/v1/events/handlers/result", r#"{"handlerId":1,"sequence":9,"success":true}"#);
    assert_eq!(unknown.0, 404);
    bridge.stop();
    std::fs::remove_dir_all(directory).unwrap();
}

#[test]
fn a_linked_account_is_known_after_a_restart_and_an_unfinished_one_starts_clean() {
    let directory = folder("identity");
    Bridge::start(&directory).stop();
    std::fs::write(directory.join("names.jsonl"), "{\"jid\":\"1@s.whatsapp.net\",\"pushName\":\"Ana\"}\n").unwrap();
    std::fs::write(directory.join("identity.json"), r#"{"jid":"1555550100000:2@s.whatsapp.net"}"#).unwrap();

    let linked = Bridge::start(&directory);
    assert!(linked.call("GET", "/v1/status", "").1.contains(r#""isPaired":true"#));
    assert!(linked.call("GET", "/v1/contacts", "").1.contains("Ana"));
    assert_eq!(linked.call("POST", "/v1/pair", "").0, 409);
    linked.stop();

    std::fs::remove_file(directory.join("identity.json")).unwrap();
    let fresh = Bridge::start(&directory);
    assert!(fresh.call("GET", "/v1/status", "").1.contains(r#""isPaired":false"#));
    assert_eq!(fresh.call("GET", "/v1/contacts", ""), (200, "[]".into()));
    fresh.stop();
    std::fs::remove_dir_all(directory).unwrap();
}

#[test]
fn it_tells_its_version_without_a_session() {
    let told = Command::new(env!("CARGO_BIN_EXE_whatsapp-bridge")).arg("-version").output().unwrap();
    assert!(told.status.success());
    assert_eq!(String::from_utf8(told.stdout).unwrap().trim().split('.').count(), 3);
}

#[test]
fn without_a_token_or_a_folder_it_does_not_start() {
    for (arguments, token) in [(&["-state-dir", "unused"][..], "short"), (&[][..], TOKEN), (&["-other", "1"], TOKEN)] {
        let started = Command::new(env!("CARGO_BIN_EXE_whatsapp-bridge"))
            .args(arguments)
            .env("WHATSAPP_BRIDGE_TOKEN", token)
            .stdin(Stdio::null())
            .output()
            .unwrap();
        assert!(!started.status.success());
    }
    assert!(!Path::new("unused").exists());
}
