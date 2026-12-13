import type { Messages } from "./en";

export const fr: Messages = {
  "app.title": "Comptes",
  "app.settings": "Paramètres",
  "app.loading": "Chargement…",
  "app.trayHint": "Fermer cette fenêtre garde l'application dans la zone de notification.",

  "sort.label": "Ordre",
  "sort.manual": "Manuel",
  "sort.initiative": "Initiative",
  "sort.combat": "Combat",
  "sort.hint.manual": "Faites glisser les comptes pour définir leur ordre.",
  "sort.hint.initiative": "Trié selon l'initiative saisie, de la plus haute à la plus basse.",
  "sort.hint.combat":
    "L'ordre est appris automatiquement à partir de l'ordre des tours en combat. Vous pouvez toujours faire glisser.",
  "sort.hint.combatUnavailable": "L'apprentissage en combat n'est pas encore disponible sur ce système.",

  "permission.title": "Autorisez Domanage dans Accessibilité",
  "permission.body":
    "macOS a besoin de cette autorisation pour que Domanage lise le nom des personnages et passe d'une fenêtre Dofus à l'autre. Activez Domanage dans Réglages Système → Confidentialité et sécurité → Accessibilité.",
  "permission.open": "Ouvrir les Réglages Système",

  "empty.title": "Aucune fenêtre Dofus trouvée.",
  "empty.body":
    "Ouvrez les clients du jeu : ils apparaissent ici automatiquement. Sinon, vérifiez le nom du processus dans les paramètres (actuel : {names}).",

  "account.connecting": "Connexion…",
  "account.focus": "Passer sur ce compte",
  "account.turnBadge": "tour",
  "account.initiative": "Initiative",
  "account.initiativeOf": "Initiative de {name}",

  "hotkeys.conflict":
    "Impossible de réserver {keys} : un autre programme utilise déjà cette touche. Fermez-le ou choisissez un autre raccourci dans les paramètres.",
  "hotkeys.paused": "Raccourcis en pause : les touches fonctionnent normalement dans les autres programmes.",
  "hotkeys.activeExclusive": "Raccourcis actifs et réservés à Domanage.",
  "hotkeys.activeFocused": "Raccourcis actifs quand une fenêtre Dofus est au premier plan.",
  "hotkeys.pause": "Pause",
  "hotkeys.resume": "Reprendre",

  "overlay.show": "Afficher la barre flottante",
  "overlay.hide": "Masquer la barre flottante",
  "overlay.drag": "Faites glisser pour déplacer",
  "overlay.turnOf": "Tour de {name}",

  "settings.language": "Langue",
  "settings.languageAuto": "Système",
  "settings.slotHotkeys": "Raccourcis des comptes",
  "settings.account": "Compte {n}",
  "settings.navigation": "Navigation",
  "settings.next": "Compte suivant",
  "settings.prev": "Compte précédent",
  "settings.scope": "Quand les raccourcis fonctionnent",
  "settings.scopeAlways": "Toujours, réservés à Domanage",
  "settings.recommended": "(recommandé)",
  "settings.scopeAlwaysHint":
    "Tant que l'application est ouverte, ces touches n'atteignent aucun autre programme. Utilisez « Pause » pour les libérer temporairement.",
  "settings.scopeFocused": "Seulement quand une fenêtre Dofus est au premier plan",
  "settings.turns": "Tours",
  "settings.autoFocus": "Passer automatiquement sur le compte dont c'est le tour",
  "settings.turnHint":
    "Activez dans Dofus la notification de début de tour : l'application détecte le clignotement de la fenêtre.",
  "settings.turnUnavailable": "La détection des tours n'est pas encore disponible sur ce système.",
  "settings.overlay": "Barre flottante",
  "settings.overlayShow": "Afficher la barre toujours au premier plan quand des comptes sont ouverts",
  "settings.overlayVertical": "Barre verticale",
  "settings.overlayOpacity": "Opacité : {value} %",
  "settings.overlayReset": "Replacer la barre en haut de l'écran",
  "settings.system": "Système",
  "settings.launchAtLogin": "Lancer au démarrage (réduit dans la zone de notification)",
  "settings.advanced": "Avancé",
  "settings.processNames": "Noms du processus du jeu (séparés par des virgules)",
  "settings.portable": "Mode portable.",
  "settings.configPath": "Paramètres enregistrés dans",
  "settings.cancel": "Annuler",
  "settings.save": "Enregistrer",

  "hotkey.press": "appuyez sur une touche…",
  "hotkey.help": "Cliquez puis appuyez sur la touche. Retour arrière efface, Échap annule.",
  "hotkey.label": "Raccourci : {name}",

  "error.invalidHotkey": "Raccourci invalide : {hotkey}",
  "error.duplicateHotkey": "Raccourci utilisé deux fois : {first} et {second}",
  "error.noProcessNames": "Indiquez au moins un nom de processus.",
  "error.autostart": "Impossible de modifier le lancement au démarrage : {detail}",
  "error.unknown": "Une erreur est survenue : {detail}",

  "update.available": "La version {version} est disponible.",
  "update.install": "Mettre à jour et redémarrer",
  "update.installing": "Mise à jour…",
  "update.download": "Télécharger",
  "settings.updates": "Mises à jour",
  "settings.checkUpdates": "Rechercher les mises à jour automatiquement",
  "settings.checkNow": "Vérifier maintenant",
  "settings.checking": "Vérification…",
  "settings.upToDate": "Vous avez la dernière version ({version}).",
  "settings.version": "Version {version}",
  "settings.openLogs": "Ouvrir le dossier des journaux",
  "error.update": "Impossible de mettre à jour : {detail}",
};
