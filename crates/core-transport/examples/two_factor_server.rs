//! A throw-away SSH server that asks for two factors, to try ZapTerm's login
//! against without a real device.
//!
//! ```sh
//! cargo run -p core-transport --example two_factor_server -- [flow] [port]
//! ```
//!
//! It listens on 127.0.0.1 only (port 2222 unless given). Any user name;
//! the password is `demo-password` and the code is `123456`. Flows:
//!
//! - `password-code` (default): the `password` method, then
//!   keyboard-interactive asks for a code.
//! - `ki-ki`: keyboard-interactive asks for the password; a second
//!   keyboard-interactive exchange asks for the code.
//! - `ki-rounds`: one keyboard-interactive exchange asks for the password and
//!   then for the code.
//! - `key-code`: any key, then keyboard-interactive asks for a code.
//!
//! After the login it gives a pretend prompt that echoes what is typed.
//! Not a real server: the host key is fixed and it runs no commands.

use std::borrow::Cow;
use std::sync::Arc;
use std::time::Duration;

use russh::keys::ssh_key::private::{Ed25519Keypair, KeypairData};
use russh::keys::PrivateKey;
use russh::server::{self, Auth, Msg, Response, Server as _, Session};
use russh::{Channel, ChannelId, MethodKind, MethodSet, Pty};
use tokio::net::TcpListener;

const PASSWORD: &str = "demo-password";
const CODE: &str = "123456";
const PROMPT: &str = "2fa-demo$ ";

#[derive(Clone, Copy, PartialEq)]
enum Flow {
    PasswordCode,
    KiKi,
    KiRounds,
    KeyCode,
}

#[derive(Clone)]
struct Demo {
    flow: Flow,
    /// How far this login has got.
    stage: u8,
}

fn more(method: MethodKind) -> Auth {
    Auth::Reject {
        proceed_with_methods: Some(MethodSet::from(&[method][..])),
        partial_success: true,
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

impl server::Server for Demo {
    type Handler = Self;

    fn new_client(&mut self, peer: Option<std::net::SocketAddr>) -> Self {
        println!("connection from {peer:?}");
        self.clone()
    }
}

impl server::Handler for Demo {
    type Error = russh::Error;

    async fn auth_password(&mut self, user: &str, password: &str) -> Result<Auth, Self::Error> {
        let right = password == PASSWORD;
        println!(
            "{user}: password {}",
            if right { "accepted" } else { "wrong" }
        );
        Ok(match self.flow {
            Flow::PasswordCode if right => {
                self.stage = 1;
                println!("{user}: (the code would be sent now) code is {CODE}");
                more(KI)
            }
            _ => Auth::reject(),
        })
    }

    async fn auth_publickey(
        &mut self,
        user: &str,
        _key: server::VerifiedPublicKey<'_>,
    ) -> Result<Auth, Self::Error> {
        println!("{user}: key offered");
        Ok(match self.flow {
            Flow::KeyCode => {
                self.stage = 1;
                more(KI)
            }
            _ => Auth::reject(),
        })
    }

    async fn auth_keyboard_interactive<'a>(
        &'a mut self,
        user: &str,
        _submethods: &str,
        response: Option<Response<'a>>,
    ) -> Result<Auth, Self::Error> {
        // `None` opens an exchange; `Some` carries the answer to our question.
        let answer: Option<String> =
            response.and_then(|mut r| r.next().map(|b| String::from_utf8_lossy(&b).into_owned()));
        let answer = answer.as_deref();
        Ok(match (self.flow, self.stage, answer) {
            (Flow::PasswordCode | Flow::KeyCode, 1, None) => ask("Verification code: ", true),
            (Flow::KiKi | Flow::KiRounds, 0, None) => ask("Password: ", false),
            (Flow::KiKi, 0, Some(PASSWORD)) => {
                self.stage = 1;
                println!("{user}: password accepted; code is {CODE}");
                more(KI)
            }
            (Flow::KiKi, 1, None) => ask("Verification code: ", true),
            (Flow::KiRounds, 0, Some(PASSWORD)) => {
                self.stage = 1;
                println!("{user}: password accepted; code is {CODE}");
                ask("Verification code: ", true)
            }
            (_, 1, Some(CODE)) => {
                println!("{user}: code accepted, logged in");
                Auth::Accept
            }
            (_, _, Some(_)) => {
                println!("{user}: wrong answer");
                Auth::reject()
            }
            _ => Auth::reject(),
        })
    }

    async fn channel_open_session(
        &mut self,
        _channel: Channel<Msg>,
        reply: server::ChannelOpenHandle,
        _session: &mut Session,
    ) -> Result<(), Self::Error> {
        reply.accept().await;
        Ok(())
    }

    #[allow(clippy::too_many_arguments)]
    async fn pty_request(
        &mut self,
        channel: ChannelId,
        _term: &str,
        _col_width: u32,
        _row_height: u32,
        _pix_width: u32,
        _pix_height: u32,
        _modes: &[(Pty, u32)],
        session: &mut Session,
    ) -> Result<(), Self::Error> {
        session.channel_success(channel)?;
        Ok(())
    }

    async fn shell_request(
        &mut self,
        channel: ChannelId,
        session: &mut Session,
    ) -> Result<(), Self::Error> {
        session.channel_success(channel)?;
        let hello = format!("Logged in with two factors. This prompt only echoes.\r\n{PROMPT}");
        session.data(channel, hello.into_bytes())?;
        Ok(())
    }

    async fn data(
        &mut self,
        channel: ChannelId,
        data: &[u8],
        session: &mut Session,
    ) -> Result<(), Self::Error> {
        // Ctrl+C or Ctrl+D ends the session.
        if data.contains(&3) || data.contains(&4) {
            return Err(russh::Error::Disconnect);
        }
        let mut out = Vec::new();
        for &b in data {
            match b {
                b'\r' | b'\n' => out.extend_from_slice(format!("\r\n{PROMPT}").as_bytes()),
                0x7f | 0x08 => out.extend_from_slice(b"\x08 \x08"),
                b => out.push(b),
            }
        }
        session.data(channel, out)?;
        Ok(())
    }
}

#[tokio::main]
async fn main() {
    let mut args = std::env::args().skip(1);
    let flow = match args.next().as_deref() {
        None | Some("password-code") => Flow::PasswordCode,
        Some("ki-ki") => Flow::KiKi,
        Some("ki-rounds") => Flow::KiRounds,
        Some("key-code") => Flow::KeyCode,
        Some(other) => {
            eprintln!("unknown flow {other:?}: password-code, ki-ki, ki-rounds or key-code");
            std::process::exit(2);
        }
    };
    let port: u16 = args.next().and_then(|p| p.parse().ok()).unwrap_or(2222);

    // A fixed host key, so known_hosts does not complain between runs.
    let host_key = PrivateKey::new(
        KeypairData::Ed25519(Ed25519Keypair::from_seed(&[42; 32])),
        "two-factor-demo",
    )
    .expect("a valid key");
    let config = Arc::new(server::Config {
        auth_rejection_time: Duration::from_millis(300),
        auth_rejection_time_initial: Some(Duration::ZERO),
        keys: vec![host_key],
        ..Default::default()
    });

    let socket = TcpListener::bind(("127.0.0.1", port))
        .await
        .expect("the port is free");
    println!("two-factor demo server on 127.0.0.1:{port}");
    println!("password: {PASSWORD}   code: {CODE}");
    let mut demo = Demo { flow, stage: 0 };
    demo.run_on_socket(config, &socket)
        .await
        .expect("the server runs");
}
