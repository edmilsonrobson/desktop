# The composer: writing a new message, a reply or a draft.

# The composer's window title, and the pill before its buttons.
compose-new-message = Uusi viesti
compose-reply = Vastaa
compose-pill-draft = Luonnos

# Fields
compose-from = Lähettäjä
compose-from-tip = Lähetä toisesta osoitteesta
compose-add-account = Lisää tili
compose-to = Vastaanottaja
compose-cc = Kopio
compose-bcc = Piilokopio
compose-subject = Aihe
compose-body-placeholder = Kirjoita viestisi…
# The button that shows the Cc and Bcc fields.
compose-cc-bcc = Kopiot
compose-add-cc-bcc = Lisää kopio ja piilokopio
compose-hide-cc-bcc = Piilota kopio ja piilokopio
compose-moving-attachments = Siirretään liitteitä…

# The formatting toolbar (tooltips).
compose-format-bold = Lihavointi
compose-format-italic = Kursivointi
compose-format-underline = Alleviivaus
compose-format-link = Linkki
compose-format-bullets = Luettelomerkit
compose-format-numbers = Numeroitu luettelo
compose-format-quote = Lainaus
compose-format-clear = Poista muotoilu

# The card's buttons (tooltips).
# A reply under its conversation: out from under it, or back under it.
compose-pop-out = Irrota
compose-dock = Keskustelun alle
compose-open-window = Avaa omaan ikkunaan
compose-close = Sulje
compose-back-into-window = Takaisin ikkunaan

# Attachments
compose-attach = Liitä
compose-attach-files = Liitä tiedostoja
compose-preview-file = Esikatsele
compose-remove-file = Poista
compose-files-fold = Näytä yksi rivi
compose-files-unfold = Näytä kaikki liitteet
compose-no-folders = Kansioita ei voi liittää. Pakkaa ne ensin zip-tiedostoksi.
compose-too-large = Liitteiden enimmäiskoko on yhteensä 25 Mt.
compose-paste-picture-failed = Kuvaa ei voitu sijoittaa.
compose-paste-file-failed = Kopioitua tiedostoa ei voitu lukea.

# The bottom row: what is happening, and its buttons.
compose-status-sending = Lähetetään…
compose-status-saving = Tallennetaan…
compose-status-saved = Tallennettu luonnoksiin
compose-status-sample = Esittelytila: mitään ei lähetetä.
compose-status-drop = Pudota tiedostot tähän liittääksesi ne.
compose-discard-draft = Hylkää luonnos
compose-send-later = Lähetä myöhemmin
compose-send-later-tip = Lähetetään, kun Nimbra on käynnissä tässä { -device }
compose-send = Lähetä

# Asked when a composer with something written is closed.
compose-save-title = Tallennetaanko luonnos?
compose-save-detail = Säilytä se luonnoksissa ja viimeistele myöhemmin, tai hylkää kirjoittamasi.
compose-discard = Hylkää
compose-cancel = Peruuta
compose-save-draft = Tallenna luonnos

# Notices and errors
compose-draft-discarded = Luonnos hylätty
compose-draft-saved = Luonnos tallennettu
compose-desk-busy = Viimeistele ensin viesti tuossa ikkunassa ja palauta sitten tämä.
compose-not-connected = Tiliä ei ole vielä yhdistetty. Yritä hetken päästä uudelleen.
compose-sample-mode-drafts = Esittelytila: luonnoksia ei tallenneta.
# { $error } is the server's or the system's own explanation, in English.
compose-not-saved = Luonnosta ei tallennettu: { $error }
compose-not-deleted = Luonnosta ei poistettu: { $error }
compose-from-not-changed = Lähettäjää ei vaihdettu: liitteitä ei voitu lukea ({ $error }).
# { $subject } is the message's subject, shortened; { $error } what went wrong with it.
compose-needs-attention = ”{ $subject }” vaatii huomiota: { $error }
compose-still-saving = Luonnosta tallennetaan vielä. Yritä hetken päästä uudelleen.
compose-draft-deleted-elsewhere = Tämä luonnos poistettiin toisella laitteella. Jatka kirjoittamista, niin se tallennetaan uutena luonnoksena.
compose-draft-gone-on-send = Ei lähetetty: tämä luonnos lähetettiin tai poistettiin toisella laitteella. Lähetä uudelleen, niin se lähetetään uutena viestinä.
compose-sent-elsewhere = Tämä viesti lähetettiin jo toisella laitteella. Jatka kirjoittamista, niin muutoksesi tallennetaan uutena luonnoksena.
compose-forwarded-gone = Välitettävää viestiä ei ole enää palvelimella, joten sen liitteet poistettiin. Lähetä viestisi ilman niitä tai välitä viesti uudelleen sen nykyisestä paikasta.

# The editor (a web page inside the composer).
compose-editor-source-placeholder = Liitä tai kirjoita allekirjoituksen HTML
compose-editor-signature-tip = Valitse allekirjoitus
compose-editor-signature-add = Lisää allekirjoitus
compose-editor-signature-edited = Muokattu
compose-editor-quote-tip = Näytä lainattu viesti
compose-editor-link-placeholder = Liitä tai kirjoita linkki ja paina rivinvaihtoa
compose-smime-sign = Allekirjoita varmenteellasi
compose-smime-signed = Allekirjoitettu varmenteellasi
compose-smime-encrypt = Salaa
compose-smime-encrypted = Salattu vastaanottajille
compose-smime-no-certificate = Tämä viesti pitäisi allekirjoittaa tai salata, mutta tällä tilillä ei ole varmennetta tässä { -device }. Poista molemmat käytöstä tai tuo varmenne Asetuksissa.
compose-smime-missing =
    { $count ->
        [one] Salaus ei onnistu osoitteelle { $addresses }: sille ei ole vielä varmennetta. Allekirjoitettu viesti siitä osoitteesta tuo sellaisen.
       *[other] Salaus ei onnistu osoitteille { $addresses }: niille ei ole vielä varmenteita. Allekirjoitettu viesti kustakin osoitteesta tuo sellaisen.
    }
compose-format-undo = Kumoa
compose-format-redo = Tee uudelleen
compose-format-font = Fontti
compose-format-size = Koko
compose-format-strikethrough = Yliviivaus
compose-format-color = Tekstin väri
compose-format-align = Tasaa
compose-format-outdent = Vähennä sisennystä
compose-format-indent = Lisää sisennystä
compose-font-sans = Sans Serif
compose-font-serif = Serif
compose-font-fixed = Tasalevyinen
compose-font-wide = Leveä
compose-font-narrow = Kapea
compose-size-small = Pieni
compose-size-normal = Normaali
compose-size-large = Suuri
compose-size-huge = Valtava
compose-color-background = Taustaväri
compose-color-text = Tekstin väri
compose-color-default = Oletusväri
compose-align-left = Tasaa vasemmalle
compose-align-center = Keskitä
compose-align-right = Tasaa oikealle
compose-editor-link-go = Siirry linkkiin:
compose-editor-link-change = Muuta
compose-editor-link-remove = Poista
compose-image-small = Pieni
compose-image-fit = Paras sovitus
compose-image-original = Alkuperäinen koko
compose-image-full = Koko leveys
compose-image-beside = Tekstin vieressä
compose-image-inline = Tekstin seassa
compose-image-alt = Vaihtoehtoinen teksti
compose-image-alt-edit = Muokkaa vaihtoehtoista tekstiä
compose-image-alt-placeholder = Kuvaile kuva niille, jotka eivät näe sitä
compose-image-remove = Poista
compose-forgot-attachment = Kirjoitit ”{ $word }”, mutta mitään ei ole liitetty. Oliko tarkoitus liittää tiedostoja?
compose-send-anyway = Lähetä silti
compose-attachment-words = liitteenä, liite, liitteet, liitteessä, liitin
compose-answer-reply = Vastaa
compose-answer-reply-all = Vastaa kaikille
compose-answer-forward = Välitä
compose-answer-tip = Vastaa, vastaa kaikille tai välitä
