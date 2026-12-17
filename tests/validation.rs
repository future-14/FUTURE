use archive::contact::{LIMIT, validate};
use serde_json::{Value, json};

fn good() -> Value {
    json!({"name":"Anita","email":"contact+portfolio@example.org","message":"Hello, can we discuss a project?","consent":true})
}

fn reject(field: &str, input: Value, status: u16) {
    let mut data = good();
    data[field] = input;
    let error = validate(&serde_json::to_vec(&data).unwrap()).unwrap_err();
    assert_eq!(error.status, status, "{field}");
}

#[test]
fn unicode_and_whitespace() {
    let mut data = good();
    data["name"] = json!("  भविष्य रेग्मी ");
    data["message"] = json!("  Let's discuss Rust.\nAny time tomorrow?  ");
    let normalized = validate(&serde_json::to_vec(&data).unwrap()).unwrap();
    assert_eq!(normalized.name, "भविष्य रेग्मी");
    assert_eq!(
        normalized.message,
        "Let's discuss Rust.\nAny time tomorrow?"
    );
}

#[test]
fn accepts_exact_boundaries() {
    for (n, m) in [(1, 10), (80, 3000)] {
        let mut data = good();
        data["name"] = json!("A".repeat(n));
        data["message"] = json!("🦀".repeat(m));
        assert!(validate(&serde_json::to_vec(&data).unwrap()).is_ok());
    }
}

#[test]
fn consent_must_be_boolean_true() {
    reject("consent", json!(false), 422);
    for value in [json!("yes"), json!(1), json!(null)] {
        reject("consent", value, 400);
    }
}

#[test]
fn required_keys_are_checked() {
    for key in ["name", "email", "message", "consent"] {
        let mut data = good();
        data.as_object_mut().unwrap().remove(key);
        assert_eq!(
            validate(&serde_json::to_vec(&data).unwrap())
                .unwrap_err()
                .status,
            400
        );
    }
}
#[test]
fn refuses_extra_and_duplicate_fields() {
    reject("unrecognized", json!(true), 400);
    let repeated =
        br#"{"name":"A","name":"B","email":"a@b.org","message":"Valid message","consent":true}"#;
    assert_eq!(validate(repeated).unwrap_err().status, 400);
}

#[test]
fn malformed_bodies() {
    for body in [b"".as_slice(), b"{", b"[]", b"null", &[255, 0, 90]] {
        assert_eq!(validate(body).unwrap_err().status, 400);
    }
    assert_eq!(validate(&vec![0; LIMIT + 1]).unwrap_err().status, 413);
}

#[test]
fn blank_and_oversize_fields() {
    reject("name", json!("   "), 422);
    reject("name", json!("a".repeat(81)), 422);
    reject("message", json!(" 123456789 "), 422);
    reject("message", json!("a".repeat(3001)), 422);
}

#[test]
fn rejects_control_characters() {
    reject("name", json!("Jane\nDoe"), 422);
    reject("message", json!("My message contains \0 within it"), 422);
    reject("email", json!("a@example.org\r\nnew"), 422);
}

#[test]
fn rejects_bad_mailboxes() {
    for mail in [
        "",
        "user",
        "a@company",
        "a@host..com",
        "a@.com",
        "a@@host.org",
        "a@invalid_.org",
        "a@-host.org",
        ".a@host.org",
        "a..b@host.org",
        "user @host.org",
        "abc@host.23",
        "a@host.c",
        "a@example.org,other@example.org",
    ] {
        reject("email", json!(mail), 422);
    }
    reject("email", json!(format!("{}@mail.test", "x".repeat(65))), 422);
    reject("email", json!(format!("x@{}.test", "y".repeat(64))), 422);
}
