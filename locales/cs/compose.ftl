# The composer: writing a new message, a reply or a draft.

# The composer's window title, and the pill before its buttons.
compose-new-message = Nová zpráva
compose-reply = Odpověď
compose-pill-draft = Koncept

# Fields
compose-from = Od
compose-from-tip = Odeslat z jiné adresy
compose-add-account = Přidat účet
compose-to = Komu
compose-cc = Kopie
compose-bcc = Skrytá kopie
compose-subject = Předmět
compose-body-placeholder = Napiš zprávu…
# The button that shows the Cc and Bcc fields.
compose-cc-bcc = Kopie a skrytá
compose-add-cc-bcc = Přidat kopii a skrytou kopii
compose-hide-cc-bcc = Skrýt kopii a skrytou kopii
compose-moving-attachments = Přesouvání příloh…

# The formatting toolbar (tooltips).
compose-format-bold = Tučné
compose-format-italic = Kurzíva
compose-format-underline = Podtržené
compose-format-link = Odkaz
compose-format-bullets = Seznam s odrážkami
compose-format-numbers = Číslovaný seznam
compose-format-quote = Citace
compose-format-clear = Vymazat formátování

# The card's buttons (tooltips).
# A reply under its conversation: out from under it, or back under it.
compose-pop-out = Vysunout
compose-dock = Pod konverzaci
compose-open-window = Otevřít ve vlastním okně
compose-close = Zavřít
compose-back-into-window = Zpět do okna

# Attachments
compose-attach = Přiložit
compose-attach-files = Přiložit soubory
compose-preview-file = Náhled
compose-remove-file = Odstranit
compose-files-fold = Zobrazit jeden řádek
compose-files-unfold = Zobrazit všechny přílohy
compose-no-folders = Složky nelze přiložit. Nejdřív je zabal do ZIP.
compose-too-large = Přílohy mohou mít celkem 25 MB.
compose-paste-picture-failed = Obrázek se nepodařilo vložit.
compose-paste-file-failed = Zkopírovaný soubor se nepodařilo přečíst.

# The bottom row: what is happening, and its buttons.
compose-status-sending = Odesílání…
compose-status-saving = Ukládání…
compose-status-saved = Uloženo do konceptů
compose-status-sample = Ukázkový režim: nic se neodešle.
compose-status-drop = Přetáhni sem soubory a přilož je.
compose-discard-draft = Zahodit koncept
compose-send-later = Odeslat později
compose-send-later-tip = Odešle se z { $os ->
        [macos] tohoto Macu
        [windows] tohoto PC
       *[linux] tohoto počítače
    }, dokud Nimbra běží
compose-send = Odeslat

# Asked when a composer with something written is closed.
compose-save-title = Uložit tento koncept?
compose-save-detail = Nech si ho v konceptech a dokonči později, nebo napsané zahoď.
compose-discard = Zahodit
compose-cancel = Zrušit
compose-save-draft = Uložit koncept

# Notices and errors
compose-draft-discarded = Koncept zahozen
compose-draft-saved = Koncept uložen
compose-desk-busy = Nejdřív dokonči zprávu v tom okně a pak tuto vrať zpět.
compose-not-connected = Tento účet ještě není připojený. Zkus to za chvíli znovu.
compose-sample-mode-drafts = Ukázkový režim: koncepty se neukládají.
# { $error } is the server's or the system's own explanation, in English.
compose-not-saved = Koncept nebyl uložen: { $error }
compose-not-deleted = Koncept nebyl smazán: { $error }
compose-from-not-changed = Odesílatel nebyl změněn: přílohy nešlo načíst ({ $error }).
# { $subject } is the message's subject, shortened; { $error } what went wrong with it.
compose-needs-attention = „{ $subject }“ vyžaduje pozornost: { $error }
compose-still-saving = Koncept se ještě ukládá. Zkus to za chvíli znovu.
compose-draft-deleted-elsewhere = Tento koncept byl smazán z jiného zařízení. Piš dál a uloží se jako nový koncept.
compose-draft-gone-on-send = Neodesláno: tento koncept byl odeslán nebo smazán z jiného zařízení. Odešli znovu a odejde jako nová zpráva.
compose-sent-elsewhere = Tato zpráva už byla odeslána z jiného zařízení. Piš dál a změny se uloží jako nový koncept.
compose-forwarded-gone = Přeposílaná zpráva už na serveru není, takže její přílohy byly odebrány. Odešli zprávu bez nich, nebo ji přepošli znovu z místa, kde je teď.

# The editor (a web page inside the composer).
compose-editor-source-placeholder = Vlož nebo napiš HTML podpisu
compose-editor-signature-tip = Vybrat podpis
compose-editor-signature-add = Přidat podpis
compose-editor-signature-edited = Upraveno
compose-editor-quote-tip = Zobrazit citovanou zprávu
compose-editor-link-placeholder = Vlož nebo napiš odkaz a stiskni Enter
compose-smime-sign = Podepsat tvým certifikátem
compose-smime-signed = Podepsáno tvým certifikátem
compose-smime-encrypt = Šifrovat
compose-smime-encrypted = Zašifrováno pro příjemce
compose-smime-no-certificate = Tato zpráva má být podepsaná nebo zašifrovaná, ale tento účet nemá na { $os ->
        [macos] tomto Macu
        [windows] tomto PC
       *[linux] tomto počítači
    } žádný certifikát. Vypni obojí, nebo importuj certifikát v Nastavení.
compose-smime-missing =
    { $count ->
        [one] Pro { $addresses } nelze šifrovat: pro tuto adresu zatím není žádný certifikát. Přinese ho podepsaná zpráva z této adresy.
        [few] Pro { $addresses } nelze šifrovat: pro tyto adresy zatím nejsou žádné certifikáty. Přinese je podepsaná zpráva z každé z nich.
        [many] Pro { $addresses } nelze šifrovat: pro tyto adresy zatím nejsou žádné certifikáty. Přinese je podepsaná zpráva z každé z nich.
       *[other] Pro { $addresses } nelze šifrovat: pro tyto adresy zatím nejsou žádné certifikáty. Přinese je podepsaná zpráva z každé z nich.
    }
compose-format-undo = Zpět
compose-format-redo = Znovu
compose-format-font = Písmo
compose-format-size = Velikost
compose-format-strikethrough = Přeškrtnutí
compose-format-color = Barva textu
compose-format-align = Zarovnání
compose-format-outdent = Zmenšit odsazení
compose-format-indent = Zvětšit odsazení
compose-font-sans = Bezpatkové
compose-font-serif = Patkové
compose-font-fixed = Pevná šířka
compose-font-wide = Široké
compose-font-narrow = Úzké
compose-size-small = Malé
compose-size-normal = Normální
compose-size-large = Velké
compose-size-huge = Obrovské
compose-color-background = Barva pozadí
compose-color-text = Barva textu
compose-color-default = Výchozí barva
compose-align-left = Zarovnat vlevo
compose-align-center = Na střed
compose-align-right = Zarovnat vpravo
compose-editor-link-go = Přejít na odkaz:
compose-editor-link-change = Změnit
compose-editor-link-remove = Odstranit
compose-image-small = Malý
compose-image-fit = Přizpůsobit
compose-image-original = Původní velikost
compose-image-full = Celá šířka
compose-image-beside = Vedle textu
compose-image-inline = V textu
compose-image-alt = Alternativní text
compose-image-alt-edit = Upravit alternativní text
compose-image-alt-placeholder = Popište obrázek pro ty, kdo ho nevidí
compose-image-remove = Odstranit
compose-forgot-attachment = Napsali jste „{ $word }“, ale nic není přiloženo. Chtěli jste přiložit soubory?
compose-send-anyway = Přesto odeslat
compose-attachment-words = v příloze, přiložen*, přikládám, příloha, přílohu, přílohy, attached, attachment
compose-answer-reply = Odpovědět
compose-answer-reply-all = Odpovědět všem
compose-answer-forward = Přeposlat
compose-answer-tip = Odpovědět, odpovědět všem, nebo přeposlat
