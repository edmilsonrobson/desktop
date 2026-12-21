# The composer: writing a new message, a reply or a draft.

# The composer's window title, and the pill before its buttons.
compose-new-message = Ny melding
compose-reply = Svar
compose-pill-draft = Utkast

# Fields
compose-from = Fra
compose-from-tip = Send fra en annen adresse
compose-add-account = Legg til konto
compose-to = Til
compose-cc = Kopi
compose-bcc = Blindkopi
compose-subject = Emne
compose-body-placeholder = Skriv meldingen din…
# The button that shows the Cc and Bcc fields.
compose-cc-bcc = Kopi/blindkopi
compose-add-cc-bcc = Legg til kopi og blindkopi
compose-hide-cc-bcc = Skjul kopi og blindkopi
compose-moving-attachments = Flytter vedleggene…

# The formatting toolbar (tooltips).
compose-format-bold = Fet
compose-format-italic = Kursiv
compose-format-underline = Understreket
compose-format-link = Lenke
compose-format-bullets = Punktliste
compose-format-numbers = Nummerert liste
compose-format-quote = Sitat
compose-format-clear = Fjern formatering

# The card's buttons (tooltips).
# A reply under its conversation: out from under it, or back under it.
compose-pop-out = Løsne
compose-dock = Under samtalen
compose-open-window = Åpne i eget vindu
compose-close = Lukk
compose-back-into-window = Tilbake i vinduet

# Attachments
compose-attach = Legg ved
compose-attach-files = Legg ved filer
compose-preview-file = Forhåndsvis
compose-remove-file = Fjern
compose-files-fold = Vis én linje
compose-files-unfold = Vis alle vedlegg
compose-no-folders = Mapper kan ikke legges ved. Komprimer dem først.
compose-too-large = Vedlegg kan være på 25 MB til sammen.
compose-paste-picture-failed = Bildet kunne ikke limes inn.
compose-paste-file-failed = En kopiert fil kunne ikke leses.

# The bottom row: what is happening, and its buttons.
compose-status-sending = Sender…
compose-status-saving = Lagrer…
compose-status-saved = Lagret i Utkast
compose-status-sample = Eksempelmodus: ingenting sendes.
compose-status-drop = Slipp filer her for å legge dem ved.
compose-discard-draft = Forkast utkast
compose-send-later = Send senere
compose-send-later-tip = Sendes fra denne { -device } mens Nimbra kjører
compose-send = Send

# Asked when a composer with something written is closed.
compose-save-title = Vil du lagre dette utkastet?
compose-save-detail = Behold det i Utkast for å fullføre senere, eller forkast det du skrev.
compose-discard = Forkast
compose-cancel = Avbryt
compose-save-draft = Lagre utkast

# Notices and errors
compose-draft-discarded = Utkastet er forkastet
compose-draft-saved = Utkastet er lagret
compose-desk-busy = Fullfør meldingen i det vinduet først, og legg så denne tilbake.
compose-not-connected = Den kontoen er ikke tilkoblet ennå. Prøv igjen om et øyeblikk.
compose-sample-mode-drafts = Eksempelmodus: utkast lagres ikke.
# { $error } is the server's or the system's own explanation, in English.
compose-not-saved = Utkastet ble ikke lagret: { $error }
compose-not-deleted = Utkastet ble ikke slettet: { $error }
compose-from-not-changed = Fra ble ikke endret: vedleggene kunne ikke leses ({ $error }).
# { $subject } is the message's subject, shortened; { $error } what went wrong with it.
compose-needs-attention = «{ $subject }» trenger oppmerksomhet: { $error }
compose-still-saving = Det utkastet lagres fortsatt. Prøv igjen om et øyeblikk.
compose-draft-deleted-elsewhere = Dette utkastet ble slettet fra en annen enhet. Fortsett å skrive for å lagre det som et nytt utkast.
compose-draft-gone-on-send = Ikke sendt: dette utkastet ble sendt eller slettet fra en annen enhet. Send igjen for å sende det som en ny melding.
compose-sent-elsewhere = Denne meldingen er allerede sendt fra en annen enhet. Fortsett å skrive for å lagre endringene som et nytt utkast.
compose-forwarded-gone = Den videresendte meldingen finnes ikke lenger på serveren, så vedleggene ble fjernet. Send meldingen din uten dem, eller videresend meldingen på nytt fra der den ligger nå.

# The editor (a web page inside the composer).
compose-editor-source-placeholder = Lim inn eller skriv HTML-koden for signaturen
compose-editor-signature-tip = Velg en signatur
compose-editor-signature-add = Legg til signatur
compose-editor-signature-edited = Redigert
compose-editor-quote-tip = Vis den siterte meldingen
compose-editor-link-placeholder = Lim inn eller skriv en lenke, og trykk så på returtasten
compose-smime-sign = Signer med sertifikatet ditt
compose-smime-signed = Signert med sertifikatet ditt
compose-smime-encrypt = Krypter
compose-smime-encrypted = Kryptert for mottakerne
compose-smime-no-certificate = Denne meldingen skal signeres eller krypteres, men kontoen har ikke noe sertifikat på denne { -device }. Slå av begge, eller importer sertifikatet i Innstillinger.
compose-smime-missing =
    { $count ->
        [one] Kan ikke kryptere for { $addresses }: det finnes ikke noe sertifikat for adressen ennå. En signert melding derfra gir deg et.
       *[other] Kan ikke kryptere for { $addresses }: det finnes ingen sertifikater for adressene ennå. En signert melding fra hver av dem gir deg et.
    }
compose-format-undo = Angre
compose-format-redo = Gjør om
compose-format-font = Skrift
compose-format-size = Størrelse
compose-format-strikethrough = Gjennomstreking
compose-format-color = Tekstfarge
compose-format-align = Juster
compose-format-outdent = Reduser innrykk
compose-format-indent = Øk innrykk
compose-font-sans = Sans Serif
compose-font-serif = Serif
compose-font-fixed = Fast bredde
compose-font-wide = Bred
compose-font-narrow = Smal
compose-size-small = Liten
compose-size-normal = Normal
compose-size-large = Stor
compose-size-huge = Enorm
compose-color-background = Bakgrunnsfarge
compose-color-text = Tekstfarge
compose-color-default = Standardfarge
compose-align-left = Venstrejuster
compose-align-center = Midtstill
compose-align-right = Høyrejuster
compose-editor-link-go = Gå til lenke:
compose-editor-link-change = Endre
compose-editor-link-remove = Fjern
compose-image-small = Liten
compose-image-fit = Beste tilpasning
compose-image-original = Opprinnelig størrelse
compose-image-full = Full bredde
compose-image-beside = Ved siden av teksten
compose-image-inline = I teksten
compose-image-alt = Alternativ tekst
compose-image-alt-edit = Rediger alternativ tekst
compose-image-alt-placeholder = Beskriv bildet for dem som ikke kan se det
compose-image-remove = Fjern
compose-forgot-attachment = Du skrev «{ $word }», men ingenting er vedlagt. Ville du legge ved filer?
compose-send-anyway = Send likevel
compose-attachment-words = vedlagt, vedlegg, vedlegget, legger ved, se vedlagt
compose-answer-reply = Svar
compose-answer-reply-all = Svar alle
compose-answer-forward = Videresend
compose-answer-tip = Svar, svar alle eller videresend
