use std::io;
use std::net::{Ipv4Addr, Shutdown, SocketAddr, TcpStream};
use std::thread;
use std::time::Duration;

use swatchbook::Marks;
use swatchbook_wire::{Edition, Frame, Message, Said, Walked, hear, tell};

use crate::features::greet::{Refused, knock};
use crate::features::home::Found;

/// The app's side of the connection. It ends when this is dropped.
#[derive(Debug)]
pub struct Joined {
    to: TcpStream,
}

/// What comes from the game. After `Gone`, with the reason, nothing follows.
#[derive(Debug)]
pub enum News {
    Edition(Box<Edition>),
    Walked(Walked),
    Marks(Marks),
    Frame(Frame),
    Said(Said),
    Gone(String),
}

const PATIENCE: Duration = Duration::from_secs(3);

impl Found {
    /// Whether the game still runs. The note of one that has gone is taken away.
    #[must_use]
    pub fn runs(&self) -> bool {
        let at = SocketAddr::from((Ipv4Addr::LOCALHOST, self.port));
        match TcpStream::connect_timeout(&at, PATIENCE) {
            Err(fault) if fault.kind() == io::ErrorKind::ConnectionRefused => {
                self.forget();
                false
            }
            line => line.is_ok(),
        }
    }
    /// Joins the game. News come on a thread of their own. The note of a game that has gone is taken away.
    pub fn join(&self, mut news: impl FnMut(News) + Send + 'static) -> Result<Joined, Refused> {
        let odd = |fault: io::Error| Refused::Odd(fault.to_string());
        let at = SocketAddr::from((Ipv4Addr::LOCALHOST, self.port));
        let mut line = TcpStream::connect_timeout(&at, PATIENCE).map_err(|fault| {
            if fault.kind() == io::ErrorKind::ConnectionRefused {
                self.forget();
                return Refused::Gone;
            }
            odd(fault)
        })?;
        line.set_read_timeout(Some(PATIENCE)).map_err(odd)?;
        line.set_write_timeout(Some(PATIENCE)).map_err(odd)?;
        knock(&mut line, &self.word)?;
        line.set_read_timeout(None).map_err(odd)?;
        line.set_nodelay(true).map_err(odd)?;
        let to = line.try_clone().map_err(odd)?;
        thread::spawn(move || {
            let why = loop {
                match listen(&mut line) {
                    Ok(Some(one)) => news(one),
                    Ok(None) => {}
                    Err(why) => break why,
                }
            };
            news(News::Gone(why));
        });
        Ok(Joined { to })
    }
}

fn listen(line: &mut TcpStream) -> Result<Option<News>, String> {
    let heard = hear(line).map_err(|fault| match fault.kind() {
        io::ErrorKind::UnexpectedEof | io::ErrorKind::ConnectionReset => {
            "The game has ended.".to_owned()
        }
        _ => format!("The connection broke: {fault}."),
    })?;
    macro_rules! read {
        ($($sort:ident),*) => {
            $(if let Some(one) = heard.read::<$sort>() {
                let one = one.map_err(|torn| format!("The game sent something odd: {torn}."))?;
                return Ok(Some(News::$sort(one.into())));
            })*
        };
    }
    read!(Frame, Walked, Marks, Said, Edition);
    Ok(None)
}

impl Joined {
    /// Asks for something. If the game has gone, the news say so.
    pub fn tell<M: Message>(&mut self, message: &M) {
        if tell(&mut self.to, message).is_err() {
            drop(self.to.shutdown(Shutdown::Both));
        }
    }
}

impl Drop for Joined {
    fn drop(&mut self) {
        drop(self.to.shutdown(Shutdown::Both));
    }
}
