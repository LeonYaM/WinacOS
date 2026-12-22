//! Porte de src\comum\nomes.h e abrircom.h: os nomes dos executáveis e "abrir no app do Mac" (áudio -> Música,
//! vídeo -> QuickTime).

pub const EXE_SHELL: &str = "WinacOSShell.exe";
pub const EXE_FINDER: &str = "WinacOSFinder.exe";
pub const EXE_SETTINGS: &str = "WinacOSSettings.exe";
pub const EXE_MONITOR: &str = "WinacOSActivityMonitor.exe";
pub const EXE_TERMINAL: &str = "WinacOSTerminal.exe";
pub const EXE_CALCULATOR: &str = "WinacOSCalculator.exe";
pub const EXE_NOTES: &str = "WinacOSNotes.exe";
pub const EXE_SCREENSHOT: &str = "WinacOSScreenshot.exe";
pub const EXE_ARCHIVE: &str = "WinacOSArchiveUtility.exe";
pub const EXE_PREVIEW: &str = "WinacOSPreview.exe";
pub const EXE_REMINDERS: &str = "WinacOSReminders.exe";
pub const EXE_CALENDAR: &str = "WinacOSCalendar.exe";
pub const EXE_TEXTEDIT: &str = "WinacOSTextEdit.exe";
pub const EXE_CLOCK: &str = "WinacOSClock.exe";
pub const EXE_WEATHER: &str = "WinacOSWeather.exe";
pub const EXE_MAPS: &str = "WinacOSMaps.exe";
pub const EXE_APPSTORE: &str = "WinacOSAppStore.exe";
pub const EXE_SAFARI: &str = "WinacOSSafari.exe";
pub const EXE_CONTACTS: &str = "WinacOSContacts.exe";
pub const EXE_PHOTOS: &str = "WinacOSPhotos.exe";
pub const EXE_TIMEMACHINE: &str = "WinacOSTimeMachine.exe";
pub const EXE_MUSIC: &str = "WinacOSMusic.exe";
pub const EXE_QUICKTIME: &str = "WinacOSQuickTime.exe";
pub const EXE_FORCEQUIT: &str = "WinacOSForceQuit.exe";
pub const EXE_TITLEBARS: &str = "WinacOSTitleBars.exe";
pub const DLL_WINDOW: &str = "WinacOSWindow.dll";
pub const DLL_WINDOW32: &str = "WinacOSWindow32.dll";
pub const DLL_GANCHO: &str = "WinacOSGancho.dll";
pub const DLL_GANCHO32: &str = "WinacOSGancho32.dll";

/// O app do Mac para o arquivo (caminho completo do .exe ao lado deste), ou None
pub fn app_mac_para(path: &str) -> Option<String> {
    let p = std::path::Path::new(path);
    let x = p.extension()?.to_string_lossy().to_lowercase();
    let exe = match x.as_str() {
        "mp3" | "m4a" | "flac" | "wav" | "aac" | "ogg" | "wma" | "aif" | "aiff" | "opus" => EXE_MUSIC,
        "mp4" | "mov" | "m4v" | "mkv" | "avi" | "wmv" | "webm" | "mpg" | "mpeg" | "3gp" => EXE_QUICKTIME,
        _ => return None,
    };
    let full = crate::exe_dir().join(exe);
    full.exists().then(|| full.to_string_lossy().into_owned())
}

/// true = abriu no nosso app. midia_padrao=0 (Ajustes > Geral > Apps Padrão, GitHub #14): áudio e vídeo ficam com o app
/// padrão do Windows (false)
pub fn abrir_no_app_mac(path: &str) -> bool {
    if crate::ajustes::setting("midia_padrao", "1") == "0" {
        return false;
    }
    abrir_no_app_mac_sempre(path)
}
/// o mesmo, sem olhar o midia_padrao: a Pré-Visualização aberta com um vídeo/música não sabe mostrá-lo (entrega sempre)
pub fn abrir_no_app_mac_sempre(path: &str) -> bool {
    match app_mac_para(path) {
        Some(app) => crate::shell_open(&app, Some(&format!("\"{path}\""))),
        None => false,
    }
}
