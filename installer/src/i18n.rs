//! The app's language: English, or Portuguese (Brazil). Text is looked up by its English wording, so
//! a string without a translation simply stays English. `language = auto | en | pt` in the app's
//! settings; auto follows the system.
//!
//! The Portuguese started from hugocosta7400-ops' translation (FiveNine/truekeys#234).

use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

static PT: AtomicBool = AtomicBool::new(false);

/// Sets the language from the setting's value.
pub fn set(language: &str) {
    PT.store(is_pt(language, system_is_pt), Relaxed);
}

fn is_pt(language: &str, system: impl Fn() -> bool) -> bool {
    match language {
        "pt" => true,
        "en" => false,
        _ => system(),
    }
}

#[cfg(windows)]
fn system_is_pt() -> bool {
    #[link(name = "kernel32")]
    extern "system" {
        fn GetUserDefaultUILanguage() -> u16;
    }
    const LANG_PORTUGUESE: u16 = 0x16;
    // SAFETY: no arguments; returns a language id, whose low 10 bits are the language.
    unsafe { GetUserDefaultUILanguage() & 0x3FF == LANG_PORTUGUESE }
}

#[cfg(not(windows))]
fn system_is_pt() -> bool {
    // The first one set counts, as in the C library.
    ["LC_ALL", "LC_MESSAGES", "LANG"].iter().filter_map(|v| std::env::var(v).ok()).find(|v| !v.is_empty()).is_some_and(|v| v.starts_with("pt"))
}

/// `text` in the app's language.
pub fn tr(text: &str) -> &str {
    if PT.load(Relaxed) { portuguese(text).unwrap_or(text) } else { text }
}

fn portuguese(text: &str) -> Option<&'static str> {
    TABLE.iter().find(|(en, _)| *en == text).map(|&(_, pt)| pt)
}

#[rustfmt::skip]
const TABLE: &[(&str, &str)] = &[
    ("Install", "Instalar"),
    ("Bindings", "Controles"),
    ("Settings", "Configurações"),
    ("Install truekeys", "Instalar o truekeys"),
    ("Native keyboard and mouse controls. Pick the game folder (the one with the game's .exe), then install. Start the game the way you always do.", "Controles nativos de teclado e mouse. Escolha a pasta do jogo (a que tem o .exe do jogo) e instale. Depois, abra o jogo como sempre."),
    ("Game folder", "Pasta do jogo"),
    ("The folder with the game's .exe", "A pasta com o .exe do jogo"),
    ("Browse…", "Procurar…"),
    ("The game folder", "A pasta do jogo"),
    ("Working…", "Processando…"),
    ("No supported game exe in this folder. Pick the folder that has the game's .exe.", "Nenhum .exe compatível nesta pasta. Escolha a pasta que tem o .exe do jogo."),
    ("An older truekeys (a patched copy of the game) is here; it isn't needed any more. Uninstall removes it.", "Há um truekeys antigo aqui (uma cópia modificada do jogo); ele não é mais necessário. Desinstalar o remove."),
    ("Reinstall", "Reinstalar"),
    ("Update", "Atualizar"),
    ("Uninstall", "Desinstalar"),
    ("Your host", "Como você roda o jogo"),
    ("Only if it applies to you: other hosts need nothing.", "Só se for o seu caso: os outros não precisam de nada."),
    ("I use PengVIn (native Linux)", "Uso o PengVIn (Linux nativo)"),
    ("Adds a second file and switches PengVIn's own keyboard and mouse mode off in its config.toml.", "Adiciona um segundo arquivo e desliga o modo de teclado e mouse do próprio PengVIn no config.toml dele."),
    ("I use VODKA", "Uso o VODKA"),
    ("Switches VODKA's own keyboard and mouse mode off, so truekeys' keys are the only ones.", "Desliga o modo de teclado e mouse do próprio VODKA, para valerem só as teclas do truekeys."),
    ("What it did", "O que foi feito"),
    ("Presets, hotkeys, the game and backups. Your key bindings are on the Bindings tab.", "Predefinições, atalhos, jogo e backups. Suas teclas ficam na aba Controles."),
    ("Your presets", "Suas predefinições"),
    ("Your own sets of bindings. Switch with the Preset menu on the Bindings tab, or a hotkey while you play.", "Seus próprios conjuntos de teclas. Troque pelo menu Predefinição na aba Controles ou por um atalho durante o jogo."),
    ("Import…", "Importar…"),
    ("Add shared presets (.ini files), brought up to this version's defaults", "Adiciona predefinições compartilhadas (arquivos .ini), atualizadas para os padrões desta versão"),
    ("Save current bindings as a preset", "Salvar as teclas atuais como predefinição"),
    ("No presets of your own yet. Set up your keys on the Bindings tab, then save them as a preset.", "Você ainda não tem predefinições. Configure suas teclas na aba Controles e salve como predefinição."),
    ("Next preset", "Próxima predefinição"),
    ("Switches to the preset after the one in use.", "Troca para a predefinição seguinte à que está em uso."),
    ("Undo the last change", "Desfazer a última alteração"),
    ("Puts back the file as it was before the last save.", "Volta o arquivo ao que era antes do último salvamento."),
    ("Change the colour", "Mudar a cor"),
    ("In use", "Em uso"),
    ("Rename", "Renomear"),
    ("Move up", "Mover para cima"),
    ("Move down", "Mover para baixo"),
    ("Export to share…", "Exportar para compartilhar…"),
    ("Delete", "Excluir"),
    ("Delete for good", "Excluir de vez"),
    ("Keep", "Manter"),
    ("Use", "Usar"),
    ("Put this preset in the game", "Aplica esta predefinição no jogo"),
    ("This computer", "Este computador"),
    ("App menu and taskbar icon", "Menu de aplicativos e ícone na barra de tarefas"),
    ("Add", "Adicionar"),
    ("Remove", "Remover"),
    ("Game", "Jogo"),
    ("Not chosen yet: see the Install tab.", "Ainda não escolhida: veja a aba Instalar."),
    ("Undo a save the game rejects", "Desfazer um salvamento que o jogo recusar"),
    ("If truekeys finds problem lines in a new file, put the old one back.", "Volta o arquivo antigo se o novo tiver erros."),
    ("Language", "Idioma"),
    ("Game actions stay in English.", "Ações do jogo ficam em inglês."),
    ("Same as the system", "Igual ao sistema"),
    ("Backups", "Backups"),
    ("Taken before every save.", "Feitos antes de cada salvamento."),
    ("Open folder", "Abrir pasta"),
    ("Hide", "Ocultar"),
    ("Show", "Mostrar"),
    ("Restore…", "Restaurar…"),
    ("Restore", "Restaurar"),
    ("Press keys…", "Pressione as teclas…"),
    ("Set hotkey", "Definir atalho"),
    ("Click, then press the keys (Esc: cancel, Backspace: none)", "Clique e pressione as teclas (Esc: cancelar, Backspace: nenhum)"),
    ("Game running", "Jogo aberto"),
    ("Saved changes go live in the game within a second.", "O que você salva passa a valer no jogo em menos de um segundo."),
    ("Game closed", "Jogo fechado"),
    ("No game folder", "Sem pasta do jogo"),
    ("Save your changes?", "Salvar suas alterações?"),
    ("Your bindings have changes that aren't in truekeys.ini yet.", "Há alterações nas teclas que ainda não estão no truekeys.ini."),
    ("Save and close", "Salvar e fechar"),
    ("Close without saving", "Fechar sem salvar"),
    ("Keep editing", "Continuar editando"),
    ("Wait a moment: the last save isn't finished.", "Espere um pouco: o último salvamento não terminou."),
    ("Choose the game folder first (Install tab).", "Escolha primeiro a pasta do jogo (aba Instalar)."),
    ("The game started.", "O jogo abriu."),
    ("The game closed.", "O jogo fechou."),
    ("None yet", "Nenhuma ainda"),
    ("YOUR PRESETS", "SUAS PREDEFINIÇÕES"),
    ("Upstream default", "Padrão do truekeys"),
    ("The bindings truekeys ships with.", "Os controles que vêm com o truekeys."),
    ("GTA V / FPS style", "Estilo GTA V / FPS"),
    ("L Alt switches character, Mouse 4 is the pressure meter, middle mouse pings, motorbike lean on L Shift / L Ctrl, and aircraft fly on W S (pitch), A D (roll), Q E (yaw), L Shift / L Ctrl (throttle), J (vertical flight mode) and K (radio menu).", "Alt esquerdo troca de personagem, Mouse 4 é o medidor de pressão, o botão do meio marca, a moto inclina no Shift / Ctrl esquerdos e as aeronaves voam em W S (nariz), A D (inclinação), Q E (leme), Shift / Ctrl esquerdos (aceleração), J (modo de voo vertical) e K (menu do rádio)."),
    ("Built from the file's own documentation and checked for what it writes, but not tried in the game yet: try it and adjust.", "Feito a partir da documentação do próprio arquivo e conferido no que escreve, mas ainda não testado no jogo: experimente e ajuste."),
    ("As a fly", "Como mosca"),
    ("In the mission that turns you into a fly: the mouse turns it, these keys are its speed and height.", "Na missão que transforma você em mosca: o mouse vira, e estas teclas são a velocidade e a altura."),
    ("Double press time (ms)", "Tempo do duplo toque (ms)"),
    ("The second press has to come within this long of the first.", "O segundo toque tem que vir até esse tempo depois do primeiro."),
    ("Close to WASD (RDR2 / GTA 5)", "Perto do WASD (RDR2 / GTA 5)"),
    ("No arrows or numpad in play. L Alt held switches character, tapped uses the quick item. Middle mouse is the phone. V: camera, held weapon special / scope. X: holster, held drops the weapon. B: ping, held the second option. L Ctrl twice (held the second time) rests. In vehicles H held is the roof, 1 / 3 the indicators, L Shift / L Ctrl lean, Caps Lock sprints on a bicycle. Aircraft fly on the mouse; hold L Ctrl to look around. Mouse 4 is the pressure meter. Everything else is as truekeys ships it.", "Sem setas nem numpad durante o jogo. Segurar Alt esquerdo troca de personagem, tocar usa o item rápido. O botão do meio é o celular. V: câmera; segurar, especial da arma / mira. X: guardar a arma; segurar, largar. B: marcar; segurar, a segunda opção. Ctrl esquerdo duas vezes (segurando na segunda) descansa. Nos veículos, segurar H é a capota, 1 / 3 as setas, Shift / Ctrl esquerdos inclinam e Caps Lock corre na bicicleta. Aeronaves voam no mouse; segure Ctrl esquerdo para olhar em volta. Mouse 4 é o medidor de pressão. O resto fica como vem no truekeys."),
    ("Not tried in the game yet. It uses the spare keys F25 to F32, which are new: if one of these keys does nothing, go back to the default and report it.", "Ainda não testado no jogo. Usa as teclas reservas F25 a F32, que são novas: se uma dessas teclas não fizer nada, volte ao padrão e avise."),
    ("Keyboard without a numpad", "Teclado sem numpad"),
    ("Everything on the numpad goes to I J K L: helicopters pitch on I / K and roll on J / L, planes pitch on I / K with the rudder on J / L, and vehicles lean on I / K. The aircraft target keys go to 7 / 8. Everything else is as truekeys ships it.", "Tudo que fica no numpad vai para I J K L: helicópteros inclinam o nariz em I / K e os lados em J / L, aviões usam I / K no nariz e J / L no leme, e os veículos inclinam em I / K. As teclas de alvo das aeronaves vão para 7 / 8. O resto fica como vem no truekeys."),
    ("Hold Shift to sprint", "Segurar Shift para correr"),
    ("Holding the sprint key taps it over and over, so you run at full speed while it is held and stop when you let go. Everything else is as truekeys ships it.", "Segurar a tecla de correr a aperta várias vezes seguidas: você corre na velocidade máxima enquanto segura e para quando solta. O resto fica como vem no truekeys."),
    ("The timing is the one VODKA uses for its own sprint; not tried in the game with truekeys yet.", "O ritmo é o mesmo que o VODKA usa na corrida dele; ainda não testado no jogo com o truekeys."),
    ("BUILT IN", "DO PROGRAMA"),
    ("Save as a new preset…", "Salvar como nova predefinição…"),
    ("Import a preset…", "Importar uma predefinição…"),
    ("Add a preset someone shared (a .ini file). You can also drop the file on this window.", "Adiciona uma predefinição que alguém compartilhou (um arquivo .ini). Você também pode soltar o arquivo nesta janela."),
    ("Save the bindings shown here as a file to share. Anyone can import it, on any truekeys version.", "Salva as teclas mostradas aqui em um arquivo para compartilhar. Qualquer um pode importar, em qualquer versão do truekeys."),
    ("Import a preset", "Importar uma predefinição"),
    ("Name", "Nome"),
    ("Add and use", "Adicionar e usar"),
    ("Add it to your presets and put it in the game", "Adiciona às suas predefinições e aplica no jogo"),
    ("Add to my presets", "Adicionar às minhas predefinições"),
    ("Cancel", "Cancelar"),
    ("Save as a new preset", "Salvar como nova predefinição"),
    ("Your current bindings become a preset of your own. It's put in the game too.", "Suas teclas atuais viram uma predefinição sua, que também é aplicada no jogo."),
    ("Driving, Southpaw, My keys…", "Direção, Canhoto, Minhas teclas…"),
    ("Save preset", "Salvar predefinição"),
    ("Switch preset?", "Trocar de predefinição?"),
    ("Your bindings have unsaved changes. Switching puts the other preset in the game and drops them.", "Há alterações não salvas nas teclas. Trocar aplica a outra predefinição no jogo e as descarta."),
    ("Switch and drop changes", "Trocar e descartar"),
    ("Saving…", "Salvando…"),
    ("Save", "Salvar"),
    ("Write truekeys.ini (Ctrl+S). A backup is taken first.", "Grava o truekeys.ini (Ctrl+S). Antes é feito um backup."),
    ("Redo", "Refazer"),
    ("Undo", "Desfazer"),
    ("Unsaved changes", "Alterações não salvas"),
    ("Preset", "Predefinição"),
    ("No bindings to edit yet", "Ainda não há teclas para editar"),
    ("Go to Install", "Ir para Instalar"),
    ("Show the issues", "Mostrar os problemas"),
    ("Search actions or keys", "Buscar ações ou teclas"),
    ("Keep mine", "Manter as minhas"),
    ("Load the file", "Carregar o arquivo"),
    ("Changed from the default", "Diferente do padrão"),
    ("Faded label: comes from a parent section", "Texto apagado: vem de uma seção superior"),
    ("Show the numpad", "Mostrar o teclado numérico"),
    ("Click a key on the board to see and change what it does. Drag a key onto another to swap them.", "Clique em uma tecla para ver e mudar o que ela faz. Arraste uma tecla sobre outra para trocar as duas."),
    ("Changed", "Alterada"),
    ("Reset to default", "Voltar ao padrão"),
    ("Unbind key", "Limpar tecla"),
    ("Move to another key…", "Mover para outra tecla…"),
    ("Add action…", "Adicionar ação…"),
    ("Give this key another action here", "Dá mais uma ação a esta tecla aqui"),
    ("This key does nothing here. Add an action to give it one.", "Esta tecla não faz nada aqui. Adicione uma ação."),
    ("Move…", "Mover…"),
    ("Then press the key or mouse button it should go to", "Depois pressione a tecla ou o botão do mouse de destino"),
    ("No issues: every key and action is one truekeys understands, nothing clashes, and everything the game needs has a key.", "Nenhum problema: o truekeys entende todas as teclas e ações, nada entra em conflito e tudo que o jogo precisa tem tecla."),
    ("Everything changed from the default", "Tudo que mudou do padrão"),
    ("Your file is the default.", "Seu arquivo é o padrão."),
    ("Nothing unsaved.", "Nada por salvar."),
    ("Press a key or mouse button", "Pressione uma tecla ou botão do mouse"),
    ("Esc cancels", "Esc cancela"),
    ("Search: jump, reload, horn, map zoom…", "Buscar (em inglês): jump, reload, horn, map zoom…"),
    ("Add it as", "Adicionar como"),
    ("This state, live", "Neste estado, na hora"),
    ("Native key", "Tecla nativa"),
    ("Show unnamed and unusable actions", "Mostrar ações sem nome e inutilizáveis"),
    ("No action matches.", "Nenhuma ação encontrada."),
    ("No control in this game: a key bound to it does nothing.", "Sem controle neste jogo: uma tecla ligada a ela não faz nada."),
    ("Mouse and timing", "Mouse e tempos"),
    ("From truekeys.ini; Save on the Bindings tab writes them.", "Vêm do truekeys.ini; o Salvar da aba Controles grava."),
    ("Mouse sensitivity", "Sensibilidade do mouse"),
    ("1 is the default; higher turns faster (0.05 to 10).", "1 é o padrão; mais alto gira mais rápido (0.05 a 10)."),
    ("Tap time (ms)", "Tempo de toque (ms)"),
    ("How long a tap action is held.", "Quanto tempo dura uma ação de toque."),
    ("Hold time (ms)", "Tempo de segurar (ms)"),
    ("Held longer than this counts as a hold.", "Acima disso, conta como segurar."),
    ("Write a log while playing", "Gravar um log durante o jogo"),
    ("For reporting a problem. Off saves frame time and disk space.", "Para relatar um problema. Desligado, poupa desempenho e disco."),
    ("Files", "Arquivos"),
    ("Your bindings as a truekeys.ini file.", "Suas teclas como um arquivo truekeys.ini."),
    ("A truekeys.ini file", "Um arquivo truekeys.ini"),
    ("Open one, or save yours elsewhere.", "Abra um, ou salve o seu em outro lugar."),
    ("Export…", "Exportar…"),
    ("Open…", "Abrir…"),
    ("Movement", "Movimento"),
    ("Actions", "Ações"),
    ("Combat", "Combate"),
    ("Vehicle", "Veículos"),
    ("Camera and HUD", "Câmera e HUD"),
    ("Menus and UI", "Menus e interface"),
    ("Other", "Outros"),
    ("On foot", "A pé"),
    ("Vehicles", "Veículos"),
    ("Menus", "Menus"),
    ("Aiming", "Mirando"),
    ("No gun in hand", "Sem arma de fogo"),
    ("Weapon wheel", "Roda de armas"),
    ("Parachute", "Paraquedas"),
    ("Lockpicking", "Arrombamento"),
    ("Pool: aiming the cue", "Sinuca: mirar o taco"),
    ("Pool: placing the ball", "Sinuca: posicionar a bola"),
    ("Car", "Carro"),
    ("Motorbike", "Moto"),
    ("Bicycle", "Bicicleta"),
    ("Boat", "Barco"),
    ("Helicopter", "Helicóptero"),
    ("Plane", "Avião"),
    ("Passenger", "Passageiro"),
    ("Radio menu", "Menu do rádio"),
    ("Radio rail", "Barra do rádio"),
    ("Radio episodes", "Episódios do rádio"),
    ("Talking", "Conversando"),
    ("Map", "Mapa"),
    ("The base layer for aiming and parachuting too.", "Base também para mirar e usar o paraquedas."),
    ("While the aim key (right mouse) is held on foot. Keys not set here act as on foot.", "Com a tecla de mira (botão direito) segurada a pé. Teclas não definidas aqui agem como a pé."),
    ("On foot while no firearm is in hand (unarmed, a melee weapon, a throwable): left click punches or swings. With a gun out it only shoots. Keys not set here act as on foot.", "A pé sem arma de fogo na mão (desarmado, arma branca ou de arremesso): o botão esquerdo golpeia. Com uma arma de fogo, ele só atira."),
    ("While the weapon wheel key is held.", "Com a tecla da roda de armas segurada."),
    ("Movement comes from the on-foot section; the parachute actions are native keys.", "O movimento vem da seção a pé; as ações do paraquedas são teclas nativas."),
    ("Minigames: W A S D is the left stick and the mouse the right one.", "Minijogos: W A S D é o analógico esquerdo e o mouse, o direito."),
    ("At the pool table while adjusting the cue: the mouse moves the point it hits.", "Na mesa de sinuca, ajustando o taco: o mouse move o ponto que ele acerta."),
    ("At the pool table while placing the cue ball: W A S D move it.", "Na mesa de sinuca, posicionando a bola branca: W A S D a movem."),
    ("While the vehicle / radio menu is open; keys not set here keep driving.", "Com o menu do veículo / rádio aberto; teclas não definidas aqui continuam dirigindo."),
    ("In the radio menu with right mouse held: the wheel moves the left rail.", "No menu do rádio com o botão direito segurado: a roda move a barra da esquerda."),
    ("The radio's On Demand episode list.", "A lista de episódios On Demand do rádio."),
    ("While Y is held in a vehicle next to someone: greet or taunt them.", "Com Y segurado num veículo ao lado de alguém: cumprimentar ou provocar."),
    ("Pause menu, cutscenes, shops. These keep the usual PC extras (Esc, Backspace, right click = back).", "Menu de pausa, cenas, lojas. Mantêm os extras comuns do PC (Esc, Backspace, botão direito = voltar)."),
    ("While the world map is open; keys not set here fall through to the menus.", "Com o mapa aberto; teclas não definidas aqui seguem as dos menus."),
    ("No issues", "Nenhum problema"),
    ("No preset", "Sem predefinição"),
    ("Key", "Tecla"),
    ("Issues", "Problemas"),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_setting_or_the_system_decides() {
        assert!(is_pt("pt", || false) && !is_pt("en", || true));
        assert!(is_pt("auto", || true) && !is_pt("auto", || false) && !is_pt("", || false));
    }

    #[test]
    fn the_table_is_sound() {
        for (i, (en, pt)) in TABLE.iter().enumerate() {
            assert!(!pt.trim().is_empty() && en.trim() == *en, "{en}");
            assert!(TABLE[..i].iter().all(|(e, _)| e != en), "twice: {en}");
        }
        assert_eq!(portuguese("Install"), Some("Instalar"));
        assert_eq!(portuguese("not in the table"), None);
    }

    /// Every text the UI looks up has a translation (a reworded one would silently stay English).
    #[test]
    fn every_text_is_translated() {
        let ui = [include_str!("ui/bindings.rs"), include_str!("ui/install.rs"), include_str!("ui/mod.rs"), include_str!("ui/settings.rs")];
        let mut missing = Vec::new();
        for src in ui {
            for start in ["tr(\"", "theme::muted(\"", "theme::primary(\"", "theme::danger(\"", "theme::title(ui, \"", "theme::row(ui, \"", "theme::pill(ui, \""] {
                for (at, _) in src.match_indices(start) {
                    let text = src[at + start.len()..].split('"').next().unwrap();
                    if portuguese(text).is_none() {
                        missing.push(text);
                    }
                }
            }
        }
        for s in crate::editor::model::STATES.iter() {
            missing.extend([Some(s.label), Some(s.group), s.note].into_iter().flatten().filter(|t| portuguese(t).is_none()));
        }
        for p in crate::editor::presets::PRESETS {
            missing.extend([Some(p.label), Some(p.description), p.caution].into_iter().flatten().filter(|t| portuguese(t).is_none()));
        }
        assert!(missing.is_empty(), "{missing:#?}");
    }
}
