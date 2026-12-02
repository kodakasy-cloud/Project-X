// Standalone Windows bootstrap. No Cargo dependencies or workspace changes.
use std::{fs::{self, OpenOptions}, io::{self, Read, Write}, os::windows::fs::OpenOptionsExt, path::{Path, PathBuf}, process::{Command, ExitCode, Stdio}, thread, time::{Duration, Instant, SystemTime, UNIX_EPOCH}};

#[link(name = "kernel32")]
unsafe extern "system" {
    fn OpenProcess(access: u32, inherit: i32, pid: u32) -> isize;
    fn QueryFullProcessImageNameW(handle: isize, flags: u32, name: *mut u16, size: *mut u32) -> i32;
    fn CloseHandle(handle: isize) -> i32;
    fn TerminateProcess(handle: isize, code: u32) -> i32;
    fn WaitForSingleObject(handle: isize, millis: u32) -> u32;
}
struct Handle(isize);
impl Drop for Handle { fn drop(&mut self) { unsafe { CloseHandle(self.0); } } }
fn open(pid: u32, terminate: bool) -> io::Result<Handle> {
    let h = unsafe { OpenProcess(0x1000 | 0x100000 | if terminate { 1 } else { 0 }, 0, pid) };
    if h == 0 { Err(io::Error::last_os_error()) } else { Ok(Handle(h)) }
}
fn image(h: &Handle) -> io::Result<PathBuf> {
    let mut buf = vec![0u16; 32768]; let mut n = buf.len() as u32;
    if unsafe { QueryFullProcessImageNameW(h.0, 0, buf.as_mut_ptr(), &mut n) } == 0 { return Err(io::Error::last_os_error()); }
    Ok(PathBuf::from(String::from_utf16_lossy(&buf[..n as usize])))
}
fn normalized(p: &Path) -> String {
    let s = fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf()).to_string_lossy().into_owned();
    s.trim_start_matches(r"\\?\").to_lowercase()
}
fn ask(prompt: &str) -> io::Result<bool> {
    loop { print!("{prompt} [S/N]: "); io::stdout().flush()?; let mut s = String::new(); if io::stdin().read_line(&mut s)? == 0 { return Ok(false); } match s.trim().to_ascii_lowercase().as_str() { "s" | "sim" => return Ok(true), "n" | "nao" => return Ok(false), _ => println!("Digite S ou N.") } }
}
fn inspect(root: &Path, name: &str) -> Result<(), String> {
    let output = Command::new("tasklist.exe").args(["/FI", &format!("IMAGENAME eq {name}"), "/FO", "CSV", "/NH"]).output().map_err(|e| e.to_string())?;
    if !output.status.success() { return Err(format!("tasklist falhou: {}", output.status)); }
    let expected = root.join("target").join("debug").join(name);
    for line in String::from_utf8_lossy(&output.stdout).lines() {
        let mut fields = line.trim().trim_matches('"').split("\",\"");
        if !fields.next().unwrap_or("").eq_ignore_ascii_case(name) { continue; }
        let pid = fields.next().ok_or("PID ausente")?.parse::<u32>().map_err(|_| "PID invalido")?;
        let h = open(pid, false).map_err(|e| format!("Nao foi possivel verificar {name} PID {pid}: {e}. Feche manualmente."))?;
        let path = image(&h).map_err(|e| format!("PID {pid}: {e}"))?;
        println!("[PROCESSO] {name} | PID {pid} | {}", path.display());
        if normalized(&path) != normalized(&expected) { return Err("Processo de outro caminho. Nenhum encerramento autorizado; feche manualmente se apropriado.".into()); }
        if !ask("Encerrar este processo FORCADAMENTE? Prefira Ctrl+C na janela antiga; dados em memoria podem ser perdidos").map_err(|e| e.to_string())? { return Err("Inicializacao cancelada. Feche a instancia anterior normalmente.".into()); }
        // Keep the original handle alive and validate the termination handle again.
        if unsafe { WaitForSingleObject(h.0, 0) } == 0 { continue; }
        let stop = open(pid, true).map_err(|e| e.to_string())?;
        if normalized(&image(&stop).map_err(|e| e.to_string())?) != normalized(&expected) || unsafe { WaitForSingleObject(h.0, 0) } != 258 { return Err("Processo mudou ou encerrou; repita a inicializacao.".into()); }
        if unsafe { TerminateProcess(stop.0, 1) } == 0 { return Err(format!("Falha ao encerrar PID {pid}: {}", io::Error::last_os_error())); }
        if unsafe { WaitForSingleObject(stop.0, 5000) } != 0 { return Err(format!("PID {pid} nao encerrou a tempo")); }
        println!("[OK] PID {pid} encerrado mediante autorizacao.");
    }
    Ok(())
}
fn check_file(p: &Path) -> Result<(), String> {
    for _ in 0..5 {
        match OpenOptions::new().read(true).write(true).share_mode(0).open(p) {
            Ok(_) => return Ok(()),
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(()),
            Err(e) if matches!(e.raw_os_error(), Some(5 | 32 | 33)) => thread::sleep(Duration::from_millis(300)),
            Err(e) => return Err(format!("{}: {e}", p.display())),
        }
    }
    Err(format!("Executavel bloqueado ou sem permissao: {}. Feche instancias antigas e verifique permissoes ou antivirus, sem desativar protecoes.", p.display()))
}
fn pump<R: Read, W: Write>(mut reader: R, mut console: W, log: &std::sync::Mutex<fs::File>) -> io::Result<()> {
    let mut buf = [0u8; 8192];
    loop {
        let n = reader.read(&mut buf)?;
        if n == 0 { break; }
        log.lock().map_err(|_| io::Error::other("Log bloqueado"))?.write_all(&buf[..n])?;
        console.write_all(&buf[..n])?;
        console.flush()?;
    }
    Ok(())
}
fn cargo(stage: &str, args: &[&str], log: &std::sync::Mutex<fs::File>) -> Result<(), String> {
    let start = Instant::now();
    let heading = format!("\n[ETAPA] {stage} | cargo {}\n", args.join(" "));
    print!("{heading}");
    log.lock().map_err(|_| "Log bloqueado")?.write_all(heading.as_bytes()).map_err(|e| e.to_string())?;
    let mut child = Command::new("cargo.exe").args(args)
        .env_remove("DATABASE_URL").env_remove("PGPASSWORD")
        .stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().map_err(|e| format!("{stage}: {e}"))?;
    let stdout = child.stdout.take().ok_or("stdout indisponivel")?;
    let stderr = child.stderr.take().ok_or("stderr indisponivel")?;
    let (status, out, err) = thread::scope(|scope| {
        let a = scope.spawn(|| pump(stdout, io::stdout(), log));
        let b = scope.spawn(|| pump(stderr, io::stderr(), log));
        let status = child.wait();
        (status, a.join(), b.join())
    });
    let status = status.map_err(|e| e.to_string())?;
    let detail = format!("[{}] {stage} | {status} | {:.1}s\n", if status.success() { "OK" } else { "FAIL" }, start.elapsed().as_secs_f64());
    print!("{detail}");
    log.lock().map_err(|_| "Log bloqueado")?.write_all(detail.as_bytes()).map_err(|e| e.to_string())?;
    out.map_err(|_| "Falha na thread stdout")?.map_err(|e| e.to_string())?;
    err.map_err(|_| "Falha na thread stderr")?.map_err(|e| e.to_string())?;
    if status.success() { Ok(()) } else { Err(format!("Etapa {stage} falhou: {status}")) }
}
fn mode() -> Result<u8, String> {
    loop {
        println!("\nPROJECT X | UNIFIED LAUNCHER\n[1] Iniciar rapido (Enter)\n[2] Diagnostico completo + iniciar\n[3] Configurar conta ADM local\n[0] Sair");
        print!("Modo: "); io::stdout().flush().map_err(|e| e.to_string())?;
        let mut answer = String::new();
        if io::stdin().read_line(&mut answer).map_err(|e| e.to_string())? == 0 { return Err("Entrada encerrada".into()); }
        match answer.trim() {
            "" | "1" => return Ok(1),
            "2" => return Ok(2),
            "3" => return Ok(3),
            "0" => return Err("Inicializacao cancelada".into()),
            _ => println!("Escolha 1, 2, 3 ou 0."),
        }
    }
}
fn run() -> Result<(), String> {
    let root = std::env::current_dir().map_err(|e| e.to_string())?;
    if !root.join("Cargo.toml").is_file() { return Err("Execute na raiz do projeto".into()); }
    fs::create_dir_all(root.join("logs")).map_err(|e| e.to_string())?;
    let lock = OpenOptions::new().read(true).write(true).create(true).truncate(false).open(root.join("logs/launcher.guard.lock")).map_err(|e| e.to_string())?;
    lock.try_lock().map_err(|e| format!("Outra inicializacao esta ativa ou o lock esta inacessivel: {e}. Feche a janela anterior."))?;
    println!("[OK] Protecao de instancia exclusiva ativa.");
    // Stop the old launcher first, then check server independently.
    inspect(&root, "project-x-launcher.exe")?;
    inspect(&root, "project-x-server.exe")?;
    for name in ["project-x-launcher.exe", "project-x-server.exe"] { check_file(&root.join("target/debug").join(name))?; }
    let listener = std::net::TcpListener::bind("127.0.0.1:3100").map_err(|e| format!("Porta 3100 indisponivel: {e}. Nenhum processo desconhecido sera encerrado."))?;
    drop(listener);
    println!("[OK] Executaveis e porta verificados.");
    let selected = mode()?;
    let timestamp = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_millis();
    let log_path = root.join("logs").join(format!("build-{timestamp}-{}.log", std::process::id()));
    let log = std::sync::Mutex::new(fs::File::create(&log_path).map_err(|e| e.to_string())?);
    println!("Log de compilacao: {}", log_path.display());
    if selected == 2 {
        cargo("Formatacao", &["fmt", "--all"], &log)?;
        cargo("Validacao de formato", &["fmt", "--all", "--", "--check"], &log)?;
        cargo("Cargo check", &["check", "--workspace", "--target-dir", "target"], &log)?;
        cargo("Testes", &["test", "--workspace", "--target-dir", "target"], &log)?;
        cargo("Clippy", &["clippy", "--workspace", "--all-targets", "--target-dir", "target", "--", "-D", "warnings"], &log)?;
    }
    cargo("Build unificado", &["build", "-p", "project-x-launcher", "-p", "project-x-server", "--target-dir", "target"], &log)?;
    let status = Command::new(root.join("target/debug/project-x-launcher.exe"))
        .env_remove("DATABASE_URL").env_remove("PGPASSWORD")
        .arg("--prepared")
        .args(if selected == 3 { vec!["--setup-admin"] } else { vec![] })
        .status().map_err(|e| format!("Native Launcher: {e}"))?;
    if !status.success() { return Err(format!("Native Launcher encerrou: {status}. Consulte logs/launcher-*.log e logs/server-*.log")); }
    drop(lock);
    Ok(())
}
fn main() -> ExitCode { match run() { Ok(()) => ExitCode::SUCCESS, Err(e) => { eprintln!("[ERRO] {e}"); ExitCode::FAILURE } } }
