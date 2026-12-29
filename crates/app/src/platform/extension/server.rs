//! Köprülerin bağlandığı soket. Her tarayıcı profili ayrı bir köprüdür.

use std::{
    fs,
    io::{self, ErrorKind},
    os::unix::fs::PermissionsExt as _,
};

use smol::{
    channel::{Sender, unbounded},
    future,
    io::{AsyncBufReadExt as _, AsyncWriteExt as _, BufReader},
    net::unix::{UnixListener, UnixStream},
    stream::StreamExt as _,
};

use super::{Said, socket};

/// Bağlı bir köprü.
pub struct Link {
    pub id: u64,
    /// Tarayıcının süreci.
    pub pid: i32,
    pub lines: Sender<String>,
}

pub enum Event {
    Opened(Link),
    Said(u64, Said),
    Closed(u64),
}

/// Soketi açar ve bağlanan köprüleri dinler. Yalnızca hatayla döner.
pub async fn listen(events: Sender<Event>) -> io::Error {
    let listener = match open().await {
        Ok(listener) => listener,
        Err(error) => return error,
    };
    let mut id = 0;
    loop {
        match listener.accept().await {
            Ok((stream, _)) => {
                id += 1;
                smol::spawn(serve(stream, id, events.clone())).detach();
            }
            Err(error) => return error,
        }
    }
}

async fn open() -> io::Result<UnixListener> {
    let path = socket()?;
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    if UnixStream::connect(&path).await.is_ok() {
        return Err(io::Error::new(
            ErrorKind::AddrInUse,
            "başka bir Algodit açık",
        ));
    }
    // Yanıt vermeyen dosya, kapanmış bir Algodit'ten kalmıştır.
    fs::remove_file(&path).ok();
    let listener = UnixListener::bind(&path)?;
    fs::set_permissions(&path, fs::Permissions::from_mode(0o600))?;
    Ok(listener)
}

async fn serve(stream: UnixStream, id: u64, events: Sender<Event>) {
    let mut said = BufReader::new(stream.clone())
        .lines()
        .filter_map(|line| serde_json::from_str::<Said>(&line.ok()?).ok());
    let Some(Said::Browser { pid }) = said.next().await else {
        return;
    };
    let (lines, telling) = unbounded::<String>();
    if events
        .send(Event::Opened(Link { id, pid, lines }))
        .await
        .is_err()
    {
        return;
    }
    let read = async {
        while let Some(said) = said.next().await {
            if events.send(Event::Said(id, said)).await.is_err() {
                break;
            }
        }
    };
    let write = async {
        let mut stream = stream.clone();
        while let Ok(line) = telling.recv().await {
            if stream
                .write_all(format!("{line}\n").as_bytes())
                .await
                .is_err()
            {
                break;
            }
        }
    };
    future::or(read, write).await;
    events.send(Event::Closed(id)).await.ok();
}
