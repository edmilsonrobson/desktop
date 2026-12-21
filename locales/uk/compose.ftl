# The composer: writing a new message, a reply or a draft.

# The composer's window title, and the pill before its buttons.
compose-new-message = Новий лист
compose-reply = Відповідь
compose-pill-draft = Чернетка

# Fields
compose-from = Від
compose-from-tip = Надіслати з іншої адреси
compose-add-account = Додати обліковий запис
compose-to = Кому
compose-cc = Копія
compose-bcc = Прихована копія
compose-subject = Тема
compose-body-placeholder = Напишіть свій лист…
# The button that shows the Cc and Bcc fields.
compose-cc-bcc = Копія й прихована
compose-add-cc-bcc = Додати копію й приховану копію
compose-hide-cc-bcc = Сховати копію й приховану копію
compose-moving-attachments = Переміщення вкладень…

# The formatting toolbar (tooltips).
compose-format-bold = Жирний
compose-format-italic = Курсив
compose-format-underline = Підкреслений
compose-format-link = Посилання
compose-format-bullets = Маркований список
compose-format-numbers = Нумерований список
compose-format-quote = Цитата
compose-format-clear = Очистити форматування

# The card's buttons (tooltips).
# A reply under its conversation: out from under it, or back under it.
compose-pop-out = Відкріпити
compose-dock = Під розмовою
compose-open-window = Відкрити в окремому вікні
compose-close = Закрити
compose-back-into-window = Назад у вікно

# Attachments
compose-attach = Вкласти
compose-attach-files = Вкласти файли
compose-preview-file = Перегляд
compose-remove-file = Вилучити
compose-files-fold = Показати один рядок
compose-files-unfold = Показати всі вкладення
compose-no-folders = Папки не можна вкласти. Спершу заархівуйте їх у ZIP.
compose-too-large = Загальний розмір вкладень не може перевищувати 25 МБ.
compose-paste-picture-failed = Не вдалося вставити зображення.
compose-paste-file-failed = Не вдалося прочитати скопійований файл.

# The bottom row: what is happening, and its buttons.
compose-status-sending = Надсилання…
compose-status-saving = Збереження…
compose-status-saved = Збережено в «Чернетках»
compose-status-sample = Демо-режим: нічого не надсилається.
compose-status-drop = Перетягніть файли сюди, щоб вкласти їх.
compose-discard-draft = Відхилити чернетку
compose-send-later = Надіслати пізніше
compose-send-later-tip = Надсилається, поки Nimbra працює на цьому { -device }
compose-send = Надіслати

# Asked when a composer with something written is closed.
compose-save-title = Зберегти цю чернетку?
compose-save-detail = Залиште її в «Чернетках», щоб завершити пізніше, або відхиліть написане.
compose-discard = Відхилити
compose-cancel = Скасувати
compose-save-draft = Зберегти чернетку

# Notices and errors
compose-draft-discarded = Чернетку відхилено
compose-draft-saved = Чернетку збережено
compose-desk-busy = Спершу завершіть лист у тому вікні, а потім поверніть цей.
compose-not-connected = Цей обліковий запис ще не підключено. Спробуйте ще раз за мить.
compose-sample-mode-drafts = Демо-режим: чернетки не зберігаються.
# { $error } is the server's or the system's own explanation, in English.
compose-not-saved = Чернетку не збережено: { $error }
compose-not-deleted = Чернетку не видалено: { $error }
compose-from-not-changed = Поле «Від» не змінено: не вдалося прочитати вкладення ({ $error }).
# { $subject } is the message's subject, shortened; { $error } what went wrong with it.
compose-needs-attention = «{ $subject }» потребує уваги: { $error }
compose-still-saving = Ця чернетка ще зберігається. Спробуйте ще раз за мить.
compose-draft-deleted-elsewhere = Цю чернетку видалено на іншому пристрої. Пишіть далі, щоб зберегти її як нову чернетку.
compose-draft-gone-on-send = Не надіслано: цю чернетку надіслано або видалено на іншому пристрої. Надішліть ще раз, щоб надіслати її як новий лист.
compose-sent-elsewhere = Цей лист уже надіслано з іншого пристрою. Пишіть далі, щоб зберегти зміни як нову чернетку.
compose-forwarded-gone = Листа, який ви пересилаєте, більше немає на сервері, тому його вкладення вилучено. Надішліть свій лист без них або перешліть лист знову звідти, де він зараз.

# The editor (a web page inside the composer).
compose-editor-source-placeholder = Вставте або напишіть HTML підпису
compose-editor-signature-tip = Вибрати підпис
compose-editor-signature-add = Додати підпис
compose-editor-signature-edited = Змінено
compose-editor-quote-tip = Показати цитований лист
compose-editor-link-placeholder = Вставте або введіть посилання й натисніть Return
compose-smime-sign = Підписати вашим сертифікатом
compose-smime-signed = Підписано вашим сертифікатом
compose-smime-encrypt = Зашифрувати
compose-smime-encrypted = Зашифровано для одержувачів
compose-smime-no-certificate = Цей лист треба підписати або зашифрувати, але цей обліковий запис не має сертифіката на цьому { -device }. Вимкніть обидва параметри або імпортуйте сертифікат у Параметрах.
compose-smime-missing =
    { $count ->
        [one] Не вдається зашифрувати для { $addresses }: для цієї адреси ще немає сертифіката. Його принесе підписаний лист із цієї адреси.
        [few] Не вдається зашифрувати для { $addresses }: для цих адрес ще немає сертифікатів. Їх принесе підписаний лист із кожної з них.
        [many] Не вдається зашифрувати для { $addresses }: для цих адрес ще немає сертифікатів. Їх принесе підписаний лист із кожної з них.
       *[other] Не вдається зашифрувати для { $addresses }: для цих адрес ще немає сертифікатів. Їх принесе підписаний лист із кожної з них.
    }
compose-format-undo = Скасувати
compose-format-redo = Повторити
compose-format-font = Шрифт
compose-format-size = Розмір
compose-format-strikethrough = Закреслений
compose-format-color = Колір тексту
compose-format-align = Вирівнювання
compose-format-outdent = Зменшити відступ
compose-format-indent = Збільшити відступ
compose-font-sans = Sans Serif
compose-font-serif = Serif
compose-font-fixed = Моноширинний
compose-font-wide = Широкий
compose-font-narrow = Вузький
compose-size-small = Дрібний
compose-size-normal = Звичайний
compose-size-large = Великий
compose-size-huge = Величезний
compose-color-background = Колір фону
compose-color-text = Колір тексту
compose-color-default = Колір за замовчуванням
compose-align-left = За лівим краєм
compose-align-center = По центру
compose-align-right = За правим краєм
compose-editor-link-go = Перейти за посиланням:
compose-editor-link-change = Змінити
compose-editor-link-remove = Вилучити
compose-image-small = Малий
compose-image-fit = Оптимально
compose-image-original = Початковий розмір
compose-image-full = На всю ширину
compose-image-beside = Поруч із текстом
compose-image-inline = У тексті
compose-image-alt = Альтернативний текст
compose-image-alt-edit = Змінити альтернативний текст
compose-image-alt-placeholder = Опишіть зображення для тих, хто не може його побачити
compose-image-remove = Вилучити
compose-forgot-attachment = Ви написали «{ $word }», але нічого не вкладено. Хотіли прикріпити файли?
compose-send-anyway = Усе одно надіслати
compose-attachment-words = у вкладенні, вкладення, прикріпив, прикріпила, прикріплюю, додаю файл
compose-answer-reply = Відповісти
compose-answer-reply-all = Відповісти всім
compose-answer-forward = Переслати
compose-answer-tip = Відповісти, відповісти всім або переслати
