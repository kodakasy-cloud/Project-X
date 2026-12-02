use project_x_persistence::Database;
use project_x_security::auth;
use std::{
    error::Error,
    io::{self, Write},
};

pub async fn setup() -> Result<(), Box<dyn Error>> {
    // This is a local terminal operation, never an HTTP endpoint.
    let url = std::env::var("DATABASE_URL")?;
    let db = Database::connect(&url).await?;
    println!("Conta administrativa local: Koda (login normalizado: koda).");
    println!("ATENCAO: se a conta existir, a senha sera substituida e as sessoes revogadas.");
    print!("Confirme digitando Koda: ");
    io::stdout().flush()?;
    let mut answer = String::new();
    io::stdin().read_line(&mut answer)?;
    if answer.trim() != "Koda" {
        println!("Cancelado.");
        return Ok(());
    }
    let password = rpassword::prompt_password("Nova senha ADM: ")?;
    if password.is_empty() || password.len() > 256 {
        return Err(io::Error::other("Senha invalida").into());
    }
    if !auth::valid_password(&password) {
        println!(
            "Senha fraca: permitida excepcionalmente apenas neste ambiente local. Nao publique este servidor com essa senha."
        );
        print!("Digite LOCAL para confirmar a excecao: ");
        io::stdout().flush()?;
        answer.clear();
        io::stdin().read_line(&mut answer)?;
        if answer.trim() != "LOCAL" {
            println!("Cancelado.");
            return Ok(());
        }
    }
    let confirmation = rpassword::prompt_password("Repita a senha ADM: ")?;
    if password != confirmation {
        return Err(io::Error::other("Senhas diferentes").into());
    }
    drop(confirmation);
    let hash = tokio::task::spawn_blocking(move || {
        auth::hash_password(&password).map_err(|_| io::Error::other("Falha no hash"))
    })
    .await??;
    db.provision_admin("koda", &hash)
        .await
        .map_err(|_| io::Error::other("Falha ao criar conta administrativa"))?;
    println!("[OK] Conta Koda configurada como ADM. Sessoes antigas revogadas.");
    Ok(())
}
