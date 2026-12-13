import type { Messages } from "./en";

export const es: Messages = {
  "app.title": "Cuentas",
  "app.settings": "Ajustes",
  "app.loading": "Cargando…",
  "app.trayHint": "Cerrar esta ventana mantiene la app en la bandeja del sistema.",

  "sort.label": "Orden",
  "sort.manual": "Manual",
  "sort.initiative": "Iniciativa",
  "sort.combat": "Combate",
  "sort.hint.manual": "Arrastra las cuentas para definir su orden.",
  "sort.hint.initiative": "Ordenadas por la iniciativa que indicaste, de mayor a menor.",
  "sort.hint.combat": "El orden se aprende solo a partir del orden de turnos en combate. Aún puedes arrastrar.",
  "sort.hint.combatUnavailable": "El aprendizaje en combate aún no está disponible en este sistema.",

  "permission.title": "Permite Domanage en Accesibilidad",
  "permission.body":
    "macOS necesita este permiso para que Domanage lea los nombres de los personajes y cambie entre las ventanas de Dofus. Activa Domanage en Ajustes del Sistema → Privacidad y seguridad → Accesibilidad.",
  "permission.open": "Abrir Ajustes del Sistema",

  "empty.title": "No se encontró ninguna ventana de Dofus.",
  "empty.body":
    "Abre los clientes del juego: aparecerán aquí automáticamente. Si no, revisa el nombre del proceso en los ajustes (actual: {names}).",

  "account.connecting": "Conectando…",
  "account.focus": "Cambiar a esta cuenta",
  "account.turnBadge": "turno",
  "account.initiative": "Iniciativa",
  "account.initiativeOf": "Iniciativa de {name}",

  "hotkeys.conflict":
    "No se pudo reservar {keys}: otro programa ya usa esa tecla. Ciérralo o elige otro atajo en los ajustes.",
  "hotkeys.paused": "Atajos en pausa: las teclas funcionan normalmente en otros programas.",
  "hotkeys.activeExclusive": "Atajos activos y exclusivos de Domanage.",
  "hotkeys.activeFocused": "Atajos activos mientras una ventana de Dofus esté en primer plano.",
  "hotkeys.pause": "Pausar",
  "hotkeys.resume": "Reanudar",

  "overlay.show": "Mostrar barra flotante",
  "overlay.hide": "Ocultar barra flotante",
  "overlay.drag": "Arrastra para mover",
  "overlay.turnOf": "Turno de {name}",

  "settings.language": "Idioma",
  "settings.languageAuto": "Sistema",
  "settings.slotHotkeys": "Atajos de las cuentas",
  "settings.account": "Cuenta {n}",
  "settings.navigation": "Navegación",
  "settings.next": "Cuenta siguiente",
  "settings.prev": "Cuenta anterior",
  "settings.scope": "Cuándo funcionan los atajos",
  "settings.scopeAlways": "Siempre, exclusivos de Domanage",
  "settings.recommended": "(recomendado)",
  "settings.scopeAlwaysHint":
    "Mientras la app esté abierta, estas teclas no llegan a ningún otro programa. Usa «Pausar» para liberarlas temporalmente.",
  "settings.scopeFocused": "Solo cuando una ventana de Dofus esté en primer plano",
  "settings.turns": "Turnos",
  "settings.autoFocus": "Cambiar automáticamente a la cuenta cuando empiece su turno",
  "settings.turnHint":
    "Activa en Dofus la notificación de inicio de turno: la app detecta cuando la ventana parpadea.",
  "settings.turnUnavailable": "La detección de turnos aún no está disponible en este sistema.",
  "settings.overlay": "Barra flotante",
  "settings.overlayShow": "Mostrar la barra siempre visible mientras haya cuentas abiertas",
  "settings.overlayVertical": "Barra vertical",
  "settings.overlayOpacity": "Opacidad: {value} %",
  "settings.overlayReset": "Devolver la barra a la parte superior de la pantalla",
  "settings.system": "Sistema",
  "settings.launchAtLogin": "Iniciar con el sistema (se abre minimizada en la bandeja)",
  "settings.advanced": "Avanzado",
  "settings.processNames": "Nombres del proceso del juego (separados por comas)",
  "settings.portable": "Modo portátil.",
  "settings.configPath": "Ajustes guardados en",
  "settings.cancel": "Cancelar",
  "settings.save": "Guardar",

  "hotkey.press": "pulsa una tecla…",
  "hotkey.help": "Haz clic y pulsa la tecla. Retroceso borra, Esc cancela.",
  "hotkey.label": "Atajo: {name}",

  "error.invalidHotkey": "Atajo no válido: {hotkey}",
  "error.duplicateHotkey": "Atajo repetido: {first} y {second}",
  "error.noProcessNames": "Indica al menos un nombre de proceso.",
  "error.autostart": "No se pudo cambiar el inicio con el sistema: {detail}",
  "error.unknown": "Algo salió mal: {detail}",
};
