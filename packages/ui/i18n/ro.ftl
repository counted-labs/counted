# Română. Complet, cu excepția textelor juridice (legal-, terms-, privacy-), care există doar în
# engleză și franceză și revin la en.ftl mesaj cu mesaj.

### Common

loading = Se încarcă…
cancel = Anulează
discard-title = Renunți la modificări?
discard-message = Ce ai introdus se va pierde.
discard = Renunță
confirm = Confirmă
retry = Încearcă din nou
delete = Șterge
back = Înapoi
language = Limbă
theme = Temă
theme-light = Luminoasă
theme-dark = Întunecată
theme-system = Sistem
theme-hint-device = Salvată doar pe acest dispozitiv.
theme-hint-system = Urmează aspectul acestui dispozitiv.

### Navigation

nav-main = Navigare principală
nav-projects = Proiecte
nav-charts = Statistici
nav-settings = Setări
nav-personal = Personal
nav-friends-requests = { $count ->
    [one] { $count } cerere
    [few] { $count } cereri
   *[other] { $count } de cereri
}
nav-friends-codes = { $count ->
    [one] { $count } cod de verificat
    [few] { $count } coduri de verificat
   *[other] { $count } de coduri de verificat
}
settings-waiting = de finalizat
dock-notice-title = Bara de jos se schimbă
dock-notice-personal = Fila Personal
dock-notice-friends = Fila Prieteni
dock-notice-charts = În partea de sus a paginii Proiecte și a fiecărui proiect
dock-notice-settings = În dreapta sus pe pagina Proiecte

### Connectivity

offline-banner = Offline
offline-pending =
    { $count ->
        [one] { $count } în așteptare
        [few] { $count } în așteptare
       *[other] { $count } în așteptare
    }

sync-conflict-edit = Conflict: editarea „{ $name }” a eșuat (element șters). Omis.
sync-conflict-other = Conflict: operațiunea pe „{ $name }” a eșuat (element șters). Omis.
sync-error = Eroare de sincronizare: { $reason }
sync-held = Modificarea pentru „{ $name }” nu a putut fi trimisă. Rămâne pe acest dispozitiv.
sync-held-unnamed = O modificare nu a putut fi trimisă. Rămâne pe acest dispozitiv.
sync-storage-full = Spațiul de stocare al acestui dispozitiv este plin: sincronizarea s-a oprit. Modificările tale rămân aici și vor fi trimise mai târziu.
queue-not-saved = Această modificare nu a putut fi salvată pe acest dispozitiv. Nu s-a schimbat nimic.
unsent-title = Modificări netrimise
unsent-row-hint = Aceste modificări nu pot fi trimise deocamdată de pe acest dispozitiv. Rămân aici până când pot fi trimise sau până când renunți la ele.
unsent-body = Atinge o modificare ca să renunți la ea.
unsent-body-choice = Atinge o modificare ca să o vezi sau să renunți la ea.
unsent-unnamed = Modificare fără nume
unsent-discard-title = Renunți la această modificare?
unsent-discard-message = Va fi ștearsă de pe acest dispozitiv și nu va fi trimisă niciodată.
unsent-discard-failed = Nu s-a putut renunța la această modificare: spațiul de stocare al acestui dispozitiv este plin.
choice-toast = Modificarea ta pentru „{ $name }” nu a putut fi trimisă: așteaptă alegerea ta.
choice-toast-unnamed = O modificare nu a putut fi trimisă: așteaptă alegerea ta.
choice-badge = Trebuie să alegi
choice-unsent-waiting = Așteaptă alegerea ta
choice-unsent-discard-only = Poți doar să renunți la ea
choice-kind-edit = Modificarea unei cheltuieli
choice-kind-delete = Ștergerea unei cheltuieli
choice-kind-add = Cheltuială nouă
choice-kind-project = Modificarea proiectului
choice-conflict-title = Ce vrei să păstrezi?
choice-conflict-body = Același lucru a fost modificat în proiect înainte ca modificarea ta să poată fi trimisă. Pentru fiecare parte, alege ce păstrezi. Până atunci, modificarea ta rămâne pe acest dispozitiv.
choice-part-money = Sumă și împărțire
choice-part-project = Nume și descriere
choice-part-newer = Această parte nu poate fi afișată aici. Actualizează aplicația ca să alegi.
choice-theirs = Acum în proiect
choice-theirs-by = Modificat de { $name }
choice-mine = Modificarea ta
choice-keep-mine = Păstrează-o pe a mea
choice-keep-theirs = Păstrează ce e în proiect
choice-keep-theirs-hint = Vei renunța la modificarea ta pentru această parte.
choice-pick-each = Pentru fiecare parte, alege ce păstrezi.
choice-apply = Aplică alegerile mele
choice-discard-mine = Renunță la modificarea mea
choice-changed-again = Această cheltuială a fost modificată din nou în proiect după alegerea ta. Alege din nou.
choice-gone-title = Această cheltuială a fost ștearsă
choice-gone-body = A fost ștearsă înainte ca modificarea ta să poată fi trimisă și rămâne ștearsă. Dacă încă ai nevoie de ea, copiază ce ai introdus sau adaugă o cheltuială nouă.
choice-gone-new-title = Această cheltuială nu a putut fi adăugată
choice-gone-new-body = Proiectul a fost șters sau nu mai faci parte din el. Dacă încă ai nevoie de cheltuială, copiază ce ai introdus.
choice-gone-project-title = Acest proiect a fost șters
choice-gone-project-body = A fost șters înainte ca modificarea ta să poată fi trimisă și rămâne șters. Iată proiectul așa cum l-a văzut acest dispozitiv, cu modificarea ta.
choice-entered = Ce ai introdus
choice-copy-all = Copiază tot
choice-copy-value = Copiază această valoare
choice-discard = Renunță la această modificare
choice-remove-title = Această cheltuială a fost modificată
choice-remove-body = A fost modificată în proiect înainte ca ștergerea ta să poată fi trimisă. Iată cheltuiala așa cum este acum.
choice-remove-keep = Păstrează cheltuiala
choice-remove-anyway = Șterge oricum
choice-remove-confirm-title = Ștergi această cheltuială?
choice-remove-confirm-body = Această ștergere așteaptă confirmarea ta. Iată cheltuiala așa cum este acum.
choice-move-body = A fost modificată în proiect înainte ca mutarea ta să poată fi trimisă. Nu s-a mutat nimic. Iată cheltuiala așa cum este acum. Dacă o muți oricum, acea modificare se va pierde.
choice-move-cancel = Anulează mutarea
choice-move-anyway = Mută oricum
choice-moved-body = A fost copiată în „{ $project }”, apoi modificată aici înainte să poată fi scoasă din acest proiect. Deocamdată este în ambele proiecte. Iat-o pe cea din acest proiect așa cum este acum. Dacă o muți oricum, acea modificare se va pierde.
choice-part-status = Stare
choice-on-device = Pe acest dispozitiv
choice-on-device-body = Această modificare așteaptă confirmarea ta. Pentru fiecare parte, alege ce păstrezi. Până atunci, modificarea ta rămâne pe acest dispozitiv.
choice-unreadable-expense = Cheltuiala nu poate fi verificată acum. Încearcă din nou când ești conectat.
choice-unreadable-project = Proiectul nu poate fi verificat acum. Încearcă din nou când ești conectat.
choice-nothing-left = Nu mai era nimic la care să renunți: această modificare fusese deja trimisă, sau ai renunțat deja la ea.

### Errors

error-network = Serverul nu poate fi contactat. Verifică-ți conexiunea la internet.
error-rate-limited = Serverul este ocupat. Încearcă din nou peste câteva clipe.
error-generic = Ceva n-a mers bine. Încearcă din nou.

error-invalid-email = Această adresă de e-mail nu este validă.
error-invalid-password = Această parolă nu este validă.
error-password-too-short = Parola trebuie să aibă cel puțin 12 caractere.
error-client-outdated = Această versiune a aplicației este învechită. Actualizeaz-o pentru a te conecta.
error-invalid-link = Acest link nu este valid.
error-batch-too-large = Prea multe elemente deodată.
error-payers-required = Selectează cel puțin un plătitor.
error-debtors-required = Selectează cel puțin o persoană care datorează.
error-duplicate-participant = Un participant apare de două ori pe aceeași parte.
error-participant-not-in-project = Acest participant nu face parte din proiect.
error-too-many-participants = Prea mulți participanți pentru o singură cheltuială.
error-invalid-credentials = E-mail sau parolă incorecte.
error-unauthenticated = Conectează-te pentru a face asta.
error-email-not-verified = Adresa ta de e-mail nu este încă verificată.
error-project-not-found = Acest proiect nu mai există.
error-expense-not-found = Această cheltuială nu mai există.
error-storage-full = Spațiul de stocare este plin: cheia acestui proiect nu a putut fi salvată pe acest dispozitiv. Păstrează linkul de partajare.
error-user-not-found = Acest participant nu mai există.
error-tricount-not-found = Tricount negăsit sau API-ul său a returnat o eroare.
error-too-many-members = Acest proiect a atins limita de membri.
error-identity-taken = Un alt cont a revendicat deja acest participant.
error-claim-proof-invalid = Acest dispozitiv nu deține cheia proiectului, deci nu poate revendica un participant. Deschide din nou linkul de partajare.
error-user-has-payments = Acest participant are cheltuieli în proiect și nu poate fi eliminat.
error-resend-cooldown = Așteaptă 60 de secunde înainte de a cere un alt e-mail.
error-self-friend-request = Nu te poți adăuga pe tine ca prieten.
error-not-a-friend = Poți invita doar persoane din lista ta de prieteni.
error-friend-has-no-key = Acest prieten nu a deschis încă ultima versiune a aplicației. Roagă-l să se conecteze o dată, apoi încearcă din nou.
error-friend-request-not-found = Această cerere de prietenie nu mai există.
error-invitation-not-found = Această invitație nu mai există.
error-too-many-friend-requests = Prea multe cereri de prietenie deocamdată. Încearcă mâine.
error-too-many-invitations = Prea multe invitații în așteptare.
error-invalid-kdf-salt = Setările de criptare nu sunt valide. Actualizează aplicația și încearcă din nou.
error-mixed-project-batch = Acești participanți nu sunt toți în același proiect.
error-invalid-payload = Această versiune a aplicației a trimis date pe care serverul nu le acceptă. Actualizeaz-o și încearcă din nou.
error-invalid-public-key = Cheia ta de criptare nu este validă. Actualizează aplicația și încearcă din nou.
error-display-name-stale = Numele tău a fost modificat pe alt dispozitiv. Încearcă din nou.
error-payment-methods-stale = Datele tale de plată au fost modificate pe alt dispozitiv. Reîncarcă și încearcă din nou.

### Auth

field-email = E-mail
field-email-placeholder = tu@exemplu.ro
field-password = Parolă
field-name = Nume
field-name-placeholder = Ana Popescu

login-title = Conectare
login-submit = Conectează-te
login-submitting = Conectare…
login-password-placeholder = Parola ta
login-no-account = Nu ai încă un cont?
login-unverified = Adresa ta de e-mail nu este încă verificată. Verifică-ți inbox-ul sau trimite linkul din nou.
login-maybe-unverified = Abia te-ai înregistrat? Verifică mai întâi adresa cu linkul pe care ți l-am trimis sau retrimite-l.
login-resend = Trimite din nou linkul de verificare
login-resending = Se trimite…
login-resend-sent = E-mail trimis - verifică-ți inbox-ul.

register-submit = Creează un cont
register-submitting = Se creează…
register-have-account = Ai deja un cont?
register-password-placeholder = Cel puțin 12 caractere
register-password-warning = Notează-ți parola: nu o vedem niciodată și nu ți-o putem da înapoi.
register-check-email-title = Verifică-ți e-mailul
register-email-sent = E-mail trimis
register-email-sent-hint = Apasă pe linkul din inbox pentru a-ți activa contul.
register-not-received-prefix = Nu l-ai primit? Verifică folderul spam sau
register-sign-in-link = conectează-te
register-not-received-suffix = pentru a trimite linkul din nou.
register-terms-prefix = Creând un cont, accepți
register-terms-link = termenii de utilizare
register-terms-and = și
register-privacy-link = politica noastră de confidențialitate
register-invited-title = O cerere de partajare te așteaptă
register-invited-body = Creează-ți contul cu adresa care a primit invitația: cererea va apărea acolo.
register-email-from-link = Completat din link: verifică dacă este adresa ta.
register-perks-title = Cu un cont
register-perk-friends = Prietenii te adaugă cu adresa ta
register-perk-payment = Partajează-ți detaliile de plată dintr-o atingere
register-continue-without = Continuă fără cont
register-continue-without-hint = Cererea așteaptă 30 de zile: creează un cont cu această adresă oricând vrei.

settings-title = Setări
settings-preferences = Preferințe
settings-preferences-local = Salvate pe acest dispozitiv.
settings-preferences-synced = Sincronizate cu contul tău, criptate.
settings-anonymous-title = Nu ești conectat
settings-upsell-title = Proiectele tale, pe orice dispozitiv
settings-upsell-free = Gratuit

account-logout = Deconectare
account-logging-out = Deconectare…
account-delete-title = Șterge-mi contul
account-delete-confirm-title = Ștergere cont
account-delete-confirm-message = Contul tău, sesiunile și lista de proiecte vor fi șterse definitiv. Fără parola ta, datele criptate ale unui proiect partajat devin ilizibile pentru tine - acest lucru nu poate fi anulat.
erase-device-title = Ștergi acest dispozitiv?
erase-device-body = Proiectele, cheile lor și memoria cache de pe acest dispozitiv vor fi șterse, apoi sesiunea se va încheia. Proiectele tale rămân în contul tău: conectează-te din nou ca să le recuperezi.
erase-device-checking = Verific dacă proiectele tale sunt în contul tău…
erase-device-pending = Modificări care așteaptă să fie trimise: { $count }. Reconectează-te la internet, apoi încearcă din nou.
erase-device-pending-unsent = Modificări care nu pot fi trimise: { $count }. Renunță la ele în „Modificări netrimise”, apoi încearcă din nou.
erase-device-unreachable = Nu am putut verifica dacă proiectele tale sunt în contul tău. Verifică-ți conexiunea, apoi încearcă din nou.
erase-device-at-risk = Aceste proiecte nu sunt în contul tău și se vor pierde. Ca să le păstrezi, anulează și copiază mai întâi linkul lor:
erase-device-unconfirmed = Un proiect creat pe acest dispozitiv nu a fost confirmat de server. Dacă există, doar acest dispozitiv îi are cheia, iar prin ștergere se pierde definitiv.
erase-device-unconfirmed-other-account = A fost creat cu alt cont: ca să-l păstrezi, conectează-te mai întâi cu acel cont.
erase-device-unfinished = Securizarea nu s-a încheiat: după ștergere, acest dispozitiv nu o mai poate încheia.
erase-device-confirm = Șterge și deconectează-te
erase-device-confirm-anyway = Șterge oricum
erase-device-erasing = Se șterge…

settings-payment-methods = Detalii de plată
payment-method-kind = Metodă
payment-method-kind-other = Altele
payment-method-label = Nume
payment-method-label-placeholder = Cont principal
payment-method-value = Detalii
payment-method-value-placeholder = IBAN, număr de telefon, nume de utilizator…
payment-method-add = Adaugă
payment-method-deleted = Metodă de plată ștearsă.
payment-method-value-required = Completează detaliile fiecărei metode de plată sau elimin-o.
payment-method-label-required = Dă un nume metodei tale personalizate.
payment-method-too-long = Este prea lung - scurtează-l.
payment-method-invalid-characters = Elimină rândurile noi sau caracterele invizibile.
payment-method-limit = Poți salva până la { $max } metode de plată.
payment-methods-saved = Detalii de plată salvate.
payment-methods-offline = Trebuie să fii online pentru a-ți salva detaliile de plată.
payment-methods-stale = Detaliile tale de plată au fost modificate pe alt dispozitiv. Au fost reîncărcate - te rugăm să încerci din nou.
payment-methods-key-missing = Conectează-te din nou pentru a-ți gestiona detaliile de plată.
payment-method-copy = Copiază { $name }
payment-method-copied = Copiat.
payment-method-copy-failed = Nu s-a putut copia - selectează textul și copiază-l manual.

verify-email-checking = Se verifică adresa ta de e-mail…
verify-email-welcome = E-mail verificat - bine ai venit în Counted!
verify-email-request-waiting = E-mail verificat. O cerere de partajare te așteaptă.
verify-email-back-to-login = Înapoi la conectare
verify-email-intro = Introdu parola ta pentru a confirma că această adresă îți aparține.
verify-email-submit = Verifică adresa mea
verify-email-link-damaged = Acest link pare incomplet. Deschide-l din nou din e-mail sau copiază-l întreg în browser.
verify-email-link-dead = Acest link nu mai funcționează. Poate a expirat (linkurile sunt valabile 24 de ore) sau a fost înlocuit de o înregistrare mai recentă. Deschide cel mai recent e-mail sau primește un link nou mai jos.
verify-email-new-link = Primește un link nou

### Project status

project-archive = Arhivează
project-sheet-invite = Invită
project-sheet-recurring = Recurente
project-sheet-edit = Editează proiectul
project-sheet-close = Închide proiectul
project-sheet-archive = Arhivează proiectul
project-sheet-reopen = Redeschide proiectul
project-sheet-unarchive = Dezarhivează proiectul
project-sheet-leave = Părăsește proiectul

### Dates

date-long = { $day } { $month } { $year }

month-1 = ianuarie
month-2 = februarie
month-3 = martie
month-4 = aprilie
month-5 = mai
month-6 = iunie
month-7 = iulie
month-8 = august
month-9 = septembrie
month-10 = octombrie
month-11 = noiembrie
month-12 = decembrie

month-short-1 = ian
month-short-2 = feb
month-short-3 = mar
month-short-4 = apr
month-short-5 = mai
month-short-6 = iun
month-short-7 = iul
month-short-8 = aug
month-short-9 = sep
month-short-10 = oct
month-short-11 = noi
month-short-12 = dec

### Actions

add = Adaugă
create = Creează
creating = Se creează…
edit = Editează
duplicate = Duplică
leave = Părăsește
close = Închide
paste = Lipește
join = Alătură-te
import = Importă
importing = Se importă…
field-description = Descriere
field-date = Dată
date-today = Azi
date-yesterday = Ieri
field-optional = Opțional

### Projects

projects-filter-active = Active
projects-filter-all = Toate
projects-count-label = Proiecte
projects-empty = Niciun proiect
projects-offline-banner = Date offline - reconectează-te pentru a actualiza.
demo-banner = Proiect demonstrativ - doar citire.
demo-start-own = Creează-ți propriul proiect
demo-badge = Demo
demo-bar = Modificările dispar când închizi această filă.
demo-leave = Începe pe bune
demo-preparing = Se pregătește demo-ul…
demo-failed = Demo-ul nu a putut fi pregătit.
demo-sign-in-blocked = Autentificarea este dezactivată în demo. Ieși din el pentru a te autentifica sau a crea un cont; proiectele tale rămân neatinse.
projects-no-local-data = Nu există date locale
projects-no-local-data-hint = Conectează-te pentru a-ți încărca proiectele pentru prima dată.
projects-add = Adaugă un proiect
projects-create = Creează un proiect
projects-personal-expense = Cheltuială personală
personal-expense-banner = Adăugată la Cheltuielile mele
personal-create-signup = Creează un cont
personal-default-name = Cheltuielile mele
personal-start-line = Criptate pe dispozitivele tale.
personal-start-action = Creează Cheltuielile mele
my-spending-prev-month = Luna anterioară
my-spending-next-month = Luna următoare
my-spending-spent = Ai cheltuit
my-spending-groups = Grupuri
my-spending-income = Venituri
my-spending-balance = Soldul lunii
my-spending-unconverted = Părțile în altă monedă rămân deoparte până când se cunoaște un curs.
my-spending-empty = Nimic luna aceasta
my-spending-empty-hint = Adaugă o cheltuială cu +. Părțile tale din grupuri vor apărea aici automat.
my-spending-share-of = din { $amount }
my-spending-uncounted = nu se socotește
payer-you = tu
expense-received-by = primit de
counted-switch = Socotește în Cheltuielile mele
counted-switch-on = Activat: partea ta se adaugă la Cheltuielile mele
counted-switch-off = Dezactivat: partea ta nu apare în Cheltuielile mele
counted-groups = Grupuri socotite
counted-groups-intro = Partea ta din aceste grupuri se adaugă la Cheltuielile mele și la bugete.
counted-groups-converted = { $from }, convertit în { $to }
counted-groups-encrypted = Această alegere este criptată cu contul tău și te urmează pe dispozitive.
counted-groups-empty = Încă niciun grup pe acest dispozitiv.
counted-save-failed = Această alegere nu a putut fi salvată. Încearcă din nou.
budget-left = Rămân { $amount }
budget-over = Depășit cu { $amount }
budget-empty = Niciun buget
budget-define = Stabilește un buget
budget-sheet-title = Buget
budget-average = Medie ultimele 3 luni: { $amount }
budget-month = Buget lunar
budget-per-day = circa { $amount } pe zi
budget-month-start = Luna începe în ziua
off-budget = În afara bugetului
off-budget-undo = Înapoi în buget
budget-rollover = Reportează restul în luna următoare
carry-spent = { $amount } contabilizați
month-day = { $day } { $month }
budget-upcoming = Urmează
budget-by-category = Pe categorii
budget-ceilings =
    { $count ->
        [0] Niciun plafon
        [one] { $count } plafon
        [few] { $count } plafoane
       *[other] { $count } de plafoane
    }
my-spending-groups-read = Grupuri incluse: { $read } din { $total }
budget-for = Buget { $category }
budget-alert = Avertizează-mă la 80 %
budget-alert-hint = Calculat pe acest dispozitiv
budget-invalid = Sumă nevalidă pentru { $category }.
budget-offline = Bugetele se salvează doar online. Reconectează-te și încearcă din nou.
budget-alert-near = { $category }: { $percent } % din bugetul lunii
budget-alert-over = { $category }: bugetul lunii depășit
budget-total-near = { $percent } % din bugetul lunii
budget-total-over = Bugetul lunii depășit
my-spending-search-summary =
    { $count ->
        [one] { $count } rezultat
        [few] { $count } rezultate
       *[other] { $count } de rezultate
    } · { $total } · personale și grupuri, toate lunile
projects-join = Alătură-te unui proiect
projects-import-tricount = Importă din Tricount
project-actions = Acțiuni proiect

status-ongoing = În curs
status-closed = Închis
status-archived = Arhivat

nav-help = Ajutor
nav-privacy = Politica de confidențialitate
nav-terms = Termeni de utilizare
nav-legal = Mențiuni legale

leave-project-title = Părăsești proiectul?
leave-project-message = Vei pierde accesul de pe acest dispozitiv. Dacă nu mai rămâne niciun membru, proiectul și toate cheltuielile sale sunt șterse definitiv.
leave-project-unsent = Modificări care așteaptă să fie trimise: { $count }. Părăsirea proiectului le șterge de pe acest dispozitiv.

add-project-title = Proiect nou
add-project-name-label = Numele proiectului
add-project-name-placeholder = Călătoria mea, Colegii de apartament 2024…
add-project-participants = Participanți
add-project-offline = Nu poți crea un proiect offline. Reconectează-te și încearcă din nou.
add-project-name-required = Proiectul are nevoie de un nume.
add-project-recovered = Un proiect creat mai devreme, „{ $name }”, tocmai a fost recuperat. Verifică-l înainte să creezi altul.
project-still-confirming = Un proiect pe care tocmai l-ai creat este încă în curs de confirmare. Încearcă din nou peste două minute.

join-link-label = Link de partajare
join-link-hint = Linkul conține cheia de decriptare - copiază-l în întregime.
join-invalid-link = Acest link nu este valid. Lipește întregul link de partajare, inclusiv partea de după #.
join-wrong-project = Acest link este pentru alt proiect.

import-tricount-link-label = Link sau cheie Tricount
import-tricount-key-required = Introdu un link sau o cheie Tricount.
import-tricount-unimportable = Nu s-a importat nimic: acest Tricount are membri cu cont Tricount sau sume care nu se potrivesc (înregistrări afectate: { $count }).
projects-import = Importă un proiect
import-from-tricount = Din Tricount
import-from-file = Dintr-un fișier .json
import-paste = Lipește din clipboard
import-privacy = Citit pe acest dispozitiv. Fiecare cheltuială este criptată înainte de a fi trimisă: serverul nu o poate citi.
import-no-file = Încă nu ai un fișier?
import-copy-prompt = Copiază instrucțiunile pentru un asistent AI
import-guide = Ghidul formatului (în engleză)
import-assistant-hint = Lipește instrucțiunile în conversație, apoi cheltuielile tale. Asistentul citește tot: dacă preferi, înlocuiește numele cu inițiale.
import-prompt-copied = Instrucțiuni copiate
import-check-title = Verifică importul
import-new-project = { $currency } · proiect nou
import-export-copy = { $currency } · copie a unui export Counted
import-participants = { $count ->
    [one] 1 participant
    [few] { $count } participanți
   *[other] { $count } de participanți
}
import-balances = Solduri după import · { $count ->
    [one] 1 participant
    [few] { $count } participanți
   *[other] { $count } de participanți
}
import-see-all = Vezi ceilalți { $count }
import-count-expense = { $count ->
    [one] 1 cheltuială
    [few] { $count } cheltuieli
   *[other] { $count } de cheltuieli
}
import-count-transfer = { $count ->
    [one] 1 transfer
    [few] { $count } transferuri
   *[other] { $count } de transferuri
}
import-count-gain = { $count ->
    [one] 1 încasare
    [few] { $count } încasări
   *[other] { $count } de încasări
}
import-no-entries = Nicio cheltuială
import-period = De la { $from } la { $to }
import-converted = Convertite din { $currencies }
import-inferred-categories = { $count ->
    [one] 1 cheltuială va primi o categorie după nume.
    [few] { $count } cheltuieli vor primi o categorie după nume.
   *[other] { $count } de cheltuieli vor primi o categorie după nume.
}
import-cents-adjusted = { $count ->
    [one] 1 împărțire a fost ajustată cu un cent.
    [few] { $count } împărțiri au fost ajustate cu un cent.
   *[other] { $count } de împărțiri au fost ajustate cu un cent.
}
import-legacy-negatives = { $count ->
    [one] 1 înregistrare păstrează o sumă negativă, așa cum o scria o versiune mai veche de Counted.
    [few] { $count } înregistrări păstrează o sumă negativă, așa cum le scria o versiune mai veche de Counted.
   *[other] { $count } de înregistrări păstrează o sumă negativă, așa cum le scria o versiune mai veche de Counted.
}
import-export-lost = Nu se preiau: cheltuielile recurente (cele deja create se păstrează), categoriile personalizate sau redenumite, emoji-ul și bugetele, cine a revendicat ce participant, cine a adăugat fiecare cheltuială. Serverul nu poate citi copia, poate doar ghici că repetă un proiect existent.
import-removed-unknown = Acest export provine dintr-o versiune mai veche: participanții eliminați revin ca participanți.
import-compare = Compară cu propriile tale socoteli. Counted verifică dacă fiecare cheltuială se adună corect, dar nu poate ști dacă o sumă a fost citită greșit.
import-clear-clipboard = Golește clipboardul după import
import-clear-clipboard-hint = Se șterge doar elementul copiat, nu și istoricul tastaturii.
import-clipboard-not-cleared = Clipboardul nu a putut fi golit.
import-confirm = Importă proiectul
import-confirm-empty = Creează proiectul
import-sending-title = Se importă
import-sent-count = Înregistrări trimise: { $sent } / { $total }
import-sending-hint = Cheltuielile sunt criptate pe acest dispozitiv înainte de a fi trimise. Ține Counted deschis până la final.
import-failed-title = Importul a eșuat
import-failed-count = { $count ->
    [one] 1 problemă.
    [few] { $count } probleme.
   *[other] { $count } de probleme.
} Nu s-a creat nimic. Corectează, apoi încearcă din nou.
import-entry = Înregistrarea { $number }
import-entry-named = Înregistrarea { $number } „{ $name }”
import-field-line = { $field }: { $message }
import-more-problems = și încă { $count }
import-copy-problems = Copiază problemele
import-copy-problems-hint = Dacă fișierul a fost scris de un asistent AI, lipește-le în aceeași conversație: va ști să-l corecteze. Altfel, trimite-le celui care ți-a dat fișierul.
import-problems-copied = Probleme copiate
import-pick-again = Alege alt fișier
import-paste-again = Lipește din nou
import-pick-file = Alege un fișier
import-field-project = Proiect
import-field-participants = Participanți
import-field-name = Nume
import-field-date = Dată
import-field-amount = Sumă
import-field-paid-by = Plătit de
import-field-split = Pentru cine
import-field-type = Tip
import-field-currency = Monedă
import-field-rate = Curs de schimb
import-field-category = Categorie
import-field-description = Notă
import-problem-unknown-field = câmp necunoscut „{ $key }”
import-problem-unknown-field-unnamed = un nume de câmp nu face parte din format
import-problem-missing-field = lipsește câmpul „{ $key }”
import-problem-null-field = „{ $key }” este null
import-problem-duplicate-key = „{ $key }” este scris de două ori în același obiect
import-problem-wrong-shape = această valoare are un tip greșit
import-problem-shape-paid-by = trebuie să fie un nume sau un obiect cu nume și sume
import-problem-shape-split = trebuie să fie o listă de nume, {"{"}"amounts": ...{"}"} sau {"{"}"parts": ...{"}"}
import-problem-not-a-participant = „{ $name }” nu este participant
import-problem-appears-twice = „{ $name }” apare de două ori
import-problem-twins = „{ $first }” și „{ $second }” pot fi confundați
import-problem-hidden = conține un caracter invizibil ({ $char })
import-problem-too-many-marks = prea multe accente pe o singură literă
import-problem-empty = este gol
import-problem-too-long = are prea multe caractere (maximum { $max })
import-problem-not-positive = trebuie să fie un număr pozitiv
import-problem-amount-out-of-range = suma este în afara limitelor
import-problem-too-many-decimals = mai mult de două zecimale
import-problem-bad-date = „{ $value }” trebuie scris AAAA-LL-ZZ
import-problem-date-out-of-range = { $value } este în afara limitelor
import-problem-sum-mismatch = totalul ({ $total }) nu corespunde sumei ({ $expected })
import-problem-bad-parts = părțile trebuie să fie numere pozitive
import-problem-transfer-needs-split = un transfer are nevoie de un „split”
import-problem-sends-and-receives = „{ $name }” și trimite, și primește acest transfer
import-problem-currency-needs-rate = „currency” are nevoie de un „rate”
import-problem-same-currency = „{ $code }” este moneda proiectului
import-problem-unknown-currency = monedă necunoscută „{ $code }”
import-problem-bad-rate = cursul de schimb trebuie să fie un număr pozitiv
import-problem-converted-out-of-range = suma convertită este în afara limitelor
import-problem-conversion-mismatch = suma nu corespunde sumei de origine înmulțite cu cursul de schimb
import-problem-unknown-category = categorie necunoscută „{ $id }”
import-problem-unknown-type = tip necunoscut „{ $value }”
import-problem-too-many-entries = prea multe înregistrări: { $count }, cel mult 5000
import-problem-too-many-people = prea multe persoane: { $count }, cel mult 100
import-problem-no-people = niciun participant
import-problem-file-total = înregistrările depășesc în total 10.000.000.000.000
import-problem-row-unreadable = nu a putut fi citită în export: exportă din nou proiectul de pe un dispozitiv pe care se deschide
import-refused-too-large = Fișierul sau textul copiat depășește 5 MB. Împarte-l în două proiecte.
import-refused-not-text = Nu este text. Salvează-l din nou ca fișier .json.
import-refused-no-code = Clipboardul nu conține niciun cod de import. Copiază tot răspunsul asistentului, apoi apasă „Lipește din nou”.
import-refused-prompt = Clipboardul conține instrucțiunile, nu răspunsul asistentului. Lipește instrucțiunile în conversația cu asistentul tău, adaugă cheltuielile tale, apoi copiază tot răspunsul lui și apasă „Lipește din nou”.
import-refused-problem-list = Clipboardul conține lista de probleme. Lipește-o în conversația asistentului, apoi copiază răspunsul lui corectat.
import-refused-tricount = Clipboardul conține un link Tricount. Folosește în schimb „Din Tricount”.
import-refused-cut-off = Răspunsul pare trunchiat. Cere-i asistentului un fișier .json în loc de text.
import-refused-malformed = Textul este greșit format la linia { $line }, coloana { $column }. Adesea lipsește o virgulă sau ghilimelele. Cere-i din nou fișierul asistentului.
import-refused-too-complex = Textul este prea imbricat sau prea lung la linia { $line }, coloana { $column }.
import-refused-not-counted = Nu este un fișier de import Counted.
import-refused-newer-version = Acest fișier provine dintr-o versiune mai nouă: actualizează Counted.
import-refused-unreadable = Fișierul nu a putut fi citit. Salvează-l din nou ca fișier .json.
import-clipboard-empty = Clipboardul nu conține text. Copiază din nou răspunsul. O parolă copiată dintr-un manager de parole nu este citită niciodată.
import-clipboard-denied = Counted nu a putut citi clipboardul. Permite lipirea când ți se cere sau alege un fișier.
import-clipboard-denied-ios = Counted nu a putut citi clipboardul. Permite-l în Configurări > Counted > Lipire din alte aplicații sau alege un fișier.
import-clipboard-blocked-web = Counted nu a putut citi clipboardul. Permite clipboardul în setările acestui site sau alege un fișier.
import-unfinished = Import neterminat. Soldurile vor fi incomplete până la final.
import-resume = Reia
import-resume-wrong-file = Acesta nu este fișierul cu care a început acest import. Alege din nou același fișier sau copiază același text.
import-resume-tricount-changed = Acest Tricount s-a schimbat de la începerea importului. Părăsește proiectul și importă-l din nou.
import-elsewhere = Import în curs pe alt dispozitiv. Soldurile vor fi incomplete până la final. Redeschide proiectul mai târziu.
import-finish-anyway = Finalizează oricum
import-finish-anyway-warning = Unele înregistrări pot lipsi. Proiectul va afișa soldurile pentru ce a fost importat.

### Expenses

save = Salvează
saving = Se salvează…
adding = Se adaugă…
link-copied = Link copiat
missing-encryption-key = Lipsește cheia de criptare.
missing-encryption-key-title = Lipsește cheia de criptare
missing-encryption-key-hint = Linkul folosit nu conține cheia necesară pentru a decripta acest proiect. Folosește linkul complet partajat de cel care l-a creat.
project-locked-hint = Acest dispozitiv nu are cheia acestui proiect. Deschide linkul său de partajare pentru a-l debloca.
expenses-unreadable = Unele înregistrări nu pot fi citite pe acest dispozitiv și nu sunt incluse în totaluri. Actualizează aplicația ca să le vezi.
project-unlock = Deblochează
project-no-local-data-hint = Conectează-te pentru a încărca datele acestui proiect pentru prima dată.
project-gone-title = Acest proiect nu mai există
project-gone-hint = A fost șters când ultimul său membru l-a părăsit. Linkul de partajare nu mai funcționează, chiar dacă îl redeschizi.

expense-add = Adaugă o cheltuială
transfer-add = Adaugă un transfer
expense-edit-title = Editează cheltuiala
expense-category = Categorie
expense-category-auto = Auto · { $emoji }
emoji-picker-label = Emoji
emoji-none = Fără emoji
expense-currency = Moneda sumei
amount-op-add = Plus
amount-op-subtract = Minus
amount-op-multiply = Înmulțit
amount-op-divide = Împărțit
amount-op-equals = Egal
amount-op-done = Gata
expense-rate = Curs de schimb (opțional)
expense-rate-hint = Lasă gol pentru a folosi cursul Comisiei Europene (InforEuro) pentru { $month }: 1 { $from } = { $rate } { $to }.
expense-rate-invalid = Introdu un curs de schimb mai mare decât 0.
expense-rate-unavailable = Niciun curs automat disponibil - introdu-l manual.
expense-delete-title = Șterge cheltuiala
expense-delete-message = „{ $name }” va fi ștearsă definitiv. Acest lucru nu poate fi anulat.
expense-inconsistent-amounts = Sumele nu se potrivesc
expenses-empty = Nicio cheltuială
expenses-show-more = Arată mai multe ({ $count } rămase)

expense-type-expense = Cheltuială
expense-type-transfer = Transfer
expense-type-gain = Încasare
expense-type-group = Tip
expense-paid-by = plătită de
expense-sent-by = trimis de

expense-name-required = Numele este obligatoriu.
expense-amount-not-positive = Suma trebuie să fie mai mare decât 0.
expense-amount-unclear = Sumă neclară. Verific-o pe cea cu roșu.
expense-no-payer = Selectează cel puțin un plătitor.
expense-no-debtor = Selectează cel puțin o persoană care datorează.
expense-invalid-date = Această dată nu este validă.
expense-payers-mismatch = Plătitorii însumează { $sum }, ceea ce nu corespunde sumei cheltuielii ({ $total }).
expense-debtors-mismatch = Datornicii însumează { $sum }, ceea ce nu corespunde sumei cheltuielii ({ $total }).

participants-none = Nimeni
participants-everyone = Toată lumea ({ $count })
participants-some = { $count } din { $total }
participants-select-all = Selectează tot
participants-by-shares = Pe cote
split-amounts = Sume
participants-remaining = Rămân { $amount }
participants-over-by = { $amount } în plus
participants-who-paid = Cine a plătit?
participants-who-received = Cine a primit?
participants-who-transfers = Cine transferă?
participants-who-receives = Cine primește?
participants-for-whom = Pentru cine?

stats-total-expenses = Total cheltuieli
stats-my-expenses = Cheltuielile mele

tab-expenses = Cheltuieli
tab-balance = Balanță
tab-reimbursements = Regularizare
balance-gets-back = Primește înapoi
balance-owes = Datorează
balance-settled = Achitați
reimbursements-empty-title = Totul e regularizat!
reimbursements-empty-hint = Sugestiile de regularizare apar aici când socotelile nu sunt echilibrate
reimbursement-owes = { $debtor } îi datorează lui { $creditor }
reimbursement-record = Regularizează
settlement-recorded = Regularizare înregistrată.
reimbursement-pay-with = Plătește
reimbursement-pay-shared-by-title = Partajat de { $name }
reimbursement-pay-check-recipient = Verifică numele destinatarului afișat de aplicația ta înainte de a trimite.
reimbursement-pay-title = Plătește lui { $name }
reimbursements-mine-title = Tu datorezi
reimbursements-others-title = Alte rambursări
copy = Copiază

user-selection-title = Care participant ești?
user-selection-hint = Alege-ți numele din listă.
user-selection-required = Te rugăm să selectezi un participant.
identity-claimed = Asociat unui cont
identity-claimed-by = Contul lui { $name }
identity-taken-repick = Un alt cont a revendicat participantul pe care îl foloseai. Te rugăm să alegi altul.
participant-gone-repick = Participantul pe care îl foloseai a fost eliminat din acest proiect. Te rugăm să alegi altul.

edit-project-title = Editează proiectul
edit-project-new-badge = nou
edit-project-deferred-new-members = adăugarea de membri noi
edit-project-deferred-removals = eliminarea de membri
edit-project-offline-deferred = Offline: { $items } se va aplica la reconectare.

export-failed = Exportul a eșuat: { $reason }

history-expense-added = Cheltuială adăugată: { $name }
history-expense-edited = Cheltuială editată: { $name }
history-expense-deleted = Cheltuială ștearsă: { $name }
move-expense = Mută într-un proiect
move-expense-title = Mută în…
move-current = Actual
move-converted = { $currency }, convertit la cursul lunii
move-note-personal = Vei alege cine a plătit și pentru cine la pasul următor. Cheltuiala va părăsi Cheltuielile mele.
move-note-group = Cheltuiala va părăsi { $project } pentru toți membrii, iar soldul grupului va fi recalculat. Vei alege cine a plătit și pentru cine la pasul următor.
move-banner = Din { $from } în { $to }
move-submit = Mută
move-done = Cheltuială mutată în { $project }
history-expense-moved = Cheltuială mutată în alt proiect: { $name }
personal-badge = Personal
move-members =
    { $count ->
        [one] { $count } membru
        [few] { $count } membri
       *[other] { $count } de membri
    }
history-project-edited = Proiect editat: { $name }
history-name-changed = Nume: „{ $from }” → „{ $to }”
history-description-added = Descriere adăugată: „{ $value }”
history-description-removed = Descriere eliminată: „{ $value }”
history-description-changed = Descriere: „{ $from }” → „{ $to }”

### Sweep

field-amount = Sumă
expense-name-placeholder = Restaurant, cumpărături…
name-suggestions = Sugestii
expense-actions = Acțiuni cheltuială
expense-your-share = Partea ta
expense-your-share-value = Partea ta: { $amount } { $currency }
expense-share-percent = { $percent } %
expense-added-by = Adăugat de { $name } pe { $date }
expense-inconsistent-detail = Sumele nu se potrivesc: { $paid } plătit, { $owed } datorat, pentru o cheltuială de { $total }. Editează cheltuiala pentru a corecta.
missing-access-key = Lipsește cheia de acces. Deschide acest proiect prin linkul său de partajare.
filter-all = Toate
filter-my-payments = Plățile mele
filter-my-debts = Ce datorez
expense-filter-group = Filtru
expenses-search = Caută cheltuieli
expenses-no-match = Nicio cheltuială nu corespunde.
expenses-search-open = Caută
expenses-search-clear = Șterge căutarea
expenses-search-summary =
    { $count ->
        [one] { $count } rezultat
        [few] { $count } rezultate
       *[other] { $count } de rezultate
    } · { $total } · toate lunile
participants-shares-for = Cote pentru { $name }
participants-amount-for = Suma pentru { $name }
participants-unfix = Deblochează suma pentru { $name }
reimbursement-add = Adaugă o regularizare
project-forget = Elimină din lista mea
project-history-title = Istoric
history-kind-add = Adăugat
history-kind-delete = Șters
history-kind-edit = Editat
export = Exportă
export-json = Exportă JSON
export-csv = Exportă CSV
share-link = Partajează
copy-link = Copiază linkul
in-app-browser = Continuă în browserul tău: această aplicație poate pierde proiectul.
copy-link-failed = Linkul nu a putut fi copiat
open-in-app = Deschide în aplicație
not-found-title = Pagină negăsită
not-found-back = Înapoi la proiecte

### Charts

charts-period = Perioadă
period-all = Tot
period-month = Lună
period-3months = 3 luni
period-year = An
period-custom = Personalizat
charts-tab-categories = Categorii
charts-tab-trends = Tendințe
charts-total-spent = Total cheltuit
charts-avg-per-person = Medie pe persoană
charts-expense-count =
    { $count ->
        [one] { $count } cheltuială
        [few] { $count } cheltuieli
       *[other] { $count } de cheltuieli
    }
charts-nothing-to-show = Nimic de afișat
charts-my-share-skipped =
    { $count ->
        [one] 1 proiect nu este luat în calcul - niciun participant ales sau datele sale nu s-au încărcat.
        [few] { $count } proiecte nu sunt luate în calcul - niciun participant ales sau datele lor nu s-au încărcat.
       *[other] { $count } de proiecte nu sunt luate în calcul - niciun participant ales sau datele lor nu s-au încărcat.
    }

### Categories

category-food = Mâncare
category-transport = Transport
category-accommodation = Cazare
category-leisure = Timp liber
category-shopping = Cumpărături
category-services = Servicii
category-parties-gifts = Petreceri și cadouri
category-other = Altele
categories-manage = Gestionează categoriile
categories-title = Categorii
categories-yours = Categoriile tale
categories-builtin = Implicite
categories-add = Adaugă o categorie
categories-in-parent = în { $parent }
categories-renamed-from = redenumită · inițial { $name }
categories-hidden-hint = ascunsă · cheltuielile ei merg în { $other }
categories-always-shown = mereu afișată
categories-hidden = Ascunsă
categories-new = Categorie nouă
categories-edit = Editează categoria
categories-parent = Socotită în
categories-parent-hint = În statisticile tuturor proiectelor tale, { $name } se socotește în { $parent }.
categories-create = Creează
categories-hide = Ascunde această categorie
categories-hide-hint = Cheltuielile ei apar în { $other } pentru toți membrii.
categories-delete-title = Ștergi „{ $name }”?
categories-delete-body = Cheltuielile vizate ({ $count }) revin în { $parent }. Nicio cheltuială nu este ștearsă.
categories-delete-body-unknown = Cheltuielile ei revin în { $parent }. Nicio cheltuială nu este ștearsă.
categories-delete-warning = Categoria dispare pentru toți membrii proiectului.
categories-summary-created = Create: { $count }
categories-summary-renamed = Redenumite: { $count }
categories-summary-hidden = Ascunse: { $count }
categories-summary-default = Nicio categorie proprie
categories-offline = Categoriile se gestionează doar online. Reconectează-te și încearcă din nou.
categories-error-too-many = Un proiect are cel mult 20 de categorii proprii.
categories-error-full = Acest proiect a atins limita de categorii.
categories-error-name = Dă un nume categoriei.
categories-error-missing = Categoria s-a schimbat între timp. Închide și încearcă din nou.
history-category-created = Categorie creată: { $name }
history-category-edited = Categorie editată: { $name }
history-category-deleted = Categorie ștearsă: { $name }
default-shares-title = Împărțire implicită
default-shares-caption = Cote implicite la adăugarea unei cheltuieli
default-shares-less = O cotă în minus pentru { $name }
default-shares-more = O cotă în plus pentru { $name }
default-shares-count =
    { $count ->
        [one] { $count } cotă
        [few] { $count } cote
       *[other] { $count } de cote
    }
charts-project = Proiect
charts-all-projects = Toate proiectele
charts-date-from = De la
charts-date-to = Până la
charts-total = Total
charts-tab-people = Persoane
charts-tab-projects = Proiecte
charts-scope = Cheltuielile cui
charts-scope-group = Grup
charts-scope-me = Eu
charts-currency = Monedă
charts-my-share = Partea mea
charts-share-of-total = { $pct }% din { $total }
charts-i-paid = Am plătit
charts-paid-more = Cu { $amount } mai mult decât partea mea
charts-paid-less = Cu { $amount } mai puțin decât partea mea
charts-paid-even = Exact partea mea
charts-part-title = Partea ta din fiecare categorie
charts-part-desc = Gri e ce a cheltuit grupul, culoare e ce ai consumat tu.
charts-breakdown-title = Defalcare pe categorii
charts-breakdown-desc = Atinge o felie sau un rând ca să vezi cheltuielile.
charts-of-total = { $amount } din { $total }
charts-show-all = Arată tot ({ $count })
charts-show-less = Arată mai puțin
charts-spend-title = Cheltuieli în timp
charts-group-by = Grupează după
bucket-day = Zi
bucket-week = Săptămână
bucket-month = Lună
charts-avg = med.
charts-cat-title-day = { $category }, zi de zi
charts-cat-title-week = { $category }, săptămână de săptămână
charts-cat-title-month = { $category }, lună de lună
charts-cat-desc = Alege o categorie ca s-o urmărești în timp.
charts-running-title = Total cumulat
charts-running-desc = Din { $date }.
charts-avg-per-day = { $amount } / zi în medie
charts-avg-per-week = { $amount } / săptămână în medie
charts-avg-per-month = { $amount } / lună în medie
charts-people-title = Cine a dus grupul
charts-people-desc = Cât a plătit fiecare, lângă cât a consumat.
charts-paid = Plătit
charts-fair-share = Parte corectă
charts-you = (tu)
charts-net-more = a plătit mai mult
charts-net-less = a plătit mai puțin
charts-balance-title = Soldul tău în timp
charts-balance-desc = Deasupra liniei grupul îți datorează. Dedesubt, tu datorezi grupului.
charts-owed = Ți se datorează
charts-owe = Datorezi
charts-projects-title = Partea ta, pe proiecte
charts-projects-desc = Totalurile se țin pe monede.
history-empty = Niciun eveniment
history-by = De { $name }
not-found-hint = Această pagină nu există sau a fost mutată.
payers-title-paid-by = Plătit de
payers-title-sender = Expeditor
payers-title-received-by = Primit de
gain-rule-notice = De acum, cine primește o încasare le datorează celorlalți partea lor. Soldurile din acest grup s-au schimbat, iar un grup decontat poate arăta din nou datorii: decontează-le printr-un transfer.
gain-rule-notice-dismiss = Am înțeles
debtors-title-debtors = Datorează
debtors-title-recipients = Destinatari
debtors-title-beneficiaries = Beneficiari
debtors-title-for = Pentru
debtors-title-recipient = Destinatar
expense-split-between = împărțit între { $count }
expense-people =
    { $count ->
        [one] { $count } persoană
        [few] { $count } persoane
       *[other] { $count } de persoane
    }

### Welcome

welcome-title = Socotelile tale nu privesc pe nimeni altcineva.
welcome-subtitle = Împarte cheltuielile cu prietenii.
welcome-note = Gratuit. Fără cont. Fără reclame.
welcome-link-title = Un link și toată lumea participă.
welcome-link-body = Nimeni nu trebuie să își creeze cont.
welcome-link-account = Un cont? Niciodată obligatoriu. Îți folosește ca să-ți regăsești proiectele pe alt dispozitiv, să-ți inviți prietenii din aplicație și să-ți partajezi detaliile de plată.
welcome-demo-project = Weekend la Lyon
welcome-private-title = Nimeni nu îți poate citi socotelile. Nici măcar noi.
welcome-private-body = Nume, sume, proiecte: totul este criptat pe dispozitivul tău. Doar tu deții cheia.
welcome-private-names = Nume
welcome-private-amounts = Sume
welcome-private-projects = Proiecte
welcome-scan-title = Fotografiază bonul.
welcome-scan-body = Suma, data și categoria se completează singure. Totul se petrece pe telefonul tău. Fotografia nu este păstrată.
welcome-eu-title = 100% european
welcome-no-ads = Fără reclame
welcome-no-trackers = Fără trackere
welcome-step = Pasul { $current } din { $total }
welcome-next = Înainte
welcome-skip = Omite
welcome-start = Începe
welcome-how-it-works = Cum funcționează, mai exact?

### Help

help-intro = O întrebare frecventă? Apasă pentru a vedea răspunsul.
help-create-project-q = Cum creez un proiect?
help-create-project-a = Din ecranul principal, apasă butonul + de jos. Dă un nume proiectului, alege moneda și gata.
help-add-participants-q = Cum adaug participanți?
help-add-participants-a = Deschide proiectul, apoi adaugă participanți din lista de membri. Fiecare participant poate plăti sau datora la o cheltuială.
help-share-project-q = Cum partajez un proiect?
help-share-project-a = Partajează URL-ul proiectului (cel din bara de adrese). Oricine are linkul poate vedea și edita proiectul.
help-add-expense-q = Cum adaug o cheltuială?
help-add-expense-a = Într-un proiect, apasă +, introdu suma, spune cine a plătit și între cine se împarte. Poți alege și o altă dată decât cea de azi.
help-types-q = Care e diferența dintre cheltuială, transfer și încasare?
help-types-expense = - o achiziție făcută de o persoană și împărțită între mai multe.
help-types-transfer = - o rambursare de la o persoană la alta, fără împărțire.
help-types-gain = - bani primiți (o rambursare, un cadou) care aparțin mai multor persoane: cine i-a primit le datorează celorlalți partea lor.
help-gain-filter-q = Unde găsesc o încasare în filtre?
help-gain-filter-a = O încasare primită de tine este la „Ce datorez”: le datorezi celorlalți partea lor. O încasare în care ai o parte este la „Plățile mele”.
help-past-date-q = Pot data o cheltuială în trecut?
help-past-date-a = Da, câmpul de dată este liber. Momentul creării înregistrării este păstrat separat.
help-who-owes-q = Cum calculează Counted cine ce datorează?
help-who-owes-a = Counted calculează soldul net al fiecărui participant (ce a avansat minus ce datorează), apoi propune cea mai scurtă serie de transferuri care regularizează pe toată lumea.
help-minimal-transfers-q = De ce numărul de transferuri sugerate este minim?
help-minimal-transfers-a = Algoritmul împerechează mai întâi soldurile care se anulează exact, apoi parcurge restul de la cel mai mare creditor la cel mai mare datornic. Rezultatul: mai puține transferuri pentru a regulariza totul.
help-import-tricount-q = Cum import un proiect din Tricount?
help-import-tricount-a = Din ecranul principal, apasă butonul „+” de jos, apoi
help-import-tricount-b = Lipește linkul de partajare al Tricount-ului pe care vrei să-l imporți.
help-import-json-q = Cum import cheltuieli din altă aplicație sau dintr-o foaie de calcul?
help-import-json-a = Counted citește un fișier JSON în formatul său de import, iar un asistent AI îl poate scrie pornind de la aproape orice. Apasă „+”, apoi „Importă un proiect” și „Copiază instrucțiunile pentru un asistent AI” sau alege un fișier pe care îl ai deja.
help-encryption-q = Datele mele sunt criptate?
help-encryption-a = Da. Counted combină două garanții:
help-encryption-e2ee-term = Criptare end-to-end
help-encryption-e2ee-def = - tot ce circulă între tine și server este criptat.
help-encryption-zero-term = Zero acces
help-encryption-zero-def = - criptezi datele înainte de a le trimite, iar serverul stochează doar text cifrat. Nu avem cum să-l citim.
help-encryption-see = Pentru detalii, vezi
help-forgot-password-q = Ce se întâmplă dacă îmi uit parola?
help-forgot-password-warning = Nimeni nu o poate recupera în locul tău.
help-forgot-password-a = Parola ta îți protejează cheile de criptare și nu ne este trimisă niciodată: nimeni - nici noi - nu poate decripta proiectele tale în locul tău. Păstreaz-o în siguranță, ideal într-un manager de parole.
help-forgot-password-recovery = Cu cheia de recuperare din Setări îți alegi o parolă nouă și recuperezi tot. Fără cheie de recuperare, o parolă uitată îți șterge preferințele, datele de plată și codurile prietenilor.
help-archive-delete-q = Cum arhivez sau șterg un proiect?
help-archive-delete-a = Din ecranul proiectului, deschide meniul și alege
help-archive-delete-b = pentru a-l ascunde păstrându-l. Un proiect este șters definitiv când ultimul său membru îl părăsește.
help-delete-account-q = Cum îmi șterg contul?
help-delete-account-a = Deschide Setări și folosește „Șterge-mi contul”. Este imediat și nu poate fi anulat.
help-contact = Altă întrebare? Scrie-ne la

# Receipt scanning (mobile only)
expense-scan = Scanează un bon
scan-in-progress = Se citește bonul…
scan-error-capture = Nu s-a putut face fotografia. Încearcă din nou sau introdu cheltuiala manual.
scan-error-unreadable = Nimic lizibil pe acest bon. Introdu cheltuiala manual.
scan-check-amount = Verifică totalul - nu era tipărit clar.
scan-take-photo = Fă o fotografie
scan-choose-photo = Alege o fotografie
expense-converted-from = Plătit { $amount } { $from } · 1 { $from } = { $rate } { $to }
project-currency = Monedă
project-currency-locked = Moneda este stabilită la crearea proiectului.
currency-search = Caută o monedă

update-required-title = Actualizare necesară
update-required-body = Această versiune de Counted este prea veche pentru a comunica cu serverul. Actualizeaz-o pentru a continua să folosești aplicația.
update-required-button = Actualizează

notifications-label = Notificări
notifications-title = Notificări
notifications-empty = Nimic nou
notifications-reminder = Datorezi { $amount } în { $project }

friends-title = Prieteni
friends-signedout-title = Invită-ți prietenii fără link
friends-add-title = Adaugă un prieten
friends-add-from-project = Adaugă ca prieten
friends-status-friend = Prieteni
friends-status-sent = Trimisă
friends-request-sent = Cerere trimisă
friends-no-account-key = Conectează-te din nou pentru a-ți gestiona prietenii pe acest dispozitiv.
friends-incoming-title = Cereri
friends-accept = Acceptă
friends-decline = Refuză
friends-list-title = Prietenii mei
friends-remove = Elimină
friends-remove-confirm-title = Elimină prietenul
friends-remove-confirm-message = { $email } nu va mai fi printre prietenii tăi, iar tu nu vei mai fi printre ai lui. Oricare dintre voi poate trimite o nouă cerere mai târziu.
friends-no-key = Nu e gata încă
friends-key-mismatch = Serverul a trimis pentru contul tău o cheie publică ce nu se potrivește cu cheia ta privată. Codul tău de securitate e ascuns, iar invitațiile sunt oprite pe acest dispozitiv: poate cineva modifică serverul.
keypair-mismatch = Cheile trimise de server pentru contul tău nu se potrivesc cu cele de pe acest dispozitiv. Invitațiile și schimbările de cheie sunt dezactivate aici până se potrivesc: cineva poate umbla la server.
friends-outgoing-title = Trimise
friends-notify = Anunță printr-un mesaj
friends-notify-message = Trec pe Counted pentru cheltuielile noastre comune. Înscriere gratuită pe https://counted.fr cu adresa { $email }: cererea mea de prietenie așteaptă acolo.
friends-notify-copied = Mesaj copiat
friends-notify-copy-failed = Mesajul nu a putut fi copiat
guests-hint-later = Mai târziu
invite-friends-title = Invită prieteni
invite-friends-hint = Cheia proiectului este criptată pentru fiecare prieten pe acest dispozitiv. Serverul nu o vede niciodată.
invite-friends-empty = Niciun prieten de invitat încă.
invite-friends-button = Invită
invite-sent = { $count ->
    [one] Invitație trimisă
    [few] { $count } invitații trimise
   *[other] { $count } de invitații trimise
}
invitation-badge = Invitație
invitation-to = Alătură-te la „{ $name }”
invitation-to-unnamed = Alătură-te unui proiect
invitation-unreadable = Această invitație nu poate fi deschisă pe acest dispozitiv
invitation-from = De la { $email }
invitation-accept = Alătură-te
invitation-decline = Refuză

# Participants in the create and edit modals, and the "who are you?" picker - see
# docs/plans/friends.md §11.
participants-you-badge = Tu
participants-others = Alți participanți
participants-removed = Eliminați
participant-restore = Restabilește
participants-duplicate = „{ $name }” este deja în listă.
participants-input-label = Adaugă un prieten sau scrie un nume
participants-input-placeholder = Prieten sau orice nume
participants-suggest-friend = Prieten · intră ca „{ $name }”, primește o invitație
participants-suggest-not-ready = Prieten · încă nu e pregătit
participants-suggest-guest = Adaugă „{ $text }”
participants-suggest-guest-sub = Invitat
participants-friends = Prietenii tăi
participants-all-friends = Toți prietenii
participants-invite-badge = De invitat
participants-guest-badge = Invitat
participants-rename = Redenumește: { $name }
participants-remove = Elimină: { $name }
participants-rename-label = Nume nou
participants-rename-save = Salvează numele
participants-rename-hint = Numele pe care îl văd toți în acest proiect. Invitația merge în continuare la { $email }.
participants-invited-badge = Invitat
participants-invited-sub = { $email } · încă neacceptată
participants-invited-pending = Invitație încă neacceptată
participants-unlinked = Nelegat de un cont
add-project-create-invite = Creează și invită: { $count }
edit-project-save-invite = Salvează și invită: { $count }
edit-project-you-are = În acest proiect ești { $name }
edit-project-no-identity = Încă nu ai ales cine ești
edit-project-switch = Schimbă
edit-project-choose = Alege
invite-failed = Aceste invitații nu au putut fi trimise: { $emails }
invite-waiting = Acești prieteni trebuie să deschidă Counted o dată înainte de a putea fi invitați: { $emails }
key-offer-title = Deschizi { $name }?
key-offer-body = Ai primit un nou acces la acest proiect. Acceptă-l dacă vine de la cineva pe care îl cunoști.
key-offer-use = Deschide
invite-again = Invită din nou
friend-picker-title = Adaugă prieteni
user-selection-invited-hint = { $email } te-a invitat în „{ $project }”.
user-selection-suggested = Sugerat
user-selection-suggested-sub = { $email } te-a adăugat cu acest nume
user-selection-confirm-as = Eu sunt { $name }
user-selection-missing = Numele tău nu e aici? Roagă un participant să te adauge din setările proiectului.

## Cheltuieli recurente

repeat-label = Repetă
repeat-none = Nu se repetă
repeat-weekly = În fiecare săptămână
repeat-biweekly = La fiecare 2 săptămâni
repeat-monthly = În fiecare lună
repeat-quarterly = La fiecare 3 luni
repeat-yearly = În fiecare an
repeat-every-weeks = La fiecare { $count } săpt.
repeat-every-months = La fiecare { $count } luni
repeat-every-years = La fiecare { $count } ani
repeat-custom = Personalizat…
repeat-every = La fiecare
repeat-unit-weeks = săpt.
repeat-unit-months = luni
repeat-unit-years = ani
repeat-on-weekday = ziua: { $weekday }
repeat-on-day = pe { $day }
repeat-on-day-month = pe { $day } { $month }
repeat-month-end = În lunile mai scurte cade în ultima zi.
repeat-ends = Se termină
repeat-ends-never = Niciodată
repeat-ends-on = La o dată
repeat-ends-after = După
repeat-fewer = Mai puține
repeat-more = Mai multe
repeat-last-on = ultima pe { $date }
repeat-variable = Suma se schimbă de fiecare dată
repeat-variable-hint = Fiecare e adăugată cu ultima sumă și marcată „de confirmat”.
repeat-done = Gata
repeat-no-end = Fără sfârșit
repeat-until = Până pe { $date }
repeat-occurrences = Număr de repetări: { $count }
repeat-offline = Necesită conexiune. Cheltuiala în sine poate fi adăugată oricum.
repeat-foreign = Se repetă ca { $amount } { $currency }, convertit o dată la cursul de azi. Vei fi avertizat dacă cursul se schimbă cu peste 5 %.
repeat-backfill = Începe în trecut. Cheltuieli adăugate acum: { $count }.
add-and-repeat = Adaugă și repetă
weekday-1 = luni
weekday-2 = marți
weekday-3 = miercuri
weekday-4 = joi
weekday-5 = vineri
weekday-6 = sâmbătă
weekday-7 = duminică
recurring-title = Cheltuieli recurente
recurring-strip = Cheltuieli recurente: { $count }
recurring-next = Următoarea: { $name }, { $date }
recurring-to-confirm = De confirmat: { $count }
recurring-per-month = Pe lună, aprox.
recurring-your-share = Partea ta
recurring-active = Active
recurring-paused = Întrerupte
recurring-finished = Încheiate
recurring-paid-by = plătită de { $name }
recurring-next-on = Următoarea pe { $date }
recurring-progress = { $done } din { $total }
recurring-rate-badge = Curs modificat cu { $percent } %
recurring-empty = Încă nu se repetă nimic. Alege „Repetă” când adaugi o cheltuială: chirie, abonamente, facturi.
recurring-next-ones = Următoarele
recurring-added-so-far = Adăugate până acum
recurring-set-up-by = Creată de
recurring-pause = Întrerupe
recurring-resume = Reia
recurring-stop = Oprește repetarea
recurring-stop-title = Oprești „{ $name }”?
recurring-stop-message = Nu se va mai repeta. Cheltuielile deja adăugate rămân.
recurring-resume-title = Reiei „{ $name }”?
recurring-resume-message = Următoarea pe { $date }. Datele ratate în timpul pauzei nu se adaugă.
recurring-edit-title = Editează cheltuiala recurentă
recurring-edit-banner = Modificările se aplică de pe { $date }. Cheltuielile deja adăugate rămân așa cum sunt.
recurring-next-on-label = Următoarea pe
recurring-next-too-early = Data următoare trebuie să fie după ultima cheltuială deja adăugată.
recurring-use-stop = Pentru a o încheia, folosește „Oprește repetarea” din cheltuiala recurentă.
recurring-drift = Cursul { $currency } s-a schimbat cu { $percent } % de la creare. Fiecare e încă adăugată ca { $amount } { $project_currency } (1 { $currency } = { $rate }). La cursul de azi ar fi { $today_amount } { $project_currency }.
recurring-use-rate = Folosește cursul de azi
recurring-keep = Păstrează { $amount } { $currency }
recurring-added = Cheltuieli recurente adăugate: { $count }
recurring-blocks-removal = { $name } nu poate fi eliminat încă: face parte din { $rules }. Scoate-l pe { $name } din ele sau oprește-le, apoi salvează din nou.
history-recurring-added = Adăugată automat: { $name } ({ $date })
history-recurring-created = Cheltuială recurentă creată: { $name }
history-recurring-edited = Cheltuială recurentă editată: { $name }
history-recurring-paused = Cheltuială recurentă pusă pe pauză: { $name }
history-recurring-resumed = Cheltuială recurentă reluată: { $name }
history-recurring-stopped = Cheltuială recurentă oprită: { $name }
occurrence-recurring = Cheltuială recurentă
occurrence-auto = Adăugată automat de o cheltuială recurentă.
occurrence-auto-next = Adăugată automat de o cheltuială recurentă. Următoarea pe { $date }.
occurrence-auto-stopped = Adăugată automat de o cheltuială recurentă oprită între timp.
occurrence-manage = Gestionează
estimate-badge = De confirmat
planned-badge = Planificat
catch-up-add = Adaugă { $day }
evening-reminder-offer = Un memento la { $time }?
evening-reminder-no = Nu, mersi
evening-reminder-yes = Da
evening-reminder-title = Memento de seară
evening-reminder-time = Ora mementoului
evening-reminder-text = Vreo cheltuială azi?
category-parts-title = Mai multe categorii
category-parts-single = Doar una
category-parts-add = Categorie
category-parts-too-much = Categoriile însumează întreaga sumă sau mai mult.
category-parts-row = { $category } · { $count } categorii
wallets-title = Carduri și conturi
wallets-unspecified = Nespecificat
wallets-groups = Grupuri
wallets-error-too-many = Cel mult opt: arhivează mai întâi unul.
wallet-sheet-title = Card sau cont
wallet-deferred = Debitare amânată
wallet-debit-day = Debitat pe
wallet-debit-on = Se debitează pe { $day } { $month }
wallet-paid-with = Plătit cu
wallet-archive = Arhivează
wallets-offline = Cardurile și conturile se gestionează doar online. Reconectează-te și încearcă din nou.
wallets-error-name = Dă-i un nume.
wallets-error-missing = S-a schimbat între timp. Închide și încearcă din nou.
history-wallet-added = Card sau cont adăugat: { $name }
history-wallet-edited = Card sau cont modificat: { $name }
history-wallet-archived = Card sau cont arhivat: { $name }
expense-pending = În așteptare
estimate-title = Sumă de confirmat.
estimate-body = Adăugată cu suma anterioară. Introdu suma reală când o afli.
estimate-confirm = Confirmă suma
apply-to = Aplică pentru
apply-this-only = Doar această cheltuială
apply-and-next = Aceasta și următoarele
apply-and-next-hint = Cheltuiala recurentă se schimbă de pe { $date }
apply-rule-failed = Cheltuiala a fost salvată, dar cheltuiala recurentă nu a fost modificată.
occurrence-delete-message = „{ $name }” din { $date } va fi ștearsă definitiv. Repetarea continuă, iar această dată nu va reveni.
occurrence-delete-one = Șterge doar aceasta
occurrence-delete-stop = Șterge și oprește repetarea
error-recurring-clock = Ceasul acestui dispozitiv o ia înainte. Verifică data și ora.
error-recurring-not-found = Această cheltuială recurentă nu mai există.
error-recurring-stale = Cineva a modificat între timp această cheltuială recurentă. A fost reîncărcată: verific-o și salvează din nou.
error-too-many-recurring = Acest proiect are deja 50 de cheltuieli recurente. Oprește una de care nu mai ai nevoie ca să adaugi alta.
error-user-in-recurring = Acest participant face parte dintr-o cheltuială recurentă. Scoate-l mai întâi din ea sau oprește-o.

home-owed-to-you = Ți se datorează
home-you-owe = Datorezi
home-details-show = Vezi detaliile
home-details-hide = Ascunde detaliile
home-all-settled = Totul este decontat
home-pay = Plătește
home-remind = Amintește
home-remind-message = Mic memento: mai sunt rambursări de făcut în { $project }.
home-remind-sent = Memento trimis
home-row-owed = ți se datorează
home-row-owe = datorezi
home-row-settled = La zi
home-row-quits = Ești la zi
home-row-pending =
    { $count ->
        [one] { $count } rambursare în așteptare
        [few] { $count } rambursări în așteptare
       *[other] { $count } de rambursări în așteptare
    }
home-totals-partial = Fără proiectele fără curs de schimb
error-account-key-changed = Cheia contului tău s-a schimbat pe alt dispozitiv. Conectează-te din nou ca să continui.
settings-security = Securitate
settings-change-password-hint = Proiectele și datele tale rămân la fel. Celelalte dispozitive ale tale sunt deconectate.
change-password-title = Schimbă-ți parola
change-password-current = Parola actuală
change-password-new = Parola nouă
change-password-confirm = Confirmă parola nouă
change-password-mismatch = Cele două parole noi nu se potrivesc.
change-password-submit = Schimbă parola
change-password-submitting = Se schimbă…
change-password-done = Parola a fost schimbată. Celelalte dispozitive ale tale au fost deconectate.
error-rotation-incomplete = Contul tău s-a schimbat între timp. Încearcă din nou.
error-key-lifecycle-unavailable = Încă nu e disponibil: mai întâi toată lumea are nevoie de cea mai nouă versiune a aplicației.
compromised-title = Schimbă parola și cheile
compromised-body = Parola și cheile contului tău sunt înlocuite, iar toate celelalte dispozitive sunt deconectate. Prietenii tăi vor vedea că se schimbă codul tău de securitate: comparați-l din nou.
compromised-switch = Parola mea poate fi compromisă
compromised-switch-hint = Înlocuiește și cheile contului tău.
compromised-recovery-note = Vei primi o nouă cheie de recuperare.
compromised-submit = Înlocuiește parola și cheile
compromised-done = Parola și cheile contului au fost înlocuite. Roagă-ți prietenii să compare noul tău cod de securitate.
friends-code-matches = Codul se potrivește
friends-code-trusted = Cod confirmat.
settings-recovery-key = Cheie de recuperare
settings-recovery-key-pending = O cheie nouă o înlocuiește pe { $when }. Nu ai fost tu? Anuleaz-o cu cheia actuală.
settings-recovery-key-pending-new = Noua ta cheie intră în vigoare pe { $when }.
recovery-key-cancel-replacement = Anulează cheia nouă
recovery-key-title = Cheia ta de recuperare
recovery-key-body = Noteaz-o sau salveaz-o unde doar tu ai acces. Counted nu o poate afișa din nou și nici recupera pentru tine.
recovery-key-copy = Copiază
recovery-key-copied = Copiată
recovery-key-save = Salvează ca fișier
recovery-key-print = Tipărește
recovery-key-next = Continuă
recovery-key-confirm-last = Pentru a verifica dacă ai copiat corect cheia, scrie ultimele ei 4 caractere.
recovery-key-confirm-mismatch = Caracterele nu se potrivesc. Verifică-le și încearcă din nou.
recovery-key-password-body = Introdu parola ca să salvezi cheia în cont.
recovery-key-submit = Salvează cheia
recovery-key-done = Cheia de recuperare a fost salvată.
recovery-key-replacement-done = Cheia nouă a fost salvată. O înlocuiește pe cea actuală peste 72 de ore; până atunci cea actuală încă funcționează.
recovery-key-field = Cheie de recuperare
recovery-key-file-intro = Cheie de recuperare Counted
recovery-key-cancel-done = Cheia nouă a fost anulată.
recovery-check-body = Scrie sau lipește cheia ta de recuperare o singură dată.
recovery-check-open-file = Deschide fișierul
recovery-check-done = Gata
compromised-new-key = Salvează acum noua cheie de recuperare: o înlocuiește pe cea veche.
pending-reset-title = Resetare cerută
pending-reset-body = Intră în vigoare pe { $when }. Nu ai fost tu? Anulează cu parola ta.
pending-reset-cancel = Anulează resetarea
pending-reset-cancelled = Resetarea a fost anulată.
undelivered-notice-title = E-mailul de securitate nu a fost trimis
undelivered-password-changed = Parola ta a fost schimbată
undelivered-recovery-key-set = Cheie de recuperare creată
undelivered-recovery-key-replacement = Cheie de recuperare nouă cerută
undelivered-reset-requested = Resetare a contului cerută
undelivered-reset-cancelled = Resetare anulată
undelivered-account-recovered = Cont recuperat
undelivered-reset-undone = Cont restabilit
undelivered-account-disabled = Cont dezactivat
login-forgot = Ai uitat parola?
forgot-title = Ai uitat parola
forgot-body = Introdu adresa de e-mail. Dacă are un cont, trimitem un link pentru a alege o parolă nouă.
forgot-submit = Trimite linkul
forgot-sent = Dacă această adresă are un cont, un link e pe drum. Expiră în 24 de ore.
reset-title = Recuperează-ți contul
reset-with-key-body = Introdu cheia de recuperare și o parolă nouă: totul revine cum era.
reset-submit-key = Recuperează-mi contul
reset-no-key = Nu am cheia de recuperare
reset-without-key-title = Resetează fără cheia de recuperare
reset-without-key-body = Contul tău începe din nou cu o parolă nouă peste 72 de ore. Proiectele revin de pe dispozitivele tale și din linkurile de partajare; preferințele, datele de plată și codurile prietenilor nu. Până atunci parola actuală funcționează și poate anula resetarea.
reset-name = Numele tău
reset-submit-request = Resetează-mi contul
reset-requested = Gata. Parola nouă funcționează de la { $when }. Până atunci parola actuală funcționează și poate anula.
reset-pending-already = O resetare așteaptă deja până la { $when }. O nouă cerere reîncepe cele 72 de ore.
recovered-done = Contul tău a revenit. Celelalte dispozitive au fost deconectate.
session-ended = Sesiunea s-a încheiat. Conectează-te din nou: proiectele tale sunt tot aici.
login-reset-undoable = Această parolă a fost înlocuită printr-o resetare în ultimele 30 de zile. Dacă nu ai cerut-o, anuleaz-o: contul revine cum era.
login-undo-reset = Anulează resetarea
reset-undone = Resetarea a fost anulată. Contul e ca înainte.
error-reset-pending = Parola nouă funcționează când resetarea intră în vigoare, la 72 de ore după cerere.
error-reset-blocks-key-change = O resetare a acestui cont este în așteptare. Această modificare merge din nou după ce resetarea intră în vigoare sau este anulată.
error-account-disabled = Acest cont a fost șters la scurt timp după o resetare și așteaptă să fie eliminat. Parola anterioară încă poate anula resetarea.
error-deletion-held = O resetare sau o schimbare de cheie este în așteptare. Pentru a șterge acum, introdu cheia de recuperare pe care o aveai înainte.
error-recovery-key-invalid = Această cheie de recuperare nu deschide acest cont.
error-recovery-key-held = Această cheie nouă nu este încă activă.
error-project-key-required = Acest proiect are nevoie de cheia lui. Deschide-l din nou din linkul de partajare.
names-or = { $first } sau { $last }
participants-admin-badge = Admin
edit-project-succession = Dacă proiectul rămâne fără admin, rolul trece la membrul cu cont care este în proiect de cel mai mult timp.
member-sheet-account = Membru cu cont
member-actions = Acțiuni pentru { $name }
member-make-admin = Dă rolul de admin
member-make-admin-hint = Va putea schimba cheia proiectului și elimina pe cineva.
member-made-admin = { $name } are acum rolul de admin.
group-security = Securitatea proiectului
group-security-admin = Securitatea proiectului · ai rolul de admin
group-rotate = Schimbă cheia proiectului
group-rotate-hint = Dacă linkul proiectului a fost compromis: cei care au linkul vechi pierd accesul la proiect.
group-remove = Elimină pe cineva din proiect
group-remove-hint = Îi ia accesul și schimbă cheia în același timp.
group-admins-only = Doar pentru admini.
group-admins-only-account = Doar pentru admini, care au cont.
group-ask-admin = Cere-i adminului proiectului: { $names }.
group-ask-admins = Cere-le adminilor proiectului: { $names }.
group-ask-an-admin = Cere-i unui admin al proiectului.
group-with-account = Cu cont
group-free = Gratuit
group-sign-in-hint = Un admin al proiectului ({ $names }) îți poate da apoi rolul.
group-sign-in-hint-any = Un admin al proiectului îți poate da apoi rolul.
group-no-admin = Acest proiect nu are admin, așa că cheia lui nu se poate schimba.
group-hide = Ascunde pe cineva
group-hide-hint = Ascunde persoana din liste fără să-i ia accesul: linkul și cheia funcționează în continuare.
group-recreate-hint = Acest proiect nu are admin. Ca să elimini pe cineva, creează un proiect nou.
group-recreate = Creează un proiect nou
group-no-admin-yet = Acest proiect nu are încă admin.
group-creator-hint = Doar tu poți deveni admin al acestui proiect, creându-ți un cont.
group-creator-elsewhere-hint = Doar persoana care a creat proiectul poate deveni adminul lui, creându-și un cont. Altfel, creează un proiect nou ca să elimini pe cineva.
member-revoke-admin = Retrage rolul de admin
member-revoke-admin-hint = Nu va mai putea schimba cheia proiectului sau elimina pe cineva.
member-revoked-admin = { $name } nu mai are rolul de admin.
member-step-down = Renunță la rolul de admin
member-step-down-hint = Nu vei mai putea schimba cheia proiectului sau elimina pe cineva.
member-stepped-down = Nu mai ai rolul de admin.
member-remove = Elimină din proiect
member-remove-hint = Schimbă cheia proiectului: { $name } nu va mai putea citi nimic nou.
member-hide = Ascunde din liste
error-user-not-admin = Acest membru nu este admin.
error-creator-proof-invalid = Acest dispozitiv nu a creat acest proiect.
error-project-has-admin = Acest proiect are deja un admin.
error-stale-rev = Între timp, asta a fost modificat pe alt dispozitiv. Încearcă din nou.
error-rev-required = Ca să salvezi această modificare, ai nevoie de o versiune mai nouă a aplicației. Actualizează aplicația.
participants-reloaded = Cineva a modificat între timp participanții. Au fost reîncărcați: verifică-i și salvează din nou.
participants-reload-unreadable = Unii participanți nu pot fi citiți pe acest dispozitiv, așa că modificările participanților nu s-au salvat. Deschide din nou proiectul.
error-not-project-admin = Doar adminii proiectului pot face asta.
error-user-not-claimed = Această persoană nu are cont, deci nu poate fi admin.
error-project-key-rotated = Cheia proiectului s-a schimbat. Cere linkul nou unui membru.
error-project-rotating = Cheia proiectului se schimbă acum. Încearcă din nou peste o clipă.
error-rotation-expired = Schimbarea cheii a durat prea mult și a fost anulată. Ia-o de la capăt.
error-rotation-rows-changed = Proiectul s-a schimbat în timpul schimbării cheii. Ia-o de la capăt.
project-rotated-title = Nu mai ai acces la acest proiect
project-rotated-body = Cheia acestui proiect a fost schimbată de admin. Cere-i linkul nou.
store-locked-title = Datele tale salvate sunt blocate
store-locked-body = Counted nu a putut deschide datele salvate pe acest telefon. Deblochează telefonul, apoi încearcă din nou.
store-lost-title = Acest telefon a pierdut cheia datelor sale
store-lost-body = Counted nu mai poate deschide datele salvate pe acest telefon. Resetează-l ca să o iei de la capăt: proiectele salvate în contul tău revin când te conectezi.
store-retry = Încearcă din nou
store-reset = Resetează acest telefon
store-reset-warning = Proiectele care nu sunt salvate într-un cont se vor pierde definitiv.
store-reset-confirm = Resetează și pierde-le
store-memory-title = Acest telefon nu îți poate proteja datele
store-memory-body = Counted nu salvează nimic pe el. Conectează-te de fiecare dată când deschizi aplicația și îți găsești proiectele.
set-aside-title = Proiecte lipsă găsite: { $count }
set-aside-delete-title = Ștergi aceste proiecte?
set-aside-delete-message = Acest dispozitiv le va pierde definitiv.
project-rotated-open-link = Deschide un link
rotation-remove-title = Elimini { $name } din proiect?
rotation-rotate-title = Schimbi cheia proiectului?
rotation-remove-body = Eliminarea unui membru înseamnă generarea unei chei noi. Va trebui să trimiți linkul nou persoanelor fără cont.
rotation-rotate-body = Cine are linkul vechi pierde accesul la proiect. Va trebui să trimiți linkul nou persoanelor fără cont.
rotation-boxed =
    { $count ->
        [0] Niciun alt membru nu va primi cheia automat
        [one] { $count } membru va primi cheia automat
        [few] { $count } membri vor primi cheia automat
       *[other] { $count } de membri vor primi cheia automat
    }
rotation-by-link-title = Persoane cărora va trebui să le trimiți linkul nou
rotation-by-link-hint = Aceste persoane nu au cont. Le vei trimite linkul imediat după.
rotation-names-and = { $first } și { $last }
rotation-names-and-others = { $names } și încă { $count }
rotation-confirm-remove = Elimină și schimbă cheia
rotation-confirm-rotate = Schimbă cheia
claims-reset = Resetează cine e cine
claims-reset-title = Resetezi cine e cine?
claims-reset-body = Fiecare membru își confirmă din nou participantul.
claims-reset-first = Mai întâi resetează cine e cine
claims-unsynced = Se așteaptă o sincronizare
claims-readable = Cine e cine se poate citi din nou
rotation-sealed =
    { $count ->
        [one] { $shown } element criptat din nou
        [few] { $shown } elemente criptate din nou
       *[other] { $shown } de elemente criptate din nou
    }
rotation-done-title = Cheia nouă e activă
rotation-done-removed = { $name } nu mai face parte din proiect.
rotation-done-rotated = Cheia proiectului s-a schimbat.
rotation-done-boxed =
    { $count ->
        [0] Niciun alt membru nu a primit cheia automat.
        [one] { $count } membru a primit cheia automat.
        [few] { $count } membri au primit cheia automat.
       *[other] { $count } de membri au primit cheia automat.
    }
rotation-new-link =
    { $count ->
        [0] Link nou pentru proiect
        [one] Link nou de trimis · { $count } persoană fără cont
        [few] Link nou de trimis · { $count } persoane fără cont
       *[other] Link nou de trimis · { $count } de persoane fără cont
    }
rotation-link-renewed = Linkul a fost reînnoit cu succes.
security-securing = Se securizează…
login-securing-finish = Termină pe dispozitivul pe care l-ai folosit.
login-securing-recovery = Folosește cheia de recuperare
login-securing-reset = Resetează parola
security-recovery-check = De verificat
fault-title = Problemă cu serverul
fault-waiting = În așteptare
fault-ask-link = Cere linkul
fault-replace-keys = Înlocuiește cheile
fault-ask-message = Îmi poți trimite din nou linkul pentru „{ $name }”?
fault-to-redo = De refăcut
fault-redo-remove = Elimină: { $name }
manifest-key-change = Cheia se schimbă
manifest-member-check = Se așteaptă un membru
history-key-changed = Cheia proiectului schimbată
history-member-removed = { $name } nu mai face parte din proiect
history-claim-converted = Asociere cu contul actualizată: { $name }
project-rotated-row-hint = Cheia s-a schimbat. Cere linkul nou.

## Settings and Friends redesign (docs/plans/friends-settings-redesign.md)
settings-group-sharing = Partajare
settings-group-help = Ajutor și informații
settings-recovery-key-created = Creată
settings-recovery-key-missing = De creat
settings-recovery-key-replacing = Înlocuire în așteptare
settings-password = Parolă
settings-recovery-key-footnote = Fără cheie de recuperare, o parolă uitată îți șterge preferințele, datele de plată și codurile prietenilor.
erase-device-row = Șterge acest dispozitiv
erase-device-row-hint = Te deconectează și șterge datele salvate pe acest dispozitiv.
account-delete-hint = Imediat și definitiv.
settings-open-source = Sursă deschisă, AGPL-3.0
settings-upsell-short = Fără cont, proiectele tale rămân pe acest dispozitiv. Cu un cont, te urmează peste tot, criptate.
settings-locked-group = Cu un cont
settings-locked-payment-short = O văd cei care îți datorează
payment-methods-title = Metode de plată
payment-methods-row-hint = Partajate cu prietenii tăi
payment-methods-intro = Partajate cu prietenii tăi. Criptate cu contul tău.
payment-methods-footnote = O metodă de plată se partajează (max. 20) cu membrii proiectelor tale în fila Regularizare.
payment-method-shared-pill = Partajată
payment-method-share-groups = Partajează în grupurile tale
payment-method-label-optional = Nume (opțional)
payment-method-delete-confirm-title = Ștergi această metodă de plată?
payment-method-delete-confirm-message = { $name } nu va mai fi afișată în proiectele tale.
payment-methods-empty-title = Nicio metodă de plată
payment-methods-empty-body = Adaugă IBAN-ul tău sau aplicația de plată: cei care îți datorează o vor vedea.
payment-method-masked = { $kind } care se termină în { $last }
friends-to-check = De verificat
friends-code-changed-row = Codul lui s-a schimbat
friends-own-code = Codul tău de siguranță
friends-own-code-hint = Prietenii tăi văd acest cod când îți deschid fișa. Dacă e același și la ei, chiar pe tine te invită.
friends-received = Primite
friends-received-on = Primită pe { $date }
friends-pending = În așteptare
friends-from-project = Dintr-un proiect
friends-accept-label = Acceptă cererea de la { $email }
friends-decline-label = Refuză cererea de la { $email }
friends-send = Trimite
friends-sent-hint = Nu are încă un cont? Anunț-o: mesajul o invită să se înscrie cu această adresă.
friends-add-shares = Această persoană îți va vedea numele și adresa: { $name }, { $email }
friends-shared-projects = Proiecte comune
friends-shared-count = { $count ->
    [one] { $count } proiect comun
    [few] { $count } proiecte comune
   *[other] { $count } de proiecte comune
}
friends-shared-all = Vezi tot
friends-name-pending = Încă fără nume
settings-name-title = Numele tău
name-shared-hint = Prietenii văd acest nume
name-not-shown = Acest nume nu poate fi afișat. Schimbă-l.
friends-mail-checkbox = Trimite și o invitație pe e-mail
friends-mail-helper = E-mailul nu este criptat end-to-end și va fi procesat de furnizorul nostru. Adresa ta va apărea în e-mailul trimis.
friends-mail-learn-more = Află mai multe
friends-sent-mail-hint = Counted trimite un e-mail la această adresă, cu excepția cazului în care a primit recent o invitație sau s-a dezabonat.
friends-sent-private-hint = Nimic nu a ieșit din criptare.
friends-add-another = Adaugă pe altcineva
unsubscribe-title = E-mailuri de invitație
unsubscribe-body = Oprești toate e-mailurile de invitație de la Counted către această adresă? Prietenii tăi te pot invita în continuare în aplicație.
unsubscribe-kept = Pentru a respecta această alegere, Counted păstrează o amprentă a adresei, niciodată adresa în sine.
unsubscribe-confirm = Nu-mi mai trimite niciodată invitații pe e-mail
unsubscribe-done = Gata. Counted nu va mai trimite e-mailuri de invitație la această adresă.
friends-their-code = Codul lui de siguranță
friends-code-compare-hint = Citiți-l împreună. Trebuie să vadă același cod în partea de sus a paginii Prieteni.
friends-no-key-hint = Nu e gata încă: cheia lui se creează data viitoare când deschide Counted. Până atunci, nu-l poți invita.
friends-remove-row = Elimină din prietenii mei
friends-new-code = Cod nou
friends-key-changed-hint-short = Verificați acest cod împreună, în afara acestei aplicații. Până atunci, invitațiile cu el sunt blocate.
friends-kem-changed-title = Cheia lui a fost înlocuită
friends-kem-changed-body = Partea post-cuantică a cheii lui s-a schimbat, dar codul nu. Securizarea unui cont le schimbă pe amândouă, deci cineva poate a înlocuit această cheie. Invitațiile cu el rămân blocate.
friends-kem-changed-hint = Îl poți elimina, apoi poți trimite o nouă cerere: cheia lui va fi fixată din nou.
friends-key-unsigned-body = Cheile lui nu se potrivesc cu codul lui. Invitațiile cu el rămân blocate.
friends-compare-again = Compară din nou
friends-verified = Verificat
friends-verified-hint = Orice schimbare de cheie îți cere să compari din nou.
friends-qr = Cod QR
friends-qr-scan = Scanează QR-ul
friends-qr-match = Codurile se potrivesc
friends-qr-mark = Marchează verificat
friends-qr-mismatch = Codurile diferă
friends-qr-none = Niciun cod găsit
friends-pending-sheet = Cerere trimisă, în așteptare.
friends-withdraw-row = Anulează cererea
friends-empty-title = Niciun prieten încă
friends-empty-body = Adaugă pe cineva prin e-mail, apoi invită-l într-un proiect fără să partajezi un link.
friends-requests-empty-title = Nicio cerere
friends-requests-empty-body = Cererile pe care le primești și le trimiți apar aici.
friends-code-hidden = Codul tău e ascuns.
friends-code-hidden-body = O cheie trimisă pentru contul tău nu se potrivește cu acest dispozitiv. Invitațiile sunt dezactivate aici.

### Link preview

share-preview-title = Cheltuielile noastre pe Counted
share-preview-description = Deschide linkul ca să vezi cheltuielile și cine cui cât datorează. Fără cont, criptat pe dispozitivul tău.

### Currency names

currency-EUR = Euro
currency-AED = Dirham din Emiratele Arabe Unite
currency-AFN = Afgani afgan
currency-ALL = Lek
currency-AMD = Dram armenesc
currency-AOA = Kwanza angoleză
currency-ARS = Peso argentinian
currency-AUD = Dolar australian
currency-AWG = Florin aruban
currency-AZN = Manat azer
currency-BAM = Marcă convertibilă
currency-BBD = Dolar din Barbados
currency-BDT = Taka din Bangladesh
currency-BHD = Dinar din Bahrain
currency-BIF = Franc burundez
currency-BMD = Dolar din Bermuda
currency-BND = Dolar din Brunei
currency-BOB = Boliviano
currency-BRL = Real
currency-BSD = Dolar din Bahamas
currency-BTN = Ngultrum din Bhutan
currency-BWP = Pula Botswana
currency-BYN = Rublă belarusă
currency-BZD = Dolar din Belize
currency-CAD = Dolar canadian
currency-CDF = Franc congolez
currency-CHF = Franc elvețian
currency-CLP = Peso chilian
currency-CNY = Yuan chinezesc
currency-COP = Peso columbian
currency-CRC = Colón costarican
currency-CUP = Peso cubanez
currency-CVE = Escudo caboverdian
currency-CZK = Coroană cehă
currency-DJF = Franc djiboutian
currency-DKK = Coroană daneză
currency-DOP = Peso dominican
currency-DZD = Dinar algerian
currency-EGP = Liră egipteană
currency-ERN = Nakfa eritreeană
currency-ETB = Birr etiopian
currency-FJD = Dolar fijian
currency-FKP = Liră din Insulele Falkland
currency-GBP = Liră sterlină
currency-GEL = Lari georgian
currency-GHS = Cedi ghanez
currency-GIP = Liră din Gibraltar
currency-GMD = Dalasi din Gambia
currency-GNF = Franc guineean
currency-GTQ = Quetzal guatemalez
currency-GYD = Dolar guyanez
currency-HKD = Dolar din Hong Kong
currency-HNL = Lempira honduriană
currency-HTG = Gourde din Haiti
currency-HUF = Forint
currency-IDR = Rupie indoneziană
currency-ILS = Shekel israelian nou
currency-INR = Rupie indiană
currency-IQD = Dinar irakian
currency-IRR = Rial iranian
currency-ISK = Coroană islandeză
currency-JMD = Dolar jamaican
currency-JOD = Dinar iordanian
currency-JPY = Yen japonez
currency-KES = Șiling kenyan
currency-KGS = Som kârgâz
currency-KHR = Riel cambodgian
currency-KMF = Franc comorian
currency-KPW = Won nord-coreean
currency-KRW = Won sud-coreean
currency-KWD = Dinar kuweitian
currency-KYD = Dolar din Insulele Cayman
currency-KZT = Tenge kazahă
currency-LAK = Kip laoțian
currency-LBP = Liră libaneză
currency-LKR = Rupie srilankeză
currency-LRD = Dolar liberian
currency-LSL = Loti lesothian
currency-LYD = Dinar libian
currency-MAD = Dirham marocan
currency-MDL = Leu moldovenesc
currency-MGA = Ariary malgaș
currency-MKD = Denar
currency-MMK = Kyat din Myanmar
currency-MNT = Tugrik mongol
currency-MOP = Pataca din Macao
currency-MRU = Ouguiya mauritană
currency-MUR = Rupie mauritiană
currency-MVR = Rufiyaa maldiviană
currency-MWK = Kwacha malawiană
currency-MXN = Peso mexican
currency-MYR = Ringgit malaiezian
currency-MZN = Metical mozambican
currency-NAD = Dolar namibian
currency-NGN = Naira nigeriană
currency-NIO = Córdoba oro
currency-NOK = Coroană norvegiană
currency-NPR = Rupie nepaleză
currency-NZD = Dolar neozeelandez
currency-OMR = Rial omanez
currency-PAB = Balboa panameză
currency-PEN = Sol
currency-PGK = Kina din Papua-Noua Guinee
currency-PHP = Peso filipinez
currency-PKR = Rupie pakistaneză
currency-PLN = Zlot
currency-PYG = Guarani
currency-QAR = Rial qatarian
currency-RON = Leu românesc
currency-RSD = Dinar sârbesc
currency-RUB = Rublă rusească
currency-RWF = Franc rwandez
currency-SAR = Rial saudit
currency-SBD = Dolar din Insulele Solomon
currency-SCR = Rupie seychelleză
currency-SDG = Liră sudaneză
currency-SEK = Coroană suedeză
currency-SGD = Dolar singaporez
currency-SHP = Liră din Sfânta Elena (Sfânta Elena și Ascension)
currency-SLE = Leone din Sierra Leone
currency-SOS = Șiling somalez
currency-SRD = Dolar surinamez
currency-SSP = Liră din Sudanul de Sud
currency-STN = Dobra din São Tomé și Príncipe
currency-SVC = Colon El Salvador
currency-SYP = Liră siriană
currency-SZL = Lilangeni din Swaziland
currency-THB = Baht thailandez
currency-TJS = Somoni tadjic
currency-TMT = Manat turkmen
currency-TND = Dinar tunisian
currency-TOP = Pa’anga tongană
currency-TRY = Liră turcească
currency-TTD = Dolar din Trinidad și Tobago
currency-TWD = Dolar nou din Taiwan
currency-TZS = Șiling tanzanian
currency-UAH = Grivnă
currency-UGX = Șiling ugandez
currency-USD = Dolar american
currency-UYU = Peso uruguayan
currency-UZS = Sum Uzbekistan
currency-VES = Bolívar soberano
currency-VND = Dong vietnamez
currency-VUV = Vatu din Vanuatu
currency-WST = Tala samoană
currency-XAF = Franc CFA BEAC
currency-XCD = Dolar est-caraib
currency-XCG = Caribbean Guilder
currency-XOF = Franc CFA BCEAO
currency-XPF = Franc CFP
currency-YER = Rial yemenit
currency-ZAR = Rand sud-african
currency-ZMW = Kwacha zambian
currency-ZWG = Zimbabwe Gold
badges-title = Insignele mele
badges-row-count = { $earned } din { $total }
badges-collection = Colecția mea
badges-family-discovery = Descoperire
badges-family-security = Securitate
badges-family-together = Împreună
badges-family-personal = Cheltuielile mele
badges-show = Afișează insignele
badges-show-hint = Colecția și mesajele „Insignă obținută”
badges-private = Nimeni altcineva nu vede aceste insigne. Sunt calculate pe dispozitivul tău și nu deblochează nimic.
badges-earned-toast = Insignă obținută: { $name }.
badges-earned-on = Obținută pe { $date }
badges-locked = Încă neobținută
badge-premier-ticket = Primul bon
badge-premier-ticket-how = Scanează un bon pentru a completa o cheltuială.
badge-touriste = Turist
badge-touriste-how = Adaugă o cheltuială într-o altă monedă decât cea a proiectului, de exemplu în Cheltuielile mele.
badge-recurrent = Recurent
badge-recurrent-how = Creează o cheltuială recurentă.
badge-demenagement = Mutare
badge-demenagement-how = Importă un proiect din Tricount.
badge-archiviste = Arhivă
badge-archiviste-how = Exportă un proiect ca CSV sau JSON.
badge-hors-ligne = Offline
badge-hors-ligne-how = Modifică un proiect fără conexiune: modificarea e trimisă imediat ce ești din nou online.
badge-sur-mesure = Pe măsură
badge-sur-mesure-how = Creează o categorie personalizată.
badge-cle-de-secours = Cheie de rezervă
badge-cle-de-secours-how = Salvează-ți cheia de recuperare: îți readuce proiectele dacă îți uiți parola.
badge-code-verifie = Cod verificat
badge-code-verifie-how = Confirmă codul de securitate al unui prieten după o schimbare de cheie.
badge-cle-changee = Cheie schimbată
badge-cle-changee-how = Schimbă prima cheie a unui proiect.
badge-a-plusieurs = În companie
badge-a-plusieurs-how = Cineva se alătură unuia dintre proiectele tale cu propriul cont.
badge-premier-ami = Prima prietenie
badge-premier-ami-how = Adaugă pe cineva la prieteni.
badge-coordonnees-partagees = Date partajate
badge-coordonnees-partagees-how = Partajează o metodă de plată cu prietenii tăi.
badge-premier-budget = Primul buget
badge-premier-budget-how = Setează un buget în Cheltuielile mele.
badge-budget-tenu = Buget respectat
badge-budget-tenu-how = Rămâi sub toate bugetele tale o lună întreagă în Cheltuielile mele.
badges-shown = Insignă afișată
badges-shown-none = Niciuna
badges-shown-hint = Vizibilă pentru ceilalți membri ai proiectelor tale comune. Niciuna implicit.
badge-premiere-heure = De la început
badge-premiere-heure-how = Cont creat înainte de 1 ianuarie 2027.
badge-anniversaire = Aniversare
badge-anniversaire-how = Ani pe Counted: { $years }
badge-shown-note = Nu spune nimic despre cât de demn de încredere e cineva și nu dă niciun drept în proiect.
members-title = Membri
members-hint = Atinge o insignă pentru detalii.
members-add = Adaugă
members-share-link = Distribuie linkul
members-add-confirm = Adaugă { $count }
members-added = { $count ->
    [one] Membru adăugat
    [few] { $count } membri adăugați
   *[other] { $count } de membri adăugați
}
members-add-friend = Prieten

# First project (docs/plans/onboarding-ux.md)
onboarding-question = De unde începi?
onboarding-share = Împarte cu prietenii
onboarding-track = Urmărește-ți cheltuielile
personal-signedout-title = Cheltuielile tale, doar pentru tine
personal-signedout-line = Într-un cont gratuit și criptat.
personal-signedout-login = Am deja un cont
me-sign-in-title = Conectează-te din nou
me-sign-in-line = Pentru a-ți deschide cheltuielile pe acest dispozitiv.
me-restart = Ia-o de la capăt
add-project-currency-fixed = Stabilită la creare.
add-project-next = Înainte
add-project-people-title = Participanți
add-project-me-placeholder = Prenumele tău
participants-with = Cu
participants-guest-name = Prenume
participants-from-friends = Din prietenii mei
project-invite-title = Invită participanții

santa-title-tag = Generator Secret Santa gratuit, fără email · Counted
santa-meta-description = Organizează-ți Secret Santa în 2 minute: tragere la sorți gratuită, fără cont și fără email, perechi de evitat și un link pentru fiecare.
santa-h1 = Organizator Secret Santa
santa-subtitle = Tragere la sorți gratuită, în 2 minute.
santa-chip-no-email = Fără email
santa-chip-no-account = Fără cont
santa-chip-nothing-stored = Nimic stocat
santa-app-link = Aplicația
santa-step-event = 1 · Evenimentul
santa-step-people = 2 · Participanții
santa-step-draw = 3 · Tragerea la sorți
santa-event-name = Nume
santa-event-name-placeholder = Crăciun în familie
santa-event-date = Data
santa-event-budget = Buget
santa-event-budget-placeholder = 150 lei
santa-rules = Reguli pentru toți
santa-optional = (opțional)
santa-rule-main = Făcut de mână
santa-rule-occasion = Second-hand e în regulă
santa-rule-devine = Ghicim cine ce a dăruit
santa-rule-emballage = Ambalaj reutilizabil
santa-rule-mot = Adaugă un bilețel
santa-rule-other = Altceva? (ex. temă: retro)
santa-next = Următorul
santa-back = Înapoi
santa-local-note = Nimic nu părăsește browserul tău: tragerea la sorți are loc pe dispozitivul tău.
santa-organiser-in = Particip și eu
santa-organiser-name = Prenumele tău
santa-me = (eu)
santa-add-person = Adaugă un prenume
santa-add = Adaugă
santa-remove = Elimină { $name }
santa-pairs = Perechi de evitat
santa-pairs-hint = Aceste două persoane nu se vor nimeri una pe alta.
santa-pair = { $a } și { $b }
santa-pair-add = Adaugă
santa-pair-remove = Elimină perechea
santa-min-people = Minimum { $count } persoane.
santa-problem-event = Dă un nume evenimentului.
santa-problem-name = Lipsește un prenume.
santa-problem-few = Ai nevoie de cel puțin 4 persoane.
santa-problem-many = Cel mult 50 de persoane.
santa-problem-same = Două persoane au același nume.
santa-problem-no-draw = Nicio tragere posibilă: elimină o pereche de evitat.
santa-kind = Ce fel de tragere la sorți?
santa-kind-secret = Secretă
santa-kind-revealed = Totul la vedere
santa-per-person = Fiecare face un cadou pentru
santa-one-person = 1 persoană
santa-two-people = 2 persoane
santa-summary = Participanți: { $count }
santa-draw = Trage la sorți
santa-drawn = Tragere făcută
santa-drawn-text = Tragerea la sorți e gata, acum poți trimite fiecăruia linkul lui.
santa-see-mine = Vezi-l pe al meu
santa-share = Partajează
santa-copy = Copiază linkul pentru { $name }
santa-sent = Trimis
santa-copied = Link copiat.
santa-links-note = Linkurile rămân în acest browser. Revino pe această pagină ca să le retrimiți.
santa-redraw = Trage din nou
santa-redraw-warning = Linkurile deja trimise vor arăta vechea tragere. Atinge din nou pentru a confirma.
santa-new = Tragere nouă
santa-share-message = { $name }, iată linkul tău pentru Secret Santa „{ $event }”. Dacă nu se deschide, deschide-l în browser.
santa-you-give = { $name }, faci un cadou pentru
santa-and = { $a } și { $b }
santa-keep-secret = Păstrează secretul! Linkul ăsta e al tău, nu-l trimite mai departe.
santa-all-pairs = Cine cui dăruiește
santa-cta-title = Împărțiți nota de la cină?
santa-cta-text = Counted ține socoteala.
santa-cta = Descoperă
santa-organise-mine = Organizează-ți propria tragere
santa-bad-link = Linkul e incomplet. Cere-l din nou organizatorului.
santa-how = Cum funcționează
santa-how-1-title = Adaugă numele
santa-how-1 = Și perechile de evitat, dacă e nevoie. Minimum 4 persoane.
santa-how-2-title = Trage la sorți
santa-how-2 = Secret sau totul la vedere. Fiecare răsfață 1 sau 2 persoane.
santa-how-3-title = Trimite linkurile
santa-how-3 = Pe WhatsApp, SMS sau cum vrei. Fiecare îl vede doar pe al lui.
santa-faq = Întrebări
santa-faq-email-q = Am nevoie de o adresă de email?
santa-faq-email-a = Nu. Trimiți tu linkurile, prin aplicația de mesagerie preferată.
santa-faq-organiser-q = Poate participa și organizatorul?
santa-faq-organiser-a = Da. Ecranul îi arată doar propriul rezultat.
santa-faq-seen-q = Ce vedeți voi din tragerea noastră?
santa-faq-seen-a = Nimic. Tragerea are loc în browserul tău și fiecare rezultat călătorește în link, pe care serverul nostru nu îl primește niciodată.
santa-faq-lost-q = Și dacă pierd linkurile?
santa-faq-lost-a = Rămân 30 de zile în browserul care a făcut tragerea. Altfel, trage din nou.
santa-pair-start = O pereche de evitat
santa-you = (tu)
santa-intro = Tragerea la sorți pentru schimbul tău de cadouri, în 2 minute. Fiecare primește propriul link și află cui îi face un cadou.
santa-tick-free = Gratuit, fără cont, fără adresă de email
santa-tick-pairs = Perechi de evitat: un cuplu nu se nimerește niciodată unul pe altul
santa-tick-private = Tragerea la sorți are loc în browserul tău: noi nu vedem nimic
santa-banner-title = Împărțiți cina de Crăciun?
santa-banner-text = Counted împarte cheltuielile între prieteni. Criptat, gratuit.
santa-banner-cta = Descoperă Counted
santa-nav-features = Funcționalități
santa-nav-guides = Ghiduri
santa-nav-help = Ajutor
santa-open-app = Deschide aplicația
santa-copied-mark = Copiat
santa-copy-short = Copiază
widget-pick = Alege un proiect
widget-pick-action = Alege
widget-gone = Proiect indisponibil
widget-new-month = Lună nouă
widget-open = Deschide
widget-sheet-title = Widget
widget-hide-amounts = Ascunde sumele
widget-amounts-hidden = Sume ascunse
widget-you = Tu
widget-pays-next = plătește
widget-more =
    { $count ->
        [one] +{ $count } membru
        [few] +{ $count } membri
       *[other] +{ $count } de membri
    }
widget-owes-you = { $name } îți datorează
widget-you-owe = Datorezi: { $name }
widget-list-empty = Niciun proiect
widget-label-balance = Soldul unui proiect
widget-label-list = Proiectele mele
app-fault-title = Counted nu mai răspunde
app-fault-reload = Reîncarcă
boot-old-title = Acest browser este prea vechi pentru Counted
boot-old-continue = Continuă oricum
engine-old-title = Actualizează Android System WebView ca să folosești Counted
error-certificate = Conexiunea securizată nu este posibilă. Verifică data și ora telefonului sau încearcă altă rețea.
undo = Anulează acțiunea
category-group-with = Grupează cu…
category-group-title = Grupează „{ $name }”
category-group-confirm = Grupează
category-group-joined = „{ $name }” numărată cu „{ $parent }”
category-group-count =
    { $count ->
        [one] { $count } categorie
        [few] { $count } categorii
       *[other] { $count } de categorii
    }
category-group-head = principală
category-group-about = Despre grupare
category-group-about-body = Categoriile sunt grupate doar în statistici. Proiectele își păstrează numele.
category-group-separate = Separă
category-group-separate-name = Separă „{ $name }”
category-group-separate-all = Separă tot
category-group-separated = „{ $name }” separată
category-group-separated-all =
    { $count ->
        [one] { $count } categorie separată
        [few] { $count } categorii separate
       *[other] { $count } de categorii separate
    }
category-group-counted = numărată cu „{ $name }”
category-group-counted-title = În Toate proiectele, numărată cu
category-group-only-you = Vizibil doar pentru tine
charts-own-projects =
    { $count ->
        [one] { $count } proiect
        [few] { $count } proiecte
       *[other] { $count } de proiecte
    }
bulk-select = Selectează
bulk-selected =
    { $count ->
        [one] { $count } selectată
        [few] { $count } selectate
       *[other] { $count } selectate
    }
bulk-all = Toate
bulk-none = Niciuna
bulk-category-title = Categorie · { $count }
bulk-category-done =
    { $count ->
        [one] { $count } cheltuială · { $category }
        [few] { $count } cheltuieli · { $category }
       *[other] { $count } de cheltuieli · { $category }
    }
