//! Logins that take more than one step, against a small SSH server run in
//! this process: the server accepts one method and asks for another (the
//! protocol's "partial success"), or asks for a code in a second round.
//!
//! The real client code runs (`auth_with` and what it calls); only the host
//! key check is replaced, so `~/.ssh/known_hosts` is left alone.

use std::borrow::Cow;
use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use russh::keys::ssh_key::private::{Ed25519Keypair, KeypairData};
use russh::keys::ssh_key::LineEnding;
use russh::keys::{PrivateKey, PublicKeyOrCertificate};
use russh::server::{self, Auth, Response};
use russh::{client, MethodKind, MethodSet};
use tokio::net::TcpListener;

use super::{auth_with, KiRequest, KiResponder, SshAuth, MAX_FACTORS};

const PASSWORD: &str = "correct-password";
const CODE: &str = "123456";

/// What the server demands before it lets someone in.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Policy {
    /// The `password` method, then keyboard-interactive for a code.
    PasswordThenCode,
    /// Keyboard-interactive for the password; accepted, and a second
    /// keyboard-interactive exchange for the code.
    KiPasswordThenKiCode,
    /// One keyboard-interactive exchange: the password, then the code.
    KiTwoRounds,
    /// PAM style: `password` is refused outright, keyboard-interactive asks
    /// for the password and then for a code, both hidden.
    PamPasswordThenHiddenCode,
    /// A key, then keyboard-interactive for a code.
    KeyThenCode,
    /// Keyboard-interactive for a code, then the `password` method.
    CodeThenPassword,
    /// Accepts the password and then asks for a code for ever.
    NeverSatisfied,
    /// `password` is refused outright; keyboard-interactive asks for the
    /// password and, not liking it, asks again in the same exchange.
    PamAsksAgain,
}

struct TestServer {
    policy: Policy,
    /// How far this login has got.
    stage: u8,
    /// Every credential the server was sent, in order.
    seen: Arc<Mutex<Vec<String>>>,
}

fn more(method: MethodKind) -> Auth {
    Auth::Reject {
        proceed_with_methods: Some(MethodSet::from(&[method][..])),
        partial_success: true,
    }
}

fn refuse(method: MethodKind) -> Auth {
    Auth::Reject {
        proceed_with_methods: Some(MethodSet::from(&[method][..])),
        partial_success: false,
    }
}

fn ask(prompt: &'static str, echo: bool) -> Auth {
    Auth::Partial {
        name: Cow::Borrowed(""),
        instructions: Cow::Borrowed(""),
        prompts: Cow::Owned(vec![(Cow::Borrowed(prompt), echo)]),
    }
}

const KI: MethodKind = MethodKind::KeyboardInteractive;

impl server::Handler for TestServer {
    type Error = russh::Error;

    async fn auth_password(&mut self, _user: &str, password: &str) -> Result<Auth, Self::Error> {
        self.seen
            .lock()
            .unwrap()
            .push(format!("password={password}"));
        let right = password == PASSWORD;
        Ok(match (self.policy, self.stage) {
            (Policy::PasswordThenCode | Policy::NeverSatisfied, 0) if right => {
                self.stage = 1;
                more(KI)
            }
            (Policy::PamPasswordThenHiddenCode | Policy::PamAsksAgain, _) => refuse(KI),
            (Policy::CodeThenPassword, 1) if right => Auth::Accept,
            _ => Auth::reject(),
        })
    }

    async fn auth_publickey(
        &mut self,
        _user: &str,
        _key: server::VerifiedPublicKey<'_>,
    ) -> Result<Auth, Self::Error> {
        self.seen.lock().unwrap().push("key".to_string());
        Ok(match self.policy {
            Policy::KeyThenCode => {
                self.stage = 1;
                more(KI)
            }
            _ => Auth::reject(),
        })
    }

    async fn auth_keyboard_interactive<'a>(
        &'a mut self,
        _user: &str,
        _submethods: &str,
        response: Option<Response<'a>>,
    ) -> Result<Auth, Self::Error> {
        // `None` opens an exchange; `Some` carries the answers to our last
        // question.
        let answer: Option<String> = response.map(|r| {
            r.map(|b| String::from_utf8_lossy(&b).into_owned())
                .collect::<Vec<_>>()
                .join("|")
        });
        if let Some(a) = &answer {
            self.seen.lock().unwrap().push(format!("ki={a}"));
        }
        let answer = answer.as_deref();
        Ok(match (self.policy, self.stage, answer) {
            // A code after the password or the key.
            (Policy::PasswordThenCode | Policy::KeyThenCode, 1, None) => ask("Code: ", true),
            (Policy::PasswordThenCode | Policy::KeyThenCode, 1, Some(CODE)) => Auth::Accept,

            (Policy::KiPasswordThenKiCode, 0, None) => ask("Password: ", false),
            (Policy::KiPasswordThenKiCode, 0, Some(PASSWORD)) => {
                self.stage = 1;
                more(KI)
            }
            (Policy::KiPasswordThenKiCode, 1, None) => ask("Verification code: ", true),
            (Policy::KiPasswordThenKiCode, 1, Some(CODE)) => Auth::Accept,

            (Policy::KiTwoRounds | Policy::PamPasswordThenHiddenCode, 0, None) => {
                ask("Password: ", false)
            }
            (Policy::KiTwoRounds, 0, Some(PASSWORD)) => {
                self.stage = 1;
                ask("Verification code: ", true)
            }
            (Policy::PamPasswordThenHiddenCode, 0, Some(PASSWORD)) => {
                self.stage = 1;
                ask("Verification code: ", false)
            }
            (Policy::KiTwoRounds | Policy::PamPasswordThenHiddenCode, 1, Some(CODE)) => {
                Auth::Accept
            }

            (Policy::CodeThenPassword, 0, None) => ask("Code: ", true),
            (Policy::CodeThenPassword, 0, Some(CODE)) => {
                self.stage = 1;
                more(MethodKind::Password)
            }

            (Policy::PamAsksAgain, _, _) => ask("Password: ", false),

            (Policy::NeverSatisfied, 1, None) => ask("Code: ", true),
            (Policy::NeverSatisfied, 1, Some(_)) => more(KI),

            _ => Auth::reject(),
        })
    }
}

/// Accepts whatever host key the test server shows.
struct AnyHostKey;

impl client::Handler for AnyHostKey {
    type Error = russh::Error;

    async fn check_server_key(
        &mut self,
        _presented: &PublicKeyOrCertificate,
    ) -> Result<bool, Self::Error> {
        Ok(true)
    }
}

fn ed25519(seed: u8) -> PrivateKey {
    PrivateKey::new(
        KeypairData::Ed25519(Ed25519Keypair::from_seed(&[seed; 32])),
        "test",
    )
    .unwrap()
}

/// Answers the questions put to the user from a script, and keeps them.
#[derive(Clone, Default)]
struct User {
    answers: Arc<Mutex<VecDeque<&'static str>>>,
    asked: Arc<Mutex<Vec<String>>>,
}

impl User {
    fn who_answers(answers: &[&'static str]) -> Self {
        Self {
            answers: Arc::new(Mutex::new(answers.iter().copied().collect())),
            asked: Arc::default(),
        }
    }

    fn responder(&self) -> KiResponder {
        let user = self.clone();
        Arc::new(move |req: KiRequest| {
            let user = user.clone();
            Box::pin(async move {
                let mut out = Vec::new();
                for p in &req.prompts {
                    user.asked.lock().unwrap().push(p.prompt.clone());
                    out.push(
                        user.answers
                            .lock()
                            .unwrap()
                            .pop_front()
                            .unwrap_or("")
                            .to_string(),
                    );
                }
                out
            })
        })
    }

    fn asked(&self) -> Vec<String> {
        self.asked.lock().unwrap().clone()
    }
}

/// Log in to a server with `policy`; returns whether it let us in and
/// everything it was sent.
async fn login(
    policy: Policy,
    auth: SshAuth,
    interactive: Option<KiResponder>,
) -> (bool, Vec<String>) {
    let seen = Arc::new(Mutex::new(Vec::new()));
    let mut config = server::Config {
        // No artificial delay on a refusal: these are tests.
        auth_rejection_time: Duration::ZERO,
        auth_rejection_time_initial: Some(Duration::ZERO),
        ..Default::default()
    };
    config.keys.push(ed25519(1));
    let config = Arc::new(config);

    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let handler = TestServer {
        policy,
        stage: 0,
        seen: Arc::clone(&seen),
    };
    let server = tokio::spawn(async move {
        let (socket, _) = listener.accept().await.unwrap();
        if let Ok(running) = server::run_stream(config, socket, handler).await {
            let _ = running.await;
        }
    });

    let mut session = client::connect(Arc::new(client::Config::default()), addr, AnyHostKey)
        .await
        .unwrap();
    let ok = tokio::time::timeout(
        Duration::from_secs(20),
        auth_with(&mut session, "netops".to_string(), auth, interactive),
    )
    .await
    .expect("the login did not finish")
    .unwrap();
    drop(session);
    server.abort();
    let seen = seen.lock().unwrap().clone();
    (ok, seen)
}

fn password() -> SshAuth {
    SshAuth::Password(PASSWORD.to_string())
}

#[tokio::test]
async fn password_then_a_code_asks_the_user_for_the_code() {
    let user = User::who_answers(&[CODE]);
    let (ok, seen) = login(Policy::PasswordThenCode, password(), Some(user.responder())).await;
    assert!(ok);
    assert_eq!(user.asked(), ["Code: "]);
    assert_eq!(seen, [format!("password={PASSWORD}"), format!("ki={CODE}")]);
}

#[tokio::test]
async fn a_wrong_code_does_not_get_in() {
    let user = User::who_answers(&["000000"]);
    let (ok, _) = login(Policy::PasswordThenCode, password(), Some(user.responder())).await;
    assert!(!ok);
}

#[tokio::test]
async fn a_second_factor_with_nobody_to_ask_is_a_failure() {
    let (ok, seen) = login(Policy::PasswordThenCode, password(), None).await;
    assert!(!ok);
    // The password went out; nothing was made up for the code.
    assert_eq!(seen, [format!("password={PASSWORD}")]);
}

/// The case reported: keyboard-interactive asks for the password, the server
/// accepts it (and sends out the code), then wants a second exchange for the code.
#[tokio::test]
async fn keyboard_interactive_carries_on_after_a_partial_success() {
    let user = User::who_answers(&[PASSWORD, CODE]);
    let (ok, seen) = login(
        Policy::KiPasswordThenKiCode,
        SshAuth::KeyboardInteractive {
            responder: user.responder(),
        },
        None,
    )
    .await;
    assert!(ok);
    assert_eq!(user.asked(), ["Password: ", "Verification code: "]);
    assert_eq!(seen, [format!("ki={PASSWORD}"), format!("ki={CODE}")]);
}

#[tokio::test]
async fn keyboard_interactive_answers_two_rounds_of_one_exchange() {
    let user = User::who_answers(&[PASSWORD, CODE]);
    let (ok, _) = login(
        Policy::KiTwoRounds,
        SshAuth::KeyboardInteractive {
            responder: user.responder(),
        },
        None,
    )
    .await;
    assert!(ok);
    assert_eq!(user.asked(), ["Password: ", "Verification code: "]);
}

/// A saved password on a PAM server: the "Password:" question is answered
/// with it, and the hidden question after it is the user's, not the
/// password's again.
#[tokio::test]
async fn a_saved_password_answers_pam_once_and_the_code_goes_to_the_user() {
    let user = User::who_answers(&[CODE]);
    let (ok, seen) = login(
        Policy::PamPasswordThenHiddenCode,
        password(),
        Some(user.responder()),
    )
    .await;
    assert!(ok);
    assert_eq!(user.asked(), ["Verification code: "]);
    assert_eq!(
        seen,
        [
            format!("password={PASSWORD}"),
            format!("ki={PASSWORD}"),
            format!("ki={CODE}")
        ]
    );
}

#[tokio::test]
async fn a_saved_password_is_never_sent_as_the_code() {
    // Same server, nobody to ask: the password is tried once, the code
    // question can't be answered.
    let (ok, seen) = login(Policy::PamPasswordThenHiddenCode, password(), None).await;
    assert!(!ok);
    assert_eq!(
        seen,
        [format!("password={PASSWORD}"), format!("ki={PASSWORD}")],
        "the password must not be sent as the code"
    );
}

/// A refused password must come back as a failure (the app then asks for a
/// new one and saves it), not as the server's question in a dialog.
#[tokio::test]
async fn a_refused_saved_password_fails_instead_of_asking_the_user() {
    let user = User::who_answers(&["something"]);
    let (ok, seen) = login(
        Policy::PamAsksAgain,
        SshAuth::Password("wrong-password".to_string()),
        Some(user.responder()),
    )
    .await;
    assert!(!ok);
    assert!(user.asked().is_empty(), "asked {:?}", user.asked());
    assert_eq!(seen, ["password=wrong-password", "ki=wrong-password"]);
}

#[tokio::test]
async fn a_key_then_a_code() {
    let dir = std::env::temp_dir().join(format!("zapterm-2fa-key-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let key_path = dir.join("id_ed25519");
    std::fs::write(
        &key_path,
        ed25519(2).to_openssh(LineEnding::LF).unwrap().as_bytes(),
    )
    .unwrap();

    let user = User::who_answers(&[CODE]);
    let (ok, seen) = login(
        Policy::KeyThenCode,
        SshAuth::PublicKey {
            key_path: key_path.to_string_lossy().into_owned(),
            passphrase: None,
        },
        Some(user.responder()),
    )
    .await;
    let _ = std::fs::remove_dir_all(&dir);
    assert!(ok);
    assert_eq!(user.asked(), ["Code: "]);
    assert_eq!(seen, ["key".to_string(), format!("ki={CODE}")]);
}

#[tokio::test]
async fn a_code_then_the_password_asks_for_the_password() {
    let user = User::who_answers(&[CODE, PASSWORD]);
    let (ok, seen) = login(
        Policy::CodeThenPassword,
        SshAuth::KeyboardInteractive {
            responder: user.responder(),
        },
        None,
    )
    .await;
    assert!(ok);
    assert_eq!(user.asked(), ["Code: ", "Password: "]);
    assert_eq!(seen, [format!("ki={CODE}"), format!("password={PASSWORD}")]);
}

#[tokio::test]
async fn a_server_that_is_never_satisfied_does_not_loop_for_ever() {
    let user = User::who_answers(&[CODE; 32]);
    let (ok, _) = login(Policy::NeverSatisfied, password(), Some(user.responder())).await;
    assert!(!ok);
    assert!(
        user.asked().len() <= MAX_FACTORS,
        "asked {} times",
        user.asked().len()
    );
}

#[test]
fn then_interactive_wraps_what_has_no_responder_of_its_own() {
    let user = User::default();
    assert!(matches!(
        password().then_interactive(user.responder()),
        SshAuth::Then { .. }
    ));
    // Keyboard-interactive answers its own follow-ups; wrapping twice is
    // the same as once.
    assert!(matches!(
        SshAuth::KeyboardInteractive {
            responder: user.responder()
        }
        .then_interactive(user.responder()),
        SshAuth::KeyboardInteractive { .. }
    ));
    assert!(matches!(
        password()
            .then_interactive(user.responder())
            .then_interactive(user.responder()),
        SshAuth::Then { first, .. } if matches!(*first, SshAuth::Password(_))
    ));
}
