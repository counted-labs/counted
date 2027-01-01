# Español. Completo salvo los textos legales (legal-, terms-, privacy-), que solo existen en inglés
# y francés y recurren a en.ftl mensaje a mensaje.

### Common

loading = Cargando…
cancel = Cancelar
discard-title = ¿Descartar los cambios?
discard-message = Lo que has escrito se perderá.
discard = Descartar
retry = Reintentar
delete = Eliminar
back = Volver
language = Idioma
theme = Tema
theme-light = Claro
theme-dark = Oscuro
theme-system = Sistema
theme-hint-device = Guardado solo en este dispositivo.
theme-hint-system = Sigue la apariencia de este dispositivo.

### Navigation

nav-main = Navegación principal
nav-projects = Proyectos
nav-charts = Estadísticas
nav-settings = Ajustes
nav-personal = Personal
nav-friends-requests = { $count ->
    [one] { $count } solicitud
   *[other] { $count } solicitudes
}
nav-friends-codes = { $count ->
    [one] { $count } código por verificar
   *[other] { $count } códigos por verificar
}
settings-waiting = por terminar
dock-notice-title = La barra inferior cambia
dock-notice-personal = Pestaña Personal
dock-notice-friends = Pestaña Amigos
dock-notice-charts = Arriba en Proyectos y en cada proyecto
dock-notice-settings = Arriba a la derecha en Proyectos

### Connectivity

offline-banner = Sin conexión
offline-pending =
    { $count ->
        [one] { $count } pendiente
       *[other] { $count } pendientes
    }

sync-conflict-edit = Conflicto: no se pudo editar «{ $name }» (elemento eliminado). Omitido.
sync-conflict-other = Conflicto: la operación sobre «{ $name }» falló (elemento eliminado). Omitida.
sync-error = Error de sincronización: { $reason }
sync-held = El cambio en «{ $name }» no se pudo enviar. Se queda en este dispositivo.
sync-held-unnamed = Un cambio no se pudo enviar. Se queda en este dispositivo.
sync-storage-full = El almacenamiento de este dispositivo está lleno: la sincronización se ha detenido. Tus cambios se quedan aquí y se enviarán más tarde.
queue-not-saved = No se pudo guardar este cambio en este dispositivo. No se ha cambiado nada.
unsent-title = Cambios sin enviar
unsent-row-hint = Estos cambios no se pueden enviar desde este dispositivo por ahora. Se quedan aquí hasta que se puedan enviar o hasta que los descartes.
unsent-body = Toca un cambio para descartarlo.
unsent-body-choice = Toca un cambio para verlo o descartarlo.
unsent-unnamed = Cambio sin nombre
unsent-discard-title = ¿Descartar este cambio?
unsent-discard-message = Se borrará de este dispositivo y nunca se enviará.
unsent-discard-failed = No se ha podido descartar este cambio: el almacenamiento de este dispositivo está lleno.
choice-toast = Tu cambio en «{ $name }» no se pudo enviar: espera tu elección.
choice-toast-unnamed = Un cambio no se pudo enviar: espera tu elección.
choice-badge = Te toca elegir
choice-unsent-waiting = Esperando tu elección
choice-unsent-discard-only = Solo se puede descartar
choice-kind-edit = Cambio en un gasto
choice-kind-delete = Eliminación de un gasto
choice-kind-add = Nuevo gasto
choice-kind-project = Cambio en el proyecto
choice-conflict-title = ¿Qué quieres conservar?
choice-conflict-body = Lo mismo se cambió en el proyecto antes de que se pudiera enviar tu cambio. Para cada parte, elige qué conservas. Mientras tanto, tu cambio se queda en este dispositivo.
choice-part-money = Importe y reparto
choice-part-project = Nombre y descripción
choice-part-newer = Esta parte no se puede mostrar aquí. Actualiza la app para elegir.
choice-theirs = Ahora en el proyecto
choice-theirs-by = Cambiado por { $name }
choice-mine = Tu cambio
choice-keep-mine = Conservar el mío
choice-keep-theirs = Conservar lo del proyecto
choice-keep-theirs-hint = Tu cambio en esta parte se descartará.
choice-pick-each = Elige qué conservas para cada parte.
choice-apply = Aplicar mi elección
choice-discard-mine = Descartar mi cambio
choice-changed-again = Este gasto se ha vuelto a cambiar en el proyecto desde tu elección. Elige de nuevo.
choice-gone-title = Este gasto se ha eliminado
choice-gone-body = Se eliminó antes de que se pudiera enviar tu cambio, y seguirá eliminado. Si todavía lo necesitas, copia lo que introdujiste o añade un gasto nuevo.
choice-gone-new-title = No se pudo añadir este gasto
choice-gone-new-body = El proyecto se eliminó o ya no formas parte de él. Si todavía necesitas el gasto, copia lo que introdujiste.
choice-gone-project-title = Este proyecto se ha eliminado
choice-gone-project-body = Se eliminó antes de que se pudiera enviar tu cambio, y seguirá eliminado. Este es el proyecto tal como lo vio este dispositivo, con tu cambio.
choice-entered = Lo que introdujiste
choice-copy-all = Copiarlo todo
choice-copy-value = Copiar este valor
choice-discard = Descartar este cambio
choice-remove-title = Este gasto se ha modificado
choice-remove-body = Se modificó en el proyecto antes de que se pudiera enviar tu eliminación. Este es el gasto tal como está ahora.
choice-remove-keep = Conservar el gasto
choice-remove-anyway = Eliminar de todos modos
choice-remove-confirm-title = ¿Eliminar este gasto?
choice-remove-confirm-body = Esta eliminación espera tu confirmación. Este es el gasto tal como está ahora.
choice-move-body = Se modificó en el proyecto antes de que se pudiera enviar tu traslado. No se ha movido nada. Este es el gasto tal como está ahora. Si lo mueves de todos modos, ese cambio se perderá.
choice-move-cancel = Cancelar el traslado
choice-move-anyway = Mover de todos modos
choice-moved-body = Se copió en «{ $project }» y luego se modificó aquí antes de quitarlo de este proyecto. Por ahora está en los dos proyectos. Este es el de este proyecto tal como está ahora. Si lo mueves de todos modos, ese cambio se perderá.
choice-part-status = Estado
choice-on-device = En este dispositivo
choice-on-device-body = Este cambio espera tu confirmación. Para cada parte, elige qué conservas. Mientras tanto, tu cambio se queda en este dispositivo.
choice-unreadable-expense = Ahora mismo no se puede comprobar este gasto. Inténtalo de nuevo cuando tengas conexión.
choice-unreadable-project = Ahora mismo no se puede comprobar este proyecto. Inténtalo de nuevo cuando tengas conexión.
choice-nothing-left = No quedaba nada que descartar: este cambio ya se envió o se descartó.

### Errors

error-network = No se puede contactar con el servidor. Comprueba tu conexión a internet.
error-rate-limited = El servidor está ocupado. Vuelve a intentarlo en un momento.
error-generic = Se ha producido un error. Inténtalo de nuevo.

error-invalid-email = Esta dirección de correo no es válida.
error-invalid-password = Esta contraseña no es válida.
error-password-too-short = La contraseña debe tener al menos 12 caracteres.
error-client-outdated = Esta versión de la aplicación está obsoleta. Actualízala para iniciar sesión.
error-invalid-link = Este enlace no es válido.
error-batch-too-large = Demasiados elementos a la vez.
error-payers-required = Selecciona al menos una persona que pagó.
error-debtors-required = Selecciona al menos una persona que debe.
error-duplicate-participant = Un participante aparece dos veces en el mismo lado.
error-participant-not-in-project = Ese participante no forma parte de este proyecto.
error-too-many-participants = Demasiados participantes para un solo gasto.
error-invalid-credentials = Correo o contraseña incorrectos.
error-unauthenticated = Inicia sesión para hacer eso.
error-email-not-verified = Tu dirección de correo aún no está verificada.
error-claim-proof-invalid = Este dispositivo no tiene la clave del proyecto, así que no puede reclamar un participante. Vuelve a abrir el enlace compartido.
error-project-not-found = Este proyecto ya no existe.
error-expense-not-found = Este gasto ya no existe.
error-storage-full = El almacenamiento está lleno: no se pudo guardar la clave de este proyecto en este dispositivo. Conserva su enlace para compartir.
error-user-not-found = Este participante ya no existe.
error-tricount-not-found = Tricount no encontrado, o su API devolvió un error.
error-too-many-members = Este proyecto ha alcanzado su límite de participantes.
error-user-has-payments = Este participante tiene gastos en el proyecto y no se puede eliminar.
error-resend-cooldown = Espera 60 segundos antes de pedir otro correo.

### Auth

field-email = Correo electrónico
field-email-placeholder = tu@ejemplo.es
field-password = Contraseña
field-name = Nombre
field-name-placeholder = Juan Pérez

login-title = Iniciar sesión
login-submit = Iniciar sesión
login-submitting = Iniciando sesión…
login-password-placeholder = Tu contraseña
login-no-account = ¿Aún no tienes cuenta?
login-unverified = Tu correo aún no está verificado. Revisa tu bandeja de entrada o vuelve a enviar el enlace.
login-maybe-unverified = ¿Acabas de registrarte? Verifica primero tu dirección con el enlace que te enviamos, o vuelve a enviarlo.
login-resend = Reenviar el enlace de verificación
login-resending = Enviando…
login-resend-sent = Correo enviado. Revisa tu bandeja de entrada.

register-submit = Crear una cuenta
register-submitting = Creando…
register-have-account = ¿Ya tienes cuenta?
register-password-placeholder = Mínimo 12 caracteres
register-password-warning = Apunta tu contraseña: nunca la vemos y no podemos devolvértela.
register-check-email-title = Revisa tu correo
register-email-sent = Correo enviado
register-email-sent-hint = Haz clic en el enlace de tu bandeja de entrada para activar tu cuenta.
register-not-received-prefix = ¿No te ha llegado? Revisa el spam o
register-sign-in-link = inicia sesión
register-not-received-suffix = para reenviar el enlace.
register-terms-prefix = Al crear una cuenta aceptas las
register-terms-link = condiciones de uso
register-terms-and = y nuestra
register-privacy-link = política de privacidad
register-invited-title = Una solicitud para compartir te espera
register-invited-body = Crea tu cuenta con la dirección que recibió la invitación: la solicitud aparecerá ahí.
register-email-from-link = Rellenado desde el enlace: comprueba que es tu dirección.
register-perks-title = Con una cuenta
register-perk-friends = Tus amigos te añaden con tu dirección
register-perk-payment = Comparte tus datos de pago con un toque
register-continue-without = Continuar sin cuenta
register-continue-without-hint = La solicitud te espera 30 días: crea una cuenta con esta dirección cuando quieras.

settings-title = Ajustes
settings-preferences = Preferencias
settings-preferences-local = Se guardan en este dispositivo.
settings-preferences-synced = Sincronizadas con tu cuenta, cifradas.
settings-anonymous-title = No has iniciado sesión
settings-upsell-title = Tus proyectos, en todos tus dispositivos
settings-upsell-free = Gratis

account-logout = Cerrar sesión
account-logging-out = Cerrando sesión…
account-delete-title = Eliminar mi cuenta
account-delete-confirm-title = Eliminar la cuenta
account-delete-confirm-message = Tu cuenta, tus sesiones y tu lista de proyectos se eliminarán de forma permanente. Sin tu contraseña, los datos cifrados de un proyecto compartido dejarán de ser legibles para ti. Esta acción no se puede deshacer.
erase-device-title = ¿Borrar este dispositivo?
erase-device-body = Se borrarán los proyectos, sus claves y la caché de este dispositivo, y después se cerrará tu sesión. Tus proyectos siguen en tu cuenta: vuelve a iniciar sesión para recuperarlos.
erase-device-checking = Comprobando que tus proyectos están en tu cuenta…
erase-device-pending = Cambios pendientes de enviar: { $count }. Vuelve a conectarte y luego inténtalo de nuevo.
erase-device-pending-unsent = Cambios que no se pueden enviar: { $count }. Descártalos en «Cambios sin enviar» y luego inténtalo de nuevo.
erase-device-unreachable = No se pudo comprobar que tus proyectos están en tu cuenta. Revisa tu conexión y luego inténtalo de nuevo.
erase-device-at-risk = Estos proyectos no están en tu cuenta y se perderán. Para conservarlos, cancela y copia antes su enlace:
erase-device-unconfirmed = Un proyecto creado en este dispositivo no ha sido confirmado por el servidor. Si existe, solo este dispositivo tiene su clave y, al borrar, se pierde para siempre.
erase-device-unconfirmed-other-account = Se creó con otra cuenta: para conservarlo, inicia sesión primero con esa cuenta.
erase-device-unfinished = La protección no ha terminado: una vez borrado, este dispositivo ya no podrá terminarla.
erase-device-confirm = Borrar y cerrar sesión
erase-device-confirm-anyway = Borrar de todos modos
erase-device-erasing = Borrando…

settings-payment-methods = Datos de pago
payment-method-kind = Método
payment-method-kind-other = Otro
payment-method-label = Nombre
payment-method-label-placeholder = Cuenta principal
payment-method-value = Datos
payment-method-value-placeholder = IBAN, número de teléfono, usuario…
payment-method-add = Añadir
payment-method-deleted = Método de pago eliminado.
payment-method-value-required = Rellena los datos de cada método de pago, o elimínalo.
payment-method-label-required = Ponle un nombre a tu método personalizado.
payment-method-too-long = Es demasiado largo: acórtalo.
payment-method-invalid-characters = Quita los saltos de línea o los caracteres invisibles.
payment-method-limit = Puedes guardar hasta { $max } métodos de pago.
payment-methods-saved = Datos de pago guardados.
payment-methods-offline = Necesitas estar en línea para guardar tus datos de pago.
payment-methods-stale = Tus datos de pago se modificaron en otro dispositivo. Se han vuelto a cargar - inténtalo de nuevo.
payment-methods-key-missing = Vuelve a iniciar sesión para gestionar tus datos de pago.

verify-email-checking = Verificando tu correo…
verify-email-welcome = Correo verificado. ¡Bienvenido a Counted!
verify-email-request-waiting = Correo verificado. Una solicitud para compartir te espera.
verify-email-back-to-login = Volver al inicio de sesión
verify-email-intro = Introduce tu contraseña para confirmar que esta dirección es tuya.
verify-email-submit = Verificar mi dirección
verify-email-link-damaged = Este enlace parece incompleto. Ábrelo de nuevo desde el correo o cópialo entero en tu navegador.
verify-email-link-dead = Este enlace ya no funciona. Puede que haya caducado (los enlaces duran 24 horas) o que lo haya sustituido un registro más reciente. Abre el correo más reciente o pide un enlace nuevo abajo.
verify-email-new-link = Recibir un enlace nuevo

### Project status

project-archive = Archivar
project-sheet-invite = Invitar
project-sheet-recurring = Recurrentes
project-sheet-edit = Editar proyecto
project-sheet-close = Cerrar proyecto
project-sheet-archive = Archivar proyecto
project-sheet-reopen = Reabrir proyecto
project-sheet-unarchive = Desarchivar proyecto
project-sheet-leave = Salir del proyecto

### Dates

date-long = { $day } de { $month } de { $year }

month-1 = enero
month-2 = febrero
month-3 = marzo
month-4 = abril
month-5 = mayo
month-6 = junio
month-7 = julio
month-8 = agosto
month-9 = septiembre
month-10 = octubre
month-11 = noviembre
month-12 = diciembre

month-short-1 = Ene
month-short-2 = Feb
month-short-3 = Mar
month-short-4 = Abr
month-short-5 = May
month-short-6 = Jun
month-short-7 = Jul
month-short-8 = Ago
month-short-9 = Sep
month-short-10 = Oct
month-short-11 = Nov
month-short-12 = Dic

### Actions

add = Añadir
create = Crear
creating = Creando…
edit = Editar
duplicate = Duplicar
leave = Salir
close = Cerrar
paste = Pegar
join = Unirse
import = Importar
importing = Importando…
field-description = Descripción
field-optional = Opcional

### Projects

projects-filter-active = Activos
projects-filter-all = Todos
projects-count-label = Proyectos
projects-empty = Sin proyectos
projects-offline-banner = Datos sin conexión: vuelve a conectarte para actualizar.
demo-banner = Proyecto de demostración - solo lectura.
demo-start-own = Crear mi proyecto
demo-badge = Demo
demo-bar = Tus cambios desaparecen al cerrar esta pestaña.
demo-leave = Empezar de verdad
demo-preparing = Preparando tu demo…
demo-failed = No se ha podido preparar la demo.
demo-sign-in-blocked = El inicio de sesión está desactivado en la demo. Sal de ella para iniciar sesión o crear una cuenta; tus propios proyectos no se tocan.
projects-no-local-data = Sin datos locales
projects-no-local-data-hint = Inicia sesión para cargar tus proyectos por primera vez.
projects-add = Añadir un proyecto
projects-create = Crear un proyecto
projects-personal-expense = Gasto personal
personal-expense-banner = Añadido a Mis gastos
personal-create-signup = Crear una cuenta
personal-default-name = Mis gastos
personal-start-line = Cifrados en tus dispositivos.
personal-start-action = Crear Mis gastos
my-spending-prev-month = Mes anterior
my-spending-next-month = Mes siguiente
my-spending-spent = Has gastado
my-spending-groups = Grupos
my-spending-income = Ingresos
my-spending-balance = Saldo del mes
my-spending-unconverted = Las partes en otra moneda quedan fuera hasta que se conozca un tipo de cambio.
my-spending-empty = Nada este mes
my-spending-empty-hint = Añade un gasto con +. Tus partes en los grupos aparecerán aquí automáticamente.
my-spending-share-of = de { $amount }
my-spending-uncounted = no contado
payer-you = ti
expense-received-by = recibido por
counted-switch = Contar en Mis gastos
counted-switch-on = Activado: tu parte se suma a Mis gastos
counted-switch-off = Desactivado: tu parte no aparece en Mis gastos
counted-groups = Grupos contados
counted-groups-intro = Tu parte en estos grupos se suma a Mis gastos y a los presupuestos.
counted-groups-converted = { $from }, convertido a { $to }
counted-groups-encrypted = Esta elección se cifra con tu cuenta y te sigue en tus dispositivos.
counted-groups-empty = Todavía no hay ningún grupo en este dispositivo.
counted-save-failed = No se pudo guardar esta elección. Inténtalo de nuevo.
budget-left = Quedan { $amount }
budget-over = Excedido en { $amount }
budget-empty = Ningún presupuesto
budget-define = Definir un presupuesto
budget-sheet-title = Presupuesto
budget-average = Media últimos 3 meses: { $amount }
budget-month = Presupuesto mensual
budget-per-day = unos { $amount } al día
budget-month-start = El mes empieza el día
off-budget = Fuera del presupuesto
off-budget-undo = Volver al presupuesto
budget-rollover = Pasar lo que sobra al mes siguiente
carry-spent = { $amount } contabilizados
month-day = { $day } { $month }
budget-upcoming = Próximos
budget-by-category = Por categoría
budget-ceilings =
    { $count ->
        [0] Sin tope
        [one] { $count } tope
        [many] { $count } topes
       *[other] { $count } topes
    }
my-spending-groups-read = { $read } de { $total } grupos incluidos
budget-for = Presupuesto { $category }
budget-alert = Avisarme al 80 %
budget-alert-hint = Calculado en este dispositivo
budget-invalid = Importe no válido para { $category }.
budget-offline = Los presupuestos solo se guardan con conexión. Vuelve a conectarte e inténtalo de nuevo.
budget-alert-near = { $category }: { $percent } % del presupuesto del mes
budget-alert-over = { $category }: presupuesto del mes superado
budget-total-near = { $percent } % del presupuesto del mes
budget-total-over = Presupuesto del mes superado
my-spending-search-summary =
    { $count ->
        [one] { $count } resultado
       *[other] { $count } resultados
    } · { $total } · personal y grupos, todos los meses
projects-join = Unirse a un proyecto
projects-import-tricount = Importar desde Tricount
project-actions = Acciones del proyecto

status-ongoing = En curso
status-closed = Cerrado
status-archived = Archivado

nav-help = Ayuda
nav-privacy = Política de privacidad
nav-terms = Condiciones de uso
nav-legal = Aviso legal

leave-project-title = ¿Salir del proyecto?
leave-project-message = Perderás el acceso desde este dispositivo. Si no queda ningún miembro, el proyecto y todos sus gastos se eliminarán definitivamente.
leave-project-unsent = Cambios pendientes de enviar: { $count }. Salir del proyecto los borra de este dispositivo.

add-project-title = Nuevo proyecto
add-project-name-label = Nombre del proyecto
add-project-name-placeholder = Mi viaje, Piso 2024…
add-project-participants = Participantes
add-project-offline = No puedes crear un proyecto sin conexión. Vuelve a conectarte e inténtalo de nuevo.
add-project-name-required = El proyecto necesita un nombre.
add-project-recovered = Un proyecto que creaste antes, «{ $name }», se acaba de recuperar. Revísalo antes de crear otro.
project-still-confirming = Un proyecto que acabas de crear aún se está confirmando. Vuelve a intentarlo en dos minutos.

join-link-label = Enlace para compartir
join-link-hint = El enlace contiene la clave de descifrado: cópialo entero.
join-invalid-link = Ese enlace no es válido. Pega el enlace completo, incluida la parte después del #.
join-wrong-project = Ese enlace corresponde a otro proyecto.

import-tricount-link-label = Enlace o clave de Tricount
import-tricount-key-required = Introduce un enlace o una clave de Tricount.
import-tricount-unimportable = No se importó nada: este Tricount tiene miembros con cuenta de Tricount o importes que no cuadran (entradas afectadas: { $count }).
projects-import = Importar un proyecto
import-from-tricount = Desde Tricount
import-from-file = Desde un archivo .json
import-paste = Pegar desde el portapapeles
import-privacy = Se lee en este dispositivo. Cada gasto se cifra antes de enviarse: el servidor no puede leerlo.
import-no-file = ¿Aún no tienes archivo?
import-copy-prompt = Copiar las instrucciones para un asistente de IA
import-guide = Guía del formato (en inglés)
import-assistant-hint = Pega las instrucciones en la conversación y luego tus gastos. El asistente lo lee todo: si prefieres, sustituye los nombres por iniciales.
import-prompt-copied = Instrucciones copiadas
import-check-title = Revisar la importación
import-new-project = { $currency } · proyecto nuevo
import-export-copy = { $currency } · copia de una exportación de Counted
import-participants = { $count ->
    [one] 1 participante
   *[other] { $count } participantes
}
import-balances = Saldos tras la importación · { $count ->
    [one] 1 participante
   *[other] { $count } participantes
}
import-see-all = Ver los otros { $count }
import-count-expense = { $count ->
    [one] 1 gasto
   *[other] { $count } gastos
}
import-count-transfer = { $count ->
    [one] 1 transferencia
   *[other] { $count } transferencias
}
import-count-gain = { $count ->
    [one] 1 ingreso
   *[other] { $count } ingresos
}
import-no-entries = Ningún gasto
import-period = Del { $from } al { $to }
import-converted = Convertidos desde { $currencies }
import-inferred-categories = { $count ->
    [one] 1 gasto recibirá una categoría según su nombre.
   *[other] { $count } gastos recibirán una categoría según su nombre.
}
import-cents-adjusted = { $count ->
    [one] 1 reparto se ajustó en un céntimo.
   *[other] { $count } repartos se ajustaron en un céntimo.
}
import-legacy-negatives = { $count ->
    [one] 1 entrada mantiene un importe negativo, tal como lo escribía una versión antigua de Counted.
   *[other] { $count } entradas mantienen un importe negativo, tal como las escribía una versión antigua de Counted.
}
import-export-lost = No se trasladan: los gastos recurrentes (se conservan los ya creados), las categorías personalizadas o renombradas, el emoji y los presupuestos, quién reclamó cada participante, quién añadió cada gasto. El servidor no puede leer la copia, solo suponer que repite un proyecto existente.
import-removed-unknown = Esta exportación viene de una versión antigua: los participantes eliminados vuelven como participantes.
import-compare = Compáralo con tus propias cuentas. Counted comprueba que cada gasto cuadre, pero no puede saber si un importe se leyó mal.
import-clear-clipboard = Borrar el portapapeles tras importar
import-clear-clipboard-hint = Solo se borra el elemento copiado, no el historial del teclado.
import-clipboard-not-cleared = No se pudo borrar el portapapeles.
import-confirm = Importar el proyecto
import-confirm-empty = Crear el proyecto
import-sending-title = Importando
import-sent-count = Entradas enviadas: { $sent } / { $total }
import-sending-hint = Los gastos se cifran en este dispositivo antes de enviarse. Mantén Counted abierto hasta el final.
import-failed-title = La importación falló
import-failed-count = { $count ->
    [one] 1 problema.
   *[other] { $count } problemas.
} No se creó nada. Corrígelo y vuelve a intentarlo.
import-entry = Entrada { $number }
import-entry-named = Entrada { $number } «{ $name }»
import-field-line = { $field }: { $message }
import-more-problems = y { $count } más
import-copy-problems = Copiar los problemas
import-copy-problems-hint = Si un asistente de IA escribió el archivo, pégalos en la misma conversación: sabrá corregirlo. Si no, envíaselos a quien te dio el archivo.
import-problems-copied = Problemas copiados
import-pick-again = Elegir otro archivo
import-paste-again = Pegar de nuevo
import-pick-file = Elegir un archivo
import-field-project = Proyecto
import-field-participants = Participantes
import-field-name = Nombre
import-field-date = Fecha
import-field-amount = Importe
import-field-paid-by = Pagado por
import-field-split = Para quién
import-field-type = Tipo
import-field-currency = Moneda
import-field-rate = Tipo de cambio
import-field-category = Categoría
import-field-description = Nota
import-problem-unknown-field = campo desconocido «{ $key }»
import-problem-unknown-field-unnamed = un nombre de campo no forma parte del formato
import-problem-missing-field = falta el campo «{ $key }»
import-problem-null-field = «{ $key }» es null
import-problem-duplicate-key = «{ $key }» aparece dos veces en el mismo objeto
import-problem-wrong-shape = este valor tiene un tipo incorrecto
import-problem-shape-paid-by = debe ser un nombre o un objeto de nombres e importes
import-problem-shape-split = debe ser una lista de nombres, {"{"}"amounts": ...{"}"} o {"{"}"parts": ...{"}"}
import-problem-not-a-participant = «{ $name }» no es un participante
import-problem-appears-twice = «{ $name }» aparece dos veces
import-problem-twins = «{ $first }» y «{ $second }» pueden confundirse
import-problem-hidden = contiene un carácter invisible ({ $char })
import-problem-too-many-marks = demasiados acentos en una misma letra
import-problem-empty = está vacío
import-problem-too-long = más de { $max } caracteres
import-problem-not-positive = debe ser un número positivo
import-problem-amount-out-of-range = el importe está fuera de rango
import-problem-too-many-decimals = más de dos decimales
import-problem-bad-date = «{ $value }» debe escribirse AAAA-MM-DD
import-problem-date-out-of-range = { $value } está fuera de rango
import-problem-sum-mismatch = el total ({ $total }) no coincide con el importe ({ $expected })
import-problem-bad-parts = las partes deben ser números positivos
import-problem-transfer-needs-split = una transferencia necesita un «split»
import-problem-sends-and-receives = «{ $name }» envía y recibe a la vez esta transferencia
import-problem-currency-needs-rate = «currency» necesita un «rate»
import-problem-same-currency = «{ $code }» es la moneda del proyecto
import-problem-unknown-currency = moneda desconocida «{ $code }»
import-problem-bad-rate = el tipo de cambio debe ser un número positivo
import-problem-converted-out-of-range = el importe convertido está fuera de rango
import-problem-conversion-mismatch = el importe no coincide con el importe de origen multiplicado por el tipo de cambio
import-problem-unknown-category = categoría desconocida «{ $id }»
import-problem-unknown-type = tipo desconocido «{ $value }»
import-problem-too-many-entries = demasiadas entradas: { $count }, como máximo 5000
import-problem-too-many-people = { $count } personas, como máximo 100
import-problem-no-people = ningún participante
import-problem-file-total = las entradas suman más de 10.000.000.000.000
import-problem-row-unreadable = no se pudo leer en la exportación: vuelve a exportar el proyecto desde un dispositivo donde se abra
import-refused-too-large = El archivo o el texto copiado supera los 5 MB. Divídelo en dos proyectos.
import-refused-not-text = No es texto. Vuelve a guardarlo como archivo .json.
import-refused-no-code = El portapapeles no contiene ningún código de importación. Copia la respuesta completa del asistente y toca «Pegar de nuevo».
import-refused-prompt = El portapapeles contiene las instrucciones, no la respuesta del asistente. Pega las instrucciones en la conversación con tu asistente, añade tus gastos, copia su respuesta completa y toca «Pegar de nuevo».
import-refused-problem-list = El portapapeles contiene la lista de problemas. Pégala en la conversación del asistente y copia su respuesta corregida.
import-refused-tricount = El portapapeles contiene un enlace de Tricount. Usa «Desde Tricount».
import-refused-cut-off = La respuesta parece cortada. Pide al asistente un archivo .json en lugar de texto.
import-refused-malformed = El texto está mal formado en la línea { $line }, columna { $column }. Suele faltar una coma o unas comillas. Vuelve a pedirle el archivo al asistente.
import-refused-too-complex = El texto está demasiado anidado o es demasiado largo en la línea { $line }, columna { $column }.
import-refused-not-counted = No es un archivo de importación de Counted.
import-refused-newer-version = Este archivo viene de una versión más reciente: actualiza Counted.
import-refused-unreadable = No se pudo leer el archivo. Vuelve a guardarlo como archivo .json.
import-clipboard-empty = El portapapeles no contiene texto. Vuelve a copiar la respuesta. Una contraseña copiada desde un gestor de contraseñas nunca se lee.
import-clipboard-denied = Counted no pudo leer el portapapeles. Permite pegar cuando se te pida, o elige un archivo.
import-clipboard-denied-ios = Counted no pudo leer el portapapeles. Permítelo en Ajustes > Counted > Pegar de otras apps, o elige un archivo.
import-clipboard-blocked-web = Counted no pudo leer el portapapeles. Permite el portapapeles en los ajustes de este sitio, o elige un archivo.
import-unfinished = Importación sin terminar. Los saldos estarán incompletos hasta que acabe.
import-resume = Reanudar
import-resume-wrong-file = Este no es el archivo con el que empezó esta importación. Elige de nuevo el mismo archivo o copia el mismo texto.
import-resume-tricount-changed = Este Tricount ha cambiado desde que empezó la importación. Sal del proyecto e impórtalo de nuevo.
import-elsewhere = Importación en curso en otro dispositivo. Los saldos estarán incompletos hasta que acabe. Vuelve a abrir el proyecto más tarde.
import-finish-anyway = Terminar igualmente
import-finish-anyway-warning = Puede que falten entradas. El proyecto mostrará los saldos de lo que se importó.

### Expenses

save = Guardar
saving = Guardando…
adding = Añadiendo…
link-copied = Enlace copiado
missing-encryption-key = Falta la clave de cifrado.
missing-encryption-key-title = Falta la clave de cifrado
missing-encryption-key-hint = El enlace que has usado no lleva la clave necesaria para descifrar este proyecto. Usa el enlace completo que compartió quien lo creó.
project-locked-hint = Este dispositivo no tiene la clave de este proyecto. Abre su enlace para desbloquearlo.
expenses-unreadable = Algunas entradas no se pueden leer en este dispositivo y no cuentan en los totales. Actualiza la app para verlas.
project-unlock = Desbloquear
project-no-local-data-hint = Inicia sesión para cargar los datos de este proyecto por primera vez.
project-gone-hint = Se eliminó cuando su último miembro salió. El enlace ya no funciona, aunque vuelvas a abrirlo.

expense-add = Añadir un gasto
transfer-add = Añadir una transferencia
expense-edit-title = Editar el gasto
expense-category = Categoría
expense-delete-title = Eliminar el gasto
expense-delete-message = «{ $name }» se eliminará definitivamente. Esta acción no se puede deshacer.
expense-inconsistent-amounts = Importes incoherentes
expenses-empty = Sin gastos

expense-type-expense = Gasto
expense-type-transfer = Transferencia
expense-type-gain = Ingreso
expense-type-group = Tipo
expense-paid-by = pagado por
expense-sent-by = enviado por

expense-name-required = El nombre es obligatorio.
expense-amount-not-positive = El importe debe ser mayor que 0.
expense-amount-unclear = Importe poco claro. Revisa el que está en rojo.
expense-no-payer = Selecciona al menos una persona que pagó.
expense-no-debtor = Selecciona al menos una persona que debe.
expense-invalid-date = Esa fecha no es válida.
expense-payers-mismatch = Los pagadores suman { $sum }, que no coincide con el importe del gasto ({ $total }).
expense-debtors-mismatch = Los deudores suman { $sum }, que no coincide con el importe del gasto ({ $total }).

participants-none = Nadie
participants-everyone = Todos ({ $count })
participants-some = { $count } de { $total }
participants-select-all = Seleccionar todo
participants-remaining = Faltan { $amount }
participants-over-by = Sobran { $amount }
participants-who-paid = ¿Quién pagó?
participants-who-received = ¿Quién recibió?
participants-who-transfers = ¿Quién transfiere?
participants-who-receives = ¿Quién recibe?
participants-for-whom = ¿Para quién?

stats-total-expenses = Total de gastos
stats-my-expenses = Mis gastos

tab-expenses = Gastos
tab-balance = Balance
tab-reimbursements = Saldar cuentas
balance-gets-back = Recupera
balance-owes = Debe
balance-settled = Al día
reimbursements-empty-hint = Aquí aparecerán sugerencias de pago cuando las cuentas no cuadren
reimbursement-owes = { $debtor } debe a { $creditor }

user-selection-title = ¿Qué participante eres?
user-selection-hint = Elige tu nombre en la lista.
user-selection-required = Selecciona un participante.

edit-project-deferred-new-members = añadir participantes nuevos
edit-project-deferred-removals = eliminar participantes
edit-project-offline-deferred = Sin conexión: { $items } se aplicará cuando vuelvas a conectarte.

export-failed = Error al exportar: { $reason }

history-expense-added = Gasto añadido: { $name }
history-expense-edited = Gasto editado: { $name }
history-expense-deleted = Gasto eliminado: { $name }
move-expense = Mover a un proyecto
move-expense-title = Mover a…
move-current = Actual
move-converted = { $currency }, convertido al tipo del mes
move-note-personal = Elegirás quién pagó y para quién en el siguiente paso. El gasto saldrá de Mis gastos.
move-note-group = El gasto saldrá de { $project } para todos sus miembros y se recalculará el balance del grupo. Elegirás quién pagó y para quién en el siguiente paso.
move-banner = De { $from } a { $to }
move-submit = Mover
move-done = Gasto movido a { $project }
history-expense-moved = Gasto movido a otro proyecto: { $name }
personal-badge = Personal
move-members =
    { $count ->
        [one] { $count } miembro
       *[other] { $count } miembros
    }
history-project-edited = Proyecto editado: { $name }
history-name-changed = Nombre: «{ $from }» → «{ $to }»
history-description-added = Descripción añadida: «{ $value }»
history-description-removed = Descripción eliminada: «{ $value }»
history-description-changed = Descripción: «{ $from }» → «{ $to }»

### Sweep

field-amount = Importe
expense-name-placeholder = Restaurante, compra…
name-suggestions = Sugerencias
expense-actions = Acciones del gasto
expense-your-share = Tu parte
expense-your-share-value = Tu parte: { $amount } { $currency }
expense-share-percent = { $percent } %
expense-added-by = Añadido por { $name } el { $date }
expense-inconsistent-detail = Importes incoherentes: { $paid } pagado, { $owed } debido, para un gasto de { $total }. Edita el gasto para corregirlo.
missing-access-key = Falta la clave de acceso. Abre este proyecto desde su enlace para compartir.
filter-all = Todo
filter-my-payments = Mis pagos
filter-my-debts = Lo que debo
expense-filter-group = Filtro
expenses-search = Buscar gastos
expenses-no-match = Ningún gasto coincide.
expenses-search-open = Buscar
expenses-search-clear = Borrar la búsqueda
expenses-search-summary =
    { $count ->
        [one] { $count } resultado
       *[other] { $count } resultados
    } · { $total } · todos los meses
participants-shares-for = Partes de { $name }
participants-amount-for = Importe de { $name }
participants-unfix = Desbloquea el importe de { $name }
reimbursement-add = Añadir un pago
project-forget = Quitar de mi lista
project-history-title = Historial
history-kind-add = Añadido
history-kind-delete = Eliminado
history-kind-edit = Editado
export = Exportar
export-json = Exportar JSON
export-csv = Exportar CSV
share-link = Compartir
copy-link = Copiar enlace
in-app-browser = Continúa en tu navegador: esta aplicación puede perder el proyecto.
copy-link-failed = No se pudo copiar el enlace
open-in-app = Abrir en la aplicación
not-found-title = Página no encontrada
not-found-back = Volver a los proyectos

### Charts

charts-period = Periodo
period-all = Todo
period-month = Mes
period-3months = 3 meses
period-year = Año
period-custom = Pers.
charts-tab-categories = Categorías
charts-tab-trends = Tendencias
charts-total-spent = Total gastado
charts-avg-per-person = Media por persona
charts-expense-count =
    { $count ->
        [one] { $count } gasto
       *[other] { $count } gastos
    }
charts-nothing-to-show = Nada que mostrar
charts-my-share-skipped =
    { $count ->
        [one] 1 proyecto no se cuenta - no has elegido participante, o sus datos no se han cargado.
       *[other] { $count } proyectos no se cuentan - no has elegido participante, o sus datos no se han cargado.
    }

### Categories

category-food = Comida
category-transport = Transporte
category-accommodation = Alojamiento
category-leisure = Ocio
category-shopping = Compras
category-services = Servicios
category-parties-gifts = Fiestas y regalos
category-other = Otros
categories-manage = Gestionar categorías
categories-title = Categorías
categories-yours = Tus categorías
categories-builtin = Predeterminadas
categories-add = Añadir una categoría
categories-in-parent = en { $parent }
categories-renamed-from = renombrada · originalmente { $name }
categories-hidden-hint = oculta · sus gastos van a { $other }
categories-always-shown = siempre visible
categories-hidden = Oculta
categories-new = Nueva categoría
categories-edit = Editar categoría
categories-parent = Cuenta en
categories-parent-hint = En las estadísticas de todos tus proyectos, { $name } cuenta en { $parent }.
categories-create = Crear
categories-hide = Ocultar esta categoría
categories-hide-hint = Sus gastos aparecen en { $other } para todos los miembros.
categories-delete-title = ¿Eliminar «{ $name }»?
categories-delete-body = Los gastos afectados ({ $count }) vuelven a { $parent }. No se elimina ningún gasto.
categories-delete-body-unknown = Sus gastos vuelven a { $parent }. No se elimina ningún gasto.
categories-delete-warning = La categoría desaparece para todos los miembros del proyecto.
categories-summary-created = Creadas: { $count }
categories-summary-renamed = Renombradas: { $count }
categories-summary-hidden = Ocultas: { $count }
categories-summary-default = Sin categorías propias
categories-offline = Gestionar categorías requiere conexión. Vuelve a conectarte e inténtalo de nuevo.
categories-error-too-many = Un proyecto tiene como máximo 20 categorías propias.
categories-error-full = Este proyecto ha alcanzado su límite de categorías.
categories-error-name = Ponle un nombre a la categoría.
categories-error-missing = Esta categoría ha cambiado mientras tanto. Cierra e inténtalo de nuevo.
history-category-created = Categoría creada: { $name }
history-category-edited = Categoría editada: { $name }
history-category-deleted = Categoría eliminada: { $name }
default-shares-title = Reparto por defecto
default-shares-caption = Partes por defecto al añadir un gasto
default-shares-less = Una parte menos para { $name }
default-shares-more = Una parte más para { $name }
default-shares-count =
    { $count ->
        [one] { $count } parte
       *[other] { $count } partes
    }
history-empty = Sin eventos
not-found-hint = Esta página no existe o se ha movido.
payers-title-paid-by = Pagado por
payers-title-sender = Emisor
payers-title-received-by = Recibido por
gain-rule-notice = A partir de ahora, quien recibe un ingreso debe a los demás su parte. Los saldos de este grupo han cambiado y un grupo saldado puede volver a mostrar deudas: sáldalas con una transferencia.
gain-rule-notice-dismiss = Entendido
debtors-title-debtors = Deudores
debtors-title-recipients = Destinatarios
debtors-title-beneficiaries = Beneficiarios
debtors-title-for = Para
debtors-title-recipient = Destinatario
expense-split-between = repartido entre { $count }
expense-people =
    { $count ->
        [one] { $count } persona
       *[other] { $count } personas
    }

### Welcome

welcome-title = Tus cuentas solo te incumben a ti.
welcome-subtitle = Reparte gastos entre amigos.
welcome-note = Gratis. Sin necesidad de cuenta. Sin anuncios.
welcome-link-title = Un enlace, y todos participan.
welcome-link-body = Nadie tiene que crear una cuenta.
welcome-link-account = ¿Una cuenta? Nunca obligatoria. Sirve para recuperar tus proyectos en otro dispositivo, invitar a tus amigos desde la app y compartir tus datos de pago.
welcome-demo-project = Fin de semana en Lyon
welcome-private-title = Nadie puede leer tus cuentas. Ni siquiera nosotros.
welcome-private-body = Nombres, importes, proyectos: todo se cifra en tu dispositivo. Solo tú tienes la clave.
welcome-private-names = Nombres
welcome-private-amounts = Importes
welcome-private-projects = Proyectos
welcome-scan-title = Hazle una foto al recibo.
welcome-scan-body = El importe, la fecha y la categoría se rellenan solos. Todo ocurre en tu teléfono. La foto no se guarda.
welcome-eu-title = 100 % europeo
welcome-no-ads = Cero anuncios
welcome-no-trackers = Cero rastreadores
welcome-step = Paso { $current } de { $total }
welcome-next = Siguiente
welcome-skip = Omitir
welcome-start = Empezar
welcome-how-it-works = ¿Cómo funciona exactamente?

### Help

help-intro = ¿Una duda frecuente? Toca para desplegar la respuesta.
help-create-project-q = ¿Cómo creo un proyecto?
help-create-project-a = Desde la pantalla de inicio, toca el botón + de abajo. Dale un nombre al proyecto, elige la moneda y listo.
help-add-participants-q = ¿Cómo añado participantes?
help-add-participants-a = Abre el proyecto y añade participantes desde la lista de miembros. Cada participante puede pagar o deber en un gasto.
help-share-project-q = ¿Cómo comparto un proyecto?
help-share-project-a = Comparte la URL del proyecto (la de la barra de direcciones). Cualquiera con el enlace puede ver y editar el proyecto.
help-add-expense-q = ¿Cómo añado un gasto?
help-add-expense-a = Dentro de un proyecto, toca +, introduce el importe e indica quién pagó y entre quiénes se reparte. También puedes elegir una fecha distinta de hoy.
help-types-q = ¿Qué diferencia hay entre gasto, transferencia e ingreso?
help-types-expense = - una compra hecha por una persona y repartida entre varias.
help-types-transfer = - una devolución de una persona a otra, sin reparto.
help-types-gain = - dinero recibido (una devolución, un regalo) que pertenece a varias personas: quien lo recibió debe a los demás su parte.
help-gain-filter-q = ¿Dónde encuentro un ingreso en los filtros?
help-gain-filter-a = Un ingreso que recibiste está en «Lo que debo»: debes a los demás su parte. Un ingreso en el que tienes parte está en «Mis pagos».
help-past-date-q = ¿Puedo poner a un gasto una fecha pasada?
help-past-date-a = Sí, el campo de fecha es libre. La fecha de creación del registro se guarda aparte.
help-who-owes-q = ¿Cómo calcula Counted quién debe qué?
help-who-owes-a = Counted calcula el saldo neto de cada participante (lo que adelantó menos lo que debe) y propone la serie de transferencias más corta para saldar todas las cuentas.
help-minimal-transfers-q = ¿Por qué el número de transferencias sugeridas es mínimo?
help-minimal-transfers-a = El algoritmo empareja primero los saldos que se compensan exactamente y luego recorre el resto del mayor acreedor al mayor deudor. Resultado: menos transferencias para saldarlo todo.
help-import-tricount-q = ¿Cómo importo un proyecto desde Tricount?
help-import-tricount-a = Desde la pantalla de inicio, toca el botón «+» de abajo y luego
help-import-tricount-b = Pega el enlace para compartir del Tricount que quieras importar.
help-import-json-q = ¿Cómo importo gastos desde otra app o una hoja de cálculo?
help-import-json-a = Counted lee un archivo JSON en su formato de importación, y un asistente de IA puede escribirlo a partir de casi cualquier cosa. Toca «+», luego «Importar un proyecto» y «Copiar las instrucciones para un asistente de IA», o elige un archivo que ya tengas.
help-encryption-q = ¿Están cifrados mis datos?
help-encryption-a = Sí. Counted combina dos garantías:
help-encryption-e2ee-term = Cifrado de extremo a extremo
help-encryption-e2ee-def = - todo lo que va entre tú y el servidor viaja cifrado.
help-encryption-zero-term = Cero acceso
help-encryption-zero-def = - tú cifras los datos antes de enviarlos y el servidor solo guarda texto cifrado. No tenemos forma de leerlo.
help-encryption-see = Para más detalles, consulta la
help-forgot-password-q = ¿Qué pasa si olvido mi contraseña?
help-forgot-password-warning = Nadie puede recuperarla por ti.
help-forgot-password-a = Tu contraseña protege tus claves de cifrado y nunca se nos envía: nadie, ni siquiera nosotros, puede descifrar tus proyectos por ti. Guárdala bien, idealmente en un gestor de contraseñas.
help-forgot-password-recovery = Tu clave de recuperación, creada en Ajustes, te permite elegir una contraseña nueva y recuperarlo todo. Sin clave de recuperación, olvidar la contraseña borra tus preferencias, tus datos de pago y los códigos de tus amigos.
help-archive-delete-q = ¿Cómo archivo o elimino un proyecto?
help-archive-delete-a = Desde la pantalla del proyecto, abre el menú y elige
help-archive-delete-b = para ocultarlo sin perderlo. Un proyecto solo se elimina definitivamente cuando lo abandona su último miembro.
help-delete-account-q = ¿Cómo elimino mi cuenta?
help-delete-account-a = Abre los Ajustes y usa «Eliminar mi cuenta». Es inmediato y no se puede deshacer.
help-contact = ¿Otra duda? Escríbenos a

# Receipt scanning (mobile only)
expense-scan = Escanear un recibo
scan-in-progress = Leyendo el recibo…
scan-error-capture = No se pudo tomar esa foto. Inténtalo de nuevo o introduce el gasto a mano.
scan-error-unreadable = No hay nada legible en ese recibo. Introduce el gasto a mano.
scan-check-amount = Comprueba el total: no estaba impreso con claridad.
scan-take-photo = Tomar una foto
scan-choose-photo = Elegir una foto

update-required-title = Actualización necesaria
update-required-body = Esta versión de Counted es demasiado antigua para comunicarse con el servidor. Actualízala para seguir usando la aplicación.
update-required-button = Actualizar

### Common (añadidos)

confirm = Confirmar
copy = Copiar
field-date = Fecha
date-today = Hoy
date-yesterday = Ayer

### Errors (amigos)

error-identity-taken = Otra cuenta ya ha reclamado a este participante.
error-self-friend-request = No puedes añadirte a ti mismo como amigo.
error-not-a-friend = Solo puedes invitar a personas de tu lista de amigos.
error-friend-has-no-key = Este amigo aún no ha abierto la última versión de la aplicación. Pídele que inicie sesión una vez y vuelve a intentarlo.
error-friend-request-not-found = Esta solicitud de amistad ya no existe.
error-invitation-not-found = Esta invitación ya no existe.
error-too-many-friend-requests = Demasiadas solicitudes de amistad por ahora. Inténtalo mañana.
error-too-many-invitations = Demasiadas invitaciones pendientes.
error-invalid-kdf-salt = La configuración de cifrado no es válida. Actualiza la aplicación e inténtalo de nuevo.
error-mixed-project-batch = Esos participantes no están todos en el mismo proyecto.
error-invalid-payload = Esta versión de la aplicación envió datos que el servidor no acepta. Actualízala e inténtalo de nuevo.
error-invalid-public-key = Tu clave de cifrado no es válida. Actualiza la aplicación e inténtalo de nuevo.
error-display-name-stale = Tu nombre se ha cambiado en otro dispositivo. Vuelve a intentarlo.
error-payment-methods-stale = Tus datos de pago se han cambiado en otro dispositivo. Recarga e inténtalo de nuevo.

### Payment methods (compartir)

payment-method-copy = Copiar { $name }
payment-method-copied = Copiado.
payment-method-copy-failed = No se pudo copiar: selecciona el texto y cópialo a mano.

### Expenses (moneda, importe)

expense-category-auto = Auto · { $emoji }
emoji-picker-label = Emoji
emoji-none = Sin emoji
expense-currency = Moneda del importe
amount-op-add = Más
amount-op-subtract = Menos
amount-op-multiply = Multiplicar
amount-op-divide = Dividir
amount-op-equals = Igual
amount-op-done = Listo
expense-rate = Tipo de cambio (opcional)
expense-rate-hint = Déjalo vacío para usar el tipo de la Comisión Europea (InforEuro) de { $month }: 1 { $from } = { $rate } { $to }.
expense-rate-invalid = Introduce un tipo de cambio mayor que 0.
expense-rate-unavailable = No hay tipo automático disponible: introdúcelo a mano.
expenses-show-more = Mostrar más ({ $count } restantes)
expense-converted-from = Pagado { $amount } { $from } · 1 { $from } = { $rate } { $to }
project-currency = Moneda
project-currency-locked = La moneda se fija al crear el proyecto.
currency-search = Buscar una moneda
project-gone-title = Este proyecto ya no existe
participants-by-shares = Por partes
split-amounts = Importes

### Reimbursements

reimbursements-empty-title = ¡Cuentas saldadas!
reimbursement-record = Saldar
settlement-recorded = Pago registrado.
reimbursement-pay-with = Pagar
reimbursement-pay-shared-by-title = Compartido por { $name }
reimbursement-pay-check-recipient = Comprueba el nombre del destinatario que muestra tu aplicación antes de enviar.
reimbursement-pay-title = Pagar a { $name }
reimbursements-mine-title = Debes
reimbursements-others-title = Otros reembolsos

### Identity

identity-claimed = Vinculado a una cuenta
identity-claimed-by = Cuenta de { $name }
identity-taken-repick = Otra cuenta ha reclamado al participante que usabas. Elige otro.
participant-gone-repick = El participante que usabas se ha eliminado de este proyecto. Elige otro.

### Edit project

edit-project-title = Editar el proyecto
edit-project-new-badge = nuevo

### Charts (añadidos)

charts-project = Proyecto
charts-all-projects = Todos los proyectos
charts-date-from = Desde
charts-date-to = Hasta
charts-total = Total
charts-tab-people = Personas
charts-tab-projects = Proyectos
charts-scope = Gastos de quién
charts-scope-group = Grupo
charts-scope-me = Yo
charts-currency = Moneda
charts-my-share = Mi parte
charts-share-of-total = { $pct } % de { $total }
charts-i-paid = He pagado
charts-paid-more = { $amount } más que mi parte
charts-paid-less = { $amount } menos que mi parte
charts-paid-even = Justo mi parte
charts-part-title = Tu parte de cada categoría
charts-part-desc = En gris lo que gastó el grupo, en color lo que consumiste tú.
charts-breakdown-title = Desglose por categoría
charts-breakdown-desc = Toca una porción o una fila para ver sus gastos.
charts-of-total = { $amount } de { $total }
charts-show-all = Ver todo ({ $count })
charts-show-less = Ver menos
charts-spend-title = Gastos en el tiempo
charts-group-by = Agrupar por
bucket-day = Día
bucket-week = Semana
bucket-month = Mes
charts-avg = media
charts-cat-title-day = { $category }, día a día
charts-cat-title-week = { $category }, semana a semana
charts-cat-title-month = { $category }, mes a mes
charts-cat-desc = Elige una categoría para seguirla en el tiempo.
charts-running-title = Total acumulado
charts-running-desc = Desde el { $date }.
charts-avg-per-day = { $amount } / día de media
charts-avg-per-week = { $amount } / semana de media
charts-avg-per-month = { $amount } / mes de media
charts-people-title = Quién sostuvo al grupo
charts-people-desc = Lo que pagó cada persona, junto a lo que consumió.
charts-paid = Pagado
charts-fair-share = Parte justa
charts-you = (tú)
charts-net-more = pagó más
charts-net-less = pagó menos
charts-balance-title = Tu saldo en el tiempo
charts-balance-desc = Por encima de la línea el grupo te debe. Por debajo, tú debes al grupo.
charts-owed = Te deben
charts-owe = Debes
charts-projects-title = Tu parte, por proyecto
charts-projects-desc = Los totales se separan por moneda.
history-by = Por { $name }

### Notifications

notifications-label = Notificaciones
notifications-title = Notificaciones
notifications-empty = Nada nuevo
notifications-reminder = Debes { $amount } en { $project }

### Friends

friends-title = Amigos
friends-signedout-title = Invita a tus amigos sin enlace
friends-add-title = Añadir un amigo
friends-add-from-project = Añadir como amigo
friends-status-friend = Amigos
friends-status-sent = Enviada
friends-request-sent = Solicitud enviada
friends-no-account-key = Vuelve a iniciar sesión para gestionar tus amigos en este dispositivo.
friends-incoming-title = Solicitudes
friends-accept = Aceptar
friends-decline = Rechazar
friends-list-title = Mis amigos
friends-remove = Quitar
friends-remove-confirm-title = Quitar amigo
friends-remove-confirm-message = { $email } dejará de estar en tus amigos, y tú en los suyos. Cualquiera de los dos podrá enviar una nueva solicitud más tarde.
friends-no-key = Aún no está listo
friends-key-mismatch = El servidor envió para tu cuenta una clave pública que no coincide con tu clave privada. Tu código de seguridad está oculto y las invitaciones están desactivadas en este dispositivo: puede que alguien esté manipulando el servidor.
keypair-mismatch = Las claves que el servidor envió para tu cuenta no coinciden con las de este dispositivo. Las invitaciones y los cambios de clave están desactivados aquí hasta que coincidan: puede que alguien esté manipulando el servidor.
friends-outgoing-title = Enviadas
friends-notify = Avisar por mensaje
friends-notify-message = Me paso a Counted para nuestras cuentas compartidas. Registro gratuito en https://counted.fr con la dirección { $email }: mi solicitud de amistad espera allí.
friends-notify-copied = Mensaje copiado
friends-notify-copy-failed = No se pudo copiar el mensaje
guests-hint-later = Más tarde
invite-friends-title = Invitar amigos
invite-friends-hint = La clave del proyecto se cifra para cada amigo en este dispositivo. El servidor nunca la ve.
invite-friends-empty = Aún no hay amigos a los que invitar.
invite-friends-button = Invitar
invite-sent = { $count ->
    [one] Invitación enviada
   *[other] { $count } invitaciones enviadas
}
invitation-badge = Invitación
invitation-to = Unirse a «{ $name }»
invitation-to-unnamed = Unirse a un proyecto
invitation-unreadable = Esta invitación no se puede abrir en este dispositivo
invitation-from = De { $email }
invitation-accept = Unirse
invitation-decline = Rechazar

# Participants in the create and edit modals, and the "who are you?" picker - see
# docs/plans/friends.md §11.
participants-you-badge = Tú
participants-others = Otros participantes
participants-removed = Retirados
participant-restore = Restaurar
participants-duplicate = «{ $name }» ya está en la lista.
participants-input-label = Añadir un amigo o escribir un nombre
participants-input-placeholder = Un amigo o cualquier nombre
participants-suggest-friend = Amigo · entra como «{ $name }», recibe una invitación
participants-suggest-not-ready = Amigo · aún no está listo
participants-suggest-guest = Añadir «{ $text }»
participants-suggest-guest-sub = Invitado
participants-friends = Tus amigos
participants-all-friends = Todos los amigos
participants-invite-badge = Invitar
participants-guest-badge = Invitado
participants-rename = Renombrar a { $name }
participants-remove = Quitar a { $name }
participants-rename-label = Nuevo nombre
participants-rename-save = Guardar el nombre
participants-rename-hint = El nombre que todos ven en este proyecto. La invitación sigue yendo a { $email }.
participants-invited-badge = Invitado
participants-invited-sub = { $email } · aún no aceptada
participants-invited-pending = Invitación aún no aceptada
participants-unlinked = No vinculado a ninguna cuenta
add-project-create-invite = Crear e invitar a { $count }
edit-project-save-invite = Guardar e invitar a { $count }
edit-project-you-are = En este proyecto eres { $name }
edit-project-no-identity = Aún no has elegido quién eres
edit-project-switch = Cambiar
edit-project-choose = Elegir
invite-failed = No se pudieron enviar estas invitaciones: { $emails }
invite-waiting = Estos amigos tienen que abrir Counted una vez antes de poder ser invitados: { $emails }
key-offer-title = ¿Abrir { $name }?
key-offer-body = Has recibido un nuevo acceso a este proyecto. Acéptalo si viene de alguien que conoces.
key-offer-use = Abrir
invite-again = Invitar de nuevo
friend-picker-title = Añadir amigos
user-selection-invited-hint = { $email } te ha invitado a «{ $project }».
user-selection-suggested = Sugerido
user-selection-suggested-sub = { $email } te añadió con este nombre
user-selection-confirm-as = Soy { $name }
user-selection-missing = ¿No está tu nombre? Pide a un participante que te añada en los ajustes del proyecto.

## Gastos recurrentes

repeat-label = Repetir
repeat-none = No se repite
repeat-weekly = Cada semana
repeat-biweekly = Cada 2 semanas
repeat-monthly = Cada mes
repeat-quarterly = Cada 3 meses
repeat-yearly = Cada año
repeat-every-weeks = Cada { $count } semanas
repeat-every-months = Cada { $count } meses
repeat-every-years = Cada { $count } años
repeat-custom = Personalizado…
repeat-every = Cada
repeat-unit-weeks = semanas
repeat-unit-months = meses
repeat-unit-years = años
repeat-on-weekday = el { $weekday }
repeat-on-day = el día { $day }
repeat-on-day-month = el { $day } de { $month }
repeat-month-end = En los meses más cortos cae el último día.
repeat-ends = Termina
repeat-ends-never = Nunca
repeat-ends-on = En una fecha
repeat-ends-after = Tras
repeat-fewer = Menos
repeat-more = Más
repeat-last-on = el último el { $date }
repeat-variable = El importe cambia cada vez
repeat-variable-hint = Cada uno se añade con el último importe y marcado como «por confirmar».
repeat-done = Listo
repeat-no-end = Sin fin
repeat-until = Hasta el { $date }
repeat-occurrences = Repeticiones: { $count }
repeat-offline = Necesita conexión. El gasto se puede añadir igualmente.
repeat-foreign = Se repite por { $amount } { $currency }, convertido una vez al cambio de hoy. Se te avisará si el cambio varía más de un 5 %.
repeat-backfill = Empieza en el pasado. Gastos añadidos ahora: { $count }.
add-and-repeat = Añadir y repetir
weekday-1 = lunes
weekday-2 = martes
weekday-3 = miércoles
weekday-4 = jueves
weekday-5 = viernes
weekday-6 = sábado
weekday-7 = domingo
recurring-title = Gastos recurrentes
recurring-strip = Gastos recurrentes: { $count }
recurring-next = Próximo: { $name }, { $date }
recurring-to-confirm = Por confirmar: { $count }
recurring-per-month = Al mes, aprox.
recurring-your-share = Tu parte
recurring-active = Activos
recurring-paused = En pausa
recurring-finished = Terminados
recurring-paid-by = pagado por { $name }
recurring-next-on = Próximo el { $date }
recurring-progress = { $done } de { $total }
recurring-rate-badge = Cambio movido un { $percent } %
recurring-empty = Aún no se repite nada. Elige «Repetir» al añadir un gasto: alquiler, suscripciones, facturas.
recurring-next-ones = Próximos
recurring-added-so-far = Añadidos hasta ahora
recurring-set-up-by = Creado por
recurring-pause = Pausar
recurring-resume = Reanudar
recurring-stop = Dejar de repetir
recurring-stop-title = ¿Dejar de repetir «{ $name }»?
recurring-stop-message = Ya no se repetirá. Los gastos ya añadidos se mantienen.
recurring-resume-title = ¿Reanudar «{ $name }»?
recurring-resume-message = Próximo el { $date }. Las fechas perdidas durante la pausa no se añaden.
recurring-edit-title = Editar gasto recurrente
recurring-edit-banner = Los cambios se aplican desde el { $date }. Los gastos ya añadidos se quedan como están.
recurring-next-on-label = Próximo el
recurring-next-too-early = La próxima fecha debe ser posterior al último gasto ya añadido.
recurring-use-stop = Para terminarlo, usa «Dejar de repetir» en el gasto recurrente.
recurring-drift = El cambio de { $currency } se ha movido un { $percent } % desde que se creó. Cada uno se sigue añadiendo por { $amount } { $project_currency } (1 { $currency } = { $rate }). Al cambio de hoy serían { $today_amount } { $project_currency }.
recurring-use-rate = Usar el cambio de hoy
recurring-keep = Mantener { $amount } { $currency }
recurring-added = Gastos recurrentes añadidos: { $count }
recurring-blocks-removal = { $name } aún no se puede quitar: forma parte de { $rules }. Quita a { $name } de ellos o detenlos y vuelve a guardar.
history-recurring-added = Añadido automáticamente: { $name } ({ $date })
history-recurring-created = Gasto recurrente creado: { $name }
history-recurring-edited = Gasto recurrente editado: { $name }
history-recurring-paused = Gasto recurrente pausado: { $name }
history-recurring-resumed = Gasto recurrente reanudado: { $name }
history-recurring-stopped = Gasto recurrente detenido: { $name }
occurrence-recurring = Gasto recurrente
occurrence-auto = Añadido automáticamente por un gasto recurrente.
occurrence-auto-next = Añadido automáticamente por un gasto recurrente. Próximo el { $date }.
occurrence-auto-stopped = Añadido automáticamente por un gasto recurrente que ya se ha detenido.
occurrence-manage = Gestionar
estimate-badge = Por confirmar
planned-badge = Previsto
catch-up-add = Añadir { $day }
evening-reminder-offer = ¿Un recordatorio a las { $time }?
evening-reminder-no = No, gracias
evening-reminder-yes = Sí
evening-reminder-title = Recordatorio nocturno
evening-reminder-time = Hora del recordatorio
evening-reminder-text = ¿Algún gasto hoy?
category-parts-title = Varias categorías
category-parts-single = Solo una
category-parts-add = Categoría
category-parts-too-much = Las categorías suman el importe total o más.
category-parts-row = { $category } · { $count } categorías
wallets-title = Tarjetas y cuentas
wallets-unspecified = Sin especificar
wallets-groups = Grupos
wallets-error-too-many = Ocho como máximo: archiva una primero.
wallet-sheet-title = Tarjeta o cuenta
wallet-deferred = Cargo diferido
wallet-debit-day = Cargo el día
wallet-debit-on = Se cargará el { $day } de { $month }
wallet-paid-with = Pagado con
wallet-archive = Archivar
wallets-offline = Gestionar tarjetas y cuentas requiere conexión. Vuelve a conectarte e inténtalo de nuevo.
wallets-error-name = Ponle un nombre.
wallets-error-missing = Esto ha cambiado mientras tanto. Cierra e inténtalo de nuevo.
history-wallet-added = Tarjeta o cuenta añadida: { $name }
history-wallet-edited = Tarjeta o cuenta modificada: { $name }
history-wallet-archived = Tarjeta o cuenta archivada: { $name }
expense-pending = Pendiente
estimate-title = Importe por confirmar.
estimate-body = Añadido con el importe anterior. Introduce el real cuando lo tengas.
estimate-confirm = Confirmar importe
apply-to = Aplicar a
apply-this-only = Solo este gasto
apply-and-next = Este y los siguientes
apply-and-next-hint = El gasto recurrente cambia a partir del { $date }
apply-rule-failed = El gasto se ha guardado, pero el gasto recurrente no se ha modificado.
occurrence-delete-message = «{ $name }» del { $date } se eliminará definitivamente. Se sigue repitiendo y esta fecha no volverá.
occurrence-delete-one = Eliminar solo este
occurrence-delete-stop = Eliminar y dejar de repetir
error-recurring-clock = El reloj de este dispositivo va adelantado. Revisa la fecha y la hora.
error-recurring-not-found = Este gasto recurrente ya no existe.
error-recurring-stale = Alguien ha modificado este gasto recurrente mientras tanto. Se ha recargado: revísalo y vuelve a guardar.
error-too-many-recurring = Este proyecto ya tiene 50 gastos recurrentes. Detén uno que ya no necesites para añadir otro.
error-user-in-recurring = Este participante forma parte de un gasto recurrente. Quítalo de él o detenlo primero.

home-owed-to-you = Te deben
home-you-owe = Debes
home-details-show = Ver detalle
home-details-hide = Ocultar detalle
home-all-settled = Todo saldado
home-pay = Pagar
home-remind = Recordar
home-remind-message = Pequeño recordatorio: quedan reembolsos pendientes en { $project }.
home-remind-sent = Recordatorio enviado
home-row-owed = te deben
home-row-owe = debes
home-row-settled = Al día
home-row-quits = Estás al día
home-row-pending =
    { $count ->
        [one] { $count } reembolso pendiente
       *[other] { $count } reembolsos pendientes
    }
home-totals-partial = Sin los proyectos sin tipo de cambio
error-account-key-changed = La clave de tu cuenta cambió en otro dispositivo. Vuelve a iniciar sesión para continuar.
settings-security = Seguridad
settings-change-password-hint = Tus proyectos y tus datos se quedan como están. Se cierra la sesión en tus otros dispositivos.
change-password-title = Cambia tu contraseña
change-password-current = Contraseña actual
change-password-new = Nueva contraseña
change-password-confirm = Confirma la nueva contraseña
change-password-mismatch = Las dos contraseñas nuevas no coinciden.
change-password-submit = Cambiar la contraseña
change-password-submitting = Cambiando…
change-password-done = Contraseña cambiada. Se cerró la sesión en tus otros dispositivos.
error-rotation-incomplete = Tu cuenta cambió mientras se hacía esto. Vuelve a intentarlo.
error-key-lifecycle-unavailable = Aún no está disponible: primero todos necesitan la última versión de la app.
compromised-title = Cambiar contraseña y claves
compromised-body = Se reemplazan tu contraseña y las claves de tu cuenta, y se cierra la sesión en los demás dispositivos. Tus amigos verán que tu código de seguridad cambia: compáralo de nuevo con ellos.
compromised-switch = Puede que mi contraseña esté comprometida
compromised-switch-hint = También reemplaza las claves de tu cuenta.
compromised-recovery-note = Recibirás una nueva clave de recuperación.
compromised-submit = Reemplazar contraseña y claves
compromised-done = Contraseña y claves de la cuenta reemplazadas. Pide a tus amigos que comparen tu nuevo código de seguridad.
friends-code-matches = El código coincide
friends-code-trusted = Código confirmado.
settings-recovery-key = Clave de recuperación
settings-recovery-key-pending = Una clave nueva la reemplaza el { $when }. ¿No fuiste tú? Cancélala con tu clave actual.
settings-recovery-key-pending-new = Tu nueva clave entra en vigor el { $when }.
recovery-key-cancel-replacement = Cancelar la clave nueva
recovery-key-title = Tu clave de recuperación
recovery-key-body = Apúntala o guárdala donde solo tú puedas acceder. Counted no puede volver a mostrarla ni recuperarla por ti.
recovery-key-copy = Copiar
recovery-key-copied = Copiada
recovery-key-save = Guardar como archivo
recovery-key-print = Imprimir
recovery-key-next = Continuar
recovery-key-confirm-last = Para comprobar que copiaste bien la clave, escribe sus últimos 4 caracteres.
recovery-key-confirm-mismatch = Los caracteres no coinciden. Revísalos y vuelve a intentarlo.
recovery-key-password-body = Escribe tu contraseña para guardar la clave en tu cuenta.
recovery-key-submit = Guardar la clave
recovery-key-done = Clave de recuperación guardada.
recovery-key-replacement-done = Clave nueva guardada. Reemplaza la actual en 72 horas; hasta entonces la actual sigue funcionando.
recovery-key-field = Clave de recuperación
recovery-key-file-intro = Clave de recuperación de Counted
recovery-key-cancel-done = La clave nueva se ha cancelado.
recovery-check-body = Escribe o pega tu clave de recuperación una vez.
recovery-check-open-file = Abrir archivo
recovery-check-done = Hecho
compromised-new-key = Guarda ahora tu nueva clave de recuperación: reemplaza la antigua.
pending-reset-title = Restablecimiento solicitado
pending-reset-body = Se aplica el { $when }. ¿No fuiste tú? Cancélalo con tu contraseña.
pending-reset-cancel = Cancelar el restablecimiento
pending-reset-cancelled = El restablecimiento se ha cancelado.
undelivered-notice-title = Correo de seguridad no enviado
undelivered-password-changed = Se cambió tu contraseña
undelivered-recovery-key-set = Clave de recuperación creada
undelivered-recovery-key-replacement = Nueva clave de recuperación solicitada
undelivered-reset-requested = Restablecimiento de la cuenta solicitado
undelivered-reset-cancelled = Restablecimiento cancelado
undelivered-account-recovered = Cuenta recuperada
undelivered-reset-undone = Cuenta restaurada
undelivered-account-disabled = Cuenta desactivada
login-forgot = ¿Olvidaste la contraseña?
forgot-title = Has olvidado tu contraseña
forgot-body = Escribe tu correo. Si tiene una cuenta, te enviamos un enlace para elegir una nueva contraseña.
forgot-submit = Enviar el enlace
forgot-sent = Si esta dirección tiene una cuenta, el enlace va de camino. Caduca en 24 horas.
reset-title = Recupera tu cuenta
reset-with-key-body = Escribe tu clave de recuperación y una nueva contraseña: todo vuelve como estaba.
reset-submit-key = Recuperar mi cuenta
reset-no-key = No tengo mi clave de recuperación
reset-without-key-title = Restablecer sin la clave de recuperación
reset-without-key-body = Tu cuenta empieza de nuevo con una contraseña nueva en 72 horas. Tus proyectos vuelven desde tus dispositivos y los enlaces compartidos; tus preferencias, datos de pago y códigos de amigos, no. Hasta entonces tu contraseña actual sigue funcionando y puede cancelar el reinicio.
reset-name = Tu nombre
reset-submit-request = Restablecer mi cuenta
reset-requested = Hecho. Tu nueva contraseña funciona a partir del { $when }. Hasta entonces la actual sigue funcionando y puede cancelarlo.
reset-pending-already = Ya hay un restablecimiento pendiente hasta el { $when }. Una nueva solicitud reinicia las 72 horas.
recovered-done = Has recuperado tu cuenta. Se cerró la sesión en tus otros dispositivos.
session-ended = Tu sesión ha terminado. Inicia sesión de nuevo: tus proyectos siguen aquí.
login-reset-undoable = Esta contraseña fue reemplazada por un restablecimiento en los últimos 30 días. Si no lo pediste, deshazlo: tu cuenta vuelve como estaba.
login-undo-reset = Deshacer el restablecimiento
reset-undone = Se ha deshecho el restablecimiento. Tu cuenta vuelve a estar como antes.
error-reset-pending = Esta contraseña nueva funciona cuando se aplique el restablecimiento, 72 horas después de pedirlo.
error-reset-blocks-key-change = Hay un restablecimiento pendiente en esta cuenta. Este cambio vuelve a funcionar cuando se aplique o se cancele.
error-account-disabled = Esta cuenta se eliminó poco después de un restablecimiento y está pendiente de borrarse. La contraseña anterior todavía puede deshacerlo.
error-deletion-held = Hay un restablecimiento o cambio de clave pendiente. Para eliminar ahora, introduce la clave de recuperación que tenías antes.
error-recovery-key-invalid = Esta clave de recuperación no abre esta cuenta.
error-recovery-key-held = Esta clave nueva aún no está activa.
error-project-key-required = Este proyecto necesita su clave. Vuelve a abrirlo desde su enlace compartido.
names-or = { $first } o { $last }
participants-admin-badge = Admin
edit-project-succession = Si el proyecto se queda sin admin, pasa a serlo el miembro con cuenta que lleve más tiempo en él.
member-sheet-account = Miembro con cuenta
member-actions = Acciones para { $name }
member-make-admin = Hacer admin
member-make-admin-hint = Podrá cambiar la clave del proyecto y quitar a alguien.
member-made-admin = { $name } ahora es admin.
group-security = Seguridad del proyecto
group-security-admin = Seguridad del proyecto · eres admin
group-rotate = Cambiar la clave del proyecto
group-rotate-hint = Si el enlace del proyecto se ha filtrado: quienes tengan el enlace antiguo perderán el acceso al proyecto.
group-remove = Quitar a alguien del proyecto
group-remove-hint = Le quita el acceso y cambia la clave a la vez.
group-admins-only = Solo para admins.
group-admins-only-account = Solo para admins, que tienen cuenta.
group-ask-admin = Pregunta a { $names }, admin del proyecto.
group-ask-admins = Pregunta a { $names }, que administran el proyecto.
group-ask-an-admin = Pregunta a alguien que administre el proyecto.
group-with-account = Con cuenta
group-free = Gratis
group-sign-in-hint = { $names }, que administra el proyecto, podrá darte el rol después.
group-sign-in-hint-any = Alguien que administre el proyecto podrá darte el rol después.
group-no-admin = Este proyecto no tiene admin, así que su clave no puede cambiar.
group-hide = Ocultar a alguien
group-hide-hint = Oculta a la persona de las listas sin quitarle el acceso: el enlace y la clave siguen valiendo.
group-recreate-hint = Este proyecto no tiene admin. Para quitar a alguien, crea un proyecto nuevo.
group-recreate = Crear un proyecto nuevo
group-no-admin-yet = Este proyecto aún no tiene admin.
group-creator-hint = Solo tú puedes ser admin de este proyecto, creando una cuenta.
group-creator-elsewhere-hint = Solo la persona que creó el proyecto puede ser su admin, creando una cuenta. Si no, crea un proyecto nuevo para quitar a alguien.
member-revoke-admin = Quitar el rol de admin
member-revoke-admin-hint = Ya no podrá cambiar la clave del proyecto ni quitar a nadie.
member-revoked-admin = { $name } ya no es admin.
member-step-down = Dejar de ser admin
member-step-down-hint = Ya no podrás cambiar la clave del proyecto ni quitar a nadie.
member-stepped-down = Ya no eres admin.
member-remove = Quitar del proyecto
member-remove-hint = Cambia la clave del proyecto: { $name } ya no podrá leer nada nuevo.
member-hide = Ocultar de las listas
error-user-not-admin = Este miembro no es admin.
error-creator-proof-invalid = Este dispositivo no creó este proyecto.
error-project-has-admin = Este proyecto ya tiene admin.
error-stale-rev = Esto se ha modificado en otro dispositivo mientras tanto. Vuelve a intentarlo.
error-rev-required = Para guardar este cambio necesitas una versión más reciente de la aplicación. Actualiza la aplicación.
participants-reloaded = Alguien ha modificado los participantes mientras tanto. Se han recargado: revísalos y vuelve a guardar.
participants-reload-unreadable = Algunos participantes no se pueden leer en este dispositivo, así que los cambios en los participantes no se han guardado. Vuelve a abrir el proyecto.
error-not-project-admin = Solo quienes administran el proyecto pueden hacer esto.
error-user-not-claimed = Esta persona no tiene cuenta, así que no puede ser admin.
error-project-key-rotated = La clave del proyecto ha cambiado. Pide el enlace nuevo a un miembro.
error-project-rotating = Se está cambiando la clave del proyecto. Vuelve a intentarlo en un momento.
error-rotation-expired = Este cambio de clave tardó demasiado y se canceló. Empieza de nuevo.
error-rotation-rows-changed = El proyecto cambió durante el cambio de clave. Empieza de nuevo.
project-rotated-title = Ya no tienes acceso a este proyecto
project-rotated-body = Se ha cambiado la clave de este proyecto. Pide el enlace nuevo a quien lo administra.
store-locked-title = Tus datos guardados están bloqueados
store-locked-body = Counted no pudo abrir los datos guardados en este móvil. Desbloquea tu móvil y vuelve a intentarlo.
store-lost-title = Este móvil ha perdido la clave de sus datos
store-lost-body = Counted ya no puede abrir los datos guardados en este móvil. Restablécelo para empezar de nuevo: los proyectos guardados en tu cuenta vuelven al iniciar sesión.
store-retry = Reintentar
store-reset = Restablecer este móvil
store-reset-warning = Los proyectos que no estén guardados en una cuenta se perderán para siempre.
store-reset-confirm = Restablecer y perderlos
store-memory-title = Este teléfono no puede proteger tus datos
store-memory-body = Counted no guarda nada en él. Inicia sesión cada vez que abras la aplicación y tendrás tus proyectos.
set-aside-title = Proyectos que faltaban encontrados: { $count }
set-aside-delete-title = ¿Eliminar estos proyectos?
set-aside-delete-message = Este dispositivo los perderá para siempre.
project-rotated-open-link = Abrir un enlace
rotation-remove-title = ¿Quitar a { $name } del proyecto?
rotation-rotate-title = ¿Cambiar la clave del proyecto?
rotation-remove-body = Quitar a un miembro implica generar una clave nueva. Tendrás que compartir el enlace nuevo con las personas que no tienen cuenta.
rotation-rotate-body = Con el enlace anterior ya no se podrá acceder al proyecto. Tendrás que compartir el enlace nuevo con las personas que no tienen cuenta.
rotation-boxed =
    { $count ->
        [0] Ningún otro miembro recibirá la clave automáticamente
        [one] { $count } miembro recibirá la clave automáticamente
       *[other] { $count } miembros recibirán la clave automáticamente
    }
rotation-by-link-title = Personas a las que tendrás que enviar el enlace nuevo
rotation-by-link-hint = Estas personas no tienen cuenta. Les enviarás el enlace justo después.
rotation-names-and = { $first } y { $last }
rotation-names-and-others = { $names } y { $count } más
rotation-confirm-remove = Quitar y cambiar la clave
rotation-confirm-rotate = Cambiar la clave
claims-reset = Restablecer quién es quién
claims-reset-title = ¿Restablecer quién es quién?
claims-reset-body = Cada miembro vuelve a confirmar su participante.
claims-reset-first = Primero restablece quién es quién
claims-unsynced = Esperando una sincronización
claims-readable = Quién es quién vuelve a ser legible
rotation-sealed =
    { $count ->
        [one] { $shown } elemento cifrado de nuevo
       *[other] { $shown } elementos cifrados de nuevo
    }
rotation-done-title = Nueva clave activa
rotation-done-removed = { $name } ya no forma parte del proyecto.
rotation-done-rotated = La clave del proyecto ha cambiado.
rotation-done-boxed =
    { $count ->
        [0] Ningún otro miembro ha recibido la clave automáticamente.
        [one] { $count } miembro ha recibido la clave automáticamente.
       *[other] { $count } miembros han recibido la clave automáticamente.
    }
rotation-new-link =
    { $count ->
        [0] Enlace nuevo del proyecto
        [one] Enlace nuevo para enviar · { $count } persona sin cuenta
       *[other] Enlace nuevo para enviar · { $count } personas sin cuenta
    }
rotation-link-renewed = El enlace se ha renovado correctamente.
security-securing = Protegiendo…
login-securing-finish = Termina en el dispositivo que usaste.
login-securing-recovery = Usar clave de recuperación
login-securing-reset = Restablecer contraseña
security-recovery-check = Por verificar
fault-title = Problema del servidor
fault-waiting = En espera
fault-ask-link = Pedir enlace
fault-replace-keys = Reemplazar claves
fault-ask-message = ¿Me vuelves a enviar el enlace de «{ $name }»?
fault-to-redo = Por rehacer
fault-redo-remove = Quitar a { $name }
manifest-key-change = Cambiando la clave
manifest-member-check = Esperando a un miembro
history-key-changed = Clave del proyecto cambiada
history-member-removed = { $name } ya no forma parte del proyecto
history-claim-converted = Vínculo con la cuenta actualizado: { $name }
project-rotated-row-hint = Su clave ha cambiado. Pide el enlace nuevo.

## Settings and Friends redesign (docs/plans/friends-settings-redesign.md)
settings-group-sharing = Compartir
settings-group-help = Ayuda e información
settings-recovery-key-created = Creada
settings-recovery-key-missing = Por crear
settings-recovery-key-replacing = Sustitución pendiente
settings-password = Contraseña
settings-recovery-key-footnote = Sin clave de recuperación, olvidar la contraseña borra tus preferencias, tus datos de pago y los códigos de tus amigos.
erase-device-row = Borrar este dispositivo
erase-device-row-hint = Cierra tu sesión y borra los datos guardados en este dispositivo.
account-delete-hint = Inmediato y definitivo.
settings-open-source = Código abierto, AGPL-3.0
settings-upsell-short = Sin cuenta, tus proyectos se quedan en este dispositivo. Con una, te siguen a todas partes, cifrados.
settings-locked-group = Con una cuenta
settings-locked-payment-short = Lo ve quien te debe dinero
payment-methods-title = Métodos de pago
payment-methods-row-hint = Compartidos con tus amigos
payment-methods-intro = Compartidos con tus amigos. Cifrados con tu cuenta.
payment-methods-footnote = Un método de pago se comparte (máx. 20) con los miembros de tus proyectos en la pestaña Saldar cuentas.
payment-method-shared-pill = Compartido
payment-method-share-groups = Compartir en tus grupos
payment-method-label-optional = Nombre (opcional)
payment-method-delete-confirm-title = ¿Eliminar este método de pago?
payment-method-delete-confirm-message = { $name } ya no se mostrará en tus proyectos.
payment-methods-empty-title = Ningún método de pago
payment-methods-empty-body = Añade tu IBAN o tu app de pago: quien te deba dinero lo verá.
payment-method-masked = { $kind } terminado en { $last }
friends-to-check = Por verificar
friends-code-changed-row = Su código cambió
friends-own-code = Tu código de seguridad
friends-own-code-hint = Tus amigos ven este código al abrir tu ficha. Si el que ven es el mismo, de verdad te están invitando a ti.
friends-received = Recibidas
friends-received-on = Recibida el { $date }
friends-pending = Pendiente
friends-from-project = Desde un proyecto
friends-accept-label = Aceptar la solicitud de { $email }
friends-decline-label = Rechazar la solicitud de { $email }
friends-send = Enviar
friends-sent-hint = ¿Aún no tiene cuenta? Avísale: el mensaje la invita a registrarse con esta dirección.
friends-add-shares = Esta persona verá tu nombre y tu dirección: { $name }, { $email }
friends-shared-projects = Proyectos en común
friends-shared-count = { $count ->
    [one] { $count } proyecto en común
    [many] { $count } de proyectos en común
   *[other] { $count } proyectos en común
}
friends-shared-all = Ver todo
friends-name-pending = Aún sin nombre
settings-name-title = Tu nombre
name-shared-hint = Tus amigos ven este nombre
name-not-shown = Este nombre no se puede mostrar. Cámbialo.
friends-mail-checkbox = Enviarle también una invitación por correo
friends-mail-helper = El correo no está cifrado de extremo a extremo y lo gestionará nuestro proveedor. Tu dirección aparecerá en el correo enviado.
friends-mail-learn-more = Más información
friends-sent-mail-hint = Counted envía un correo a esta dirección, salvo que haya recibido una invitación hace poco o se haya dado de baja.
friends-sent-private-hint = Nada ha salido del cifrado.
friends-add-another = Añadir a otra persona
unsubscribe-title = Correos de invitación
unsubscribe-body = ¿Dejar de recibir todos los correos de invitación de Counted en esta dirección? Tus amigos podrán seguir invitándote en la aplicación.
unsubscribe-kept = Para respetar esta decisión, Counted guarda una huella de la dirección, nunca la dirección en sí.
unsubscribe-confirm = No enviarme nunca invitaciones por correo
unsubscribe-done = Hecho. Counted no volverá a enviar correos de invitación a esta dirección.
friends-their-code = Su código de seguridad
friends-code-compare-hint = Leedlo juntos. Debe ver este mismo código arriba en su página Amigos.
friends-no-key-hint = Aún no está listo: su clave se crea la próxima vez que abra Counted. Hasta entonces, no puedes invitarlo.
friends-remove-row = Quitar de mis amigos
friends-new-code = Código nuevo
friends-key-changed-hint-short = Comprobad este código juntos, fuera de esta aplicación. Hasta entonces, las invitaciones con él están bloqueadas.
friends-kem-changed-title = Su clave fue sustituida
friends-kem-changed-body = La parte poscuántica de su clave cambió, pero no su código. Proteger una cuenta cambia ambos, así que alguien pudo sustituir esta clave. Las invitaciones con él siguen bloqueadas.
friends-kem-changed-hint = Puedes quitarlo y luego enviarle una nueva solicitud: su clave se fijará de nuevo.
friends-key-unsigned-body = Sus claves no coinciden con su código. Las invitaciones con él siguen bloqueadas.
friends-compare-again = Compara de nuevo
friends-verified = Verificado
friends-verified-hint = Cualquier cambio de clave te pedirá comparar de nuevo.
friends-qr = Código QR
friends-qr-scan = Escanear su QR
friends-qr-match = Los códigos coinciden
friends-qr-mark = Marcar verificado
friends-qr-mismatch = Los códigos difieren
friends-qr-none = Código no encontrado
friends-pending-sheet = Solicitud enviada, pendiente.
friends-withdraw-row = Cancelar la solicitud
friends-empty-title = Aún no tienes amigos
friends-empty-body = Añade a alguien por correo y luego invítalo a un proyecto sin compartir un enlace.
friends-requests-empty-title = Ninguna solicitud
friends-requests-empty-body = Aquí aparecen las solicitudes que recibes y envías.
friends-code-hidden = Tu código está oculto.
friends-code-hidden-body = Una clave servida para tu cuenta no coincide con este dispositivo. Invitaciones desactivadas aquí.

### Link preview

share-preview-title = Nuestros gastos en Counted
share-preview-description = Abre el enlace para ver los gastos y quién debe qué. Sin cuenta, cifrado en tu dispositivo.

### Currency names

currency-EUR = Euro
currency-AED = Dírham de los Emiratos Árabes Unidos
currency-AFN = Afgani afgano
currency-ALL = Lek albanés
currency-AMD = Dram armenio
currency-AOA = Kuanza angoleño
currency-ARS = Peso argentino
currency-AUD = Dólar australiano
currency-AWG = Florín arubeño
currency-AZN = Manat azerbaiyano
currency-BAM = Marco convertible de Bosnia y Herzegovina
currency-BBD = Dólar barbadense
currency-BDT = Taka bangladesí
currency-BHD = Dinar bareiní
currency-BIF = Franco burundés
currency-BMD = Dólar bermudeño
currency-BND = Dólar bruneano
currency-BOB = Boliviano
currency-BRL = Real brasileño
currency-BSD = Dólar bahameño
currency-BTN = Gultrum butanés
currency-BWP = Pula botsuano
currency-BYN = Rublo bielorruso
currency-BZD = Dólar beliceño
currency-CAD = Dólar canadiense
currency-CDF = Franco congoleño
currency-CHF = Franco suizo
currency-CLP = Peso chileno
currency-CNY = Yuan renminbi
currency-COP = Peso colombiano
currency-CRC = Colón costarricense
currency-CUP = Peso cubano
currency-CVE = Escudo de Cabo Verde
currency-CZK = Corona checa
currency-DJF = Franco yibutiano
currency-DKK = Corona danesa
currency-DOP = Peso dominicano
currency-DZD = Dinar argelino
currency-EGP = Libra egipcia
currency-ERN = Nakfa eritreo
currency-ETB = Bir etíope
currency-FJD = Dólar fiyiano
currency-FKP = Libra malvinense
currency-GBP = Libra esterlina
currency-GEL = Lari georgiano
currency-GHS = Cedi ghanés
currency-GIP = Libra gibraltareña
currency-GMD = Dalasi gambiano
currency-GNF = Franco guineano
currency-GTQ = Quetzal guatemalteco
currency-GYD = Dólar guyanés
currency-HKD = Dólar hongkonés
currency-HNL = Lempira hondureño
currency-HTG = Gurde haitiano
currency-HUF = Forinto húngaro
currency-IDR = Rupia indonesia
currency-ILS = Nuevo séquel israelí
currency-INR = Rupia india
currency-IQD = Dinar iraquí
currency-IRR = Rial iraní
currency-ISK = Corona islandesa
currency-JMD = Dólar jamaicano
currency-JOD = Dinar jordano
currency-JPY = Yen japonés
currency-KES = Chelín keniano
currency-KGS = Som kirguís
currency-KHR = Riel camboyano
currency-KMF = Franco comorense
currency-KPW = Won norcoreano
currency-KRW = Won surcoreano
currency-KWD = Dinar kuwaití
currency-KYD = Dólar de las Islas Caimán
currency-KZT = Tengue kazajo
currency-LAK = Kip laosiano
currency-LBP = Libra libanesa
currency-LKR = Rupia esrilanquesa
currency-LRD = Dólar liberiano
currency-LSL = Loti lesotense
currency-LYD = Dinar libio
currency-MAD = Dírham marroquí
currency-MDL = Leu moldavo
currency-MGA = Ariari malgache
currency-MKD = Dinar macedonio
currency-MMK = Kiat de Myanmar
currency-MNT = Tugrik mongol
currency-MOP = Pataca macaense
currency-MRU = Uguiya mauritano
currency-MUR = Rupia mauriciana
currency-MVR = Rufiya maldiva
currency-MWK = Kuacha malauí
currency-MXN = Peso mexicano
currency-MYR = Ringit malasio
currency-MZN = Metical mozambiqueño
currency-NAD = Dólar namibio
currency-NGN = Naira nigeriano
currency-NIO = Córdoba oro
currency-NOK = Corona noruega
currency-NPR = Rupia nepalí
currency-NZD = Dólar neozelandés
currency-OMR = Rial omaní
currency-PAB = Balboa panameño
currency-PEN = Sol peruano
currency-PGK = Kina papú
currency-PHP = Peso filipino
currency-PKR = Rupia pakistaní
currency-PLN = Esloti polaco
currency-PYG = Guaraní paraguayo
currency-QAR = Rial catarí
currency-RON = Leu rumano
currency-RSD = Dinar serbio
currency-RUB = Rublo ruso
currency-RWF = Franco ruandés
currency-SAR = Rial saudí
currency-SBD = Dólar salomonense
currency-SCR = Rupia seychellense
currency-SDG = Libra sudanesa
currency-SEK = Corona sueca
currency-SGD = Dólar singapurense
currency-SHP = Libra de Santa Elena
currency-SLE = Leona sierraleonesa
currency-SOS = Chelín somalí
currency-SRD = Dólar surinamés
currency-SSP = Libra sursudanesa
currency-STN = Dobra santotomense
currency-SVC = Colón salvadoreño
currency-SYP = Libra siria
currency-SZL = Lilangeni esuatiní
currency-THB = Bat tailandés
currency-TJS = Somoni tayiko
currency-TMT = Manat turcomano
currency-TND = Dinar tunecino
currency-TOP = Paanga tongano
currency-TRY = Lira turca
currency-TTD = Dólar de Trinidad y Tobago
currency-TWD = Nuevo dólar taiwanés
currency-TZS = Chelín tanzano
currency-UAH = Grivna ucraniana
currency-UGX = Chelín ugandés
currency-USD = Dólar estadounidense
currency-UYU = Peso uruguayo
currency-UZS = Sum uzbeko
currency-VES = Bolívar venezolano
currency-VND = Dong vietnamita
currency-VUV = Vatu vanuatense
currency-WST = Tala samoano
currency-XAF = Franco CFA de África Central
currency-XCD = Dólar del Caribe Oriental
currency-XCG = Florín caribeño
currency-XOF = Franco CFA de África Occidental
currency-XPF = Franco CFP
currency-YER = Rial yemení
currency-ZAR = Rand sudafricano
currency-ZMW = Kuacha zambiano
currency-ZWG = Zimbabwe Gold
badges-title = Mis insignias
badges-row-count = { $earned } de { $total }
badges-collection = Mi colección
badges-family-discovery = Descubrir
badges-family-security = Seguridad
badges-family-together = Juntos
badges-family-personal = Mis gastos
badges-show = Mostrar insignias
badges-show-hint = La colección y los mensajes «Insignia obtenida»
badges-private = Nadie más ve estas insignias. Se calculan en tu dispositivo y no desbloquean nada.
badges-earned-toast = Insignia obtenida: { $name }.
badges-earned-on = Obtenida el { $date }
badges-locked = Aún no obtenida
badge-premier-ticket = Primer recibo
badge-premier-ticket-how = Escanea un recibo para rellenar un gasto.
badge-touriste = Turista
badge-touriste-how = Añade un gasto en una moneda distinta a la del proyecto, por ejemplo en Mis gastos.
badge-recurrent = Recurrente
badge-recurrent-how = Crea un gasto recurrente.
badge-demenagement = Mudanza
badge-demenagement-how = Importa un proyecto desde Tricount.
badge-archiviste = Archivo
badge-archiviste-how = Exporta un proyecto en CSV o JSON.
badge-hors-ligne = Sin conexión
badge-hors-ligne-how = Modifica un proyecto sin conexión: el cambio se envía en cuanto vuelvas a estar en línea.
badge-sur-mesure = A medida
badge-sur-mesure-how = Crea una categoría personalizada.
badge-cle-de-secours = Clave de respaldo
badge-cle-de-secours-how = Guarda tu clave de recuperación: te devuelve tus proyectos si olvidas tu contraseña.
badge-code-verifie = Código verificado
badge-code-verifie-how = Confirma el código de seguridad de un amigo tras un cambio de clave.
badge-cle-changee = Clave cambiada
badge-cle-changee-how = Cambia la primera clave de un proyecto.
badge-a-plusieurs = En compañía
badge-a-plusieurs-how = Alguien se une a uno de tus proyectos con su propia cuenta.
badge-premier-ami = Primera amistad
badge-premier-ami-how = Añade a alguien a tus amigos.
badge-coordonnees-partagees = Datos compartidos
badge-coordonnees-partagees-how = Comparte un método de pago con tus amigos.
badge-premier-budget = Primer presupuesto
badge-premier-budget-how = Fija un presupuesto en Mis gastos.
badge-budget-tenu = Presupuesto cumplido
badge-budget-tenu-how = Mantente por debajo de todos tus presupuestos durante un mes completo en Mis gastos.
badges-shown = Insignia visible
badges-shown-none = Ninguna
badges-shown-hint = Visible para los demás miembros de tus proyectos compartidos. Ninguna por defecto.
badge-premiere-heure = Desde el principio
badge-premiere-heure-how = Cuenta creada antes del 1 de enero de 2027.
badge-anniversaire = Aniversario
badge-anniversaire-how = Años en Counted: { $years }
badge-shown-note = No dice nada de la fiabilidad de nadie y no da ningún derecho en el proyecto.
members-title = Miembros
members-hint = Toca una insignia para ver sus detalles.
members-add = Añadir
members-share-link = Compartir enlace
members-add-confirm = Añadir { $count }
members-added = { $count ->
    [one] Miembro añadido
   *[other] { $count } miembros añadidos
}
members-add-friend = Amigo

# First project (docs/plans/onboarding-ux.md)
onboarding-question = ¿Por dónde empezar?
onboarding-share = Compartir con amigos
onboarding-track = Seguir mis gastos
personal-signedout-title = Tus gastos, solo para ti
personal-signedout-line = En una cuenta gratuita y cifrada.
personal-signedout-login = Ya tengo una cuenta
me-sign-in-title = Vuelve a iniciar sesión
me-sign-in-line = Para abrir tus gastos en este dispositivo.
me-restart = Empezar de nuevo
add-project-currency-fixed = Se fija al crearlo.
add-project-next = Siguiente
add-project-people-title = Participantes
add-project-me-placeholder = Tu nombre
participants-with = Con
participants-guest-name = Nombre
participants-from-friends = De mis amigos
project-invite-title = Invita a los participantes

santa-title-tag = Amigo invisible online gratis, sin email · Counted
santa-meta-description = Organiza tu amigo invisible en 2 minutos: sorteo gratis sin cuenta ni email, parejas a evitar y un enlace por persona.
santa-h1 = Sorteo de amigo invisible
santa-subtitle = Sorteo de nombres gratis, en 2 minutos.
santa-chip-no-email = Sin email
santa-chip-no-account = Sin cuenta
santa-chip-nothing-stored = No se guarda nada
santa-app-link = La app
santa-step-event = 1 · El evento
santa-step-people = 2 · Los participantes
santa-step-draw = 3 · El sorteo
santa-event-name = Nombre
santa-event-name-placeholder = Navidad en familia
santa-event-date = Fecha
santa-event-budget = Presupuesto
santa-event-budget-placeholder = 30 €
santa-rules = Normas para todos
santa-optional = (opcional)
santa-rule-main = Hecho a mano
santa-rule-occasion = De segunda mano vale
santa-rule-devine = Adivina quién regaló qué
santa-rule-emballage = Envoltorio reutilizable
santa-rule-mot = Con una notita
santa-rule-other = ¿Algo más? (p. ej. temática: retro)
santa-next = Siguiente
santa-back = Atrás
santa-local-note = Nada sale de tu navegador: el sorteo se hace en tu dispositivo.
santa-organiser-in = Yo también participo
santa-organiser-name = Tu nombre
santa-me = (yo)
santa-add-person = Añadir un nombre
santa-add = Añadir
santa-remove = Quitar a { $name }
santa-pairs = Parejas a evitar
santa-pairs-hint = Estas dos personas no se tocarán entre sí.
santa-pair = { $a } y { $b }
santa-pair-add = Añadir
santa-pair-remove = Quitar esta pareja
santa-min-people = Mínimo { $count } personas.
santa-problem-event = Ponle un nombre al evento.
santa-problem-name = Falta un nombre.
santa-problem-few = Necesitas al menos 4 personas.
santa-problem-many = 50 personas como máximo.
santa-problem-same = Dos personas tienen el mismo nombre.
santa-problem-no-draw = No hay sorteo posible: quita una pareja a evitar.
santa-kind = ¿Qué tipo de sorteo?
santa-kind-secret = Secreto
santa-kind-revealed = Todo a la vista
santa-per-person = Cada uno regala a
santa-one-person = 1 persona
santa-two-people = 2 personas
santa-summary = { $count } participantes
santa-draw = Sortear
santa-drawn = Sorteo hecho
santa-drawn-text = El sorteo está hecho, ya puedes enviar a cada persona su enlace.
santa-see-mine = Ver el mío
santa-share = Compartir
santa-copy = Copiar el enlace de { $name }
santa-sent = Enviado
santa-copied = Enlace copiado.
santa-links-note = Los enlaces se quedan en este navegador. Vuelve a esta página para enviarlos otra vez.
santa-redraw = Repetir el sorteo
santa-redraw-warning = Los enlaces ya enviados mostrarán el sorteo anterior. Toca otra vez para confirmar.
santa-new = Nuevo sorteo
santa-share-message = { $name }, aquí tienes tu enlace para el amigo invisible «{ $event }». Si no se abre, ábrelo en tu navegador.
santa-you-give = { $name }, te toca regalar a
santa-and = { $a } y { $b }
santa-keep-secret = ¡Guarda el secreto! Este enlace es tuyo, no lo reenvíes.
santa-all-pairs = Quién regala a quién
santa-cta-title = ¿Toca dividir la cuenta de la cena?
santa-cta-text = Counted lleva las cuentas.
santa-cta = Descubrir
santa-organise-mine = Organizar mi propio sorteo
santa-bad-link = Este enlace está incompleto. Pídeselo de nuevo al organizador.
santa-how = Cómo funciona
santa-how-1-title = Añade los nombres
santa-how-1 = Y las parejas a evitar si hace falta. Mínimo 4 personas.
santa-how-2-title = Sortea
santa-how-2 = Secreto o todo a la vista. Cada uno regala a 1 o 2 personas.
santa-how-3-title = Envía los enlaces
santa-how-3 = Por WhatsApp, SMS o lo que quieras. Cada uno solo ve el suyo.
santa-faq = Preguntas
santa-faq-email-q = ¿Necesito un email?
santa-faq-email-a = No. Tú mismo envías los enlaces, con la app de mensajería que prefieras.
santa-faq-organiser-q = ¿Puede participar el organizador?
santa-faq-organiser-a = Sí. Su pantalla solo le muestra su propio resultado.
santa-faq-seen-q = ¿Qué ve Counted de nuestro sorteo?
santa-faq-seen-a = Nada. El sorteo se hace en tu navegador y cada resultado viaja en el enlace, que nuestro servidor nunca recibe.
santa-faq-lost-q = ¿Y si pierdo los enlaces?
santa-faq-lost-a = Se quedan 30 días en el navegador que hizo el sorteo. Si no, repite el sorteo.
santa-pair-start = Una pareja a evitar
santa-you = (tú)
santa-intro = El sorteo de tu amigo invisible en 2 minutos. Cada uno recibe su enlace y descubre a quién le hace un regalo.
santa-tick-free = Gratis, sin cuenta, sin dirección de email
santa-tick-pairs = Parejas a evitar: una pareja nunca se regala entre sí
santa-tick-private = El sorteo se hace en tu navegador: no vemos nada
santa-banner-title = ¿Toca dividir la cena de Navidad?
santa-banner-text = Counted reparte los gastos entre amigos. Cifrado, gratis.
santa-banner-cta = Descubrir Counted
santa-nav-features = Funciones
santa-nav-guides = Guías
santa-nav-help = Ayuda
santa-open-app = Abrir la app
santa-copied-mark = Copiado
santa-copy-short = Copiar
widget-pick = Elige un proyecto
widget-pick-action = Elegir
widget-gone = Proyecto no disponible
widget-new-month = Nuevo mes
widget-open = Abrir
widget-sheet-title = Widget
widget-hide-amounts = Ocultar importes
widget-amounts-hidden = Importes ocultos
widget-you = Tú
widget-pays-next = paga
widget-more =
    { $count ->
        [one] +{ $count } más
       *[other] +{ $count } más
    }
widget-owes-you = { $name } te debe
widget-you-owe = Le debes a { $name }
widget-list-empty = Sin proyectos
widget-label-balance = Saldo del proyecto
widget-label-list = Mis proyectos
app-fault-title = Counted ha dejado de responder
app-fault-reload = Recargar
boot-old-title = Este navegador es demasiado antiguo para Counted
boot-old-continue = Continuar de todos modos
engine-old-title = Actualiza Android System WebView para usar Counted
error-certificate = No se puede conectar de forma segura. Comprueba la fecha y la hora del teléfono o prueba otra red.
undo = Deshacer
category-group-with = Agrupar con…
category-group-title = Agrupar «{ $name }»
category-group-confirm = Agrupar
category-group-joined = «{ $name }» contada con «{ $parent }»
category-group-count =
    { $count ->
        [one] { $count } categoría
       *[other] { $count } categorías
    }
category-group-head = principal
category-group-about = Sobre la agrupación
category-group-about-body = Las categorías solo se agrupan en las estadísticas. Los proyectos conservan sus nombres.
category-group-separate = Separar
category-group-separate-name = Separar «{ $name }»
category-group-separate-all = Separar todo
category-group-separated = «{ $name }» separada
category-group-separated-all =
    { $count ->
        [one] { $count } categoría separada
       *[other] { $count } categorías separadas
    }
category-group-counted = contada con «{ $name }»
category-group-counted-title = En Todos los proyectos, contada con
category-group-only-you = Solo tú lo ves
charts-own-projects =
    { $count ->
        [one] { $count } proyecto
       *[other] { $count } proyectos
    }
bulk-select = Seleccionar
bulk-selected = Seleccionados: { $count }
bulk-all = Todos
bulk-none = Ninguno
bulk-category-title = Categoría · { $count }
bulk-category-done =
    { $count ->
        [one] { $count } gasto · { $category }
       *[other] { $count } gastos · { $category }
    }
