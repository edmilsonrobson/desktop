# The composer: writing a new message, a reply or a draft.

# The composer's window title, and the pill before its buttons.
compose-new-message = Nytt meddelande
compose-reply = Svar
compose-pill-draft = Utkast

# Fields
compose-from = Från
compose-from-tip = Skicka från en annan adress
compose-add-account = Lägg till konto
compose-to = Till
compose-cc = Kopia
compose-bcc = Dold kopia
compose-subject = Ämne
compose-body-placeholder = Skriv ditt meddelande…
# The button that shows the Cc and Bcc fields.
compose-cc-bcc = Kopior
compose-add-cc-bcc = Lägg till kopia och dold kopia
compose-hide-cc-bcc = Göm kopiefälten
compose-moving-attachments = Flyttar bilagorna…

# The formatting toolbar (tooltips).
compose-format-bold = Fetstil
compose-format-italic = Kursiv
compose-format-underline = Understrykning
compose-format-link = Länk
compose-format-bullets = Punktlista
compose-format-numbers = Numrerad lista
compose-format-quote = Citat
compose-format-clear = Rensa formatering

# The card's buttons (tooltips).
# A reply under its conversation: out from under it, or back under it.
compose-pop-out = Lösgör
compose-dock = Under konversationen
compose-open-window = Öppna i eget fönster
compose-close = Stäng
compose-back-into-window = Tillbaka in i fönstret

# Attachments
compose-attach = Bifoga
compose-attach-files = Bifoga filer
compose-preview-file = Förhandsvisa
compose-remove-file = Ta bort
compose-files-fold = Visa en rad
compose-files-unfold = Visa alla bilagor
compose-no-folders = Mappar kan inte bifogas. Komprimera dem först.
compose-too-large = Bilagorna får vara högst 25 MB totalt.
compose-paste-picture-failed = Bilden kunde inte klistras in.
compose-paste-file-failed = En kopierad fil kunde inte läsas.

# The bottom row: what is happening, and its buttons.
compose-status-sending = Skickar…
compose-status-saving = Sparar…
compose-status-saved = Sparat i Utkast
compose-status-sample = Exempelläge: inget skickas.
compose-status-drop = Släpp filer här för att bifoga dem.
compose-discard-draft = Släng utkast
compose-send-later = Skicka senare
compose-send-later-tip = Skickas från din { -device } medan Nimbra är igång
compose-send = Skicka

# Asked when a composer with something written is closed.
compose-save-title = Spara utkastet?
compose-save-detail = Behåll det i Utkast för att skriva klart senare, eller släng det du skrev.
compose-discard = Släng
compose-cancel = Avbryt
compose-save-draft = Spara utkast

# Notices and errors
compose-draft-discarded = Utkastet har slängts
compose-draft-saved = Utkastet har sparats
compose-desk-busy = Skriv klart meddelandet i det fönstret först och lägg sedan tillbaka det här.
compose-not-connected = Kontot är inte anslutet än. Försök igen om en stund.
compose-sample-mode-drafts = Exempelläge: utkast sparas inte.
# { $error } is the server's or the system's own explanation, in English.
compose-not-saved = Utkastet sparades inte: { $error }
compose-not-deleted = Utkastet raderades inte: { $error }
compose-from-not-changed = Från ändrades inte: bilagorna kunde inte läsas ({ $error }).
# { $subject } is the message's subject, shortened; { $error } what went wrong with it.
compose-needs-attention = ”{ $subject }” behöver åtgärdas: { $error }
compose-still-saving = Utkastet sparas fortfarande. Försök igen om en stund.
compose-draft-deleted-elsewhere = Utkastet raderades från en annan enhet. Fortsätt skriva för att spara det som ett nytt utkast.
compose-draft-gone-on-send = Inte skickat: utkastet skickades eller raderades från en annan enhet. Skicka igen för att skicka det som ett nytt meddelande.
compose-sent-elsewhere = Meddelandet har redan skickats från en annan enhet. Fortsätt skriva för att spara dina ändringar som ett nytt utkast.
compose-forwarded-gone = Det vidarebefordrade meddelandet finns inte längre på servern, så dess bilagor togs bort. Skicka ditt meddelande utan dem, eller vidarebefordra meddelandet igen från där det ligger nu.

# The editor (a web page inside the composer).
compose-editor-source-placeholder = Klistra in eller skriv signaturens HTML
compose-editor-signature-tip = Välj en signatur
compose-editor-signature-add = Lägg till signatur
compose-editor-signature-edited = Redigerad
compose-editor-quote-tip = Visa det citerade meddelandet
compose-editor-link-placeholder = Klistra in eller skriv en länk och tryck sedan på returtangenten
compose-smime-sign = Signera med ditt certifikat
compose-smime-signed = Signerat med ditt certifikat
compose-smime-encrypt = Kryptera
compose-smime-encrypted = Krypterat för mottagarna
compose-smime-no-certificate = Meddelandet ska signeras eller krypteras, men kontot har inget certifikat på din { -device }. Stäng av båda, eller importera certifikatet i Inställningar.
compose-smime-missing =
    { $count ->
        [one] Kan inte kryptera för { $addresses }: det finns inget certifikat för adressen än. Ett signerat meddelande därifrån ger ett.
       *[other] Kan inte kryptera för { $addresses }: det finns inga certifikat för adresserna än. Ett signerat meddelande från var och en ger ett.
    }
compose-format-undo = Ångra
compose-format-redo = Gör om
compose-format-font = Typsnitt
compose-format-size = Storlek
compose-format-strikethrough = Genomstruken
compose-format-color = Textfärg
compose-format-align = Justera
compose-format-outdent = Minska indrag
compose-format-indent = Öka indrag
compose-font-sans = Sans Serif
compose-font-serif = Serif
compose-font-fixed = Fast bredd
compose-font-wide = Bred
compose-font-narrow = Smal
compose-size-small = Liten
compose-size-normal = Normal
compose-size-large = Stor
compose-size-huge = Enorm
compose-color-background = Bakgrundsfärg
compose-color-text = Textfärg
compose-color-default = Standardfärg
compose-align-left = Vänsterjustera
compose-align-center = Centrera
compose-align-right = Högerjustera
compose-editor-link-go = Gå till länk:
compose-editor-link-change = Ändra
compose-editor-link-remove = Ta bort
compose-image-small = Liten
compose-image-fit = Bästa anpassning
compose-image-original = Originalstorlek
compose-image-full = Full bredd
compose-image-beside = Bredvid texten
compose-image-inline = I texten
compose-image-alt = Alternativtext
compose-image-alt-edit = Redigera alternativtext
compose-image-alt-placeholder = Beskriv bilden för dem som inte kan se den
compose-image-remove = Ta bort
compose-forgot-attachment = Du skrev ”{ $word }”, men inget är bifogat. Ville du bifoga filer?
compose-send-anyway = Skicka ändå
compose-attachment-words = bifogad, bifogat, bifogade, bifogar, bilaga, bilagan, se bifogad
compose-answer-reply = Svara
compose-answer-reply-all = Svara alla
compose-answer-forward = Vidarebefordra
compose-answer-tip = Svara, svara alla eller vidarebefordra
