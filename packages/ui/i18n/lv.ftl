# Latviešu. Pilns, izņemot juridiskos tekstus (legal-, terms-, privacy-), kas pastāv tikai angļu un
# franču valodā un katram ziņojumam atsevišķi atgriežas pie en.ftl.

### Common

loading = Ielādē…
cancel = Atcelt
discard-title = Atmest izmaiņas?
discard-message = Tas, ko ievadīji, tiks zaudēts.
discard = Atmest
confirm = Apstiprināt
retry = Mēģināt vēlreiz
delete = Dzēst
back = Atpakaļ
language = Valoda
theme = Motīvs
theme-light = Gaišs
theme-dark = Tumšs
theme-system = Sistēmas
theme-hint-device = Saglabāts tikai šajā ierīcē.
theme-hint-system = Seko šīs ierīces izskatam.

### Navigation

nav-main = Galvenā navigācija
nav-projects = Projekti
nav-charts = Statistika
nav-settings = Iestatījumi
nav-personal = Personīgi
nav-friends-requests = { $count ->
    [zero] { $count } pieprasījumi
    [one] { $count } pieprasījums
   *[other] { $count } pieprasījumi
}
nav-friends-codes = { $count ->
    [zero] { $count } kodi jāpārbauda
    [one] { $count } kods jāpārbauda
   *[other] { $count } kodi jāpārbauda
}
settings-waiting = jāpabeidz
dock-notice-title = Apakšējā josla mainās
dock-notice-personal = Cilne Personīgi
dock-notice-friends = Cilne Draugi
dock-notice-charts = Lapas Projekti un katra projekta augšā
dock-notice-settings = Lapas Projekti augšējā labajā stūrī

### Connectivity

offline-banner = Bezsaistē
offline-pending =
    { $count ->
        [zero] { $count } gaida
        [one] { $count } gaida
       *[other] { $count } gaida
    }

sync-conflict-edit = Konflikts: neizdevās rediģēt „{ $name }” (vienums dzēsts). Izlaists.
sync-conflict-other = Konflikts: darbība ar „{ $name }” neizdevās (vienums dzēsts). Izlaists.
sync-error = Sinhronizācijas kļūda: { $reason }
sync-held = Izmaiņas „{ $name }” neizdevās nosūtīt. Tās paliek šajā ierīcē.
sync-held-unnamed = Izmaiņas neizdevās nosūtīt. Tās paliek šajā ierīcē.
sync-storage-full = Šīs ierīces krātuve ir pilna: sinhronizācija apstājās. Tavas izmaiņas paliek šeit un tiks nosūtītas vēlāk.
queue-not-saved = Šīs izmaiņas neizdevās saglabāt šajā ierīcē. Nekas netika mainīts.
unsent-title = Nenosūtītās izmaiņas
unsent-row-hint = Šīs izmaiņas pagaidām nevar nosūtīt no šīs ierīces. Tās paliek šeit, līdz tās varēs nosūtīt vai līdz tu tās atmet.
unsent-body = Pieskaries izmaiņām, lai tās atmestu.
unsent-body-choice = Pieskaries izmaiņām, lai tās apskatītu vai atmestu.
unsent-unnamed = Izmaiņas bez nosaukuma
unsent-discard-title = Atmest šīs izmaiņas?
unsent-discard-message = Tās tiks izdzēstas no šīs ierīces un nekad netiks nosūtītas.
unsent-discard-failed = Šīs izmaiņas neizdevās atmest: šīs ierīces krātuve ir pilna.
choice-toast = Tavas izmaiņas „{ $name }” neizdevās nosūtīt: tās gaida tavu izvēli.
choice-toast-unnamed = Izmaiņas neizdevās nosūtīt: tās gaida tavu izvēli.
choice-badge = Gaida izvēli
choice-unsent-waiting = Gaida tavu izvēli
choice-unsent-discard-only = Var tikai atmest
choice-kind-edit = Izdevuma izmaiņas
choice-kind-delete = Izdevuma dzēšana
choice-kind-add = Jauns izdevums
choice-kind-project = Projekta izmaiņas
choice-conflict-title = Ko tu gribi paturēt?
choice-conflict-body = Tas pats projektā tika mainīts, pirms tavas izmaiņas izdevās nosūtīt. Katrai daļai izvēlies, ko paturi. Līdz tam tavas izmaiņas paliek šajā ierīcē.
choice-part-money = Summa un sadalījums
choice-part-project = Nosaukums un apraksts
choice-part-newer = Šo daļu šeit nevar parādīt. Atjaunini lietotni, lai varētu izvēlēties.
choice-theirs = Tagad projektā
choice-theirs-by = Mainīja { $name }
choice-mine = Tavas izmaiņas
choice-keep-mine = Paturēt manējās
choice-keep-theirs = Paturēt to, kas ir projektā
choice-keep-theirs-hint = Tavas izmaiņas šajā daļā tiks atmestas.
choice-pick-each = Katrai daļai izvēlies, ko paturi.
choice-apply = Lietot manas izvēles
choice-discard-mine = Atmest manas izmaiņas
choice-changed-again = Šis izdevums projektā atkal tika mainīts pēc tavas izvēles. Izvēlies vēlreiz.
choice-gone-title = Šis izdevums tika izdzēsts
choice-gone-body = Tas tika izdzēsts, pirms tavas izmaiņas izdevās nosūtīt, un paliks izdzēsts. Ja tev tas vēl vajadzīgs, nokopē ievadītos datus vai pievieno jaunu izdevumu.
choice-gone-new-title = Šo izdevumu neizdevās pievienot
choice-gone-new-body = Projekts tika izdzēsts, vai arī tu vairs neesi projektā. Ja tev izdevums vēl vajadzīgs, nokopē ievadītos datus.
choice-gone-project-title = Šis projekts tika izdzēsts
choice-gone-project-body = Tas tika izdzēsts, pirms tavas izmaiņas izdevās nosūtīt, un paliks izdzēsts. Lūk, projekts, kādu to redzēja šī ierīce, ar tavām izmaiņām.
choice-entered = Ievadītie dati
choice-copy-all = Kopēt visu
choice-copy-value = Kopēt šo vērtību
choice-discard = Atmest šīs izmaiņas
choice-remove-title = Šis izdevums tika mainīts
choice-remove-body = Tas projektā tika mainīts, pirms tavu dzēšanu izdevās nosūtīt. Lūk, izdevums, kāds tas ir tagad.
choice-remove-keep = Paturēt izdevumu
choice-remove-anyway = Tomēr dzēst
choice-remove-confirm-title = Dzēst šo izdevumu?
choice-remove-confirm-body = Šī dzēšana gaida tavu apstiprinājumu. Lūk, izdevums, kāds tas ir tagad.
choice-move-body = Tas projektā tika mainīts, pirms tavu pārvietošanu izdevās nosūtīt. Nekas netika pārvietots. Lūk, izdevums, kāds tas ir tagad. Ja tomēr to pārvietosi, šīs izmaiņas tiks zaudētas.
choice-move-cancel = Atcelt pārvietošanu
choice-move-anyway = Tomēr pārvietot
choice-moved-body = Tas tika nokopēts uz „{ $project }” un pēc tam šeit mainīts, pirms to izdevās noņemt no šī projekta. Pagaidām tas ir abos projektos. Lūk, šī projekta izdevums, kāds tas ir tagad. Ja tomēr to pārvietosi, šīs izmaiņas tiks zaudētas.
choice-part-status = Statuss
choice-on-device = Šajā ierīcē
choice-on-device-body = Šīs izmaiņas gaida tavu apstiprinājumu. Katrai daļai izvēlies, ko paturi. Līdz tam tavas izmaiņas paliek šajā ierīcē.
choice-unreadable-expense = Šo izdevumu pašlaik nevar pārbaudīt. Mēģini vēlreiz, kad būsi tiešsaistē.
choice-unreadable-project = Šo projektu pašlaik nevar pārbaudīt. Mēģini vēlreiz, kad būsi tiešsaistē.
choice-nothing-left = Vairs nebija ko atmest: šīs izmaiņas jau bija nosūtītas vai atmestas.

### Errors

error-network = Nevar sasniegt serveri. Pārbaudi interneta savienojumu.
error-rate-limited = Serveris ir aizņemts. Mēģini vēlreiz pēc brīža.
error-generic = Kaut kas nogāja greizi. Mēģini vēlreiz.

error-invalid-email = Šī e-pasta adrese nav derīga.
error-invalid-password = Šī parole nav derīga.
error-password-too-short = Parolei jābūt vismaz 12 rakstzīmes garai.
error-client-outdated = Šī lietotnes versija ir novecojusi. Atjaunini to, lai pieteiktos.
error-invalid-link = Šī saite nav derīga.
error-batch-too-large = Pārāk daudz vienumu vienlaikus.
error-payers-required = Izvēlies vismaz vienu maksātāju.
error-debtors-required = Izvēlies vismaz vienu personu, kas ir parādā.
error-duplicate-participant = Dalībnieks vienā pusē parādās divreiz.
error-participant-not-in-project = Šis dalībnieks nav šī projekta daļa.
error-too-many-participants = Pārāk daudz dalībnieku vienam izdevumam.
error-invalid-credentials = Nepareizs e-pasts vai parole.
error-unauthenticated = Piesakies, lai to izdarītu.
error-email-not-verified = Tava e-pasta adrese vēl nav apstiprināta.
error-project-not-found = Šis projekts vairs nepastāv.
error-expense-not-found = Šis izdevums vairs nepastāv.
error-storage-full = Krātuve ir pilna: šī projekta atslēgu neizdevās saglabāt šajā ierīcē. Saglabā kopīgošanas saiti.
error-user-not-found = Šis dalībnieks vairs nepastāv.
error-tricount-not-found = Tricount nav atrasts, vai tā API atgrieza kļūdu.
error-too-many-members = Šis projekts ir sasniedzis dalībnieku limitu.
error-identity-taken = Cits konts jau ir piesavinājies šo dalībnieku.
error-claim-proof-invalid = Šai ierīcei nav projekta atslēgas, tāpēc tā nevar piesavināties dalībnieku. Atver kopīgošanas saiti vēlreiz.
error-user-has-payments = Šim dalībniekam projektā ir izdevumi, un viņu nevar noņemt.
error-resend-cooldown = Pagaidi 60 sekundes, pirms pieprasi vēl vienu e-pastu.
error-self-friend-request = Nevari pievienot sevi kā draugu.
error-not-a-friend = Vari uzaicināt tikai cilvēkus no sava draugu saraksta.
error-friend-has-no-key = Šis draugs vēl nav atvēris jaunāko lietotnes versiju. Palūdz viņam vienreiz pieteikties un mēģini vēlreiz.
error-friend-request-not-found = Šis draudzības pieprasījums vairs nepastāv.
error-invitation-not-found = Šis uzaicinājums vairs nepastāv.
error-too-many-friend-requests = Pagaidām pārāk daudz draudzības pieprasījumu. Mēģini rīt.
error-too-many-invitations = Pārāk daudz neapstiprinātu uzaicinājumu.
error-invalid-kdf-salt = Šifrēšanas iestatījumi nav derīgi. Atjaunini lietotni un mēģini vēlreiz.
error-mixed-project-batch = Šie dalībnieki nav visi vienā projektā.
error-invalid-payload = Šī lietotnes versija nosūtīja datus, kurus serveris nepieņem. Atjaunini to un mēģini vēlreiz.
error-invalid-public-key = Tava šifrēšanas atslēga nav derīga. Atjaunini lietotni un mēģini vēlreiz.
error-display-name-stale = Tavs vārds tika mainīts citā ierīcē. Mēģini vēlreiz.
error-payment-methods-stale = Tavi maksājumu dati tika mainīti citā ierīcē. Pārlādē un mēģini vēlreiz.

### Auth

field-email = E-pasts
field-email-placeholder = tu@piemers.lv
field-password = Parole
field-name = Vārds
field-name-placeholder = Anna Bērziņa

login-title = Pieteikties
login-submit = Pieteikties
login-submitting = Piesakās…
login-password-placeholder = Tava parole
login-no-account = Vēl nav konta?
login-unverified = Tava e-pasta adrese vēl nav apstiprināta. Pārbaudi pastkasti vai nosūti saiti vēlreiz.
login-maybe-unverified = Jauns konts? Vispirms apstiprini savu adresi ar saiti, ko tev nosūtījām, vai nosūti to vēlreiz.
login-resend = Nosūtīt apstiprinājuma saiti vēlreiz
login-resending = Sūta…
login-resend-sent = E-pasts nosūtīts - pārbaudi pastkasti.

register-submit = Izveidot kontu
register-submitting = Izveido…
register-have-account = Jau ir konts?
register-password-placeholder = Vismaz 12 rakstzīmes
register-password-warning = Pieraksti savu paroli: mēs to nekad neredzam un nevaram tev to atdot.
register-check-email-title = Pārbaudi e-pastu
register-email-sent = E-pasts nosūtīts
register-email-sent-hint = Noklikšķini uz saites pastkastē, lai aktivizētu kontu.
register-not-received-prefix = Nesaņēmi? Pārbaudi mēstuļu mapi vai
register-sign-in-link = piesakies
register-not-received-suffix = lai nosūtītu saiti vēlreiz.
register-terms-prefix = Izveidojot kontu, tu piekrīti mūsu
register-terms-link = lietošanas noteikumiem
register-terms-and = un mūsu
register-privacy-link = privātuma politikai
register-invited-title = Tevi gaida kopīgošanas pieprasījums
register-invited-body = Izveido kontu ar adresi, kas saņēma ielūgumu: pieprasījums parādīsies tur.
register-email-from-link = Aizpildīts no saites: pārbaudi, vai tā ir tava adrese.
register-perks-title = Ar kontu
register-perk-friends = Draugi tevi pievieno ar tavu adresi
register-perk-payment = Kopīgo savus maksājumu datus ar vienu pieskārienu
register-continue-without = Turpināt bez konta
register-continue-without-hint = Pieprasījums gaida 30 dienas: izveido kontu ar šo adresi, kad vien vēlies.

settings-title = Iestatījumi
settings-preferences = Preferences
settings-preferences-local = Saglabātas šajā ierīcē.
settings-preferences-synced = Sinhronizētas ar tavu kontu, šifrētas.
settings-anonymous-title = Tu neesi pieteicies
settings-upsell-title = Tavi projekti katrā ierīcē
settings-upsell-free = Bez maksas

account-logout = Izrakstīties
account-logging-out = Izrakstās…
account-delete-title = Dzēst manu kontu
account-delete-confirm-title = Dzēst kontu
account-delete-confirm-message = Tavs konts, sesijas un projektu saraksts tiks neatgriezeniski dzēsti. Bez paroles kopīgā projekta šifrētie dati tev kļūs nelasāmi - to nevar atsaukt.
erase-device-title = Notīrīt šo ierīci?
erase-device-body = Šīs ierīces projekti, to atslēgas un kešatmiņa tiks dzēsti, pēc tam sesija tiks beigta. Tavi projekti paliek tavā kontā: piesakies vēlreiz, lai tos atgūtu.
erase-device-checking = Pārbauda, vai tavi projekti ir tavā kontā…
erase-device-pending = Nenosūtītas izmaiņas: { $count }. Atjauno savienojumu un mēģini vēlreiz.
erase-device-pending-unsent = Izmaiņas, kuras nevar nosūtīt: { $count }. Atmet tās sadaļā “Nenosūtītās izmaiņas” un mēģini vēlreiz.
erase-device-unreachable = Neizdevās pārbaudīt, vai tavi projekti ir tavā kontā. Pārbaudi savienojumu un mēģini vēlreiz.
erase-device-at-risk = Šie projekti nav tavā kontā un tiks zaudēti. Lai tos paturētu, atcel un vispirms nokopē to saites:
erase-device-unconfirmed = Šajā ierīcē izveidoto projektu serveris nav apstiprinājis. Ja tas pastāv, tā atslēga ir tikai šajā ierīcē, un notīrīšana to neatgriezeniski pazaudēs.
erase-device-unconfirmed-other-account = Tas tika izveidots ar citu kontu: lai to paturētu, vispirms pieslēdzies ar šo kontu.
erase-device-unfinished = Aizsardzība nav pabeigta: pēc notīrīšanas šī ierīce to vairs nevarēs pabeigt.
erase-device-confirm = Notīrīt un izrakstīties
erase-device-confirm-anyway = Tomēr notīrīt
erase-device-erasing = Notīra…

settings-payment-methods = Maksājumu dati
payment-method-kind = Veids
payment-method-kind-other = Cits
payment-method-label = Nosaukums
payment-method-label-placeholder = Galvenais konts
payment-method-value = Dati
payment-method-value-placeholder = IBAN, tālruņa numurs, lietotājvārds…
payment-method-add = Pievienot
payment-method-deleted = Maksājuma veids dzēsts.
payment-method-value-required = Aizpildi katra maksājuma veida datus vai noņem to.
payment-method-label-required = Dod savam pielāgotajam veidam nosaukumu.
payment-method-too-long = Tas ir par garu - saīsini.
payment-method-invalid-characters = Noņem rindu pārtraukumus vai neredzamas rakstzīmes.
payment-method-limit = Vari saglabāt līdz { $max } maksājumu veidiem.
payment-methods-saved = Maksājumu dati saglabāti.
payment-methods-offline = Lai saglabātu maksājumu datus, jābūt tiešsaistē.
payment-methods-stale = Tavi maksājumu dati tika mainīti citā ierīcē. Tie ir pārlādēti - mēģini vēlreiz.
payment-methods-key-missing = Piesakies vēlreiz, lai pārvaldītu maksājumu datus.
payment-method-copy = Kopēt { $name }
payment-method-copied = Nokopēts.
payment-method-copy-failed = Neizdevās nokopēt - iezīmē tekstu un nokopē to manuāli.

verify-email-checking = Apstiprina e-pasta adresi…
verify-email-welcome = E-pasts apstiprināts - laipni lūgts Counted!
verify-email-request-waiting = E-pasts apstiprināts. Tevi gaida kopīgošanas pieprasījums.
verify-email-back-to-login = Atpakaļ uz pieteikšanos
verify-email-intro = Ievadi savu paroli, lai apstiprinātu, ka šī adrese ir tava.
verify-email-submit = Apstiprināt manu adresi
verify-email-link-damaged = Šī saite šķiet nepilnīga. Atver to vēlreiz no e-pasta vai iekopē to pilnībā savā pārlūkā.
verify-email-link-dead = Šī saite vairs nedarbojas. Tā, iespējams, ir beigusies (saites ir derīgas 24 stundas) vai aizstāta ar jaunāku reģistrāciju. Atver jaunāko e-pastu vai saņem jaunu saiti zemāk.
verify-email-new-link = Saņemt jaunu saiti

### Project status

project-archive = Arhivēt
project-sheet-invite = Uzaicināt
project-sheet-recurring = Regulārie
project-sheet-edit = Rediģēt projektu
project-sheet-close = Slēgt projektu
project-sheet-archive = Arhivēt projektu
project-sheet-reopen = Atvērt projektu no jauna
project-sheet-unarchive = Atjaunot projektu no arhīva
project-sheet-leave = Pamest projektu

### Dates

date-long = { $year }. gada { $day }. { $month }

month-1 = janvāris
month-2 = februāris
month-3 = marts
month-4 = aprīlis
month-5 = maijs
month-6 = jūnijs
month-7 = jūlijs
month-8 = augusts
month-9 = septembris
month-10 = oktobris
month-11 = novembris
month-12 = decembris

month-short-1 = janv.
month-short-2 = febr.
month-short-3 = marts
month-short-4 = apr.
month-short-5 = maijs
month-short-6 = jūn.
month-short-7 = jūl.
month-short-8 = aug.
month-short-9 = sept.
month-short-10 = okt.
month-short-11 = nov.
month-short-12 = dec.

### Actions

add = Pievienot
create = Izveidot
creating = Izveido…
edit = Rediģēt
duplicate = Dublēt
leave = Pamest
close = Aizvērt
paste = Ielīmēt
join = Pievienoties
import = Importēt
importing = Importē…
field-description = Apraksts
field-date = Datums
date-today = Šodien
date-yesterday = Vakar
field-optional = Neobligāti

### Projects

projects-filter-active = Aktīvie
projects-filter-all = Visi
projects-count-label = Projekti
projects-empty = Nav projektu
projects-offline-banner = Bezsaistes dati - pieslēdzies vēlreiz, lai atjauninātu.
demo-banner = Demonstrācijas projekts - tikai lasīšanai.
demo-start-own = Izveido savu projektu
demo-badge = Demo
demo-bar = Tavas izmaiņas pazudīs, aizverot šo cilni.
demo-leave = Sāc pa īstam
demo-preparing = Gatavo tavu demo…
demo-failed = Demo neizdevās sagatavot.
demo-sign-in-blocked = Demo versijā pieteikšanās ir izslēgta. Izej no tās, lai pieteiktos vai izveidotu kontu; tavi paša projekti paliek neskarti.
projects-no-local-data = Nav lokālu datu
projects-no-local-data-hint = Piesakies, lai pirmo reizi ielādētu savus projektus.
projects-add = Pievienot projektu
projects-create = Izveidot projektu
projects-personal-expense = Personīgs izdevums
personal-expense-banner = Pievienots sadaļai Mani izdevumi
personal-create-signup = Izveidot kontu
personal-default-name = Mani izdevumi
personal-start-line = Šifrēti tavās ierīcēs.
personal-start-action = Izveidot „Mani izdevumi“
my-spending-prev-month = Iepriekšējais mēnesis
my-spending-next-month = Nākamais mēnesis
my-spending-spent = Tu iztērēji
my-spending-groups = Grupas
my-spending-income = Ienākumi
my-spending-balance = Mēneša bilance
my-spending-unconverted = Daļas citā valūtā netiek ieskaitītas, kamēr kurss nav zināms.
my-spending-empty = Šomēnes nekā
my-spending-empty-hint = Pievieno izdevumu ar +. Tavas daļas grupās šeit parādīsies automātiski.
my-spending-share-of = no { $amount }
my-spending-uncounted = netiek ieskaitīts
payer-you = tu
expense-received-by = saņēma
counted-switch = Ieskaitīt: Mani izdevumi
counted-switch-on = Ieslēgts: tava daļa tiek pieskaitīta Mani izdevumi
counted-switch-off = Izslēgts: tava daļa netiek rādīta Mani izdevumi
counted-groups = Ieskaitītās grupas
counted-groups-intro = Tava daļa šajās grupās tiek pieskaitīta Mani izdevumi un budžetiem.
counted-groups-converted = { $from }, konvertēts uz { $to }
counted-groups-encrypted = Šī izvēle ir šifrēta ar tavu kontu un seko tev tavās ierīcēs.
counted-groups-empty = Šajā ierīcē vēl nav nevienas grupas.
counted-save-failed = Šo izvēli neizdevās saglabāt. Mēģini vēlreiz.
budget-left = Atlikums { $amount }
budget-over = Pārsniegts par { $amount }
budget-empty = Nav budžeta
budget-define = Noteikt budžetu
budget-sheet-title = Budžets
budget-average = Vid. pēdējie 3 mēneši: { $amount }
budget-month = Mēneša budžets
budget-per-day = ap { $amount } dienā
budget-month-start = Mēneša sākuma diena
off-budget = Ārpus budžeta
off-budget-undo = Atpakaļ budžetā
budget-rollover = Pārnest atlikumu uz nākamo mēnesi
carry-spent = { $amount } ieskaitīts
month-day = { $day }. { $month }
budget-upcoming = Gaidāmie
budget-by-category = Pa kategorijām
budget-ceilings =
    { $count ->
        [0] Nav limitu
        [zero] { $count } limitu
        [one] { $count } limits
       *[other] { $count } limiti
    }
my-spending-groups-read = Iekļautās grupas: { $read } no { $total }
budget-for = Budžets { $category }
budget-alert = Brīdināt mani pie 80 %
budget-alert-hint = Aprēķināts šajā ierīcē
budget-invalid = Nederīga summa: { $category }.
budget-offline = Budžetus var saglabāt tikai tiešsaistē. Pievienojies un mēģini vēlreiz.
budget-alert-near = { $category }: { $percent } % no mēneša budžeta
budget-alert-over = { $category }: mēneša budžets pārsniegts
budget-total-near = { $percent } % no mēneša budžeta
budget-total-over = Mēneša budžets pārsniegts
my-spending-search-summary =
    { $count ->
        [zero] { $count } rezultātu
        [one] { $count } rezultāts
       *[other] { $count } rezultāti
    } · { $total } · personīgie un grupas, visi mēneši
projects-join = Pievienoties projektam
projects-import-tricount = Importēt no Tricount
project-actions = Projekta darbības

status-ongoing = Notiek
status-closed = Slēgts
status-archived = Arhivēts

nav-help = Palīdzība
nav-privacy = Privātuma politika
nav-terms = Lietošanas noteikumi
nav-legal = Juridiskā informācija

leave-project-title = Pamest projektu?
leave-project-message = Tu zaudēsi piekļuvi no šīs ierīces. Ja nepaliks neviens dalībnieks, projekts un visi tā izdevumi tiks neatgriezeniski dzēsti.
leave-project-unsent = Nenosūtītas izmaiņas: { $count }. Pametot projektu, tās tiek dzēstas no šīs ierīces.

add-project-title = Jauns projekts
add-project-name-label = Projekta nosaukums
add-project-name-placeholder = Mans ceļojums, Dzīvoklis 2024…
add-project-participants = Dalībnieki
add-project-offline = Bezsaistē nevar izveidot projektu. Pieslēdzies vēlreiz un mēģini atkal.
add-project-name-required = Projektam nepieciešams nosaukums.
add-project-recovered = Iepriekš izveidotais projekts „{ $name }” tikko tika atjaunots. Pārbaudi to, pirms izveido jaunu.
project-still-confirming = Tikko izveidotais projekts vēl tiek apstiprināts. Mēģini vēlreiz pēc divām minūtēm.

join-link-label = Kopīgošanas saite
join-link-hint = Saite satur atšifrēšanas atslēgu - nokopē to visu.
join-invalid-link = Šī saite nav derīga. Ielīmē visu kopīgošanas saiti, ieskaitot daļu aiz #.
join-wrong-project = Šī saite ir citam projektam.

import-tricount-link-label = Tricount saite vai atslēga
import-tricount-key-required = Ievadi Tricount saiti vai atslēgu.
import-tricount-unimportable = Nekas netika importēts: šajā Tricount ir dalībnieki ar Tricount kontu vai summas, kas nesakrīt (ietekmētie ieraksti: { $count }).
projects-import = Importēt projektu
import-from-tricount = No Tricount
import-from-file = No .json faila
import-paste = Ielīmēt no starpliktuves
import-privacy = Nolasīts šajā ierīcē. Katrs izdevums tiek šifrēts pirms nosūtīšanas: serveris to nevar izlasīt.
import-no-file = Vēl nav faila?
import-copy-prompt = Kopēt uzvedni MI asistentam
import-guide = Formāta ceļvedis (angļu valodā)
import-assistant-hint = Ielīmē uzvedni sarunā un pēc tam savus izdevumus. Asistents izlasa visu: ja vēlies, aizstāj vārdus ar iniciāļiem.
import-prompt-copied = Uzvedne nokopēta
import-check-title = Pārbaudīt importu
import-new-project = { $currency } · jauns projekts
import-export-copy = { $currency } · Counted eksporta kopija
import-participants = { $count ->
    [zero] { $count } dalībnieku
    [one] { $count } dalībnieks
   *[other] { $count } dalībnieki
}
import-balances = Bilances pēc importa · { $count ->
    [zero] { $count } dalībnieku
    [one] { $count } dalībnieks
   *[other] { $count } dalībnieki
}
import-see-all = Rādīt vēl { $count }
import-count-expense = { $count ->
    [zero] { $count } izdevumu
    [one] { $count } izdevums
   *[other] { $count } izdevumi
}
import-count-transfer = { $count ->
    [zero] { $count } pārskaitījumu
    [one] { $count } pārskaitījums
   *[other] { $count } pārskaitījumi
}
import-count-gain = { $count ->
    [zero] { $count } ieņēmumu
    [one] { $count } ieņēmums
   *[other] { $count } ieņēmumi
}
import-no-entries = Nav izdevumu
import-period = { $from } - { $to }
import-converted = Konvertēts no { $currencies }
import-inferred-categories = { $count ->
    [zero] { $count } izdevumu saņems kategoriju pēc nosaukuma.
    [one] { $count } izdevums saņems kategoriju pēc nosaukuma.
   *[other] { $count } izdevumi saņems kategoriju pēc nosaukuma.
}
import-cents-adjusted = { $count ->
    [zero] { $count } sadalījumu tika koriģēti par vienu centu.
    [one] { $count } sadalījums tika koriģēts par vienu centu.
   *[other] { $count } sadalījumi tika koriģēti par vienu centu.
}
import-legacy-negatives = { $count ->
    [zero] { $count } ierakstiem saglabājas negatīva summa, kā tos rakstīja vecāka Counted versija.
    [one] { $count } ierakstam saglabājas negatīva summa, kā to rakstīja vecāka Counted versija.
   *[other] { $count } ierakstiem saglabājas negatīva summa, kā tos rakstīja vecāka Counted versija.
}
import-export-lost = Netiek pārnests: regulārie izdevumi (jau izveidotie paliek), pielāgotās vai pārdēvētās kategorijas, emocijzīme un budžeti, kurš piesavinājās kuru dalībnieku, kurš pievienoja katru izdevumu. Serveris nevar izlasīt kopiju, tikai nojaust, ka tā atkārto esošu projektu.
import-removed-unknown = Šis eksports ir no vecākas versijas: noņemtie dalībnieki atgriežas kā dalībnieki.
import-compare = Salīdzini ar savu uzskaiti. Counted pārbauda, vai katrs izdevums sakrīt, bet nevar zināt, vai kāda summa nav nolasīta nepareizi.
import-clear-clipboard = Notīrīt starpliktuvi pēc importa
import-clear-clipboard-hint = Tiek notīrīts tikai nokopētais vienums, nevis tastatūras vēsture.
import-clipboard-not-cleared = Starpliktuvi neizdevās notīrīt.
import-confirm = Importēt projektu
import-confirm-empty = Izveidot projektu
import-sending-title = Importē
import-sent-count = Nosūtītie ieraksti: { $sent } / { $total }
import-sending-hint = Izdevumi tiek šifrēti šajā ierīcē pirms nosūtīšanas. Turi Counted atvērtu līdz beigām.
import-failed-title = Imports neizdevās
import-failed-count = { $count ->
    [zero] { $count } problēmu.
    [one] { $count } problēma.
   *[other] { $count } problēmas.
} Nekas netika izveidots. Izlabo un mēģini vēlreiz.
import-entry = Ieraksts { $number }
import-entry-named = Ieraksts { $number } „{ $name }”
import-field-line = { $field }: { $message }
import-more-problems = un vēl { $count }
import-copy-problems = Kopēt problēmas
import-copy-problems-hint = Ja failu uzrakstīja MI asistents, ielīmē tās tajā pašā sarunā: tas zinās, kā to izlabot. Citādi nosūti tās tam, kas tev iedeva failu.
import-problems-copied = Problēmas nokopētas
import-pick-again = Izvēlēties citu failu
import-paste-again = Ielīmēt vēlreiz
import-pick-file = Izvēlēties failu
import-field-project = Projekts
import-field-participants = Dalībnieki
import-field-name = Nosaukums
import-field-date = Datums
import-field-amount = Summa
import-field-paid-by = Maksāja
import-field-split = Kam
import-field-type = Veids
import-field-currency = Valūta
import-field-rate = Kurss
import-field-category = Kategorija
import-field-description = Piezīme
import-problem-unknown-field = nezināms lauks „{ $key }”
import-problem-unknown-field-unnamed = lauka nosaukums neietilpst formātā
import-problem-missing-field = trūkst lauka „{ $key }”
import-problem-null-field = „{ $key }” ir null
import-problem-duplicate-key = „{ $key }” vienā objektā ierakstīts divreiz
import-problem-wrong-shape = šai vērtībai ir nepareizs tips
import-problem-shape-paid-by = jābūt vārdam vai vārdu un summu objektam
import-problem-shape-split = jābūt vārdu sarakstam, {"{"}"amounts": ...{"}"} vai {"{"}"parts": ...{"}"}
import-problem-not-a-participant = „{ $name }” nav dalībnieks
import-problem-appears-twice = „{ $name }” parādās divreiz
import-problem-twins = „{ $first }” un „{ $second }” var sajaukt vienu ar otru
import-problem-hidden = satur neredzamu rakstzīmi ({ $char })
import-problem-too-many-marks = pārāk daudz diakritisko zīmju uz viena burta
import-problem-empty = ir tukšs
import-problem-too-long = garāks par { $max } rakstzīmēm
import-problem-not-positive = jābūt pozitīvam skaitlim
import-problem-amount-out-of-range = summa ir ārpus pieļaujamā diapazona
import-problem-too-many-decimals = vairāk nekā divi cipari aiz komata
import-problem-bad-date = „{ $value }” jāraksta formātā GGGG-MM-DD
import-problem-date-out-of-range = { $value } ir ārpus pieļaujamā diapazona
import-problem-sum-mismatch = kopsumma ({ $total }) nesakrīt ar summu ({ $expected })
import-problem-bad-parts = daļām jābūt pozitīviem skaitļiem
import-problem-transfer-needs-split = pārskaitījumam vajag „split”
import-problem-sends-and-receives = „{ $name }” gan sūta, gan saņem šo pārskaitījumu
import-problem-currency-needs-rate = laukam „currency” vajag „rate”
import-problem-same-currency = „{ $code }” ir projekta valūta
import-problem-unknown-currency = nezināma valūta „{ $code }”
import-problem-bad-rate = kursam jābūt pozitīvam skaitlim
import-problem-converted-out-of-range = konvertētā summa ir ārpus pieļaujamā diapazona
import-problem-conversion-mismatch = summa nesakrīt ar sākotnējo summu, kas reizināta ar kursu
import-problem-unknown-category = nezināma kategorija „{ $id }”
import-problem-unknown-type = nezināms veids „{ $value }”
import-problem-too-many-entries = pārāk daudz ierakstu: { $count }, ne vairāk kā 5000
import-problem-too-many-people = cilvēku skaits: { $count }, ne vairāk kā 100
import-problem-no-people = nav dalībnieku
import-problem-file-total = ierakstu kopsumma pārsniedz 10 000 000 000 000
import-problem-row-unreadable = eksportā nevarēja nolasīt: eksportē projektu vēlreiz no ierīces, kurā tas atveras
import-refused-too-large = Fails vai nokopētais teksts ir lielāks par 5 MB. Sadali to divos projektos.
import-refused-not-text = Tas nav teksts. Saglabā to vēlreiz kā .json failu.
import-refused-no-code = Starpliktuvē nav importa koda. Nokopē visu asistenta atbildi, tad pieskaries „Ielīmēt vēlreiz”.
import-refused-prompt = Starpliktuvē ir uzvedne, nevis asistenta atbilde. Ielīmē uzvedni sarunā ar savu asistentu, pievieno savus izdevumus, tad nokopē visu tā atbildi un pieskaries „Ielīmēt vēlreiz”.
import-refused-problem-list = Starpliktuvē ir problēmu saraksts. Ielīmē to sarunā ar asistentu, tad nokopē tā izlaboto atbildi.
import-refused-tricount = Starpliktuvē ir Tricount saite. Tā vietā izmanto „No Tricount”.
import-refused-cut-off = Šķiet, ka atbilde ir nogriezta. Palūdz asistentam .json failu teksta vietā.
import-refused-malformed = Teksts ir nepareizi veidots { $line }. rindā, { $column }. kolonnā. Bieži trūkst komata vai pēdiņas. Palūdz asistentam failu vēlreiz.
import-refused-too-complex = Teksts ir pārāk dziļi ligzdots vai pārāk garš { $line }. rindā, { $column }. kolonnā.
import-refused-not-counted = Tas nav Counted importa fails.
import-refused-newer-version = Šis fails ir no jaunākas versijas: atjaunini Counted.
import-refused-unreadable = Failu neizdevās nolasīt. Saglabā to vēlreiz kā .json failu.
import-clipboard-empty = Starpliktuvē nav teksta. Nokopē atbildi vēlreiz. Parole, kas nokopēta no paroļu pārvaldnieka, nekad netiek nolasīta.
import-clipboard-denied = Counted nevarēja nolasīt starpliktuvi. Atļauj ielīmēšanu, kad tas tiek jautāts, vai izvēlies failu.
import-clipboard-denied-ios = Counted nevarēja nolasīt starpliktuvi. Atļauj to sadaļā Iestatījumi > Counted > Ielīmēt no citām lietotnēm vai izvēlies failu.
import-clipboard-blocked-web = Counted nevarēja nolasīt starpliktuvi. Atļauj starpliktuvi šīs vietnes iestatījumos vai izvēlies failu.
import-unfinished = Imports nav pabeigts. Bilances būs nepilnīgas, līdz tas beigsies.
import-resume = Atsākt
import-resume-wrong-file = Šis nav fails, ar kuru sākās šis imports. Vēlreiz izvēlies to pašu failu vai nokopē to pašu tekstu.
import-resume-tricount-changed = Šis Tricount ir mainījies, kopš sākās imports. Pamet projektu un importē to vēlreiz.
import-elsewhere = Imports notiek citā ierīcē. Bilances būs nepilnīgas, līdz tas beigsies. Atver projektu vēlreiz vēlāk.
import-finish-anyway = Tomēr pabeigt
import-finish-anyway-warning = Var trūkt dažu ierakstu. Projekts rādīs importētās daļas bilances.

### Expenses

save = Saglabāt
saving = Saglabā…
adding = Pievieno…
link-copied = Saite nokopēta
missing-encryption-key = Trūkst šifrēšanas atslēgas.
missing-encryption-key-title = Trūkst šifrēšanas atslēgas
missing-encryption-key-hint = Izmantotajā saitē nav atslēgas, kas nepieciešama šī projekta atšifrēšanai. Izmanto pilno saiti, ko kopīgoja projekta veidotājs.
project-locked-hint = Šai ierīcei nav šī projekta atslēgas. Atver tā kopīgošanas saiti, lai to atbloķētu.
expenses-unreadable = Dažus ierakstus šajā ierīcē nevar nolasīt, un tie nav iekļauti kopsummās. Atjaunini lietotni, lai tos redzētu.
project-unlock = Atbloķēt
project-no-local-data-hint = Piesakies, lai pirmo reizi ielādētu šī projekta datus.
project-gone-title = Šis projekts vairs nepastāv
project-gone-hint = Tas tika dzēsts, kad pēdējais dalībnieks to pameta. Kopīgošanas saite vairs nedarbojas, pat ja to atver vēlreiz.

expense-add = Pievienot izdevumu
transfer-add = Pievienot pārskaitījumu
expense-edit-title = Rediģēt izdevumu
expense-category = Kategorija
expense-category-auto = Auto · { $emoji }
emoji-picker-label = Emocijzīme
emoji-none = Bez emocijzīmes
expense-currency = Summas valūta
amount-op-add = Plus
amount-op-subtract = Mīnus
amount-op-multiply = Reizināt
amount-op-divide = Dalīt
amount-op-equals = Vienāds ar
amount-op-done = Gatavs
expense-rate = Valūtas kurss (neobligāti)
expense-rate-hint = Atstāj tukšu, lai izmantotu Eiropas Komisijas (InforEuro) kursu par { $month }: 1 { $from } = { $rate } { $to }.
expense-rate-invalid = Ievadi valūtas kursu, kas lielāks par 0.
expense-rate-unavailable = Automātiskais kurss nav pieejams - ievadi to manuāli.
expense-delete-title = Dzēst izdevumu
expense-delete-message = „{ $name }” tiks neatgriezeniski dzēsts. To nevar atsaukt.
expense-inconsistent-amounts = Summas nesakrīt
expenses-empty = Nav izdevumu
expenses-show-more = Rādīt vairāk (atlikuši { $count })

expense-type-expense = Izdevums
expense-type-transfer = Pārskaitījums
expense-type-gain = Ieņēmums
expense-type-group = Veids
expense-paid-by = maksāja
expense-sent-by = nosūtīja

expense-name-required = Nosaukums ir obligāts.
expense-amount-not-positive = Summai jābūt lielākai par 0.
expense-amount-unclear = Neskaidra summa. Pārbaudi sarkano.
expense-no-payer = Izvēlies vismaz vienu maksātāju.
expense-no-debtor = Izvēlies vismaz vienu personu, kas ir parādā.
expense-invalid-date = Šis datums nav derīgs.
expense-payers-mismatch = Maksātāju summa ir { $sum }, kas nesakrīt ar izdevuma summu ({ $total }).
expense-debtors-mismatch = Parādnieku summa ir { $sum }, kas nesakrīt ar izdevuma summu ({ $total }).

participants-none = Neviens
participants-everyone = Visi ({ $count })
participants-some = { $count } no { $total }
participants-select-all = Atlasīt visus
participants-by-shares = Pēc daļām
split-amounts = Summas
participants-remaining = Atlicis { $amount }
participants-over-by = Par { $amount } vairāk
participants-who-paid = Kas maksāja?
participants-who-received = Kas saņēma?
participants-who-transfers = Kas pārskaita?
participants-who-receives = Kas saņem?
participants-for-whom = Kam?

stats-total-expenses = Kopējie izdevumi
stats-my-expenses = Mani izdevumi

tab-expenses = Izdevumi
tab-balance = Bilance
tab-reimbursements = Norēķini
balance-gets-back = Saņem atpakaļ
balance-owes = Ir parādā
balance-settled = Norēķinājušies
reimbursements-empty-title = Viss norēķināts!
reimbursements-empty-hint = Norēķinu ieteikumi parādās šeit, kad konti nav līdzsvarā
reimbursement-owes = { $debtor } ir parādā { $creditor }
reimbursement-record = Norēķināties
settlement-recorded = Norēķins reģistrēts.
reimbursement-pay-with = Maksāt
reimbursement-pay-shared-by-title = Kopīgoja { $name }
reimbursement-pay-check-recipient = Pirms sūtīšanas pārbaudi saņēmēja vārdu, ko rāda tava lietotne.
reimbursement-pay-title = Maksāt { $name }
reimbursements-mine-title = Tu esi parādā
reimbursements-others-title = Citas atmaksas
copy = Kopēt

user-selection-title = Kurš dalībnieks esi tu?
user-selection-hint = Izvēlies savu vārdu no saraksta.
user-selection-required = Lūdzu, izvēlies dalībnieku.
identity-claimed = Saistīts ar kontu
identity-claimed-by = { $name } konts
identity-taken-repick = Cits konts ir piesavinājies dalībnieku, kuru tu izmantoji. Lūdzu, izvēlies citu.
participant-gone-repick = Dalībnieks, kuru tu izmantoji, ir noņemts no šī projekta. Lūdzu, izvēlies citu.

edit-project-title = Rediģēt projektu
edit-project-new-badge = jauns
edit-project-deferred-new-members = jaunu dalībnieku pievienošana
edit-project-deferred-removals = dalībnieku noņemšana
edit-project-offline-deferred = Bezsaistē: { $items } tiks piemērots pēc pieslēgšanās.

export-failed = Eksports neizdevās: { $reason }

history-expense-added = Izdevums pievienots: { $name }
history-expense-edited = Izdevums rediģēts: { $name }
history-expense-deleted = Izdevums dzēsts: { $name }
move-expense = Pārvietot uz projektu
move-expense-title = Pārvietot uz…
move-current = Pašreizējais
move-converted = { $currency }, pārrēķināts pēc mēneša kursa
move-note-personal = Nākamajā solī izvēlēsies, kas samaksāja un par ko. Izdevums atstās sadaļu Mani izdevumi.
move-note-group = Izdevums atstās { $project } visiem dalībniekiem, un grupas bilance tiks pārrēķināta. Nākamajā solī izvēlēsies, kas samaksāja un par ko.
move-banner = No { $from } uz { $to }
move-submit = Pārvietot
move-done = Izdevums pārvietots uz { $project }
history-expense-moved = Izdevums pārvietots uz citu projektu: { $name }
personal-badge = Personīgi
move-members =
    { $count ->
        [zero] { $count } dalībnieku
        [one] { $count } dalībnieks
       *[other] { $count } dalībnieki
    }
history-project-edited = Projekts rediģēts: { $name }
history-name-changed = Nosaukums: „{ $from }” → „{ $to }”
history-description-added = Apraksts pievienots: „{ $value }”
history-description-removed = Apraksts noņemts: „{ $value }”
history-description-changed = Apraksts: „{ $from }” → „{ $to }”

### Sweep

field-amount = Summa
expense-name-placeholder = Restorāns, pārtika…
name-suggestions = Ieteikumi
expense-actions = Izdevuma darbības
expense-your-share = Tava daļa
expense-your-share-value = Tava daļa: { $amount } { $currency }
expense-share-percent = { $percent }%
expense-added-by = Pievienoja { $name }, { $date }
expense-inconsistent-detail = Summas nesakrīt: samaksāts { $paid }, parādā { $owed }, izdevumam { $total }. Rediģē izdevumu, lai to labotu.
missing-access-key = Trūkst piekļuves atslēgas. Atver šo projektu caur tā kopīgošanas saiti.
filter-all = Visi
filter-my-payments = Mani maksājumi
filter-my-debts = Ko esmu parādā
expense-filter-group = Filtrs
expenses-search = Meklēt izdevumus
expenses-no-match = Neviens izdevums neatbilst.
expenses-search-open = Meklēt
expenses-search-clear = Notīrīt meklēšanu
expenses-search-summary =
    { $count ->
        [zero] { $count } rezultātu
        [one] { $count } rezultāts
       *[other] { $count } rezultāti
    } · { $total } · visi mēneši
participants-shares-for = { $name } daļas
participants-amount-for = { $name } summa
participants-unfix = Atbloķēt summu personai { $name }
reimbursement-add = Pievienot norēķinu
project-forget = Noņemt no mana saraksta
project-history-title = Vēsture
history-kind-add = Pievienots
history-kind-delete = Dzēsts
history-kind-edit = Rediģēts
export = Eksportēt
export-json = Eksportēt JSON
export-csv = Eksportēt CSV
share-link = Kopīgot
copy-link = Kopēt saiti
in-app-browser = Turpini savā pārlūkprogrammā: šī lietotne var pazaudēt projektu.
copy-link-failed = Neizdevās nokopēt saiti
open-in-app = Atvērt lietotnē
not-found-title = Lapa nav atrasta
not-found-back = Atpakaļ uz projektiem

### Charts

charts-period = Periods
period-all = Viss
period-month = Mēnesis
period-3months = 3 mēn.
period-year = Gads
period-custom = Pielāgots
charts-tab-categories = Kategorijas
charts-tab-trends = Tendences
charts-total-spent = Kopā iztērēts
charts-avg-per-person = Vid. uz personu
charts-expense-count =
    { $count ->
        [zero] { $count } izdevumu
        [one] { $count } izdevums
       *[other] { $count } izdevumi
    }
charts-nothing-to-show = Nav ko rādīt
charts-my-share-skipped =
    { $count ->
        [zero] { $count } projektu nav ieskaitīti - nav izvēlēts dalībnieks vai to dati neielādējās.
        [one] { $count } projekts nav ieskaitīts - nav izvēlēts dalībnieks vai tā dati neielādējās.
       *[other] { $count } projekti nav ieskaitīti - nav izvēlēts dalībnieks vai to dati neielādējās.
    }

### Categories

category-food = Ēdiens
category-transport = Transports
category-accommodation = Naktsmītne
category-leisure = Atpūta
category-shopping = Iepirkšanās
category-services = Pakalpojumi
category-parties-gifts = Ballītes un dāvanas
category-other = Cits
categories-manage = Pārvaldīt kategorijas
categories-title = Kategorijas
categories-yours = Tavas kategorijas
categories-builtin = Noklusējuma
categories-add = Pievienot kategoriju
categories-in-parent = kategorijā { $parent }
categories-renamed-from = pārdēvēta · sākotnēji { $name }
categories-hidden-hint = paslēpta · tās izdevumi nonāk kategorijā { $other }
categories-always-shown = vienmēr redzama
categories-hidden = Paslēpta
categories-new = Jauna kategorija
categories-edit = Rediģēt kategoriju
categories-parent = Tiek skaitīta kategorijā
categories-parent-hint = Visu tavu projektu statistikā { $name } tiek skaitīta kategorijā { $parent }.
categories-create = Izveidot
categories-hide = Paslēpt šo kategoriju
categories-hide-hint = Tās izdevumi visiem dalībniekiem tiek rādīti kategorijā { $other }.
categories-delete-title = Dzēst “{ $name }”?
categories-delete-body = Attiecīgie izdevumi ({ $count }) atgriežas kategorijā { $parent }. Neviens izdevums netiek dzēsts.
categories-delete-body-unknown = Tās izdevumi atgriežas kategorijā { $parent }. Neviens izdevums netiek dzēsts.
categories-delete-warning = Kategorija pazūd visiem projekta dalībniekiem.
categories-summary-created = Izveidotas: { $count }
categories-summary-renamed = Pārdēvētas: { $count }
categories-summary-hidden = Paslēptas: { $count }
categories-summary-default = Nav pašu kategoriju
categories-offline = Kategorijas var pārvaldīt tikai tiešsaistē. Pievienojies un mēģini vēlreiz.
categories-error-too-many = Projektam var būt ne vairāk kā 20 savas kategorijas.
categories-error-full = Šis projekts ir sasniedzis kategoriju limitu.
categories-error-name = Piešķir kategorijai nosaukumu.
categories-error-missing = Šī kategorija pa to laiku ir mainījusies. Aizver un mēģini vēlreiz.
history-category-created = Izveidota kategorija: { $name }
history-category-edited = Rediģēta kategorija: { $name }
history-category-deleted = Dzēsta kategorija: { $name }
default-shares-title = Noklusējuma sadalījums
default-shares-caption = Noklusējuma daļas, pievienojot izdevumu
default-shares-less = Par vienu daļu mazāk { $name }
default-shares-more = Par vienu daļu vairāk { $name }
default-shares-count =
    { $count ->
        [zero] { $count } daļu
        [one] { $count } daļa
       *[other] { $count } daļas
    }
charts-project = Projekts
charts-all-projects = Visi projekti
charts-date-from = No
charts-date-to = Līdz
charts-total = Kopā
charts-tab-people = Personas
charts-tab-projects = Projekti
charts-scope = Kā tēriņi
charts-scope-group = Grupa
charts-scope-me = Es
charts-currency = Valūta
charts-my-share = Mana daļa
charts-share-of-total = { $pct }% no { $total }
charts-i-paid = Es samaksāju
charts-paid-more = Par { $amount } vairāk nekā mana daļa
charts-paid-less = Par { $amount } mazāk nekā mana daļa
charts-paid-even = Tieši mana daļa
charts-part-title = Tava daļa katrā kategorijā
charts-part-desc = Pelēks ir grupas tēriņš, krāsa – tavs patēriņš.
charts-breakdown-title = Sadalījums pa kategorijām
charts-breakdown-desc = Pieskaries sektoram vai rindai, lai redzētu tēriņus.
charts-of-total = { $amount } no { $total }
charts-show-all = Rādīt visu ({ $count })
charts-show-less = Rādīt mazāk
charts-spend-title = Tēriņi laika gaitā
charts-group-by = Grupēt pēc
bucket-day = Diena
bucket-week = Nedēļa
bucket-month = Mēnesis
charts-avg = vid.
charts-cat-title-day = { $category }, dienu pa dienai
charts-cat-title-week = { $category }, nedēļu pa nedēļai
charts-cat-title-month = { $category }, mēnesi pa mēnesim
charts-cat-desc = Izvēlies kategoriju, lai sekotu tai laika gaitā.
charts-running-title = Kopsumma
charts-running-desc = Kopš { $date }.
charts-avg-per-day = { $amount } / dienā vidēji
charts-avg-per-week = { $amount } / nedēļā vidēji
charts-avg-per-month = { $amount } / mēnesī vidēji
charts-people-title = Kas nesa grupu
charts-people-desc = Ko katrs samaksāja, blakus tam, ko patērēja.
charts-paid = Samaksāts
charts-fair-share = Taisnīga daļa
charts-you = (tu)
charts-net-more = samaksāja vairāk
charts-net-less = samaksāja mazāk
charts-balance-title = Tava bilance laika gaitā
charts-balance-desc = Virs līnijas grupa ir parādā tev. Zem tās tu esi parādā grupai.
charts-owed = Tev ir parādā
charts-owe = Tu esi parādā
charts-projects-title = Tava daļa pa projektiem
charts-projects-desc = Summas tiek turētas pa valūtām.
history-empty = Nav notikumu
history-by = { $name }
not-found-hint = Šī lapa nepastāv vai ir pārvietota.
payers-title-paid-by = Maksāja
payers-title-sender = Sūtītājs
payers-title-received-by = Saņēma
gain-rule-notice = Turpmāk tas, kurš saņem ieņēmumu, ir parādā pārējiem viņu daļu. Šīs grupas atlikumi ir mainījušies, un nokārtotā grupā atkal var parādīties parādi: nokārto tos ar pārskaitījumu.
gain-rule-notice-dismiss = Sapratu
debtors-title-debtors = Parādā
debtors-title-recipients = Saņēmēji
debtors-title-beneficiaries = Labuma guvēji
debtors-title-for = Kam
debtors-title-recipient = Saņēmējs
expense-split-between = sadalīts starp { $count }
expense-people =
    { $count ->
        [zero] { $count } personu
        [one] { $count } persona
       *[other] { $count } personas
    }

### Welcome

welcome-title = Tava uzskaite nav neviena cita darīšana.
welcome-subtitle = Dali izdevumus ar draugiem.
welcome-note = Bez maksas. Konts nav vajadzīgs. Bez reklāmām.
welcome-link-title = Viena saite, un visi piedalās.
welcome-link-body = Nevienam nav jāveido konts.
welcome-link-account = Konts? Nekad nav obligāts. Tas ļauj atrast tavus projektus citā ierīcē, uzaicināt draugus no lietotnes un kopīgot tavus maksājumu datus.
welcome-demo-project = Nedēļas nogale Lionā
welcome-private-title = Neviens nevar lasīt tavus rēķinus. Pat ne mēs.
welcome-private-body = Vārdi, summas, projekti: viss tiek šifrēts tavā ierīcē. Atslēga ir tikai tev.
welcome-private-names = Vārdi
welcome-private-amounts = Summas
welcome-private-projects = Projekti
welcome-scan-title = Nofotografē čeku.
welcome-scan-body = Summa, datums un kategorija aizpildās paši. Viss notiek tavā tālrunī. Foto netiek saglabāts.
welcome-eu-title = 100 % eiropeisks
welcome-no-ads = Bez reklāmām
welcome-no-trackers = Bez izsekotājiem
welcome-step = { $current }. solis no { $total }
welcome-next = Tālāk
welcome-skip = Izlaist
welcome-start = Sākt
welcome-how-it-works = Kā tieši tas darbojas?

### Help

help-intro = Bieži uzdots jautājums? Pieskaries, lai izvērstu atbildi.
help-create-project-q = Kā izveidot projektu?
help-create-project-a = Sākuma ekrānā pieskaries pogai + apakšā. Dod projektam nosaukumu, izvēlies valūtu, un gatavs.
help-add-participants-q = Kā pievienot dalībniekus?
help-add-participants-a = Atver projektu un pievieno dalībniekus no dalībnieku saraksta. Katrs dalībnieks var maksāt par izdevumu vai būt par to parādā.
help-share-project-q = Kā kopīgot projektu?
help-share-project-a = Kopīgo projekta URL (to, kas adreses joslā). Ikviens ar saiti var skatīt un rediģēt projektu.
help-add-expense-q = Kā pievienot izdevumu?
help-add-expense-a = Projektā pieskaries +, ievadi summu, norādi, kas maksāja un starp ko sadalīt. Vari arī izvēlēties citu datumu, nevis šodienu.
help-types-q = Kāda ir atšķirība starp izdevumu, pārskaitījumu un ieņēmumu?
help-types-expense = - pirkums, ko veica viena persona un kas sadalīts starp vairākām.
help-types-transfer = - atmaksa no vienas personas otrai, bez sadalīšanas.
help-types-gain = - saņemta nauda (atmaksa, dāvana), kas pieder vairākām personām: kas to saņēma, ir parādā pārējiem viņu daļu.
help-gain-filter-q = Kur filtros atrast ieņēmumu?
help-gain-filter-a = Ieņēmums, ko saņēmi tu, ir sadaļā “Ko esmu parādā”: tu esi parādā pārējiem viņu daļu. Ieņēmums, kurā tev ir daļa, ir sadaļā “Mani maksājumi”.
help-past-date-q = Vai varu datēt izdevumu pagātnē?
help-past-date-a = Jā, datuma lauks ir brīvs. Ieraksta izveides laiks tiek glabāts atsevišķi.
help-who-owes-q = Kā Counted aprēķina, kurš kam ir parādā?
help-who-owes-a = Counted aprēķina katra dalībnieka neto bilanci (cik samaksāja mīnus cik ir parādā), tad piedāvā īsāko pārskaitījumu virkni, kas norēķina visus.
help-minimal-transfers-q = Kāpēc ieteikto pārskaitījumu skaits ir minimāls?
help-minimal-transfers-a = Algoritms vispirms savieno bilances, kas precīzi izlīdzinās, tad apstrādā pārējās no lielākā kreditora līdz lielākajam parādniekam. Rezultāts: mazāk pārskaitījumu, lai visu norēķinātu.
help-import-tricount-q = Kā importēt projektu no Tricount?
help-import-tricount-a = Sākuma ekrānā pieskaries pogai „+” apakšā un tad
help-import-tricount-b = Ielīmē importējamā Tricount kopīgošanas saiti.
help-import-json-q = Kā importēt izdevumus no citas lietotnes vai izklājlapas?
help-import-json-a = Counted nolasa JSON failu savā importa formātā, un MI asistents to var uzrakstīt gandrīz no jebkā. Pieskaries „+”, tad „Importēt projektu” un „Kopēt uzvedni MI asistentam” vai izvēlies failu, kas tev jau ir.
help-encryption-q = Vai mani dati ir šifrēti?
help-encryption-a = Jā. Counted apvieno divas garantijas:
help-encryption-e2ee-term = Pilnīga šifrēšana
help-encryption-e2ee-def = - viss starp tevi un serveri ceļo šifrēts.
help-encryption-zero-term = Nulles piekļuve
help-encryption-zero-def = - tu šifrē datus pirms nosūtīšanas, un serveris glabā tikai šifrētu tekstu. Mums nav iespējas to izlasīt.
help-encryption-see = Sīkāk skati
help-forgot-password-q = Kas notiks, ja aizmirsīšu paroli?
help-forgot-password-warning = Neviens to nevar atgūt tavā vietā.
help-forgot-password-a = Tava parole aizsargā tavas šifrēšanas atslēgas, un tā mums nekad netiek nosūtīta: neviens - arī mēs ne - nevar atšifrēt tavus projektus tavā vietā. Glabā to drošībā, ideāli paroļu pārvaldniekā.
help-forgot-password-recovery = Ar atkopšanas atslēgu no Iestatījumiem tu izvēlies jaunu paroli un atgūsti visu. Bez atkopšanas atslēgas aizmirsta parole izdzēš tavas preferences, maksājumu datus un draugu kodus.
help-archive-delete-q = Kā arhivēt vai dzēst projektu?
help-archive-delete-a = Projekta ekrānā atver izvēlni un izvēlies
help-archive-delete-b = lai to paslēptu, bet saglabātu. Projekts tiek neatgriezeniski dzēsts, kad to pamet pēdējais dalībnieks.
help-delete-account-q = Kā dzēst savu kontu?
help-delete-account-a = Atver Iestatījumus un izmanto „Dzēst manu kontu”. Tas notiek tūlītēji un nav atsaucams.
help-contact = Cits jautājums? Raksti mums uz

# Receipt scanning (mobile only)
expense-scan = Skenēt čeku
scan-in-progress = Nolasa čeku…
scan-error-capture = Neizdevās uzņemt fotoattēlu. Mēģini vēlreiz vai ievadi izdevumu manuāli.
scan-error-unreadable = Šajā čekā nav nekā salasāma. Ievadi izdevumu manuāli.
scan-check-amount = Pārbaudi kopsummu - tā nebija skaidri nodrukāta.
scan-take-photo = Uzņemt fotoattēlu
scan-choose-photo = Izvēlēties fotoattēlu
expense-converted-from = Samaksāts { $amount } { $from } · 1 { $from } = { $rate } { $to }
project-currency = Valūta
project-currency-locked = Valūta tiek noteikta, izveidojot projektu.
currency-search = Meklēt valūtu

update-required-title = Nepieciešams atjauninājums
update-required-body = Šī Counted versija ir pārāk veca, lai sazinātos ar serveri. Atjaunini to, lai turpinātu lietot lietotni.
update-required-button = Atjaunināt

notifications-label = Paziņojumi
notifications-title = Paziņojumi
notifications-empty = Nekā jauna
notifications-reminder = Tu esi parādā { $amount } projektā { $project }

friends-title = Draugi
friends-signedout-title = Uzaicini draugus bez saites
friends-add-title = Pievienot draugu
friends-add-from-project = Pievienot kā draugu
friends-status-friend = Draugi
friends-status-sent = Nosūtīts
friends-request-sent = Pieprasījums nosūtīts
friends-no-account-key = Piesakies vēlreiz, lai pārvaldītu draugus šajā ierīcē.
friends-incoming-title = Pieprasījumi
friends-accept = Pieņemt
friends-decline = Noraidīt
friends-list-title = Mani draugi
friends-remove = Noņemt
friends-remove-confirm-title = Noņemt draugu
friends-remove-confirm-message = { $email } vairs nebūs starp taviem draugiem, un tu – starp viņa. Jebkurš no jums vēlāk var nosūtīt jaunu pieprasījumu.
friends-no-key = Vēl nav gatavs
friends-key-mismatch = Serveris tavam kontam nosūtīja publisko atslēgu, kas neatbilst tavai privātajai atslēgai. Tavs drošības kods ir paslēpts, un ielūgumi šajā ierīcē ir izslēgti: varbūt kāds manipulē ar serveri.
keypair-mismatch = Atslēgas, ko serveris nosūtīja tavam kontam, nesakrīt ar šīs ierīces atslēgām. Ielūgumi un atslēgu maiņa šeit ir izslēgti, kamēr tās nesakritīs: kāds, iespējams, manipulē ar serveri.
friends-outgoing-title = Nosūtītie
friends-notify = Paziņot ar ziņu
friends-notify-message = Pāreju uz Counted mūsu kopīgajiem izdevumiem. Bezmaksas reģistrācija vietnē https://counted.fr ar adresi { $email }: tur gaida mans drauga pieprasījums.
friends-notify-copied = Ziņa nokopēta
friends-notify-copy-failed = Neizdevās nokopēt ziņu
guests-hint-later = Vēlāk
invite-friends-title = Uzaicināt draugus
invite-friends-hint = Projekta atslēga tiek šifrēta katram draugam šajā ierīcē. Serveris to nekad neredz.
invite-friends-empty = Vēl nav draugu, ko uzaicināt.
invite-friends-button = Uzaicināt
invite-sent = { $count ->
    [zero] Nosūtīti { $count } uzaicinājumu
    [one] Uzaicinājums nosūtīts
   *[other] Nosūtīti { $count } uzaicinājumi
}
invitation-badge = Uzaicinājums
invitation-to = Pievienoties „{ $name }”
invitation-to-unnamed = Pievienoties projektam
invitation-unreadable = Šo uzaicinājumu nevar atvērt šajā ierīcē
invitation-from = No { $email }
invitation-accept = Pievienoties
invitation-decline = Noraidīt

# Participants in the create and edit modals, and the "who are you?" picker - see
# docs/plans/friends.md §11.
participants-you-badge = Tu
participants-others = Citi dalībnieki
participants-removed = Noņemtie
participant-restore = Atjaunot
participants-duplicate = „{ $name }” jau ir sarakstā.
participants-input-label = Pievienot draugu vai ierakstīt vārdu
participants-input-placeholder = Draugs vai jebkurš vārds
participants-suggest-friend = Draugs · pievienosies kā „{ $name }”, saņems ielūgumu
participants-suggest-not-ready = Draugs · vēl nav gatavs
participants-suggest-guest = Pievienot „{ $text }”
participants-suggest-guest-sub = Viesis
participants-friends = Tavi draugi
participants-all-friends = Visi draugi
participants-invite-badge = Uzaicināt
participants-guest-badge = Viesis
participants-rename = Pārdēvēt: { $name }
participants-remove = Noņemt: { $name }
participants-rename-label = Jauns vārds
participants-rename-save = Saglabāt vārdu
participants-rename-hint = Vārds, ko šajā projektā redz visi. Ielūgums joprojām tiks nosūtīts uz { $email }.
participants-invited-badge = Uzaicināts
participants-invited-sub = { $email } · vēl nav pieņemts
participants-invited-pending = Ielūgums vēl nav pieņemts
participants-unlinked = Nav saistīts ar kontu
add-project-create-invite = Izveidot un uzaicināt: { $count }
edit-project-save-invite = Saglabāt un uzaicināt: { $count }
edit-project-you-are = Šajā projektā tu esi { $name }
edit-project-no-identity = Tu vēl neesi izvēlējies, kas tu esi
edit-project-switch = Mainīt
edit-project-choose = Izvēlēties
invite-failed = Šos ielūgumus neizdevās nosūtīt: { $emails }
invite-waiting = Šiem draugiem vienreiz jāatver Counted, pirms viņus var uzaicināt: { $emails }
key-offer-title = Atvērt { $name }?
key-offer-body = Tu saņēmi jaunu piekļuvi šim projektam. Pieņem to, ja tā nāk no cilvēka, kuru pazīsti.
key-offer-use = Atvērt
invite-again = Uzaicināt vēlreiz
friend-picker-title = Pievienot draugus
user-selection-invited-hint = { $email } tevi uzaicināja uz „{ $project }”.
user-selection-suggested = Ieteikts
user-selection-suggested-sub = { $email } tevi pievienoja ar šo vārdu
user-selection-confirm-as = Es esmu { $name }
user-selection-missing = Tava vārda šeit nav? Palūdz dalībniekam tevi pievienot projekta iestatījumos.

## Regulārie izdevumi

repeat-label = Atkārtot
repeat-none = Neatkārtojas
repeat-weekly = Katru nedēļu
repeat-biweekly = Ik pēc 2 nedēļām
repeat-monthly = Katru mēnesi
repeat-quarterly = Ik pēc 3 mēnešiem
repeat-yearly = Katru gadu
repeat-every-weeks = Ik pēc { $count } ned.
repeat-every-months = Ik pēc { $count } mēn.
repeat-every-years = Ik pēc { $count } g.
repeat-custom = Pielāgots…
repeat-every = Ik pēc
repeat-unit-weeks = ned.
repeat-unit-months = mēn.
repeat-unit-years = g.
repeat-on-weekday = diena: { $weekday }
repeat-on-day = mēneša { $day }. datumā
repeat-on-day-month = { $day }. { $month }
repeat-month-end = Īsākos mēnešos tas iekrīt pēdējā dienā.
repeat-ends = Beidzas
repeat-ends-never = Nekad
repeat-ends-on = Datumā
repeat-ends-after = Pēc
repeat-fewer = Mazāk
repeat-more = Vairāk
repeat-last-on = pēdējais { $date }
repeat-variable = Summa katru reizi mainās
repeat-variable-hint = Katrs tiek pievienots ar pēdējo summu un atzīmēts “jāapstiprina”.
repeat-done = Gatavs
repeat-no-end = Bez beigām
repeat-until = Līdz { $date }
repeat-occurrences = Reižu skaits: { $count }
repeat-offline = Nepieciešams savienojums. Pašu izdevumu tomēr var pievienot.
repeat-foreign = Atkārtojas kā { $amount } { $currency }, vienreiz pārrēķināts pēc šodienas kursa. Tu saņemsi brīdinājumu, ja kurss mainīsies vairāk nekā par 5 %.
repeat-backfill = Sākas pagātnē. Tagad pievienotie izdevumi: { $count }.
add-and-repeat = Pievienot un atkārtot
weekday-1 = pirmdiena
weekday-2 = otrdiena
weekday-3 = trešdiena
weekday-4 = ceturtdiena
weekday-5 = piektdiena
weekday-6 = sestdiena
weekday-7 = svētdiena
recurring-title = Regulārie izdevumi
recurring-strip = Regulārie izdevumi: { $count }
recurring-next = Nākamais: { $name }, { $date }
recurring-to-confirm = Jāapstiprina: { $count }
recurring-per-month = Mēnesī, aptuveni
recurring-your-share = Tava daļa
recurring-active = Aktīvie
recurring-paused = Apturētie
recurring-finished = Beigušies
recurring-paid-by = maksā { $name }
recurring-next-on = Nākamais { $date }
recurring-progress = { $done } no { $total }
recurring-rate-badge = Kurss mainījies par { $percent } %
recurring-empty = Vēl nekas neatkārtojas. Pievienojot izdevumu, izvēlies “Atkārtot”: īre, abonementi, rēķini.
recurring-next-ones = Nākamie
recurring-added-so-far = Līdz šim pievienoti
recurring-set-up-by = Izveidoja
recurring-pause = Apturēt
recurring-resume = Atsākt
recurring-stop = Beigt atkārtošanu
recurring-stop-title = Beigt “{ $name }”?
recurring-stop-message = Tas vairs neatkārtosies. Jau pievienotie izdevumi paliek.
recurring-resume-title = Atsākt “{ $name }”?
recurring-resume-message = Nākamais { $date }. Pauzes laikā izlaistie datumi netiek pievienoti.
recurring-edit-title = Rediģēt regulāro izdevumu
recurring-edit-banner = Izmaiņas stājas spēkā no { $date }. Jau pievienotie izdevumi paliek nemainīti.
recurring-next-on-label = Nākamais
recurring-next-too-early = Nākamajam datumam jābūt pēc pēdējā jau pievienotā izdevuma.
recurring-use-stop = Lai to beigtu, izmanto “Beigt atkārtošanu” pie regulārā izdevuma.
recurring-drift = { $currency } kurss kopš izveides mainījies par { $percent } %. Katrs joprojām tiek pievienots kā { $amount } { $project_currency } (1 { $currency } = { $rate }). Pēc šodienas kursa tas būtu { $today_amount } { $project_currency }.
recurring-use-rate = Izmantot šodienas kursu
recurring-keep = Paturēt { $amount } { $currency }
recurring-added = Pievienoti regulārie izdevumi: { $count }
recurring-blocks-removal = { $name } vēl nevar noņemt: iekļauts { $rules }. Izņem { $name } no tiem vai beidz tos, tad saglabā vēlreiz.
history-recurring-added = Pievienots automātiski: { $name } ({ $date })
history-recurring-created = Periodisks izdevums izveidots: { $name }
history-recurring-edited = Periodisks izdevums rediģēts: { $name }
history-recurring-paused = Periodisks izdevums apturēts: { $name }
history-recurring-resumed = Periodisks izdevums atsākts: { $name }
history-recurring-stopped = Periodisks izdevums beigts: { $name }
occurrence-recurring = Regulārs izdevums
occurrence-auto = Pievienots automātiski no regulārā izdevuma.
occurrence-auto-next = Pievienots automātiski no regulārā izdevuma. Nākamais { $date }.
occurrence-auto-stopped = Pievienots automātiski no regulārā izdevuma, kas pa to laiku beigts.
occurrence-manage = Pārvaldīt
estimate-badge = Jāapstiprina
planned-badge = Plānots
catch-up-add = Pievienot: { $day }
evening-reminder-offer = Atgādinājums plkst. { $time }?
evening-reminder-no = Nē, paldies
evening-reminder-yes = Jā
evening-reminder-title = Vakara atgādinājums
evening-reminder-time = Atgādinājuma laiks
evening-reminder-text = Vai šodien bija kāds tēriņš?
category-parts-title = Vairākas kategorijas
category-parts-single = Tikai viena
category-parts-add = Kategorija
category-parts-too-much = Kategoriju summa sasniedz vai pārsniedz visu summu.
category-parts-row = { $category } · { $count } kategorijas
wallets-title = Kartes un konti
wallets-unspecified = Nav norādīts
wallets-groups = Grupas
wallets-error-too-many = Ne vairāk kā astoņi: vispirms kādu arhivē.
wallet-sheet-title = Karte vai konts
wallet-deferred = Atlikts norēķins
wallet-debit-day = Noraksta dienā
wallet-debit-on = Tiks norakstīts { $day }. { $month }
wallet-paid-with = Samaksāts ar
wallet-archive = Arhivēt
wallets-offline = Kartes un kontus var pārvaldīt tikai tiešsaistē. Pievienojies un mēģini vēlreiz.
wallets-error-name = Piešķir nosaukumu.
wallets-error-missing = Pa to laiku tas ir mainījies. Aizver un mēģini vēlreiz.
history-wallet-added = Pievienota karte vai konts: { $name }
history-wallet-edited = Rediģēta karte vai konts: { $name }
history-wallet-archived = Arhivēta karte vai konts: { $name }
expense-pending = Gaida
estimate-title = Summa jāapstiprina.
estimate-body = Pievienots ar iepriekšējo summu. Ievadi īsto, kad to uzzināsi.
estimate-confirm = Apstiprināt summu
apply-to = Piemērot
apply-this-only = Tikai šim izdevumam
apply-and-next = Šim un nākamajiem
apply-and-next-hint = Regulārais izdevums mainās no { $date }
apply-rule-failed = Izdevums saglabāts, bet regulārais izdevums netika mainīts.
occurrence-delete-message = “{ $name }” no { $date } tiks neatgriezeniski dzēsts. Atkārtošana turpinās, un šis datums neatgriezīsies.
occurrence-delete-one = Dzēst tikai šo
occurrence-delete-stop = Dzēst un beigt atkārtošanu
error-recurring-clock = Šīs ierīces pulkstenis steidzas. Pārbaudi datumu un laiku.
error-recurring-not-found = Šis regulārais izdevums vairs neeksistē.
error-recurring-stale = Kāds pa to laiku mainīja šo regulāro izdevumu. Tas ir ielādēts no jauna: pārbaudi un saglabā vēlreiz.
error-too-many-recurring = Šim projektam jau ir 50 regulāri izdevumi. Beidz kādu nevajadzīgu, lai pievienotu jaunu.
error-user-in-recurring = Šis dalībnieks ir iekļauts regulārajā izdevumā. Vispirms izņem viņu no tā vai beidz izdevumu.

home-owed-to-you = Tev parādā
home-you-owe = Tu esi parādā
home-details-show = Rādīt sīkāk
home-details-hide = Paslēpt sīkāk
home-all-settled = Viss nokārtots
home-pay = Maksāt
home-remind = Atgādināt
home-remind-message = Neliels atgādinājums: projektā { $project } vēl ir nenokārtotas atmaksas.
home-remind-sent = Atgādinājums nosūtīts
home-row-owed = tev parādā
home-row-owe = tu esi parādā
home-row-settled = Nokārtots
home-row-quits = Tev viss nokārtots
home-row-pending =
    { $count ->
        [zero] { $count } gaidošu atmaksu
        [one] { $count } gaidoša atmaksa
       *[other] { $count } gaidošas atmaksas
    }
home-totals-partial = Bez projektiem bez valūtas kursa
error-account-key-changed = Tava konta atslēga tika mainīta citā ierīcē. Pieslēdzies vēlreiz, lai turpinātu.
settings-security = Drošība
settings-change-password-hint = Tavi projekti un dati paliek nemainīti. Tavas citas ierīces tiek atslēgtas.
change-password-title = Maini savu paroli
change-password-current = Pašreizējā parole
change-password-new = Jaunā parole
change-password-confirm = Apstiprini jauno paroli
change-password-mismatch = Abas jaunās paroles nesakrīt.
change-password-submit = Mainīt paroli
change-password-submitting = Maina…
change-password-done = Parole nomainīta. Tavas citas ierīces tika atslēgtas.
error-rotation-incomplete = Tavs konts tikmēr mainījās. Mēģini vēlreiz.
error-key-lifecycle-unavailable = Vēl nav pieejams: vispirms visiem vajag jaunāko lietotnes versiju.
compromised-title = Mainīt paroli un atslēgas
compromised-body = Tava parole un konta atslēgas tiek aizstātas, un visas citas ierīces tiek atslēgtas. Tavi draugi redzēs, ka tavs drošības kods mainās: salīdzini to ar viņiem vēlreiz.
compromised-switch = Mana parole, iespējams, ir kompromitēta
compromised-switch-hint = Aizstāj arī tava konta atslēgas.
compromised-recovery-note = Tu saņemsi jaunu atkopšanas atslēgu.
compromised-submit = Aizstāt paroli un atslēgas
compromised-done = Parole un konta atslēgas aizstātas. Palūdz draugiem salīdzināt tavu jauno drošības kodu.
friends-code-matches = Kods sakrīt
friends-code-trusted = Kods apstiprināts.
settings-recovery-key = Atkopšanas atslēga
settings-recovery-key-pending = Jauna atslēga to aizstās { $when }. Tas nebiji tu? Atcel ar savu pašreizējo atslēgu.
settings-recovery-key-pending-new = Tava jaunā atslēga stājas spēkā { $when }.
recovery-key-cancel-replacement = Atcelt jauno atslēgu
recovery-key-title = Tava atkopšanas atslēga
recovery-key-body = Pieraksti to vai saglabā vietā, kur tikai tu vari piekļūt. Counted to nevar parādīt vēlreiz vai atgūt tavā vietā.
recovery-key-copy = Kopēt
recovery-key-copied = Nokopēta
recovery-key-save = Saglabāt kā failu
recovery-key-print = Drukāt
recovery-key-next = Turpināt
recovery-key-confirm-last = Lai pārbaudītu, vai atslēgu nokopēji pareizi, ievadi tās pēdējās 4 rakstzīmes.
recovery-key-confirm-mismatch = Rakstzīmes nesakrīt. Pārbaudi tās un mēģini vēlreiz.
recovery-key-password-body = Ievadi paroli, lai saglabātu atslēgu savā kontā.
recovery-key-submit = Saglabāt atslēgu
recovery-key-done = Atkopšanas atslēga saglabāta.
recovery-key-replacement-done = Jaunā atslēga saglabāta. Tā aizstās pašreizējo pēc 72 stundām; līdz tam pašreizējā joprojām darbojas.
recovery-key-field = Atkopšanas atslēga
recovery-key-file-intro = Counted atkopšanas atslēga
recovery-key-cancel-done = Jaunā atslēga ir atcelta.
recovery-check-body = Ieraksti vai ielīmē savu atkopšanas atslēgu vienu reizi.
recovery-check-open-file = Atvērt failu
recovery-check-done = Gatavs
compromised-new-key = Saglabā jauno atkopšanas atslēgu tagad: tā aizstāj veco.
pending-reset-title = Pieprasīta atiestatīšana
pending-reset-body = Tā stāsies spēkā { $when }. Tas nebiji tu? Atcel ar savu paroli.
pending-reset-cancel = Atcelt atiestatīšanu
pending-reset-cancelled = Atiestatīšana ir atcelta.
undelivered-notice-title = Drošības e-pasts nav nosūtīts
undelivered-password-changed = Tava parole tika nomainīta
undelivered-recovery-key-set = Atkopšanas atslēga izveidota
undelivered-recovery-key-replacement = Pieprasīta jauna atkopšanas atslēga
undelivered-reset-requested = Pieprasīta konta atiestatīšana
undelivered-reset-cancelled = Atiestatīšana atcelta
undelivered-account-recovered = Konts atkopts
undelivered-reset-undone = Atiestatīšana atsaukta
undelivered-account-disabled = Konts atspējots
login-forgot = Aizmirsi paroli?
forgot-title = Aizmirsta parole
forgot-body = Ievadi savu e-pastu. Ja tam ir konts, nosūtīsim saiti jaunas paroles izvēlei.
forgot-submit = Nosūtīt saiti
forgot-sent = Ja šai adresei ir konts, saite ir ceļā. Tā beigsies pēc 24 stundām.
reset-title = Atgūsti savu kontu
reset-with-key-body = Ievadi atkopšanas atslēgu un jaunu paroli: viss atgriezīsies kā bija.
reset-submit-key = Atgūt manu kontu
reset-no-key = Man nav atkopšanas atslēgas
reset-without-key-title = Atiestatīt bez atkopšanas atslēgas
reset-without-key-body = Tavs konts sāksies no jauna ar jaunu paroli pēc 72 stundām. Projekti atgriezīsies no tavām ierīcēm un koplietošanas saitēm; iestatījumi, maksājumu dati un draugu kodi ne. Līdz tam pašreizējā parole darbojas un var atcelt atiestatīšanu.
reset-name = Tavs vārds
reset-submit-request = Atiestatīt manu kontu
reset-requested = Gatavs. Jaunā parole darbosies no { $when }. Līdz tam pašreizējā parole darbojas un var to atcelt.
reset-pending-already = Atiestatīšana jau gaida līdz { $when }. Jauns pieprasījums sāk 72 stundas no jauna.
recovered-done = Tavs konts ir atgūts. Citas ierīces tika atslēgtas.
session-ended = Sesija ir beigusies. Pieslēdzies vēlreiz: tavi projekti joprojām ir šeit.
login-reset-undoable = Šo paroli pēdējo 30 dienu laikā aizstāja atiestatīšana. Ja tu to nepieprasīji, atsauc to: konts atgriezīsies kā bija.
login-undo-reset = Atsaukt atiestatīšanu
reset-undone = Atiestatīšana atsaukta. Tavs konts ir kā agrāk.
error-reset-pending = Jaunā parole darbosies, kad atiestatīšana stāsies spēkā, 72 stundas pēc pieprasījuma.
error-reset-blocks-key-change = Šī konta atiestatīšana gaida. Šīs izmaiņas atkal darbosies, kad atiestatīšana stāsies spēkā vai tiks atcelta.
error-account-disabled = Šis konts tika dzēsts drīz pēc atiestatīšanas un gaida izdzēšanu. Iepriekšējā parole joprojām var atsaukt atiestatīšanu.
error-deletion-held = Gaida atiestatīšana vai atslēgas maiņa. Lai dzēstu tagad, ievadi atkopšanas atslēgu, kas tev bija pirms tam.
error-recovery-key-invalid = Šī atkopšanas atslēga neatver šo kontu.
error-recovery-key-held = Šī jaunā atslēga vēl nav aktīva.
error-project-key-required = Šim projektam vajag tā atslēgu. Atver to vēlreiz no koplietošanas saites.
names-or = { $first } vai { $last }
participants-admin-badge = Admins
edit-project-succession = Ja projektā nepaliek neviena admina, šo lomu pārņem persona ar kontu, kura projektā ir visilgāk.
member-sheet-account = Dalībnieks ar kontu
member-actions = Darbības: { $name }
member-make-admin = Piešķirt admina lomu
member-make-admin-hint = Varēs mainīt projekta atslēgu un kādu izņemt.
member-made-admin = { $name } tagad ir admina loma.
group-security = Projekta drošība
group-security-admin = Projekta drošība · tev ir admina loma
group-rotate = Mainīt projekta atslēgu
group-rotate-hint = Ja projekta saite ir nonākusi svešās rokās: vecās saites turētāji zaudēs piekļuvi projektam.
group-remove = Izņemt kādu no projekta
group-remove-hint = Atņem piekļuvi un vienlaikus maina atslēgu.
group-admins-only = Tikai adminiem.
group-admins-only-account = Tikai adminiem, kuriem ir konts.
group-ask-admin = Pajautā projekta adminam: { $names }.
group-ask-admins = Pajautā projekta adminiem: { $names }.
group-ask-an-admin = Pajautā kādam projekta adminam.
group-with-account = Ar kontu
group-free = Bez maksas
group-sign-in-hint = Projekta admins ({ $names }) pēc tam varēs tev piešķirt šo lomu.
group-sign-in-hint-any = Projekta admins pēc tam varēs tev piešķirt šo lomu.
group-no-admin = Šim projektam nav admina, tāpēc tā atslēgu nevar mainīt.
group-hide = Paslēpt kādu
group-hide-hint = Paslēpj viņu sarakstos, neatņemot piekļuvi: saite un atslēga joprojām darbojas.
group-recreate-hint = Šim projektam nav admina. Lai kādu izņemtu, izveido jaunu projektu.
group-recreate = Izveidot jaunu projektu
group-no-admin-yet = Šim projektam vēl nav admina.
group-creator-hint = Admina lomu šajā projektā vari saņemt tikai tu, izveidojot kontu.
group-creator-elsewhere-hint = Admina lomu var saņemt tikai persona, kas izveidoja projektu, izveidojot kontu. Citādi izveido jaunu projektu, lai kādu izņemtu.
member-revoke-admin = Atņemt admina lomu
member-revoke-admin-hint = Vairs nevarēs mainīt projekta atslēgu, ne arī kādu izņemt.
member-revoked-admin = { $name } vairs nav admina lomas.
member-step-down = Atteikties no admina lomas
member-step-down-hint = Tu vairs nevarēsi mainīt projekta atslēgu, ne arī kādu izņemt.
member-stepped-down = Tev vairs nav admina lomas.
member-remove = Izņemt no projekta
member-remove-hint = Maina projekta atslēgu: { $name } vairs nevarēs lasīt neko jaunu.
member-hide = Paslēpt sarakstos
error-user-not-admin = Šim dalībniekam nav admina lomas.
error-creator-proof-invalid = Šī ierīce neizveidoja šo projektu.
error-project-has-admin = Šim projektam jau ir admins.
error-stale-rev = Pa to laiku tas tika mainīts citā ierīcē. Mēģini vēlreiz.
error-rev-required = Lai saglabātu šīs izmaiņas, vajag jaunāku lietotnes versiju. Atjaunini lietotni.
participants-reloaded = Kāds pa to laiku mainīja dalībniekus. Tie ir ielādēti no jauna: pārbaudi tos un saglabā vēlreiz.
participants-reload-unreadable = Dažus dalībniekus šajā ierīcē nevar nolasīt, tāpēc dalībnieku izmaiņas netika saglabātas. Atver projektu vēlreiz.
error-not-project-admin = To var darīt tikai projekta admini.
error-user-not-claimed = Šai personai nav konta, tāpēc tai nevar būt admina loma.
error-project-key-rotated = Projekta atslēga ir mainīta. Palūdz jauno saiti kādam dalībniekam.
error-project-rotating = Projekta atslēga tiek mainīta. Mēģini vēlreiz pēc brīža.
error-rotation-expired = Atslēgas maiņa ilga pārāk ilgi un tika atcelta. Sāc no jauna.
error-rotation-rows-changed = Projekts mainījās atslēgas maiņas laikā. Sāc no jauna.
project-rotated-title = Tev vairs nav piekļuves šim projektam
project-rotated-body = Šī projekta atslēga ir nomainīta. Palūdz jauno saiti projekta adminam.
store-locked-title = Tavi saglabātie dati ir bloķēti
store-locked-body = Counted nevarēja atvērt šajā tālrunī saglabātos datus. Atbloķē tālruni un mēģini vēlreiz.
store-lost-title = Šis tālrunis ir pazaudējis savu datu atslēgu
store-lost-body = Counted vairs nevar atvērt šajā tālrunī saglabātos datus. Atiestati to, lai sāktu no jauna: tavā kontā saglabātie projekti atgriezīsies, kad pierakstīsies.
store-retry = Mēģināt vēlreiz
store-reset = Atiestatīt šo tālruni
store-reset-warning = Projekti, kas nav saglabāti kontā, tiks zaudēti uz visiem laikiem.
store-reset-confirm = Atiestatīt un tos zaudēt
store-memory-title = Šis tālrunis nevar aizsargāt tavus datus
store-memory-body = Counted tajā neko nesaglabā. Piesakies katru reizi, kad atver lietotni, un tavi projekti būs tur.
set-aside-title = Atrasti trūkstošie projekti: { $count }
set-aside-delete-title = Vai dzēst šos projektus?
set-aside-delete-message = Šī ierīce tos zaudēs neatgriezeniski.
project-rotated-open-link = Atvērt saiti
rotation-remove-title = Izņemt { $name } no projekta?
rotation-rotate-title = Mainīt projekta atslēgu?
rotation-remove-body = Dalībnieka izņemšana nozīmē jaunas atslēgas izveidi. Jaunā saite būs jākopīgo ar cilvēkiem bez konta.
rotation-rotate-body = Ar veco saiti vairs nevarēs piekļūt projektam. Jaunā saite būs jākopīgo ar cilvēkiem bez konta.
rotation-boxed =
    { $count ->
        [0] Neviens cits dalībnieks automātiski nesaņems atslēgu
        [zero] { $count } dalībnieku automātiski saņems atslēgu
        [one] { $count } dalībnieks automātiski saņems atslēgu
       *[other] { $count } dalībnieki automātiski saņems atslēgu
    }
rotation-by-link-title = Cilvēki, kuriem tev būs jānosūta jaunā saite
rotation-by-link-hint = Šiem cilvēkiem nav konta. Saiti viņiem nosūtīsi uzreiz pēc tam.
rotation-names-and = { $first } un { $last }
rotation-names-and-others = { $names } un vēl { $count }
rotation-confirm-remove = Izņemt un mainīt atslēgu
rotation-confirm-rotate = Mainīt atslēgu
claims-reset = Atiestatīt, kurš ir kurš
claims-reset-title = Atiestatīt, kurš ir kurš?
claims-reset-body = Katrs biedrs vēlreiz apstiprina savu dalībnieku.
claims-reset-first = Vispirms atiestati, kurš ir kurš
claims-unsynced = Gaida sinhronizāciju
claims-readable = Kurš ir kurš atkal ir nolasāms
rotation-sealed =
    { $count ->
        [zero] { $shown } ierakstu šifrēti no jauna
        [one] { $shown } ieraksts šifrēts no jauna
       *[other] { $shown } ieraksti šifrēti no jauna
    }
rotation-done-title = Jaunā atslēga ir spēkā
rotation-done-removed = { $name } vairs nav projektā.
rotation-done-rotated = Projekta atslēga ir mainīta.
rotation-done-boxed =
    { $count ->
        [0] Neviens cits dalībnieks nesaņēma atslēgu automātiski.
        [zero] { $count } dalībnieku automātiski saņēma atslēgu.
        [one] { $count } dalībnieks automātiski saņēma atslēgu.
       *[other] { $count } dalībnieki automātiski saņēma atslēgu.
    }
rotation-new-link =
    { $count ->
        [0] Jauna projekta saite
        [zero] Jauna saite nosūtīšanai · { $count } cilvēku bez konta
        [one] Jauna saite nosūtīšanai · { $count } cilvēks bez konta
       *[other] Jauna saite nosūtīšanai · { $count } cilvēki bez konta
    }
rotation-link-renewed = Saite ir veiksmīgi atjaunota.
security-securing = Aizsargā…
login-securing-finish = Pabeidz ierīcē, kuru izmantoji.
login-securing-recovery = Izmantot atkopšanas atslēgu
login-securing-reset = Atiestatīt paroli
security-recovery-check = Jāpārbauda
fault-title = Servera problēma
fault-waiting = Gaida
fault-ask-link = Lūgt saiti
fault-replace-keys = Aizstāt atslēgas
fault-ask-message = Vari man vēlreiz atsūtīt saiti uz „{ $name }”?
fault-to-redo = Jāatkārto
fault-redo-remove = Noņemt: { $name }
manifest-key-change = Atslēga mainās
manifest-member-check = Gaida dalībnieku
history-key-changed = Projekta atslēga mainīta
history-member-removed = { $name } vairs nav projektā
history-claim-converted = Saite ar kontu atjaunināta: { $name }
project-rotated-row-hint = Atslēga ir mainīta. Palūdz jauno saiti.

## Settings and Friends redesign (docs/plans/friends-settings-redesign.md)
settings-group-sharing = Kopīgošana
settings-group-help = Palīdzība un informācija
settings-recovery-key-created = Izveidota
settings-recovery-key-missing = Jāizveido
settings-recovery-key-replacing = Gaida nomaiņu
settings-password = Parole
settings-recovery-key-footnote = Bez atkopšanas atslēgas aizmirsta parole izdzēš tavas preferences, maksājumu datus un draugu kodus.
erase-device-row = Notīrīt šo ierīci
erase-device-row-hint = Izraksta tevi un dzēš šajā ierīcē saglabātos datus.
account-delete-hint = Uzreiz un neatgriezeniski.
settings-open-source = Atvērtais kods, AGPL-3.0
settings-upsell-short = Bez konta tavi projekti paliek šajā ierīcē. Ar kontu tie seko tev visur, šifrēti.
settings-locked-group = Ar kontu
settings-locked-payment-short = Redz tie, kas tev ir parādā
payment-methods-title = Maksājuma veidi
payment-methods-row-hint = Kopīgoti ar draugiem
payment-methods-intro = Kopīgoti ar draugiem. Šifrēti ar tavu kontu.
payment-methods-footnote = Maksājuma veids tiek kopīgots (līdz 20) ar tavu projektu dalībniekiem cilnē Norēķini.
payment-method-shared-pill = Kopīgots
payment-method-share-groups = Kopīgot savās grupās
payment-method-label-optional = Nosaukums (neobligāti)
payment-method-delete-confirm-title = Dzēst šo maksājuma veidu?
payment-method-delete-confirm-message = { $name } vairs netiks rādīts tavos projektos.
payment-methods-empty-title = Nav maksājuma veida
payment-methods-empty-body = Pievieno savu IBAN vai maksājumu lietotni: to redzēs tie, kas tev ir parādā.
payment-method-masked = { $kind }, beidzas ar { $last }
friends-to-check = Jāpārbauda
friends-code-changed-row = Viņa kods mainījās
friends-own-code = Tavs drošības kods
friends-own-code-hint = Tavi draugi redz šo kodu, kad atver tavu lapu. Ja pie viņiem tas ir tāds pats, viņi tiešām aicina tevi.
friends-received = Saņemtie
friends-received-on = Saņemts { $date }
friends-pending = Gaida
friends-from-project = No projekta
friends-accept-label = Pieņemt { $email } pieprasījumu
friends-decline-label = Noraidīt { $email } pieprasījumu
friends-send = Sūtīt
friends-sent-hint = Vēl nav konta? Pasaki: ziņa aicina reģistrēties ar šo adresi.
friends-add-shares = Šī persona redzēs tavu vārdu un adresi: { $name }, { $email }
friends-shared-projects = Kopīgie projekti
friends-shared-count = { $count ->
    [zero] { $count } kopīgu projektu
    [one] { $count } kopīgs projekts
   *[other] { $count } kopīgi projekti
}
friends-shared-all = Rādīt visu
friends-name-pending = Vārda vēl nav
settings-name-title = Tavs vārds
name-shared-hint = Tavi draugi redz šo vārdu
name-not-shown = Šo vārdu nevar parādīt. Nomaini to.
friends-mail-checkbox = Nosūtīt arī ielūgumu pa e-pastu
friends-mail-helper = E-pasts nav šifrēts no gala līdz galam, un to apstrādās mūsu pakalpojumu sniedzējs. Tava adrese būs redzama nosūtītajā e-pastā.
friends-mail-learn-more = Uzzināt vairāk
friends-sent-mail-hint = Counted nosūta e-pastu uz šo adresi, ja vien tā nesen nav saņēmusi ielūgumu vai atteikusies no tiem.
friends-sent-private-hint = Nekas neizgāja ārpus šifrēšanas.
friends-add-another = Pievienot vēl kādu
unsubscribe-title = Ielūgumi pa e-pastu
unsubscribe-body = Apturēt visus Counted ielūgumus pa e-pastu uz šo adresi? Draugi joprojām varēs tevi uzaicināt lietotnē.
unsubscribe-kept = Lai šī izvēle tiktu ievērota, Counted glabā adreses nospiedumu, nekad pašu adresi.
unsubscribe-confirm = Nekad nesūtīt man ielūgumus pa e-pastu
unsubscribe-done = Gatavs. Counted vairs nesūtīs ielūgumus pa e-pastu uz šo adresi.
friends-their-code = Viņa drošības kods
friends-code-compare-hint = Nolasiet to kopā. Viņam jāredz tas pats kods savas lapas Draugi augšā.
friends-no-key-hint = Vēl nav gatavs: viņa atslēga tiks izveidota, kad viņš nākamreiz atvērs Counted. Līdz tam tu nevari viņu uzaicināt.
friends-remove-row = Noņemt no maniem draugiem
friends-new-code = Jauns kods
friends-key-changed-hint-short = Pārbaudiet šo kodu kopā, ārpus šīs lietotnes. Līdz tam ielūgumi ar viņu ir bloķēti.
friends-kem-changed-title = Viņa atslēga tika aizstāta
friends-kem-changed-body = Viņa atslēgas pēckvantu daļa mainījās, bet kods ne. Konta aizsargāšana maina abus, tāpēc kāds, iespējams, aizstāja šo atslēgu. Ielūgumi ar viņu paliek bloķēti.
friends-kem-changed-hint = Vari viņu noņemt un pēc tam nosūtīt jaunu pieprasījumu: viņa atslēga tiks piesprausta no jauna.
friends-key-unsigned-body = Viņa atslēgas neatbilst viņa kodam. Ielūgumi ar viņu paliek bloķēti.
friends-compare-again = Salīdzini vēlreiz
friends-verified = Pārbaudīts
friends-verified-hint = Katra atslēgas maiņa lūgs tev salīdzināt vēlreiz.
friends-qr = QR kods
friends-qr-scan = Skenē viņa QR
friends-qr-match = Kodi sakrīt
friends-qr-mark = Atzīmēt kā pārbaudītu
friends-qr-mismatch = Kodi atšķiras
friends-qr-none = Kods nav atrasts
friends-pending-sheet = Pieprasījums nosūtīts, gaida.
friends-withdraw-row = Atcelt pieprasījumu
friends-empty-title = Vēl nav draugu
friends-empty-body = Pievieno kādu pa e-pastu, pēc tam uzaicini projektā, nedaloties ar saiti.
friends-requests-empty-title = Nav pieprasījumu
friends-requests-empty-body = Šeit parādās saņemtie un nosūtītie pieprasījumi.
friends-code-hidden = Tavs kods ir paslēpts.
friends-code-hidden-body = Tavam kontam nosūtīta atslēga neatbilst šai ierīcei. Ielūgumi šeit ir izslēgti.

### Link preview

share-preview-title = Mūsu izdevumi Counted
share-preview-description = Atver saiti, lai redzētu izdevumus un kurš kam cik parādā. Bez konta, šifrēts tavā ierīcē.

### Currency names

currency-EUR = Eiro
currency-AED = Apvienoto Arābu Emirātu dirhēms
currency-AFN = Afganistānas afgāns
currency-ALL = Albānijas leks
currency-AMD = Armēnijas drams
currency-AOA = Angolas kvanza
currency-ARS = Argentīnas peso
currency-AUD = Austrālijas dolārs
currency-AWG = Arubas guldenis
currency-AZN = Azerbaidžānas manats
currency-BAM = Bosnijas un Hercogovinas konvertējamā marka
currency-BBD = Barbadosas dolārs
currency-BDT = Bangladešas taka
currency-BHD = Bahreinas dinārs
currency-BIF = Burundi franks
currency-BMD = Bermudu dolārs
currency-BND = Brunejas dolārs
currency-BOB = Bolīvijas boliviano
currency-BRL = Brazīlijas reāls
currency-BSD = Bahamu dolārs
currency-BTN = Butānas ngultrums
currency-BWP = Botsvanas pula
currency-BYN = Baltkrievijas rubelis
currency-BZD = Belizas dolārs
currency-CAD = Kanādas dolārs
currency-CDF = KDR franks
currency-CHF = Šveices franks
currency-CLP = Čīles peso
currency-CNY = Ķīnas juaņs
currency-COP = Kolumbijas peso
currency-CRC = Kostarikas kolons
currency-CUP = Kubas peso
currency-CVE = Kaboverdes eskudo
currency-CZK = Čehijas krona
currency-DJF = Džibutijas franks
currency-DKK = Dānijas krona
currency-DOP = Dominikānas peso
currency-DZD = Alžīrijas dinārs
currency-EGP = Ēģiptes mārciņa
currency-ERN = Eritrejas nakfa
currency-ETB = Etiopijas birs
currency-FJD = Fidži dolārs
currency-FKP = Folklenda Salu mārciņa
currency-GBP = Lielbritānijas mārciņa
currency-GEL = Gruzijas lari
currency-GHS = Ganas sedi
currency-GIP = Gibraltāra mārciņa
currency-GMD = Gambijas dalasi
currency-GNF = Gvinejas franks
currency-GTQ = Gvatemalas ketsals
currency-GYD = Gajānas dolārs
currency-HKD = Honkongas dolārs
currency-HNL = Hondurasas lempīra
currency-HTG = Haiti gurds
currency-HUF = Ungārijas forints
currency-IDR = Indonēzijas rūpija
currency-ILS = Izraēlas šekelis
currency-INR = Indijas rūpija
currency-IQD = Irākas dinārs
currency-IRR = Irānas riāls
currency-ISK = Islandes krona
currency-JMD = Jamaikas dolārs
currency-JOD = Jordānas dinārs
currency-JPY = Japānas jena
currency-KES = Kenijas šiliņš
currency-KGS = Kirgizstānas soms
currency-KHR = Kambodžas riels
currency-KMF = Komoru franks
currency-KPW = Ziemeļkorejas vona
currency-KRW = Dienvidkorejas vona
currency-KWD = Kuveitas dinārs
currency-KYD = Kaimanu salu dolārs
currency-KZT = Kazahstānas tenge
currency-LAK = Laosas kips
currency-LBP = Libānas mārciņa
currency-LKR = Šrilankas rūpija
currency-LRD = Libērijas dolārs
currency-LSL = Lesoto loti
currency-LYD = Lībijas dinārs
currency-MAD = Marokas dirhēms
currency-MDL = Moldovas leja
currency-MGA = Madagaskaras ariari
currency-MKD = Maķedonijas denārs
currency-MMK = Mjanmas kjats
currency-MNT = Mongolijas tugriks
currency-MOP = Makao pataka
currency-MRU = Mauritānijas ugija
currency-MUR = Maurīcijas rūpija
currency-MVR = Maldīvijas rūfija
currency-MWK = Malāvijas kvača
currency-MXN = Meksikas peso
currency-MYR = Malaizijas ringits
currency-MZN = Mozambikas metikals
currency-NAD = Namībijas dolārs
currency-NGN = Nigērijas naira
currency-NIO = Nikaragvas kordoba
currency-NOK = Norvēģijas krona
currency-NPR = Nepālas rūpija
currency-NZD = Jaunzēlandes dolārs
currency-OMR = Omānas riāls
currency-PAB = Panamas balboa
currency-PEN = Peru sols
currency-PGK = Papua-Jaungvinejas kina
currency-PHP = Filipīnu peso
currency-PKR = Pakistānas rūpija
currency-PLN = Polijas zlots
currency-PYG = Paragvajas guarani
currency-QAR = Kataras riāls
currency-RON = Rumānijas leja
currency-RSD = Serbijas dinārs
currency-RUB = Krievijas rublis
currency-RWF = Ruandas franks
currency-SAR = Saūda Arābijas riāls
currency-SBD = Zālamana Salu dolārs
currency-SCR = Seišelu salu rūpija
currency-SDG = Sudānas mārciņa
currency-SEK = Zviedrijas krona
currency-SGD = Singapūras dolārs
currency-SHP = Sv.Helēnas salas mārciņa
currency-SLE = Sjerraleones leone
currency-SOS = Somālijas šiliņš
currency-SRD = Surinamas dolārs
currency-SSP = Dienvidsudānas mārciņa
currency-STN = Santome un Prinsipi dobra
currency-SVC = Salvadoras kolons
currency-SYP = Sīrijas mārciņa
currency-SZL = Svazilendas lilangeni
currency-THB = Taizemes bāts
currency-TJS = Tadžikistānas somons
currency-TMT = Turkmenistānas manats
currency-TND = Tunisijas dinārs
currency-TOP = Tongas paanga
currency-TRY = Turcijas lira
currency-TTD = Trinidādas un Tobāgo dolārs
currency-TWD = Taivānas jaunais dolārs
currency-TZS = Tanzānijas šiliņš
currency-UAH = Ukrainas grivna
currency-UGX = Ugandas šiliņš
currency-USD = ASV dolārs
currency-UYU = Urugvajas peso
currency-UZS = Uzbekistānas sums
currency-VES = Venecuēlas bolivārs
currency-VND = Vjetnamas dongi
currency-VUV = Vanuatu vatu
currency-WST = Samoa tala
currency-XAF = Centrālāfrikas CFA franks
currency-XCD = Austrumkarību dolārs
currency-XCG = Caribbean Guilder
currency-XOF = Rietumāfrikas CFA franks
currency-XPF = CFP franks
currency-YER = Jemenas riāls
currency-ZAR = Dienvidāfrikas rends
currency-ZMW = Zambijas kvača
currency-ZWG = Zimbabwe Gold
badges-title = Mani žetoni
badges-row-count = { $earned } no { $total }
badges-collection = Mana kolekcija
badges-family-discovery = Atklājumi
badges-family-security = Drošība
badges-family-together = Kopā
badges-family-personal = Mani izdevumi
badges-show = Rādīt žetonus
badges-show-hint = Kolekcija un ziņas “Žetons iegūts”
badges-private = Neviens cits šos žetonus neredz. Tie tiek aprēķināti tavā ierīcē un neko neatbloķē.
badges-earned-toast = Žetons iegūts: { $name }.
badges-earned-on = Iegūts { $date }
badges-locked = Vēl nav iegūts
badge-premier-ticket = Pirmais čeks
badge-premier-ticket-how = Noskenē čeku, lai aizpildītu izdevumu.
badge-touriste = Ceļojums
badge-touriste-how = Pievieno izdevumu citā valūtā nekā projekta valūta, piemēram, sadaļā “Mani izdevumi”.
badge-recurrent = Atkārtošanās
badge-recurrent-how = Izveido regulāru izdevumu.
badge-demenagement = Mani izdevumiārcelšanās
badge-demenagement-how = Importē projektu no Tricount.
badge-archiviste = Arhīvs
badge-archiviste-how = Eksportē projektu kā CSV vai JSON.
badge-hors-ligne = Bezsaistē
badge-hors-ligne-how = Maini projektu bez savienojuma: izmaiņa tiek nosūtīta, tiklīdz atkal esi tiešsaistē.
badge-sur-mesure = Mani izdevumiēc mēra
badge-sur-mesure-how = Izveido savu kategoriju.
badge-cle-de-secours = Rezerves atslēga
badge-cle-de-secours-how = Saglabā atkopšanas atslēgu: ar to atgūsi projektus, ja aizmirsīsi paroli.
badge-code-verifie = Kods pārbaudīts
badge-code-verifie-how = Apstiprini drauga drošības kodu pēc atslēgas maiņas.
badge-cle-changee = Atslēga nomainīta
badge-cle-changee-how = Nomaini projekta pirmo atslēgu.
badge-a-plusieurs = Kompānijā
badge-a-plusieurs-how = Kāds ar savu kontu pievienojas kādam no taviem projektiem.
badge-premier-ami = Pirmā draudzība
badge-premier-ami-how = Pievieno kādu draugos.
badge-coordonnees-partagees = Dati kopīgoti
badge-coordonnees-partagees-how = Kopīgo maksājuma veidu ar draugiem.
badge-premier-budget = Pirmais budžets
badge-premier-budget-how = Iestati budžetu sadaļā “Mani izdevumi”.
badge-budget-tenu = Budžets ievērots
badge-budget-tenu-how = Visu mēnesi paliec zem visiem saviem budžetiem sadaļā “Mani izdevumi”.
badges-shown = Rādītais žetons
badges-shown-none = Neviens
badges-shown-hint = Redzams citiem tavu kopīgo projektu dalībniekiem. Pēc noklusējuma neviens.
badge-premiere-heure = No paša sākuma
badge-premiere-heure-how = Konts izveidots pirms 2027. gada 1. janvāra.
badge-anniversaire = Jubileja
badge-anniversaire-how = Gadi Counted: { $years }
badge-shown-note = Tas neko nesaka par kāda uzticamību un nedod nekādas tiesības projektā.
members-title = Dalībnieki
members-hint = Pieskaries žetonam, lai redzētu sīkāk.
members-add = Pievienot
members-share-link = Kopīgot saiti
members-add-confirm = Pievienot { $count }
members-added = { $count ->
    [one] { $count } dalībnieks pievienots
   *[other] { $count } dalībnieki pievienoti
}
members-add-friend = Draugs

# First project (docs/plans/onboarding-ux.md)
onboarding-question = Ar ko sākt?
onboarding-share = Dalīties ar draugiem
onboarding-track = Sekot saviem izdevumiem
personal-signedout-title = Tavi izdevumi, tikai tev
personal-signedout-line = Bezmaksas šifrētā kontā.
personal-signedout-login = Man jau ir konts
me-sign-in-title = Piesakies vēlreiz
me-sign-in-line = Lai atvērtu savus izdevumus šajā ierīcē.
me-restart = Sākt no jauna
add-project-currency-fixed = Tiek noteikta, izveidojot.
add-project-next = Tālāk
add-project-people-title = Dalībnieki
add-project-me-placeholder = Tavs vārds
participants-with = Ar
participants-guest-name = Vārds
participants-from-friends = No maniem draugiem
project-invite-title = Uzaicini dalībniekus

santa-title-tag = Slepenais Ziemassvētku vecītis tiešsaistē bez maksas, bez e-pasta · Counted
santa-meta-description = Noorganizē Slepeno Ziemassvētku vecīti 2 minūtēs: bezmaksas izloze bez konta un e-pasta, izslēgtie pāri un sava saite katram.
santa-h1 = Noorganizē Slepeno Ziemassvētku vecīti
santa-subtitle = Bezmaksas vārdu izloze 2 minūtēs.
santa-chip-no-email = Bez e-pasta
santa-chip-no-account = Bez konta
santa-chip-nothing-stored = Nekas netiek saglabāts
santa-app-link = Lietotne
santa-step-event = 1 · Pasākums
santa-step-people = 2 · Dalībnieki
santa-step-draw = 3 · Izloze
santa-event-name = Nosaukums
santa-event-name-placeholder = Ģimenes Ziemassvētki
santa-event-date = Datums
santa-event-budget = Budžets
santa-event-budget-placeholder = 30 €
santa-rules = Norādes visiem
santa-optional = (neobligāti)
santa-rule-main = Pašdarināts
santa-rule-occasion = Var arī lietotu
santa-rule-devine = Jāuzmin, kurš ko dāvināja
santa-rule-emballage = Atkārtoti lietojams iesaiņojums
santa-rule-mot = Ar mazu zīmīti
santa-rule-other = Vēl kaut kas? (piem., tēma: retro)
santa-next = Tālāk
santa-back = Atpakaļ
santa-local-note = Nekas neiziet no tava pārlūka: izloze notiek tavā ierīcē.
santa-organiser-in = Arī es piedalos
santa-organiser-name = Tavs vārds
santa-me = (es)
santa-add-person = Pievienot vārdu
santa-add = Pievienot
santa-remove = Noņemt { $name }
santa-pairs = Izslēgtie pāri
santa-pairs-hint = Šie divi cilvēki neizvilks viens otru.
santa-pair = { $a } un { $b }
santa-pair-add = Pievienot
santa-pair-remove = Noņemt šo pāri
santa-min-people = Vismaz { $count } cilvēki.
santa-problem-event = Dod pasākumam nosaukumu.
santa-problem-name = Trūkst vārda.
santa-problem-few = Vajag vismaz 4 cilvēkus.
santa-problem-many = Ne vairāk kā 50 cilvēki.
santa-problem-same = Diviem cilvēkiem ir vienāds vārds.
santa-problem-no-draw = Izloze nav iespējama: noņem kādu izslēgto pāri.
santa-kind = Kāda izloze?
santa-kind-secret = Slepena
santa-kind-revealed = Viss atklāts
santa-per-person = Katrs dāvina
santa-one-person = 1 cilvēkam
santa-two-people = 2 cilvēkiem
santa-summary = Dalībnieki: { $count }
santa-draw = Izlozēt vārdus
santa-drawn = Vārdi izlozēti
santa-drawn-text = Izloze ir veikta, tagad vari nosūtīt katram viņa saiti.
santa-see-mine = Skatīt manu
santa-share = Kopīgot
santa-copy = Kopēt saiti: { $name }
santa-sent = Nosūtīts
santa-copied = Saite nokopēta.
santa-links-note = Saites paliek šajā pārlūkā. Atgriezies šajā lapā, lai nosūtītu tās vēlreiz.
santa-redraw = Izlozēt vēlreiz
santa-redraw-warning = Jau nosūtītās saites rādīs veco izlozi. Pieskaries vēlreiz, lai apstiprinātu.
santa-new = Jauna izloze
santa-share-message = { $name }, šeit ir tava saite Slepenā Ziemassvētku vecīša izlozei „{ $event }”. Ja tā neatveras, atver to pārlūkā.
santa-you-give = { $name }, tu dāvini
santa-and = { $a } un { $b }
santa-keep-secret = Paturi to noslēpumā! Šī saite ir tava, nepārsūti to.
santa-all-pairs = Kurš kam dāvina
santa-cta-title = Jādala vakariņu rēķins?
santa-cta-text = Counted visu saskaitīs.
santa-cta = Uzzināt vairāk
santa-organise-mine = Organizēt savu izlozi
santa-bad-link = Šī saite nav pilnīga. Palūdz to vēlreiz organizatoram.
santa-how = Kā tas darbojas
santa-how-1-title = Pievieno vārdus
santa-how-1 = Un vajadzības gadījumā izslēgtos pārus. Vismaz 4 cilvēki.
santa-how-2-title = Izlozē
santa-how-2 = Slepeni vai viss atklāts. Katrs iepriecina 1 vai 2 cilvēkus.
santa-how-3-title = Nosūti saites
santa-how-3 = Pa WhatsApp, īsziņā vai kā vien vēlies. Katrs redz tikai savu.
santa-faq = Jautājumi
santa-faq-email-q = Vai vajag e-pasta adresi?
santa-faq-email-a = Nē. Tu pats nosūti saites ar jebkuru ziņapmaiņas lietotni.
santa-faq-organiser-q = Vai organizators var piedalīties?
santa-faq-organiser-a = Jā. Savā ekrānā viņš redz tikai savu rezultātu.
santa-faq-seen-q = Ko jūs redzat no mūsu izlozes?
santa-faq-seen-a = Neko. Izloze notiek tavā pārlūkā, un katrs rezultāts ceļo saitē, ko mūsu serveris nekad nesaņem.
santa-faq-lost-q = Ko darīt, ja pazaudēju saites?
santa-faq-lost-a = Tās paliek 30 dienas pārlūkā, kurā veikta izloze. Citādi izlozē vēlreiz.
santa-pair-start = Izslēgtais pāris
santa-you = (tu)
santa-intro = Vārdu izloze tavai dāvanu apmaiņai 2 minūtēs. Katrs saņem savu saiti un uzzina, kam pasniegs dāvanu.
santa-tick-free = Bez maksas, bez konta, bez e-pasta adreses
santa-tick-pairs = Izslēgtie pāri: pāris nekad neizvelk viens otru
santa-tick-private = Izloze notiek tavā pārlūkā: mēs neko neredzam
santa-banner-title = Jādala Ziemassvētku vakariņu rēķins?
santa-banner-text = Counted sadala rēķinus starp draugiem. Šifrēts, bez maksas.
santa-banner-cta = Iepazīsti Counted
santa-nav-features = Funkcijas
santa-nav-guides = Ceļveži
santa-nav-help = Palīdzība
santa-open-app = Atvērt lietotni
santa-copied-mark = Nokopēts
santa-copy-short = Kopēt
widget-pick = Izvēlies projektu
widget-pick-action = Izvēlēties
widget-gone = Projekts nav pieejams
widget-new-month = Jauns mēnesis
widget-open = Atvērt
widget-sheet-title = Logrīks
widget-hide-amounts = Paslēpt summas
widget-amounts-hidden = Summas paslēptas
widget-you = Tu
widget-pays-next = maksā
widget-more =
    { $count ->
        [zero] +{ $count } citi
        [one] +{ $count } cits
       *[other] +{ $count } citi
    }
widget-owes-you = { $name } tev ir parādā
widget-you-owe = Tu esi parādā: { $name }
widget-list-empty = Nav projektu
widget-label-balance = Projekta bilance
widget-label-list = Mani projekti
app-fault-title = Counted vairs neatbild
app-fault-reload = Pārlādēt
boot-old-title = Šī pārlūkprogramma ir pārāk veca Counted
boot-old-continue = Tomēr turpināt
engine-old-title = Atjaunini Android System WebView, lai lietotu Counted
error-certificate = Nevar izveidot drošu savienojumu. Pārbaudi tālruņa datumu un laiku vai izmēģini citu tīklu.
undo = Atsaukt
category-group-with = Grupēt ar…
category-group-title = Grupēt “{ $name }”
category-group-confirm = Grupēt
category-group-joined = “{ $name }” tiek skaitīta kopā ar “{ $parent }”
category-group-count =
    { $count ->
        [zero] { $count } kategoriju
        [one] { $count } kategorija
       *[other] { $count } kategorijas
    }
category-group-head = galvenā
category-group-about = Par grupēšanu
category-group-about-body = Kategorijas tiek grupētas tikai statistikā. Projekti saglabā savus nosaukumus.
category-group-separate = Atdalīt
category-group-separate-name = Atdalīt “{ $name }”
category-group-separate-all = Atdalīt visas
category-group-separated = “{ $name }” atdalīta
category-group-separated-all =
    { $count ->
        [zero] { $count } kategoriju atdalītas
        [one] { $count } kategorija atdalīta
       *[other] { $count } kategorijas atdalītas
    }
category-group-counted = skaitīta kopā ar “{ $name }”
category-group-counted-title = Sadaļā “Visi projekti” skaitīta kopā ar
category-group-only-you = To redzi tikai tu
charts-own-projects =
    { $count ->
        [zero] { $count } projektu
        [one] { $count } projekts
       *[other] { $count } projekti
    }
bulk-select = Atlasīt
bulk-selected =
    { $count ->
        [zero] { $count } atlasītu
        [one] { $count } atlasīts
       *[other] { $count } atlasīti
    }
bulk-all = Visi
bulk-none = Neviens
bulk-category-title = Kategorija · { $count }
bulk-category-done =
    { $count ->
        [zero] { $count } izdevumu · { $category }
        [one] { $count } izdevums · { $category }
       *[other] { $count } izdevumi · { $category }
    }
