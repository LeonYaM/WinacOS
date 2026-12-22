//! A versão em Rust é uma instalação à parte, ao lado da do C++ (pedido do usuário, 27/11/2026): pasta, tarefa de
//! login, registro em Aplicativos instalados, atalhos e "Abrir com" próprios, e nunca se atualiza pelo GitHub (as
//! releases de lá são o build do C++ e trocariam esta instalação por ele). Os dados (%APPDATA%\Shell) são os mesmos,
//! para trocar de uma para a outra sem perder os ajustes. Só uma das duas pode ser o shell ativo por vez.

//!
//! Edição única (01/12/2026: o usuário decidiu publicar só a versão em Rust e parar de manter as duas): compilado com
//! a variável WACOS_EDICAO_UNICA (build-rust.ps1 -Unica), o Rust assume a identidade da instalação normal: a pasta
//! Programs\WacOS, a tarefa "WacOS", "WacOS" em Aplicativos instalados, os ProgIDs Sequoia* e a atualização pelo
//! GitHub. Assim o atualizador de quem tem o C++ troca os programas pelos do Rust no mesmo lugar, sem reinstalar.

/// compilado como a edição única (WinacOS)
pub const UNICA: bool = option_env!("WINACOS_EDICAO_UNICA").is_some() || option_env!("WACOS_EDICAO_UNICA").is_some();

/// %LOCALAPPDATA%\Programs\<PASTA>
pub const PASTA: &str = if UNICA { "WinacOS" } else { "WinacOS-Rust" };
/// nome em Aplicativos instalados, no atalho do Menu Iniciar e na pasta dos apps
pub const NOME: &str = if UNICA { "WinacOS" } else { "WinacOS (Rust)" };
/// tarefa agendada do login
pub const TAREFA: &str = if UNICA { "WinacOS" } else { "WinacOS-Rust" };
/// tarefa das barras de título sem o Shell
pub const TAREFA_BARRAS: &str = if UNICA { "WinacOS Title Bars" } else { "WinacOS-Rust Title Bars" };
/// HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\<CHAVE>
pub const CHAVE_DESINSTALAR: &str = if UNICA { "WinacOS" } else { "WinacOS-Rust" };
/// prefixo dos ProgIDs e das Capabilities de Música e QuickTime
pub const PROGID: &str = if UNICA { "WinacOS" } else { "WinacOSRust" };
/// ProgIDs, chaves das Capabilities e nomes em Aplicativos padrão de Música e QuickTime
pub const PROG_MUSICA: &str = if UNICA { "WinacOSMusic.Audio" } else { "WinacOSRust.Music.Audio" };
pub const PROG_QUICKTIME: &str = if UNICA { "WinacOSQuickTime.Video" } else { "WinacOSRust.QuickTime.Video" };
pub const CHAVE_SOFTWARE: &str = if UNICA { "Software\\WinacOSShell" } else { "Software\\WinacOS-Rust" };
pub const CAP_MUSICA: &str = if UNICA { "Software\\WinacOSShell\\Musica\\Capabilities" } else { "Software\\WinacOS-Rust\\Musica\\Capabilities" };
pub const CAP_QUICKTIME: &str = if UNICA { "Software\\WinacOSShell\\QuickTime\\Capabilities" } else { "Software\\WinacOS-Rust\\QuickTime\\Capabilities" };
pub const REG_MUSICA: &str = if UNICA { "WinacOS Music" } else { "WinacOS (Rust) Music" };
pub const REG_QUICKTIME: &str = if UNICA { "WinacOS QuickTime Player" } else { "WinacOS (Rust) QuickTime Player" };
/// Pré-Visualização como visualizador de imagens (issue #442)
pub const PROG_PREVIEW: &str = if UNICA { "WinacOSPreview.Image" } else { "WinacOSRust.Preview.Image" };
pub const CAP_PREVIEW: &str = if UNICA { "Software\\WinacOSShell\\Preview\\Capabilities" } else { "Software\\WinacOS-Rust\\Preview\\Capabilities" };
pub const REG_PREVIEW: &str = if UNICA { "WinacOS Preview" } else { "WinacOS (Rust) Preview" };
/// atualização automática pelo GitHub (LeonYaM/WinacOS) na edição única
pub const ATUALIZA_PELO_GITHUB: bool = UNICA;

/// pasta da instalação desta edição
pub fn pasta_instalacao() -> String {
    format!("{}\\Programs\\{PASTA}", std::env::var("LOCALAPPDATA").unwrap_or_default())
}
/// o processo `exe` (caminho completo) é desta instalação?
pub fn desta_instalacao(caminho: &str) -> bool {
    let base = pasta_instalacao().to_lowercase();
    let c = caminho.to_lowercase();
    c.starts_with(&format!("{base}\\")) || !c.contains("\\programs\\winacos\\")
}
