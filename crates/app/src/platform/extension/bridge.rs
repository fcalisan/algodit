//! Köprü: tarayıcı ile açık olan Algodit arasında mesaj taşır. Tarayıcı
//! kapanana kadar yaşar, Algodit kapanıp açılınca yeniden bağlanır.
//!
//! Pencere, menü çubuğu simgesi ve veritabanı açmaz.

use std::{
    env,
    io::{self, BufRead as _, BufReader, Read as _, Write as _},
    os::unix::{net::UnixStream, process::parent_id},
    process,
    sync::{Mutex, MutexGuard, PoisonError},
    thread,
    time::Duration,
};

use super::{Tell, socket};

const RETRY_EVERY: Duration = Duration::from_secs(1);
/// Tarayıcıdan gelen en uzun mesaj.
const LARGEST: usize = 1024 * 1024;

struct Shared {
    /// Eklentinin ilk sözü; yeniden bağlanınca Algodit'e tekrarlanır.
    hello: Option<Vec<u8>>,
    algodit: Option<UnixStream>,
}

static SHARED: Mutex<Shared> = Mutex::new(Shared {
    hello: None,
    algodit: None,
});

fn shared() -> MutexGuard<'static, Shared> {
    SHARED.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Tarayıcı köprüyü eklentinin adresiyle çalıştırır.
pub fn is_called() -> bool {
    let caller = env::args().nth(1);
    caller.is_some_and(|caller| caller.starts_with("chrome-extension://"))
}

pub fn run() {
    thread::spawn(|| {
        // Okunacak bir şey kalmadı: tarayıcı kapandı ya da eklenti yenilendi.
        read_browser().ok();
        process::exit(0);
    });
    let open = Tell::State {
        sites: &[],
        theme: None,
    };
    let open = open.line();
    let mut told = false;
    loop {
        if let Ok(algodit) = connect() {
            read_algodit(algodit).ok();
            shared().algodit = None;
            told = false;
        }
        // Algodit kapalıyken hiçbir site kilitli kalmaz.
        if !told && write_browser(open.as_bytes()).is_err() {
            return;
        }
        told = true;
        thread::sleep(RETRY_EVERY);
    }
}

fn connect() -> io::Result<UnixStream> {
    let mut algodit = UnixStream::connect(socket()?)?;
    let browser = serde_json::json!({ "type": "browser", "pid": parent_id() });
    let mut shared = shared();
    writeln!(algodit, "{browser}")?;
    if let Some(hello) = &shared.hello {
        algodit.write_all(hello)?;
    }
    shared.algodit = Some(algodit.try_clone()?);
    Ok(algodit)
}

/// Algodit'in satırlarını tarayıcıya taşır.
fn read_algodit(algodit: UnixStream) -> io::Result<()> {
    for line in BufReader::new(algodit).lines() {
        write_browser(line?.as_bytes())?;
    }
    Ok(())
}

/// Tarayıcının mesajları uzunluğuyla başlar, Algodit'e birer satır olarak gider.
fn read_browser() -> io::Result<()> {
    let mut input = io::stdin().lock();
    loop {
        let mut length = [0; 4];
        input.read_exact(&mut length)?;
        let length = u32::from_ne_bytes(length) as usize;
        if length > LARGEST {
            return Err(io::ErrorKind::InvalidData.into());
        }
        let mut message = vec![0; length];
        input.read_exact(&mut message)?;
        message.push(b'\n');
        let mut shared = shared();
        if let Some(algodit) = &mut shared.algodit {
            algodit.write_all(&message).ok();
        }
        shared.hello.get_or_insert(message);
    }
}

fn write_browser(message: &[u8]) -> io::Result<()> {
    let length = u32::try_from(message.len()).map_err(io::Error::other)?;
    let mut output = io::stdout().lock();
    output.write_all(&length.to_ne_bytes())?;
    output.write_all(message)?;
    output.flush()
}
