# The composer: writing a new message, a reply or a draft.

# The composer's window title, and the pill before its buttons.
compose-new-message = Új üzenet
compose-reply = Válasz
compose-pill-draft = Piszkozat

# Fields
compose-from = Feladó
compose-from-tip = Küldés másik címről
compose-add-account = Fiók hozzáadása
compose-to = Címzett
compose-cc = Másolat
compose-bcc = Titkos másolat
compose-subject = Tárgy
compose-body-placeholder = Írja meg az üzenetét…
# The button that shows the Cc and Bcc fields.
compose-cc-bcc = Másolatok
compose-add-cc-bcc = Másolat és titkos másolat hozzáadása
compose-hide-cc-bcc = Másolat és titkos másolat elrejtése
compose-moving-attachments = A mellékletek áthelyezése…

# The formatting toolbar (tooltips).
compose-format-bold = Félkövér
compose-format-italic = Dőlt
compose-format-underline = Aláhúzott
compose-format-link = Hivatkozás
compose-format-bullets = Felsorolás
compose-format-numbers = Számozott lista
compose-format-quote = Idézet
compose-format-clear = Formázás törlése

# The card's buttons (tooltips).
# A reply under its conversation: out from under it, or back under it.
compose-pop-out = Kiemelés
compose-dock = A beszélgetés alá
compose-open-window = Megnyitás külön ablakban
compose-close = Bezárás
compose-back-into-window = Vissza az ablakba

# Attachments
compose-attach = Csatolás
compose-attach-files = Fájlok csatolása
compose-preview-file = Előnézet
compose-remove-file = Eltávolítás
compose-files-fold = Egy sor mutatása
compose-files-unfold = Összes melléklet mutatása
compose-no-folders = Mappát nem lehet csatolni. Előbb tömörítse.
compose-too-large = A mellékletek összesen legfeljebb 25 MB-osak lehetnek.
compose-paste-picture-failed = A képet nem sikerült beilleszteni.
compose-paste-file-failed = Egy másolt fájlt nem sikerült beolvasni.

# The bottom row: what is happening, and its buttons.
compose-status-sending = Küldés…
compose-status-saving = Mentés…
compose-status-saved = Mentve a Piszkozatokba
compose-status-sample = Mintamód: semmi sem lesz elküldve.
compose-status-drop = Húzza ide a fájlokat a csatoláshoz.
compose-discard-draft = Piszkozat elvetése
compose-send-later = Küldés később
compose-send-later-tip = Ezen a { -device } küldi el a Nimbra, amíg fut
compose-send = Küldés

# Asked when a composer with something written is closed.
compose-save-title = Menti ezt a piszkozatot?
compose-save-detail = Tartsa meg a Piszkozatokban, és fejezze be később, vagy vesse el, amit írt.
compose-discard = Elvetés
compose-cancel = Mégsem
compose-save-draft = Piszkozat mentése

# Notices and errors
compose-draft-discarded = Piszkozat elvetve
compose-draft-saved = Piszkozat mentve
compose-desk-busy = Előbb fejezze be az üzenetet abban az ablakban, aztán tegye vissza ezt.
compose-not-connected = Ez a fiók még nincs csatlakoztatva. Próbálja újra egy pillanat múlva.
compose-sample-mode-drafts = Mintamód: a piszkozatok nem mentődnek.
# { $error } is the server's or the system's own explanation, in English.
compose-not-saved = A piszkozat nem lett mentve: { $error }
compose-not-deleted = A piszkozat nem lett törölve: { $error }
compose-from-not-changed = A feladó nem változott: a mellékleteket nem sikerült beolvasni ({ $error }).
# { $subject } is the message's subject, shortened; { $error } what went wrong with it.
compose-needs-attention = Figyelmet igényel: „{ $subject }”: { $error }
compose-still-saving = A piszkozat mentése még folyamatban van. Próbálja újra egy pillanat múlva.
compose-draft-deleted-elsewhere = Ezt a piszkozatot egy másik eszközről törölték. Írjon tovább, hogy új piszkozatként mentse.
compose-draft-gone-on-send = Nincs elküldve: ezt a piszkozatot egy másik eszközről elküldték vagy törölték. Küldje el újra, hogy új üzenetként menjen el.
compose-sent-elsewhere = Ezt az üzenetet már elküldték egy másik eszközről. Írjon tovább, hogy a módosításait új piszkozatként mentse.
compose-forwarded-gone = A továbbított üzenet már nincs a szerveren, ezért a mellékletei el lettek távolítva. Küldje el az üzenetét nélkülük, vagy továbbítsa újra az üzenetet onnan, ahol most van.

# The editor (a web page inside the composer).
compose-editor-source-placeholder = Illessze be vagy írja meg az aláírás HTML-kódját
compose-editor-signature-tip = Aláírás kiválasztása
compose-editor-signature-add = Aláírás hozzáadása
compose-editor-signature-edited = Szerkesztve
compose-editor-quote-tip = Az idézett üzenet mutatása
compose-editor-link-placeholder = Illesszen be vagy írjon egy hivatkozást, majd nyomja meg az Entert
compose-smime-sign = Aláírás a tanúsítványával
compose-smime-signed = Aláírva a tanúsítványával
compose-smime-encrypt = Titkosítás
compose-smime-encrypted = Titkosítva a címzetteknek
compose-smime-no-certificate = Ezt az üzenetet alá kellene írni vagy titkosítani, de ennek a fióknak nincs tanúsítványa ezen a { -device }. Kapcsolja ki mindkettőt, vagy importálja a tanúsítványt a Beállításokban.
compose-smime-missing =
    { $count ->
        [one] Nem lehet titkosítani ehhez: { $addresses }. Ehhez a címhez még nincs tanúsítvány. Egy innen érkező aláírt üzenet hoz egyet.
       *[other] Nem lehet titkosítani ezekhez: { $addresses }. Ezekhez a címekhez még nincs tanúsítvány. Minden címről egy aláírt üzenet hoz egyet.
    }
compose-format-undo = Visszavonás
compose-format-redo = Ismétlés
compose-format-font = Betűtípus
compose-format-size = Méret
compose-format-strikethrough = Áthúzás
compose-format-color = Szövegszín
compose-format-align = Igazítás
compose-format-outdent = Behúzás csökkentése
compose-format-indent = Behúzás növelése
compose-font-sans = Sans Serif
compose-font-serif = Serif
compose-font-fixed = Rögzített szélesség
compose-font-wide = Széles
compose-font-narrow = Keskeny
compose-size-small = Kicsi
compose-size-normal = Normál
compose-size-large = Nagy
compose-size-huge = Óriási
compose-color-background = Háttérszín
compose-color-text = Szövegszín
compose-color-default = Alapértelmezett szín
compose-align-left = Balra igazítás
compose-align-center = Középre
compose-align-right = Jobbra igazítás
compose-editor-link-go = Ugrás a hivatkozásra:
compose-editor-link-change = Módosítás
compose-editor-link-remove = Eltávolítás
compose-image-small = Kicsi
compose-image-fit = Legjobb illeszkedés
compose-image-original = Eredeti méret
compose-image-full = Teljes szélesség
compose-image-beside = A szöveg mellett
compose-image-inline = A szövegben
compose-image-alt = Helyettesítő szöveg
compose-image-alt-edit = Helyettesítő szöveg szerkesztése
compose-image-alt-placeholder = Írja le a képet azoknak, akik nem látják
compose-image-remove = Eltávolítás
compose-forgot-attachment = Azt írtad: „{ $word }”, de nincs csatolmány. Fájlokat akartál csatolni?
compose-send-anyway = Küldés mégis
compose-attachment-words = csatolva, csatolom, csatolt, csatolmány, csatolmányban, mellékelem, mellékelve
compose-answer-reply = Válasz
compose-answer-reply-all = Válasz mindenkinek
compose-answer-forward = Továbbítás
compose-answer-tip = Válasz, válasz mindenkinek vagy továbbítás
