//! The usual words of buttons, fields and messages.

use super::Texts;

/// Makes the enum and its texts from one list, so that no word can be without a text.
macro_rules! usual {
    ($($(#[$doc:meta])* $name:ident: $texts:expr,)+) => {
        /// A usual word or a short sentence, for [`Language::say`](super::Language::say). It has no letter
        /// for the keyboard: [`focus::assign`](crate::focus::assign) gives all words of a dialog one that does not
        /// clash.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        #[non_exhaustive]
        pub enum Word {
            $($(#[$doc])* $name,)+
        }

        impl Word {
            /// All of them.
            pub const ALL: &'static [Self] = &[$(Self::$name,)+];

            pub(super) fn texts(self) -> Texts {
                match self {
                    $(Self::$name => $texts,)+
                }
            }
        }
    };
}

// The words of a dialog, the names of buttons with a sign alone, what a field or a list says, and what is on
// the way or went wrong, in this order.
usual! {
    /// "OK"
    Ok: ["OK", "OK", "OK", "Aceptar"],
    /// "Cancel"
    Cancel: ["Cancel", "Abbrechen", "Annuler", "Cancelar"],
    /// "Close"
    Close: ["Close", "Schließen", "Fermer", "Cerrar"],
    /// "Apply"
    Apply: ["Apply", "Übernehmen", "Appliquer", "Aplicar"],
    /// "Yes"
    Yes: ["Yes", "Ja", "Oui", "Sí"],
    /// "No"
    No: ["No", "Nein", "Non", "No"],
    /// "Help"
    Help: ["Help", "Hilfe", "Aide", "Ayuda"],
    /// "Save"
    Save: ["Save", "Speichern", "Enregistrer", "Guardar"],
    /// "Don’t save"
    DontSave: ["Don’t save", "Nicht speichern", "Ne pas enregistrer", "No guardar"],
    /// "Discard the changes?"
    AskDiscard: ["Discard the changes?", "Änderungen verwerfen?", "Abandonner les modifications\u{a0}?", "¿Descartar los cambios?"],
    /// "Discard"
    Discard: ["Discard", "Verwerfen", "Abandonner", "Descartar"],
    /// "Keep editing"
    KeepEditing: ["Keep editing", "Weiter bearbeiten", "Continuer la modification", "Seguir editando"],
    /// "Back", to the step before in a wizard and to the page before in a window.
    Back: ["Back", "Zurück", "Retour", "Atrás"],
    /// "Next", to the next step in a wizard.
    Next: ["Next", "Weiter", "Suivant", "Siguiente"],
    /// "Finish", at the end of a wizard.
    Finish: ["Finish", "Fertigstellen", "Terminer", "Finalizar"],
    /// "Steps", the name of the steps of a wizard.
    Steps: ["Steps", "Schritte", "Étapes", "Pasos"],
    /// "done", said of a step that is behind somebody.
    StepDone: ["done", "erledigt", "terminée", "completado"],
    /// "Forward", to the page that somebody came back from.
    Forward: ["Forward", "Vorwärts", "Suivant", "Adelante"],

    /// "File", the menu
    File: ["File", "Datei", "Fichier", "Archivo"],
    /// "New"
    New: ["New", "Neu", "Nouveau", "Nuevo"],
    /// "Open"
    Open: ["Open", "Öffnen", "Ouvrir", "Abrir"],
    /// "Print"
    Print: ["Print", "Drucken", "Imprimer", "Imprimir"],
    /// "Edit", which changes something. The menu is [`EditMenu`](Self::EditMenu).
    Edit: ["Edit", "Bearbeiten", "Modifier", "Editar"],
    /// "Edit", the menu
    EditMenu: ["Edit", "Bearbeiten", "Édition", "Edición"],
    /// "View", the menu
    View: ["View", "Ansicht", "Affichage", "Ver"],
    /// "Settings"
    Settings: ["Settings", "Einstellungen", "Paramètres", "Configuración"],
    /// "Add"
    Add: ["Add", "Hinzufügen", "Ajouter", "Añadir"],
    /// "Remove", which takes something out of a list
    Remove: ["Remove", "Entfernen", "Retirer", "Quitar"],
    /// "Remove all", such as all filters
    RemoveAll: ["Remove all", "Alle entfernen", "Tout retirer", "Quitar todo"],
    /// "Delete", which destroys something
    Delete: ["Delete", "Löschen", "Supprimer", "Eliminar"],
    /// "Rename"
    Rename: ["Rename", "Umbenennen", "Renommer", "Cambiar nombre"],
    /// "New name", the name of the field for it
    NewName: ["New name", "Neuer Name", "Nouveau nom", "Nuevo nombre"],
    /// "Undo"
    Undo: ["Undo", "Rückgängig", "Annuler", "Deshacer"],
    /// "Redo"
    Redo: ["Redo", "Wiederholen", "Rétablir", "Rehacer"],
    /// "Cut"
    Cut: ["Cut", "Ausschneiden", "Couper", "Cortar"],
    /// "Copy"
    Copy: ["Copy", "Kopieren", "Copier", "Copiar"],
    /// "Paste"
    Paste: ["Paste", "Einfügen", "Coller", "Pegar"],
    /// "Select all"
    SelectAll: ["Select all", "Alles markieren", "Tout sélectionner", "Seleccionar todo"],
    /// "Reset", back to what is usual
    Reset: ["Reset", "Zurücksetzen", "Réinitialiser", "Restablecer"],
    /// "Refresh"
    Refresh: ["Refresh", "Aktualisieren", "Actualiser", "Actualizar"],
    /// "Browse…", beside the field for a path
    Browse: ["Browse…", "Durchsuchen…", "Parcourir…", "Examinar…"],
    /// "Move up"
    MoveUp: ["Move up", "Nach oben", "Monter", "Subir"],
    /// "Move down"
    MoveDown: ["Move down", "Nach unten", "Descendre", "Bajar"],
    /// "Show"
    Show: ["Show", "Anzeigen", "Afficher", "Mostrar"],
    /// "Hide"
    Hide: ["Hide", "Ausblenden", "Masquer", "Ocultar"],
    /// "Show the password", for [`Field::reveal`](crate::input::Field::reveal)
    ShowPassword: ["Show the password", "Passwort anzeigen", "Afficher le mot de passe", "Mostrar la contraseña"],
    /// "Fold"
    Fold: ["Fold", "Einklappen", "Replier", "Contraer"],
    /// "Unfold"
    Unfold: ["Unfold", "Ausklappen", "Déplier", "Expandir"],
    /// "Zoom in"
    ZoomIn: ["Zoom in", "Vergrößern", "Zoom avant", "Acercar"],
    /// "Zoom out"
    ZoomOut: ["Zoom out", "Verkleinern", "Zoom arrière", "Alejar"],
    /// "Fit to window"
    Fit: ["Fit to window", "An Fenster anpassen", "Ajuster à la fenêtre", "Ajustar a la ventana"],
    /// "Details"
    Details: ["Details", "Details", "Détails", "Detalles"],
    /// "More", what stands where a bar has no room
    More: ["More", "Mehr", "Plus", "Más"],
    /// "All tabs"
    AllTabs: ["All tabs", "Alle Tabs", "Tous les onglets", "Todas las pestañas"],
    /// "More menus", where a menu bar has no room
    MoreMenus: ["More menus", "Weitere Menüs", "Autres menus", "Más menús"],

    /// "Name"
    Name: ["Name", "Name", "Nom", "Nombre"],
    /// "Value"
    Value: ["Value", "Wert", "Valeur", "Valor"],
    /// "Size"
    Size: ["Size", "Größe", "Taille", "Tamaño"],
    /// "Password"
    Password: ["Password", "Passwort", "Mot de passe", "Contraseña"],
    /// "From", the first day of a span
    From: ["From", "Von", "Du", "Desde"],
    /// "To", the last day of a span
    To: ["To", "Bis", "Au", "Hasta"],
    /// "Rating", the label of [`stars`](crate::input::stars)
    Rating: ["Rating", "Bewertung", "Évaluation", "Valoración"],
    /// "All"
    All: ["All", "Alle", "Tous", "Todos"],
    /// "None"
    None: ["None", "Keine", "Aucun", "Ninguno"],
    /// "or", between two ways
    Or: ["or", "oder", "ou", "o"],
    /// "Search", the label of a field and of its button
    Search: ["Search", "Suchen", "Rechercher", "Buscar"],
    /// "Clear the search", the cross in the field
    ClearSearch: ["Clear the search", "Suche leeren", "Effacer la recherche", "Borrar la búsqueda"],
    /// "Clear", the cross in another field
    Clear: ["Clear", "Leeren", "Effacer", "Borrar"],
    /// "Nothing found."
    NothingFound: ["Nothing found.", "Nichts gefunden.", "Aucun résultat.", "No se encontró nada."],
    /// "Press the keys", while a shortcut is recorded
    PressKeys: ["Press the keys", "Tasten drücken", "Appuyez sur les touches", "Pulse las teclas"],
    /// "Command", the label of a palette
    Command: ["Command", "Befehl", "Commande", "Comando"],
    /// "Suggestions"
    Suggestions: ["Suggestions", "Vorschläge", "Suggestions", "Sugerencias"],
    /// "not installed", said of a font
    NotInstalled: ["not installed", "nicht installiert", "non installée", "no instalada"],

    /// "This field must not be empty.", under a field that needs something
    Required: ["This field must not be empty.", "Dieses Feld darf nicht leer sein.", "Ce champ est obligatoire.", "Este campo es obligatorio."],
    /// "This name already exists."
    NameTaken: ["This name already exists.", "Diesen Namen gibt es schon.", "Ce nom existe déjà.", "Este nombre ya existe."],
    /// "There is no such day."
    NoSuchDay: ["There is no such day.", "Diesen Tag gibt es nicht.", "Ce jour n’existe pas.", "Ese día no existe."],
    /// "There is no such time."
    NoSuchTime: ["There is no such time.", "Diese Uhrzeit gibt es nicht.", "Cette heure n’existe pas.", "Esa hora no existe."],
    /// "The end is before the start."
    EndBeforeStart: ["The end is before the start.", "Das Ende liegt vor dem Beginn.", "La fin précède le début.", "El final es anterior al inicio."],
    /// "Loading…"
    Loading: ["Loading…", "Wird geladen…", "Chargement…", "Cargando…"],
    /// "Saving…"
    Saving: ["Saving…", "Wird gespeichert…", "Enregistrement…", "Guardando…"],
    /// "Nothing here yet.", in an empty view
    Empty: ["Nothing here yet.", "Hier ist noch nichts.", "Il n’y a encore rien ici.", "Aún no hay nada aquí."],
    /// "Try again"
    TryAgain: ["Try again", "Erneut versuchen", "Réessayer", "Reintentar"],
    /// "Note", the kind of a message
    Info: ["Note", "Hinweis", "Information", "Información"],
    /// "Done", the kind of a message
    Success: ["Done", "Erledigt", "Terminé", "Hecho"],
    /// "Warning", the kind of a message
    Warning: ["Warning", "Warnung", "Avertissement", "Advertencia"],
    /// "Error", the kind of a message
    Error: ["Error", "Fehler", "Erreur", "Error"],
}
