//! The words that blocks ask for as a whole.

use super::{Language, Texts};
use crate::focus::Marked;
use crate::input::{ColorWords, EditWords};
use crate::table::ChooserWords;
use crate::{carry, data, pairs, panels, properties, title};

const NAME: Texts = ["Name", "Name", "Nom", "Nombre"];
const VALUE: Texts = ["Value", "Wert", "Valeur", "Valor"];
const ON: Texts = ["On", "An", "Activé", "Activado"];
const OFF: Texts = ["Off", "Aus", "Désactivé", "Desactivado"];
const UP: Texts = ["Move up", "Nach oben", "Monter", "Subir"];
const DOWN: Texts = ["Move down", "Nach unten", "Descendre", "Bajar"];
const REMOVE: Texts = ["Remove", "Entfernen", "Retirer", "Quitar"];
const CLOSE: Texts = ["Close", "Schließen", "Fermer", "Cerrar"];

// One text in a line, whatever its length, so that the four languages can be compared.
#[rustfmt::skip]
impl Language {
    /// The menu of the text fields, for [`EditMenu`](crate::input::EditMenu). Each has a letter of its own.
    pub fn edit_words(self) -> EditWords {
        let say = |texts| self.own(texts);
        EditWords {
            name: say(["Edit", "Bearbeiten", "Édition", "Edición"]),
            undo: say(["&Undo", "&Rückgängig", "&Annuler", "&Deshacer"]),
            redo: say(["&Redo", "&Wiederholen", "&Rétablir", "&Rehacer"]),
            cut: say(["Cu&t", "&Ausschneiden", "&Couper", "Cor&tar"]),
            copy: say(["&Copy", "&Kopieren", "C&opier", "&Copiar"]),
            paste: say(["&Paste", "&Einfügen", "Co&ller", "&Pegar"]),
            delete: say(["&Delete", "&Löschen", "&Supprimer", "&Eliminar"]),
            select_all: say(["Select &all", "Alles &markieren", "&Tout sélectionner", "&Seleccionar todo"]),
        }
    }

    /// What the sign says that goes along with what somebody drags, for
    /// [`Window::drag_words`](crate::focus::Window::drag_words).
    pub fn drag_words(self) -> carry::Words {
        let say = |texts| self.own(texts);
        carry::Words {
            several: say(["{count} items", "{count} Einträge", "{count} éléments", "{count} elementos"]),
            moves: say(["Move here", "Hierher verschieben", "Déplacer ici", "Mover aquí"]),
            moves_to: say(["Move to {goal}", "Verschieben nach {goal}", "Déplacer vers {goal}", "Mover a {goal}"]),
            copies: say(["Copy here", "Hierher kopieren", "Copier ici", "Copiar aquí"]),
            copies_to: say(["Copy to {goal}", "Kopieren nach {goal}", "Copier vers {goal}", "Copiar a {goal}"]),
            links: say(["Link here", "Hier verknüpfen", "Lier ici", "Enlazar aquí"]),
            links_to: say(["Link in {goal}", "Verknüpfen in {goal}", "Lier dans {goal}", "Enlazar en {goal}"]),
            orders: say(["Put it here", "Hier einordnen", "Placer ici", "Colocar aquí"]),
            nowhere: say(["Not possible here", "Hier nicht möglich", "Impossible ici", "No es posible aquí"]),
        }
    }

    /// For the [`color_picker`](crate::input::color_picker) and all that has one in it.
    pub fn color_words(self) -> ColorWords {
        let say = |texts| self.own(texts);
        ColorWords {
            shade: say(["Saturation and brightness", "Sättigung und Helligkeit", "Saturation et luminosité", "Saturación y brillo"]),
            hue: say(["Hue", "Farbton", "Teinte", "Tono"]),
            hex: Marked::from(say(["Hex value", "Hex-Wert", "Valeur hexadécimale", "Valor hexadecimal"])),
            wrong: say(["Enter a colour such as #1db954.", "Eine Farbe wie #1db954 eingeben.", "Saisissez une couleur telle que #1db954.", "Escriba un color como #1db954."]),
        }
    }

    /// For the [title bar](crate::title) of a window.
    pub fn title_words(self) -> title::Words {
        let say = |texts| self.own(texts);
        title::Words {
            bar: say(["Window", "Fenster", "Fenêtre", "Ventana"]),
            minimize: say(["Minimize", "Minimieren", "Réduire", "Minimizar"]),
            maximize: say(["Maximize", "Maximieren", "Agrandir", "Maximizar"]),
            restore: say(["Restore", "Wiederherstellen", "Restaurer", "Restaurar"]),
            close: say(CLOSE),
        }
    }

    /// For the [panels] over a page.
    pub fn panel_words(self) -> panels::Words {
        let say = |texts| self.own(texts);
        panels::Words {
            grip: say(["The arrows move it, with Shift they change its size", "Die Pfeiltasten bewegen es, mit Umschalt ändern sie die Größe", "Les flèches le déplacent, avec Maj elles changent sa taille", "Las flechas lo mueven, con Mayús cambian su tamaño"]),
            fold: say(["Fold", "Einklappen", "Replier", "Contraer"]),
            unfold: say(["Unfold", "Ausklappen", "Déplier", "Expandir"]),
            close: say(CLOSE),
        }
    }

    /// For the [explorer of data](crate::data).
    pub fn data_words(self) -> data::Words {
        let say = |texts| self.own(texts);
        data::Words {
            label: say(["Data", "Daten", "Données", "Datos"]),
            root: say(["All", "Alles", "Tout", "Todo"]),
            name: say(NAME),
            value: say(VALUE),
            entries: say(["{} entries", "{} Einträge", "{} entrées", "{} entradas"]),
            entry: say(["1 entry", "1 Eintrag", "1 entrée", "1 entrada"]),
            typed: say(["New text", "Neuer Text", "Nouveau texte", "Nuevo texto"]),
            taken: say(["This name already exists.", "Diesen Namen gibt es schon.", "Ce nom existe déjà.", "Este nombre ya existe."]),
            unfit: say(["Enter a number, true, false or null.", "Eine Zahl, true, false oder null eingeben.", "Saisissez un nombre, true, false ou null.", "Escriba un número, true, false o null."]),
            sign: say([r"Write \\ for \.", r"Für \ bitte \\ schreiben.", r"Écrivez \\ pour \.", r"Escriba \\ para \."]),
        }
    }

    /// For a [list of properties](crate::properties). What is wrong with a number it says without its limits, which a
    /// program knows better.
    pub fn property_words(self) -> properties::Words {
        let say = |texts| self.own(texts);
        properties::Words {
            name: say(["Property", "Eigenschaft", "Propriété", "Propiedad"]),
            value: say(VALUE),
            reset: say(["Reset", "Zurücksetzen", "Réinitialiser", "Restablecer"]),
            changed: say(["changed", "geändert", "modifié", "cambiado"]),
            folded: say(["closed", "zugeklappt", "replié", "contraído"]),
            on: say(ON),
            off: say(OFF),
            secret: [say(["Show", "Anzeigen", "Afficher", "Mostrar"]), say(["hidden", "verborgen", "masqué", "oculto"]), say(["Hide", "Verbergen", "Masquer", "Ocultar"])],
            wrong: say(["Enter a number that is possible here.", "Eine Zahl eingeben, die hier möglich ist.", "Saisissez un nombre possible ici.", "Escriba un número que sea posible aquí."]),
            color: self.color_words(),
        }
    }

    /// For a table of [names and values](crate::pairs).
    pub fn pair_words(self) -> pairs::Words {
        let say = |texts| self.own(texts);
        pairs::Words {
            name: say(NAME),
            value: say(VALUE),
            on: say(ON),
            off: say(OFF),
            new: say(["New name", "Neuer Name", "Nouveau nom", "Nuevo nombre"]),
            tools: say(["Change pairs", "Paare ändern", "Modifier les paires", "Cambiar los pares"]),
            up: say(UP),
            down: say(DOWN),
            remove: say(REMOVE),
            more: say(["More", "Mehr", "Plus", "Más"]),
            secret: [say(["Show", "Anzeigen", "Afficher", "Mostrar"]), say(["hidden", "verborgen", "masqué", "oculto"]), say(["Hide", "Verbergen", "Masquer", "Ocultar"])],
        }
    }

    /// For [`choose_columns`](crate::table::choose_columns).
    pub fn chooser_words(self) -> ChooserWords {
        let say = |texts| self.own(texts);
        let label = say(["Columns", "Spalten", "Colonnes", "Columnas"]);
        ChooserWords::new(label, say(UP), say(DOWN)).usual(say(["Standard columns", "Standardspalten", "Colonnes par défaut", "Columnas predeterminadas"]))
    }

    /// For the bar to [find and replace](crate::find).
    #[cfg(any(feature = "code", feature = "rich"))]
    pub fn find_words(self) -> crate::find::Words {
        let say = |texts| self.own(texts);
        crate::find::Words {
            find: say(["Find", "Suchen", "Rechercher", "Buscar"]),
            with: say(["Replace with", "Ersetzen durch", "Remplacer par", "Reemplazar por"]),
            previous: say(["Previous", "Vorheriges", "Précédent", "Anterior"]),
            next: say(["Next", "Nächstes", "Suivant", "Siguiente"]),
            replace: say(["Replace", "Ersetzen", "Remplacer", "Reemplazar"]),
            all: say(["Replace all", "Alle ersetzen", "Tout remplacer", "Reemplazar todo"]),
            case: say(["Match case", "Groß- und Kleinschreibung beachten", "Respecter la casse", "Coincidir mayúsculas y minúsculas"]),
            whole: say(["Whole words", "Ganze Wörter", "Mots entiers", "Palabras completas"]),
            close: say(CLOSE),
        }
    }

    /// For the [tools](crate::rich::tools) of the text editor.
    #[cfg(feature = "rich")]
    pub fn rich_words(self) -> crate::rich::Words {
        let say = |texts| self.own(texts);
        crate::rich::Words {
            undo: say(["Undo", "Rückgängig", "Annuler", "Deshacer"]),
            redo: say(["Redo", "Wiederholen", "Rétablir", "Rehacer"]),
            painter: say(["Copy format", "Format übertragen", "Reproduire la mise en forme", "Copiar formato"]),
            bold: say(["Bold", "Fett", "Gras", "Negrita"]),
            italic: say(["Italic", "Kursiv", "Italique", "Cursiva"]),
            underline: say(["Underline", "Unterstrichen", "Souligné", "Subrayado"]),
            strike: say(["Strikethrough", "Durchgestrichen", "Barré", "Tachado"]),
            superscript: say(["Superscript", "Hochgestellt", "Exposant", "Superíndice"]),
            subscript: say(["Subscript", "Tiefgestellt", "Indice", "Subíndice"]),
            clear: say(["Clear formats", "Formate entfernen", "Effacer la mise en forme", "Borrar formato"]),
            bullets: say(["Bullets", "Aufzählung", "Puces", "Viñetas"]),
            numbers: say(["Numbers", "Nummerierung", "Numérotation", "Numeración"]),
            quote: say(["Quote", "Zitat", "Citation", "Cita"]),
            outdent: say(["Indent less", "Einzug verkleinern", "Diminuer le retrait", "Disminuir sangría"]),
            indent: say(["Indent more", "Einzug vergrößern", "Augmenter le retrait", "Aumentar sangría"]),
            left: say(["Align left", "Linksbündig", "Aligner à gauche", "Alinear a la izquierda"]),
            center: say(["Centre", "Zentriert", "Centrer", "Centrar"]),
            right: say(["Align right", "Rechtsbündig", "Aligner à droite", "Alinear a la derecha"]),
            justify: say(["Justify", "Blocksatz", "Justifier", "Justificar"]),
            link: say(["Link", "Link", "Lien", "Vínculo"]),
        }
    }

    /// For the [tools of a table](crate::rich::table_tools) in the text editor.
    #[cfg(feature = "rich")]
    pub fn rich_table_words(self) -> crate::rich::TableWords {
        let say = |texts| self.own(texts);
        crate::rich::TableWords {
            insert: say(["Insert table", "Tabelle einfügen", "Insérer un tableau", "Insertar tabla"]),
            row_above: say(["Row above", "Zeile darüber", "Ligne au-dessus", "Fila encima"]),
            row_below: say(["Row below", "Zeile darunter", "Ligne au-dessous", "Fila debajo"]),
            column_before: say(["Column before", "Spalte davor", "Colonne avant", "Columna antes"]),
            column_after: say(["Column after", "Spalte dahinter", "Colonne après", "Columna después"]),
            delete_row: say(["Delete row", "Zeile löschen", "Supprimer la ligne", "Eliminar fila"]),
            delete_column: say(["Delete column", "Spalte löschen", "Supprimer la colonne", "Eliminar columna"]),
            borders: say(["Lines", "Linien", "Bordures", "Bordes"]),
            delete: say(["Delete table", "Tabelle löschen", "Supprimer le tableau", "Eliminar tabla"]),
        }
    }

    /// For two texts [beside each other](crate::compare).
    #[cfg(feature = "compare")]
    pub fn compare_words(self) -> crate::compare::Words {
        let say = |texts| self.own(texts);
        crate::compare::Words {
            changed: say(["Changed", "Geändert", "Modifié", "Cambiado"]),
            removed: say(["Removed", "Entfernt", "Supprimé", "Eliminado"]),
            added: say(["Added", "Hinzugefügt", "Ajouté", "Añadido"]),
        }
    }

    /// For the [form to print](crate::print).
    #[cfg(feature = "print")]
    pub fn print_words(self) -> crate::print::Words<'static> {
        let say = |texts| self.pick(texts);
        crate::print::Words {
            paper: say(["Paper", "Papier", "Papier", "Papel"]),
            orientation: say(["Orientation", "Ausrichtung", "Orientation", "Orientación"]),
            orientations: [say(["Portrait", "Hochformat", "Portrait", "Vertical"]), say(["Landscape", "Querformat", "Paysage", "Horizontal"])],
            margins: [say(["Top (mm)", "Oben (mm)", "Haut (mm)", "Superior (mm)"]), say(["Right (mm)", "Rechts (mm)", "Droite (mm)", "Derecho (mm)"]), say(["Bottom (mm)", "Unten (mm)", "Bas (mm)", "Inferior (mm)"]), say(["Left (mm)", "Links (mm)", "Gauche (mm)", "Izquierdo (mm)"])],
            pages: [say(["From page", "Von Seite", "De la page", "De la página"]), say(["To page", "Bis Seite", "À la page", "A la página"])],
            copies: say(["Copies", "Exemplare", "Copies", "Copias"]),
            print: say(["Print", "Drucken", "Imprimer", "Imprimir"]),
            no_number: say(["This is not a number.", "Das ist keine Zahl.", "Ce n’est pas un nombre.", "Esto no es un número."]),
            beyond: say(["This is not possible here.", "Das geht hier nicht.", "Ce n’est pas possible ici.", "Esto no es posible aquí."]),
        }
    }

    /// For a [ribbon](crate::ribbon). Its key for the letters is `Alt`.
    #[cfg(feature = "ribbon")]
    pub fn ribbon_words(self) -> crate::ribbon::Words {
        let say = |texts| self.own(texts);
        crate::ribbon::Words::new(say(["Commands", "Befehle", "Commandes", "Comandos"]))
            .all_tabs(say(["All tabs", "Alle Tabs", "Tous les onglets", "Todas las pestañas"]))
            .more(say(["More commands", "Weitere Befehle", "Autres commandes", "Más comandos"]))
            .fold(say(["Hide the commands", "Befehle ausblenden", "Masquer les commandes", "Ocultar los comandos"]))
            .unfold(say(["Show the commands", "Befehle einblenden", "Afficher les commandes", "Mostrar los comandos"]))
            .show(say(["Show the ribbon", "Menüband einblenden", "Afficher le ruban", "Mostrar la cinta de opciones"]))
            .hide(say(["Put the ribbon away", "Menüband ausblenden", "Masquer le ruban", "Ocultar la cinta de opciones"]))
            .scroll(say(["Scroll up", "Nach oben", "Vers le haut", "Hacia arriba"]), say(["Scroll down", "Nach unten", "Vers le bas", "Hacia abajo"]))
            .alt("Alt")
    }

    /// For the [`Arranger`](crate::ribbon::arranger::Arranger) of a ribbon.
    #[cfg(feature = "ribbon")]
    pub fn arranger_words(self) -> crate::ribbon::arranger::Words {
        let say = |texts| self.own(texts);
        crate::ribbon::arranger::Words {
            preview: say(["Preview", "Vorschau", "Aperçu", "Vista previa"]),
            reset: say(["Reset ribbon and quick access bar", "Menüband und Schnellzugriffsleiste zurücksetzen", "Rétablir le ruban et la barre d’accès rapide", "Restablecer la cinta de opciones y la barra de acceso rápido"]),
            ask_reset: say(["Put the ribbon and the quick access bar back to the standard? This is lost:", "Sollen Menüband und Schnellzugriffsleiste auf den Standard zurückgesetzt werden? Das geht verloren:", "Rétablir le ruban et la barre d’accès rapide d’origine\u{a0}? Ceci sera perdu\u{a0}:", "¿Restablecer la cinta de opciones y la barra de acceso rápido originales? Se perderá esto:"]),
            goes_own: say(["Your own tabs and groups: {}", "Ihre eigenen Tabs und Gruppen: {}", "Vos propres onglets et groupes\u{a0}: {}", "Sus propias pestañas y grupos: {}"]),
            goes_arranged: say(["What you have hidden, moved or renamed in the ribbon", "Was Sie im Menüband ausgeblendet, verschoben oder umbenannt haben", "Ce que vous avez masqué, déplacé ou renommé dans le ruban", "Lo que ha ocultado, movido o cambiado de nombre en la cinta"]),
            goes_quick: say(["Your settings for the quick access bar", "Ihre Einstellungen der Schnellzugriffsleiste", "Vos réglages de la barre d’accès rapide", "Sus ajustes de la barra de acceso rápido"]),
            reset_now: say(["Reset", "Zurücksetzen", "Rétablir", "Restablecer"]),
            ribbon: say(["Ribbon", "Menüband", "Ruban", "Cinta de opciones"]),
            ribbon_note: say(["Choose a tab or a group to hide, move or rename it. One tab always shows.", "Wählen Sie einen Tab oder eine Gruppe, um sie auszublenden, zu verschieben oder umzubenennen. Ein Tab ist immer zu sehen.", "Choisissez un onglet ou un groupe pour le masquer, le déplacer ou le renommer. Un onglet reste toujours visible.", "Elija una pestaña o un grupo para ocultarlo, moverlo o cambiarle el nombre. Siempre se ve una pestaña."]),
            shown: say(["shown", "sichtbar", "visible", "visible"]),
            hidden: say(["hidden", "ausgeblendet", "masqué", "oculto"]),
            own_shown: say(["own, shown", "eigene, sichtbar", "personnel, visible", "propio, visible"]),
            own_hidden: say(["own, hidden", "eigene, ausgeblendet", "personnel, masqué", "propio, oculto"]),
            show: say(["Show", "Einblenden", "Afficher", "Mostrar"]),
            hide: say(["Hide", "Ausblenden", "Masquer", "Ocultar"]),
            up: say(["Move up", "Nach oben", "Monter", "Subir"]),
            down: say(["Move down", "Nach unten", "Descendre", "Bajar"]),
            rename: say(["Rename", "Umbenennen", "Renommer", "Cambiar nombre"]),
            remove: say(["Remove", "Entfernen", "Retirer", "Quitar"]),
            new_tab: say(["New tab", "Neuer Tab", "Nouvel onglet", "Nueva pestaña"]),
            new_group: say(["New group", "Neue Gruppe", "Nouveau groupe", "Nuevo grupo"]),
            name_tab: say(["Name of the new tab", "Name des neuen Tabs", "Nom du nouvel onglet", "Nombre de la nueva pestaña"]),
            name_group: say(["Name of the new group in “{}”", "Name der neuen Gruppe in „{}“", "Nom du nouveau groupe dans «\u{a0}{}\u{a0}»", "Nombre del nuevo grupo en «{}»"]),
            name_new: say(["New name", "Neuer Name", "Nouveau nom", "Nuevo nombre"]),
            save: say(["Save", "Speichern", "Enregistrer", "Guardar"]),
            cancel: say(["Cancel", "Abbrechen", "Annuler", "Cancelar"]),
            ask_tab: say(["Remove the tab “{}” with its groups? The commands themselves stay.", "Soll der Tab „{}“ mit seinen Gruppen entfernt werden? Die Befehle selbst bleiben erhalten.", "Retirer l’onglet «\u{a0}{}\u{a0}» et ses groupes\u{a0}? Les commandes elles-mêmes sont conservées.", "¿Quitar la pestaña «{}» con sus grupos? Los comandos se conservan."]),
            ask_group: say(["Remove the group “{}”? The commands themselves stay.", "Soll die Gruppe „{}“ entfernt werden? Die Befehle selbst bleiben erhalten.", "Retirer le groupe «\u{a0}{}\u{a0}»\u{a0}? Les commandes elles-mêmes sont conservées.", "¿Quitar el grupo «{}»? Los comandos se conservan."]),
            commands: say(["Commands in “{}”", "Befehle in „{}“", "Commandes dans «\u{a0}{}\u{a0}»", "Comandos en «{}»"]),
            commands_none: say(["This group is still empty and does not show in the ribbon. Add a command.", "Diese Gruppe ist noch leer und erscheint nicht im Menüband. Fügen Sie einen Befehl hinzu.", "Ce groupe est encore vide et n’apparaît pas dans le ruban. Ajoutez une commande.", "Este grupo aún está vacío y no aparece en la cinta. Añada un comando."]),
            unknown: say(["unknown to this version, but kept", "in dieser Version unbekannt, bleibt aber erhalten", "inconnue de cette version, mais conservée", "desconocido en esta versión, pero se conserva"]),
            twice: say(["not shown: its menu is on this tab already", "nicht zu sehen: Sein Menü steht schon auf diesem Tab", "non affichée\u{a0}: son menu est déjà dans cet onglet", "no se muestra: su menú ya está en esta pestaña"]),
            command: say(["Command", "Befehl", "Commande", "Comando"]),
            find: say(["Type to find a command", "Tippen, um einen Befehl zu finden", "Tapez pour trouver une commande", "Escriba para buscar un comando"]),
            nothing: say(["No command contains these words.", "Kein Befehl enthält diese Wörter.", "Aucune commande ne contient ces mots.", "Ningún comando contiene estas palabras."]),
            add: say(["Add", "Hinzufügen", "Ajouter", "Añadir"]),
            quick: say(["Quick access bar", "Schnellzugriffsleiste", "Barre d’accès rapide", "Barra de acceso rápido"]),
            quick_shown: say(["Show the quick access bar", "Schnellzugriffsleiste anzeigen", "Afficher la barre d’accès rapide", "Mostrar la barra de acceso rápido"]),
            place: say(["Place", "Position", "Emplacement", "Posición"]),
            above: say(["Above the ribbon", "Über dem Menüband", "Au-dessus du ruban", "Encima de la cinta"]),
            below: say(["Below the ribbon", "Unter dem Menüband", "Au-dessous du ruban", "Debajo de la cinta"]),
        }
    }
}
