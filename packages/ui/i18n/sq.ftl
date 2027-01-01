# Shqip. I plotë, me përjashtim të teksteve ligjore (legal-, terms-, privacy-), që ekzistojnë vetëm
# në anglisht dhe frëngjisht dhe për çdo mesazh veç e veç kthehen te en.ftl.

### Common

loading = Duke u ngarkuar…
cancel = Anulo
discard-title = T'i hedhësh poshtë ndryshimet?
discard-message = Ato që fute do të humbasin.
discard = Hidhi poshtë
confirm = Konfirmo
retry = Provo sërish
delete = Fshi
back = Prapa
language = Gjuha
theme = Tema
theme-light = E çelët
theme-dark = E errët
theme-system = Sistemi
theme-hint-device = Ruhet vetëm në këtë pajisje.
theme-hint-system = Ndjek pamjen e kësaj pajisjeje.

### Navigation

nav-main = Navigimi kryesor
nav-projects = Projektet
nav-charts = Statistikat
nav-settings = Cilësimet
nav-personal = Personal
nav-friends-requests = { $count ->
    [one] { $count } kërkesë
   *[other] { $count } kërkesa
}
nav-friends-codes = { $count ->
    [one] { $count } kod për t'u kontrolluar
   *[other] { $count } kode për t'u kontrolluar
}
settings-waiting = për t'u përfunduar
dock-notice-title = Shiriti i poshtëm po ndryshon
dock-notice-personal = Skeda Personal
dock-notice-friends = Skeda Miqtë
dock-notice-charts = Në krye të faqes Projektet dhe të çdo projekti
dock-notice-settings = Lart djathtas te faqja Projektet

### Connectivity

offline-banner = Jashtë linje
offline-pending =
    { $count ->
        [one] { $count } në pritje
       *[other] { $count } në pritje
    }

sync-conflict-edit = Konflikt: ndryshimi i „{ $name }” dështoi (elementi u fshi). U anashkalua.
sync-conflict-other = Konflikt: veprimi mbi „{ $name }” dështoi (elementi u fshi). U anashkalua.
sync-error = Gabim sinkronizimi: { $reason }
sync-held = Ndryshimi te „{ $name }” nuk u dërgua dot. Mbetet në këtë pajisje.
sync-held-unnamed = Një ndryshim nuk u dërgua dot. Mbetet në këtë pajisje.
sync-storage-full = Hapësira e kësaj pajisjeje është plot: sinkronizimi u ndal. Ndryshimet e tua mbeten këtu dhe do të dërgohen më vonë.
queue-not-saved = Ky ndryshim nuk u ruajt dot në këtë pajisje. Asgjë nuk ndryshoi.
unsent-title = Ndryshime të padërguara
unsent-row-hint = Këto ndryshime nuk mund të dërgohen tani nga kjo pajisje. Mbeten këtu derisa të mund të dërgohen ose derisa t'i hedhësh poshtë.
unsent-body = Prek një ndryshim për ta hedhur poshtë.
unsent-body-choice = Prek një ndryshim për ta parë ose për ta hedhur poshtë.
unsent-unnamed = Ndryshim pa emër
unsent-discard-title = Ta hedhësh poshtë këtë ndryshim?
unsent-discard-message = Do të fshihet nga kjo pajisje dhe nuk do të dërgohet kurrë.
unsent-discard-failed = Ky ndryshim nuk u hodh dot poshtë: hapësira e kësaj pajisjeje është plot.
choice-toast = Ndryshimi yt te „{ $name }” nuk u dërgua dot: pret zgjedhjen tënde.
choice-toast-unnamed = Një ndryshim nuk u dërgua dot: pret zgjedhjen tënde.
choice-badge = Pret zgjedhjen
choice-unsent-waiting = Pret zgjedhjen tënde
choice-unsent-discard-only = Mund vetëm të hidhet poshtë
choice-kind-edit = Ndryshim i një shpenzimi
choice-kind-delete = Fshirje e një shpenzimi
choice-kind-add = Shpenzim i ri
choice-kind-project = Ndryshim i projektit
choice-conflict-title = Çfarë do të mbash?
choice-conflict-body = E njëjta gjë u ndryshua në projekt para se të dërgohej ndryshimi yt. Për çdo pjesë, zgjidh çfarë mban. Deri atëherë, ndryshimi yt mbetet në këtë pajisje.
choice-part-money = Shuma dhe ndarja
choice-part-project = Emri dhe përshkrimi
choice-part-newer = Kjo pjesë nuk mund të shfaqet këtu. Përditëso aplikacionin për të zgjedhur.
choice-theirs = Tani në projekt
choice-theirs-by = Ndryshuar nga { $name }
choice-mine = Ndryshimi yt
choice-keep-mine = Mbaj timin
choice-keep-theirs = Mbaj atë të projektit
choice-keep-theirs-hint = Ndryshimi yt në këtë pjesë do të hidhet poshtë.
choice-pick-each = Për çdo pjesë, zgjidh çfarë mban.
choice-apply = Zbato zgjedhjet e mia
choice-discard-mine = Hidhe poshtë ndryshimin tim
choice-changed-again = Ky shpenzim u ndryshua sërish në projekt pas zgjedhjes sate. Zgjidh sërish.
choice-gone-title = Ky shpenzim u fshi
choice-gone-body = U fshi para se të dërgohej ndryshimi yt dhe mbetet i fshirë. Nëse të duhet ende, kopjo atë që fute ose shto një shpenzim të ri.
choice-gone-new-title = Ky shpenzim nuk u shtua dot
choice-gone-new-body = Projekti u fshi ose nuk je më pjesë e tij. Nëse shpenzimi të duhet ende, kopjo atë që fute.
choice-gone-project-title = Ky projekt u fshi
choice-gone-project-body = U fshi para se të dërgohej ndryshimi yt dhe mbetet i fshirë. Ja projekti siç e pa kjo pajisje, me ndryshimin tënd.
choice-entered = Ajo që fute
choice-copy-all = Kopjo të gjitha
choice-copy-value = Kopjo këtë vlerë
choice-discard = Hidhe poshtë këtë ndryshim
choice-remove-title = Ky shpenzim u ndryshua
choice-remove-body = U ndryshua në projekt para se të dërgohej fshirja jote. Ja shpenzimi siç është tani.
choice-remove-keep = Mbaje shpenzimin
choice-remove-anyway = Fshije gjithsesi
choice-remove-confirm-title = Të fshihet ky shpenzim?
choice-remove-confirm-body = Kjo fshirje pret konfirmimin tënd. Ja shpenzimi siç është tani.
choice-move-body = U ndryshua në projekt para se të dërgohej zhvendosja jote. Asgjë nuk u zhvendos. Ja shpenzimi siç është tani. Nëse e zhvendos gjithsesi, ai ndryshim do të humbasë.
choice-move-cancel = Anulo zhvendosjen
choice-move-anyway = Zhvendose gjithsesi
choice-moved-body = U kopjua te „{ $project }”, pastaj u ndryshua këtu para se të hiqej nga ky projekt. Tani për tani është në të dy projektet. Ja ai i këtij projekti siç është tani. Nëse e zhvendos gjithsesi, ai ndryshim do të humbasë.
choice-part-status = Gjendja
choice-on-device = Në këtë pajisje
choice-on-device-body = Ky ndryshim pret konfirmimin tënd. Për çdo pjesë, zgjidh çfarë mban. Deri atëherë, ndryshimi yt mbetet në këtë pajisje.
choice-unreadable-expense = Ky shpenzim nuk mund të verifikohet tani. Provo sërish kur të jesh në linjë.
choice-unreadable-project = Ky projekt nuk mund të verifikohet tani. Provo sërish kur të jesh në linjë.
choice-nothing-left = Nuk kishte mbetur asgjë për t'u hedhur poshtë: ky ndryshim ishte dërguar ose hedhur poshtë tashmë.

### Errors

error-network = Serveri nuk arrihet. Kontrollo lidhjen e internetit.
error-rate-limited = Serveri është i zënë. Provo përsëri pas pak.
error-generic = Diçka shkoi keq. Provo sërish.

error-invalid-email = Kjo adresë emaili nuk është e vlefshme.
error-invalid-password = Ky fjalëkalim nuk është i vlefshëm.
error-password-too-short = Fjalëkalimi duhet të ketë të paktën 12 karaktere.
error-client-outdated = Ky version i aplikacionit është i vjetruar. Përditësoje për t'u identifikuar.
error-invalid-link = Kjo lidhje nuk është e vlefshme.
error-batch-too-large = Shumë elemente njëherësh.
error-payers-required = Zgjidh të paktën një pagues.
error-debtors-required = Zgjidh të paktën një person që ka borxh.
error-duplicate-participant = Një pjesëmarrës shfaqet dy herë në të njëjtën anë.
error-participant-not-in-project = Ky pjesëmarrës nuk është pjesë e këtij projekti.
error-too-many-participants = Shumë pjesëmarrës për një shpenzim.
error-invalid-credentials = Email ose fjalëkalim i pasaktë.
error-unauthenticated = Identifikohu për ta bërë këtë.
error-email-not-verified = Adresa jote e emailit nuk është verifikuar ende.
error-project-not-found = Ky projekt nuk ekziston më.
error-expense-not-found = Ky shpenzim nuk ekziston më.
error-storage-full = Hapësira e ruajtjes është plot: çelësi i këtij projekti nuk u ruajt dot në këtë pajisje. Ruaj lidhjen e ndarjes.
error-user-not-found = Ky pjesëmarrës nuk ekziston më.
error-tricount-not-found = Tricount nuk u gjet, ose API-ja e tij ktheu një gabim.
error-too-many-members = Ky projekt ka arritur kufirin e anëtarëve.
error-identity-taken = Një llogari tjetër e ka marrë tashmë këtë pjesëmarrës.
error-claim-proof-invalid = Kjo pajisje nuk e ka çelësin e projektit, kështu që nuk mund të marrë një pjesëmarrës. Hape sërish lidhjen e ndarjes.
error-user-has-payments = Ky pjesëmarrës ka shpenzime në projekt dhe nuk mund të hiqet.
error-resend-cooldown = Prit 60 sekonda para se të kërkosh një email tjetër.
error-self-friend-request = Nuk mund ta shtosh veten si mik.
error-not-a-friend = Mund të ftosh vetëm njerëz nga lista jote e miqve.
error-friend-has-no-key = Ky mik nuk e ka hapur ende versionin e fundit të aplikacionit. Kërkoji të identifikohet një herë, pastaj provo sërish.
error-friend-request-not-found = Kjo kërkesë miqësie nuk ekziston më.
error-invitation-not-found = Kjo ftesë nuk ekziston më.
error-too-many-friend-requests = Shumë kërkesa miqësie për momentin. Provo nesër.
error-too-many-invitations = Shumë ftesa në pritje.
error-invalid-kdf-salt = Cilësimet e enkriptimit nuk janë të vlefshme. Përditëso aplikacionin dhe provo sërish.
error-mixed-project-batch = Këta pjesëmarrës nuk janë të gjithë në të njëjtin projekt.
error-invalid-payload = Ky version i aplikacionit dërgoi të dhëna që serveri nuk i pranon. Përditësoje dhe provo sërish.
error-invalid-public-key = Çelësi yt i enkriptimit nuk është i vlefshëm. Përditëso aplikacionin dhe provo sërish.
error-display-name-stale = Emri yt u ndryshua në një pajisje tjetër. Provo sërish.
error-payment-methods-stale = Të dhënat e tua të pagesës u ndryshuan në një pajisje tjetër. Ringarko dhe provo sërish.

### Auth

field-email = Email
field-email-placeholder = ti@shembull.al
field-password = Fjalëkalimi
field-name = Emri
field-name-placeholder = Ana Hoxha

login-title = Identifikohu
login-submit = Identifikohu
login-submitting = Duke u identifikuar…
login-password-placeholder = Fjalëkalimi yt
login-no-account = Nuk ke ende llogari?
login-unverified = Adresa jote e emailit nuk është verifikuar ende. Kontrollo kutinë postare ose dërgo lidhjen sërish.
login-maybe-unverified = Sapo u regjistrove? Fillimisht verifiko adresën me lidhjen që të dërguam, ose dërgoje përsëri.
login-resend = Dërgo sërish lidhjen e verifikimit
login-resending = Duke u dërguar…
login-resend-sent = Emaili u dërgua - kontrollo kutinë postare.

register-submit = Krijo një llogari
register-submitting = Duke u krijuar…
register-have-account = Ke tashmë një llogari?
register-password-placeholder = Të paktën 12 karaktere
register-password-warning = Shënoje fjalëkalimin: ne nuk e shohim kurrë dhe nuk mund të ta kthejmë.
register-check-email-title = Kontrollo emailin
register-email-sent = Emaili u dërgua
register-email-sent-hint = Kliko lidhjen në kutinë postare për të aktivizuar llogarinë.
register-not-received-prefix = Nuk e more? Kontrollo dosjen e spamit, ose
register-sign-in-link = identifikohu
register-not-received-suffix = për ta dërguar lidhjen sërish.
register-terms-prefix = Duke krijuar një llogari pranon
register-terms-link = kushtet tona të përdorimit
register-terms-and = dhe
register-privacy-link = politikën tonë të privatësisë
register-invited-title = Një kërkesë për ndarje të pret
register-invited-body = Krijo llogarinë me adresën që mori ftesën: kërkesa do të shfaqet aty.
register-email-from-link = Plotësuar nga lidhja: kontrollo që është adresa jote.
register-perks-title = Me një llogari
register-perk-friends = Miqtë të shtojnë me adresën tënde
register-perk-payment = Ndaj të dhënat e pagesës me një prekje
register-continue-without = Vazhdo pa llogari
register-continue-without-hint = Kërkesa pret 30 ditë: krijo një llogari me këtë adresë kur të duash.

settings-title = Cilësimet
settings-preferences = Preferencat
settings-preferences-local = Ruhen në këtë pajisje.
settings-preferences-synced = Sinkronizohen me llogarinë tënde, të enkriptuara.
settings-anonymous-title = Nuk je identifikuar
settings-upsell-title = Projektet e tua, në çdo pajisje
settings-upsell-free = Falas

account-logout = Dil
account-logging-out = Duke dalë…
account-delete-title = Fshi llogarinë time
account-delete-confirm-title = Fshi llogarinë
account-delete-confirm-message = Llogaria jote, sesionet dhe lista e projekteve do të fshihen përgjithmonë. Pa fjalëkalimin tënd, të dhënat e enkriptuara të një projekti të ndarë bëhen të palexueshme për ty - kjo nuk mund të zhbëhet.
erase-device-title = Të fshihet kjo pajisje?
erase-device-body = Projektet, çelësat e tyre dhe memoria e përkohshme në këtë pajisje do të fshihen, pastaj sesioni do të mbyllet. Projektet e tua mbeten në llogarinë tënde: hyr përsëri për t'i rikthyer.
erase-device-checking = Po kontrolloj nëse projektet e tua janë në llogarinë tënde…
erase-device-pending = Ndryshime që presin të dërgohen: { $count }. Lidhu përsëri me internetin dhe provo sërish.
erase-device-pending-unsent = Ndryshime që nuk mund të dërgohen: { $count }. Hidhi poshtë te «Ndryshime të padërguara» dhe provo sërish.
erase-device-unreachable = Nuk u arrit të kontrollohej nëse projektet e tua janë në llogarinë tënde. Kontrollo lidhjen dhe provo sërish.
erase-device-at-risk = Këto projekte nuk janë në llogarinë tënde dhe do të humbasin. Për t'i mbajtur, anulo dhe kopjo fillimisht lidhjen e tyre:
erase-device-unconfirmed = Një projekt i krijuar në këtë pajisje nuk është konfirmuar nga serveri. Nëse ekziston, vetëm kjo pajisje ka çelësin e tij dhe me fshirjen humbet përgjithmonë.
erase-device-unconfirmed-other-account = U krijua me një llogari tjetër: që ta mbash, hyr më parë me atë llogari.
erase-device-unfinished = Sigurimi nuk ka përfunduar: pas fshirjes, kjo pajisje nuk do të mund ta përfundojë më.
erase-device-confirm = Fshi dhe dil
erase-device-confirm-anyway = Fshi gjithsesi
erase-device-erasing = Po fshihet…

settings-payment-methods = Të dhënat e pagesës
payment-method-kind = Mënyra
payment-method-kind-other = Tjetër
payment-method-label = Emri
payment-method-label-placeholder = Llogaria kryesore
payment-method-value = Të dhënat
payment-method-value-placeholder = IBAN, numër telefoni, emër përdoruesi…
payment-method-add = Shto
payment-method-deleted = Mënyra e pagesës u fshi.
payment-method-value-required = Plotëso të dhënat e çdo mënyre pagese, ose hiqe.
payment-method-label-required = Jepi një emër mënyrës tënde të personalizuar.
payment-method-too-long = Është shumë e gjatë - shkurtoje.
payment-method-invalid-characters = Hiq ndërprerjet e rreshtave ose karakteret e padukshme.
payment-method-limit = Mund të ruash deri në { $max } mënyra pagese.
payment-methods-saved = Të dhënat e pagesës u ruajtën.
payment-methods-offline = Duhet të jesh në linjë për të ruajtur të dhënat e pagesës.
payment-methods-stale = Të dhënat e tua të pagesës u ndryshuan në një pajisje tjetër. U ringarkuan - provo sërish.
payment-methods-key-missing = Identifikohu sërish për të menaxhuar të dhënat e pagesës.
payment-method-copy = Kopjo { $name }
payment-method-copied = U kopjua.
payment-method-copy-failed = Nuk u kopjua dot - zgjidh tekstin dhe kopjoje me dorë.

verify-email-checking = Duke verifikuar adresën e emailit…
verify-email-welcome = Emaili u verifikua - mirë se erdhe në Counted!
verify-email-request-waiting = Emaili u verifikua. Një kërkesë për ndarje të pret.
verify-email-back-to-login = Kthehu te identifikimi
verify-email-intro = Fut fjalëkalimin tënd për të konfirmuar që kjo adresë është e jotja.
verify-email-submit = Verifiko adresën time
verify-email-link-damaged = Kjo lidhje duket e paplotë. Hape përsëri nga emaili ose kopjoje të plotë në shfletuesin tënd.
verify-email-link-dead = Kjo lidhje nuk funksionon më. Mund të ketë skaduar (lidhjet vlejnë 24 orë) ose të jetë zëvendësuar nga një regjistrim më i ri. Hap emailin më të fundit ose merr një lidhje të re më poshtë.
verify-email-new-link = Merr një lidhje të re

### Project status

project-archive = Arkivo
project-sheet-invite = Fto
project-sheet-recurring = Të përsëritura
project-sheet-edit = Ndrysho projektin
project-sheet-close = Mbyll projektin
project-sheet-archive = Arkivo projektin
project-sheet-reopen = Rihap projektin
project-sheet-unarchive = Nxirr projektin nga arkivi
project-sheet-leave = Largohu nga projekti

### Dates

date-long = { $day } { $month } { $year }

month-1 = janar
month-2 = shkurt
month-3 = mars
month-4 = prill
month-5 = maj
month-6 = qershor
month-7 = korrik
month-8 = gusht
month-9 = shtator
month-10 = tetor
month-11 = nëntor
month-12 = dhjetor

month-short-1 = jan
month-short-2 = shk
month-short-3 = mar
month-short-4 = pri
month-short-5 = maj
month-short-6 = qer
month-short-7 = kor
month-short-8 = gus
month-short-9 = sht
month-short-10 = tet
month-short-11 = nën
month-short-12 = dhj

### Actions

add = Shto
create = Krijo
creating = Duke u krijuar…
edit = Ndrysho
duplicate = Dupliko
leave = Largohu
close = Mbyll
paste = Ngjit
join = Bashkohu
import = Importo
importing = Duke importuar…
field-description = Përshkrimi
field-date = Data
date-today = Sot
date-yesterday = Dje
field-optional = Opsionale

### Projects

projects-filter-active = Aktive
projects-filter-all = Të gjitha
projects-count-label = Projektet
projects-empty = Asnjë projekt
projects-offline-banner = Të dhëna jashtë linje - lidhu sërish për të rifreskuar.
demo-banner = Projekt demonstrues - vetëm për lexim.
demo-start-own = Krijo projektin tënd
demo-badge = Demo
demo-bar = Ndryshimet e tua zhduken kur mbyll këtë skedë.
demo-leave = Fillo vërtet
demo-preparing = Po përgatitet demoja jote…
demo-failed = Demoja nuk mund të përgatitej.
demo-sign-in-blocked = Hyrja është e çaktivizuar në demo. Dil prej saj për t’u identifikuar ose për të krijuar një llogari; projektet e tua mbeten të paprekura.
projects-no-local-data = Asnjë e dhënë lokale
projects-no-local-data-hint = Identifikohu për të ngarkuar projektet për herë të parë.
projects-add = Shto një projekt
projects-create = Krijo një projekt
projects-personal-expense = Shpenzim personal
personal-expense-banner = U shtua te Shpenzimet e mia
personal-create-signup = Krijo një llogari
personal-default-name = Shpenzimet e mia
personal-start-line = Të enkriptuara në pajisjet e tua.
personal-start-action = Krijo Shpenzimet e mia
my-spending-prev-month = Muaji i mëparshëm
my-spending-next-month = Muaji tjetër
my-spending-spent = Shpenzove
my-spending-groups = Grupet
my-spending-income = Të ardhurat
my-spending-balance = Bilanci i muajit
my-spending-unconverted = Pjesët në një monedhë tjetër mbeten jashtë derisa të njihet një kurs.
my-spending-empty = Asgjë këtë muaj
my-spending-empty-hint = Shto një shpenzim me +. Pjesët e tua në grupe do të shfaqen këtu automatikisht.
my-spending-share-of = nga { $amount }
my-spending-uncounted = nuk llogaritet
payer-you = ti
expense-received-by = marrë nga
counted-switch = Llogarite te Shpenzimet e mia
counted-switch-on = Aktiv: pjesa jote i shtohet Shpenzimet e mia
counted-switch-off = Joaktiv: pjesa jote nuk shfaqet te Shpenzimet e mia
counted-groups = Grupet e llogaritura
counted-groups-intro = Pjesa jote në këto grupe i shtohet Shpenzimet e mia dhe buxheteve.
counted-groups-converted = { $from }, konvertuar në { $to }
counted-groups-encrypted = Kjo zgjedhje është e enkriptuar me llogarinë tënde dhe të ndjek në pajisjet e tua.
counted-groups-empty = Ende asnjë grup në këtë pajisje.
counted-save-failed = Kjo zgjedhje nuk mund të ruhej. Provo përsëri.
budget-left = Mbeten { $amount }
budget-over = Tejkaluar me { $amount }
budget-empty = Asnjë buxhet
budget-define = Vendos një buxhet
budget-sheet-title = Buxheti
budget-average = Mesatarja 3 muajt e fundit: { $amount }
budget-month = Buxheti mujor
budget-per-day = rreth { $amount } në ditë
budget-month-start = Muaji fillon më
off-budget = Jashtë buxhetit
off-budget-undo = Ktheje në buxhet
budget-rollover = Kalo mbetjen në muajin tjetër
carry-spent = { $amount } të llogaritura
month-day = { $day } { $month }
budget-upcoming = Në vijim
budget-by-category = Sipas kategorisë
budget-ceilings =
    { $count ->
        [0] Asnjë tavan
        [one] { $count } tavan
       *[other] { $count } tavane
    }
my-spending-groups-read = Grupe të përfshira: { $read } nga { $total }
budget-for = Buxheti { $category }
budget-alert = Më njofto në 80 %
budget-alert-hint = Llogaritet në këtë pajisje
budget-invalid = Shumë e pavlefshme për { $category }.
budget-offline = Buxhetet ruhen vetëm në linjë. Rilidhu dhe provo përsëri.
budget-alert-near = { $category }: { $percent } % e buxhetit të muajit
budget-alert-over = { $category }: buxheti i muajit u tejkalua
budget-total-near = { $percent } % e buxhetit të muajit
budget-total-over = Buxheti i muajit u tejkalua
my-spending-search-summary =
    { $count ->
        [one] { $count } rezultat
       *[other] { $count } rezultate
    } · { $total } · personale dhe grupe, të gjithë muajt
projects-join = Bashkohu në një projekt
projects-import-tricount = Importo nga Tricount
project-actions = Veprimet e projektit

status-ongoing = Në vazhdim
status-closed = I mbyllur
status-archived = I arkivuar

nav-help = Ndihmë
nav-privacy = Politika e privatësisë
nav-terms = Kushtet e përdorimit
nav-legal = Njoftim ligjor

leave-project-title = Të largohesh nga projekti?
leave-project-message = Do të humbasësh aksesin nga kjo pajisje. Nëse nuk mbetet asnjë anëtar, projekti dhe të gjitha shpenzimet e tij fshihen përgjithmonë.
leave-project-unsent = Ndryshime që presin të dërgohen: { $count }. Largimi nga projekti i fshin nga kjo pajisje.

add-project-title = Projekt i ri
add-project-name-label = Emri i projektit
add-project-name-placeholder = Udhëtimi im, Shokët e shtëpisë 2024…
add-project-participants = Pjesëmarrësit
add-project-offline = Nuk mund të krijosh një projekt jashtë linje. Lidhu sërish dhe provo përsëri.
add-project-name-required = Projekti ka nevojë për një emër.
add-project-recovered = Një projekt që krijove më parë, „{ $name }”, sapo u rikuperua. Kontrolloje para se të krijosh një tjetër.
project-still-confirming = Një projekt që sapo krijove po konfirmohet ende. Provo sërish pas dy minutash.

join-link-label = Lidhja e ndarjes
join-link-hint = Lidhja mbart çelësin e dekriptimit - kopjoje të gjithën.
join-invalid-link = Kjo lidhje nuk është e vlefshme. Ngjit të gjithë lidhjen e ndarjes, përfshirë pjesën pas #.
join-wrong-project = Kjo lidhje është për një projekt tjetër.

import-tricount-link-label = Lidhja ose çelësi Tricount
import-tricount-key-required = Fut një lidhje ose çelës Tricount.
import-tricount-unimportable = Asgjë nuk u importua: ky Tricount ka anëtarë me llogari Tricount ose shuma që nuk përputhen (hyrje të prekura: { $count }).
projects-import = Importo një projekt
import-from-tricount = Nga Tricount
import-from-file = Nga një skedar .json
import-paste = Ngjit nga kujtesa e fragmenteve
import-privacy = Lexohet në këtë pajisje. Çdo shpenzim enkriptohet para se të dërgohet: serveri nuk mund ta lexojë.
import-no-file = Nuk ke ende skedar?
import-copy-prompt = Kopjo udhëzimet për një asistent IA
import-guide = Udhëzues i formatit (në anglisht)
import-assistant-hint = Ngjit udhëzimet në bisedë, pastaj shpenzimet e tua. Asistenti i lexon të gjitha: nëse preferon, zëvendëso emrat me inicialet.
import-prompt-copied = Udhëzimet u kopjuan
import-check-title = Kontrollo importimin
import-new-project = { $currency } · projekt i ri
import-export-copy = { $currency } · kopje e një eksporti të Counted
import-participants = { $count ->
    [one] 1 pjesëmarrës
   *[other] { $count } pjesëmarrës
}
import-balances = Bilancet pas importimit · { $count ->
    [one] 1 pjesëmarrës
   *[other] { $count } pjesëmarrës
}
import-see-all = Shiko { $count } të tjerët
import-count-expense = { $count ->
    [one] 1 shpenzim
   *[other] { $count } shpenzime
}
import-count-transfer = { $count ->
    [one] 1 transfertë
   *[other] { $count } transferta
}
import-count-gain = { $count ->
    [one] 1 fitim
   *[other] { $count } fitime
}
import-no-entries = Asnjë shpenzim
import-period = Nga { $from } deri më { $to }
import-converted = Konvertuar nga { $currencies }
import-inferred-categories = { $count ->
    [one] 1 shpenzim do të marrë një kategori sipas emrit të tij.
   *[other] { $count } shpenzime do të marrin një kategori sipas emrit të tyre.
}
import-cents-adjusted = { $count ->
    [one] 1 ndarje u rregullua me një cent.
   *[other] { $count } ndarje u rregulluan me një cent.
}
import-legacy-negatives = { $count ->
    [one] 1 hyrje ruan një shumë negative, siç e shkruante një version i vjetër i Counted.
   *[other] { $count } hyrje ruajnë një shumë negative, siç i shkruante një version i vjetër i Counted.
}
import-export-lost = Nuk barten: shpenzimet e përsëritura (ato të krijuara tashmë ruhen), kategoritë e personalizuara ose të riemërtuara, emoji dhe buxhetet, kush mori cilin pjesëmarrës, kush shtoi çdo shpenzim. Serveri nuk mund ta lexojë kopjen, vetëm të hamendësojë se ajo përsërit një projekt ekzistues.
import-removed-unknown = Ky eksport vjen nga një version i vjetër: pjesëmarrësit e hequr kthehen si pjesëmarrës.
import-compare = Krahasoje me llogaritë e tua. Counted kontrollon që çdo shpenzim të dalë saktë, por nuk mund ta dijë nëse një shumë është lexuar gabim.
import-clear-clipboard = Pastro kujtesën e fragmenteve pas importimit
import-clear-clipboard-hint = Fshihet vetëm elementi i kopjuar, jo historiku i tastierës.
import-clipboard-not-cleared = Kujtesa e fragmenteve nuk u pastrua dot.
import-confirm = Importo projektin
import-confirm-empty = Krijo projektin
import-sending-title = Duke importuar
import-sent-count = Hyrje të dërguara: { $sent } / { $total }
import-sending-hint = Shpenzimet enkriptohen në këtë pajisje para se të dërgohen. Mbaje Counted të hapur deri në fund.
import-failed-title = Importimi dështoi
import-failed-count = { $count ->
    [one] 1 problem.
   *[other] { $count } probleme.
} Nuk u krijua asgjë. Rregulloje, pastaj provo përsëri.
import-entry = Hyrja { $number }
import-entry-named = Hyrja { $number } „{ $name }”
import-field-line = { $field }: { $message }
import-more-problems = dhe { $count } të tjera
import-copy-problems = Kopjo problemet
import-copy-problems-hint = Nëse skedarin e shkroi një asistent IA, ngjiti në të njëjtën bisedë: do të dijë si ta rregullojë. Përndryshe, dërgoja atij që ta dha skedarin.
import-problems-copied = Problemet u kopjuan
import-pick-again = Zgjidh një skedar tjetër
import-paste-again = Ngjit përsëri
import-pick-file = Zgjidh një skedar
import-field-project = Projekti
import-field-participants = Pjesëmarrësit
import-field-name = Emri
import-field-date = Data
import-field-amount = Shuma
import-field-paid-by = Paguar nga
import-field-split = Për kë
import-field-type = Lloji
import-field-currency = Monedha
import-field-rate = Kursi i këmbimit
import-field-category = Kategoria
import-field-description = Shënim
import-problem-unknown-field = fushë e panjohur „{ $key }”
import-problem-unknown-field-unnamed = një emër fushe nuk është pjesë e formatit
import-problem-missing-field = mungon fusha „{ $key }”
import-problem-null-field = „{ $key }” është null
import-problem-duplicate-key = „{ $key }” është shkruar dy herë në të njëjtin objekt
import-problem-wrong-shape = kjo vlerë ka llojin e gabuar
import-problem-shape-paid-by = duhet të jetë një emër ose një objekt me emra dhe shuma
import-problem-shape-split = duhet të jetë një listë emrash, {"{"}"amounts": ...{"}"} ose {"{"}"parts": ...{"}"}
import-problem-not-a-participant = „{ $name }” nuk është pjesëmarrës
import-problem-appears-twice = „{ $name }” shfaqet dy herë
import-problem-twins = „{ $first }” dhe „{ $second }” mund të ngatërrohen me njëri-tjetrin
import-problem-hidden = përmban një karakter të padukshëm ({ $char })
import-problem-too-many-marks = shumë shenja diakritike mbi një shkronjë
import-problem-empty = është bosh
import-problem-too-long = më i gjatë se { $max } karaktere
import-problem-not-positive = duhet të jetë numër pozitiv
import-problem-amount-out-of-range = shuma është jashtë kufijve
import-problem-too-many-decimals = më shumë se dy shifra dhjetore
import-problem-bad-date = „{ $value }” duhet shkruar VVVV-MM-DD
import-problem-date-out-of-range = { $value } është jashtë kufijve
import-problem-sum-mismatch = totali ({ $total }) nuk përputhet me shumën ({ $expected })
import-problem-bad-parts = pjesët duhet të jenë numra pozitivë
import-problem-transfer-needs-split = një transfertë ka nevojë për një „split”
import-problem-sends-and-receives = „{ $name }” edhe dërgon, edhe merr këtë transfertë
import-problem-currency-needs-rate = „currency” ka nevojë për një „rate”
import-problem-same-currency = „{ $code }” është monedha e projektit
import-problem-unknown-currency = monedhë e panjohur „{ $code }”
import-problem-bad-rate = kursi i këmbimit duhet të jetë numër pozitiv
import-problem-converted-out-of-range = shuma e konvertuar është jashtë kufijve
import-problem-conversion-mismatch = shuma nuk përputhet me shumën fillestare shumëzuar me kursin e këmbimit
import-problem-unknown-category = kategori e panjohur „{ $id }”
import-problem-unknown-type = lloj i panjohur „{ $value }”
import-problem-too-many-entries = shumë hyrje: { $count }, të shumtën 5000
import-problem-too-many-people = { $count } persona, të shumtën 100
import-problem-no-people = asnjë pjesëmarrës
import-problem-file-total = hyrjet kalojnë gjithsej 10 000 000 000 000
import-problem-row-unreadable = nuk u lexua dot në eksport: eksporto sërish projektin nga një pajisje ku hapet
import-refused-too-large = Skedari ose teksti i kopjuar është më i madh se 5 MB. Ndaje në dy projekte.
import-refused-not-text = Ky nuk është tekst. Ruaje sërish si skedar .json.
import-refused-no-code = Kujtesa e fragmenteve nuk përmban asnjë kod importimi. Kopjo të gjithë përgjigjen e asistentit, pastaj prek „Ngjit përsëri”.
import-refused-prompt = Kujtesa e fragmenteve përmban udhëzimet, jo përgjigjen e asistentit. Ngjit udhëzimet në bisedën me asistentin tënd, shto shpenzimet e tua, pastaj kopjo të gjithë përgjigjen e tij dhe prek „Ngjit përsëri”.
import-refused-problem-list = Kujtesa e fragmenteve përmban listën e problemeve. Ngjite në bisedën e asistentit, pastaj kopjo përgjigjen e tij të korrigjuar.
import-refused-tricount = Kujtesa e fragmenteve përmban një lidhje Tricount. Përdor më mirë „Nga Tricount”.
import-refused-cut-off = Përgjigjja duket e prerë. Kërkoji asistentit një skedar .json në vend të tekstit.
import-refused-malformed = Teksti është i formuar gabim në rreshtin { $line }, kolonën { $column }. Shpesh mungon një presje ose një thonjëz. Kërkoji sërish skedarin asistentit.
import-refused-too-complex = Teksti ka shumë nivele të futura ose është shumë i gjatë në rreshtin { $line }, kolonën { $column }.
import-refused-not-counted = Ky nuk është skedar importimi i Counted.
import-refused-newer-version = Ky skedar vjen nga një version më i ri: përditëso Counted.
import-refused-unreadable = Skedari nuk u lexua dot. Ruaje sërish si skedar .json.
import-clipboard-empty = Kujtesa e fragmenteve nuk përmban tekst. Kopjo sërish përgjigjen. Një fjalëkalim i kopjuar nga një menaxher fjalëkalimesh nuk lexohet kurrë.
import-clipboard-denied = Counted nuk mundi të lexonte kujtesën e fragmenteve. Lejo ngjitjen kur të kërkohet, ose zgjidh një skedar.
import-clipboard-denied-ios = Counted nuk mundi të lexonte kujtesën e fragmenteve. Lejoje te Settings > Counted > Paste from Other Apps, ose zgjidh një skedar.
import-clipboard-blocked-web = Counted nuk mundi të lexonte kujtesën e fragmenteve. Lejo kujtesën e fragmenteve te cilësimet e këtij sajti, ose zgjidh një skedar.
import-unfinished = Importimi nuk ka përfunduar. Bilancet do të jenë të paplota deri në fund.
import-resume = Vazhdo
import-resume-wrong-file = Ky nuk është skedari me të cilin nisi ky import. Zgjidh sërish të njëjtin skedar ose kopjo të njëjtin tekst.
import-resume-tricount-changed = Ky Tricount ka ndryshuar që nga nisja e importit. Largohu nga projekti dhe importoje sërish.
import-elsewhere = Importim në vazhdim në një pajisje tjetër. Bilancet do të jenë të paplota deri në fund. Hape sërish projektin më vonë.
import-finish-anyway = Përfundo gjithsesi
import-finish-anyway-warning = Mund të mungojnë disa hyrje. Projekti do të shfaqë bilancet e asaj që u importua.

### Expenses

save = Ruaj
saving = Duke u ruajtur…
adding = Duke u shtuar…
link-copied = Lidhja u kopjua
missing-encryption-key = Mungon çelësi i enkriptimit.
missing-encryption-key-title = Mungon çelësi i enkriptimit
missing-encryption-key-hint = Lidhja që përdore nuk mbart çelësin e nevojshëm për të dekriptuar këtë projekt. Përdor lidhjen e plotë të ndarë nga ai që e krijoi.
project-locked-hint = Kjo pajisje nuk e ka çelësin e këtij projekti. Hap lidhjen e ndarjes për ta zhbllokuar.
expenses-unreadable = Disa regjistrime nuk mund të lexohen në këtë pajisje dhe nuk përfshihen në totale. Përditëso aplikacionin për t’i parë.
project-unlock = Zhblloko
project-no-local-data-hint = Identifikohu për të ngarkuar të dhënat e këtij projekti për herë të parë.
project-gone-title = Ky projekt nuk ekziston më
project-gone-hint = U fshi kur anëtari i fundit u largua. Lidhja e ndarjes nuk punon më, edhe nëse e rihap.

expense-add = Shto një shpenzim
transfer-add = Shto një transfertë
expense-edit-title = Ndrysho shpenzimin
expense-category = Kategoria
expense-category-auto = Auto · { $emoji }
emoji-picker-label = Emoji
emoji-none = Pa emoji
expense-currency = Monedha e shumës
amount-op-add = Plus
amount-op-subtract = Minus
amount-op-multiply = Shumëzo
amount-op-divide = Pjesëto
amount-op-equals = Baraz
amount-op-done = U krye
expense-rate = Kursi i këmbimit (opsional)
expense-rate-hint = Lëre bosh për të përdorur kursin e Komisionit Evropian (InforEuro) për { $month }: 1 { $from } = { $rate } { $to }.
expense-rate-invalid = Fut një kurs këmbimi më të madh se 0.
expense-rate-unavailable = Nuk ka kurs automatik - fute me dorë.
expense-delete-title = Fshi shpenzimin
expense-delete-message = „{ $name }” do të fshihet përgjithmonë. Kjo nuk mund të zhbëhet.
expense-inconsistent-amounts = Shumat nuk përputhen
expenses-empty = Asnjë shpenzim
expenses-show-more = Shfaq më shumë ({ $count } të tjera)

expense-type-expense = Shpenzim
expense-type-transfer = Transfertë
expense-type-gain = Fitim
expense-type-group = Lloji
expense-paid-by = paguar nga
expense-sent-by = dërguar nga

expense-name-required = Emri është i detyrueshëm.
expense-amount-not-positive = Shuma duhet të jetë më e madhe se 0.
expense-amount-unclear = Shumë e paqartë. Kontrollo atë me të kuqe.
expense-no-payer = Zgjidh të paktën një pagues.
expense-no-debtor = Zgjidh të paktën një person që ka borxh.
expense-invalid-date = Kjo datë nuk është e vlefshme.
expense-payers-mismatch = Paguesit bëjnë gjithsej { $sum }, që nuk përputhet me shumën e shpenzimit ({ $total }).
expense-debtors-mismatch = Borxhlinjtë bëjnë gjithsej { $sum }, që nuk përputhet me shumën e shpenzimit ({ $total }).

participants-none = Askush
participants-everyone = Të gjithë ({ $count })
participants-some = { $count } nga { $total }
participants-select-all = Zgjidh të gjithë
participants-by-shares = Sipas pjesëve
split-amounts = Shumat
participants-remaining = Mbeten { $amount }
participants-over-by = { $amount } më shumë
participants-who-paid = Kush pagoi?
participants-who-received = Kush mori?
participants-who-transfers = Kush transferon?
participants-who-receives = Kush merr?
participants-for-whom = Për kë?

stats-total-expenses = Shpenzimet gjithsej
stats-my-expenses = Shpenzimet e mia

tab-expenses = Shpenzimet
tab-balance = Bilanci
tab-reimbursements = Shlyerja
balance-gets-back = Merr mbrapsht
balance-owes = Ka borxh
balance-settled = Të shlyer
reimbursements-empty-title = Gjithçka e shlyer!
reimbursements-empty-hint = Sugjerimet për shlyerje shfaqen këtu kur llogaritë nuk balancohen
reimbursement-owes = { $debtor } i ka borxh { $creditor }
reimbursement-record = Shlyej
settlement-recorded = Shlyerja u regjistrua.
reimbursement-pay-with = Paguaj
reimbursement-pay-shared-by-title = Ndarë nga { $name }
reimbursement-pay-check-recipient = Kontrollo emrin e marrësit që shfaq aplikacioni yt para se të dërgosh.
reimbursement-pay-title = Paguaj { $name }
reimbursements-mine-title = Ti ke borxh
reimbursements-others-title = Rimbursime të tjera
copy = Kopjo

user-selection-title = Cili pjesëmarrës je?
user-selection-hint = Zgjidh emrin tënd nga lista.
user-selection-required = Të lutem zgjidh një pjesëmarrës.
identity-claimed = Lidhur me një llogari
identity-claimed-by = Llogaria e { $name }
identity-taken-repick = Një llogari tjetër ka marrë pjesëmarrësin që po përdorje. Të lutem zgjidh një tjetër.
participant-gone-repick = Pjesëmarrësi që po përdorje u hoq nga ky projekt. Të lutem zgjidh një tjetër.

edit-project-title = Ndrysho projektin
edit-project-new-badge = i ri
edit-project-deferred-new-members = shtimi i anëtarëve të rinj
edit-project-deferred-removals = heqja e anëtarëve
edit-project-offline-deferred = Jashtë linje: { $items } do të zbatohet kur të lidhesh sërish.

export-failed = Eksportimi dështoi: { $reason }

history-expense-added = Shpenzim i shtuar: { $name }
history-expense-edited = Shpenzim i ndryshuar: { $name }
history-expense-deleted = Shpenzim i fshirë: { $name }
move-expense = Zhvendos në një projekt
move-expense-title = Zhvendos te…
move-current = Aktual
move-converted = { $currency }, i konvertuar me kursin e muajit
move-note-personal = Në hapin tjetër do të zgjedhësh kush pagoi dhe për kë. Shpenzimi do të largohet nga Shpenzimet e mia.
move-note-group = Shpenzimi do të largohet nga { $project } për të gjithë anëtarët dhe bilanci i grupit do të rillogaritet. Në hapin tjetër do të zgjedhësh kush pagoi dhe për kë.
move-banner = Nga { $from } te { $to }
move-submit = Zhvendos
move-done = Shpenzimi u zhvendos te { $project }
history-expense-moved = Shpenzimi u zhvendos te një projekt tjetër: { $name }
personal-badge = Personal
move-members =
    { $count ->
        [one] { $count } anëtar
       *[other] { $count } anëtarë
    }
history-project-edited = Projekt i ndryshuar: { $name }
history-name-changed = Emri: „{ $from }” → „{ $to }”
history-description-added = Përshkrim i shtuar: „{ $value }”
history-description-removed = Përshkrim i hequr: „{ $value }”
history-description-changed = Përshkrimi: „{ $from }” → „{ $to }”

### Sweep

field-amount = Shuma
expense-name-placeholder = Restorant, ushqime…
name-suggestions = Sugjerime
expense-actions = Veprimet e shpenzimit
expense-your-share = Pjesa jote
expense-your-share-value = Pjesa jote: { $amount } { $currency }
expense-share-percent = { $percent }%
expense-added-by = Shtuar nga { $name } më { $date }
expense-inconsistent-detail = Shumat nuk përputhen: { $paid } paguar, { $owed } borxh, për një shpenzim prej { $total }. Ndrysho shpenzimin për ta rregulluar.
missing-access-key = Mungon çelësi i aksesit. Hape këtë projekt përmes lidhjes së ndarjes.
filter-all = Të gjitha
filter-my-payments = Pagesat e mia
filter-my-debts = Borxhet e mia
expense-filter-group = Filtri
expenses-search = Kërko shpenzime
expenses-no-match = Asnjë shpenzim nuk përputhet.
expenses-search-open = Kërko
expenses-search-clear = Pastro kërkimin
expenses-search-summary =
    { $count ->
        [one] { $count } rezultat
       *[other] { $count } rezultate
    } · { $total } · të gjithë muajt
participants-shares-for = Pjesët për { $name }
participants-amount-for = Shuma për { $name }
participants-unfix = Zhblloko shumën për { $name }
reimbursement-add = Shto një shlyerje
project-forget = Hiq nga lista ime
project-history-title = Historiku
history-kind-add = U shtua
history-kind-delete = U fshi
history-kind-edit = U ndryshua
export = Eksporto
export-json = Eksporto JSON
export-csv = Eksporto CSV
share-link = Ndaj
copy-link = Kopjo lidhjen
in-app-browser = Vazhdo në shfletuesin tënd: ky aplikacion mund ta humbasë projektin.
copy-link-failed = Lidhja nuk u kopjua dot
open-in-app = Hap në aplikacion
not-found-title = Faqja nuk u gjet
not-found-back = Kthehu te projektet

### Charts

charts-period = Periudha
period-all = Të gjitha
period-month = Muaj
period-3months = 3 muaj
period-year = Vit
period-custom = E personalizuar
charts-tab-categories = Kategoritë
charts-tab-trends = Tendencat
charts-total-spent = Gjithsej shpenzuar
charts-avg-per-person = Mes. për person
charts-expense-count =
    { $count ->
        [one] { $count } shpenzim
       *[other] { $count } shpenzime
    }
charts-nothing-to-show = Asgjë për të shfaqur
charts-my-share-skipped =
    { $count ->
        [one] 1 projekt nuk llogaritet - asnjë pjesëmarrës i zgjedhur, ose të dhënat e tij nuk u ngarkuan.
       *[other] { $count } projekte nuk llogariten - asnjë pjesëmarrës i zgjedhur, ose të dhënat e tyre nuk u ngarkuan.
    }

### Categories

category-food = Ushqim
category-transport = Transport
category-accommodation = Akomodim
category-leisure = Argëtim
category-shopping = Blerje
category-services = Shërbime
category-parties-gifts = Festa dhe dhurata
category-other = Tjetër
categories-manage = Menaxho kategoritë
categories-title = Kategoritë
categories-yours = Kategoritë e tua
categories-builtin = Të paracaktuara
categories-add = Shto një kategori
categories-in-parent = në kategorinë { $parent }
categories-renamed-from = riemërtuar · fillimisht { $name }
categories-hidden-hint = e fshehur · shpenzimet e saj shkojnë te { $other }
categories-always-shown = shfaqet gjithmonë
categories-hidden = E fshehur
categories-new = Kategori e re
categories-edit = Ndrysho kategorinë
categories-parent = Llogaritet në
categories-parent-hint = Në statistikat e të gjitha projekteve të tua, { $name } llogaritet në kategorinë { $parent }.
categories-create = Krijo
categories-hide = Fshih këtë kategori
categories-hide-hint = Shpenzimet e saj shfaqen te { $other } për të gjithë anëtarët.
categories-delete-title = Të fshihet “{ $name }”?
categories-delete-body = Shpenzimet përkatëse ({ $count }) kthehen te { $parent }. Asnjë shpenzim nuk fshihet.
categories-delete-body-unknown = Shpenzimet e saj kthehen te { $parent }. Asnjë shpenzim nuk fshihet.
categories-delete-warning = Kategoria zhduket për të gjithë anëtarët e projektit.
categories-summary-created = Të krijuara: { $count }
categories-summary-renamed = Të riemërtuara: { $count }
categories-summary-hidden = Të fshehura: { $count }
categories-summary-default = Asnjë kategori e jotja
categories-offline = Kategoritë menaxhohen vetëm në linjë. Rilidhu dhe provo përsëri.
categories-error-too-many = Një projekt ka të shumtën 20 kategori të vetat.
categories-error-full = Ky projekt ka arritur kufirin e kategorive.
categories-error-name = Jepi një emër kategorisë.
categories-error-missing = Kjo kategori ndryshoi ndërkohë. Mbylle dhe provo përsëri.
history-category-created = Kategori e krijuar: { $name }
history-category-edited = Kategori e ndryshuar: { $name }
history-category-deleted = Kategori e fshirë: { $name }
default-shares-title = Ndarja e parazgjedhur
default-shares-caption = Pjesët e parazgjedhura kur shton një shpenzim
default-shares-less = Një pjesë më pak për { $name }
default-shares-more = Një pjesë më shumë për { $name }
default-shares-count =
    { $count ->
        [one] { $count } pjesë
       *[other] { $count } pjesë
    }
charts-project = Projekti
charts-all-projects = Të gjitha projektet
charts-date-from = Nga
charts-date-to = Deri
charts-total = Gjithsej
charts-tab-people = Njerëzit
charts-tab-projects = Projektet
charts-scope = Shpenzimet e kujt
charts-scope-group = Grupi
charts-scope-me = Unë
charts-currency = Monedha
charts-my-share = Pjesa ime
charts-share-of-total = { $pct }% e { $total }
charts-i-paid = Pagova
charts-paid-more = { $amount } më shumë se pjesa ime
charts-paid-less = { $amount } më pak se pjesa ime
charts-paid-even = Saktësisht pjesa ime
charts-part-title = Pjesa jote në çdo kategori
charts-part-desc = Gri është ç’shpenzoi grupi, ngjyrë është ç’konsumove ti.
charts-breakdown-title = Ndarja sipas kategorisë
charts-breakdown-desc = Prek një fetë ose rresht për të parë shpenzimet.
charts-of-total = { $amount } nga { $total }
charts-show-all = Shfaqi të gjitha ({ $count })
charts-show-less = Shfaq më pak
charts-spend-title = Shpenzimet në kohë
charts-group-by = Grupo sipas
bucket-day = Dita
bucket-week = Java
bucket-month = Muaji
charts-avg = mes.
charts-cat-title-day = { $category }, ditë pas dite
charts-cat-title-week = { $category }, javë pas jave
charts-cat-title-month = { $category }, muaj pas muaji
charts-cat-desc = Zgjidh një kategori për ta ndjekur në kohë.
charts-running-title = Totali kumulativ
charts-running-desc = Që nga { $date }.
charts-avg-per-day = { $amount } / ditë mesatarisht
charts-avg-per-week = { $amount } / javë mesatarisht
charts-avg-per-month = { $amount } / muaj mesatarisht
charts-people-title = Kush e mbajti grupin
charts-people-desc = Sa pagoi secili, pranë asaj që konsumoi.
charts-paid = Paguar
charts-fair-share = Pjesë e drejtë
charts-you = (ti)
charts-net-more = pagoi më shumë
charts-net-less = pagoi më pak
charts-balance-title = Bilanci yt në kohë
charts-balance-desc = Mbi vijë grupi të detyrohet ty. Poshtë saj ti i detyrohesh grupit.
charts-owed = Të detyrohen
charts-owe = Detyrohesh
charts-projects-title = Pjesa jote sipas projektit
charts-projects-desc = Totalet mbahen sipas monedhës.
history-empty = Asnjë ngjarje
history-by = Nga { $name }
not-found-hint = Kjo faqe nuk ekziston, ose është zhvendosur.
payers-title-paid-by = Paguar nga
payers-title-sender = Dërguesi
payers-title-received-by = Marrësi
gain-rule-notice = Tani e tutje, kush merr një fitim u detyrohet të tjerëve pjesën e tyre. Bilancet në këtë grup kanë ndryshuar dhe një grup i shlyer mund të tregojë sërish borxhe: shlyeji me një transfertë.
gain-rule-notice-dismiss = E kuptova
debtors-title-debtors = Kanë borxh
debtors-title-recipients = Marrësit
debtors-title-beneficiaries = Përfituesit
debtors-title-for = Për
debtors-title-recipient = Marrësi
expense-split-between = ndarë mes { $count }
expense-people =
    { $count ->
        [one] { $count } person
       *[other] { $count } persona
    }

### Welcome

welcome-title = Llogaritë e tua nuk janë punë e askujt tjetër.
welcome-subtitle = Ndaj shpenzimet me miqtë.
welcome-note = Falas. Pa llogari. Pa reklama.
welcome-link-title = Një lidhje, dhe të gjithë marrin pjesë.
welcome-link-body = Askush nuk ka nevojë të krijojë llogari.
welcome-link-account = Llogari? Kurrë e detyrueshme. Shërben për të gjetur projektet e tua në një pajisje tjetër, për të ftuar miqtë nga aplikacioni dhe për të ndarë të dhënat e tua të pagesës.
welcome-demo-project = Fundjavë në Lion
welcome-private-title = Askush nuk mund t'i lexojë llogaritë e tua. As ne.
welcome-private-body = Emra, shuma, projekte: gjithçka enkriptohet në pajisjen tënde. Vetëm ti e ke çelësin.
welcome-private-names = Emra
welcome-private-amounts = Shuma
welcome-private-projects = Projekte
welcome-scan-title = Bëji një foto faturës.
welcome-scan-body = Shuma, data dhe kategoria plotësohen vetë. Gjithçka ndodh në telefonin tënd. Fotoja nuk ruhet.
welcome-eu-title = 100% evropiane
welcome-no-ads = Pa reklama
welcome-no-trackers = Pa gjurmues
welcome-step = Hapi { $current } nga { $total }
welcome-next = Tjetër
welcome-skip = Kapërce
welcome-start = Fillo
welcome-how-it-works = Si funksionon saktësisht?

### Help

help-intro = Një pyetje e zakonshme? Prek për të zgjeruar përgjigjen.
help-create-project-q = Si të krijoj një projekt?
help-create-project-a = Nga ekrani kryesor, prek butonin + poshtë. Jepi projektit një emër, zgjidh monedhën dhe je gati.
help-add-participants-q = Si të shtoj pjesëmarrës?
help-add-participants-a = Hap projektin, pastaj shto pjesëmarrës nga lista e anëtarëve. Çdo pjesëmarrës mund të paguajë ose të ketë borxh për një shpenzim.
help-share-project-q = Si të ndaj një projekt?
help-share-project-a = Ndaj URL-në e projektit (atë në shiritin e adresës). Kushdo me lidhjen mund ta shohë dhe ta ndryshojë projektin.
help-add-expense-q = Si të shtoj një shpenzim?
help-add-expense-a = Brenda një projekti, prek +, fut shumën, thuaj kush pagoi dhe mes kujt të ndahet. Mund të zgjedhësh edhe një datë tjetër nga sot.
help-types-q = Cili është ndryshimi mes shpenzimit, transfertës dhe fitimit?
help-types-expense = - një blerje e bërë nga një person dhe e ndarë mes disave.
help-types-transfer = - një rimbursim nga një person te tjetri, pa ndarje.
help-types-gain = - para të marra (një rimbursim, një dhuratë) që u përkasin disa personave: kush i mori u detyrohet të tjerëve pjesën e tyre.
help-gain-filter-q = Ku e gjej një fitim te filtrat?
help-gain-filter-a = Një fitim që e more ti është te “Borxhet e mia”: u detyrohesh të tjerëve pjesën e tyre. Një fitim ku ke pjesë është te “Pagesat e mia”.
help-past-date-q = A mund t'i vë një shpenzimi një datë të kaluar?
help-past-date-a = Po, fusha e datës është e lirë. Koha e krijimit të regjistrimit ruhet veçmas.
help-who-owes-q = Si e llogarit Counted kush ka borxh dhe sa?
help-who-owes-a = Counted llogarit bilancin neto të çdo pjesëmarrësi (sa ka paguar minus sa ka borxh), pastaj propozon serinë më të shkurtër të transfertave që shlyen të gjithë.
help-minimal-transfers-q = Pse numri i transfertave të sugjeruara është minimal?
help-minimal-transfers-a = Algoritmi fillimisht çifton bilancet që anulojnë njëri-tjetrin saktësisht, pastaj kalon nëpër të tjerat nga kreditori më i madh te borxhliu më i madh. Rezultati: më pak transferta për të shlyer gjithçka.
help-import-tricount-q = Si të importoj një projekt nga Tricount?
help-import-tricount-a = Nga ekrani kryesor, prek butonin „+” poshtë, pastaj
help-import-tricount-b = Ngjit lidhjen e ndarjes së Tricount-it që dëshiron të importosh.
help-import-json-q = Si të importoj shpenzime nga një aplikacion tjetër ose nga një fletëllogaritëse?
help-import-json-a = Counted lexon një skedar JSON në formatin e tij të importimit, dhe një asistent IA mund ta shkruajë nga pothuajse çdo gjë. Prek „+”, pastaj „Importo një projekt” dhe „Kopjo udhëzimet për një asistent IA”, ose zgjidh një skedar që e ke tashmë.
help-encryption-q = A janë të dhënat e mia të enkriptuara?
help-encryption-a = Po. Counted kombinon dy garanci:
help-encryption-e2ee-term = Enkriptim nga skaji në skaj
help-encryption-e2ee-def = - gjithçka mes teje dhe serverit udhëton e enkriptuar.
help-encryption-zero-term = Zero akses
help-encryption-zero-def = - ti i enkripton të dhënat para se t'i dërgosh, dhe serveri ruan vetëm tekst të shifruar. Nuk kemi asnjë mënyrë për ta lexuar.
help-encryption-see = Për detajet, shih
help-forgot-password-q = Çfarë ndodh nëse harroj fjalëkalimin?
help-forgot-password-warning = Askush nuk mund ta rikuperojë për ty.
help-forgot-password-a = Fjalëkalimi yt mbron çelësat e tu të enkriptimit dhe nuk na dërgohet kurrë: askush - as ne - nuk mund t'i dekriptojë projektet e tua në vendin tënd. Ruaje mirë, idealisht në një menaxher fjalëkalimesh.
help-forgot-password-recovery = Me çelësin e rikuperimit nga Cilësimet zgjedh një fjalëkalim të ri dhe i rikthen të gjitha. Pa çelës rikuperimi, një fjalëkalim i harruar fshin preferencat e tua, të dhënat e pagesës dhe kodet e miqve.
help-archive-delete-q = Si të arkivoj ose fshij një projekt?
help-archive-delete-a = Nga ekrani i projektit, hap menynë dhe zgjidh
help-archive-delete-b = për ta fshehur duke e mbajtur. Një projekt fshihet përgjithmonë kur anëtari i fundit largohet.
help-delete-account-q = Si të fshij llogarinë time?
help-delete-account-a = Hap Cilësimet dhe përdor „Fshi llogarinë time”. Është e menjëhershme dhe nuk mund të zhbëhet.
help-contact = Një pyetje tjetër? Na shkruaj te

# Receipt scanning (mobile only)
expense-scan = Skano një faturë
scan-in-progress = Duke lexuar faturën…
scan-error-capture = Fotoja nuk u bë dot. Provo sërish, ose fute shpenzimin me dorë.
scan-error-unreadable = Asgjë e lexueshme në atë faturë. Fute shpenzimin me dorë.
scan-check-amount = Kontrollo totalin - nuk ishte i printuar qartë.
scan-take-photo = Bëj një foto
scan-choose-photo = Zgjidh një foto
expense-converted-from = Paguar { $amount } { $from } · 1 { $from } = { $rate } { $to }
project-currency = Monedha
project-currency-locked = Monedha fiksohet kur krijohet projekti.
currency-search = Kërko një monedhë

update-required-title = Kërkohet përditësim
update-required-body = Ky version i Counted është shumë i vjetër për të komunikuar me serverin. Përditësoje për të vazhduar përdorimin e aplikacionit.
update-required-button = Përditëso

notifications-label = Njoftimet
notifications-title = Njoftimet
notifications-empty = Asgjë e re
notifications-reminder = Ke borxh { $amount } te { $project }

friends-title = Miqtë
friends-signedout-title = Fto miqtë e tu pa lidhje
friends-add-title = Shto një mik
friends-add-from-project = Shto si mik
friends-status-friend = Miq
friends-status-sent = Dërguar
friends-request-sent = Kërkesa u dërgua
friends-no-account-key = Identifikohu sërish për të menaxhuar miqtë në këtë pajisje.
friends-incoming-title = Kërkesat
friends-accept = Prano
friends-decline = Refuzo
friends-list-title = Miqtë e mi
friends-remove = Hiq
friends-remove-confirm-title = Hiq mikun
friends-remove-confirm-message = { $email } nuk do të jetë më mes miqve të tu, as ti mes të tijve. Secili nga ju mund të dërgojë një kërkesë të re më vonë.
friends-no-key = Ende jo gati
friends-key-mismatch = Serveri dërgoi për llogarinë tënde një çelës publik që nuk përputhet me çelësin tënd privat. Kodi yt i sigurisë është fshehur dhe ftesat janë çaktivizuar në këtë pajisje: dikush mund të jetë duke manipuluar serverin.
keypair-mismatch = Çelësat që serveri dërgoi për llogarinë tënde nuk përputhen me ata të kësaj pajisjeje. Ftesat dhe ndryshimet e çelësit janë të çaktivizuara këtu derisa të përputhen: dikush mund të jetë duke ndërhyrë në server.
friends-outgoing-title = Të dërguara
friends-notify = Njofto me mesazh
friends-notify-message = Po kaloj te Counted për shpenzimet tona të përbashkëta. Regjistrim falas në https://counted.fr me adresën { $email }: kërkesa ime për miqësi pret atje.
friends-notify-copied = Mesazhi u kopjua
friends-notify-copy-failed = Mesazhi nuk mund të kopjohej
guests-hint-later = Më vonë
invite-friends-title = Fto miq
invite-friends-hint = Çelësi i projektit enkriptohet për çdo mik në këtë pajisje. Serveri nuk e sheh kurrë.
invite-friends-empty = Asnjë mik për të ftuar ende.
invite-friends-button = Fto
invite-sent = { $count ->
    [one] Ftesa u dërgua
   *[other] { $count } ftesa u dërguan
}
invitation-badge = Ftesë
invitation-to = Bashkohu në „{ $name }”
invitation-to-unnamed = Bashkohu në një projekt
invitation-unreadable = Kjo ftesë nuk mund të hapet në këtë pajisje
invitation-from = Nga { $email }
invitation-accept = Bashkohu
invitation-decline = Refuzo

# Participants in the create and edit modals, and the "who are you?" picker - see
# docs/plans/friends.md §11.
participants-you-badge = Ti
participants-others = Pjesëmarrës të tjerë
participants-removed = Të hequr
participant-restore = Rikthe
participants-duplicate = „{ $name }” është tashmë në listë.
participants-input-label = Shto një mik ose shkruaj një emër
participants-input-placeholder = Mik ose çfarëdo emri
participants-suggest-friend = Mik · bashkohet si „{ $name }”, merr një ftesë
participants-suggest-not-ready = Mik · ende jo gati
participants-suggest-guest = Shto „{ $text }”
participants-suggest-guest-sub = I ftuar
participants-friends = Miqtë e tu
participants-all-friends = Të gjithë miqtë
participants-invite-badge = Fto
participants-guest-badge = I ftuar
participants-rename = Riemërto: { $name }
participants-remove = Hiq: { $name }
participants-rename-label = Emër i ri
participants-rename-save = Ruaj emrin
participants-rename-hint = Emri që shohin të gjithë në këtë projekt. Ftesa shkon përsëri te { $email }.
participants-invited-badge = I ftuar
participants-invited-sub = { $email } · ende e papranuar
participants-invited-pending = Ftesa ende e papranuar
participants-unlinked = I palidhur me llogari
add-project-create-invite = Krijo dhe fto: { $count }
edit-project-save-invite = Ruaj dhe fto: { $count }
edit-project-you-are = Në këtë projekt ti je { $name }
edit-project-no-identity = Ende nuk ke zgjedhur kush je
edit-project-switch = Ndrysho
edit-project-choose = Zgjidh
invite-failed = Këto ftesa nuk u dërguan dot: { $emails }
invite-waiting = Këta miq duhet ta hapin Counted një herë para se të mund të ftohen: { $emails }
key-offer-title = Të hapet { $name }?
key-offer-body = More një qasje të re në këtë projekt. Pranoje nëse vjen nga dikush që e njeh.
key-offer-use = Hap
invite-again = Fto sërish
friend-picker-title = Shto miq
user-selection-invited-hint = { $email } të ftoi në „{ $project }”.
user-selection-suggested = I sugjeruar
user-selection-suggested-sub = { $email } të shtoi me këtë emër
user-selection-confirm-as = Unë jam { $name }
user-selection-missing = Emri yt nuk është këtu? Kërkoji një pjesëmarrësi të të shtojë te cilësimet e projektit.

## Shpenzime të përsëritura

repeat-label = Përsërit
repeat-none = Nuk përsëritet
repeat-weekly = Çdo javë
repeat-biweekly = Çdo 2 javë
repeat-monthly = Çdo muaj
repeat-quarterly = Çdo 3 muaj
repeat-yearly = Çdo vit
repeat-every-weeks = Çdo { $count } javë
repeat-every-months = Çdo { $count } muaj
repeat-every-years = Çdo { $count } vjet
repeat-custom = E personalizuar…
repeat-every = Çdo
repeat-unit-weeks = javë
repeat-unit-months = muaj
repeat-unit-years = vjet
repeat-on-weekday = ditën: { $weekday }
repeat-on-day = më { $day } të muajit
repeat-on-day-month = më { $day } { $month }
repeat-month-end = Në muajt më të shkurtër bie në ditën e fundit.
repeat-ends = Mbaron
repeat-ends-never = Kurrë
repeat-ends-on = Në një datë
repeat-ends-after = Pas
repeat-fewer = Më pak
repeat-more = Më shumë
repeat-last-on = e fundit më { $date }
repeat-variable = Shuma ndryshon çdo herë
repeat-variable-hint = Secila shtohet me shumën e fundit dhe shënohet “për t’u konfirmuar”.
repeat-done = U krye
repeat-no-end = Pa fund
repeat-until = Deri më { $date }
repeat-occurrences = Numri i herëve: { $count }
repeat-offline = Kërkon lidhje. Vetë shpenzimi mund të shtohet gjithsesi.
repeat-foreign = Përsëritet si { $amount } { $currency }, i konvertuar një herë me kursin e sotëm. Do të paralajmërohesh nëse kursi ndryshon më shumë se 5 %.
repeat-backfill = Fillon në të kaluarën. Shpenzime të shtuara tani: { $count }.
add-and-repeat = Shto dhe përsërit
weekday-1 = e hënë
weekday-2 = e martë
weekday-3 = e mërkurë
weekday-4 = e enjte
weekday-5 = e premte
weekday-6 = e shtunë
weekday-7 = e diel
recurring-title = Shpenzime të përsëritura
recurring-strip = Shpenzime të përsëritura: { $count }
recurring-next = Tjetri: { $name }, { $date }
recurring-to-confirm = Për t’u konfirmuar: { $count }
recurring-per-month = Në muaj, afërsisht
recurring-your-share = Pjesa jote
recurring-active = Aktive
recurring-paused = Në pauzë
recurring-finished = Të përfunduara
recurring-paid-by = paguan { $name }
recurring-next-on = Tjetri më { $date }
recurring-progress = { $done } nga { $total }
recurring-rate-badge = Kursi ndryshoi { $percent } %
recurring-empty = Ende asgjë nuk përsëritet. Zgjidh “Përsërit” kur shton një shpenzim: qira, abonime, fatura.
recurring-next-ones = Të ardhshmet
recurring-added-so-far = Të shtuara deri tani
recurring-set-up-by = Krijuar nga
recurring-pause = Vendos në pauzë
recurring-resume = Vazhdo
recurring-stop = Ndalo përsëritjen
recurring-stop-title = Të ndalohet “{ $name }”?
recurring-stop-message = Nuk do të përsëritet më. Shpenzimet e shtuara tashmë mbeten.
recurring-resume-title = Të vazhdojë “{ $name }”?
recurring-resume-message = Tjetri më { $date }. Datat e humbura gjatë pauzës nuk shtohen.
recurring-edit-title = Ndrysho shpenzimin e përsëritur
recurring-edit-banner = Ndryshimet vlejnë nga { $date }. Shpenzimet e shtuara tashmë mbeten siç janë.
recurring-next-on-label = Tjetri më
recurring-next-too-early = Data tjetër duhet të jetë pas shpenzimit të fundit të shtuar.
recurring-use-stop = Për ta përfunduar, përdor “Ndalo përsëritjen” te shpenzimi i përsëritur.
recurring-drift = Kursi i { $currency } ka ndryshuar { $percent } % që nga krijimi. Secili shtohet ende si { $amount } { $project_currency } (1 { $currency } = { $rate }). Me kursin e sotëm do të ishte { $today_amount } { $project_currency }.
recurring-use-rate = Përdor kursin e sotëm
recurring-keep = Mbaj { $amount } { $currency }
recurring-added = Shpenzime të përsëritura të shtuara: { $count }
recurring-blocks-removal = { $name } nuk mund të hiqet ende: pjesë e { $rules }. Hiqe { $name } prej tyre ose ndaloji, pastaj ruaj përsëri.
history-recurring-added = Shtuar automatikisht: { $name } ({ $date })
history-recurring-created = Shpenzim periodik i krijuar: { $name }
history-recurring-edited = Shpenzim periodik i ndryshuar: { $name }
history-recurring-paused = Shpenzim periodik në pauzë: { $name }
history-recurring-resumed = Shpenzim periodik i rifilluar: { $name }
history-recurring-stopped = Shpenzim periodik i ndalur: { $name }
occurrence-recurring = Shpenzim i përsëritur
occurrence-auto = Shtuar automatikisht nga një shpenzim i përsëritur.
occurrence-auto-next = Shtuar automatikisht nga një shpenzim i përsëritur. Tjetri më { $date }.
occurrence-auto-stopped = Shtuar automatikisht nga një shpenzim i përsëritur që është ndalur që atëherë.
occurrence-manage = Menaxho
estimate-badge = Për t’u konfirmuar
planned-badge = Planifikuar
catch-up-add = Shto: { $day }
evening-reminder-offer = Një kujtesë në { $time }?
evening-reminder-no = Jo, faleminderit
evening-reminder-yes = Po
evening-reminder-title = Kujtesa e mbrëmjes
evening-reminder-time = Ora e kujtesës
evening-reminder-text = Ndonjë shpenzim sot?
category-parts-title = Disa kategori
category-parts-single = Vetëm një
category-parts-add = Kategori
category-parts-too-much = Kategoritë së bashku arrijnë ose kalojnë shumën e plotë.
category-parts-row = { $category } · { $count } kategori
wallets-title = Karta dhe llogari
wallets-unspecified = E papërcaktuar
wallets-groups = Grupet
wallets-error-too-many = Tetë të shumtën: arkivo njërën më parë.
wallet-sheet-title = Kartë ose llogari
wallet-deferred = Debitim i shtyrë
wallet-debit-day = Debitohet më
wallet-debit-on = Do të debitohet më { $day } { $month }
wallet-paid-with = Paguar me
wallet-archive = Arkivo
wallets-offline = Kartat dhe llogaritë menaxhohen vetëm në linjë. Rilidhu dhe provo përsëri.
wallets-error-name = Jepi një emër.
wallets-error-missing = Kjo ndryshoi ndërkohë. Mbylle dhe provo përsëri.
history-wallet-added = U shtua kartë ose llogari: { $name }
history-wallet-edited = U ndryshua kartë ose llogari: { $name }
history-wallet-archived = U arkivua kartë ose llogari: { $name }
expense-pending = Në pritje
estimate-title = Shuma për t’u konfirmuar.
estimate-body = Shtuar me shumën e mëparshme. Fut shumën e vërtetë kur ta mësosh.
estimate-confirm = Konfirmo shumën
apply-to = Zbato për
apply-this-only = Vetëm këtë shpenzim
apply-and-next = Këtë dhe të ardhshmet
apply-and-next-hint = Shpenzimi i përsëritur ndryshon nga { $date }
apply-rule-failed = Shpenzimi u ruajt, por shpenzimi i përsëritur nuk u ndryshua.
occurrence-delete-message = “{ $name }” i { $date } do të fshihet përgjithmonë. Përsëritja vazhdon dhe kjo datë nuk do të kthehet.
occurrence-delete-one = Fshi vetëm këtë
occurrence-delete-stop = Fshi dhe ndalo përsëritjen
error-recurring-clock = Ora e kësaj pajisjeje shkon përpara. Kontrollo datën dhe orën.
error-recurring-not-found = Ky shpenzim i përsëritur nuk ekziston më.
error-recurring-stale = Dikush e ndryshoi ndërkohë këtë shpenzim të përsëritur. U ringarkua: kontrolloje dhe ruaj përsëri.
error-too-many-recurring = Ky projekt ka tashmë 50 shpenzime të përsëritura. Ndalo një që nuk të duhet më për të shtuar një tjetër.
error-user-in-recurring = Ky pjesëmarrës është pjesë e një shpenzimi të përsëritur. Hiqe fillimisht prej tij ose ndalo shpenzimin.

home-owed-to-you = Të detyrohen
home-you-owe = Detyrohesh
home-details-show = Shiko detajet
home-details-hide = Fshih detajet
home-all-settled = Gjithçka është shlyer
home-pay = Paguaj
home-remind = Kujto
home-remind-message = Kujtesë e vogël: ka ende rimbursime për t’u shlyer te { $project }.
home-remind-sent = Kujtesa u dërgua
home-row-owed = të detyrohen
home-row-owe = detyrohesh
home-row-settled = E shlyer
home-row-quits = Ti je në rregull
home-row-pending =
    { $count ->
        [one] { $count } rimbursim në pritje
       *[other] { $count } rimbursime në pritje
    }
home-totals-partial = Pa projektet pa kurs këmbimi
error-account-key-changed = Çelësi i llogarisë sate ndryshoi në një pajisje tjetër. Hyr përsëri për të vazhduar.
settings-security = Siguria
settings-change-password-hint = Projektet dhe të dhënat e tua mbeten siç janë. Pajisjet e tua të tjera dalin nga llogaria.
change-password-title = Ndrysho fjalëkalimin tënd
change-password-current = Fjalëkalimi aktual
change-password-new = Fjalëkalimi i ri
change-password-confirm = Konfirmo fjalëkalimin e ri
change-password-mismatch = Dy fjalëkalimet e reja nuk përputhen.
change-password-submit = Ndrysho fjalëkalimin
change-password-submitting = Po ndryshohet…
change-password-done = Fjalëkalimi u ndryshua. Pajisjet e tua të tjera dolën nga llogaria.
error-rotation-incomplete = Llogaria jote ndryshoi ndërkohë. Provo sërish.
error-key-lifecycle-unavailable = Ende nuk është i disponueshëm: fillimisht të gjithëve u duhet versioni më i ri i aplikacionit.
compromised-title = Ndrysho fjalëkalimin dhe çelësat
compromised-body = Fjalëkalimi dhe çelësat e llogarisë sate zëvendësohen, dhe të gjitha pajisjet e tjera dalin nga llogaria. Miqtë e tu do të shohin që kodi yt i sigurisë ndryshon: krahasojeni sërish.
compromised-switch = Fjalëkalimi im mund të jetë komprometuar
compromised-switch-hint = Zëvendëson edhe çelësat e llogarisë sate.
compromised-recovery-note = Do të marrësh një çelës të ri rikuperimi.
compromised-submit = Zëvendëso fjalëkalimin dhe çelësat
compromised-done = Fjalëkalimi dhe çelësat e llogarisë u zëvendësuan. Kërkoju miqve të krahasojnë kodin tënd të ri të sigurisë.
friends-code-matches = Kodi përputhet
friends-code-trusted = Kodi u konfirmua.
settings-recovery-key = Çelës rikuperimi
settings-recovery-key-pending = Një çelës i ri e zëvendëson më { $when }. Nuk ishe ti? Anuloje me çelësin aktual.
settings-recovery-key-pending-new = Çelësi yt i ri hyn në fuqi më { $when }.
recovery-key-cancel-replacement = Anulo çelësin e ri
recovery-key-title = Çelësi yt i rikuperimit
recovery-key-body = Shkruaje ose ruaje diku ku mund të arrish vetëm ti. Counted nuk mund ta shfaqë sërish ose ta rikuperojë për ty.
recovery-key-copy = Kopjo
recovery-key-copied = U kopjua
recovery-key-save = Ruaje si skedar
recovery-key-print = Printo
recovery-key-next = Vazhdo
recovery-key-confirm-last = Për të kontrolluar që e ke kopjuar saktë çelësin, shkruaj 4 karakteret e fundit të tij.
recovery-key-confirm-mismatch = Karakteret nuk përputhen. Kontrolloji dhe provo sërish.
recovery-key-password-body = Shkruaj fjalëkalimin për ta ruajtur çelësin në llogari.
recovery-key-submit = Ruaj çelësin
recovery-key-done = Çelësi i rikuperimit u ruajt.
recovery-key-replacement-done = Çelësi i ri u ruajt. E zëvendëson aktualin pas 72 orësh; deri atëherë aktuali funksionon ende.
recovery-key-field = Çelës rikuperimi
recovery-key-file-intro = Çelësi i rikuperimit të Counted
recovery-key-cancel-done = Çelësi i ri u anulua.
recovery-check-body = Shkruaj ose ngjit çelësin tënd të rikuperimit një herë.
recovery-check-open-file = Hap skedarin
recovery-check-done = U krye
compromised-new-key = Ruaje tani çelësin e ri të rikuperimit: ai zëvendëson të vjetrin.
pending-reset-title = U kërkua rivendosja
pending-reset-body = Hyn në fuqi më { $when }. Nuk ishe ti? Anuloje me fjalëkalimin tënd.
pending-reset-cancel = Anulo rivendosjen
pending-reset-cancelled = Rivendosja u anulua.
undelivered-notice-title = Email-i i sigurisë nuk u dërgua
undelivered-password-changed = Fjalëkalimi yt u ndryshua
undelivered-recovery-key-set = U krijua çelësi i rikuperimit
undelivered-recovery-key-replacement = U kërkua një çelës i ri rikuperimi
undelivered-reset-requested = U kërkua rivendosja e llogarisë
undelivered-reset-cancelled = Rivendosja u anulua
undelivered-account-recovered = Llogaria u rikuperua
undelivered-reset-undone = Llogaria u kthye siç ishte
undelivered-account-disabled = Llogaria u çaktivizua
login-forgot = Harrove fjalëkalimin?
forgot-title = Harrove fjalëkalimin
forgot-body = Shkruaj email-in. Nëse ka llogari, dërgojmë një lidhje për të zgjedhur fjalëkalim të ri.
forgot-submit = Dërgo lidhjen
forgot-sent = Nëse kjo adresë ka llogari, një lidhje është rrugës. Skadon pas 24 orësh.
reset-title = Rikupero llogarinë tënde
reset-with-key-body = Shkruaj çelësin e rikuperimit dhe një fjalëkalim të ri: gjithçka kthehet siç ishte.
reset-submit-key = Rikupero llogarinë time
reset-no-key = Nuk e kam çelësin e rikuperimit
reset-without-key-title = Rivendos pa çelësin e rikuperimit
reset-without-key-body = Llogaria jote nis nga e para me fjalëkalim të ri pas 72 orësh. Projektet kthehen nga pajisjet e tua dhe lidhjet e ndarjes; preferencat, të dhënat e pagesës dhe kodet e miqve jo. Deri atëherë fjalëkalimi aktual funksionon dhe mund ta anulojë rivendosjen.
reset-name = Emri yt
reset-submit-request = Rivendos llogarinë time
reset-requested = U krye. Fjalëkalimi i ri funksionon nga { $when }. Deri atëherë fjalëkalimi aktual funksionon dhe mund ta anulojë.
reset-pending-already = Një rivendosje është tashmë në pritje deri më { $when }. Një kërkesë e re i nis 72 orët nga e para.
recovered-done = Llogaria jote u rikthye. Pajisjet e tjera dolën.
session-ended = Sesioni përfundoi. Hyr përsëri: projektet e tua janë ende këtu.
login-reset-undoable = Ky fjalëkalim u zëvendësua nga një rivendosje në 30 ditët e fundit. Nëse nuk e kërkove, zhbëje: llogaria kthehet siç ishte.
login-undo-reset = Zhbëje rivendosjen
reset-undone = Rivendosja u zhbë. Llogaria është si më parë.
error-reset-pending = Ky fjalëkalim i ri funksionon kur rivendosja hyn në fuqi, 72 orë pas kërkesës.
error-reset-blocks-key-change = Një rivendosje e kësaj llogarie është në pritje. Ky ndryshim funksionon sërish kur rivendosja të hyjë në fuqi ose të anulohet.
error-account-disabled = Kjo llogari u fshi pak pas një rivendosjeje dhe pret të fshihet. Fjalëkalimi i mëparshëm mund ta zhbëjë ende rivendosjen.
error-deletion-held = Një rivendosje ose ndryshim çelësi është në pritje. Për të fshirë tani, shkruaj çelësin e rikuperimit që kishe më parë.
error-recovery-key-invalid = Ky çelës rikuperimi nuk e hap këtë llogari.
error-recovery-key-held = Ky çelës i ri nuk është ende aktiv.
error-project-key-required = Ky projekt ka nevojë për çelësin e tij. Hape sërish nga lidhja e ndarjes.
names-or = { $first } ose { $last }
participants-admin-badge = Admin
edit-project-succession = Nëse projekti mbetet pa admin, rolin e merr anëtari me llogari që është në projekt prej më shumë kohe.
member-sheet-account = Anëtar me llogari
member-actions = Veprime: { $name }
member-make-admin = Jep rolin e adminit
member-make-admin-hint = Do të mund të ndryshojë çelësin e projektit dhe të heqë dikë.
member-made-admin = { $name } tani ka rolin e adminit.
group-security = Siguria e projektit
group-security-admin = Siguria e projektit · ke rolin e adminit
group-rotate = Ndrysho çelësin e projektit
group-rotate-hint = Nëse lidhja e projektit është komprometuar: ata që kanë lidhjen e vjetër humbasin aksesin në projekt.
group-remove = Hiq dikë nga projekti
group-remove-hint = I heq aksesin dhe ndryshon çelësin njëkohësisht.
group-admins-only = Vetëm për adminët.
group-admins-only-account = Vetëm për adminët, që kanë llogari.
group-ask-admin = Pyet adminin e projektit: { $names }.
group-ask-admins = Pyet adminët e projektit: { $names }.
group-ask-an-admin = Pyet një nga adminët e projektit.
group-with-account = Me llogari
group-free = Falas
group-sign-in-hint = Një admin i projektit ({ $names }) mund të ta japë më pas rolin.
group-sign-in-hint-any = Një admin i projektit mund të ta japë më pas rolin.
group-no-admin = Ky projekt nuk ka admin, prandaj çelësi i tij nuk mund të ndryshojë.
group-hide = Fshih dikë
group-hide-hint = E fsheh nga listat pa i hequr aksesin: lidhja dhe çelësi vazhdojnë të funksionojnë.
group-recreate-hint = Ky projekt nuk ka admin. Për të hequr dikë, krijo një projekt të ri.
group-recreate = Krijo një projekt të ri
group-no-admin-yet = Ky projekt ende nuk ka admin.
group-creator-hint = Vetëm ti mund të bëhesh admin i këtij projekti, duke krijuar një llogari.
group-creator-elsewhere-hint = Vetëm personi që krijoi projektin mund të bëhet admin i tij, duke krijuar një llogari. Përndryshe, krijo një projekt të ri për të hequr dikë.
member-revoke-admin = Hiq rolin e adminit
member-revoke-admin-hint = Nuk do të mund të ndryshojë më çelësin e projektit, as të heqë askënd.
member-revoked-admin = { $name } nuk ka më rolin e adminit.
member-step-down = Mos ji më admin
member-step-down-hint = Nuk do të mund të ndryshosh më çelësin e projektit, as të heqësh askënd.
member-stepped-down = Nuk ke më rolin e adminit.
member-remove = Hiq nga projekti
member-remove-hint = Ndryshon çelësin e projektit: { $name } nuk do të mund të lexojë asgjë të re.
member-hide = Fshih nga listat
error-user-not-admin = Ky anëtar nuk është admin.
error-creator-proof-invalid = Kjo pajisje nuk e krijoi këtë projekt.
error-project-has-admin = Ky projekt ka tashmë admin.
error-stale-rev = Kjo u ndryshua ndërkohë në një pajisje tjetër. Provo sërish.
error-rev-required = Për ta ruajtur këtë ndryshim të duhet një version më i ri i aplikacionit. Përditëso aplikacionin.
participants-reloaded = Dikush i ndryshoi ndërkohë pjesëmarrësit. U ringarkuan: kontrolloji dhe ruaj përsëri.
participants-reload-unreadable = Disa pjesëmarrës nuk mund të lexohen në këtë pajisje, ndaj ndryshimet e pjesëmarrësve nuk u ruajtën. Hape sërish projektin.
error-not-project-admin = Këtë mund ta bëjnë vetëm adminët e projektit.
error-user-not-claimed = Ky person nuk ka llogari, prandaj nuk mund të jetë admin.
error-project-key-rotated = Çelësi i projektit ndryshoi. Kërkoji një anëtari lidhjen e re.
error-project-rotating = Çelësi i projektit po ndryshohet. Provo sërish pas pak.
error-rotation-expired = Ndryshimi i çelësit zgjati shumë dhe u anulua. Fillo nga e para.
error-rotation-rows-changed = Projekti ndryshoi gjatë ndryshimit të çelësit. Fillo nga e para.
project-rotated-title = Nuk ke më akses në këtë projekt
project-rotated-body = Çelësi i këtij projekti u ndryshua nga admini. Kërkoji adminit lidhjen e re.
store-locked-title = Të dhënat e tua të ruajtura janë të kyçura
store-locked-body = Counted nuk mundi të hapte të dhënat e ruajtura në këtë telefon. Shkyç telefonin dhe provo sërish.
store-lost-title = Ky telefon humbi çelësin e të dhënave të tij
store-lost-body = Counted nuk mund t’i hapë më të dhënat e ruajtura në këtë telefon. Rivendose për të nisur nga e para: projektet e ruajtura në llogarinë tënde kthehen kur hyn.
store-retry = Provo sërish
store-reset = Rivendos këtë telefon
store-reset-warning = Projektet që nuk janë ruajtur në një llogari do të humbasin përgjithmonë.
store-reset-confirm = Rivendos dhe humbi ato
store-memory-title = Ky telefon nuk mund t’i mbrojë të dhënat e tua
store-memory-body = Counted nuk ruan asgjë në të. Hyr sa herë që hap aplikacionin dhe projektet e tua janë aty.
set-aside-title = U gjetën projekte që mungonin: { $count }
set-aside-delete-title = Të fshihen këto projekte?
set-aside-delete-message = Kjo pajisje do t’i humbasë përgjithmonë.
project-rotated-open-link = Hap një lidhje
rotation-remove-title = Të hiqet { $name } nga projekti?
rotation-rotate-title = Të ndryshohet çelësi i projektit?
rotation-remove-body = Heqja e një anëtari do të thotë krijim i një çelësi të ri. Lidhjen e re do të duhet ta ndash me personat pa llogari.
rotation-rotate-body = Kush ka lidhjen e vjetër, do ta humbasë aksesin në projekt. Lidhjen e re do të duhet ta ndash me personat pa llogari.
rotation-boxed =
    { $count ->
        [0] Asnjë anëtar tjetër nuk do ta marrë çelësin automatikisht
        [one] { $count } anëtar do ta marrë çelësin automatikisht
       *[other] { $count } anëtarë do ta marrin çelësin automatikisht
    }
rotation-by-link-title = Personat të cilëve do të duhet t’u dërgosh lidhjen e re
rotation-by-link-hint = Këta persona nuk kanë llogari. Do t’ua dërgosh lidhjen menjëherë pas kësaj.
rotation-names-and = { $first } dhe { $last }
rotation-names-and-others = { $names } dhe { $count } të tjerë
rotation-confirm-remove = Hiq dhe ndrysho çelësin
rotation-confirm-rotate = Ndrysho çelësin
claims-reset = Rivendos kush është kush
claims-reset-title = Të rivendoset kush është kush?
claims-reset-body = Çdo anëtar konfirmon sërish pjesëmarrësin e vet.
claims-reset-first = Rivendos fillimisht kush është kush
claims-unsynced = Në pritje të një sinkronizimi
claims-readable = Kush është kush lexohet sërish
rotation-sealed =
    { $count ->
        [one] { $shown } element i enkriptuar përsëri
       *[other] { $shown } elemente të enkriptuara përsëri
    }
rotation-done-title = Çelësi i ri është në fuqi
rotation-done-removed = { $name } nuk është më pjesë e projektit.
rotation-done-rotated = Çelësi i projektit ndryshoi.
rotation-done-boxed =
    { $count ->
        [0] Asnjë anëtar tjetër nuk e mori çelësin automatikisht.
        [one] { $count } anëtar e mori çelësin automatikisht.
       *[other] { $count } anëtarë e morën çelësin automatikisht.
    }
rotation-new-link =
    { $count ->
        [0] Lidhje e re e projektit
        [one] Lidhje e re për t’u dërguar · { $count } person pa llogari
       *[other] Lidhje e re për t’u dërguar · { $count } persona pa llogari
    }
rotation-link-renewed = Lidhja u rinovua me sukses.
security-securing = Duke siguruar…
login-securing-finish = Përfundoje në pajisjen që përdore.
login-securing-recovery = Përdor çelësin e rikuperimit
login-securing-reset = Rivendos fjalëkalimin
security-recovery-check = Për t'u kontrolluar
fault-title = Problem me serverin
fault-waiting = Në pritje
fault-ask-link = Kërko lidhjen
fault-replace-keys = Zëvendëso çelësat
fault-ask-message = Mund të ma dërgosh sërish lidhjen e „{ $name }”?
fault-to-redo = Për t'u ribërë
fault-redo-remove = Hiq: { $name }
manifest-key-change = Çelësi po ndryshon
manifest-member-check = Në pritje të një anëtari
history-key-changed = Çelësi i projektit u ndryshua
history-member-removed = { $name } nuk është më pjesë e projektit
history-claim-converted = Lidhja me llogarinë u përditësua: { $name }
project-rotated-row-hint = Çelësi ndryshoi. Kërko lidhjen e re.

## Settings and Friends redesign (docs/plans/friends-settings-redesign.md)
settings-group-sharing = Ndarja
settings-group-help = Ndihmë dhe informacion
settings-recovery-key-created = U krijua
settings-recovery-key-missing = Për t'u krijuar
settings-recovery-key-replacing = Zëvendësim në pritje
settings-password = Fjalëkalimi
settings-recovery-key-footnote = Pa çelës rikuperimi, një fjalëkalim i harruar fshin preferencat e tua, të dhënat e pagesës dhe kodet e miqve.
erase-device-row = Fshi këtë pajisje
erase-device-row-hint = Të nxjerr nga llogaria dhe fshin të dhënat e ruajtura në këtë pajisje.
account-delete-hint = Menjëherë dhe përgjithmonë.
settings-open-source = Burim i hapur, AGPL-3.0
settings-upsell-short = Pa llogari, projektet e tua mbeten në këtë pajisje. Me llogari, të ndjekin kudo, të enkriptuara.
settings-locked-group = Me llogari
settings-locked-payment-short = E shohin ata që të kanë borxh
payment-methods-title = Mënyrat e pagesës
payment-methods-row-hint = Të ndara me miqtë e tu
payment-methods-intro = Të ndara me miqtë e tu. Të enkriptuara me llogarinë tënde.
payment-methods-footnote = Një mënyrë pagese ndahet (deri në 20) me anëtarët e projekteve të tua te skeda Shlyerja.
payment-method-shared-pill = E ndarë
payment-method-share-groups = Ndaje në grupet e tua
payment-method-label-optional = Emri (opsional)
payment-method-delete-confirm-title = Të fshihet kjo mënyrë pagese?
payment-method-delete-confirm-message = { $name } nuk do të shfaqet më në projektet e tua.
payment-methods-empty-title = Asnjë mënyrë pagese
payment-methods-empty-body = Shto IBAN-in tënd ose aplikacionin e pagesës: ata që të kanë borxh do ta shohin.
payment-method-masked = { $kind } që mbaron me { $last }
friends-to-check = Për t'u kontrolluar
friends-code-changed-row = Kodi i tij ndryshoi
friends-own-code = Kodi yt i sigurisë
friends-own-code-hint = Miqtë e tu e shohin këtë kod kur hapin faqen tënde. Nëse është i njëjtë edhe tek ata, po të ftojnë vërtet ty.
friends-received = Të marra
friends-received-on = Marrë më { $date }
friends-pending = Në pritje
friends-from-project = Nga një projekt
friends-accept-label = Prano kërkesën e { $email }
friends-decline-label = Refuzo kërkesën e { $email }
friends-send = Dërgo
friends-sent-hint = Ende pa llogari? Njoftoje: mesazhi e fton të regjistrohet me këtë adresë.
friends-add-shares = Ky person do të shohë emrin dhe adresën tënde: { $name }, { $email }
friends-shared-projects = Projekte të përbashkëta
friends-shared-count = { $count ->
    [one] { $count } projekt i përbashkët
   *[other] { $count } projekte të përbashkëta
}
friends-shared-all = Shfaq të gjitha
friends-name-pending = Ende pa emër
settings-name-title = Emri yt
name-shared-hint = Miqtë e shohin këtë emër
name-not-shown = Ky emër nuk mund të shfaqet. Ndryshoje.
friends-mail-checkbox = Dërgo edhe një ftesë me email
friends-mail-helper = Email-i nuk është i enkriptuar nga skaji në skaj dhe do të përpunohet nga ofruesi ynë. Adresa jote do të shfaqet në email-in e dërguar.
friends-mail-learn-more = Mëso më shumë
friends-sent-mail-hint = Counted i dërgon një email kësaj adrese, përveç nëse ka marrë një ftesë së fundi ose është çregjistruar.
friends-sent-private-hint = Asgjë nuk doli nga enkriptimi.
friends-add-another = Shto dikë tjetër
unsubscribe-title = Emailet e ftesave
unsubscribe-body = T'i ndalosh të gjitha emailet e ftesave nga Counted për këtë adresë? Miqtë e tu mund të të ftojnë ende në aplikacion.
unsubscribe-kept = Për ta respektuar këtë zgjedhje, Counted ruan një gjurmë të adresës, kurrë vetë adresën.
unsubscribe-confirm = Mos më dërgo kurrë ftesa me email
unsubscribe-done = U krye. Counted nuk do t'i dërgojë më emaile ftesash kësaj adrese.
friends-their-code = Kodi i tij i sigurisë
friends-code-compare-hint = Lexojeni bashkë. Ai duhet të shohë të njëjtin kod në krye të faqes së tij Miqtë.
friends-no-key-hint = Ende jo gati: çelësi i tij krijohet herën tjetër që hap Counted. Deri atëherë, nuk mund ta ftosh.
friends-remove-row = Hiqe nga miqtë e mi
friends-new-code = Kod i ri
friends-key-changed-hint-short = Kontrollojeni këtë kod bashkë, jashtë këtij aplikacioni. Deri atëherë, ftesat me të janë të bllokuara.
friends-kem-changed-title = Çelësi i tij u zëvendësua
friends-kem-changed-body = Pjesa post-kuantike e çelësit të tij ndryshoi, por kodi jo. Sigurimi i një llogarie i ndryshon të dyja, ndaj dikush mund ta ketë zëvendësuar këtë çelës. Ftesat me të mbeten të bllokuara.
friends-kem-changed-hint = Mund ta heqësh, pastaj të dërgosh një kërkesë të re: çelësi i tij do të fiksohet sërish.
friends-key-unsigned-body = Çelësat e tij nuk përputhen me kodin e tij. Ftesat me të mbeten të bllokuara.
friends-compare-again = Krahaso përsëri
friends-verified = I verifikuar
friends-verified-hint = Çdo ndryshim çelësi të kërkon të krahasosh përsëri.
friends-qr = Kodi QR
friends-qr-scan = Skano QR-në e tij
friends-qr-match = Kodet përputhen
friends-qr-mark = Shëno si të verifikuar
friends-qr-mismatch = Kodet ndryshojnë
friends-qr-none = Nuk u gjet kod
friends-pending-sheet = Kërkesa u dërgua, në pritje.
friends-withdraw-row = Anulo kërkesën
friends-empty-title = Asnjë mik ende
friends-empty-body = Shto dikë me email, pastaj ftoje në një projekt pa ndarë lidhje.
friends-requests-empty-title = Asnjë kërkesë
friends-requests-empty-body = Kërkesat që merr dhe dërgon shfaqen këtu.
friends-code-hidden = Kodi yt është i fshehur.
friends-code-hidden-body = Një çelës i dërguar për llogarinë tënde nuk përputhet me këtë pajisje. Ftesat janë të çaktivizuara këtu.

### Link preview

share-preview-title = Shpenzimet tona në Counted
share-preview-description = Hap lidhjen për të parë shpenzimet dhe kush i detyrohet kujt. Pa llogari, i enkriptuar në pajisjen tënde.

### Currency names

currency-EUR = Euroja
currency-AED = Dirhami i Emirateve të Bashkuara Arabe
currency-AFN = Afgani afgan
currency-ALL = Leku shqiptar
currency-AMD = Dramia armene
currency-AOA = Kuanza e Angolës
currency-ARS = Pesoja argjentinase
currency-AUD = Dollari australian
currency-AWG = Florini aruban
currency-AZN = Manata azerbajxhanase
currency-BAM = Marka e Bosnjë-Hercegovinës [e shkëmbyeshme]
currency-BBD = Dollari barbadian
currency-BDT = Taka e Bangladeshit
currency-BHD = Dinari i Bahreinit
currency-BIF = Franga burundiane
currency-BMD = Dollari i Bermudeve
currency-BND = Dollari i Bruneit
currency-BOB = Boliviani i Bolivisë
currency-BRL = Reali brazilian
currency-BSD = Dollari i Bahamasit
currency-BTN = Ngultrumi butanez
currency-BWP = Pula botsuane
currency-BYN = Rubla bjelloruse
currency-BZD = Dollari i Ishujve Belize
currency-CAD = Dollari kanadez
currency-CDF = Franga kongole
currency-CHF = Franga zvicerane
currency-CLP = Pesoja kiliane
currency-CNY = Juani kinez
currency-COP = Pesoja kolumbiane
currency-CRC = Koloni kostarikan
currency-CUP = Pesoja kubaneze
currency-CVE = Eskudoja e Kepit të Gjelbër
currency-CZK = Koruna e Çekisë
currency-DJF = Franga xhibutiane
currency-DKK = Korona daneze
currency-DOP = Pesoja dominikane
currency-DZD = Dinari algjerian
currency-EGP = Sterlina egjiptiane
currency-ERN = Nakfa e Eritresë
currency-ETB = Bira etiopiane
currency-FJD = Dollari i Fixhit
currency-FKP = Stërlina e Ishujve Falkland
currency-GBP = Sterlina britanike
currency-GEL = Laria gjeorgjiane
currency-GHS = Sejda ganeze
currency-GIP = Sterlina e Gjibraltarit
currency-GMD = Dalasi gambian
currency-GNF = Franga guinease
currency-GTQ = Kuecali i Guatemalës
currency-GYD = Dollari guajanez
currency-HKD = Dollari i Hong-Kongut
currency-HNL = Lempira hondurase
currency-HTG = Gurdi haitian
currency-HUF = Forinta hungareze
currency-IDR = Rupia indoneziane
currency-ILS = Shekeli izrealit
currency-INR = Rupia indiane
currency-IQD = Dinari irakian
currency-IRR = Riali iranian
currency-ISK = Korona islandeze
currency-JMD = Dollari xhamajkan
currency-JOD = Dinari jordanez
currency-JPY = Jeni japonez
currency-KES = Shilinga keniane
currency-KGS = Soma kirgize
currency-KHR = Riali kamboxhian
currency-KMF = Franga komore
currency-KPW = Uoni koreano-verior
currency-KRW = Uoni koreano-jugor
currency-KWD = Dinari kuvajtian
currency-KYD = Dollari i Ishujve Kajman
currency-KZT = Tenga kazake
currency-LAK = Kipa e Laosit
currency-LBP = Sterlina libaneze
currency-LKR = Rupia e Sri-Lankës
currency-LRD = Dollari liberian
currency-LSL = Lota lesotiane
currency-LYD = Dinari libian
currency-MAD = Dirhami maroken
currency-MDL = Leuja moldave
currency-MGA = Arieri malagez
currency-MKD = Denari maqedonas
currency-MMK = Kiata e Mianmarit
currency-MNT = Tugrika mongole
currency-MOP = Pataka e Makaos
currency-MRU = Ugija mauritane
currency-MUR = Rupia mauritiane
currency-MVR = Rufiu i Maldivit
currency-MWK = Kuaça malaviane
currency-MXN = Pesoja meksikane
currency-MYR = Ringiti malajzian
currency-MZN = Metikali i Mozambikut
currency-NAD = Dollari i Namibisë
currency-NGN = Naira nigeriane
currency-NIO = Kordoba nikaraguane
currency-NOK = Korona norvegjeze
currency-NPR = Rupia nepaleze
currency-NZD = Dollari i Zelandës së Re
currency-OMR = Riali i Omanit
currency-PAB = Balboa panameze
currency-PEN = Sola peruane
currency-PGK = Kina e Guinesë së Re-Papua
currency-PHP = Pesoja filipinase
currency-PKR = Rupia pakistaneze
currency-PLN = Zllota polake
currency-PYG = Guarani paraguaian
currency-QAR = Riali i Katarit
currency-RON = Leuja rumune
currency-RSD = Dinari serb
currency-RUB = Rubla ruse
currency-RWF = Franga ruandeze
currency-SAR = Riali saudit
currency-SBD = Dollari i Ishujve Solomonë
currency-SCR = Rupia e Ishujve Sishelë
currency-SDG = Sterlina sudaneze
currency-SEK = Korona suedeze
currency-SGD = Dollari i Singaporit
currency-SHP = Sterlina e Ishullit të Shën-Helenës
currency-SLE = Leoni i Siera-Leones
currency-SOS = Shilinga somaleze
currency-SRD = Dollari surinamez
currency-SSP = Sterlina sudanezo-jugore
currency-STN = Dobra e Sao-Tomes dhe Prinsipes
currency-SVC = Salvadoran Colón
currency-SYP = Sterlina siriane
currency-SZL = Lilangeni i Suazilandës
currency-THB = Bata tajlandeze
currency-TJS = Somona taxhike
currency-TMT = Manata turkmene
currency-TND = Dinari tunizian
currency-TOP = Panga tongane
currency-TRY = Lira turke
currency-TTD = Dollari i Trinidadit dhe Tobagos
currency-TWD = Dollari tajvanez
currency-TZS = Shilinga e Tanzanisë
currency-UAH = Rivnia ukrainase
currency-UGX = Shilinga ugandeze
currency-USD = Dollari amerikan
currency-UYU = Pesoja uruguaiane
currency-UZS = Soma uzbeke
currency-VES = Bolivari venezuelas
currency-VND = Donga vietnameze
currency-VUV = Vatuja e Vanuatusë
currency-WST = Tala samoane
currency-XAF = Franga kamerunase
currency-XCD = Dollari i Karaibeve Lindore
currency-XCG = Caribbean Guilder
currency-XOF = Franga e Bregut të Fildishtë
currency-XPF = Franga franceze e Polinezisë
currency-YER = Riali i Jemenit
currency-ZAR = Randi afrikano-jugor
currency-ZMW = Kuaça e Zambikut
currency-ZWG = Zimbabwe Gold
badges-title = Distinktivët e mi
badges-row-count = { $earned } nga { $total }
badges-collection = Koleksioni im
badges-family-discovery = Zbulim
badges-family-security = Siguri
badges-family-together = Së bashku
badges-family-personal = Shpenzimet e mia
badges-show = Shfaq distinktivët
badges-show-hint = Koleksioni dhe mesazhet "Distinktiv i fituar"
badges-private = Askush tjetër nuk i sheh këta distinktivë. Llogariten në pajisjen tënde dhe nuk zhbllokojnë asgjë.
badges-earned-toast = Distinktiv i fituar: { $name }.
badges-earned-on = Fituar më { $date }
badges-locked = Ende i pafituar
badge-premier-ticket = Fatura e parë
badge-premier-ticket-how = Skano një faturë për të plotësuar një shpenzim.
badge-touriste = Turist
badge-touriste-how = Shto një shpenzim në një monedhë tjetër nga ajo e projektit, për shembull te Shpenzimet e mia.
badge-recurrent = Shpenzimet e miaërsëritje
badge-recurrent-how = Krijo një shpenzim të përsëritur.
badge-demenagement = Shpërngulje
badge-demenagement-how = Importo një projekt nga Tricount.
badge-archiviste = Arkiv
badge-archiviste-how = Eksporto një projekt si CSV ose JSON.
badge-hors-ligne = Jashtë linje
badge-hors-ligne-how = Ndrysho një projekt pa lidhje: ndryshimi dërgohet sapo të jesh sërish në linjë.
badge-sur-mesure = Me porosi
badge-sur-mesure-how = Krijo një kategori tënden.
badge-cle-de-secours = Çelës rezervë
badge-cle-de-secours-how = Ruaj çelësin e rikuperimit: me të i rikthen projektet nëse harron fjalëkalimin.
badge-code-verifie = Kod i verifikuar
badge-code-verifie-how = Konfirmo kodin e sigurisë së një shoku pas ndërrimit të çelësit.
badge-cle-changee = Çelës i ndryshuar
badge-cle-changee-how = Ndrysho çelësin e parë të një projekti.
badge-a-plusieurs = Në shoqëri
badge-a-plusieurs-how = Dikush bashkohet me një nga projektet e tua me llogarinë e vet.
badge-premier-ami = Miqësia e parë
badge-premier-ami-how = Shto dikë si mik.
badge-coordonnees-partagees = Të dhëna të ndara
badge-coordonnees-partagees-how = Ndaj një mënyrë pagese me miqtë.
badge-premier-budget = Buxheti i parë
badge-premier-budget-how = Vendos një buxhet te Shpenzimet e mia.
badge-budget-tenu = Buxhet i respektuar
badge-budget-tenu-how = Qëndro nën të gjitha buxhetet e tua për një muaj të plotë te Shpenzimet e mia.
badges-shown = Distinktivi i shfaqur
badges-shown-none = Asnjë
badges-shown-hint = I dukshëm për anëtarët e tjerë të projekteve të tua të përbashkëta. Asnjë si parazgjedhje.
badge-premiere-heure = Që në fillim
badge-premiere-heure-how = Llogaria u krijua para 1 janarit 2027.
badge-anniversaire = Përvjetor
badge-anniversaire-how = Vite në Counted: { $years }
badge-shown-note = Nuk thotë asgjë për besueshmërinë e dikujt dhe nuk jep asnjë të drejtë në projekt.
members-title = Anëtarët
members-hint = Prek një distinktiv për hollësitë.
members-add = Shto
members-share-link = Ndaj lidhjen
members-add-confirm = Shto { $count }
members-added = { $count ->
    [one] Anëtar i shtuar
   *[other] { $count } anëtarë të shtuar
}
members-add-friend = Mik

# First project (docs/plans/onboarding-ux.md)
onboarding-question = Nga të fillosh?
onboarding-share = Ndaj me miqtë
onboarding-track = Ndiq shpenzimet e mia
personal-signedout-title = Shpenzimet e tua, vetëm për ty
personal-signedout-line = Në një llogari falas dhe të enkriptuar.
personal-signedout-login = Kam tashmë një llogari
me-sign-in-title = Identifikohu sërish
me-sign-in-line = Për të hapur shpenzimet e tua në këtë pajisje.
me-restart = Fillo nga e para
add-project-currency-fixed = Fiksohet në krijim.
add-project-next = Tjetër
add-project-people-title = Pjesëmarrësit
add-project-me-placeholder = Emri yt
participants-with = Me
participants-guest-name = Emri
participants-from-friends = Nga miqtë e mi
project-invite-title = Fto pjesëmarrësit

santa-title-tag = Organizator Secret Santa falas, pa email · Counted
santa-meta-description = Organizo Secret Santa-n tënd në 2 minuta: short falas pa llogari e pa email, çifte për t'u shmangur dhe një lidhje për secilin.
santa-h1 = Organizator Secret Santa
santa-subtitle = Short emrash falas, në 2 minuta.
santa-chip-no-email = Pa email
santa-chip-no-account = Pa llogari
santa-chip-nothing-stored = Asgjë nuk ruhet
santa-app-link = Aplikacioni
santa-step-event = 1 · Eventi
santa-step-people = 2 · Pjesëmarrësit
santa-step-draw = 3 · Shorti
santa-event-name = Emri
santa-event-name-placeholder = Krishtlindje në familje
santa-event-date = Data
santa-event-budget = Buxheti
santa-event-budget-placeholder = 3000 lekë
santa-rules = Udhëzime për të gjithë
santa-optional = (opsionale)
santa-rule-main = Punuar me dorë
santa-rule-occasion = Edhe i përdorur shkon
santa-rule-devine = Gjejmë kush çfarë dhuroi
santa-rule-emballage = Ambalazh i ripërdorshëm
santa-rule-mot = Shto një shënim të vogël
santa-rule-other = Diçka tjetër? (p.sh. tema: retro)
santa-next = Tjetër
santa-back = Prapa
santa-local-note = Asgjë nuk largohet nga shfletuesi yt: shorti hidhet në pajisjen tënde.
santa-organiser-in = Marr pjesë edhe unë
santa-organiser-name = Emri yt
santa-me = (unë)
santa-add-person = Shto një emër
santa-add = Shto
santa-remove = Hiq { $name }
santa-pairs = Çifte për t'u shmangur
santa-pairs-hint = Këta dy persona nuk do t'i bien njëri-tjetrit në short.
santa-pair = { $a } dhe { $b }
santa-pair-add = Shto
santa-pair-remove = Hiq këtë çift
santa-min-people = Minimumi { $count } persona.
santa-problem-event = Jepi një emër eventit.
santa-problem-name = Mungon një emër.
santa-problem-few = Duhen të paktën 4 persona.
santa-problem-many = Maksimumi 50 persona.
santa-problem-same = Dy persona kanë të njëjtin emër.
santa-problem-no-draw = Shorti nuk është i mundur: hiq një çift për t'u shmangur.
santa-kind = Çfarë lloj shorti?
santa-kind-secret = Sekret
santa-kind-revealed = Gjithçka e zbuluar
santa-per-person = Secili i bën dhuratë
santa-one-person = 1 personi
santa-two-people = 2 personave
santa-summary = { $count } persona
santa-draw = Hidh shortin
santa-drawn = Shorti u hodh
santa-drawn-text = Shorti u hodh, tani mund t'i dërgosh secilit lidhjen e vet.
santa-see-mine = Shih timin
santa-share = Ndaj
santa-copy = Kopjo lidhjen për { $name }
santa-sent = U dërgua
santa-copied = Lidhja u kopjua.
santa-links-note = Lidhjet mbeten në këtë shfletues. Kthehu në këtë faqe për t'i dërguar sërish.
santa-redraw = Hidh sërish shortin
santa-redraw-warning = Lidhjet e dërguara do të tregojnë shortin e vjetër. Prek sërish për ta konfirmuar.
santa-new = Short i ri
santa-share-message = { $name }, ja lidhja jote për Secret Santa “{ $event }”. Nëse nuk hapet, hape në shfletues.
santa-you-give = { $name }, ti i bën dhuratë
santa-and = { $a } dhe { $b }
santa-keep-secret = Ruaje sekretin! Kjo lidhje është jotja, mos ia përcill askujt.
santa-all-pairs = Kush i dhuron kujt
santa-cta-title = Fatura e darkës për t'u ndarë?
santa-cta-text = Counted mban llogaritë.
santa-cta = Zbulo
santa-organise-mine = Organizo shortin tim
santa-bad-link = Kjo lidhje është e paplotë. Kërkoja sërish organizatorit.
santa-how = Si funksionon
santa-how-1-title = Shto emrat
santa-how-1 = Dhe çiftet për t'u shmangur, nëse duhet. Minimumi 4 persona.
santa-how-2-title = Hidh shortin
santa-how-2 = Sekret ose gjithçka e zbuluar. Secili gëzon 1 ose 2 persona.
santa-how-3-title = Dërgo lidhjet
santa-how-3 = Me WhatsApp, SMS ose si të duash. Secili sheh vetëm të vetën.
santa-faq = Pyetje
santa-faq-email-q = A më duhet adresë emaili?
santa-faq-email-a = Jo. Lidhjet i dërgon vetë, me aplikacionin e mesazheve që zgjedh.
santa-faq-organiser-q = A mund të marrë pjesë organizatori?
santa-faq-organiser-a = Po. Ekrani i tregon vetëm rezultatin e vet.
santa-faq-seen-q = Çfarë shihni ju nga shorti ynë?
santa-faq-seen-a = Asgjë. Shorti hidhet në shfletuesin tënd dhe çdo rezultat udhëton në lidhje, të cilën serveri ynë nuk e merr kurrë.
santa-faq-lost-q = Po nëse i humbas lidhjet?
santa-faq-lost-a = Mbeten 30 ditë në shfletuesin që hodhi shortin. Përndryshe, hidh sërish shortin.
santa-pair-start = Një çift për t'u shmangur
santa-you = (ti)
santa-intro = Hidh shortin për shkëmbimin tënd të dhuratave në 2 minuta. Secili merr lidhjen e vet dhe zbulon kujt i bën dhuratë.
santa-tick-free = Falas, pa llogari, pa adresë email
santa-tick-pairs = Çifte për t'u shmangur: një çift nuk i bie kurrë njëri-tjetrit në short
santa-tick-private = Shorti hidhet në shfletuesin tënd: ne nuk shohim asgjë
santa-banner-title = Po e ndani darkën e Krishtlindjes?
santa-banner-text = Counted ndan shpenzimet mes miqve. I enkriptuar, falas.
santa-banner-cta = Zbulo Counted
santa-nav-features = Veçoritë
santa-nav-guides = Udhëzuesit
santa-nav-help = Ndihmë
santa-open-app = Hap aplikacionin
santa-copied-mark = U kopjua
santa-copy-short = Kopjo
widget-pick = Zgjidh një projekt
widget-pick-action = Zgjidh
widget-gone = Projekti nuk është i disponueshëm
widget-new-month = Muaj i ri
widget-open = Hap
widget-sheet-title = Widget
widget-hide-amounts = Fshih shumat
widget-amounts-hidden = Shumat e fshehura
widget-you = Ti
widget-pays-next = paguan
widget-more =
    { $count ->
        [one] +{ $count } tjetër
       *[other] +{ $count } të tjerë
    }
widget-owes-you = { $name } të detyrohet
widget-you-owe = I detyrohesh: { $name }
widget-list-empty = Asnjë projekt
widget-label-balance = Bilanci i një projekti
widget-label-list = Projektet e mia
app-fault-title = Counted nuk përgjigjet më
app-fault-reload = Ringarko
boot-old-title = Ky shfletues është shumë i vjetër për Counted
boot-old-continue = Vazhdo gjithsesi
engine-old-title = Përditëso Android System WebView për të përdorur Counted
error-certificate = Nuk mund të lidhet në mënyrë të sigurt. Kontrollo datën dhe orën e telefonit ose provo një rrjet tjetër.
undo = Zhbëj
category-group-with = Gruposh me…
category-group-title = Gruposh „{ $name }”
category-group-confirm = Gruposh
category-group-joined = „{ $name }” llogaritet me „{ $parent }”
category-group-count =
    { $count ->
        [one] { $count } kategori
       *[other] { $count } kategori
    }
category-group-head = kryesore
category-group-about = Rreth grupimit
category-group-about-body = Kategoritë grupohen vetëm te statistikat. Projektet i ruajnë emrat.
category-group-separate = Ndaj
category-group-separate-name = Ndaj „{ $name }”
category-group-separate-all = Ndaji të gjitha
category-group-separated = „{ $name }” u nda
category-group-separated-all =
    { $count ->
        [one] { $count } kategori u nda
       *[other] { $count } kategori u ndanë
    }
category-group-counted = llogaritet me „{ $name }”
category-group-counted-title = Te Të gjitha projektet, llogaritet me
category-group-only-you = Vetëm ti e sheh
charts-own-projects =
    { $count ->
        [one] { $count } projekt
       *[other] { $count } projekte
    }
bulk-select = Zgjidh
bulk-selected =
    { $count ->
        [one] { $count } i zgjedhur
       *[other] { $count } të zgjedhur
    }
bulk-all = Të gjitha
bulk-none = Asnjë
bulk-category-title = Kategoria · { $count }
bulk-category-done =
    { $count ->
        [one] { $count } shpenzim · { $category }
       *[other] { $count } shpenzime · { $category }
    }
