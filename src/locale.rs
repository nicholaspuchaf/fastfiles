//! Interface language shared by windows and background operations.
//! Paths, user text and command IDs always keep their original values.
use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicBool, Ordering};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Language {
    English,
    Portuguese,
    #[default]
    #[serde(other)]
    System,
}

static ENGLISH: AtomicBool = AtomicBool::new(false);

#[cfg(any(not(windows), test))]
fn detect(mut read: impl FnMut(&str) -> Option<String>) -> Language {
    let locale = ["LC_ALL", "LC_MESSAGES", "LANG"]
        .into_iter()
        .filter_map(&mut read)
        .find(|s| !s.trim().is_empty())
        .unwrap_or_default();
    let language = locale
        .trim()
        .split(['_', '-', '.', '@'])
        .next()
        .unwrap_or_default();
    if language.eq_ignore_ascii_case("pt") {
        Language::Portuguese
    } else {
        Language::English
    }
}

impl Language {
    pub fn apply(self) {
        let language = if self == Self::System {
            #[cfg(windows)]
            {
                // SAFETY: sem argumentos. O campo primário identifica todas as variantes do português.
                let id = unsafe { windows_sys::Win32::Globalization::GetUserDefaultUILanguage() };
                if id & 0x3ff == 0x16 {
                    Language::Portuguese
                } else {
                    Language::English
                }
            }
            #[cfg(not(windows))]
            detect(|name| std::env::var(name).ok())
        } else {
            self
        };
        ENGLISH.store(language == Self::English, Ordering::Relaxed);
    }
}

pub fn english() -> bool {
    ENGLISH.load(Ordering::Relaxed)
}

/// Keep formatting checked by the compiler in both languages.
#[macro_export]
macro_rules! localized {
    ($pt:literal,$en:literal $(,$arg:expr)* $(,)?) => {
        if $crate::locale::english(){format!($en $(,$arg)*)}else{format!($pt $(,$arg)*)}
    }
}

pub fn tr(key: &str) -> &str {
    if english() {
        english_label(key)
    } else {
        key
    }
}

fn english_label(key: &str) -> &str {
    match key {
        "Caminho inseguro ou tipo de arquivo não permitido." => {
            "Unsafe path or unsupported file type."
        }
        "O compactado excede os limites de segurança." => "Archive exceeds safety limits.",
        "Pasta inexistente." => "Folder does not exist.",
        "Tamanho inválido." => "Invalid size.",
        "Nome duplicado." => "Duplicate name.",
        "Somente leitura. Extraia os itens primeiro." => "Read only. Extract items first.",
        "Compactando…" => "Compressing…",
        "Verificando…" => "Verifying…",
        "Extraindo…" => "Extracting…",
        "Verificação concluída sem erros." => "Verification completed without errors.",
        "Extrair aqui" => "Extract here",
        "Meu tema" => "My theme",
        "Extrair tudo" => "Extract all",
        "Extrair seleção" => "Extract selection",
        "Verificar integridade" => "Verify integrity",
        "Compactar em…" => "Compress to…",
        "Senha disponível somente para ZIP." => "Passwords are available for ZIP only.",
        "Ícone da pasta" => "Folder icon",
        "Padrão" => "Default",
        "Código" => "Code",
        "Vídeo" => "Video",
        "Destaque" => "Accent",
        "Efeitos" => "Effects",
        "Desempenho" => "Performance",
        "Equilibrado" => "Balanced",
        "Alto" => "High",
        "Oceano" => "Ocean",
        "Floresta" => "Forest",
        "Ameixa" => "Plum",
        "Criar ZIP com senha" => "Create password-protected ZIP",
        "Senha incorreta." => "Incorrect password.",
        "Senha" => "Password",
        "Protegido por senha" => "Password protected",
        "Somente leitura" => "Read only",
        "O destino já existe." => "Destination already exists.",
        "Atualize a lista de dispositivos." => "Refresh the device list.",
        "Outro gerenciador já está ativo." => "Another file manager is already active.",
        "Nenhuma associação anterior salva." => "No previous association saved.",
        "O desktop não confirmou a associação." => "Desktop did not confirm the association.",
        "Use SMB, SFTP ou MTP sem senha no endereço." => {
            "Use SMB, SFTP or MTP without a password in the address."
        }
        "Aguarde…" => "Please wait…",
        "Tornar padrão" => "Set as default",
        "Restaurar anterior" => "Restore previous",
        "Notificações" => "Notifications",
        "Dispositivos e rede" => "Devices and network",
        "Conectar" => "Connect",
        "Montar" => "Mount",
        "Desmontar" => "Unmount",
        "Já existe. Confirme para substituir." => "Already exists. Confirm to replace.",
        "Confira o tipo e a quantidade de itens." => "Check the type and number of items.",
        "Escolher arquivo" => "Choose a file",
        "Escolher arquivos" => "Choose files",
        "Escolher pasta" => "Choose folder",
        "Salvar como" => "Save as",
        "Salvar" => "Save",
        "Selecionar" => "Select",
        "Abrir com…" => "Open with…",
        "Opcionais ausentes" => "Missing optional packages",
        "Idioma" => "Language",
        "Excluir" => "Delete",
        "Mais opções" => "More options",
        "Espaço" => "Space",
        " (parcial)" => " (partial)",
        " só no Rustfiles" => " in Rustfiles only",
        "A entrada da lixeira mudou. Atualize a lista." => "Trash entry changed. Refresh the list.",
        "A lixeira está vazia." => "Trash is empty.",
        "A pasta contém o diário ativo do Rustfiles." => {
            "The folder contains the active Rustfiles journal."
        }
        "A pasta de destino está dentro da origem." => {
            "The destination folder is inside the source."
        }
        "A pasta de origem mudou." => "The source folder changed.",
        "A pasta temporária foi substituída." => "The temporary folder was replaced.",
        "A área de transferência não contém arquivos locais." => {
            "No local files on the clipboard."
        }
        "Abrir" => "Open",
        "Abrir no VS Code" => "Open in VS Code",
        "Abrir no Zed" => "Open in Zed",
        "Abrir no editor configurado" => "Open in default editor",
        "Abrir no terminal" => "Open in terminal",
        "Abrir terminal" => "Open terminal",
        "Acesso rápido" => "Quick access",
        "Aguarde a conclusão ou cancele as transferências antes de fechar." => {
            "Wait for transfers to finish or cancel them before closing."
        }
        "Aguarde a operação atual." => "Wait for the current operation.",
        "Aguarde as transferências." => "Wait for transfers to finish.",
        "Animações" => "Animations",
        "Aplicar a todos" => "Apply to all",
        "Arquivo" => "File",
        "Arquivo vazio" => "Empty file",
        "Atalho" => "Shortcut",
        "Atualizar" => "Refresh",
        "Atualizar · F5" => "Refresh · F5",
        "Avançar" => "Forward",
        "Avançar · Alt+→" => "Forward · Alt+→",
        "Barra lateral" => "Sidebar",
        "Buscar em subpastas" => "Search subfolders",
        "Calculando tamanho" => "Calculating size",
        "Calcular tamanho" => "Calculate size",
        "Caminho" => "Path",
        "Caminho inválido." => "Invalid path.",
        "Cancelado." => "Canceled.",
        "Cancelar" => "Cancel",
        "Cancelar cálculo" => "Cancel calculation",
        "Carregando…" => "Loading…",
        "Claro" => "Light",
        "Colar" => "Paste",
        "Colar · Ctrl+V" => "Paste · Ctrl+V",
        "Comandos" => "Commands",
        "Concluindo movimento" => "Finishing move",
        "Configurações" => "Settings",
        "Configure VISUAL ou EDITOR." => "Set VISUAL or EDITOR.",
        "Confira as chaves do padrão." => "Check the braces in the pattern.",
        "Confirmar" => "Confirm",
        "Continuar" => "Resume",
        "Copiado para a área de transferência" => "Copied to clipboard",
        "Copiando" => "Copying",
        "Copiar" => "Copy",
        "Copiar caminho" => "Copy path",
        "Copiar caminhos" => "Copy paths",
        "Copiar · Ctrl+C" => "Copy · Ctrl+C",
        "Copie arquivos antes de colar." => "Copy files before pasting.",
        "Ctrl+Alt e uma tecla livre · Backspace restaura o padrão" => {
            "Ctrl+Alt and an unused key · Backspace resets"
        }
        "Cópia indisponível" => "Copy unavailable",
        "Data de modificação" => "Date modified",
        "Desafixar" => "Unpin",
        "Desafixar dos favoritos" => "Unpin from favorites",
        "Desafixar pasta atual" => "Unpin current folder",
        "Desfazer" => "Undo",
        "Destacar aba" => "Move tab to new window",
        "Destacar aba · Ctrl+Shift+W" => "Move tab to new window · Ctrl+Shift+W",
        "Destino de restauração inválido." => "Invalid restore destination.",
        "Destino inválido." => "Invalid destination.",
        "Detalhes" => "Details",
        "Detalhes · Alt+Enter" => "Details · Alt+Enter",
        "Digite um nome válido, sem barras." => "Enter a valid name without slashes.",
        "Diretório de dados indisponível." => "Data directory unavailable.",
        "Dispensar aviso" => "Dismiss",
        "Documentos" => "Documents",
        "Dois painéis" => "Dual pane",
        "Dois painéis · F3" => "Dual pane · F3",
        "Duplicar" => "Duplicate",
        "Editar caminho" => "Edit path",
        "Editar caminho · Ctrl+L" => "Edit path · Ctrl+L",
        "Editor ausente." => "Missing editor.",
        "Editor inválido." => "Invalid editor.",
        "Entrada de lixeira inválida." => "Invalid trash entry.",
        "Enviar à lixeira" => "Move to trash",
        "Enviar à lixeira?" => "Move to trash?",
        "Escolha um destino fora da origem." => "Choose a destination outside the source.",
        "Escuro" => "Dark",
        "Etiqueta · Concluído" => "Tag · Done",
        "Etiqueta · Revisar" => "Tag · Review",
        "Etiqueta · Trabalho" => "Tag · Work",
        "Falta o caminho original." => "Missing original path.",
        "Favoritos" => "Favorites",
        "Fechar configurações" => "Close settings",
        "Fechar detalhes" => "Close details",
        "Fechar prévia" => "Close preview",
        "Fechar prévia · Esc" => "Close preview · Esc",
        "Filtrar" => "Filter",
        "Filtrar nesta pasta" => "Filter this folder",
        "Filtrar · Ctrl+F" => "Filter · Ctrl+F",
        "Finalizando" => "Finishing",
        "Fixar nos favoritos" => "Pin to favorites",
        "Fixar pasta atual" => "Pin current folder",
        "Git indisponível ou pasta fora de um repositório." => {
            "Git unavailable or folder outside a repository."
        }
        "Git · atualizar status desta pasta" => "Git · Refresh folder status",
        "Grade" => "Grid",
        "Grade · Ctrl+2" => "Grid · Ctrl+2",
        "Histórico de operações" => "Operation history",
        "Ignorar" => "Skip",
        "Imagens" => "Pictures",
        "Inverter ordem" => "Reverse order",
        "Início" => "Home",
        "Itens" => "Items",
        "Já existe um item com esse nome." => "An item with this name already exists.",
        "Leitura interrompida." => "Reading interrupted.",
        "Limpar filtro" => "Clear filter",
        "Lista" => "List",
        "Lista de arquivos inválida." => "Invalid file list.",
        "Lista · Ctrl+1" => "List · Ctrl+1",
        "Lixeira" => "Trash",
        "Lixeira · Delete" => "Trash · Delete",
        "Mais ações" => "More actions",
        "Manter ambos" => "Keep both",
        "Metadados da lixeira inválidos." => "Invalid trash metadata.",
        "Modificado" => "Modified",
        "Mostrar itens ocultos" => "Show hidden items",
        "Mostrar ocultos" => "Show hidden items",
        "Mover" => "Move",
        "Mover para cima" => "Move up",
        "Música" => "Music",
        "Nenhum resultado" => "No results",
        "Nenhuma aba fechada" => "No closed tabs",
        "Nenhuma operação disponível." => "No operations available.",
        "Nenhuma operação registrada." => "No operations recorded.",
        "Nome" => "Name",
        "Nome inválido." => "Invalid name.",
        "Nova aba" => "New tab",
        "Nova aba · Ctrl+T" => "New tab · Ctrl+T",
        "Nova pasta" => "New folder",
        "Nova pasta · Ctrl+Shift+N" => "New folder · Ctrl+Shift+N",
        "Novo arquivo" => "New file",
        "Não foi possível iniciar a leitura." => "Could not start reading.",
        "Não foi possível reservar um nome na lixeira." => "Could not reserve a name in trash.",
        "Não há nome livre para duplicar." => "No free name for duplicate.",
        "Não é possível enviar a lixeira para ela mesma." => {
            "Cannot move the trash into itself."
        }
        "O caminho precisa ser UTF-8 para salvar o favorito" => "Favorites require UTF-8 paths",
        "O item ainda está na lixeira." => "The item is still in trash.",
        "O item foi alterado ou removido desde a operação. Nada foi sobrescrito." => {
            "The item has changed or was removed. Nothing was overwritten."
        }
        "O item já está nessa pasta." => "The item is already in this folder.",
        "O item não está na lixeira pessoal." => "Item is not in personal trash.",
        "O nome excede 255 bytes." => "Name exceeds 255 bytes.",
        "O padrão gera um nome inválido." => "The pattern generates an invalid name.",
        "O padrão mantém todos os nomes." => "The pattern leaves all names unchanged.",
        "Ocultar itens ocultos" => "Hide hidden items",
        "Operação ativa em outra janela." => "Operation running in another window.",
        "Operação da área de transferência inválida." => "Invalid clipboard operation.",
        "Operação em andamento…" => "Operation in progress…",
        "Operações" => "Operations",
        "Operações interrompidas" => "Interrupted operations",
        "Origem ausente" => "Missing source",
        "Origem inválida." => "Invalid source.",
        "Padrão com {nome}, {n:03} e {ext} · Ctrl+U limpa" => {
            "Pattern with {name}, {n:03} and {ext} · Ctrl+U clears"
        }
        "Para transferir entre discos, use Mover." => "Use Move to transfer between disks.",
        "Pasta" => "Folder",
        "Pasta protegida indisponível." => "Protected folder unavailable.",
        "Pasta vazia" => "Empty folder",
        "Pausada" => "Paused",
        "Pausar" => "Pause",
        "Preparando" => "Preparing",
        "Propriedades" => "Properties",
        "Prévia" => "Preview",
        "PDF indisponível · verifique o Poppler" => "PDF unavailable · check Poppler",
        "Mídia indisponível · verifique FFmpeg e FFprobe" => {
            "Media unavailable · check FFmpeg and FFprobe"
        }
        "Falha na reprodução · verifique FFmpeg e FFplay" => {
            "Playback failed · check FFmpeg and FFplay"
        }
        "Parar slides" => "Stop slideshow",
        "Apresentação" => "Slideshow",
        "Reproduzir" => "Play",
        "Prévia indisponível" => "Preview unavailable",
        "Prévia · Espaço" => "Preview · Space",
        "Quatro operações ativas. Aguarde uma concluir." => {
            "Four active operations. Wait for one to finish."
        }
        "Reabrir aba" => "Reopen closed tab",
        "Recalcular tamanho" => "Recalculate size",
        "Recopiar" => "Retry copy",
        "Recortar" => "Cut",
        "Recortar · Ctrl+X" => "Cut · Ctrl+X",
        "Recorte externo não confirmado. Use Copiar no aplicativo de origem." => {
            "External cut not confirmed. Use Copy in the source app."
        }
        "Recuperar" => "Recover",
        "Refazer" => "Redo",
        "Registro inválido." => "Invalid record.",
        "Remover etiqueta" => "Remove tag",
        "Removível" => "Removable",
        "Renomear" => "Rename",
        "Renomear em lote" => "Batch rename",
        "Renomear · F2" => "Rename · F2",
        "Renomeie a pasta e seus itens em lotes separados." => {
            "Rename the folder and its contents in separate batches."
        }
        "Repositório não encontrado." => "Repository not found.",
        "Restaurar" => "Restore",
        "Restaurar origem" => "Restore original",
        "Sair da busca recursiva" => "Exit recursive search",
        "Selecione pelo menos um item." => "Select at least one item.",
        "Selecione um arquivo" => "Select a file",
        "Selecione um item." => "Select an item.",
        "Sistema" => "System",
        "Somente arquivos locais são aceitos." => "Only local files are supported.",
        "Subir" => "Up",
        "Subir · Alt+↑" => "Up · Alt+↑",
        "Substituir" => "Replace",
        "Substituir envia a versão anterior à lixeira." => {
            "Replace moves the previous version to the trash."
        }
        "Tamanho" => "Size",
        "Tema" => "Theme",
        "Terminal não encontrado. Configure a variável TERMINAL." => {
            "Terminal not found. Set the TERMINAL variable."
        }
        "Tipo" => "Type",
        "Transferências" => "Transfers",
        "URI inválida." => "Invalid URI.",
        "Verificando integridade" => "Verifying integrity",
        "Voltar" => "Back",
        "Voltar · Alt+←" => "Back · Alt+←",
        "Volume de dados muito grande." => "Data volume too large.",
        "Vídeos" => "Videos",
        "copiar" => "copy",
        "mover" => "move",
        "Área de trabalho" => "Desktop",
        "✓ Aplicar a todos" => "✓ Apply to all",
        _ => key,
    }
}

#[cfg(test)]
mod tests {
    use super::{detect, Language::*};
    #[test]
    fn menu_and_settings_labels() {
        for (pt, en) in [
            ("Recortar", "Cut"),
            ("Copiar", "Copy"),
            ("Renomear", "Rename"),
            ("Excluir", "Delete"),
            ("Idioma", "Language"),
            ("Sistema", "System"),
            ("Configurações", "Settings"),
        ] {
            assert_eq!(super::english_label(pt), en);
        }
    }
    #[test]
    fn messages_follow_locale_precedence() {
        let lang = |all: &str, messages: &str, base: &str| {
            detect(|k| {
                Some(
                    match k {
                        "LC_ALL" => all,
                        "LC_MESSAGES" => messages,
                        _ => base,
                    }
                    .to_owned(),
                )
            })
        };
        assert_eq!(lang("en_GB", "pt_BR", "pt"), English);
        assert_eq!(lang("", "pt-PT", "en_US"), Portuguese);
        assert_eq!(lang("", "", "pt_BR.UTF-8"), Portuguese);
        assert_eq!(lang("", "", "C.UTF-8"), English);
        assert_eq!(lang("", "", "de_DE"), English);
    }
}
