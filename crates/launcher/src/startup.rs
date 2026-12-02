use std::{
    io::{self, BufRead, BufReader, Read, Write},
    net::TcpStream,
    path::PathBuf,
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

const SITE: &str = "http://127.0.0.1:3100";

pub fn confirm() -> io::Result<bool> {
    loop {
        print!("Deseja iniciar o servidor? [S/N]: ");
        io::stdout().flush()?;
        let mut answer = String::new();
        if io::stdin().read_line(&mut answer)? == 0 {
            return Ok(false);
        }
        match answer.trim().to_ascii_lowercase().as_str() {
            "s" | "sim" => return Ok(true),
            "n" | "nao" | "não" => return Ok(false),
            _ => println!("Digite S ou N."),
        }
    }
}

pub fn executable() -> PathBuf {
    PathBuf::from("target")
        .join("debug")
        .join(format!("project-x-server{}", std::env::consts::EXE_SUFFIX))
}

fn server_ready() -> io::Result<bool> {
    let timeout = Duration::from_millis(500);
    let mut stream = TcpStream::connect_timeout(&([127, 0, 0, 1], 3100).into(), timeout)?;
    stream.set_read_timeout(Some(timeout))?;
    stream.set_write_timeout(Some(timeout))?;
    stream.write_all(
        b"GET /api/v1/ready HTTP/1.1\r\nHost: 127.0.0.1:3100\r\nConnection: close\r\n\r\n",
    )?;
    let mut line = String::new();
    BufReader::new(stream).read_line(&mut line)?;
    Ok(line.split_whitespace().nth(1) == Some("200"))
}

fn open_browser() -> io::Result<()> {
    let mut command = if cfg!(windows) {
        let mut command = Command::new("cmd.exe");
        command.args(["/C", "start", "", SITE]);
        command
    } else if cfg!(target_os = "macos") {
        let mut command = Command::new("open");
        command.arg(SITE);
        command
    } else {
        let mut command = Command::new("xdg-open");
        command.arg(SITE);
        command
    };
    let status = command
        .env_remove("DATABASE_URL")
        .env_remove("PGPASSWORD")
        .status()?;
    if status.success() {
        Ok(())
    } else {
        Err(io::Error::other("Falha ao abrir navegador"))
    }
}

fn relay<R: Read, W: Write>(
    mut reader: R,
    mut console: W,
    mut log: std::fs::File,
) -> io::Result<()> {
    let mut buf = [0u8; 8192];
    loop {
        let n = reader.read(&mut buf)?;
        if n == 0 {
            return Ok(());
        }
        // A console or disk error must not stop draining the child pipes.
        if let Err(error) = log.write_all(&buf[..n]) {
            eprintln!("[AVISO] Falha ao gravar log do servidor: {error}");
        }
        let _ = console.write_all(&buf[..n]);
        let _ = console.flush();
    }
}

pub fn launch(url: &str) -> Result<(), String> {
    super::diagnostics::game_port()?;
    println!("Iniciando servidor: {SITE}");
    std::fs::create_dir_all("logs").map_err(|e| e.to_string())?;
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis();
    let path = format!("logs/server-{timestamp}-{}.log", std::process::id());
    let log = std::fs::OpenOptions::new()
        .create_new(true)
        .append(true)
        .open(&path)
        .map_err(|e| e.to_string())?;
    let error_log = log.try_clone().map_err(|e| e.to_string())?;
    println!("Log do servidor: {path}");
    let mut child = Command::new(executable())
        .env("PROJECT_X_BIND", "127.0.0.1:3100")
        .env("DATABASE_URL", url)
        .env_remove("PGPASSWORD")
        .env("NO_COLOR", "1")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("Falha ao iniciar servidor: {e}"))?;
    let stdout = child
        .stdout
        .take()
        .ok_or("stdout do servidor indisponivel")?;
    let stderr = child
        .stderr
        .take()
        .ok_or("stderr do servidor indisponivel")?;
    let out_thread = thread::spawn(move || relay(stdout, io::stdout(), log));
    let err_thread = thread::spawn(move || relay(stderr, io::stderr(), error_log));
    let deadline = Instant::now() + Duration::from_secs(60);
    println!("Aguardando servidor e banco responderem...");
    while Instant::now() < deadline {
        if let Some(status) = child.try_wait().map_err(|e| e.to_string())? {
            let _ = out_thread.join();
            let _ = err_thread.join();
            return Err(format!(
                "Servidor encerrou antes de ficar pronto: {status}. Consulte {path}"
            ));
        }
        if server_ready().unwrap_or(false) {
            println!("[OK] Servidor e banco prontos. Abrindo {SITE}");
            if let Err(error) = open_browser() {
                eprintln!("[AVISO] {error}. Acesse {SITE} manualmente.");
            }
            break;
        }
        thread::sleep(Duration::from_millis(350));
    }
    if Instant::now() >= deadline {
        eprintln!("[AVISO] Prontidao nao confirmada. Navegador nao sera aberto automaticamente.");
    }
    let status = child.wait().map_err(|e| e.to_string())?;
    let _ = out_thread.join();
    let _ = err_thread.join();
    if status.success() {
        Ok(())
    } else {
        Err(format!("Servidor encerrou: {status}. Consulte {path}"))
    }
}
