# The composer: writing a new message, a reply or a draft.

# The composer's window title, and the pill before its buttons.
compose-new-message = Neue E-Mail
compose-reply = Antworten
compose-pill-draft = Entwurf

# Fields
compose-from = Von
compose-from-tip = Von einer anderen Adresse senden
compose-add-account = Konto hinzufügen
compose-to = An
compose-cc = Cc
compose-bcc = Bcc
compose-subject = Betreff
compose-body-placeholder = Schreib deine Nachricht …
# The button that shows the Cc and Bcc fields.
compose-cc-bcc = Cc Bcc
compose-add-cc-bcc = Cc und Bcc hinzufügen
compose-hide-cc-bcc = Cc und Bcc ausblenden
compose-moving-attachments = Anhänge werden übernommen …

# The formatting toolbar (tooltips).
compose-format-bold = Fett
compose-format-italic = Kursiv
compose-format-underline = Unterstrichen
compose-format-link = Link
compose-format-bullets = Aufzählung
compose-format-numbers = Nummerierte Liste
compose-format-quote = Zitat
compose-format-clear = Formatierung entfernen

# The card's buttons (tooltips).
# A reply under its conversation: out from under it, or back under it.
compose-pop-out = Herauslösen
compose-dock = Unter die Konversation
compose-open-window = In eigenem Fenster öffnen
compose-close = Schließen
compose-back-into-window = Zurück ins Fenster

# Attachments
compose-attach = Anhängen
compose-attach-files = Dateien anhängen
compose-preview-file = Vorschau
compose-remove-file = Entfernen
compose-files-fold = Eine Zeile zeigen
compose-files-unfold = Alle Anhänge zeigen
compose-no-folders = Ordner können nicht angehängt werden. Komprimiere sie zuerst als ZIP.
compose-too-large = Anhänge dürfen insgesamt 25 MB groß sein.
compose-paste-picture-failed = Das Bild konnte nicht eingesetzt werden.
compose-paste-file-failed = Eine kopierte Datei konnte nicht gelesen werden.

# The bottom row: what is happening, and its buttons.
compose-status-sending = Wird gesendet …
compose-status-saving = Wird gespeichert …
compose-status-saved = In Entwürfen gespeichert
compose-status-sample = Beispielmodus: Es wird nichts gesendet.
compose-status-drop = Dateien hier ablegen, um sie anzuhängen.
compose-discard-draft = Entwurf verwerfen
compose-send-later = Später senden
compose-send-later-tip = Wird von diesem { -device } gesendet, solange Nimbra läuft
compose-send = Senden

# Asked when a composer with something written is closed.
compose-save-title = Entwurf speichern?
compose-save-detail = Behalte ihn in den Entwürfen, um ihn später fertigzustellen, oder verwirf, was du geschrieben hast.
compose-discard = Verwerfen
compose-cancel = Abbrechen
compose-save-draft = Entwurf speichern

# Notices and errors
compose-draft-discarded = Entwurf verworfen
compose-draft-saved = Entwurf gespeichert
compose-desk-busy = Schließ zuerst die Nachricht in jenem Fenster ab und hol dann diese zurück.
compose-not-connected = Dieses Konto ist noch nicht verbunden. Versuch es gleich noch einmal.
compose-sample-mode-drafts = Beispielmodus: Entwürfe werden nicht gespeichert.
# { $error } is the server's or the system's own explanation, in English.
compose-not-saved = Der Entwurf wurde nicht gespeichert: { $error }
compose-not-deleted = Der Entwurf wurde nicht gelöscht: { $error }
compose-from-not-changed = Absender nicht geändert: Die Anhänge konnten nicht gelesen werden ({ $error }).
# { $subject } is the message's subject, shortened; { $error } what went wrong with it.
compose-needs-attention = „{ $subject }“ braucht deine Aufmerksamkeit: { $error }
compose-still-saving = Der Entwurf wird noch gespeichert. Versuch es gleich noch einmal.
compose-draft-deleted-elsewhere = Dieser Entwurf wurde auf einem anderen Gerät gelöscht. Schreib weiter, um ihn als neuen Entwurf zu speichern.
compose-draft-gone-on-send = Nicht gesendet: Dieser Entwurf wurde auf einem anderen Gerät gesendet oder gelöscht. Sende erneut, um ihn als neue Nachricht zu senden.
compose-sent-elsewhere = Diese Nachricht wurde bereits von einem anderen Gerät gesendet. Schreib weiter, um deine Änderungen als neuen Entwurf zu speichern.
compose-forwarded-gone = Die weitergeleitete Nachricht ist nicht mehr auf dem Server, deshalb wurden ihre Anhänge entfernt. Sende deine Nachricht ohne sie oder leite die Nachricht dort erneut weiter, wo sie jetzt liegt.

# The editor (a web page inside the composer).
compose-editor-source-placeholder = HTML der Signatur einfügen oder schreiben
compose-editor-signature-tip = Signatur wählen
compose-editor-signature-add = Signatur hinzufügen
compose-editor-signature-edited = Bearbeitet
compose-editor-quote-tip = Zitierte Nachricht zeigen
compose-editor-link-placeholder = Link einfügen oder eingeben, dann die Eingabetaste drücken
compose-smime-sign = Mit deinem Zertifikat signieren
compose-smime-signed = Mit deinem Zertifikat signiert
compose-smime-encrypt = Verschlüsseln
compose-smime-encrypted = Für die Empfänger verschlüsselt
compose-smime-no-certificate = Diese Nachricht soll signiert oder verschlüsselt werden, aber für dieses Konto gibt es auf diesem { -device } kein Zertifikat. Schalte beides aus oder importiere das Zertifikat in den Einstellungen.
compose-smime-missing =
    { $count ->
        [one] Für { $addresses } kann nicht verschlüsselt werden: Für diese Adresse gibt es noch kein Zertifikat. Eine signierte Nachricht von ihr bringt eines mit.
       *[other] Für { $addresses } kann nicht verschlüsselt werden: Für diese Adressen gibt es noch keine Zertifikate. Eine signierte Nachricht von jeder Adresse bringt eines mit.
    }
compose-format-undo = Rückgängig
compose-format-redo = Wiederholen
compose-format-font = Schriftart
compose-format-size = Größe
compose-format-strikethrough = Durchgestrichen
compose-format-color = Textfarbe
compose-format-align = Ausrichten
compose-format-outdent = Einzug verkleinern
compose-format-indent = Einzug vergrößern
compose-font-sans = Sans Serif
compose-font-serif = Serif
compose-font-fixed = Feste Breite
compose-font-wide = Breit
compose-font-narrow = Schmal
compose-size-small = Klein
compose-size-normal = Normal
compose-size-large = Groß
compose-size-huge = Riesig
compose-color-background = Hintergrundfarbe
compose-color-text = Textfarbe
compose-color-default = Standardfarbe
compose-align-left = Linksbündig
compose-align-center = Zentriert
compose-align-right = Rechtsbündig
compose-editor-link-go = Zum Link:
compose-editor-link-change = Ändern
compose-editor-link-remove = Entfernen
compose-image-small = Klein
compose-image-fit = Optimal
compose-image-original = Originalgröße
compose-image-full = Volle Breite
compose-image-beside = Neben dem Text
compose-image-inline = Im Text
compose-image-alt = Alternativtext
compose-image-alt-edit = Alternativtext bearbeiten
compose-image-alt-placeholder = Beschreibe das Bild für alle, die es nicht sehen können
compose-image-remove = Entfernen
compose-forgot-attachment = Du hast „{ $word }“ geschrieben, aber nichts ist angehängt. Wolltest du Dateien anhängen?
compose-send-anyway = Trotzdem senden
compose-attachment-words = angehängt, anbei, Anhang, im Anhang, angehängte, hänge ich an
compose-answer-reply = Antworten
compose-answer-reply-all = Allen antworten
compose-answer-forward = Weiterleiten
compose-answer-tip = Antworten, allen antworten oder weiterleiten
