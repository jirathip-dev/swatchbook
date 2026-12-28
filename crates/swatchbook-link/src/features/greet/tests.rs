use std::net::{TcpListener, TcpStream};
use std::{io, thread};

use super::{Refused, VERSION, answer, knock_as};
use crate::features::home::Word;

fn meet(said: u8, version: u32, taken: bool) -> io::Result<(Result<(), Refused>, bool)> {
    let door = TcpListener::bind(("127.0.0.1", 0))?;
    let port = door.local_addr()?.port();
    let app = thread::spawn(move || {
        let mut line = TcpStream::connect(("127.0.0.1", port))?;
        io::Result::Ok(knock_as(&mut line, &Word([said; 32]), version))
    });
    let (mut line, _) = door.accept()?;
    let stays = answer(&mut line, &Word([7; 32]), taken)?;
    let app = app.join().map_err(|_| io::ErrorKind::Other)??;
    Ok((app, stays))
}

#[test]
fn only_somebody_with_the_word_and_the_same_version_may_stay() -> io::Result<()> {
    assert_eq!(meet(7, VERSION, false)?, (Ok(()), true));
    assert_eq!(meet(7, VERSION, true)?, (Err(Refused::Taken), false));
    for version in [0, VERSION + 1, u32::MAX] {
        assert_eq!(
            meet(7, version, false)?,
            (Err(Refused::Version(VERSION)), false)
        );
    }
    let (app, stays) = meet(8, VERSION, false)?;
    assert!(matches!(app, Err(Refused::Odd(_))) && !stays);
    Ok(())
}

#[test]
fn a_person_is_told_which_side_is_old() {
    let newer = Refused::Version(VERSION + 1).to_string();
    assert!(newer.ends_with("Update the app."), "{newer}");
    let older = Refused::Version(0).to_string();
    assert!(older.ends_with("Update Swatchbook in the game."), "{older}");
}

#[test]
fn something_else_that_listens_is_no_game() {
    let mut line = io::Cursor::new(b"HTTP/1.1 400 Bad Request\r\n\r\n".to_vec());
    assert!(answer(&mut line, &Word([7; 32]), false).is_err());
}
