# Italiano. Completo tranne i testi legali (legal-, terms-, privacy-), che esistono solo in inglese
# e francese e ricadono su en.ftl messaggio per messaggio.

### Common

loading = Caricamento…
cancel = Annulla
discard-title = Scartare le modifiche?
discard-message = Quello che hai inserito andrà perso.
discard = Scarta
retry = Riprova
delete = Elimina
back = Indietro
language = Lingua
theme = Tema
theme-light = Chiaro
theme-dark = Scuro
theme-system = Sistema
theme-hint-device = Salvato solo su questo dispositivo.
theme-hint-system = Segue l'aspetto di questo dispositivo.

### Navigation

nav-main = Navigazione principale
nav-projects = Progetti
nav-charts = Statistiche
nav-settings = Impostazioni
nav-personal = Personale
nav-friends-requests = { $count ->
    [one] { $count } richiesta
   *[other] { $count } richieste
}
nav-friends-codes = { $count ->
    [one] { $count } codice da verificare
   *[other] { $count } codici da verificare
}
settings-waiting = da completare
dock-notice-title = La barra in basso cambia
dock-notice-personal = Scheda Personale
dock-notice-friends = Scheda Amici
dock-notice-charts = In alto in Progetti e in ogni progetto
dock-notice-settings = In alto a destra in Progetti

### Connectivity

offline-banner = Offline
offline-pending =
    { $count ->
        [one] { $count } in sospeso
       *[other] { $count } in sospeso
    }

sync-conflict-edit = Conflitto: modifica di «{ $name }» non riuscita (elemento eliminato). Ignorata.
sync-conflict-other = Conflitto: operazione su «{ $name }» non riuscita (elemento eliminato). Ignorata.
sync-error = Errore di sincronizzazione: { $reason }
sync-held = La modifica a «{ $name }» non è stata inviata. Resta su questo dispositivo.
sync-held-unnamed = Una modifica non è stata inviata. Resta su questo dispositivo.
sync-storage-full = La memoria di questo dispositivo è piena: la sincronizzazione si è fermata. Le tue modifiche restano qui e verranno inviate più tardi.
queue-not-saved = Non è stato possibile salvare questa modifica su questo dispositivo. Non è cambiato nulla.
unsent-title = Modifiche non inviate
unsent-row-hint = Queste modifiche per ora non possono essere inviate da questo dispositivo. Restano qui finché non si potranno inviare o finché non le scarti.
unsent-body = Tocca una modifica per scartarla.
unsent-body-choice = Tocca una modifica per vederla o scartarla.
unsent-unnamed = Modifica senza nome
unsent-discard-title = Scartare questa modifica?
unsent-discard-message = Verrà eliminata da questo dispositivo e non sarà mai inviata.
unsent-discard-failed = Non è stato possibile scartare questa modifica: la memoria di questo dispositivo è piena.
choice-toast = La tua modifica a «{ $name }» non è stata inviata: aspetta una tua scelta.
choice-toast-unnamed = Una modifica non è stata inviata: aspetta una tua scelta.
choice-badge = Scelta da fare
choice-unsent-waiting = In attesa di una tua scelta
choice-unsent-discard-only = Si può solo scartare
choice-kind-edit = Modifica di una spesa
choice-kind-delete = Eliminazione di una spesa
choice-kind-add = Nuova spesa
choice-kind-project = Modifica del progetto
choice-conflict-title = Cosa vuoi tenere?
choice-conflict-body = La stessa cosa è stata modificata nel progetto prima che la tua modifica potesse essere inviata. Per ogni parte, scegli cosa tenere. Fino ad allora, la tua modifica resta su questo dispositivo.
choice-part-money = Importo e ripartizione
choice-part-project = Nome e descrizione
choice-part-newer = Questa parte non può essere mostrata qui. Aggiorna l'app per scegliere.
choice-theirs = Ora nel progetto
choice-theirs-by = Modificato da { $name }
choice-mine = La tua modifica
choice-keep-mine = Tieni la mia
choice-keep-theirs = Tieni quella del progetto
choice-keep-theirs-hint = La tua modifica a questa parte verrà scartata.
choice-pick-each = Per ogni parte, scegli cosa tenere.
choice-apply = Applica le mie scelte
choice-discard-mine = Scarta la mia modifica
choice-changed-again = Questa spesa è stata modificata di nuovo nel progetto dopo la tua scelta. Scegli di nuovo.
choice-gone-title = Questa spesa è stata eliminata
choice-gone-body = È stata eliminata prima che la tua modifica potesse essere inviata, e resta eliminata. Se ti serve ancora, copia quello che avevi inserito o aggiungi una nuova spesa.
choice-gone-new-title = Non è stato possibile aggiungere questa spesa
choice-gone-new-body = Il progetto è stato eliminato, oppure non ne fai più parte. Se la spesa ti serve ancora, copia quello che avevi inserito.
choice-gone-project-title = Questo progetto è stato eliminato
choice-gone-project-body = È stato eliminato prima che la tua modifica potesse essere inviata, e resta eliminato. Ecco il progetto come l'ha visto questo dispositivo, con la tua modifica.
choice-entered = Quello che avevi inserito
choice-copy-all = Copia tutto
choice-copy-value = Copia questo valore
choice-discard = Scarta questa modifica
choice-remove-title = Questa spesa è stata modificata
choice-remove-body = È stata modificata nel progetto prima che la tua eliminazione potesse essere inviata. Ecco la spesa com'è adesso.
choice-remove-keep = Tieni la spesa
choice-remove-anyway = Elimina comunque
choice-remove-confirm-title = Eliminare questa spesa?
choice-remove-confirm-body = Questa eliminazione aspetta la tua conferma. Ecco la spesa com'è adesso.
choice-move-body = È stata modificata nel progetto prima che il tuo spostamento potesse essere inviato. Non è stato spostato nulla. Ecco la spesa com'è adesso. Se la sposti comunque, quella modifica andrà persa.
choice-move-cancel = Annulla lo spostamento
choice-move-anyway = Sposta comunque
choice-moved-body = È stata copiata in «{ $project }», poi modificata qui prima di essere tolta da questo progetto. Per ora è in entrambi i progetti. Ecco quella di questo progetto com'è adesso. Se la sposti comunque, quella modifica andrà persa.
choice-part-status = Stato
choice-on-device = Su questo dispositivo
choice-on-device-body = Questa modifica aspetta la tua conferma. Per ogni parte, scegli cosa tenere. Fino ad allora, la tua modifica resta su questo dispositivo.
choice-unreadable-expense = Al momento non è possibile verificare questa spesa. Riprova quando sei online.
choice-unreadable-project = Al momento non è possibile verificare questo progetto. Riprova quando sei online.
choice-nothing-left = Non c'era più niente da scartare: questa modifica era già stata inviata o scartata.

### Errors

error-network = Impossibile contattare il server. Controlla la connessione a internet.
error-rate-limited = Il server è occupato. Riprova tra un attimo.
error-generic = Si è verificato un errore. Riprova.

error-invalid-email = Questo indirizzo e-mail non è valido.
error-invalid-password = Questa password non è valida.
error-password-too-short = La password deve contenere almeno 12 caratteri.
error-client-outdated = Questa versione dell'app non è aggiornata. Aggiornala per accedere.
error-invalid-link = Questo link non è valido.
error-batch-too-large = Troppi elementi in una volta.
error-payers-required = Seleziona almeno una persona che ha pagato.
error-debtors-required = Seleziona almeno una persona che deve.
error-duplicate-participant = Un partecipante compare due volte sullo stesso lato.
error-participant-not-in-project = Questo partecipante non fa parte del progetto.
error-too-many-participants = Troppi partecipanti per una sola spesa.
error-invalid-credentials = E-mail o password non corretti.
error-unauthenticated = Accedi per farlo.
error-email-not-verified = Il tuo indirizzo e-mail non è ancora verificato.
error-claim-proof-invalid = Questo dispositivo non possiede la chiave del progetto e non può quindi rivendicare un partecipante. Riapri il link di condivisione.
error-project-not-found = Questo progetto non esiste più.
error-expense-not-found = Questa spesa non esiste più.
error-storage-full = Lo spazio di archiviazione è pieno: non è stato possibile salvare la chiave di questo progetto su questo dispositivo. Conserva il link di condivisione.
error-user-not-found = Questo partecipante non esiste più.
error-tricount-not-found = Tricount non trovato, o la sua API ha restituito un errore.
error-too-many-members = Questo progetto ha raggiunto il limite di partecipanti.
error-user-has-payments = Questo partecipante ha spese nel progetto e non può essere rimosso.
error-resend-cooldown = Attendi 60 secondi prima di richiedere un'altra e-mail.

### Auth

field-email = E-mail
field-email-placeholder = tu@esempio.it
field-password = Password
field-name = Nome
field-name-placeholder = Mario Rossi

login-title = Accedi
login-submit = Accedi
login-submitting = Accesso in corso…
login-password-placeholder = La tua password
login-no-account = Non hai ancora un account?
login-unverified = Il tuo indirizzo e-mail non è ancora verificato. Controlla la casella o richiedi un nuovo link.
login-maybe-unverified = Nuovo account? Verifica prima il tuo indirizzo con il link che ti abbiamo inviato, o invialo di nuovo.
login-resend = Invia di nuovo il link di verifica
login-resending = Invio…
login-resend-sent = E-mail inviata: controlla la tua casella.

register-submit = Crea un account
register-submitting = Creazione…
register-have-account = Hai già un account?
register-password-placeholder = Almeno 12 caratteri
register-password-warning = Annota la password: non la vediamo mai e non possiamo restituirtela.
register-check-email-title = Controlla la tua e-mail
register-email-sent = E-mail inviata
register-email-sent-hint = Fai clic sul link ricevuto per attivare il tuo account.
register-not-received-prefix = Non è arrivata? Controlla lo spam oppure
register-sign-in-link = accedi
register-not-received-suffix = per inviare di nuovo il link.
register-terms-prefix = Creando un account accetti le
register-terms-link = condizioni d'uso
register-terms-and = e la nostra
register-privacy-link = informativa sulla privacy
register-invited-title = Una richiesta di condivisione ti aspetta
register-invited-body = Crea il tuo account con l'indirizzo che ha ricevuto l'invito: la richiesta comparirà lì.
register-email-from-link = Compilato dal link: controlla che sia il tuo indirizzo.
register-perks-title = Con un account
register-perk-friends = Gli amici ti aggiungono con il tuo indirizzo
register-perk-payment = Condividi i tuoi dati di pagamento con un tocco
register-continue-without = Continua senza account
register-continue-without-hint = La richiesta ti aspetta 30 giorni: crea un account con questo indirizzo quando vuoi.

settings-title = Impostazioni
settings-preferences = Preferenze
settings-preferences-local = Salvate su questo dispositivo.
settings-preferences-synced = Sincronizzate con il tuo account, cifrate.
settings-anonymous-title = Non hai effettuato l'accesso
settings-upsell-title = I tuoi progetti, su ogni dispositivo
settings-upsell-free = Gratis

account-logout = Esci
account-logging-out = Disconnessione…
account-delete-title = Elimina il mio account
account-delete-confirm-title = Elimina l'account
account-delete-confirm-message = Il tuo account, le tue sessioni e l'elenco dei tuoi progetti saranno eliminati definitivamente. Senza la tua password, i dati cifrati di un progetto condiviso diventano illeggibili per te: l'operazione è irreversibile.
erase-device-title = Cancellare questo dispositivo?
erase-device-body = I progetti, le loro chiavi e la cache su questo dispositivo verranno cancellati, poi la sessione verrà chiusa. I tuoi progetti restano nel tuo account: accedi di nuovo per ritrovarli.
erase-device-checking = Verifico che i tuoi progetti siano nel tuo account…
erase-device-pending = Modifiche in attesa di invio: { $count }. Torna online, poi riprova.
erase-device-pending-unsent = Modifiche che non si possono inviare: { $count }. Scartale in «Modifiche non inviate», poi riprova.
erase-device-unreachable = Impossibile verificare che i tuoi progetti siano nel tuo account. Controlla la connessione, poi riprova.
erase-device-at-risk = Questi progetti non sono nel tuo account e andranno persi. Per tenerli, annulla e copia prima il loro link:
erase-device-unconfirmed = Un progetto creato su questo dispositivo non è stato confermato dal server. Se esiste, solo questo dispositivo ne ha la chiave, e cancellando lo perdi per sempre.
erase-device-unconfirmed-other-account = È stato creato con un altro account: per tenerlo, accedi prima con quell'account.
erase-device-unfinished = La protezione non è terminata: dopo la cancellazione, questo dispositivo non potrà più completarla.
erase-device-confirm = Cancella ed esci
erase-device-confirm-anyway = Cancella comunque
erase-device-erasing = Cancellazione…

settings-payment-methods = Dati di pagamento
payment-method-kind = Metodo
payment-method-kind-other = Altro
payment-method-label = Nome
payment-method-label-placeholder = Conto principale
payment-method-value = Dati
payment-method-value-placeholder = IBAN, numero di telefono, nome utente…
payment-method-add = Aggiungi
payment-method-deleted = Metodo di pagamento eliminato.
payment-method-value-required = Compila i dati di ogni metodo di pagamento, oppure rimuovilo.
payment-method-label-required = Dai un nome al tuo metodo personalizzato.
payment-method-too-long = È troppo lungo: accorcialo.
payment-method-invalid-characters = Rimuovi le interruzioni di riga o i caratteri invisibili.
payment-method-limit = Puoi salvare fino a { $max } metodi di pagamento.
payment-methods-saved = Dati di pagamento salvati.
payment-methods-offline = Devi essere online per salvare i tuoi dati di pagamento.
payment-methods-stale = I tuoi dati di pagamento sono stati modificati su un altro dispositivo. Sono stati ricaricati - riprova.
payment-methods-key-missing = Accedi di nuovo per gestire i tuoi dati di pagamento.

verify-email-checking = Verifica della tua e-mail…
verify-email-welcome = E-mail verificata - benvenuto su Counted!
verify-email-request-waiting = E-mail verificata. Una richiesta di condivisione ti aspetta.
verify-email-back-to-login = Torna all'accesso
verify-email-intro = Inserisci la tua password per confermare che questo indirizzo è tuo.
verify-email-submit = Verifica il mio indirizzo
verify-email-link-damaged = Questo link sembra incompleto. Aprilo di nuovo dall'e-mail o copialo per intero nel browser.
verify-email-link-dead = Questo link non funziona più. Forse è scaduto (i link valgono 24 ore) o è stato sostituito da una registrazione più recente. Apri l'e-mail più recente o ricevi un nuovo link qui sotto.
verify-email-new-link = Ricevi un nuovo link

### Project status

project-archive = Archivia
project-sheet-invite = Invita
project-sheet-recurring = Ricorrenti
project-sheet-edit = Modifica progetto
project-sheet-close = Chiudi progetto
project-sheet-archive = Archivia progetto
project-sheet-reopen = Riapri progetto
project-sheet-unarchive = Rimuovi progetto dall’archivio
project-sheet-leave = Esci dal progetto

### Dates

date-long = { $day } { $month } { $year }

month-1 = gennaio
month-2 = febbraio
month-3 = marzo
month-4 = aprile
month-5 = maggio
month-6 = giugno
month-7 = luglio
month-8 = agosto
month-9 = settembre
month-10 = ottobre
month-11 = novembre
month-12 = dicembre

month-short-1 = Gen
month-short-2 = Feb
month-short-3 = Mar
month-short-4 = Apr
month-short-5 = Mag
month-short-6 = Giu
month-short-7 = Lug
month-short-8 = Ago
month-short-9 = Set
month-short-10 = Ott
month-short-11 = Nov
month-short-12 = Dic

### Actions

add = Aggiungi
create = Crea
creating = Creazione…
edit = Modifica
duplicate = Duplica
leave = Esci
close = Chiudi
paste = Incolla
join = Partecipa
import = Importa
importing = Importazione…
field-description = Descrizione
field-optional = Facoltativo

### Projects

projects-filter-active = Attivi
projects-filter-all = Tutti
projects-count-label = Progetti
projects-empty = Nessun progetto
projects-offline-banner = Dati offline - riconnettiti per aggiornare.
demo-banner = Progetto dimostrativo - sola lettura.
demo-start-own = Crea il tuo progetto
demo-badge = Demo
demo-bar = Le modifiche spariscono quando chiudi questa scheda.
demo-leave = Inizia davvero
demo-preparing = Preparazione della demo…
demo-failed = Impossibile preparare la demo.
demo-sign-in-blocked = L’accesso è disattivato nella demo. Esci per accedere o creare un account; i tuoi progetti restano intatti.
projects-no-local-data = Nessun dato locale
projects-no-local-data-hint = Accedi per caricare i tuoi progetti per la prima volta.
projects-add = Aggiungi un progetto
projects-create = Crea un progetto
projects-personal-expense = Spesa personale
personal-expense-banner = Aggiunta a Le mie spese
personal-create-signup = Crea un account
personal-default-name = Le mie spese
personal-start-line = Cifrate sui tuoi dispositivi.
personal-start-action = Crea Le mie spese
my-spending-prev-month = Mese precedente
my-spending-next-month = Mese successivo
my-spending-spent = Hai speso
my-spending-groups = Gruppi
my-spending-income = Entrate
my-spending-balance = Saldo del mese
my-spending-unconverted = Le quote in un’altra valuta restano escluse finché non è noto un tasso.
my-spending-empty = Niente questo mese
my-spending-empty-hint = Aggiungi una spesa con +. Le tue quote nei gruppi compariranno qui automaticamente.
my-spending-share-of = su { $amount }
my-spending-uncounted = non conteggiata
payer-you = te
expense-received-by = ricevuto da
counted-switch = Conta in Le mie spese
counted-switch-on = Attivo: la tua quota si aggiunge a Le mie spese
counted-switch-off = Disattivo: la tua quota non compare in Le mie spese
counted-groups = Gruppi conteggiati
counted-groups-intro = La tua quota in questi gruppi si aggiunge a Le mie spese e ai budget.
counted-groups-converted = { $from }, convertito in { $to }
counted-groups-encrypted = Questa scelta è cifrata con il tuo account e ti segue sui tuoi dispositivi.
counted-groups-empty = Ancora nessun gruppo su questo dispositivo.
counted-save-failed = Impossibile salvare questa scelta. Riprova.
budget-left = Restano { $amount }
budget-over = Superato di { $amount }
budget-empty = Nessun budget
budget-define = Definisci un budget
budget-sheet-title = Budget
budget-average = Media ultimi 3 mesi: { $amount }
budget-month = Budget mensile
budget-per-day = circa { $amount } al giorno
budget-month-start = Il mese inizia il giorno
off-budget = Fuori budget
off-budget-undo = Rimetti nel budget
budget-rollover = Riporta il resto al mese successivo
carry-spent = { $amount } conteggiati
month-day = { $day } { $month }
budget-upcoming = In arrivo
budget-by-category = Per categoria
budget-ceilings =
    { $count ->
        [0] Nessun tetto
        [one] { $count } tetto
       *[other] { $count } tetti
    }
my-spending-groups-read = Gruppi inclusi: { $read } su { $total }
budget-for = Budget { $category }
budget-alert = Avvisami all’80 %
budget-alert-hint = Calcolato su questo dispositivo
budget-invalid = Importo non valido per { $category }.
budget-offline = I budget si salvano solo online. Riconnettiti e riprova.
budget-alert-near = { $category }: { $percent } % del budget del mese
budget-alert-over = { $category }: budget del mese superato
budget-total-near = { $percent } % del budget del mese
budget-total-over = Budget del mese superato
my-spending-search-summary =
    { $count ->
        [one] { $count } risultato
       *[other] { $count } risultati
    } · { $total } · personali e gruppi, tutti i mesi
projects-join = Partecipa a un progetto
projects-import-tricount = Importa da Tricount
project-actions = Azioni sul progetto

status-ongoing = In corso
status-closed = Chiuso
status-archived = Archiviato

nav-help = Aiuto
nav-privacy = Informativa sulla privacy
nav-terms = Condizioni d'uso
nav-legal = Note legali

leave-project-title = Uscire dal progetto?
leave-project-message = Perderai l'accesso da questo dispositivo. Se non resta nessun partecipante, il progetto e tutte le sue spese vengono eliminati definitivamente.
leave-project-unsent = Modifiche in attesa di invio: { $count }. Lasciare il progetto le elimina da questo dispositivo.

add-project-title = Nuovo progetto
add-project-name-label = Nome del progetto
add-project-name-placeholder = Il mio viaggio, Coinquilini 2024…
add-project-participants = Partecipanti
add-project-offline = Non puoi creare un progetto offline. Riconnettiti e riprova.
add-project-name-required = Il progetto ha bisogno di un nome.
add-project-recovered = Un progetto che hai creato prima, «{ $name }», è appena stato recuperato. Controllalo prima di crearne un altro.
project-still-confirming = Un progetto che hai appena creato è ancora in fase di conferma. Riprova tra due minuti.

join-link-label = Link di condivisione
join-link-hint = Il link contiene la chiave di decifratura: copialo per intero.
join-invalid-link = Questo link non è valido. Incolla il link di condivisione completo, compresa la parte dopo il #.
join-wrong-project = Questo link appartiene a un altro progetto.

import-tricount-link-label = Link o chiave Tricount
import-tricount-key-required = Inserisci un link o una chiave Tricount.
import-tricount-unimportable = Non è stato importato nulla: questo Tricount ha membri con un account Tricount o importi che non tornano (voci interessate: { $count }).
projects-import = Importa un progetto
import-from-tricount = Da Tricount
import-from-file = Da un file .json
import-paste = Incolla dagli appunti
import-privacy = Letto su questo dispositivo. Ogni spesa viene cifrata prima dell'invio: il server non può leggerla.
import-no-file = Non hai ancora un file?
import-copy-prompt = Copia le istruzioni per un assistente IA
import-guide = Guida al formato (in inglese)
import-assistant-hint = Incolla le istruzioni nella conversazione, poi le tue spese. L'assistente legge tutto: se preferisci, sostituisci i nomi con le iniziali.
import-prompt-copied = Istruzioni copiate
import-check-title = Controlla l'importazione
import-new-project = { $currency } · nuovo progetto
import-export-copy = { $currency } · copia di un'esportazione Counted
import-participants = { $count ->
    [one] 1 partecipante
   *[other] { $count } partecipanti
}
import-balances = Saldi dopo l'importazione · { $count ->
    [one] 1 partecipante
   *[other] { $count } partecipanti
}
import-see-all = Vedi gli altri { $count }
import-count-expense = { $count ->
    [one] 1 spesa
   *[other] { $count } spese
}
import-count-transfer = { $count ->
    [one] 1 trasferimento
   *[other] { $count } trasferimenti
}
import-count-gain = { $count ->
    [one] 1 entrata
   *[other] { $count } entrate
}
import-no-entries = Nessuna spesa
import-period = Dal { $from } al { $to }
import-converted = Convertite da { $currencies }
import-inferred-categories = { $count ->
    [one] 1 spesa riceverà una categoria in base al nome.
   *[other] { $count } spese riceveranno una categoria in base al nome.
}
import-cents-adjusted = { $count ->
    [one] 1 ripartizione è stata corretta di un centesimo.
   *[other] { $count } ripartizioni sono state corrette di un centesimo.
}
import-legacy-negatives = { $count ->
    [one] 1 voce mantiene un importo negativo, come lo scriveva una vecchia versione di Counted.
   *[other] { $count } voci mantengono un importo negativo, come le scriveva una vecchia versione di Counted.
}
import-export-lost = Non vengono riportati: le spese ricorrenti (quelle già create restano), le categorie personalizzate o rinominate, l'emoji e i budget, chi ha rivendicato quale partecipante, chi ha aggiunto ogni spesa. Il server non può leggere la copia, solo intuire che ripete un progetto esistente.
import-removed-unknown = Questa esportazione viene da una versione precedente: i partecipanti rimossi tornano come partecipanti.
import-compare = Confronta con i tuoi conti. Counted verifica che ogni spesa torni, ma non può sapere se un importo è stato letto male.
import-clear-clipboard = Svuota gli appunti dopo l'importazione
import-clear-clipboard-hint = Viene cancellato solo l'elemento copiato, non la cronologia della tastiera.
import-clipboard-not-cleared = Non è stato possibile svuotare gli appunti.
import-confirm = Importa il progetto
import-confirm-empty = Crea il progetto
import-sending-title = Importazione in corso
import-sent-count = Voci inviate: { $sent } / { $total }
import-sending-hint = Le spese vengono cifrate su questo dispositivo prima dell'invio. Tieni Counted aperto fino alla fine.
import-failed-title = L'importazione non è riuscita
import-failed-count = { $count ->
    [one] 1 problema.
   *[other] { $count } problemi.
} Non è stato creato nulla. Correggi e riprova.
import-entry = Voce { $number }
import-entry-named = Voce { $number } «{ $name }»
import-field-line = { $field }: { $message }
import-more-problems = e altri { $count }
import-copy-problems = Copia i problemi
import-copy-problems-hint = Se il file l'ha scritto un assistente IA, incollali nella stessa conversazione: saprà correggerlo. Altrimenti, inviali a chi ti ha dato il file.
import-problems-copied = Problemi copiati
import-pick-again = Scegli un altro file
import-paste-again = Incolla di nuovo
import-pick-file = Scegli un file
import-field-project = Progetto
import-field-participants = Partecipanti
import-field-name = Nome
import-field-date = Data
import-field-amount = Importo
import-field-paid-by = Pagato da
import-field-split = Per chi
import-field-type = Tipo
import-field-currency = Valuta
import-field-rate = Tasso di cambio
import-field-category = Categoria
import-field-description = Nota
import-problem-unknown-field = campo sconosciuto «{ $key }»
import-problem-unknown-field-unnamed = un nome di campo non fa parte del formato
import-problem-missing-field = campo «{ $key }» mancante
import-problem-null-field = «{ $key }» è null
import-problem-duplicate-key = «{ $key }» è scritto due volte nello stesso oggetto
import-problem-wrong-shape = questo valore ha il tipo sbagliato
import-problem-shape-paid-by = deve essere un nome o un oggetto di nomi e importi
import-problem-shape-split = deve essere un elenco di nomi, {"{"}"amounts": ...{"}"} o {"{"}"parts": ...{"}"}
import-problem-not-a-participant = «{ $name }» non è un partecipante
import-problem-appears-twice = «{ $name }» compare due volte
import-problem-twins = «{ $first }» e «{ $second }» possono essere confusi
import-problem-hidden = contiene un carattere invisibile ({ $char })
import-problem-too-many-marks = troppi accenti su una stessa lettera
import-problem-empty = è vuoto
import-problem-too-long = più di { $max } caratteri
import-problem-not-positive = deve essere un numero positivo
import-problem-amount-out-of-range = l'importo è fuori intervallo
import-problem-too-many-decimals = più di due decimali
import-problem-bad-date = «{ $value }» deve essere scritto AAAA-MM-GG
import-problem-date-out-of-range = { $value } è fuori intervallo
import-problem-sum-mismatch = il totale ({ $total }) non corrisponde all'importo ({ $expected })
import-problem-bad-parts = le quote devono essere numeri positivi
import-problem-transfer-needs-split = un trasferimento ha bisogno di uno «split»
import-problem-sends-and-receives = «{ $name }» invia e riceve questo trasferimento
import-problem-currency-needs-rate = «currency» ha bisogno di un «rate»
import-problem-same-currency = «{ $code }» è la valuta del progetto
import-problem-unknown-currency = valuta sconosciuta «{ $code }»
import-problem-bad-rate = il tasso di cambio deve essere un numero positivo
import-problem-converted-out-of-range = l'importo convertito è fuori intervallo
import-problem-conversion-mismatch = l'importo non corrisponde all'importo di origine moltiplicato per il tasso di cambio
import-problem-unknown-category = categoria sconosciuta «{ $id }»
import-problem-unknown-type = tipo sconosciuto «{ $value }»
import-problem-too-many-entries = troppe voci: { $count }, al massimo 5000
import-problem-too-many-people = { $count } persone, al massimo 100
import-problem-no-people = nessun partecipante
import-problem-file-total = le voci superano in totale 10.000.000.000.000
import-problem-row-unreadable = illeggibile nell'esportazione: esporta di nuovo il progetto da un dispositivo su cui si apre
import-refused-too-large = Il file o il testo copiato supera i 5 MB. Dividilo in due progetti.
import-refused-not-text = Non è testo. Salvalo di nuovo come file .json.
import-refused-no-code = Gli appunti non contengono alcun codice di importazione. Copia tutta la risposta dell'assistente, poi tocca «Incolla di nuovo».
import-refused-prompt = Gli appunti contengono le istruzioni, non la risposta dell'assistente. Incolla le istruzioni nella conversazione con il tuo assistente, aggiungi le tue spese, poi copia tutta la sua risposta e tocca «Incolla di nuovo».
import-refused-problem-list = Gli appunti contengono l'elenco dei problemi. Incollalo nella conversazione dell'assistente, poi copia la sua risposta corretta.
import-refused-tricount = Gli appunti contengono un link Tricount. Usa invece «Da Tricount».
import-refused-cut-off = La risposta sembra troncata. Chiedi all'assistente un file .json invece del testo.
import-refused-malformed = Il testo non è valido alla riga { $line }, colonna { $column }. Spesso manca una virgola o una virgoletta. Chiedi di nuovo il file all'assistente.
import-refused-too-complex = Il testo è troppo annidato o troppo lungo alla riga { $line }, colonna { $column }.
import-refused-not-counted = Non è un file di importazione Counted.
import-refused-newer-version = Questo file viene da una versione più recente: aggiorna Counted.
import-refused-unreadable = Non è stato possibile leggere il file. Salvalo di nuovo come file .json.
import-clipboard-empty = Gli appunti non contengono testo. Copia di nuovo la risposta. Una password copiata da un gestore di password non viene mai letta.
import-clipboard-denied = Counted non è riuscito a leggere gli appunti. Consenti di incollare quando ti viene chiesto, oppure scegli un file.
import-clipboard-denied-ios = Counted non è riuscito a leggere gli appunti. Consentilo in Impostazioni > Counted > Incolla da altre app, oppure scegli un file.
import-clipboard-blocked-web = Counted non è riuscito a leggere gli appunti. Consenti gli appunti nelle impostazioni di questo sito, oppure scegli un file.
import-unfinished = Importazione non terminata. I saldi saranno incompleti fino alla fine.
import-resume = Riprendi
import-resume-wrong-file = Questo non è il file da cui è partita questa importazione. Scegli di nuovo lo stesso file o copia lo stesso testo.
import-resume-tricount-changed = Questo Tricount è cambiato da quando è iniziata l'importazione. Esci dal progetto e importalo di nuovo.
import-elsewhere = Importazione in corso su un altro dispositivo. I saldi saranno incompleti fino alla fine. Riapri il progetto più tardi.
import-finish-anyway = Termina comunque
import-finish-anyway-warning = Alcune voci potrebbero mancare. Il progetto mostrerà i saldi di ciò che è stato importato.

### Expenses

save = Salva
saving = Salvataggio…
adding = Aggiunta…
link-copied = Link copiato
missing-encryption-key = Chiave di cifratura mancante.
missing-encryption-key-title = Chiave di cifratura mancante
missing-encryption-key-hint = Il link che hai usato non contiene la chiave necessaria per decifrare questo progetto. Usa il link completo condiviso da chi lo ha creato.
project-locked-hint = Questo dispositivo non ha la chiave di questo progetto. Apri il link di condivisione per sbloccarlo.
expenses-unreadable = Alcune voci non sono leggibili su questo dispositivo e sono escluse dai totali. Aggiorna l’app per vederle.
project-unlock = Sblocca
project-no-local-data-hint = Accedi per caricare i dati di questo progetto per la prima volta.
project-gone-hint = È stato eliminato quando l'ultimo partecipante è uscito. Il link di condivisione non funziona più, anche se lo riapri.

expense-add = Aggiungi una spesa
transfer-add = Aggiungi un trasferimento
expense-edit-title = Modifica la spesa
expense-category = Categoria
expense-delete-title = Elimina la spesa
expense-delete-message = «{ $name }» sarà eliminata definitivamente. L'operazione è irreversibile.
expense-inconsistent-amounts = Importi incoerenti
expenses-empty = Nessuna spesa

expense-type-expense = Spesa
expense-type-transfer = Trasferimento
expense-type-gain = Entrata
expense-type-group = Tipo
expense-paid-by = pagata da
expense-sent-by = inviato da

expense-name-required = Il nome è obbligatorio.
expense-amount-not-positive = L'importo deve essere maggiore di 0.
expense-amount-unclear = Importo poco chiaro. Controlla quello in rosso.
expense-no-payer = Seleziona almeno una persona che ha pagato.
expense-no-debtor = Seleziona almeno una persona che deve.
expense-invalid-date = Questa data non è valida.
expense-payers-mismatch = Il totale di chi ha pagato è { $sum }, non corrisponde all'importo della spesa ({ $total }).
expense-debtors-mismatch = Il totale di chi deve è { $sum }, non corrisponde all'importo della spesa ({ $total }).

participants-none = Nessuno
participants-everyone = Tutti ({ $count })
participants-some = { $count } su { $total }
participants-select-all = Seleziona tutti
participants-remaining = Mancano { $amount }
participants-over-by = Eccede di { $amount }
participants-who-paid = Chi ha pagato?
participants-who-received = Chi ha ricevuto?
participants-who-transfers = Chi trasferisce?
participants-who-receives = Chi riceve?
participants-for-whom = Per chi?

stats-total-expenses = Totale spese
stats-my-expenses = Le mie spese

tab-expenses = Spese
tab-balance = Bilancio
tab-reimbursements = Rimborsi
balance-gets-back = Riceve
balance-owes = Deve
balance-settled = In pari
reimbursements-empty-hint = Qui compariranno i rimborsi suggeriti quando i conti non tornano
reimbursement-owes = { $debtor } deve a { $creditor }

user-selection-title = Quale partecipante sei?
user-selection-hint = Scegli il tuo nome dall'elenco.
user-selection-required = Seleziona un partecipante.

edit-project-deferred-new-members = l'aggiunta di nuovi partecipanti
edit-project-deferred-removals = la rimozione di partecipanti
edit-project-offline-deferred = Offline: { $items } verrà applicato alla riconnessione.

export-failed = Esportazione non riuscita: { $reason }

history-expense-added = Spesa aggiunta: { $name }
history-expense-edited = Spesa modificata: { $name }
history-expense-deleted = Spesa eliminata: { $name }
move-expense = Sposta in un progetto
move-expense-title = Sposta in…
move-current = Attuale
move-converted = { $currency }, convertito al tasso del mese
move-note-personal = Sceglierai chi ha pagato e per chi al passaggio successivo. La spesa lascerà Le mie spese.
move-note-group = La spesa lascerà { $project } per tutti i suoi membri e il saldo del gruppo verrà ricalcolato. Sceglierai chi ha pagato e per chi al passaggio successivo.
move-banner = Da { $from } a { $to }
move-submit = Sposta
move-done = Spesa spostata in { $project }
history-expense-moved = Spesa spostata in un altro progetto: { $name }
personal-badge = Personale
move-members =
    { $count ->
        [one] { $count } membro
       *[other] { $count } membri
    }
history-project-edited = Progetto modificato: { $name }
history-name-changed = Nome: «{ $from }» → «{ $to }»
history-description-added = Descrizione aggiunta: «{ $value }»
history-description-removed = Descrizione rimossa: «{ $value }»
history-description-changed = Descrizione: «{ $from }» → «{ $to }»

### Sweep

field-amount = Importo
expense-name-placeholder = Ristorante, spesa…
name-suggestions = Suggerimenti
expense-actions = Azioni sulla spesa
expense-your-share = La tua quota
expense-your-share-value = La tua quota: { $amount } { $currency }
expense-share-percent = { $percent }%
expense-added-by = Aggiunto da { $name } il { $date }
expense-inconsistent-detail = Importi incoerenti: { $paid } pagato, { $owed } dovuto, per una spesa di { $total }. Modifica la spesa per correggerla.
missing-access-key = Chiave di accesso mancante. Apri questo progetto dal suo link di condivisione.
filter-all = Tutto
filter-my-payments = I miei pagamenti
filter-my-debts = Quanto devo
expense-filter-group = Filtro
expenses-search = Cerca spese
expenses-no-match = Nessuna spesa corrisponde.
expenses-search-open = Cerca
expenses-search-clear = Cancella la ricerca
expenses-search-summary =
    { $count ->
        [one] { $count } risultato
       *[other] { $count } risultati
    } · { $total } · tutti i mesi
participants-shares-for = Quote di { $name }
participants-amount-for = Importo per { $name }
participants-unfix = Sblocca l'importo di { $name }
reimbursement-add = Aggiungi un rimborso
project-forget = Rimuovi dal mio elenco
project-history-title = Cronologia
history-kind-add = Aggiunta
history-kind-delete = Eliminazione
history-kind-edit = Modifica
export = Esporta
export-json = Esporta JSON
export-csv = Esporta CSV
share-link = Condividi
copy-link = Copia link
in-app-browser = Continua nel tuo browser: questa app può perdere il progetto.
copy-link-failed = Impossibile copiare il link
open-in-app = Apri nell'app
not-found-title = Pagina non trovata
not-found-back = Torna ai progetti

### Charts

charts-period = Periodo
period-all = Tutto
period-month = Mese
period-3months = 3 mesi
period-year = Anno
period-custom = Person.
charts-tab-categories = Categorie
charts-tab-trends = Andamento
charts-total-spent = Totale speso
charts-avg-per-person = Media per persona
charts-expense-count =
    { $count ->
        [one] { $count } spesa
       *[other] { $count } spese
    }
charts-nothing-to-show = Niente da mostrare
charts-my-share-skipped =
    { $count ->
        [one] 1 progetto non è conteggiato - nessun partecipante scelto, o i dati non sono stati caricati.
       *[other] { $count } progetti non sono conteggiati - nessun partecipante scelto, o i dati non sono stati caricati.
    }

### Categories

category-food = Cibo
category-transport = Trasporti
category-accommodation = Alloggio
category-leisure = Tempo libero
category-shopping = Shopping
category-services = Servizi
category-parties-gifts = Feste e regali
category-other = Altro
categories-manage = Gestisci categorie
categories-title = Categorie
categories-yours = Le tue categorie
categories-builtin = Predefinite
categories-add = Aggiungi una categoria
categories-in-parent = in { $parent }
categories-renamed-from = rinominata · in origine { $name }
categories-hidden-hint = nascosta · le sue spese vanno in { $other }
categories-always-shown = sempre visibile
categories-hidden = Nascosta
categories-new = Nuova categoria
categories-edit = Modifica categoria
categories-parent = Conteggiata in
categories-parent-hint = Nelle statistiche di tutti i tuoi progetti, { $name } conta in { $parent }.
categories-create = Crea
categories-hide = Nascondi questa categoria
categories-hide-hint = Le sue spese appaiono in { $other } per tutti i membri.
categories-delete-title = Eliminare «{ $name }»?
categories-delete-body = Le spese interessate ({ $count }) tornano in { $parent }. Nessuna spesa viene eliminata.
categories-delete-body-unknown = Le sue spese tornano in { $parent }. Nessuna spesa viene eliminata.
categories-delete-warning = La categoria scompare per tutti i membri del progetto.
categories-summary-created = Create: { $count }
categories-summary-renamed = Rinominate: { $count }
categories-summary-hidden = Nascoste: { $count }
categories-summary-default = Nessuna categoria personalizzata
categories-offline = Per gestire le categorie serve la connessione. Riconnettiti e riprova.
categories-error-too-many = Un progetto ha al massimo 20 categorie proprie.
categories-error-full = Questo progetto ha raggiunto il limite di categorie.
categories-error-name = Dai un nome alla categoria.
categories-error-missing = Questa categoria è cambiata nel frattempo. Chiudi e riprova.
history-category-created = Categoria creata: { $name }
history-category-edited = Categoria modificata: { $name }
history-category-deleted = Categoria eliminata: { $name }
default-shares-title = Ripartizione predefinita
default-shares-caption = Quote predefinite quando aggiungi una spesa
default-shares-less = Una quota in meno per { $name }
default-shares-more = Una quota in più per { $name }
default-shares-count =
    { $count ->
        [one] { $count } quota
       *[other] { $count } quote
    }
history-empty = Nessun evento
not-found-hint = Questa pagina non esiste o è stata spostata.
payers-title-paid-by = Pagato da
payers-title-sender = Mittente
payers-title-received-by = Incassato da
gain-rule-notice = D'ora in poi chi riceve un'entrata deve agli altri la loro parte. I saldi di questo gruppo sono cambiati e un gruppo saldato può mostrare di nuovo dei debiti: saldali con un trasferimento.
gain-rule-notice-dismiss = Ho capito
debtors-title-debtors = Deve
debtors-title-recipients = Destinatari
debtors-title-beneficiaries = Beneficiari
debtors-title-for = Per
debtors-title-recipient = Destinatario
expense-split-between = diviso tra { $count }
expense-people =
    { $count ->
        [one] { $count } persona
       *[other] { $count } persone
    }

### Welcome

welcome-title = I tuoi conti riguardano solo te.
welcome-subtitle = Dividi le spese tra amici.
welcome-note = Gratis. Nessun account necessario. Niente pubblicità.
welcome-link-title = Un link, e partecipano tutti.
welcome-link-body = Nessuno deve creare un account.
welcome-link-account = Un account? Mai obbligatorio. Serve a ritrovare i tuoi progetti su un altro dispositivo, invitare gli amici dall'app e condividere i tuoi dati di pagamento.
welcome-demo-project = Weekend a Lione
welcome-private-title = Nessuno può leggere i tuoi conti. Nemmeno noi.
welcome-private-body = Nomi, importi, progetti: tutto viene cifrato sul tuo dispositivo. Solo tu hai la chiave.
welcome-private-names = Nomi
welcome-private-amounts = Importi
welcome-private-projects = Progetti
welcome-scan-title = Fotografa lo scontrino.
welcome-scan-body = Importo, data e categoria si compilano da soli. Tutto avviene sul tuo telefono. La foto non viene conservata.
welcome-eu-title = 100 % europeo
welcome-no-ads = Zero pubblicità
welcome-no-trackers = Zero tracciatori
welcome-step = Passo { $current } di { $total }
welcome-next = Avanti
welcome-skip = Salta
welcome-start = Inizia
welcome-how-it-works = Come funziona esattamente?

### Help

help-intro = Una domanda frequente? Tocca per aprire la risposta.
help-create-project-q = Come creo un progetto?
help-create-project-a = Dalla schermata iniziale tocca il pulsante + in basso. Dai un nome al progetto, scegli la valuta e sei pronto.
help-add-participants-q = Come aggiungo partecipanti?
help-add-participants-a = Apri il progetto e aggiungi i partecipanti dall'elenco dei membri. Ogni partecipante può pagare o dovere in una spesa.
help-share-project-q = Come condivido un progetto?
help-share-project-a = Condividi l'URL del progetto (quello nella barra degli indirizzi). Chiunque abbia il link può vedere e modificare il progetto.
help-add-expense-q = Come aggiungo una spesa?
help-add-expense-a = Dentro un progetto tocca +, inserisci l'importo e indica chi ha pagato e tra chi dividere. Puoi anche scegliere una data diversa da oggi.
help-types-q = Che differenza c'è tra spesa, trasferimento ed entrata?
help-types-expense = - un acquisto fatto da una persona e diviso tra più persone.
help-types-transfer = - un rimborso da una persona a un'altra, senza divisione.
help-types-gain = - una somma ricevuta (rimborso, regalo) che spetta a più persone: chi l'ha ricevuta deve agli altri la loro parte.
help-gain-filter-q = Dove trovo un'entrata nei filtri?
help-gain-filter-a = Un'entrata che hai ricevuto è in «Quanto devo»: devi agli altri la loro parte. Un'entrata di cui hai una parte è in «I miei pagamenti».
help-past-date-q = Posso datare una spesa nel passato?
help-past-date-a = Sì, il campo data è libero. La data di creazione del record è conservata a parte.
help-who-owes-q = Come fa Counted a calcolare chi deve cosa?
help-who-owes-a = Counted calcola il saldo netto di ogni partecipante (quanto ha anticipato meno quanto deve), poi propone la serie di bonifici più breve per chiudere tutti i conti.
help-minimal-transfers-q = Perché il numero di bonifici suggeriti è minimo?
help-minimal-transfers-a = L'algoritmo abbina prima i saldi che si compensano esattamente, poi tratta gli altri dal creditore più grande al debitore più grande. Risultato: meno trasferimenti per sistemare tutto.
help-import-tricount-q = Come importo un progetto da Tricount?
help-import-tricount-a = Dalla schermata iniziale tocca il pulsante «+» in basso, poi
help-import-tricount-b = Incolla il link di condivisione del Tricount da importare.
help-import-json-q = Come importo spese da un'altra app o da un foglio di calcolo?
help-import-json-a = Counted legge un file JSON nel suo formato di importazione, e un assistente IA può scriverlo partendo da quasi tutto. Tocca «+», poi «Importa un progetto» e «Copia le istruzioni per un assistente IA», oppure scegli un file che hai già.
help-encryption-q = I miei dati sono cifrati?
help-encryption-a = Sì. Counted unisce due garanzie:
help-encryption-e2ee-term = Cifratura end-to-end
help-encryption-e2ee-def = - tutto ciò che passa tra te e il server viaggia cifrato.
help-encryption-zero-term = Zero accesso
help-encryption-zero-def = - cifri i dati prima di inviarli e il server conserva solo testo cifrato. Non abbiamo modo di leggerlo.
help-encryption-see = Per i dettagli vedi l'
help-forgot-password-q = Cosa succede se dimentico la password?
help-forgot-password-warning = Nessuno può recuperarla al posto tuo.
help-forgot-password-a = La tua password protegge le tue chiavi di cifratura e non ci viene mai inviata: nessuno - noi compresi - può decifrare i tuoi progetti al posto tuo. Conservala bene, meglio in un gestore di password.
help-forgot-password-recovery = La tua chiave di recupero, creata nelle Impostazioni, ti permette di scegliere una nuova password e ritrovare tutto. Senza chiave di recupero, una password dimenticata cancella preferenze, dati di pagamento e codici degli amici.
help-archive-delete-q = Come archivio o elimino un progetto?
help-archive-delete-a = Dalla schermata del progetto apri il menu e scegli
help-archive-delete-b = per nasconderlo conservandolo. Un progetto viene eliminato definitivamente solo quando l'ultimo partecipante lo lascia.
help-delete-account-q = Come elimino il mio account?
help-delete-account-a = Apri le Impostazioni e usa «Elimina il mio account». È immediato e irreversibile.
help-contact = Un'altra domanda? Scrivici a

# Receipt scanning (mobile only)
expense-scan = Scansiona uno scontrino
scan-in-progress = Lettura dello scontrino…
scan-error-capture = Impossibile scattare la foto. Riprova, oppure inserisci la spesa a mano.
scan-error-unreadable = Niente di leggibile su questo scontrino. Inserisci la spesa a mano.
scan-check-amount = Controlla il totale: non era stampato chiaramente.
scan-take-photo = Scatta una foto
scan-choose-photo = Scegli una foto

update-required-title = Aggiornamento necessario
update-required-body = Questa versione di Counted è troppo vecchia per comunicare con il server. Aggiornala per continuare a usare l'app.
update-required-button = Aggiorna

### Common (aggiunte)

confirm = Conferma
copy = Copia
field-date = Data
date-today = Oggi
date-yesterday = Ieri

### Errors (amici)

error-identity-taken = Un altro account ha già rivendicato questo partecipante.
error-self-friend-request = Non puoi aggiungere te stesso come amico.
error-not-a-friend = Puoi invitare solo persone dalla tua lista di amici.
error-friend-has-no-key = Questo amico non ha ancora aperto l'ultima versione dell'app. Chiedigli di accedere una volta, poi riprova.
error-friend-request-not-found = Questa richiesta di amicizia non esiste più.
error-invitation-not-found = Questo invito non esiste più.
error-too-many-friend-requests = Troppe richieste di amicizia per ora. Riprova domani.
error-too-many-invitations = Troppi inviti in sospeso.
error-invalid-kdf-salt = Le impostazioni di crittografia non sono valide. Aggiorna l'app e riprova.
error-mixed-project-batch = Questi partecipanti non fanno tutti parte dello stesso progetto.
error-invalid-payload = Questa versione dell'app ha inviato dati che il server non accetta. Aggiornala e riprova.
error-invalid-public-key = La tua chiave di crittografia non è valida. Aggiorna l'app e riprova.
error-display-name-stale = Il tuo nome è stato modificato su un altro dispositivo. Riprova.
error-payment-methods-stale = I tuoi dati di pagamento sono stati modificati su un altro dispositivo. Ricarica e riprova.

### Payment methods (condivisione)

payment-method-copy = Copia { $name }
payment-method-copied = Copiato.
payment-method-copy-failed = Impossibile copiare: seleziona il testo e copialo a mano.

### Expenses (valuta, importo)

expense-category-auto = Auto · { $emoji }
emoji-picker-label = Emoji
emoji-none = Nessuna emoji
expense-currency = Valuta dell'importo
amount-op-add = Più
amount-op-subtract = Meno
amount-op-multiply = Per
amount-op-divide = Diviso
amount-op-equals = Uguale
amount-op-done = Fine
expense-rate = Tasso di cambio (facoltativo)
expense-rate-hint = Lascia vuoto per usare il tasso della Commissione europea (InforEuro) di { $month }: 1 { $from } = { $rate } { $to }.
expense-rate-invalid = Inserisci un tasso di cambio maggiore di 0.
expense-rate-unavailable = Nessun tasso automatico disponibile: inseriscilo a mano.
expenses-show-more = Mostra altre ({ $count } rimanenti)
expense-converted-from = Pagato { $amount } { $from } · 1 { $from } = { $rate } { $to }
project-currency = Valuta
project-currency-locked = La valuta viene fissata alla creazione del progetto.
currency-search = Cerca una valuta
project-gone-title = Questo progetto non esiste più
participants-by-shares = Per quote
split-amounts = Importi

### Reimbursements

reimbursements-empty-title = Conti in pari!
reimbursement-record = Salda
settlement-recorded = Saldo registrato.
reimbursement-pay-with = Paga
reimbursement-pay-shared-by-title = Condiviso da { $name }
reimbursement-pay-check-recipient = Controlla il nome del destinatario mostrato dalla tua app prima di inviare.
reimbursement-pay-title = Paga { $name }
reimbursements-mine-title = Devi
reimbursements-others-title = Altri rimborsi

### Identity

identity-claimed = Collegato a un account
identity-claimed-by = Account di { $name }
identity-taken-repick = Un altro account ha rivendicato il partecipante che stavi usando. Scegline un altro.
participant-gone-repick = Il partecipante che stavi usando è stato rimosso da questo progetto. Scegline un altro.

### Edit project

edit-project-title = Modifica il progetto
edit-project-new-badge = nuovo

### Charts (aggiunte)

charts-project = Progetto
charts-all-projects = Tutti i progetti
charts-date-from = Dal
charts-date-to = Al
charts-total = Totale
charts-tab-people = Persone
charts-tab-projects = Progetti
charts-scope = Spese di chi
charts-scope-group = Gruppo
charts-scope-me = Io
charts-currency = Valuta
charts-my-share = La mia quota
charts-share-of-total = { $pct }% di { $total }
charts-i-paid = Ho pagato
charts-paid-more = { $amount } più della mia quota
charts-paid-less = { $amount } meno della mia quota
charts-paid-even = Esattamente la mia quota
charts-part-title = La tua parte di ogni categoria
charts-part-desc = In grigio quanto ha speso il gruppo, a colori quanto hai consumato tu.
charts-breakdown-title = Ripartizione per categoria
charts-breakdown-desc = Tocca una fetta o una riga per vederne le spese.
charts-of-total = { $amount } su { $total }
charts-show-all = Mostra tutto ({ $count })
charts-show-less = Mostra meno
charts-spend-title = Spese nel tempo
charts-group-by = Raggruppa per
bucket-day = Giorno
bucket-week = Settimana
bucket-month = Mese
charts-avg = media
charts-cat-title-day = { $category }, giorno per giorno
charts-cat-title-week = { $category }, settimana per settimana
charts-cat-title-month = { $category }, mese per mese
charts-cat-desc = Scegli una categoria per seguirla nel tempo.
charts-running-title = Totale progressivo
charts-running-desc = Dal { $date }.
charts-avg-per-day = { $amount } / giorno in media
charts-avg-per-week = { $amount } / settimana in media
charts-avg-per-month = { $amount } / mese in media
charts-people-title = Chi ha sostenuto il gruppo
charts-people-desc = Quanto ha pagato ciascuno, accanto a quanto ha consumato.
charts-paid = Pagato
charts-fair-share = Quota giusta
charts-you = (tu)
charts-net-more = ha pagato di più
charts-net-less = ha pagato di meno
charts-balance-title = Il tuo saldo nel tempo
charts-balance-desc = Sopra la linea il gruppo ti deve. Sotto, sei tu a dovere al gruppo.
charts-owed = Ti devono
charts-owe = Devi
charts-projects-title = La tua quota, per progetto
charts-projects-desc = I totali restano per valuta.
history-by = Di { $name }

### Notifications

notifications-label = Notifiche
notifications-title = Notifiche
notifications-empty = Niente di nuovo
notifications-reminder = Devi { $amount } in { $project }

### Friends

friends-title = Amici
friends-signedout-title = Invita i tuoi amici senza link
friends-add-title = Aggiungi un amico
friends-add-from-project = Aggiungi come amico
friends-status-friend = Amici
friends-status-sent = Inviata
friends-request-sent = Richiesta inviata
friends-no-account-key = Accedi di nuovo per gestire i tuoi amici su questo dispositivo.
friends-incoming-title = Richieste
friends-accept = Accetta
friends-decline = Rifiuta
friends-list-title = I miei amici
friends-remove = Rimuovi
friends-remove-confirm-title = Rimuovi amico
friends-remove-confirm-message = { $email } non sarà più tra i tuoi amici, e tu non sarai più tra i suoi. Ognuno di voi potrà inviare una nuova richiesta in seguito.
friends-no-key = Non ancora pronto
friends-key-mismatch = Il server ha inviato per il tuo account una chiave pubblica che non corrisponde alla tua chiave privata. Il tuo codice di sicurezza è nascosto e gli inviti sono disattivati su questo dispositivo: qualcuno potrebbe manomettere il server.
keypair-mismatch = Le chiavi che il server ha inviato per il tuo account non corrispondono a quelle di questo dispositivo. Inviti e cambi di chiave sono disattivati qui finché non corrispondono: qualcuno potrebbe manomettere il server.
friends-outgoing-title = Inviate
friends-notify = Avvisa con un messaggio
friends-notify-message = Passo a Counted per le nostre spese condivise. Iscrizione gratuita su https://counted.fr con l'indirizzo { $email }: la mia richiesta di amicizia aspetta lì.
friends-notify-copied = Messaggio copiato
friends-notify-copy-failed = Impossibile copiare il messaggio
guests-hint-later = Più tardi
invite-friends-title = Invita amici
invite-friends-hint = La chiave del progetto viene cifrata per ogni amico su questo dispositivo. Il server non la vede mai.
invite-friends-empty = Ancora nessun amico da invitare.
invite-friends-button = Invita
invite-sent = { $count ->
    [one] Invito inviato
   *[other] { $count } inviti inviati
}
invitation-badge = Invito
invitation-to = Unisciti a «{ $name }»
invitation-to-unnamed = Unisciti a un progetto
invitation-unreadable = Questo invito non può essere aperto su questo dispositivo
invitation-from = Da { $email }
invitation-accept = Unisciti
invitation-decline = Rifiuta

# Participants in the create and edit modals, and the "who are you?" picker - see
# docs/plans/friends.md §11.
participants-you-badge = Tu
participants-others = Altri partecipanti
participants-removed = Rimossi
participant-restore = Ripristina
participants-duplicate = «{ $name }» è già nell'elenco.
participants-input-label = Aggiungi un amico o scrivi un nome
participants-input-placeholder = Un amico o un nome qualsiasi
participants-suggest-friend = Amico · entra come «{ $name }», riceve un invito
participants-suggest-not-ready = Amico · non ancora pronto
participants-suggest-guest = Aggiungi «{ $text }»
participants-suggest-guest-sub = Ospite
participants-friends = I tuoi amici
participants-all-friends = Tutti gli amici
participants-invite-badge = Da invitare
participants-guest-badge = Ospite
participants-rename = Rinomina { $name }
participants-remove = Rimuovi { $name }
participants-rename-label = Nuovo nome
participants-rename-save = Salva il nome
participants-rename-hint = Il nome che tutti vedono in questo progetto. L'invito va comunque a { $email }.
participants-invited-badge = Invitato
participants-invited-sub = { $email } · non ancora accettato
participants-invited-pending = Invito non ancora accettato
participants-unlinked = Non collegato a un account
add-project-create-invite = Crea e invita { $count }
edit-project-save-invite = Salva e invita { $count }
edit-project-you-are = In questo progetto sei { $name }
edit-project-no-identity = Non hai ancora scelto chi sei
edit-project-switch = Cambia
edit-project-choose = Scegli
invite-failed = Questi inviti non sono stati inviati: { $emails }
invite-waiting = Questi amici devono aprire Counted una volta prima di poter essere invitati: { $emails }
key-offer-title = Aprire { $name }?
key-offer-body = Hai ricevuto un nuovo accesso a questo progetto. Accettalo se viene da una persona che conosci.
key-offer-use = Apri
invite-again = Invita di nuovo
friend-picker-title = Aggiungi amici
user-selection-invited-hint = { $email } ti ha invitato in «{ $project }».
user-selection-suggested = Suggerito
user-selection-suggested-sub = { $email } ti ha aggiunto con questo nome
user-selection-confirm-as = Sono { $name }
user-selection-missing = Il tuo nome non c'è? Chiedi a un partecipante di aggiungerti nelle impostazioni del progetto.

## Spese ricorrenti

repeat-label = Ripeti
repeat-none = Non si ripete
repeat-weekly = Ogni settimana
repeat-biweekly = Ogni 2 settimane
repeat-monthly = Ogni mese
repeat-quarterly = Ogni 3 mesi
repeat-yearly = Ogni anno
repeat-every-weeks = Ogni { $count } settimane
repeat-every-months = Ogni { $count } mesi
repeat-every-years = Ogni { $count } anni
repeat-custom = Personalizzato…
repeat-every = Ogni
repeat-unit-weeks = settimane
repeat-unit-months = mesi
repeat-unit-years = anni
repeat-on-weekday = di { $weekday }
repeat-on-day = il giorno { $day }
repeat-on-day-month = il { $day } { $month }
repeat-month-end = Nei mesi più corti cade l’ultimo giorno.
repeat-ends = Termina
repeat-ends-never = Mai
repeat-ends-on = In una data
repeat-ends-after = Dopo
repeat-fewer = Meno
repeat-more = Più
repeat-last-on = l’ultima il { $date }
repeat-variable = L’importo cambia ogni volta
repeat-variable-hint = Ognuna viene aggiunta con l’ultimo importo e segnata «da confermare».
repeat-done = Fatto
repeat-no-end = Senza fine
repeat-until = Fino al { $date }
repeat-occurrences = Ripetizioni: { $count }
repeat-offline = Serve una connessione. La spesa può comunque essere aggiunta.
repeat-foreign = Si ripete per { $amount } { $currency }, convertiti una volta al cambio di oggi. Riceverai un avviso se il cambio varia di più del 5%.
repeat-backfill = Inizia nel passato. Spese aggiunte ora: { $count }.
add-and-repeat = Aggiungi e ripeti
weekday-1 = lunedì
weekday-2 = martedì
weekday-3 = mercoledì
weekday-4 = giovedì
weekday-5 = venerdì
weekday-6 = sabato
weekday-7 = domenica
recurring-title = Spese ricorrenti
recurring-strip = Spese ricorrenti: { $count }
recurring-next = Prossima: { $name }, { $date }
recurring-to-confirm = Da confermare: { $count }
recurring-per-month = Al mese, circa
recurring-your-share = La tua quota
recurring-active = Attive
recurring-paused = In pausa
recurring-finished = Terminate
recurring-paid-by = pagata da { $name }
recurring-next-on = Prossima il { $date }
recurring-progress = { $done } di { $total }
recurring-rate-badge = Cambio variato del { $percent }%
recurring-empty = Ancora nulla si ripete. Scegli «Ripeti» quando aggiungi una spesa: affitto, abbonamenti, bollette.
recurring-next-ones = Prossime
recurring-added-so-far = Aggiunte finora
recurring-set-up-by = Creata da
recurring-pause = Metti in pausa
recurring-resume = Riprendi
recurring-stop = Interrompi la ripetizione
recurring-stop-title = Interrompere «{ $name }»?
recurring-stop-message = Non si ripeterà più. Le spese già aggiunte restano.
recurring-resume-title = Riprendere «{ $name }»?
recurring-resume-message = Prossima il { $date }. Le date saltate durante la pausa non vengono aggiunte.
recurring-edit-title = Modifica spesa ricorrente
recurring-edit-banner = Le modifiche valgono dal { $date }. Le spese già aggiunte restano come sono.
recurring-next-on-label = Prossima il
recurring-next-too-early = La prossima data deve venire dopo l’ultima spesa già aggiunta.
recurring-use-stop = Per terminarla, usa «Interrompi la ripetizione» sulla spesa ricorrente.
recurring-drift = Il cambio { $currency } è variato del { $percent }% dalla creazione. Ognuna viene ancora aggiunta per { $amount } { $project_currency } (1 { $currency } = { $rate }). Al cambio di oggi sarebbero { $today_amount } { $project_currency }.
recurring-use-rate = Usa il cambio di oggi
recurring-keep = Mantieni { $amount } { $currency }
recurring-added = Spese ricorrenti aggiunte: { $count }
recurring-blocks-removal = { $name } non può ancora essere rimosso: fa parte di { $rules }. Togli { $name } da queste spese o interrompile, poi salva di nuovo.
history-recurring-added = Aggiunta automaticamente: { $name } ({ $date })
history-recurring-created = Spesa ricorrente creata: { $name }
history-recurring-edited = Spesa ricorrente modificata: { $name }
history-recurring-paused = Spesa ricorrente messa in pausa: { $name }
history-recurring-resumed = Spesa ricorrente ripresa: { $name }
history-recurring-stopped = Spesa ricorrente interrotta: { $name }
occurrence-recurring = Spesa ricorrente
occurrence-auto = Aggiunta automaticamente da una spesa ricorrente.
occurrence-auto-next = Aggiunta automaticamente da una spesa ricorrente. Prossima il { $date }.
occurrence-auto-stopped = Aggiunta automaticamente da una spesa ricorrente poi interrotta.
occurrence-manage = Gestisci
estimate-badge = Da confermare
planned-badge = Previsto
catch-up-add = Aggiungi { $day }
evening-reminder-offer = Un promemoria alle { $time }?
evening-reminder-no = No, grazie
evening-reminder-yes = Sì
evening-reminder-title = Promemoria serale
evening-reminder-time = Ora del promemoria
evening-reminder-text = Una spesa oggi?
category-parts-title = Più categorie
category-parts-single = Solo una
category-parts-add = Categoria
category-parts-too-much = Le categorie raggiungono o superano l'importo totale.
category-parts-row = { $category } · { $count } categorie
wallets-title = Carte e conti
wallets-unspecified = Non specificato
wallets-groups = Gruppi
wallets-error-too-many = Otto al massimo: prima archiviane uno.
wallet-sheet-title = Carta o conto
wallet-deferred = Addebito differito
wallet-debit-day = Addebito il giorno
wallet-debit-on = Addebito il { $day } { $month }
wallet-paid-with = Pagato con
wallet-archive = Archivia
wallets-offline = Per gestire carte e conti serve la connessione. Riconnettiti e riprova.
wallets-error-name = Dagli un nome.
wallets-error-missing = Nel frattempo è cambiato. Chiudi e riprova.
history-wallet-added = Carta o conto aggiunto: { $name }
history-wallet-edited = Carta o conto modificato: { $name }
history-wallet-archived = Carta o conto archiviato: { $name }
expense-pending = In attesa
estimate-title = Importo da confermare.
estimate-body = Aggiunta con l’importo precedente. Inserisci quello reale quando arriva.
estimate-confirm = Conferma importo
apply-to = Applica a
apply-this-only = Solo questa spesa
apply-and-next = Questa e le successive
apply-and-next-hint = La spesa ricorrente cambia dal { $date }
apply-rule-failed = La spesa è stata salvata, ma la spesa ricorrente non è stata modificata.
occurrence-delete-message = «{ $name }» del { $date } sarà eliminata definitivamente. La ripetizione continua e questa data non tornerà.
occurrence-delete-one = Elimina solo questa
occurrence-delete-stop = Elimina e interrompi la ripetizione
error-recurring-clock = L’orologio di questo dispositivo è avanti. Controlla data e ora.
error-recurring-not-found = Questa spesa ricorrente non esiste più.
error-recurring-stale = Qualcuno ha modificato questa spesa ricorrente nel frattempo. È stata ricaricata: controllala e salva di nuovo.
error-too-many-recurring = Questo progetto ha già 50 spese ricorrenti. Interrompine una che non ti serve più per aggiungerne un’altra.
error-user-in-recurring = Questo partecipante fa parte di una spesa ricorrente. Toglilo da essa o interrompila prima.

home-owed-to-you = Ti devono
home-you-owe = Devi
home-details-show = Vedi dettaglio
home-details-hide = Nascondi dettaglio
home-all-settled = Tutto saldato
home-pay = Paga
home-remind = Ricorda
home-remind-message = Piccolo promemoria: ci sono ancora rimborsi da saldare in { $project }.
home-remind-sent = Promemoria inviato
home-row-owed = ti devono
home-row-owe = devi
home-row-settled = In pari
home-row-quits = Sei in pari
home-row-pending =
    { $count ->
        [one] { $count } rimborso in sospeso
       *[other] { $count } rimborsi in sospeso
    }
home-totals-partial = Esclusi i progetti senza tasso di cambio
error-account-key-changed = La chiave del tuo account è cambiata su un altro dispositivo. Accedi di nuovo per continuare.
settings-security = Sicurezza
settings-change-password-hint = I tuoi progetti e i tuoi dati restano come sono. Gli altri tuoi dispositivi vengono disconnessi.
change-password-title = Cambia la tua password
change-password-current = Password attuale
change-password-new = Nuova password
change-password-confirm = Conferma la nuova password
change-password-mismatch = Le due nuove password non coincidono.
change-password-submit = Cambia password
change-password-submitting = Modifica in corso…
change-password-done = Password cambiata. Gli altri tuoi dispositivi sono stati disconnessi.
error-rotation-incomplete = Il tuo account è cambiato nel frattempo. Riprova.
error-key-lifecycle-unavailable = Non ancora disponibile: prima tutti devono avere l’ultima versione dell’app.
compromised-title = Cambia password e chiavi
compromised-body = La tua password e le chiavi del tuo account vengono sostituite e tutti gli altri dispositivi vengono disconnessi. I tuoi amici vedranno cambiare il tuo codice di sicurezza: confrontalo di nuovo con loro.
compromised-switch = La mia password potrebbe essere stata compromessa
compromised-switch-hint = Sostituisce anche le chiavi del tuo account.
compromised-recovery-note = Riceverai una nuova chiave di recupero.
compromised-submit = Sostituisci password e chiavi
compromised-done = Password e chiavi dell’account sostituite. Chiedi ai tuoi amici di confrontare il tuo nuovo codice di sicurezza.
friends-code-matches = Il codice corrisponde
friends-code-trusted = Codice confermato.
settings-recovery-key = Chiave di recupero
settings-recovery-key-pending = Una nuova chiave la sostituisce il { $when }. Non sei stato tu? Annullala con la tua chiave attuale.
settings-recovery-key-pending-new = La tua nuova chiave vale dal { $when }.
recovery-key-cancel-replacement = Annulla la nuova chiave
recovery-key-title = La tua chiave di recupero
recovery-key-body = Scrivila o salvala dove solo tu puoi arrivare. Counted non può mostrarla di nuovo né recuperarla per te.
recovery-key-copy = Copia
recovery-key-copied = Copiata
recovery-key-save = Salva come file
recovery-key-print = Stampa
recovery-key-next = Continua
recovery-key-confirm-last = Per controllare di aver copiato bene la chiave, scrivi i suoi ultimi 4 caratteri.
recovery-key-confirm-mismatch = I caratteri non corrispondono. Controllali e riprova.
recovery-key-password-body = Inserisci la password per salvare la chiave nel tuo account.
recovery-key-submit = Salva la chiave
recovery-key-done = Chiave di recupero salvata.
recovery-key-replacement-done = Nuova chiave salvata. Sostituisce l’attuale tra 72 ore; fino ad allora l’attuale funziona ancora.
recovery-key-field = Chiave di recupero
recovery-key-file-intro = Chiave di recupero di Counted
recovery-key-cancel-done = La nuova chiave è stata annullata.
recovery-check-body = Scrivi o incolla la tua chiave di recupero una volta.
recovery-check-open-file = Apri file
recovery-check-done = Fatto
compromised-new-key = Salva ora la tua nuova chiave di recupero: sostituisce la vecchia.
pending-reset-title = Ripristino richiesto
pending-reset-body = Ha effetto il { $when }. Non sei stato tu? Annullalo con la tua password.
pending-reset-cancel = Annulla il ripristino
pending-reset-cancelled = Il ripristino è stato annullato.
undelivered-notice-title = Email di sicurezza non inviata
undelivered-password-changed = La tua password è stata cambiata
undelivered-recovery-key-set = Chiave di recupero creata
undelivered-recovery-key-replacement = Nuova chiave di recupero richiesta
undelivered-reset-requested = Ripristino dell’account richiesto
undelivered-reset-cancelled = Ripristino annullato
undelivered-account-recovered = Account recuperato
undelivered-reset-undone = Account tornato com’era
undelivered-account-disabled = Account disattivato
login-forgot = Password dimenticata?
forgot-title = Password dimenticata
forgot-body = Inserisci la tua email. Se ha un account, inviamo un link per scegliere una nuova password.
forgot-submit = Invia il link
forgot-sent = Se questo indirizzo ha un account, un link è in arrivo. Scade tra 24 ore.
reset-title = Recupera il tuo account
reset-with-key-body = Inserisci la chiave di recupero e una nuova password: tutto torna com’era.
reset-submit-key = Recupera il mio account
reset-no-key = Non ho la mia chiave di recupero
reset-without-key-title = Ripristina senza la chiave di recupero
reset-without-key-body = Il tuo account riparte con una nuova password tra 72 ore. I progetti tornano dai tuoi dispositivi e dai link di condivisione; preferenze, dati di pagamento e codici degli amici no. Fino ad allora la password attuale funziona ancora e può annullare il ripristino.
reset-name = Il tuo nome
reset-submit-request = Ripristina il mio account
reset-requested = Fatto. La nuova password funziona dal { $when }. Fino ad allora quella attuale funziona ancora e può annullarlo.
reset-pending-already = Un ripristino è già in attesa fino al { $when }. Una nuova richiesta fa ripartire le 72 ore.
recovered-done = Il tuo account è tornato. Gli altri tuoi dispositivi sono stati disconnessi.
session-ended = La sessione è terminata. Accedi di nuovo: i tuoi progetti sono ancora qui.
login-reset-undoable = Questa password è stata sostituita da un ripristino negli ultimi 30 giorni. Se non l’hai chiesto, annullalo: il tuo account torna com’era.
login-undo-reset = Annulla il ripristino
reset-undone = Il ripristino è annullato. Il tuo account è tornato com’era.
error-reset-pending = Questa nuova password funziona quando il ripristino diventa effettivo, 72 ore dopo la richiesta.
error-reset-blocks-key-change = Un ripristino di questo account è in attesa. Questa modifica torna possibile quando il ripristino avrà effetto o sarà annullato.
error-account-disabled = Questo account è stato eliminato poco dopo un ripristino e attende la cancellazione. La password precedente può ancora annullare il ripristino.
error-deletion-held = Un ripristino o un cambio di chiave è in sospeso. Per eliminare ora, inserisci la chiave di recupero che avevi prima.
error-recovery-key-invalid = Questa chiave di recupero non apre questo account.
error-recovery-key-held = Questa nuova chiave non è ancora attiva.
error-project-key-required = Questo progetto richiede la sua chiave. Riaprilo dal suo link di condivisione.
names-or = { $first } o { $last }
participants-admin-badge = Admin
edit-project-succession = Se il progetto resta senza admin, lo diventa il membro con account presente da più tempo.
member-sheet-account = Membro con account
member-actions = Azioni per { $name }
member-make-admin = Rendi admin
member-make-admin-hint = Potrà cambiare la chiave del progetto e rimuovere qualcuno.
member-made-admin = { $name } ora è admin.
group-security = Sicurezza del progetto
group-security-admin = Sicurezza del progetto · sei admin
group-rotate = Cambia la chiave del progetto
group-rotate-hint = Se il link del progetto è stato compromesso: chi ha il vecchio link non avrà più accesso al progetto.
group-remove = Rimuovi qualcuno dal progetto
group-remove-hint = Toglie l’accesso alla persona e cambia la chiave nello stesso momento.
group-admins-only = Riservato agli admin.
group-admins-only-account = Riservato agli admin, che hanno un account.
group-ask-admin = Chiedi a { $names }, admin del progetto.
group-ask-admins = Chiedi a { $names }, che amministrano il progetto.
group-ask-an-admin = Chiedi a una delle persone che amministrano il progetto.
group-with-account = Con un account
group-free = Gratis
group-sign-in-hint = { $names }, che amministra il progetto, potrà poi darti il ruolo.
group-sign-in-hint-any = Chi amministra il progetto potrà poi darti il ruolo.
group-no-admin = Questo progetto non ha admin, quindi la sua chiave non può cambiare.
group-hide = Nascondi qualcuno
group-hide-hint = Nasconde la persona dagli elenchi senza toglierle l’accesso: il link e la chiave restano validi.
group-recreate-hint = Questo progetto non ha admin. Per rimuovere qualcuno, crea un nuovo progetto.
group-recreate = Crea un nuovo progetto
group-no-admin-yet = Questo progetto non ha ancora admin.
group-creator-hint = Solo tu puoi diventare admin di questo progetto, creando un account.
group-creator-elsewhere-hint = Solo la persona che ha creato il progetto può diventarne admin, creando un account. Altrimenti, crea un nuovo progetto per rimuovere qualcuno.
member-revoke-admin = Togli il ruolo di admin
member-revoke-admin-hint = Non potrà più cambiare la chiave del progetto né rimuovere nessuno.
member-revoked-admin = { $name } non è più admin.
member-step-down = Smetti di essere admin
member-step-down-hint = Non potrai più cambiare la chiave del progetto né rimuovere nessuno.
member-stepped-down = Non sei più admin.
member-remove = Rimuovi dal progetto
member-remove-hint = Cambia la chiave del progetto: { $name } non potrà leggere niente di nuovo.
member-hide = Nascondi dagli elenchi
error-user-not-admin = Questo membro non è admin.
error-creator-proof-invalid = Questo dispositivo non ha creato questo progetto.
error-project-has-admin = Questo progetto ha già un admin.
error-stale-rev = Questo è stato modificato su un altro dispositivo nel frattempo. Riprova.
error-rev-required = Per salvare questa modifica serve una versione più recente dell’app. Aggiorna l’app.
participants-reloaded = Qualcuno ha modificato i partecipanti nel frattempo. Sono stati ricaricati: controllali e salva di nuovo.
participants-reload-unreadable = Alcuni partecipanti non si possono leggere su questo dispositivo, quindi le modifiche ai partecipanti non sono state salvate. Riapri il progetto.
error-not-project-admin = Solo chi amministra il progetto può farlo.
error-user-not-claimed = Questa persona non ha un account, quindi non può essere admin.
error-project-key-rotated = La chiave del progetto è cambiata. Chiedi il nuovo link a un membro.
error-project-rotating = La chiave del progetto sta cambiando. Riprova tra un momento.
error-rotation-expired = Questo cambio di chiave ha richiesto troppo tempo ed è stato annullato. Ricomincia.
error-rotation-rows-changed = Il progetto è cambiato durante il cambio di chiave. Ricomincia.
project-rotated-title = Non hai più accesso a questo progetto
project-rotated-body = La chiave di questo progetto è stata cambiata. Chiedi il nuovo link a chi lo amministra.
store-locked-title = I tuoi dati salvati sono bloccati
store-locked-body = Counted non è riuscito ad aprire i dati salvati su questo telefono. Sblocca il telefono, poi riprova.
store-lost-title = Questo telefono ha perso la chiave dei suoi dati
store-lost-body = Counted non può più aprire i dati salvati su questo telefono. Reimpostalo per ricominciare: i progetti salvati nel tuo account tornano quando accedi.
store-retry = Riprova
store-reset = Reimposta questo telefono
store-reset-warning = I progetti non salvati in un account andranno persi per sempre.
store-reset-confirm = Reimposta e perdili
store-memory-title = Questo telefono non può proteggere i tuoi dati
store-memory-body = Counted non ci salva nulla. Accedi ogni volta che apri l’app e ritrovi i tuoi progetti.
set-aside-title = Progetti mancanti trovati: { $count }
set-aside-delete-title = Eliminare questi progetti?
set-aside-delete-message = Questo dispositivo li perderà per sempre.
project-rotated-open-link = Apri un link
rotation-remove-title = Rimuovere { $name } dal progetto?
rotation-rotate-title = Cambiare la chiave del progetto?
rotation-remove-body = Rimuovere un membro comporta la creazione di una nuova chiave. Dovrai condividere il nuovo link con le persone senza account.
rotation-rotate-body = Con il vecchio link non si potrà più accedere al progetto. Dovrai condividere il nuovo link con le persone senza account.
rotation-boxed =
    { $count ->
        [0] Nessun altro membro riceverà la chiave automaticamente
        [one] { $count } membro riceverà la chiave automaticamente
       *[other] { $count } membri riceveranno la chiave automaticamente
    }
rotation-by-link-title = Persone a cui dovrai inviare il nuovo link
rotation-by-link-hint = Queste persone non hanno un account. Invierai loro il link subito dopo.
rotation-names-and = { $first } e { $last }
rotation-names-and-others =
    { $names } e { $count ->
        [one] un’altra persona
       *[other] altre { $count } persone
    }
rotation-confirm-remove = Rimuovi e cambia la chiave
rotation-confirm-rotate = Cambia la chiave
claims-reset = Reimposta chi è chi
claims-reset-title = Reimpostare chi è chi?
claims-reset-body = Ogni membro conferma di nuovo il proprio partecipante.
claims-reset-first = Prima reimposta chi è chi
claims-unsynced = In attesa di una sincronizzazione
claims-readable = Chi è chi è di nuovo leggibile
rotation-sealed =
    { $count ->
        [one] { $shown } elemento cifrato di nuovo
       *[other] { $shown } elementi cifrati di nuovo
    }
rotation-done-title = Nuova chiave attiva
rotation-done-removed = { $name } non fa più parte del progetto.
rotation-done-rotated = La chiave del progetto è cambiata.
rotation-done-boxed =
    { $count ->
        [0] Nessun altro membro ha ricevuto la chiave automaticamente.
        [one] { $count } membro ha ricevuto la chiave automaticamente.
       *[other] { $count } membri hanno ricevuto la chiave automaticamente.
    }
rotation-new-link =
    { $count ->
        [0] Nuovo link del progetto
        [one] Nuovo link da inviare · { $count } persona senza account
       *[other] Nuovo link da inviare · { $count } persone senza account
    }
rotation-link-renewed = Il link è stato rinnovato.
security-securing = Protezione in corso…
login-securing-finish = Completa sul dispositivo che hai usato.
login-securing-recovery = Usa la chiave di recupero
login-securing-reset = Reimposta la password
security-recovery-check = Da verificare
fault-title = Problema del server
fault-waiting = In attesa
fault-ask-link = Chiedi il link
fault-replace-keys = Sostituisci chiavi
fault-ask-message = Mi rimandi il link di «{ $name }»?
fault-to-redo = Da rifare
fault-redo-remove = Rimuovi { $name }
manifest-key-change = Chiave in cambio
manifest-member-check = In attesa di un membro
history-key-changed = Chiave del progetto cambiata
history-member-removed = { $name } non fa più parte del progetto
history-claim-converted = Collegamento all'account aggiornato: { $name }
project-rotated-row-hint = La chiave è cambiata. Chiedi il nuovo link.

## Settings and Friends redesign (docs/plans/friends-settings-redesign.md)
settings-group-sharing = Condivisione
settings-group-help = Aiuto e informazioni
settings-recovery-key-created = Creata
settings-recovery-key-missing = Da creare
settings-recovery-key-replacing = Sostituzione in sospeso
settings-password = Password
settings-recovery-key-footnote = Senza chiave di recupero, una password dimenticata cancella preferenze, dati di pagamento e codici degli amici.
erase-device-row = Cancella questo dispositivo
erase-device-row-hint = Ti disconnette ed elimina i dati salvati su questo dispositivo.
account-delete-hint = Immediato e definitivo.
settings-open-source = Open source, AGPL-3.0
settings-upsell-short = Senza account, i tuoi progetti restano su questo dispositivo. Con un account, ti seguono ovunque, cifrati.
settings-locked-group = Con un account
settings-locked-payment-short = Visto da chi ti deve dei soldi
payment-methods-title = Metodi di pagamento
payment-methods-row-hint = Condivisi con i tuoi amici
payment-methods-intro = Condivisi con i tuoi amici. Cifrati con il tuo account.
payment-methods-footnote = Un metodo di pagamento è condiviso (max 20) con i membri dei tuoi progetti nella scheda Rimborsi.
payment-method-shared-pill = Condiviso
payment-method-share-groups = Condividi nei tuoi gruppi
payment-method-label-optional = Nome (facoltativo)
payment-method-delete-confirm-title = Eliminare questo metodo di pagamento?
payment-method-delete-confirm-message = { $name } non sarà più mostrato nei tuoi progetti.
payment-methods-empty-title = Nessun metodo di pagamento
payment-methods-empty-body = Aggiungi il tuo IBAN o la tua app di pagamento: chi ti deve dei soldi lo vedrà.
payment-method-masked = { $kind } che termina con { $last }
friends-to-check = Da verificare
friends-code-changed-row = Il suo codice è cambiato
friends-own-code = Il tuo codice di sicurezza
friends-own-code-hint = I tuoi amici vedono questo codice quando aprono la tua scheda. Se da loro è lo stesso, stanno invitando proprio te.
friends-received = Ricevute
friends-received-on = Ricevuta il { $date }
friends-pending = In sospeso
friends-from-project = Da un progetto
friends-accept-label = Accetta la richiesta di { $email }
friends-decline-label = Rifiuta la richiesta di { $email }
friends-send = Invia
friends-sent-hint = Non ha ancora un account? Avvisala: il messaggio la invita a registrarsi con questo indirizzo.
friends-add-shares = Questa persona vedrà il tuo nome e il tuo indirizzo: { $name }, { $email }
friends-shared-projects = Progetti in comune
friends-shared-count = { $count ->
    [one] { $count } progetto in comune
    [many] { $count } di progetti in comune
   *[other] { $count } progetti in comune
}
friends-shared-all = Mostra tutto
friends-name-pending = Ancora nessun nome
settings-name-title = Il tuo nome
name-shared-hint = I tuoi amici vedono questo nome
name-not-shown = Impossibile mostrare questo nome. Cambialo.
friends-mail-checkbox = Invia anche un invito via e-mail
friends-mail-helper = L’e-mail non è cifrata end-to-end e sarà gestita dal nostro fornitore. Il tuo indirizzo comparirà nell’e-mail inviata.
friends-mail-learn-more = Scopri di più
friends-sent-mail-hint = Counted invia un'e-mail a questo indirizzo, a meno che non abbia ricevuto un invito di recente o si sia disiscritto.
friends-sent-private-hint = Nulla è uscito dalla cifratura.
friends-add-another = Aggiungi un'altra persona
unsubscribe-title = E-mail di invito
unsubscribe-body = Bloccare tutte le e-mail di invito di Counted a questo indirizzo? I tuoi amici potranno comunque invitarti nell'app.
unsubscribe-kept = Per rispettare questa scelta, Counted conserva un'impronta dell'indirizzo, mai l'indirizzo stesso.
unsubscribe-confirm = Non inviarmi mai inviti via e-mail
unsubscribe-done = Fatto. Counted non invierà più e-mail di invito a questo indirizzo.
friends-their-code = Il suo codice di sicurezza
friends-code-compare-hint = Leggetelo insieme. Deve vedere lo stesso codice in cima alla sua pagina Amici.
friends-no-key-hint = Non ancora pronto: la sua chiave viene creata alla prossima apertura di Counted. Fino ad allora, non puoi invitarlo.
friends-remove-row = Rimuovi dai miei amici
friends-new-code = Nuovo codice
friends-key-changed-hint-short = Verificate questo codice insieme, fuori da questa app. Fino ad allora, gli inviti con lui sono bloccati.
friends-kem-changed-title = La sua chiave è stata sostituita
friends-kem-changed-body = La parte post-quantistica della sua chiave è cambiata, ma non il suo codice. Proteggere un account cambia entrambi, quindi qualcuno potrebbe aver sostituito questa chiave. Gli inviti con lui restano bloccati.
friends-kem-changed-hint = Puoi rimuoverlo e poi inviargli una nuova richiesta: la sua chiave verrà fissata di nuovo.
friends-key-unsigned-body = Le sue chiavi non corrispondono al suo codice. Gli inviti con lui restano bloccati.
friends-compare-again = Confronta di nuovo
friends-verified = Verificato
friends-verified-hint = Ogni cambio di chiave ti chiederà di confrontare di nuovo.
friends-qr = Codice QR
friends-qr-scan = Scansiona il suo QR
friends-qr-match = I codici corrispondono
friends-qr-mark = Segna come verificato
friends-qr-mismatch = I codici sono diversi
friends-qr-none = Nessun codice trovato
friends-pending-sheet = Richiesta inviata, in sospeso.
friends-withdraw-row = Annulla la richiesta
friends-empty-title = Ancora nessun amico
friends-empty-body = Aggiungi qualcuno via e-mail, poi invitalo in un progetto senza condividere un link.
friends-requests-empty-title = Nessuna richiesta
friends-requests-empty-body = Le richieste ricevute e inviate compaiono qui.
friends-code-hidden = Il tuo codice è nascosto.
friends-code-hidden-body = Una chiave fornita per il tuo account non corrisponde a questo dispositivo. Inviti disattivati qui.

### Link preview

share-preview-title = Le nostre spese su Counted
share-preview-description = Apri il link per vedere le spese e chi deve cosa. Senza account, cifrato sul tuo dispositivo.

### Currency names

currency-EUR = Euro
currency-AED = Dirham degli Emirati Arabi Uniti
currency-AFN = Afghani
currency-ALL = Lek albanese
currency-AMD = Dram armeno
currency-AOA = Kwanza angolano
currency-ARS = Peso argentino
currency-AUD = Dollaro australiano
currency-AWG = Fiorino di Aruba
currency-AZN = Manat azero
currency-BAM = Marco convertibile della Bosnia-Herzegovina
currency-BBD = Dollaro di Barbados
currency-BDT = Taka bangladese
currency-BHD = Dinaro del Bahrein
currency-BIF = Franco del Burundi
currency-BMD = Dollaro delle Bermuda
currency-BND = Dollaro del Brunei
currency-BOB = Boliviano
currency-BRL = Real brasiliano
currency-BSD = Dollaro delle Bahamas
currency-BTN = Ngultrum bhutanese
currency-BWP = Pula del Botswana
currency-BYN = Rublo bielorusso
currency-BZD = Dollaro del Belize
currency-CAD = Dollaro canadese
currency-CDF = Franco congolese
currency-CHF = Franco svizzero
currency-CLP = Peso cileno
currency-CNY = Yuan cinese
currency-COP = Peso colombiano
currency-CRC = Colón costaricano
currency-CUP = Peso cubano
currency-CVE = Escudo capoverdiano
currency-CZK = Corona ceca
currency-DJF = Franco di Gibuti
currency-DKK = Corona danese
currency-DOP = Peso dominicano
currency-DZD = Dinaro algerino
currency-EGP = Sterlina egiziana
currency-ERN = Nakfa eritreo
currency-ETB = Birr etiope
currency-FJD = Dollaro delle Figi
currency-FKP = Sterlina delle Falkland
currency-GBP = Sterlina britannica
currency-GEL = Lari georgiano
currency-GHS = Cedi ghanese
currency-GIP = Sterlina di Gibilterra
currency-GMD = Dalasi gambiano
currency-GNF = Franco della Guinea
currency-GTQ = Quetzal guatemalteco
currency-GYD = Dollaro della Guyana
currency-HKD = Dollaro di Hong Kong
currency-HNL = Lempira honduregna
currency-HTG = Gourde haitiano
currency-HUF = Fiorino ungherese
currency-IDR = Rupia indonesiana
currency-ILS = Nuovo siclo israeliano
currency-INR = Rupia indiana
currency-IQD = Dinaro iracheno
currency-IRR = Rial iraniano
currency-ISK = Corona islandese
currency-JMD = Dollaro giamaicano
currency-JOD = Dinaro giordano
currency-JPY = Yen giapponese
currency-KES = Scellino keniota
currency-KGS = Som kirghiso
currency-KHR = Riel cambogiano
currency-KMF = Franco comoriano
currency-KPW = Won nordcoreano
currency-KRW = Won sudcoreano
currency-KWD = Dinaro kuwaitiano
currency-KYD = Dollaro delle Isole Cayman
currency-KZT = Tenge kazako
currency-LAK = Kip laotiano
currency-LBP = Lira libanese
currency-LKR = Rupia di Sri Lanka
currency-LRD = Dollaro liberiano
currency-LSL = Loti del Lesotho
currency-LYD = Dinaro libico
currency-MAD = Dirham marocchino
currency-MDL = Leu moldavo
currency-MGA = Ariary malgascio
currency-MKD = Dinaro macedone
currency-MMK = Kyat di Myanmar
currency-MNT = Tugrik mongolo
currency-MOP = Pataca di Macao
currency-MRU = Ouguiya della Mauritania
currency-MUR = Rupia mauriziana
currency-MVR = Rufiyaa delle Maldive
currency-MWK = Kwacha malawiano
currency-MXN = Peso messicano
currency-MYR = Ringgit malese
currency-MZN = Metical mozambicano
currency-NAD = Dollaro namibiano
currency-NGN = Naira nigeriana
currency-NIO = Córdoba nicaraguense
currency-NOK = Corona norvegese
currency-NPR = Rupia nepalese
currency-NZD = Dollaro neozelandese
currency-OMR = Rial omanita
currency-PAB = Balboa panamense
currency-PEN = Sol peruviano
currency-PGK = Kina papuana
currency-PHP = Peso filippino
currency-PKR = Rupia pakistana
currency-PLN = Zloty polacco
currency-PYG = Guaraní paraguayano
currency-QAR = Rial qatariano
currency-RON = Leu rumeno
currency-RSD = Dinaro serbo
currency-RUB = Rublo russo
currency-RWF = Franco ruandese
currency-SAR = Riyal saudita
currency-SBD = Dollaro delle Isole Salomone
currency-SCR = Rupia delle Seychelles
currency-SDG = Sterlina sudanese
currency-SEK = Corona svedese
currency-SGD = Dollaro di Singapore
currency-SHP = Sterlina di Sant’Elena
currency-SLE = Leone della Sierra Leone
currency-SOS = Scellino somalo
currency-SRD = Dollaro del Suriname
currency-SSP = Sterlina sud-sudanese
currency-STN = Dobra di Sao Tomé e Príncipe
currency-SVC = Colón salvadoregno
currency-SYP = Lira siriana
currency-SZL = Lilangeni
currency-THB = Baht thailandese
currency-TJS = Somoni tagiko
currency-TMT = Manat turkmeno
currency-TND = Dinaro tunisino
currency-TOP = Paʻanga tongano
currency-TRY = Lira turca
currency-TTD = Dollaro di Trinidad e Tobago
currency-TWD = Nuovo dollaro taiwanese
currency-TZS = Scellino della Tanzania
currency-UAH = Grivnia ucraina
currency-UGX = Scellino ugandese
currency-USD = Dollaro statunitense
currency-UYU = Peso uruguayano
currency-UZS = Sum uzbeco
currency-VES = Bolívar venezuelano
currency-VND = Dong vietnamita
currency-VUV = Vatu di Vanuatu
currency-WST = Tala samoano
currency-XAF = Franco CFA BEAC
currency-XCD = Dollaro dei Caraibi orientali
currency-XCG = Caribbean Guilder
currency-XOF = Franco CFA BCEAO
currency-XPF = Franco CFP
currency-YER = Riyal yemenita
currency-ZAR = Rand sudafricano
currency-ZMW = Kwacha zambiano
currency-ZWG = Zimbabwe Gold
badges-title = I miei badge
badges-row-count = { $earned } su { $total }
badges-collection = La mia collezione
badges-family-discovery = Scoperta
badges-family-security = Sicurezza
badges-family-together = Insieme
badges-family-personal = Le mie spese
badges-show = Mostra i badge
badges-show-hint = La collezione e i messaggi «Badge ottenuto»
badges-private = Nessun altro vede questi badge. Vengono calcolati sul tuo dispositivo e non sbloccano nulla.
badges-earned-toast = Badge ottenuto: { $name }.
badges-earned-on = Ottenuto il { $date }
badges-locked = Non ancora ottenuto
badge-premier-ticket = Primo scontrino
badge-premier-ticket-how = Scansiona uno scontrino per compilare una spesa.
badge-touriste = Turista
badge-touriste-how = Aggiungi una spesa in una valuta diversa da quella del progetto, per esempio in Le mie spese.
badge-recurrent = Ricorrente
badge-recurrent-how = Crea una spesa ricorrente.
badge-demenagement = Trasloco
badge-demenagement-how = Importa un progetto da Tricount.
badge-archiviste = Archivio
badge-archiviste-how = Esporta un progetto in CSV o JSON.
badge-hors-ligne = Offline
badge-hors-ligne-how = Modifica un progetto senza connessione: la modifica viene inviata appena torni online.
badge-sur-mesure = Su misura
badge-sur-mesure-how = Crea una categoria personalizzata.
badge-cle-de-secours = Chiave di riserva
badge-cle-de-secours-how = Salva la tua chiave di recupero: ti restituisce i tuoi progetti se dimentichi la password.
badge-code-verifie = Codice verificato
badge-code-verifie-how = Conferma il codice di sicurezza di un amico dopo un cambio di chiave.
badge-cle-changee = Chiave cambiata
badge-cle-changee-how = Cambia la prima chiave di un progetto.
badge-a-plusieurs = In compagnia
badge-a-plusieurs-how = Qualcuno entra in uno dei tuoi progetti con il proprio account.
badge-premier-ami = Prima amicizia
badge-premier-ami-how = Aggiungi qualcuno ai tuoi amici.
badge-coordonnees-partagees = Dati condivisi
badge-coordonnees-partagees-how = Condividi un metodo di pagamento con i tuoi amici.
badge-premier-budget = Primo budget
badge-premier-budget-how = Imposta un budget in Le mie spese.
badge-budget-tenu = Budget rispettato
badge-budget-tenu-how = Resta sotto tutti i tuoi budget per un mese intero in Le mie spese.
badges-shown = Badge mostrato
badges-shown-none = Nessuno
badges-shown-hint = Visibile agli altri membri dei tuoi progetti condivisi. Nessuno per impostazione predefinita.
badge-premiere-heure = Della prima ora
badge-premiere-heure-how = Account creato prima del 1º gennaio 2027.
badge-anniversaire = Anniversario
badge-anniversaire-how = Anni su Counted: { $years }
badge-shown-note = Non dice nulla sull’affidabilità di qualcuno e non dà alcun diritto nel progetto.
members-title = Membri
members-hint = Tocca un badge per vederne i dettagli.
members-add = Aggiungi
members-share-link = Condividi link
members-add-confirm = Aggiungi { $count }
members-added = { $count ->
    [one] Membro aggiunto
   *[other] { $count } membri aggiunti
}
members-add-friend = Amico

# First project (docs/plans/onboarding-ux.md)
onboarding-question = Da dove iniziare?
onboarding-share = Condividi con amici
onboarding-track = Segui le mie spese
personal-signedout-title = Le tue spese, solo per te
personal-signedout-line = In un account gratuito e cifrato.
personal-signedout-login = Ho già un account
me-sign-in-title = Accedi di nuovo
me-sign-in-line = Per aprire le tue spese su questo dispositivo.
me-restart = Ricomincia
add-project-currency-fixed = Fissata alla creazione.
add-project-next = Avanti
add-project-people-title = Partecipanti
add-project-me-placeholder = Il tuo nome
participants-with = Con
participants-guest-name = Nome
participants-from-friends = Dai miei amici
project-invite-title = Invita i partecipanti

santa-title-tag = Babbo Natale segreto online gratis, senza email · Counted
santa-meta-description = Organizza il tuo Babbo Natale segreto in 2 minuti: estrazione gratuita senza account né email, coppie da evitare e un link per persona.
santa-h1 = Organizza il Babbo Natale segreto
santa-subtitle = Estrazione dei nomi gratuita, in 2 minuti.
santa-chip-no-email = Senza email
santa-chip-no-account = Senza account
santa-chip-nothing-stored = Nulla viene salvato
santa-app-link = L'app
santa-step-event = 1 · L'evento
santa-step-people = 2 · I partecipanti
santa-step-draw = 3 · L'estrazione
santa-event-name = Nome
santa-event-name-placeholder = Natale in famiglia
santa-event-date = Data
santa-event-budget = Budget
santa-event-budget-placeholder = 30 €
santa-rules = Indicazioni per tutti
santa-optional = (facoltativo)
santa-rule-main = Fatto a mano
santa-rule-occasion = Va bene anche usato
santa-rule-devine = Indovina chi regala cosa
santa-rule-emballage = Incarto riutilizzabile
santa-rule-mot = Con un bigliettino
santa-rule-other = Altro? (es. tema: retrò)
santa-next = Avanti
santa-back = Indietro
santa-local-note = Nulla lascia il tuo browser: l'estrazione avviene sul tuo dispositivo.
santa-organiser-in = Partecipo anch'io
santa-organiser-name = Il tuo nome
santa-me = (io)
santa-add-person = Aggiungi un nome
santa-add = Aggiungi
santa-remove = Rimuovi { $name }
santa-pairs = Coppie da evitare
santa-pairs-hint = Queste due persone non si estrarranno a vicenda.
santa-pair = { $a } e { $b }
santa-pair-add = Aggiungi
santa-pair-remove = Rimuovi questa coppia
santa-min-people = Minimo { $count } persone.
santa-problem-event = Dai un nome all'evento.
santa-problem-name = Manca un nome.
santa-problem-few = Servono almeno 4 persone.
santa-problem-many = Massimo 50 persone.
santa-problem-same = Due persone hanno lo stesso nome.
santa-problem-no-draw = Nessuna estrazione possibile: rimuovi una coppia da evitare.
santa-kind = Che tipo di estrazione?
santa-kind-secret = Segreta
santa-kind-revealed = Tutto svelato
santa-per-person = Ognuno fa un regalo a
santa-one-person = 1 persona
santa-two-people = 2 persone
santa-summary = { $count } persone
santa-draw = Estrai i nomi
santa-drawn = Nomi estratti
santa-drawn-text = L'estrazione è fatta, ora puoi mandare a ciascuno il suo link.
santa-see-mine = Vedi il mio
santa-share = Condividi
santa-copy = Copia il link di { $name }
santa-sent = Inviato
santa-copied = Link copiato.
santa-links-note = I link restano in questo browser. Torna su questa pagina per rimandarli.
santa-redraw = Rifai l'estrazione
santa-redraw-warning = I link già inviati mostreranno la vecchia estrazione. Tocca di nuovo per confermare.
santa-new = Nuova estrazione
santa-share-message = { $name }, ecco il tuo link per il Babbo Natale segreto «{ $event }». Se non si apre, aprilo nel browser.
santa-you-give = { $name }, fai un regalo a
santa-and = { $a } e { $b }
santa-keep-secret = Acqua in bocca! Questo link è solo tuo, non inoltrarlo.
santa-all-pairs = Chi regala a chi
santa-cta-title = Il conto della cena da dividere?
santa-cta-text = Counted tiene i conti.
santa-cta = Scopri
santa-organise-mine = Organizza la mia estrazione
santa-bad-link = Questo link è incompleto. Chiedilo di nuovo a chi organizza.
santa-how = Come funziona
santa-how-1-title = Aggiungi i nomi
santa-how-1 = E le coppie da evitare, se serve. Minimo 4 persone.
santa-how-2-title = Estrai
santa-how-2 = Segreta o tutto svelato. Ognuno fa un regalo a 1 o 2 persone.
santa-how-3-title = Manda i link
santa-how-3 = Via WhatsApp, SMS o come preferisci. Ognuno vede solo il suo.
santa-faq = Domande
santa-faq-email-q = Serve un indirizzo email?
santa-faq-email-a = No. Mandi tu i link, con l'app di messaggistica che preferisci.
santa-faq-organiser-q = Chi organizza può partecipare?
santa-faq-organiser-a = Sì. Sul suo schermo vede solo il proprio risultato.
santa-faq-seen-q = Cosa vedete della nostra estrazione?
santa-faq-seen-a = Niente. L'estrazione avviene nel tuo browser e ogni risultato viaggia nel link, che il nostro server non riceve mai.
santa-faq-lost-q = E se perdo i link?
santa-faq-lost-a = Restano per 30 giorni nel browser che ha fatto l'estrazione. Altrimenti, rifai l'estrazione.
santa-pair-start = Una coppia da evitare
santa-you = (tu)
santa-intro = L'estrazione per il tuo scambio di regali, in 2 minuti. Ognuno riceve il suo link e scopre a chi fa un regalo.
santa-tick-free = Gratis, senza account, senza indirizzo email
santa-tick-pairs = Coppie da evitare: una coppia non si estrae mai a vicenda
santa-tick-private = L'estrazione avviene nel tuo browser: non vediamo nulla
santa-banner-title = La cena di Natale da dividere?
santa-banner-text = Counted divide le spese tra amici. Crittografato, gratis.
santa-banner-cta = Scopri Counted
santa-nav-features = Funzionalità
santa-nav-guides = Guide
santa-nav-help = Aiuto
santa-open-app = Apri l'app
santa-copied-mark = Copiato
santa-copy-short = Copia
widget-pick = Scegli un progetto
widget-pick-action = Scegli
widget-gone = Progetto non disponibile
widget-new-month = Nuovo mese
widget-open = Apri
widget-sheet-title = Widget
widget-hide-amounts = Nascondi importi
widget-amounts-hidden = Importi nascosti
widget-you = Tu
widget-pays-next = paga
widget-more =
    { $count ->
        [one] +{ $count } altro
       *[other] +{ $count } altri
    }
widget-owes-you = { $name } ti deve
widget-you-owe = Devi a { $name }
widget-list-empty = Nessun progetto
widget-label-balance = Saldo di un progetto
widget-label-list = I miei progetti
app-fault-title = Counted non risponde più
app-fault-reload = Ricarica
boot-old-title = Questo browser è troppo vecchio per Counted
boot-old-continue = Continua comunque
engine-old-title = Aggiorna Android System WebView per usare Counted
error-certificate = Connessione sicura non riuscita. Controlla data e ora del telefono o prova un'altra rete.
undo = Annulla
category-group-with = Raggruppa con…
category-group-title = Raggruppa «{ $name }»
category-group-confirm = Raggruppa
category-group-joined = «{ $name }» conteggiata con «{ $parent }»
category-group-count =
    { $count ->
        [one] { $count } categoria
       *[other] { $count } categorie
    }
category-group-head = principale
category-group-about = Info sui gruppi
category-group-about-body = Le categorie sono raggruppate solo nelle statistiche. I progetti mantengono i loro nomi.
category-group-separate = Separa
category-group-separate-name = Separa «{ $name }»
category-group-separate-all = Separa tutte
category-group-separated = «{ $name }» separata
category-group-separated-all =
    { $count ->
        [one] { $count } categoria separata
       *[other] { $count } categorie separate
    }
category-group-counted = conteggiata con «{ $name }»
category-group-counted-title = In Tutti i progetti, conteggiata con
category-group-only-you = Lo vedi solo tu
charts-own-projects =
    { $count ->
        [one] { $count } progetto
       *[other] { $count } progetti
    }
bulk-select = Seleziona
bulk-selected =
    { $count ->
        [one] { $count } selezionata
       *[other] { $count } selezionate
    }
bulk-all = Tutte
bulk-none = Nessuna
bulk-category-title = Categoria · { $count }
bulk-category-done =
    { $count ->
        [one] { $count } spesa · { $category }
       *[other] { $count } spese · { $category }
    }
