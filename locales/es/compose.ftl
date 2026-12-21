# The composer: writing a new message, a reply or a draft.

# The composer's window title, and the pill before its buttons.
compose-new-message = Nuevo mensaje
compose-reply = Responder
compose-pill-draft = Borrador

# Fields
compose-from = De
compose-from-tip = Enviar desde otra dirección
compose-add-account = Añadir cuenta
compose-to = Para
compose-cc = Cc
compose-bcc = Cco
compose-subject = Asunto
compose-body-placeholder = Escribe tu mensaje…
# The button that shows the Cc and Bcc fields.
compose-cc-bcc = Cc Cco
compose-add-cc-bcc = Añadir Cc y Cco
compose-hide-cc-bcc = Ocultar Cc y Cco
compose-moving-attachments = Moviendo los adjuntos…

# The formatting toolbar (tooltips).
compose-format-bold = Negrita
compose-format-italic = Cursiva
compose-format-underline = Subrayado
compose-format-link = Enlace
compose-format-bullets = Lista con viñetas
compose-format-numbers = Lista numerada
compose-format-quote = Cita
compose-format-clear = Quitar formato

# The card's buttons (tooltips).
# A reply under its conversation: out from under it, or back under it.
compose-pop-out = Separar
compose-dock = Bajo la conversación
compose-open-window = Abrir en su propia ventana
compose-close = Cerrar
compose-back-into-window = Volver a la ventana

# Attachments
compose-attach = Adjuntar
compose-attach-files = Adjuntar archivos
compose-preview-file = Vista previa
compose-remove-file = Quitar
compose-files-fold = Mostrar una línea
compose-files-unfold = Mostrar todos los adjuntos
compose-no-folders = No se pueden adjuntar carpetas. Comprímelas primero.
compose-too-large = Los adjuntos pueden sumar 25 MB en total.
compose-paste-picture-failed = No se pudo pegar la imagen.
compose-paste-file-failed = No se pudo leer un archivo copiado.

# The bottom row: what is happening, and its buttons.
compose-status-sending = Enviando…
compose-status-saving = Guardando…
compose-status-saved = Guardado en Borradores
compose-status-sample = Modo de muestra: no se envía nada.
compose-status-drop = Suelta archivos aquí para adjuntarlos.
compose-discard-draft = Descartar borrador
compose-send-later = Enviar más tarde
compose-send-later-tip = Se envía desde este { -device } mientras Nimbra esté abierto
compose-send = Enviar

# Asked when a composer with something written is closed.
compose-save-title = ¿Guardar este borrador?
compose-save-detail = Guárdalo en Borradores para terminarlo más tarde, o descarta lo que escribiste.
compose-discard = Descartar
compose-cancel = Cancelar
compose-save-draft = Guardar borrador

# Notices and errors
compose-draft-discarded = Borrador descartado
compose-draft-saved = Borrador guardado
compose-desk-busy = Termina primero el mensaje de esa ventana y luego vuelve a colocar este.
compose-not-connected = Esa cuenta aún no está conectada. Vuelve a intentarlo en un momento.
compose-sample-mode-drafts = Modo de muestra: los borradores no se guardan.
# { $error } is the server's or the system's own explanation, in English.
compose-not-saved = No se guardó el borrador: { $error }
compose-not-deleted = No se eliminó el borrador: { $error }
compose-from-not-changed = No se cambió el remitente: no se pudieron leer los adjuntos ({ $error }).
# { $subject } is the message's subject, shortened; { $error } what went wrong with it.
compose-needs-attention = «{ $subject }» requiere atención: { $error }
compose-still-saving = Ese borrador aún se está guardando. Vuelve a intentarlo en un momento.
compose-draft-deleted-elsewhere = Este borrador se eliminó desde otro dispositivo. Sigue escribiendo para guardarlo como un borrador nuevo.
compose-draft-gone-on-send = No se envió: este borrador se envió o se eliminó desde otro dispositivo. Vuelve a enviarlo para mandarlo como un mensaje nuevo.
compose-sent-elsewhere = Este mensaje ya se envió desde otro dispositivo. Sigue escribiendo para guardar tus cambios como un borrador nuevo.
compose-forwarded-gone = El mensaje reenviado ya no está en el servidor, así que se quitaron sus adjuntos. Envía tu mensaje sin ellos o vuelve a reenviar el mensaje desde donde está ahora.

# The editor (a web page inside the composer).
compose-editor-source-placeholder = Pega o escribe el HTML de la firma
compose-editor-signature-tip = Elige una firma
compose-editor-signature-add = Añadir firma
compose-editor-signature-edited = Editada
compose-editor-quote-tip = Mostrar el mensaje citado
compose-editor-link-placeholder = Pega o escribe un enlace y pulsa Intro
compose-smime-sign = Firmar con tu certificado
compose-smime-signed = Firmado con tu certificado
compose-smime-encrypt = Cifrar
compose-smime-encrypted = Cifrado para sus destinatarios
compose-smime-no-certificate = Este mensaje pide ir firmado o cifrado, pero esta cuenta no tiene certificado en este { -device }. Desactiva ambas opciones o importa el certificado en Ajustes.
compose-smime-missing =
    { $count ->
        [one] No se puede cifrar para { $addresses }: aún no hay un certificado para esta dirección. Un mensaje firmado desde ella trae uno.
       *[other] No se puede cifrar para { $addresses }: aún no hay certificados para estas direcciones. Un mensaje firmado desde cada una trae uno.
    }
compose-format-undo = Deshacer
compose-format-redo = Rehacer
compose-format-font = Fuente
compose-format-size = Tamaño
compose-format-strikethrough = Tachado
compose-format-color = Color del texto
compose-format-align = Alinear
compose-format-outdent = Reducir sangría
compose-format-indent = Aumentar sangría
compose-font-sans = Sans Serif
compose-font-serif = Serif
compose-font-fixed = Ancho fijo
compose-font-wide = Ancha
compose-font-narrow = Estrecha
compose-size-small = Pequeño
compose-size-normal = Normal
compose-size-large = Grande
compose-size-huge = Enorme
compose-color-background = Color de fondo
compose-color-text = Color del texto
compose-color-default = Color predeterminado
compose-align-left = Alinear a la izquierda
compose-align-center = Centrar
compose-align-right = Alinear a la derecha
compose-editor-link-go = Ir al enlace:
compose-editor-link-change = Cambiar
compose-editor-link-remove = Quitar
compose-image-small = Pequeño
compose-image-fit = Mejor ajuste
compose-image-original = Tamaño original
compose-image-full = Ancho completo
compose-image-beside = Junto al texto
compose-image-inline = En el texto
compose-image-alt = Texto alternativo
compose-image-alt-edit = Editar texto alternativo
compose-image-alt-placeholder = Describe la imagen para quien no pueda verla
compose-image-remove = Quitar
compose-forgot-attachment = Escribiste «{ $word }», pero no hay nada adjunto. ¿Querías adjuntar archivos?
compose-send-anyway = Enviar de todos modos
compose-attachment-words = adjunto, adjunta, adjuntos, adjuntas, archivo adjunto, te adjunto
compose-answer-reply = Responder
compose-answer-reply-all = Responder a todos
compose-answer-forward = Reenviar
compose-answer-tip = Responder, responder a todos o reenviar
