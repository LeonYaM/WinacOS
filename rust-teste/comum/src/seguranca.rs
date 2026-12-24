//! Endurecimento e segurança local do WinacOS:
//! - Anti-DLL hijacking (remove o diretório atual da busca de DLLs e restringe a System32 + pasta do app).
//! - Isolamento local de arquivos (ACLs NTFS restritas ao usuário atual + SYSTEM em %APPDATA%\Shell e na pasta de instalação).
//! - Validação anti-phishing de URLs de atualização (somente HTTPS e origem oficial LeonYaM/WinacOS, sem `@` nem traversal).
//! - Validação anti-Zip-Slip de caminhos em pacotes .zip.

use std::os::windows::process::CommandExt;
use windows::core::w;
use windows::Win32::System::LibraryLoader::{
    SetDefaultDllDirectories, SetDllDirectoryW, LOAD_LIBRARY_SEARCH_APPLICATION_DIR, LOAD_LIBRARY_SEARCH_SYSTEM32,
};

const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const ORIGEM_OFICIAL: &str = "https://github.com/LeonYaM/WinacOS/releases/download/";

/// Endurece o processo atual contra DLL hijacking / sideloading de DLLs maliciosas.
pub fn endurecer_processo() {
    unsafe {
        let _ = SetDllDirectoryW(w!(""));
        let _ = SetDefaultDllDirectories(LOAD_LIBRARY_SEARCH_APPLICATION_DIR | LOAD_LIBRARY_SEARCH_SYSTEM32);
    }
}

/// Confere se uma URL de download de atualização é estritamente oficial (anti-phishing / anti-redirecionamento).
pub fn url_permitida_atualizacao(url: &str) -> bool {
    let u = url.trim();
    if !u.starts_with(ORIGEM_OFICIAL) {
        return false;
    }
    if u.contains('@') || u.contains("..") || u.contains('\\') || u.bytes().any(|b| b < 0x20 || b == 0x7F) {
        return false;
    }
    let sem_query = u.split('?').next().unwrap_or(u);
    sem_query.to_ascii_lowercase().ends_with(".zip")
}

/// Proteção contra Zip-Slip (path traversal) ao extrair arquivos de um .zip.
pub fn caminho_zip_seguro(nome: &str) -> bool {
    if nome.is_empty() || nome.contains('\0') || nome.contains(':') {
        return false;
    }
    let norm = nome.replace('\\', "/");
    if norm.starts_with('/') {
        return false;
    }
    !norm.split('/').any(|seg| seg == "..")
}

/// Restringe as permissões NTFS de uma pasta somente ao usuário atual e SYSTEM (impede acesso por outros usuários ou rede).
pub fn isolar_pasta(caminho: &str) -> bool {
    if caminho.is_empty() || !std::path::Path::new(caminho).exists() {
        return false;
    }
    let user = std::env::var("USERNAME").unwrap_or_default();
    if user.is_empty() {
        return false;
    }
    let grant_user = format!("{user}:(OI)(CI)F");
    std::process::Command::new("icacls.exe")
        .args([caminho, "/inheritance:r", "/grant:r", &grant_user, "/grant:r", "SYSTEM:(OI)(CI)F", "/T", "/C", "/Q"])
        .creation_flags(CREATE_NO_WINDOW)
        .status()
        .is_ok_and(|s| s.success())
}

/// Isola as pastas de configuração (%APPDATA%\Shell) e instalação (%LOCALAPPDATA%\Programs\WinacOS) ao usuário atual.
pub fn isolar_pastas_usuario() -> (bool, bool) {
    let cfg = std::env::var("APPDATA").map(|a| format!("{a}\\Shell")).unwrap_or_default();
    let inst = crate::edicao::pasta_instalacao();
    (isolar_pasta(&cfg), isolar_pasta(&inst))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valida_urls_oficiais_e_bloqueia_phishing() {
        assert!(url_permitida_atualizacao("https://github.com/LeonYaM/WinacOS/releases/download/build-28/WinacOS-build-28.zip"));
        assert!(!url_permitida_atualizacao("http://github.com/LeonYaM/WinacOS/releases/download/build-28/WinacOS-build-28.zip"));
        assert!(!url_permitida_atualizacao("https://github.com/LeonYaM/WinacOS/releases/download/build-28@evil.com/WinacOS.zip"));
        assert!(!url_permitida_atualizacao("https://evil.com/WinacOS-build-28.zip"));
        assert!(!url_permitida_atualizacao("https://github.com/LeonYaM/WinacOS/releases/download/../other/WinacOS.zip"));
        assert!(!url_permitida_atualizacao("https://github.com/LeonYaM/WinacOS/releases/download/build-28/WinacOS.exe"));
    }

    #[test]
    fn bloqueia_zip_slip() {
        assert!(caminho_zip_seguro("bin/WinacOSShell.exe"));
        assert!(!caminho_zip_seguro("../Windows/System32/evil.dll"));
        assert!(!caminho_zip_seguro("C:\\evil.exe"));
        assert!(!caminho_zip_seguro("/etc/passwd"));
    }
}
