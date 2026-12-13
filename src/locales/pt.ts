import type { Messages } from "./en";

export const pt: Messages = {
  "app.title": "Contas",
  "app.settings": "Configurações",
  "app.loading": "Carregando…",
  "app.trayHint": "Fechar esta janela mantém o app na bandeja.",

  "sort.label": "Ordenação",
  "sort.manual": "Manual",
  "sort.initiative": "Iniciativa",
  "sort.combat": "Combate",
  "sort.hint.manual": "Arraste as contas para definir a ordem.",
  "sort.hint.initiative": "Ordenado pela iniciativa informada, da maior para a menor.",
  "sort.hint.combat":
    "A ordem é aprendida sozinha pela sequência de turnos no combate. Você ainda pode arrastar.",
  "sort.hint.combatUnavailable": "O aprendizado pelo combate ainda não está disponível neste sistema.",

  "permission.title": "Permita o Domanage em Acessibilidade",
  "permission.body":
    "O macOS precisa dessa permissão para o Domanage ler os nomes dos personagens e alternar entre as janelas do Dofus. Ative o Domanage em Ajustes do Sistema → Privacidade e Segurança → Acessibilidade.",
  "permission.open": "Abrir Ajustes do Sistema",

  "empty.title": "Nenhuma janela do Dofus encontrada.",
  "empty.body":
    "Abra os clientes do jogo: eles aparecem aqui sozinhos. Se não aparecerem, confira o nome do processo nas configurações (atual: {names}).",

  "account.connecting": "Conectando…",
  "account.focus": "Trocar para esta conta",
  "account.turnBadge": "vez",
  "account.initiative": "Iniciativa",
  "account.initiativeOf": "Iniciativa de {name}",

  "hotkeys.conflict":
    "Não foi possível reservar {keys}: outro programa já usa essa tecla. Feche esse programa ou escolha outro atalho nas configurações.",
  "hotkeys.paused": "Atalhos pausados: as teclas funcionam normalmente nos outros programas.",
  "hotkeys.activeExclusive": "Atalhos ativos e exclusivos do Domanage.",
  "hotkeys.activeFocused": "Atalhos ativos enquanto uma janela do Dofus estiver em foco.",
  "hotkeys.pause": "Pausar",
  "hotkeys.resume": "Retomar",

  "overlay.show": "Mostrar barra flutuante",
  "overlay.hide": "Ocultar barra flutuante",
  "overlay.drag": "Arraste para mover",
  "overlay.turnOf": "Vez de {name}",

  "settings.language": "Idioma",
  "settings.languageAuto": "Sistema",
  "settings.slotHotkeys": "Atalhos das contas",
  "settings.account": "Conta {n}",
  "settings.navigation": "Navegação",
  "settings.next": "Próxima conta",
  "settings.prev": "Conta anterior",
  "settings.scope": "Quando os atalhos funcionam",
  "settings.scopeAlways": "Sempre, exclusivos do Domanage",
  "settings.recommended": "(recomendado)",
  "settings.scopeAlwaysHint":
    "Enquanto o app estiver aberto, essas teclas não chegam a nenhum outro programa. Use “Pausar” para liberá-las temporariamente.",
  "settings.scopeFocused": "Só com uma janela do Dofus em foco",
  "settings.turns": "Turnos",
  "settings.autoFocus": "Trocar automaticamente para a conta quando chegar a vez dela",
  "settings.turnHint":
    "Ative no Dofus a notificação de início de turno: o app detecta quando a janela pisca.",
  "settings.turnUnavailable": "A detecção de turno ainda não está disponível neste sistema.",
  "settings.overlay": "Barra flutuante",
  "settings.overlayShow": "Mostrar a barra sempre no topo enquanto houver contas abertas",
  "settings.overlayVertical": "Barra na vertical",
  "settings.overlayOpacity": "Opacidade: {value}%",
  "settings.overlayReset": "Voltar a barra para o topo da tela",
  "settings.system": "Sistema",
  "settings.launchAtLogin": "Iniciar junto com o sistema (abre minimizado na bandeja)",
  "settings.advanced": "Avançado",
  "settings.processNames": "Nomes do processo do jogo (separados por vírgula)",
  "settings.portable": "Modo portátil.",
  "settings.configPath": "Configuração salva em",
  "settings.cancel": "Cancelar",
  "settings.save": "Salvar",

  "hotkey.press": "pressione…",
  "hotkey.help": "Clique e pressione a tecla. Backspace limpa, Esc cancela.",
  "hotkey.label": "Atalho: {name}",

  "error.invalidHotkey": "Atalho inválido: {hotkey}",
  "error.duplicateHotkey": "Atalho repetido: {first} e {second}",
  "error.noProcessNames": "Informe ao menos um nome de processo.",
  "error.autostart": "Não foi possível alterar a inicialização com o sistema: {detail}",
  "error.unknown": "Algo deu errado: {detail}",

  "update.available": "A versão {version} está disponível.",
  "update.install": "Atualizar e reiniciar",
  "update.installing": "Atualizando…",
  "update.download": "Baixar",
  "settings.updates": "Atualizações",
  "settings.checkUpdates": "Procurar atualizações automaticamente",
  "settings.checkNow": "Verificar agora",
  "settings.checking": "Verificando…",
  "settings.upToDate": "Você está na versão mais recente ({version}).",
  "settings.version": "Versão {version}",
  "settings.openLogs": "Abrir pasta de logs",
  "error.update": "Não foi possível atualizar: {detail}",
};
