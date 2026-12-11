use std::process::Command;

use crate::preferences::{read, DOMAIN};
const KEY: &str = "InterfaceLanguage";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Language {
    English,
    Spanish,
    Portuguese,
}

#[derive(serde::Serialize)]
pub struct Labels {
    pub appearance: &'static str,
    pub themes: [&'static str; 3],
    pub name: &'static str,
    pub play: &'static str,
    pub pause: &'static str,
    pub stop: &'static str,
    pub language: &'static str,
    pub text_size: &'static str,
    pub collapse: &'static str,
    pub restore: &'static str,
    pub quick: &'static str,
    pub resize: &'static str,
    pub preview: &'static str,
    pub outline: &'static str,
    pub plain: &'static str,
    pub about: &'static str,
    pub edit: &'static str,
    pub speed: &'static str,
    pub background: &'static str,
    pub settings: &'static str,
    pub multiple: &'static str,
    pub protection: &'static str,
    pub save_error: &'static str,
    pub restart_note: &'static str,
    pub restart_action: &'static str,
    pub cancel: &'static str,
    pub restart_error: &'static str,
    pub placeholder: &'static str,
}

impl Language {
    pub const ALL: [Self; 3] = [Self::English, Self::Spanish, Self::Portuguese];

    fn code(self) -> &'static str {
        match self {
            Self::English => "en",
            Self::Spanish => "es-419",
            Self::Portuguese => "pt-BR",
        }
    }

    pub fn load() -> Self {
        read(DOMAIN, KEY)
            .and_then(|code| {
                Self::ALL
                    .into_iter()
                    .find(|language| language.code() == code)
            })
            .unwrap_or(Self::Spanish)
    }

    pub fn save(self) {
        let result = Command::new("/usr/bin/defaults")
            .args(["write", DOMAIN, KEY, "-string", self.code()])
            .status();
        if !matches!(result, Ok(status) if status.success()) {
            eprintln!("Could not save language preference: {result:?}");
        }
    }

    pub fn labels(self) -> Labels {
        match self {
            Self::English => Labels {
                name: "English",
                appearance: "Appearance",
                themes: ["System", "Light", "Dark"],
                language: "Language",
                text_size: "Text size",
                collapse: "Collapse to one line",
                restore: "Restore previous size",
                quick: "Quick settings",
                resize: "Drag to resize",

                play: "Play",
                pause: "Pause",
                stop: "Stop",
                preview: "Preview",
                outline: "Script",
                plain: "Plain text",
                about: "About CueFloat",
                edit: "Edit",
                speed: "Speed (pt/s)",
                background: "Background opacity",
                settings: "Settings",
                multiple: "Allow multiple instances",
                protection: "Protect script when sharing",
                save_error: "Could not save this setting.",
                restart_note: "Turning protection off takes effect immediately. Turning it on restarts CueFloat and keeps your script and reading position.",
                restart_action: "Restart and enable",
                cancel: "Cancel",
                restart_error: "Restart failed. Your current session is still open.",
                placeholder: "Write or paste your script here…",
            },
            Self::Spanish => Labels {
                name: "Español",
                appearance: "Apariencia",
                themes: ["Sistema", "Claro", "Oscuro"],
                language: "Idioma",
                text_size: "Tamaño del texto",
                collapse: "Contraer a una línea",
                restore: "Restaurar tamaño anterior",
                quick: "Ajustes rápidos",
                resize: "Arrastra para redimensionar",

                play: "Reproducir",
                pause: "Pausar",
                stop: "Detener",
                preview: "Vista previa",
                outline: "Guion",
                plain: "Texto plano",
                about: "Acerca de CueFloat",
                edit: "Editar",
                speed: "Velocidad (pt/s)",
                background: "Opacidad del fondo",
                settings: "Ajustes",
                multiple: "Permitir varias instancias",
                protection: "Proteger el guion al compartir",
                save_error: "No se pudo guardar este ajuste.",
                restart_note: "Desactivar la protección tiene efecto inmediato. Al activarla, CueFloat se reinicia y conserva el guion y el punto de lectura.",
                restart_action: "Reiniciar y activar",
                cancel: "Cancelar",
                restart_error: "No se pudo reiniciar. Tu sesión sigue abierta.",
                placeholder: "Escribe o pega tu guion aquí…",
            },
            Self::Portuguese => Labels {
                name: "Português",
                appearance: "Aparência",
                themes: ["Sistema", "Claro", "Escuro"],
                language: "Idioma",
                text_size: "Tamanho do texto",
                collapse: "Recolher para uma linha",
                restore: "Restaurar tamanho anterior",
                quick: "Ajustes rápidos",
                resize: "Arraste para redimensionar",

                play: "Reproduzir",
                pause: "Pausar",
                stop: "Parar",
                preview: "Prévia",
                outline: "Roteiro",
                plain: "Texto simples",
                about: "Sobre o CueFloat",
                edit: "Editar",
                speed: "Velocidade (pt/s)",
                background: "Opacidade do fundo",
                settings: "Configurações",
                multiple: "Permitir várias instâncias",
                protection: "Proteger o roteiro ao compartilhar",
                save_error: "Não foi possível salvar esta configuração.",
                restart_note: "Desativar a proteção tem efeito imediato. Ao ativá-la, o CueFloat reinicia e mantém o roteiro e a posição de leitura.",
                restart_action: "Reiniciar e ativar",
                cancel: "Cancelar",
                restart_error: "Não foi possível reiniciar. Sua sessão continua aberta.",
                placeholder: "Escreva ou cole seu roteiro aqui…",
            },
        }
    }
}
