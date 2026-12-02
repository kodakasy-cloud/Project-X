use std::{
    fs, io,
    time::{SystemTime, UNIX_EPOCH},
};

#[derive(Default)]
pub struct Report {
    entries: Vec<(String, String, bool)>,
}

impl Report {
    pub fn add(&mut self, name: &str, result: Result<String, String>) {
        let ok = result.is_ok();
        let detail = result.unwrap_or_else(|e| e);
        println!("[{}] {name}: {detail}", if ok { "OK" } else { "FAIL" });
        self.entries.push((name.into(), detail, ok));
    }

    pub fn ready(&self) -> bool {
        !self.entries.is_empty() && self.entries.iter().all(|entry| entry.2)
    }

    pub fn save(&self) -> io::Result<()> {
        let passed = self.entries.iter().filter(|entry| entry.2).count();
        let mut text =
            "PROJECT X | NATIVE LAUNCHER\nServidor: 127.0.0.1:3100\nBanco: project_x\n".to_string();
        for (name, detail, ok) in &self.entries {
            text.push_str(&format!(
                "[{}] {name}: {detail}\n",
                if *ok { "OK" } else { "FAIL" }
            ));
        }
        text.push_str(&format!("Aprovados: {passed}/{}\nEstado: {}\nMigracoes: somente durante a inicializacao do servidor.\n", self.entries.len(), if self.ready() { "READY" } else { "BLOCKED" }));
        println!("\n================ SYSTEM REPORT ================\n{text}");
        fs::create_dir_all("logs")?;
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis();
        let path = format!("logs/launcher-{timestamp}-{}.log", std::process::id());
        fs::write(&path, text)?;
        println!("Relatorio salvo: {path}");
        Ok(())
    }
}
