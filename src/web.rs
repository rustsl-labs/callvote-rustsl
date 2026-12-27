//! Discord, and the country of the server. All of this waits, so it runs on other threads.
use crate::translation::{fill, Translation};
use crate::vote::Vote;
use serde_json::{json, Value};
use std::time::Duration;

/// The longest text Discord takes in a field.
const LONGEST: usize = 1024;

fn agent() -> ureq::Agent {
    let config = ureq::Agent::config_builder().timeout_global(Some(Duration::from_secs(15)));
    config.http_status_as_error(false).build().into()
}
fn read(response: Result<ureq::http::Response<ureq::Body>, ureq::Error>) -> Result<String, String> {
    let mut response = response.map_err(|e| e.to_string())?;
    let text = response.body_mut().read_to_string().map_err(|e| e.to_string())?;
    let status = response.status();
    if status.is_success() {
        Ok(text)
    } else {
        Err(format!("{status} - {text}"))
    }
}

/// Whoever knows the address of a webhook can write there, so errors must not show it.
pub fn post(webhook: &str, message: &Value) -> Result<(), String> {
    let answer = read(agent().post(webhook).send_json(message));
    answer.map(drop).map_err(|e| e.replace(webhook, "discord_webhook"))
}
/// The code of the country an address is in. Without an address, the one of this computer.
pub fn country(address: &str) -> Result<String, String> {
    let place = if address.is_empty() { "country".into() } else { format!("{address}/country") };
    read(agent().get(format!("https://ipinfo.io/{place}")).call())
}

/// The results of a vote as a message for Discord.
pub fn message(text: &Translation, vote: &Vote) -> Value {
    let (name, question) = &vote.public;
    let question = plain(question).replace(&format!("{name} asks: "), "");
    let field = |name: &str, value: &str| {
        let value: String = value.chars().take(LONGEST).collect();
        // Discord refuses empty ones.
        json!({ "name": name, "value": if value.trim().is_empty() { "-" } else { &value } })
    };
    json!({
        "content": null,
        "embeds": [{
            "title": text.webhook_title,
            "color": 255,
            "fields": [
                field(&text.webhook_player, name),
                field(&text.webhook_question, &question),
                field(&text.webhook_votes, &plain(&counts(text, vote))),
            ],
        }],
    })
}
/// Every option with its votes.
pub fn counts(text: &Translation, vote: &Vote) -> String {
    let count = |c: &crate::vote::Choice| {
        let votes = c.votes.to_string();
        fill(
            &text.option_and_counter,
            &[("VoteCommand", &c.command), ("VoteDetail", &c.detail), ("VoteCounter", &votes)],
        )
    };
    vote.choices.iter().map(count).collect()
}
/// Takes the colours out of a text.
fn plain(text: &str) -> String {
    let mut parts = text.split("<color=");
    let first = parts.next().unwrap_or_default().to_owned();
    let rest = parts.map(|p| p.split_once('>').map_or(p, |(_, after)| after));
    rest.fold(first, |text, part| text + part).replace("</color>", "")
}

#[test]
fn a_webhook_gets_the_message_and_its_address_stays_secret() {
    use std::io::{Read, Write};
    let server = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let webhook = format!("http://{}/webhooks/1/secret", server.local_addr().unwrap());
    let answers = std::thread::spawn(move || {
        ["204 No Content\r\ncontent-length: 0\r\n\r\n", "404 Not Found\r\ncontent-length: 5\r\n\r\nwhat?"].map(
            |answer| {
                let (mut stream, _) = server.accept().unwrap();
                let (mut request, mut part) = (String::new(), [0; 1024]);
                while !request.ends_with('}') {
                    let length = stream.read(&mut part).unwrap();
                    request += std::str::from_utf8(&part[..length]).unwrap();
                }
                write!(stream, "HTTP/1.1 {answer}").unwrap();
                request
            },
        )
    });
    let message = json!({ "content": "hi" });
    assert_eq!(post(&webhook, &message), Ok(()));
    assert_eq!(post(&webhook, &message), Err("404 Not Found - what?".into()));
    let [request, _] = answers.join().unwrap();
    assert!(request.starts_with("POST /webhooks/1/secret HTTP/1.1\r\n"), "{request}");
    assert!(request.to_lowercase().contains("content-type: application/json"), "{request}");
    let (_, body) = request.split_once("\r\n\r\n").unwrap();
    assert_eq!(body.parse::<Value>().unwrap(), message);
    // Neither when nobody answers nor when it is no address at all.
    for wrong in [webhook.as_str(), "discord.com/webhooks/1/secret", "not an address with a secret"] {
        let error = post(wrong, &message).unwrap_err();
        assert!(!error.contains("secret"), "{error}");
    }
}

#[test]
fn colours_disappear() {
    assert_eq!(plain("<color=#EEDC8A>asks</color>: a < b <b>now</b>"), "asks: a < b <b>now</b>");
    assert_eq!(plain("x<color=red>y</color>z<color=broken"), "xyzbroken");
}
