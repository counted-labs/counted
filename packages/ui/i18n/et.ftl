# Eesti. Täielik, välja arvatud juriidilised tekstid (legal-, terms-, privacy-), mis on olemas ainult
# inglise ja prantsuse keeles ning langevad sõnumi kaupa tagasi en.ftl-ile.

### Common

loading = Laadimine…
cancel = Loobu
discard-title = Kas hüljata muudatused?
discard-message = Sinu sisestatu läheb kaotsi.
discard = Hülga
confirm = Kinnita
retry = Proovi uuesti
delete = Kustuta
back = Tagasi
language = Keel
theme = Teema
theme-light = Hele
theme-dark = Tume
theme-system = Süsteem
theme-hint-device = Salvestatud ainult selles seadmes.
theme-hint-system = Järgib selle seadme välimust.

### Navigation

nav-main = Peanavigatsioon
nav-projects = Projektid
nav-charts = Statistika
nav-settings = Seaded
nav-personal = Isiklik
nav-friends-requests = { $count ->
    [one] { $count } kutse
   *[other] { $count } kutset
}
nav-friends-codes = { $count ->
    [one] { $count } kood kontrollida
   *[other] { $count } koodi kontrollida
}
settings-waiting = vaja lõpetada
dock-notice-title = Alumine riba muutub
dock-notice-personal = Vahekaart Isiklik
dock-notice-friends = Vahekaart Sõbrad
dock-notice-charts = Lehe Projektid ja iga projekti ülaosas
dock-notice-settings = Lehe Projektid paremas ülanurgas

### Connectivity

offline-banner = Võrguühenduseta
offline-pending =
    { $count ->
        [one] { $count } ootel
       *[other] { $count } ootel
    }

sync-conflict-edit = Konflikt: „{ $name }“ muutmine ebaõnnestus (kirje kustutatud). Vahele jäetud.
sync-conflict-other = Konflikt: toiming kirjel „{ $name }“ ebaõnnestus (kirje kustutatud). Vahele jäetud.
sync-error = Sünkroonimise viga: { $reason }
sync-held = Muudatust kirjes „{ $name }“ ei saanud saata. See jääb sellesse seadmesse.
sync-held-unnamed = Üht muudatust ei saanud saata. See jääb sellesse seadmesse.
sync-storage-full = Selle seadme salvestusruum on täis: sünkroonimine peatus. Sinu muudatused jäävad siia ja saadetakse hiljem.
queue-not-saved = Seda muudatust ei saanud selles seadmes salvestada. Midagi ei muudetud.
unsent-title = Saatmata muudatused
unsent-row-hint = Neid muudatusi ei saa praegu sellest seadmest saata. Need jäävad siia, kuni neid saab saata või kuni sa need hülgad.
unsent-body = Puuduta muudatust, et see hüljata.
unsent-body-choice = Puuduta muudatust, et seda vaadata või hüljata.
unsent-unnamed = Nimetu muudatus
unsent-discard-title = Kas hüljata see muudatus?
unsent-discard-message = See kustutatakse sellest seadmest ja seda ei saadeta kunagi.
unsent-discard-failed = Sellest muudatusest ei õnnestunud loobuda: selle seadme salvestusruum on täis.
choice-toast = Sinu muudatust kirjes „{ $name }“ ei saanud saata: see ootab sinu valikut.
choice-toast-unnamed = Üht muudatust ei saanud saata: see ootab sinu valikut.
choice-badge = Vajab valikut
choice-unsent-waiting = Ootab sinu valikut
choice-unsent-discard-only = Saab ainult hüljata
choice-kind-edit = Kulu muudatus
choice-kind-delete = Kulu kustutamine
choice-kind-add = Uus kulu
choice-kind-project = Projekti muudatus
choice-conflict-title = Mida tahad alles jätta?
choice-conflict-body = Sama asja muudeti projektis enne, kui sinu muudatust sai saata. Vali iga osa kohta, mida alles jätad. Seni jääb sinu muudatus sellesse seadmesse.
choice-part-money = Summa ja jaotus
choice-part-project = Nimi ja kirjeldus
choice-part-newer = Seda osa ei saa siin näidata. Valimiseks uuenda rakendust.
choice-theirs = Praegu projektis
choice-theirs-by = Muutis { $name }
choice-mine = Sinu muudatus
choice-keep-mine = Jäta minu oma
choice-keep-theirs = Jäta projektis olev
choice-keep-theirs-hint = Sinu muudatus selles osas hüljatakse.
choice-pick-each = Vali iga osa kohta, mida alles jätad.
choice-apply = Rakenda minu valikud
choice-discard-mine = Hülga minu muudatus
choice-changed-again = Seda kulu muudeti projektis pärast sinu valikut uuesti. Vali uuesti.
choice-gone-title = See kulu on kustutatud
choice-gone-body = See kustutati enne, kui sinu muudatust sai saata, ja jääb kustutatuks. Kui sul on seda veel vaja, kopeeri sisestatu või lisa uus kulu.
choice-gone-new-title = Seda kulu ei saanud lisada
choice-gone-new-body = Projekt on kustutatud või sa ei ole enam selles. Kui sul on seda kulu veel vaja, kopeeri sisestatu.
choice-gone-project-title = See projekt on kustutatud
choice-gone-project-body = See kustutati enne, kui sinu muudatust sai saata, ja jääb kustutatuks. Siin on projekt sellisena, nagu see seade seda nägi, koos sinu muudatusega.
choice-entered = Mida sa sisestasid
choice-copy-all = Kopeeri kõik
choice-copy-value = Kopeeri see väärtus
choice-discard = Hülga see muudatus
choice-remove-title = Seda kulu on muudetud
choice-remove-body = Seda muudeti projektis enne, kui sinu kustutamist sai saata. Siin on kulu sellisena, nagu see praegu on.
choice-remove-keep = Jäta kulu alles
choice-remove-anyway = Kustuta ikkagi
choice-remove-confirm-title = Kas kustutada see kulu?
choice-remove-confirm-body = See kustutamine ootab sinu kinnitust. Siin on kulu sellisena, nagu see praegu on.
choice-move-body = Seda muudeti projektis enne, kui sinu teisaldamist sai saata. Midagi ei teisaldatud. Siin on kulu sellisena, nagu see praegu on. Kui teisaldad selle ikkagi, läheb see muudatus kaotsi.
choice-move-cancel = Tühista teisaldamine
choice-move-anyway = Teisalda ikkagi
choice-moved-body = See kopeeriti projekti „{ $project }“ ja seejärel muudeti seda siin enne, kui see sai sellest projektist eemaldatud. Praegu on see mõlemas projektis. Siin on selle projekti kulu sellisena, nagu see praegu on. Kui teisaldad selle ikkagi, läheb see muudatus kaotsi.
choice-part-status = Olek
choice-on-device = Selles seadmes
choice-on-device-body = See muudatus ootab sinu kinnitust. Vali iga osa kohta, mida alles jätad. Seni jääb sinu muudatus sellesse seadmesse.
choice-unreadable-expense = Seda kulu ei saa praegu kontrollida. Proovi uuesti, kui oled võrgus.
choice-unreadable-project = Seda projekti ei saa praegu kontrollida. Proovi uuesti, kui oled võrgus.
choice-nothing-left = Polnud enam midagi hüljata: see muudatus oli juba saadetud või hüljatud.

### Errors

error-network = Serveriga ei saa ühendust. Kontrolli oma internetiühendust.
error-rate-limited = Server on hõivatud. Proovi hetke pärast uuesti.
error-generic = Midagi läks valesti. Proovi uuesti.

error-invalid-email = See e-posti aadress ei kehti.
error-invalid-password = See parool ei kehti.
error-password-too-short = Parool peab olema vähemalt 12 tähemärki pikk.
error-client-outdated = See rakenduse versioon on aegunud. Sisselogimiseks uuenda seda.
error-invalid-link = See link ei kehti.
error-batch-too-large = Liiga palju kirjeid korraga.
error-payers-required = Vali vähemalt üks maksja.
error-debtors-required = Vali vähemalt üks võlgnik.
error-duplicate-participant = Osaleja esineb samal poolel kaks korda.
error-participant-not-in-project = See osaleja ei kuulu sellesse projekti.
error-too-many-participants = Ühe kulu jaoks liiga palju osalejaid.
error-invalid-credentials = Vale e-post või parool.
error-unauthenticated = Selle tegemiseks logi sisse.
error-email-not-verified = Sinu e-posti aadress pole veel kinnitatud.
error-project-not-found = Seda projekti enam pole.
error-expense-not-found = Seda kulu enam pole.
error-storage-full = Salvestusruum on täis: selle projekti võtit ei õnnestunud selles seadmes salvestada. Hoia jagamislink alles.
error-user-not-found = Seda osalejat enam pole.
error-tricount-not-found = Tricounti ei leitud või selle API tagastas vea.
error-too-many-members = See projekt on jõudnud liikmete piirini.
error-identity-taken = Teine konto on selle osaleja juba endale võtnud.
error-claim-proof-invalid = Sellel seadmel pole projekti võtit, seega ei saa see osalejat endale võtta. Ava jagamislink uuesti.
error-user-has-payments = Sellel osalejal on projektis kulusid ja teda ei saa eemaldada.
error-resend-cooldown = Oota 60 sekundit, enne kui uut kirja küsid.
error-self-friend-request = Sa ei saa ennast sõbraks lisada.
error-not-a-friend = Kutsuda saab ainult oma sõbralisti inimesi.
error-friend-has-no-key = See sõber pole veel rakenduse uusimat versiooni avanud. Palu tal korra sisse logida ja proovi siis uuesti.
error-friend-request-not-found = Seda sõbrakutset enam pole.
error-invitation-not-found = Seda kutset enam pole.
error-too-many-friend-requests = Praegu liiga palju sõbrakutseid. Proovi homme.
error-too-many-invitations = Liiga palju ootel kutseid.
error-invalid-kdf-salt = Krüpteerimisseaded ei ole kehtivad. Uuenda rakendust ja proovi uuesti.
error-mixed-project-batch = Need osalejad ei ole kõik samas projektis.
error-invalid-payload = See rakenduse versioon saatis andmeid, mida server ei aktsepteeri. Uuenda seda ja proovi uuesti.
error-invalid-public-key = Sinu krüpteerimisvõti ei ole kehtiv. Uuenda rakendust ja proovi uuesti.
error-display-name-stale = Sinu nime muudeti teises seadmes. Proovi uuesti.
error-payment-methods-stale = Sinu makseandmeid muudeti teises seadmes. Laadi uuesti ja proovi uuesti.

### Auth

field-email = E-post
field-email-placeholder = sina@naide.ee
field-password = Parool
field-name = Nimi
field-name-placeholder = Mari Maasikas

login-title = Logi sisse
login-submit = Logi sisse
login-submitting = Sisselogimine…
login-password-placeholder = Sinu parool
login-no-account = Pole veel kontot?
login-unverified = Sinu e-posti aadress pole veel kinnitatud. Vaata postkasti või saada link uuesti.
login-maybe-unverified = Registreerusid just? Kinnita esmalt oma aadress lingiga, mille sulle saatsime, või saada see uuesti.
login-resend = Saada kinnituslink uuesti
login-resending = Saatmine…
login-resend-sent = Kiri saadetud - vaata postkasti.

register-submit = Loo konto
register-submitting = Loomine…
register-have-account = Konto juba olemas?
register-password-placeholder = Vähemalt 12 tähemärki
register-password-warning = Kirjuta parool üles: me ei näe seda kunagi ega saa seda sulle tagasi anda.
register-check-email-title = Vaata oma e-posti
register-email-sent = Kiri saadetud
register-email-sent-hint = Konto aktiveerimiseks klõpsa postkastis olevat linki.
register-not-received-prefix = Ei jõudnud kohale? Vaata rämpsposti või
register-sign-in-link = logi sisse
register-not-received-suffix = et link uuesti saata.
register-terms-prefix = Konto loomisega nõustud meie
register-terms-link = kasutustingimustega
register-terms-and = ja meie
register-privacy-link = privaatsuspoliitikaga
register-invited-title = Sind ootab jagamiskutse
register-invited-body = Loo konto aadressiga, kuhu kutse saadeti: see ilmub seal.
register-email-from-link = Täidetud lingi põhjal: kontrolli, et see on sinu aadress.
register-perks-title = Kontoga
register-perk-friends = Sõbrad lisavad sind sinu aadressi järgi
register-perk-payment = Jaga oma makseandmeid ühe puudutusega
register-continue-without = Jätka ilma kontota
register-continue-without-hint = Kutse ootab 30 päeva: loo selle aadressiga konto, millal iganes soovid.

settings-title = Seaded
settings-preferences = Eelistused
settings-preferences-local = Salvestatud sellesse seadmesse.
settings-preferences-synced = Sünkroonitud sinu kontoga, krüpteeritud.
settings-anonymous-title = Sa pole sisse logitud
settings-upsell-title = Sinu projektid igas seadmes
settings-upsell-free = Tasuta

account-logout = Logi välja
account-logging-out = Väljalogimine…
account-delete-title = Kustuta minu konto
account-delete-confirm-title = Konto kustutamine
account-delete-confirm-message = Sinu konto, seansid ja projektide loend kustutatakse jäädavalt. Ilma paroolita muutuvad jagatud projekti krüpteeritud andmed sulle loetamatuks - seda ei saa tagasi võtta.
erase-device-title = Kas tühjendada see seade?
erase-device-body = Selle seadme projektid, nende võtmed ja vahemälu kustutatakse, seejärel sinu seanss lõpeb. Sinu projektid jäävad sinu kontole: logi uuesti sisse, et need tagasi saada.
erase-device-checking = Kontrollin, kas sinu projektid on sinu kontol…
erase-device-pending = Saatmata muudatusi: { $count }. Mine uuesti võrku ja proovi siis uuesti.
erase-device-pending-unsent = Muudatusi, mida ei saa saata: { $count }. Loobu neist jaotises „Saatmata muudatused“ ja proovi siis uuesti.
erase-device-unreachable = Ei õnnestunud kontrollida, kas sinu projektid on sinu kontol. Kontrolli ühendust ja proovi siis uuesti.
erase-device-at-risk = Need projektid ei ole sinu kontol ja lähevad kaotsi. Kui tahad need alles jätta, loobu ja kopeeri enne nende link:
erase-device-unconfirmed = Selles seadmes loodud projekti pole server kinnitanud. Kui see on olemas, on selle võti ainult selles seadmes ja tühjendamine kaotab selle jäädavalt.
erase-device-unconfirmed-other-account = See loodi teise kontoga: selle alles jätmiseks logi esmalt selle kontoga sisse.
erase-device-unfinished = Turvamine pole lõpetatud: pärast tühjendamist ei saa see seade seda enam lõpetada.
erase-device-confirm = Tühjenda ja logi välja
erase-device-confirm-anyway = Tühjenda ikkagi
erase-device-erasing = Tühjendan…

settings-payment-methods = Makseandmed
payment-method-kind = Viis
payment-method-kind-other = Muu
payment-method-label = Nimi
payment-method-label-placeholder = Põhikonto
payment-method-value = Andmed
payment-method-value-placeholder = IBAN, telefoninumber, kasutajanimi…
payment-method-add = Lisa
payment-method-deleted = Makseviis kustutatud.
payment-method-value-required = Täida iga makseviisi andmed või eemalda see.
payment-method-label-required = Anna oma kohandatud makseviisile nimi.
payment-method-too-long = See on liiga pikk - lühenda.
payment-method-invalid-characters = Eemalda reavahetused või nähtamatud märgid.
payment-method-limit = Salvestada saab kuni { $max } makseviisi.
payment-methods-saved = Makseandmed salvestatud.
payment-methods-offline = Makseandmete salvestamiseks pead olema võrgus.
payment-methods-stale = Sinu makseandmeid muudeti teises seadmes. Need laaditi uuesti - proovi uuesti.
payment-methods-key-missing = Makseandmete haldamiseks logi uuesti sisse.
payment-method-copy = Kopeeri { $name }
payment-method-copied = Kopeeritud.
payment-method-copy-failed = Kopeerimine ebaõnnestus - vali tekst ja kopeeri käsitsi.

verify-email-checking = E-posti aadressi kinnitamine…
verify-email-welcome = E-post kinnitatud - tere tulemast Countedisse!
verify-email-request-waiting = E-post kinnitatud. Sind ootab jagamiskutse.
verify-email-back-to-login = Tagasi sisselogimisse
verify-email-intro = Sisesta oma parool, et kinnitada, et see aadress on sinu oma.
verify-email-submit = Kinnita minu aadress
verify-email-link-damaged = See link tundub poolik. Ava see uuesti kirjast või kopeeri see tervikuna oma brauserisse.
verify-email-link-dead = See link enam ei tööta. See võib olla aegunud (lingid kehtivad 24 tundi) või asendatud uuema registreerimisega. Ava kõige uuem kiri või küsi allpool uus link.
verify-email-new-link = Saa uus link

### Project status

project-archive = Arhiveeri
project-sheet-invite = Kutsu
project-sheet-recurring = Korduvad
project-sheet-edit = Muuda projekti
project-sheet-close = Sulge projekt
project-sheet-archive = Arhiveeri projekt
project-sheet-reopen = Ava projekt uuesti
project-sheet-unarchive = Taasta projekt arhiivist
project-sheet-leave = Lahku projektist

### Dates

date-long = { $day }. { $month } { $year }

month-1 = jaanuar
month-2 = veebruar
month-3 = märts
month-4 = aprill
month-5 = mai
month-6 = juuni
month-7 = juuli
month-8 = august
month-9 = september
month-10 = oktoober
month-11 = november
month-12 = detsember

month-short-1 = jaan
month-short-2 = veebr
month-short-3 = märts
month-short-4 = apr
month-short-5 = mai
month-short-6 = juuni
month-short-7 = juuli
month-short-8 = aug
month-short-9 = sept
month-short-10 = okt
month-short-11 = nov
month-short-12 = dets

### Actions

add = Lisa
create = Loo
creating = Loomine…
edit = Muuda
duplicate = Dubleeri
leave = Lahku
close = Sulge
paste = Kleebi
join = Liitu
import = Impordi
importing = Importimine…
field-description = Kirjeldus
field-date = Kuupäev
date-today = Täna
date-yesterday = Eile
field-optional = Valikuline

### Projects

projects-filter-active = Aktiivsed
projects-filter-all = Kõik
projects-count-label = Projektid
projects-empty = Projekte pole
projects-offline-banner = Võrguühenduseta andmed - värskendamiseks loo ühendus uuesti.
demo-banner = Näidisprojekt - ainult lugemiseks.
demo-start-own = Loo oma projekt
demo-badge = Demo
demo-bar = Sinu muudatused kaovad selle vahekaardi sulgemisel.
demo-leave = Alusta päriselt
demo-preparing = Demo valmistamine…
demo-failed = Demo ettevalmistamine ebaõnnestus.
demo-sign-in-blocked = Demos on sisselogimine välja lülitatud. Lahku demost, et sisse logida või konto luua; sinu enda projektid jäävad puutumata.
projects-no-local-data = Kohalikke andmeid pole
projects-no-local-data-hint = Projektide esmakordseks laadimiseks logi sisse.
projects-add = Lisa projekt
projects-create = Loo projekt
projects-personal-expense = Isiklik kulu
personal-expense-banner = Lisatud jaotisse Minu kulud
personal-create-signup = Loo konto
personal-default-name = Minu kulud
personal-start-line = Krüptitud sinu seadmetes.
personal-start-action = Loo Minu kulud
my-spending-prev-month = Eelmine kuu
my-spending-next-month = Järgmine kuu
my-spending-spent = Kulutasid
my-spending-groups = Grupid
my-spending-income = Tulud
my-spending-balance = Kuu saldo
my-spending-unconverted = Teise valuuta osad jäetakse kõrvale, kuni kurss on teada.
my-spending-empty = Sel kuul ei midagi
my-spending-empty-hint = Lisa kulu nupuga +. Sinu osad gruppides ilmuvad siia automaatselt.
my-spending-share-of = summast { $amount }
my-spending-uncounted = ei arvestata
payer-you = sina
expense-received-by = sai
counted-switch = Arvesta: Minu kulud
counted-switch-on = Sees: sinu osa liidetakse kohta Minu kulud
counted-switch-off = Väljas: sinu osa ei ilmu kohta Minu kulud
counted-groups = Arvestatavad grupid
counted-groups-intro = Sinu osa nendes gruppides liidetakse kohta Minu kulud ja eelarvetesse.
counted-groups-converted = { $from }, teisendatud valuutasse { $to }
counted-groups-encrypted = See valik on krüpteeritud sinu kontoga ja järgib sind sinu seadmetes.
counted-groups-empty = Selles seadmes pole veel ühtegi gruppi.
counted-save-failed = Valikut ei õnnestunud salvestada. Proovi uuesti.
budget-left = Jääk { $amount }
budget-over = Ületatud { $amount } võrra
budget-empty = Eelarvet pole
budget-define = Määra eelarve
budget-sheet-title = Eelarve
budget-average = Kesk. viimased 3 kuud: { $amount }
budget-month = Kuu eelarve
budget-per-day = umbes { $amount } päevas
budget-month-start = Kuu algab kuupäeval
off-budget = Eelarveväline
off-budget-undo = Tagasi eelarvesse
budget-rollover = Kanna ülejääk järgmisse kuusse
carry-spent = { $amount } arvestatud
month-day = { $day }. { $month }
budget-upcoming = Tulekul
budget-by-category = Kategooriate kaupa
budget-ceilings =
    { $count ->
        [0] Ülempiire pole
        [one] { $count } ülempiir
       *[other] { $count } ülempiiri
    }
my-spending-groups-read = Arvestatud gruppe: { $read }/{ $total }
budget-for = Eelarve { $category }
budget-alert = Hoiata mind 80 % juures
budget-alert-hint = Arvutatakse selles seadmes
budget-invalid = Vigane summa: { $category }.
budget-offline = Eelarveid saab salvestada ainult võrgus. Ühenda uuesti ja proovi uuesti.
budget-alert-near = { $category }: { $percent } % kuu eelarvest
budget-alert-over = { $category }: kuu eelarve ületatud
budget-total-near = { $percent } % kuu eelarvest
budget-total-over = Kuu eelarve ületatud
my-spending-search-summary =
    { $count ->
        [one] { $count } tulemus
       *[other] { $count } tulemust
    } · { $total } · isiklikud ja grupid, kõik kuud
projects-join = Liitu projektiga
projects-import-tricount = Impordi Tricountist
project-actions = Projekti toimingud

status-ongoing = Käimas
status-closed = Suletud
status-archived = Arhiveeritud

nav-help = Abi
nav-privacy = Privaatsuspoliitika
nav-terms = Kasutustingimused
nav-legal = Juriidiline teave

leave-project-title = Kas lahkud projektist?
leave-project-message = Kaotad sellest seadmest juurdepääsu. Kui ühtegi liiget ei jää, kustutatakse projekt ja kõik selle kulud jäädavalt.
leave-project-unsent = Saatmata muudatusi: { $count }. Projektist lahkumine kustutab need sellest seadmest.

add-project-title = Uus projekt
add-project-name-label = Projekti nimi
add-project-name-placeholder = Minu reis, Korterikaaslased 2024…
add-project-participants = Osalejad
add-project-offline = Võrguühenduseta ei saa projekti luua. Loo ühendus uuesti ja proovi uuesti.
add-project-name-required = Projektil peab olema nimi.
add-project-recovered = Varem loodud projekt „{ $name }“ taastati just. Vaata see üle, enne kui uue lood.
project-still-confirming = Äsja loodud projekti alles kinnitatakse. Proovi kahe minuti pärast uuesti.

join-link-label = Jagamislink
join-link-hint = Link sisaldab dekrüpteerimisvõtit - kopeeri see tervikuna.
join-invalid-link = See link ei kehti. Kleebi kogu jagamislink, kaasa arvatud osa pärast #-märki.
join-wrong-project = See link kuulub teisele projektile.

import-tricount-link-label = Tricounti link või võti
import-tricount-key-required = Sisesta Tricounti link või võti.
import-tricount-unimportable = Midagi ei imporditud: selles Tricountis on Tricounti kontoga liikmeid või summasid, mis ei klapi (mõjutatud kirjeid: { $count }).
projects-import = Impordi projekt
import-from-tricount = Tricountist
import-from-file = .json-failist
import-paste = Kleebi lõikelaualt
import-privacy = Loetakse selles seadmes. Iga kulu krüpteeritakse enne saatmist: server ei saa seda lugeda.
import-no-file = Faili veel pole?
import-copy-prompt = Kopeeri juhis AI-assistendile
import-guide = Vormingu juhend (inglise keeles)
import-assistant-hint = Kleebi juhis vestlusesse, seejärel oma kulud. Assistent loeb kõike: asenda nimed soovi korral initsiaalidega.
import-prompt-copied = Juhis kopeeritud
import-check-title = Kontrolli importi
import-new-project = { $currency } · uus projekt
import-export-copy = { $currency } · Countedi ekspordi koopia
import-participants = { $count ->
    [one] 1 osaleja
   *[other] { $count } osalejat
}
import-balances = Saldod pärast importi · { $count ->
    [one] 1 osaleja
   *[other] { $count } osalejat
}
import-see-all = Näita ülejäänud { $count }
import-count-expense = { $count ->
    [one] 1 kulu
   *[other] { $count } kulu
}
import-count-transfer = { $count ->
    [one] 1 ülekanne
   *[other] { $count } ülekannet
}
import-count-gain = { $count ->
    [one] 1 tulu
   *[other] { $count } tulu
}
import-no-entries = Kulusid pole
import-period = { $from } - { $to }
import-converted = Teisendatud valuutadest { $currencies }
import-inferred-categories = { $count ->
    [one] 1 kulu saab nime järgi kategooria.
   *[other] { $count } kulu saavad nime järgi kategooria.
}
import-cents-adjusted = { $count ->
    [one] 1 jaotus kohandati ühe sendi võrra.
   *[other] { $count } jaotust kohandati ühe sendi võrra.
}
import-legacy-negatives = { $count ->
    [one] 1 kirje säilitab negatiivse summa, nagu Countedi vanem versioon selle kirjutas.
   *[other] { $count } kirjet säilitavad negatiivse summa, nagu Countedi vanem versioon need kirjutas.
}
import-export-lost = Üle ei tule: korduvad kulud (juba loodud jäävad alles), kohandatud või ümbernimetatud kategooriad, emoji ja eelarved, kes millise osaleja endale võttis, kes iga kulu lisas. Server ei saa koopiat lugeda, vaid ainult oletada, et see kordab olemasolevat projekti.
import-removed-unknown = See eksport on vanemast versioonist: eemaldatud osalejad tulevad tagasi osalejatena.
import-compare = Võrdle oma arvestusega. Counted kontrollib, et iga kulu klapib, kuid ei saa teada, kas mõni summa on valesti loetud.
import-clear-clipboard = Tühjenda lõikelaud pärast importi
import-clear-clipboard-hint = Tühjendatakse ainult kopeeritud üksus, mitte klaviatuuri ajalugu.
import-clipboard-not-cleared = Lõikelauda ei õnnestunud tühjendada.
import-confirm = Impordi projekt
import-confirm-empty = Loo projekt
import-sending-title = Importimine
import-sent-count = Saadetud kirjed: { $sent } / { $total }
import-sending-hint = Kulud krüpteeritakse selles seadmes enne saatmist. Hoia Counted lõpuni avatuna.
import-failed-title = Import ebaõnnestus
import-failed-count = { $count ->
    [one] 1 probleem.
   *[other] { $count } probleemi.
} Midagi ei loodud. Paranda ja proovi uuesti.
import-entry = Kirje { $number }
import-entry-named = Kirje { $number } „{ $name }“
import-field-line = { $field }: { $message }
import-more-problems = ja veel { $count }
import-copy-problems = Kopeeri probleemid
import-copy-problems-hint = Kui faili kirjutas AI-assistent, kleebi need samasse vestlusesse: see oskab faili parandada. Muul juhul saada need sellele, kes sulle faili andis.
import-problems-copied = Probleemid kopeeritud
import-pick-again = Vali teine fail
import-paste-again = Kleebi uuesti
import-pick-file = Vali fail
import-field-project = Projekt
import-field-participants = Osalejad
import-field-name = Nimi
import-field-date = Kuupäev
import-field-amount = Summa
import-field-paid-by = Maksis
import-field-split = Kellele
import-field-type = Tüüp
import-field-currency = Valuuta
import-field-rate = Kurss
import-field-category = Kategooria
import-field-description = Märkus
import-problem-unknown-field = tundmatu väli „{ $key }“
import-problem-unknown-field-unnamed = välja nimi ei kuulu vormingusse
import-problem-missing-field = väli „{ $key }“ puudub
import-problem-null-field = „{ $key }“ on null
import-problem-duplicate-key = „{ $key }“ on samas objektis kirjas kaks korda
import-problem-wrong-shape = sellel väärtusel on vale tüüp
import-problem-shape-paid-by = peab olema nimi või nimede ja summadega objekt
import-problem-shape-split = peab olema nimede loend, {"{"}"amounts": ...{"}"} või {"{"}"parts": ...{"}"}
import-problem-not-a-participant = „{ $name }“ ei ole osaleja
import-problem-appears-twice = „{ $name }“ esineb kaks korda
import-problem-twins = „{ $first }“ ja „{ $second }“ võib omavahel segi ajada
import-problem-hidden = sisaldab nähtamatut märki ({ $char })
import-problem-too-many-marks = liiga palju diakriitilisi märke ühel tähel
import-problem-empty = on tühi
import-problem-too-long = pikem kui { $max } märki
import-problem-not-positive = peab olema positiivne arv
import-problem-amount-out-of-range = summa on lubatud vahemikust väljas
import-problem-too-many-decimals = rohkem kui kaks kümnendkohta
import-problem-bad-date = „{ $value }“ peab olema kujul AAAA-KK-PP
import-problem-date-out-of-range = { $value } on lubatud vahemikust väljas
import-problem-sum-mismatch = kogusumma ({ $total }) ei klapi summaga ({ $expected })
import-problem-bad-parts = osad peavad olema positiivsed arvud
import-problem-transfer-needs-split = ülekanne vajab välja „split“
import-problem-sends-and-receives = „{ $name }“ nii saadab kui ka saab selle ülekande
import-problem-currency-needs-rate = „currency“ vajab välja „rate“
import-problem-same-currency = „{ $code }“ on projekti valuuta
import-problem-unknown-currency = tundmatu valuuta „{ $code }“
import-problem-bad-rate = kurss peab olema positiivne arv
import-problem-converted-out-of-range = teisendatud summa on lubatud vahemikust väljas
import-problem-conversion-mismatch = summa ei klapi algse summa ja kursi korrutisega
import-problem-unknown-category = tundmatu kategooria „{ $id }“
import-problem-unknown-type = tundmatu tüüp „{ $value }“
import-problem-too-many-entries = liiga palju kirjeid: { $count }, kuni 5000
import-problem-too-many-people = { $count } inimest, kuni 100
import-problem-no-people = osalejaid pole
import-problem-file-total = kirjete kogusumma ületab 10 000 000 000 000
import-problem-row-unreadable = eksporditud andmetest ei saanud lugeda: ekspordi projekt uuesti seadmest, kus see avaneb
import-refused-too-large = Fail või kopeeritud tekst on suurem kui 5 MB. Jaga see kaheks projektiks.
import-refused-not-text = See ei ole tekst. Salvesta see uuesti .json-failina.
import-refused-no-code = Lõikelaual pole impordikoodi. Kopeeri assistendi kogu vastus ja puuduta siis „Kleebi uuesti“.
import-refused-prompt = Lõikelaual on juhis, mitte assistendi vastus. Kleebi juhis vestlusesse oma assistendiga, lisa oma kulud, kopeeri siis selle kogu vastus ja puuduta „Kleebi uuesti“.
import-refused-problem-list = Lõikelaual on probleemide loend. Kleebi see vestlusesse assistendiga ja kopeeri siis selle parandatud vastus.
import-refused-tricount = Lõikelaual on Tricounti link. Kasuta selle asemel valikut „Tricountist“.
import-refused-cut-off = Vastus tundub katkenud. Palu assistendilt teksti asemel .json-faili.
import-refused-malformed = Tekst on vigane real { $line }, veerus { $column }. Sageli puudub koma või jutumärk. Palu assistendilt fail uuesti.
import-refused-too-complex = Tekst on liiga sügavalt pesastatud või liiga pikk real { $line }, veerus { $column }.
import-refused-not-counted = See ei ole Countedi impordifail.
import-refused-newer-version = See fail on uuemast versioonist: uuenda Countedit.
import-refused-unreadable = Faili ei õnnestunud lugeda. Salvesta see uuesti .json-failina.
import-clipboard-empty = Lõikelaual pole teksti. Kopeeri vastus uuesti. Paroolihaldurist kopeeritud parooli ei loeta kunagi.
import-clipboard-denied = Counted ei saanud lõikelauda lugeda. Luba kleepimine, kui seda küsitakse, või vali fail.
import-clipboard-denied-ios = Counted ei saanud lõikelauda lugeda. Luba see jaotises Seaded > Counted > Kleebi teistest rakendustest või vali fail.
import-clipboard-blocked-web = Counted ei saanud lõikelauda lugeda. Luba lõikelaud selle saidi seadetes või vali fail.
import-unfinished = Import pole lõpetatud. Saldod on puudulikud, kuni see lõpeb.
import-resume = Jätka
import-resume-wrong-file = See ei ole fail, millest see import algas. Vali sama fail uuesti või kopeeri sama tekst.
import-resume-tricount-changed = See Tricount on pärast impordi algust muutunud. Lahku projektist ja impordi see uuesti.
import-elsewhere = Import käib teises seadmes. Saldod on puudulikud, kuni see lõpeb. Ava projekt hiljem uuesti.
import-finish-anyway = Lõpeta ikkagi
import-finish-anyway-warning = Mõned kirjed võivad puududa. Projekt näitab imporditud osa saldosid.

### Expenses

save = Salvesta
saving = Salvestamine…
adding = Lisamine…
link-copied = Link kopeeritud
missing-encryption-key = Krüpteerimisvõti puudub.
missing-encryption-key-title = Krüpteerimisvõti puudub
missing-encryption-key-hint = Kasutatud link ei sisalda selle projekti dekrüpteerimiseks vajalikku võtit. Kasuta täielikku linki, mille projekti looja jagas.
project-locked-hint = Sellel seadmel pole selle projekti võtit. Avamiseks ava selle jagamislink.
expenses-unreadable = Mõnda kirjet ei saa sellel seadmel lugeda ja need pole summadesse arvestatud. Nende nägemiseks uuenda rakendust.
project-unlock = Ava lukust
project-no-local-data-hint = Selle projekti andmete esmakordseks laadimiseks logi sisse.
project-gone-title = Seda projekti enam pole
project-gone-hint = See kustutati, kui viimane liige lahkus. Jagamislink enam ei tööta, isegi kui selle uuesti avad.

expense-add = Lisa kulu
transfer-add = Lisa ülekanne
expense-edit-title = Muuda kulu
expense-category = Kategooria
expense-category-auto = Auto · { $emoji }
emoji-picker-label = Emoji
emoji-none = Ilma emojita
expense-currency = Summa valuuta
amount-op-add = Pluss
amount-op-subtract = Miinus
amount-op-multiply = Korruta
amount-op-divide = Jaga
amount-op-equals = Võrdub
amount-op-done = Valmis
expense-rate = Vahetuskurss (valikuline)
expense-rate-hint = Jäta tühjaks, et kasutada Euroopa Komisjoni (InforEuro) kurssi kuule { $month }: 1 { $from } = { $rate } { $to }.
expense-rate-invalid = Sisesta vahetuskurss, mis on suurem kui 0.
expense-rate-unavailable = Automaatset kurssi pole - sisesta see käsitsi.
expense-delete-title = Kustuta kulu
expense-delete-message = „{ $name }“ kustutatakse jäädavalt. Seda ei saa tagasi võtta.
expense-inconsistent-amounts = Summad ei klapi
expenses-empty = Kulusid pole
expenses-show-more = Näita rohkem ({ $count } veel)

expense-type-expense = Kulu
expense-type-transfer = Ülekanne
expense-type-gain = Tulu
expense-type-group = Tüüp
expense-paid-by = maksis
expense-sent-by = saatis

expense-name-required = Nimi on kohustuslik.
expense-amount-not-positive = Summa peab olema suurem kui 0.
expense-amount-unclear = Ebaselge summa. Kontrolli punast.
expense-no-payer = Vali vähemalt üks maksja.
expense-no-debtor = Vali vähemalt üks võlgnik.
expense-invalid-date = See kuupäev ei kehti.
expense-payers-mismatch = Maksjate summa on { $sum }, mis ei klapi kulu summaga ({ $total }).
expense-debtors-mismatch = Võlgnike summa on { $sum }, mis ei klapi kulu summaga ({ $total }).

participants-none = Mitte keegi
participants-everyone = Kõik ({ $count })
participants-some = { $count } / { $total }
participants-select-all = Vali kõik
participants-by-shares = Osade kaupa
split-amounts = Summad
participants-remaining = { $amount } jäänud
participants-over-by = { $amount } üle
participants-who-paid = Kes maksis?
participants-who-received = Kes sai?
participants-who-transfers = Kes kannab üle?
participants-who-receives = Kes saab?
participants-for-whom = Kellele?

stats-total-expenses = Kulud kokku
stats-my-expenses = Minu kulud

tab-expenses = Kulud
tab-balance = Saldo
tab-reimbursements = Tasaarveldus
balance-gets-back = Saab tagasi
balance-owes = Võlgneb
balance-settled = Tasaarveldatud
reimbursements-empty-title = Kõik tasaarveldatud!
reimbursements-empty-hint = Tasaarvelduse soovitused ilmuvad siia, kui arved ei klapi
reimbursement-owes = { $debtor } võlgneb { $creditor }
reimbursement-record = Tasaarvelda
settlement-recorded = Tasaarveldus salvestatud.
reimbursement-pay-with = Maksa
reimbursement-pay-shared-by-title = Jaganud { $name }
reimbursement-pay-check-recipient = Enne saatmist kontrolli saaja nime, mida su rakendus näitab.
reimbursement-pay-title = Maksa { $name }
reimbursements-mine-title = Sina võlgned
reimbursements-others-title = Muud tagasimaksed
copy = Kopeeri

user-selection-title = Milline osaleja sina oled?
user-selection-hint = Vali loendist oma nimi.
user-selection-required = Palun vali osaleja.
identity-claimed = Seotud kontoga
identity-claimed-by = { $name } konto
identity-taken-repick = Teine konto on võtnud endale osaleja, keda sa kasutasid. Palun vali teine.
participant-gone-repick = Osaleja, keda sa kasutasid, on projektist eemaldatud. Palun vali teine.

edit-project-title = Muuda projekti
edit-project-new-badge = uus
edit-project-deferred-new-members = uute liikmete lisamine
edit-project-deferred-removals = liikmete eemaldamine
edit-project-offline-deferred = Võrguühenduseta: { $items } rakendatakse ühenduse taastumisel.

export-failed = Eksport ebaõnnestus: { $reason }

history-expense-added = Kulu lisatud: { $name }
history-expense-edited = Kulu muudetud: { $name }
history-expense-deleted = Kulu kustutatud: { $name }
move-expense = Teisalda projekti
move-expense-title = Teisalda…
move-current = Praegune
move-converted = { $currency }, kuu kursiga arvestatud
move-note-personal = Järgmises etapis valid, kes maksis ja kelle eest. Kulu lahkub jaotisest Minu kulud.
move-note-group = Kulu lahkub projektist { $project } kõigi liikmete jaoks ja grupi saldo arvutatakse ümber. Järgmises etapis valid, kes maksis ja kelle eest.
move-banner = { $from } → { $to }
move-submit = Teisalda
move-done = Kulu teisaldati projekti { $project }
history-expense-moved = Kulu teisaldati teise projekti: { $name }
personal-badge = Isiklik
move-members =
    { $count ->
        [one] { $count } liige
       *[other] { $count } liiget
    }
history-project-edited = Projekt muudetud: { $name }
history-name-changed = Nimi: „{ $from }“ → „{ $to }“
history-description-added = Kirjeldus lisatud: „{ $value }“
history-description-removed = Kirjeldus eemaldatud: „{ $value }“
history-description-changed = Kirjeldus: „{ $from }“ → „{ $to }“

### Sweep

field-amount = Summa
expense-name-placeholder = Restoran, toidupood…
name-suggestions = Soovitused
expense-actions = Kulu toimingud
expense-your-share = Sinu osa
expense-your-share-value = Sinu osa: { $amount } { $currency }
expense-share-percent = { $percent }%
expense-added-by = Lisas { $name }, { $date }
expense-inconsistent-detail = Summad ei klapi: makstud { $paid }, võlgu { $owed }, kulu suurus { $total }. Parandamiseks muuda kulu.
missing-access-key = Juurdepääsuvõti puudub. Ava see projekt selle jagamislingi kaudu.
filter-all = Kõik
filter-my-payments = Minu maksed
filter-my-debts = Minu võlad
expense-filter-group = Filter
expenses-search = Otsi kulusid
expenses-no-match = Ükski kulu ei sobi.
expenses-search-open = Otsi
expenses-search-clear = Tühjenda otsing
expenses-search-summary =
    { $count ->
        [one] { $count } tulemus
       *[other] { $count } tulemust
    } · { $total } · kõik kuud
participants-shares-for = { $name } osad
participants-amount-for = { $name } summa
participants-unfix = Ava { $name } summa lukustus
reimbursement-add = Lisa tasaarveldus
project-forget = Eemalda minu loendist
project-history-title = Ajalugu
history-kind-add = Lisatud
history-kind-delete = Kustutatud
history-kind-edit = Muudetud
export = Ekspordi
export-json = Ekspordi JSON
export-csv = Ekspordi CSV
share-link = Jaga
copy-link = Kopeeri link
in-app-browser = Jätka oma brauseris: see rakendus võib projekti kaotada.
copy-link-failed = Linki ei õnnestunud kopeerida
open-in-app = Ava rakenduses
not-found-title = Lehte ei leitud
not-found-back = Tagasi projektide juurde

### Charts

charts-period = Periood
period-all = Kõik
period-month = Kuu
period-3months = 3 kuud
period-year = Aasta
period-custom = Kohandatud
charts-tab-categories = Kategooriad
charts-tab-trends = Trendid
charts-total-spent = Kokku kulutatud
charts-avg-per-person = Keskm. inimese kohta
charts-expense-count =
    { $count ->
        [one] { $count } kulu
       *[other] { $count } kulu
    }
charts-nothing-to-show = Pole midagi näidata
charts-my-share-skipped =
    { $count ->
        [one] 1 projekti ei arvestata - osalejat pole valitud või selle andmed ei laadinud.
       *[other] { $count } projekti ei arvestata - osalejat pole valitud või nende andmed ei laadinud.
    }

### Categories

category-food = Toit
category-transport = Transport
category-accommodation = Majutus
category-leisure = Vaba aeg
category-shopping = Ostud
category-services = Teenused
category-parties-gifts = Peod ja kingitused
category-other = Muu
categories-manage = Halda kategooriaid
categories-title = Kategooriad
categories-yours = Sinu kategooriad
categories-builtin = Vaikimisi
categories-add = Lisa kategooria
categories-in-parent = kategoorias { $parent }
categories-renamed-from = ümber nimetatud · algselt { $name }
categories-hidden-hint = peidetud · kulud lähevad kategooriasse { $other }
categories-always-shown = alati nähtav
categories-hidden = Peidetud
categories-new = Uus kategooria
categories-edit = Muuda kategooriat
categories-parent = Arvestatakse kategoorias
categories-parent-hint = Kõigi sinu projektide statistikas arvestatakse { $name } kategoorias { $parent }.
categories-create = Loo
categories-hide = Peida see kategooria
categories-hide-hint = Selle kulud kuvatakse kõigile liikmetele kategoorias { $other }.
categories-delete-title = Kas kustutada „{ $name }”?
categories-delete-body = Asjaomased kulud ({ $count }) lähevad tagasi kategooriasse { $parent }. Ühtegi kulu ei kustutata.
categories-delete-body-unknown = Selle kulud lähevad tagasi kategooriasse { $parent }. Ühtegi kulu ei kustutata.
categories-delete-warning = Kategooria kaob kõigi projekti liikmete jaoks.
categories-summary-created = Loodud: { $count }
categories-summary-renamed = Ümber nimetatud: { $count }
categories-summary-hidden = Peidetud: { $count }
categories-summary-default = Omi kategooriaid pole
categories-offline = Kategooriaid saab hallata ainult võrgus. Ühenda uuesti ja proovi uuesti.
categories-error-too-many = Projektis saab olla kuni 20 oma kategooriat.
categories-error-full = Projekt on jõudnud kategooriate piirini.
categories-error-name = Anna kategooriale nimi.
categories-error-missing = Seda kategooriat on vahepeal muudetud. Sulge ja proovi uuesti.
history-category-created = Kategooria loodud: { $name }
history-category-edited = Kategooria muudetud: { $name }
history-category-deleted = Kategooria kustutatud: { $name }
default-shares-title = Vaikejaotus
default-shares-caption = Vaikeosad kulu lisamisel
default-shares-less = Üks osa vähem: { $name }
default-shares-more = Üks osa rohkem: { $name }
default-shares-count =
    { $count ->
        [one] { $count } osa
       *[other] { $count } osa
    }
charts-project = Projekt
charts-all-projects = Kõik projektid
charts-date-from = Alates
charts-date-to = Kuni
charts-total = Kokku
charts-tab-people = Inimesed
charts-tab-projects = Projektid
charts-scope = Kelle kulud
charts-scope-group = Grupp
charts-scope-me = Mina
charts-currency = Valuuta
charts-my-share = Minu osa
charts-share-of-total = { $pct }% summast { $total }
charts-i-paid = Maksin
charts-paid-more = { $amount } rohkem kui minu osa
charts-paid-less = { $amount } vähem kui minu osa
charts-paid-even = Täpselt minu osa
charts-part-title = Sinu osa igas kategoorias
charts-part-desc = Hall on grupi kulu, värv sinu tarbitu.
charts-breakdown-title = Jaotus kategooriate kaupa
charts-breakdown-desc = Puuduta sektorit või rida, et näha kulusid.
charts-of-total = { $amount } / { $total }
charts-show-all = Näita kõiki ({ $count })
charts-show-less = Näita vähem
charts-spend-title = Kulud ajas
charts-group-by = Rühmita
bucket-day = Päev
bucket-week = Nädal
bucket-month = Kuu
charts-avg = kesk.
charts-cat-title-day = { $category }, päev päeva järel
charts-cat-title-week = { $category }, nädal nädala järel
charts-cat-title-month = { $category }, kuu kuu järel
charts-cat-desc = Vali kategooria, et seda ajas jälgida.
charts-running-title = Kogusumma
charts-running-desc = Alates { $date }.
charts-avg-per-day = { $amount } / päevas keskmiselt
charts-avg-per-week = { $amount } / nädalas keskmiselt
charts-avg-per-month = { $amount } / kuus keskmiselt
charts-people-title = Kes grupi kinni maksis
charts-people-desc = Mida igaüks maksis, kõrval see, mida ta tarbis.
charts-paid = Makstud
charts-fair-share = Õiglane osa
charts-you = (sina)
charts-net-more = maksis rohkem
charts-net-less = maksis vähem
charts-balance-title = Sinu saldo ajas
charts-balance-desc = Joonest kõrgemal võlgneb grupp sulle. Allpool võlgned sina grupile.
charts-owed = Sulle võlgnetakse
charts-owe = Sa võlgned
charts-projects-title = Sinu osa projektide kaupa
charts-projects-desc = Summad on valuuta kaupa.
history-empty = Sündmusi pole
history-by = { $name }
not-found-hint = Seda lehte pole olemas või see on teisaldatud.
payers-title-paid-by = Maksis
payers-title-sender = Saatja
payers-title-received-by = Sai
gain-rule-notice = Nüüdsest võlgneb see, kes saab tulu, teistele nende osa. Selle grupi saldod muutusid ja tasaarveldatud grupis võib jälle võlgu olla: tasu need ülekandega.
gain-rule-notice-dismiss = Selge
debtors-title-debtors = Võlgneb
debtors-title-recipients = Saajad
debtors-title-beneficiaries = Kasusaajad
debtors-title-for = Kellele
debtors-title-recipient = Saaja
expense-split-between = jagatud { $count } vahel
expense-people =
    { $count ->
        [one] { $count } inimene
       *[other] { $count } inimest
    }

### Welcome

welcome-title = Sinu arvepidamine ei puutu kellessegi teise.
welcome-subtitle = Jaga kulusid sõpradega.
welcome-note = Tasuta. Kontot pole vaja. Reklaame pole.
welcome-link-title = Üks link ja kõik saavad osaleda.
welcome-link-body = Kellelgi pole vaja kontot luua.
welcome-link-account = Konto? Pole kunagi kohustuslik. Sellega leiad oma projektid teisest seadmest, kutsud sõpru rakendusest ja jagad oma makseandmeid.
welcome-demo-project = Nädalavahetus Lyonis
welcome-private-title = Keegi ei saa sinu arveid lugeda. Isegi mitte meie.
welcome-private-body = Nimed, summad, projektid: kõik krüpteeritakse sinu seadmes. Võti on ainult sinul.
welcome-private-names = Nimed
welcome-private-amounts = Summad
welcome-private-projects = Projektid
welcome-scan-title = Pildista tšekki.
welcome-scan-body = Summa, kuupäev ja kategooria täituvad ise. Kõik toimub sinu telefonis. Fotot ei säilitata.
welcome-eu-title = 100% Euroopa
welcome-no-ads = Ei reklaame
welcome-no-trackers = Ei jälgijaid
welcome-step = Samm { $current }/{ $total }
welcome-next = Edasi
welcome-skip = Jäta vahele
welcome-start = Alusta
welcome-how-it-works = Kuidas see täpselt töötab?

### Help

help-intro = Levinud küsimus? Vastuse avamiseks puuduta.
help-create-project-q = Kuidas projekti luua?
help-create-project-a = Puuduta avakuval all olevat nuppu +. Anna projektile nimi, vali valuuta ja ongi valmis.
help-add-participants-q = Kuidas osalejaid lisada?
help-add-participants-a = Ava projekt ja lisa osalejad liikmete loendist. Iga osaleja võib kulu eest maksta või selle eest võlgu olla.
help-share-project-q = Kuidas projekti jagada?
help-share-project-a = Jaga projekti URL-i (aadressiribal olevat). Igaüks, kel on link, saab projekti vaadata ja muuta.
help-add-expense-q = Kuidas kulu lisada?
help-add-expense-a = Puuduta projektis +, sisesta summa, määra, kes maksis ja kelle vahel jagada. Võid valida ka tänasest erineva kuupäeva.
help-types-q = Mis vahe on kulul, ülekandel ja tulul?
help-types-expense = - ühe inimese tehtud ost, mis jagatakse mitme vahel.
help-types-transfer = - tagasimakse ühelt inimeselt teisele, ilma jagamiseta.
help-types-gain = - saadud raha (tagastus, kingitus), mis kuulub mitmele inimesele: kes selle sai, võlgneb teistele nende osa.
help-gain-filter-q = Kust leian tulu filtritest?
help-gain-filter-a = Tulu, mille sina said, on all „Minu võlad“: võlgned teistele nende osa. Tulu, milles sul on osa, on all „Minu maksed“.
help-past-date-q = Kas kulu saab dateerida minevikku?
help-past-date-a = Jah, kuupäevaväli on vaba. Kirje loomise aeg salvestatakse eraldi.
help-who-owes-q = Kuidas Counted arvutab, kes kellele võlgneb?
help-who-owes-a = Counted arvutab iga osaleja netosaldo (mida ta ette maksis miinus mida võlgneb) ja pakub siis lühima ülekannete jada, mis kõik tasaarveldab.
help-minimal-transfers-q = Miks on soovitatud ülekannete arv minimaalne?
help-minimal-transfers-a = Algoritm seob esmalt saldod, mis täpselt tasakaalustuvad, ja käib siis ülejäänud läbi suurimast võlausaldajast suurima võlgnikuni. Tulemus: vähem ülekandeid kõige tasaarveldamiseks.
help-import-tricount-q = Kuidas projekti Tricountist importida?
help-import-tricount-a = Puuduta avakuval all olevat nuppu „+“ ja seejärel
help-import-tricount-b = Kleebi imporditava Tricounti jagamislink.
help-import-json-q = Kuidas importida kulusid teisest rakendusest või arvutustabelist?
help-import-json-a = Counted loeb oma impordivormingus JSON-faili ja AI-assistent oskab selle kirjutada peaaegu millest tahes. Puuduta „+“, seejärel „Impordi projekt“ ja „Kopeeri juhis AI-assistendile“ või vali fail, mis sul juba on.
help-encryption-q = Kas minu andmed on krüpteeritud?
help-encryption-a = Jah. Counted ühendab kaks tagatist:
help-encryption-e2ee-term = Otsast otsani krüpteerimine
help-encryption-e2ee-def = - kõik sinu ja serveri vahel liigub krüpteeritult.
help-encryption-zero-term = Nulljuurdepääs
help-encryption-zero-def = - sina krüpteerid andmed enne saatmist ja server salvestab ainult šifreeritud teksti. Meil pole võimalust seda lugeda.
help-encryption-see = Üksikasju vaata
help-forgot-password-q = Mis juhtub, kui parooli unustan?
help-forgot-password-warning = Keegi ei saa seda sinu eest taastada.
help-forgot-password-a = Sinu parool kaitseb sinu krüpteerimisvõtmeid ja seda ei saadeta meile kunagi: keegi - ka mitte meie - ei saa sinu projekte sinu eest dekrüpteerida. Hoia seda kindlas kohas, ideaalis paroolihalduris.
help-forgot-password-recovery = Seadetes loodud taastevõtmega valid uue parooli ja saad kõik tagasi. Ilma taastevõtmeta kustutab unustatud parool sinu eelistused, makseandmed ja sõprade koodid.
help-archive-delete-q = Kuidas projekti arhiveerida või kustutada?
help-archive-delete-a = Ava projekti kuval menüü ja vali
help-archive-delete-b = et see peita, kuid alles hoida. Projekt kustutatakse lõplikult, kui viimane liige sellest lahkub.
help-delete-account-q = Kuidas oma kontot kustutada?
help-delete-account-a = Ava Seaded ja kasuta „Kustuta minu konto“. See toimub kohe ja seda ei saa tagasi võtta.
help-contact = Veel küsimusi? Kirjuta meile aadressil

# Receipt scanning (mobile only)
expense-scan = Skanni tšekk
scan-in-progress = Tšeki lugemine…
scan-error-capture = Fotot ei õnnestunud teha. Proovi uuesti või sisesta kulu käsitsi.
scan-error-unreadable = Sellel tšekil pole midagi loetavat. Sisesta kulu käsitsi.
scan-check-amount = Kontrolli kogusummat - see ei olnud selgelt trükitud.
scan-take-photo = Tee foto
scan-choose-photo = Vali foto
expense-converted-from = Makstud { $amount } { $from } · 1 { $from } = { $rate } { $to }
project-currency = Valuuta
project-currency-locked = Valuuta määratakse projekti loomisel.
currency-search = Otsi valuutat

update-required-title = Vajalik on uuendus
update-required-body = See Countedi versioon on serveriga suhtlemiseks liiga vana. Rakenduse kasutamise jätkamiseks uuenda seda.
update-required-button = Uuenda

notifications-label = Teavitused
notifications-title = Teavitused
notifications-empty = Midagi uut pole
notifications-reminder = Sa võlgned { $amount } projektis { $project }

friends-title = Sõbrad
friends-signedout-title = Kutsu sõpru ilma lingita
friends-add-title = Lisa sõber
friends-add-from-project = Lisa sõbraks
friends-status-friend = Sõbrad
friends-status-sent = Saadetud
friends-request-sent = Kutse saadetud
friends-no-account-key = Sõprade haldamiseks selles seadmes logi uuesti sisse.
friends-incoming-title = Kutsed
friends-accept = Võta vastu
friends-decline = Keeldu
friends-list-title = Minu sõbrad
friends-remove = Eemalda
friends-remove-confirm-title = Eemalda sõber
friends-remove-confirm-message = { $email } ei ole enam sinu sõprade seas ja sina tema omade seas. Kumbki teist saab hiljem uue taotluse saata.
friends-no-key = Pole veel valmis
friends-key-mismatch = Server saatis sinu kontole avaliku võtme, mis ei sobi sinu privaatvõtmega. Sinu turvakood on peidetud ja kutsed on selles seadmes välja lülitatud: keegi võib serveriga manipuleerida.
keypair-mismatch = Võtmed, mille server sinu konto jaoks saatis, ei klapi selle seadme omadega. Kutsed ja võtmevahetused on siin välja lülitatud, kuni need klapivad: keegi võib serverit manipuleerida.
friends-outgoing-title = Saadetud
friends-notify = Anna sõnumiga teada
friends-notify-message = Võtan Countedi kasutusele meie ühiste kulude jaoks. Tasuta registreerumine lehel https://counted.fr aadressiga { $email }: minu sõbrakutse ootab seal.
friends-notify-copied = Sõnum kopeeritud
friends-notify-copy-failed = Sõnumit ei õnnestunud kopeerida
guests-hint-later = Hiljem
invite-friends-title = Kutsu sõpru
invite-friends-hint = Projekti võti krüpteeritakse iga sõbra jaoks selles seadmes. Server ei näe seda kunagi.
invite-friends-empty = Kutsutavaid sõpru veel pole.
invite-friends-button = Kutsu
invite-sent = { $count ->
    [one] Kutse saadetud
   *[other] { $count } kutset saadetud
}
invitation-badge = Kutse
invitation-to = Liitu projektiga „{ $name }“
invitation-to-unnamed = Liitu projektiga
invitation-unreadable = Seda kutset ei saa selles seadmes avada
invitation-from = Saatja: { $email }
invitation-accept = Liitu
invitation-decline = Keeldu

# Participants in the create and edit modals, and the "who are you?" picker - see
# docs/plans/friends.md §11.
participants-you-badge = Sina
participants-others = Teised osalejad
participants-removed = Eemaldatud
participant-restore = Taasta
participants-duplicate = „{ $name }“ on juba loendis.
participants-input-label = Lisa sõber või kirjuta nimi
participants-input-placeholder = Sõber või mis tahes nimi
participants-suggest-friend = Sõber · liitub nimega „{ $name }“, saab kutse
participants-suggest-not-ready = Sõber · pole veel valmis
participants-suggest-guest = Lisa „{ $text }“
participants-suggest-guest-sub = Külaline
participants-friends = Sinu sõbrad
participants-all-friends = Kõik sõbrad
participants-invite-badge = Kutsu
participants-guest-badge = Külaline
participants-rename = Nimeta ümber: { $name }
participants-remove = Eemalda: { $name }
participants-rename-label = Uus nimi
participants-rename-save = Salvesta nimi
participants-rename-hint = Nimi, mida kõik selles projektis näevad. Kutse läheb endiselt aadressile { $email }.
participants-invited-badge = Kutsutud
participants-invited-sub = { $email } · pole veel vastu võetud
participants-invited-pending = Kutset pole veel vastu võetud
participants-unlinked = Pole kontoga seotud
add-project-create-invite = Loo ja kutsu: { $count }
edit-project-save-invite = Salvesta ja kutsu: { $count }
edit-project-you-are = Selles projektis oled sa { $name }
edit-project-no-identity = Sa pole veel valinud, kes sa oled
edit-project-switch = Vaheta
edit-project-choose = Vali
invite-failed = Neid kutseid ei õnnestunud saata: { $emails }
invite-waiting = Need sõbrad peavad Countedi korra avama, enne kui neid saab kutsuda: { $emails }
key-offer-title = Kas avada { $name }?
key-offer-body = Said sellele projektile uue juurdepääsu. Võta see vastu, kui see tuleb kelleltki, keda tunned.
key-offer-use = Ava
invite-again = Kutsu uuesti
friend-picker-title = Lisa sõpru
user-selection-invited-hint = { $email } kutsus sind projekti „{ $project }“.
user-selection-suggested = Soovitatud
user-selection-suggested-sub = { $email } lisas sind selle nimega
user-selection-confirm-as = Mina olen { $name }
user-selection-missing = Sinu nime pole siin? Palu osalejal sind projekti seadetes lisada.

## Korduvad kulud

repeat-label = Korda
repeat-none = Ei kordu
repeat-weekly = Iga nädal
repeat-biweekly = Iga 2 nädala tagant
repeat-monthly = Iga kuu
repeat-quarterly = Iga 3 kuu tagant
repeat-yearly = Iga aasta
repeat-every-weeks = Iga { $count } nädala tagant
repeat-every-months = Iga { $count } kuu tagant
repeat-every-years = Iga { $count } aasta tagant
repeat-custom = Kohandatud…
repeat-every = Intervall:
repeat-unit-weeks = nädalat
repeat-unit-months = kuud
repeat-unit-years = aastat
repeat-on-weekday = päeval: { $weekday }
repeat-on-day = kuu { $day }. päeval
repeat-on-day-month = { $day }. { $month }
repeat-month-end = Lühematel kuudel langeb see viimasele päevale.
repeat-ends = Lõpeb
repeat-ends-never = Mitte kunagi
repeat-ends-on = Kuupäeval
repeat-ends-after = Pärast
repeat-fewer = Vähem
repeat-more = Rohkem
repeat-last-on = viimane { $date }
repeat-variable = Summa muutub iga kord
repeat-variable-hint = Iga kord lisatakse viimase summaga ja märgitakse „kinnitamiseks”.
repeat-done = Valmis
repeat-no-end = Lõputa
repeat-until = Kuni { $date }
repeat-occurrences = Kordusi: { $count }
repeat-offline = Vajab ühendust. Kulu ennast saab siiski lisada.
repeat-foreign = Kordub summas { $amount } { $currency }, arvestatud korra tänase kursiga. Saad hoiatuse, kui kurss muutub üle 5 %.
repeat-backfill = Algab minevikus. Praegu lisatud kulud: { $count }.
add-and-repeat = Lisa ja korda
weekday-1 = esmaspäev
weekday-2 = teisipäev
weekday-3 = kolmapäev
weekday-4 = neljapäev
weekday-5 = reede
weekday-6 = laupäev
weekday-7 = pühapäev
recurring-title = Korduvad kulud
recurring-strip = Korduvad kulud: { $count }
recurring-next = Järgmine: { $name }, { $date }
recurring-to-confirm = Kinnitada: { $count }
recurring-per-month = Kuus umbes
recurring-your-share = Sinu osa
recurring-active = Aktiivsed
recurring-paused = Peatatud
recurring-finished = Lõppenud
recurring-paid-by = maksab { $name }
recurring-next-on = Järgmine { $date }
recurring-progress = { $done } / { $total }
recurring-rate-badge = Kurss muutus { $percent } %
recurring-empty = Midagi ei kordu veel. Vali kulu lisamisel „Korda”: üür, tellimused, arved.
recurring-next-ones = Järgmised
recurring-added-so-far = Seni lisatud
recurring-set-up-by = Lõi
recurring-pause = Peata
recurring-resume = Jätka
recurring-stop = Lõpeta kordamine
recurring-stop-title = Lõpetada „{ $name }”?
recurring-stop-message = See ei kordu enam. Juba lisatud kulud jäävad alles.
recurring-resume-title = Jätkata „{ $name }”?
recurring-resume-message = Järgmine { $date }. Pausi ajal vahele jäänud kuupäevi ei lisata.
recurring-edit-title = Muuda korduvat kulu
recurring-edit-banner = Muudatused kehtivad alates { $date }. Juba lisatud kulud jäävad samaks.
recurring-next-on-label = Järgmine
recurring-next-too-early = Järgmine kuupäev peab olema pärast viimast juba lisatud kulu.
recurring-use-stop = Selle lõpetamiseks kasuta korduva kulu juures „Lõpeta kordamine”.
recurring-drift = { $currency } kurss on loomisest saadik muutunud { $percent } %. Iga kord lisatakse endiselt summas { $amount } { $project_currency } (1 { $currency } = { $rate }). Tänase kursiga oleks see { $today_amount } { $project_currency }.
recurring-use-rate = Kasuta tänast kurssi
recurring-keep = Jäta { $amount } { $currency }
recurring-added = Lisatud korduvad kulud: { $count }
recurring-blocks-removal = Osalejat { $name } ei saa veel eemaldada: kuulub kuludesse { $rules }. Eemalda { $name } neist või lõpeta need ja salvesta uuesti.
history-recurring-added = Lisatud automaatselt: { $name } ({ $date })
history-recurring-created = Korduv kulu loodud: { $name }
history-recurring-edited = Korduv kulu muudetud: { $name }
history-recurring-paused = Korduv kulu peatatud: { $name }
history-recurring-resumed = Korduv kulu jätkub: { $name }
history-recurring-stopped = Korduv kulu lõpetatud: { $name }
occurrence-recurring = Korduv kulu
occurrence-auto = Lisatud automaatselt korduvast kulust.
occurrence-auto-next = Lisatud automaatselt korduvast kulust. Järgmine { $date }.
occurrence-auto-stopped = Lisatud automaatselt korduvast kulust, mis on vahepeal lõpetatud.
occurrence-manage = Halda
estimate-badge = Kinnitada
planned-badge = Plaanitud
catch-up-add = Lisa { $day }
evening-reminder-offer = Meeldetuletus kell { $time }?
evening-reminder-no = Ei, aitäh
evening-reminder-yes = Jah
evening-reminder-title = Õhtune meeldetuletus
evening-reminder-time = Meeldetuletuse aeg
evening-reminder-text = Kas täna oli kulusid?
category-parts-title = Mitu kategooriat
category-parts-single = Ainult üks
category-parts-add = Kategooria
category-parts-too-much = Kategooriate summa on kogu summaga võrdne või suurem.
category-parts-row = { $category } · { $count } kategooriat
wallets-title = Kaardid ja kontod
wallets-unspecified = Määramata
wallets-groups = Grupid
wallets-error-too-many = Kuni kaheksa: arhiveeri enne üks.
wallet-sheet-title = Kaart või konto
wallet-deferred = Kuine arveldus
wallet-debit-day = Arvelduspäev
wallet-debit-on = Maha võetakse { $day }. { $month }
wallet-paid-with = Makseviis
wallet-archive = Arhiveeri
wallets-offline = Kaarte ja kontosid saab hallata ainult võrgus. Ühenda uuesti ja proovi uuesti.
wallets-error-name = Anna sellele nimi.
wallets-error-missing = Seda on vahepeal muudetud. Sulge ja proovi uuesti.
history-wallet-added = Kaart või konto lisatud: { $name }
history-wallet-edited = Kaart või konto muudetud: { $name }
history-wallet-archived = Kaart või konto arhiveeritud: { $name }
expense-pending = Ootel
estimate-title = Summa vajab kinnitamist.
estimate-body = Lisatud eelmise summaga. Sisesta õige, kui see selgub.
estimate-confirm = Kinnita summa
apply-to = Rakenda
apply-this-only = Ainult sellele kulule
apply-and-next = Sellele ja järgmistele
apply-and-next-hint = Korduv kulu muutub alates { $date }
apply-rule-failed = Kulu salvestati, kuid korduvat kulu ei muudetud.
occurrence-delete-message = „{ $name }” ({ $date }) kustutatakse jäädavalt. Kordamine jätkub ja see kuupäev ei tule tagasi.
occurrence-delete-one = Kustuta ainult see
occurrence-delete-stop = Kustuta ja lõpeta kordamine
error-recurring-clock = Selle seadme kell käib ette. Kontrolli kuupäeva ja kellaaega.
error-recurring-not-found = Seda korduvat kulu enam ei ole.
error-recurring-stale = Keegi muutis vahepeal seda korduvat kulu. See laaditi uuesti: kontrolli ja salvesta uuesti.
error-too-many-recurring = Projektil on juba 50 korduvat kulu. Lõpeta üks mittevajalik, et uus lisada.
error-user-in-recurring = See osaleja kuulub korduvasse kulusse. Eemalda ta sealt või lõpeta kulu kõigepealt.

home-owed-to-you = Sulle võlgu
home-you-owe = Sina oled võlgu
home-details-show = Näita üksikasju
home-details-hide = Peida üksikasjad
home-all-settled = Kõik on tasutud
home-pay = Maksa
home-remind = Meenuta
home-remind-message = Väike meeldetuletus: projektis { $project } on veel tagasimakseid tegemata.
home-remind-sent = Meeldetuletus saadetud
home-row-owed = sulle võlgu
home-row-owe = oled võlgu
home-row-settled = Tasutud
home-row-quits = Sa oled tasa
home-row-pending =
    { $count ->
        [one] { $count } tagasimakse ootel
       *[other] { $count } tagasimakset ootel
    }
home-totals-partial = Ilma vahetuskursita projektideta
error-account-key-changed = Sinu konto võti muutus teises seadmes. Logi uuesti sisse, et jätkata.
settings-security = Turvalisus
settings-change-password-hint = Sinu projektid ja andmed jäävad samaks. Sinu teised seadmed logitakse välja.
change-password-title = Muuda oma parooli
change-password-current = Praegune parool
change-password-new = Uus parool
change-password-confirm = Kinnita uus parool
change-password-mismatch = Kaks uut parooli ei ühti.
change-password-submit = Muuda parooli
change-password-submitting = Muudan…
change-password-done = Parool muudetud. Sinu teised seadmed logiti välja.
error-rotation-incomplete = Sinu konto muutus vahepeal. Proovi uuesti.
error-key-lifecycle-unavailable = Pole veel saadaval: kõigepealt vajavad kõik rakenduse uusimat versiooni.
compromised-title = Muuda parool ja võtmed
compromised-body = Sinu parool ja konto võtmed asendatakse ning kõik teised seadmed logitakse välja. Sinu sõbrad näevad, et su turvakood muutub: võrrelge seda uuesti.
compromised-switch = Minu parool võib olla lekkinud
compromised-switch-hint = Asendab ka sinu konto võtmed.
compromised-recovery-note = Saad uue taastevõtme.
compromised-submit = Asenda parool ja võtmed
compromised-done = Parool ja konto võtmed on asendatud. Palu sõpradel võrrelda sinu uut turvakoodi.
friends-code-matches = Kood klapib
friends-code-trusted = Kood kinnitatud.
settings-recovery-key = Taastevõti
settings-recovery-key-pending = Uus võti asendab selle { $when }. Polnud sina? Tühista see praeguse võtmega.
settings-recovery-key-pending-new = Sinu uus võti kehtib alates { $when }.
recovery-key-cancel-replacement = Tühista uus võti
recovery-key-title = Sinu taastevõti
recovery-key-body = Kirjuta see üles või salvesta kohta, kuhu ainult sina ligi pääsed. Counted ei saa seda uuesti näidata ega sinu eest taastada.
recovery-key-copy = Kopeeri
recovery-key-copied = Kopeeritud
recovery-key-save = Salvesta failina
recovery-key-print = Prindi
recovery-key-next = Jätka
recovery-key-confirm-last = Et kontrollida, kas kopeerisid võtme õigesti, sisesta selle viimased 4 märki.
recovery-key-confirm-mismatch = Märgid ei klapi. Kontrolli neid ja proovi uuesti.
recovery-key-password-body = Võtme kontole salvestamiseks sisesta oma parool.
recovery-key-submit = Salvesta võti
recovery-key-done = Taastevõti salvestatud.
recovery-key-replacement-done = Uus võti salvestatud. See asendab praeguse 72 tunni pärast; seni töötab praegune.
recovery-key-field = Taastevõti
recovery-key-file-intro = Countedi taastevõti
recovery-key-cancel-done = Uus võti on tühistatud.
recovery-check-body = Sisesta või kleebi oma taastevõti üks kord.
recovery-check-open-file = Ava fail
recovery-check-done = Valmis
compromised-new-key = Salvesta uus taastevõti kohe: see asendab vana.
pending-reset-title = Lähtestamist on palutud
pending-reset-body = See jõustub { $when }. Polnud sina? Tühista see oma parooliga.
pending-reset-cancel = Tühista lähtestamine
pending-reset-cancelled = Lähtestamine on tühistatud.
undelivered-notice-title = Turvateavitust ei saadetud
undelivered-password-changed = Sinu parool muudeti
undelivered-recovery-key-set = Taastevõti loodud
undelivered-recovery-key-replacement = Taotleti uut taastevõtit
undelivered-reset-requested = Taotleti konto lähtestamist
undelivered-reset-cancelled = Lähtestamine tühistatud
undelivered-account-recovered = Konto taastatud
undelivered-reset-undone = Lähtestamine tagasi võetud
undelivered-account-disabled = Konto deaktiveeritud
login-forgot = Unustasid parooli?
forgot-title = Unustatud parool
forgot-body = Sisesta oma e-post. Kui sellel on konto, saadame lingi uue parooli valimiseks.
forgot-submit = Saada link
forgot-sent = Kui sellel aadressil on konto, on link teel. See aegub 24 tunni pärast.
reset-title = Saa oma konto tagasi
reset-with-key-body = Sisesta taastevõti ja uus parool: kõik tuleb tagasi nii, nagu oli.
reset-submit-key = Taasta mu konto
reset-no-key = Mul pole taastevõtit
reset-without-key-title = Lähtesta ilma taastevõtmeta
reset-without-key-body = Sinu konto alustab 72 tunni pärast uue parooliga uuesti. Projektid tulevad tagasi sinu seadmetest ja jagamislinkidest, seaded, makseandmed ja sõprade koodid mitte. Seni töötab praegune parool ja saab lähtestamise tühistada.
reset-name = Sinu nimi
reset-submit-request = Lähtesta mu konto
reset-requested = Valmis. Uus parool töötab alates { $when }. Seni töötab praegune parool ja saab selle tühistada.
reset-pending-already = Lähtestamine juba ootab kuni { $when }. Uus taotlus alustab 72 tundi uuesti.
recovered-done = Sinu konto on tagasi. Teised seadmed logiti välja.
session-ended = Oled välja logitud. Logi uuesti sisse: su projektid on alles.
login-reset-undoable = See parool asendati viimase 30 päeva jooksul lähtestamisega. Kui sa seda ei palunud, võta see tagasi: konto tuleb tagasi nii, nagu oli.
login-undo-reset = Võta lähtestamine tagasi
reset-undone = Lähtestamine on tagasi võetud. Sinu konto on nagu enne.
error-reset-pending = Uus parool hakkab tööle, kui lähtestamine jõustub, 72 tundi pärast taotlust.
error-reset-blocks-key-change = Selle konto lähtestamine on ootel. See muudatus töötab jälle, kui lähtestamine jõustub või tühistatakse.
error-account-disabled = See konto kustutati veidi pärast lähtestamist ja ootab hävitamist. Eelmine parool saab lähtestamise veel tagasi võtta.
error-deletion-held = Lähtestamine või võtmevahetus on ootel. Kustutamiseks praegu sisesta taastevõti, mis sul enne oli.
error-recovery-key-invalid = See taastevõti ei ava seda kontot.
error-recovery-key-held = See uus võti pole veel aktiivne.
error-project-key-required = See projekt vajab oma võtit. Ava see uuesti jagamislingist.
names-or = { $first } või { $last }
participants-admin-badge = Admin
edit-project-succession = Kui viimane admin projektist lahkub, saab adminiks kõige kauem projektis olnud kontoga liige.
member-sheet-account = Kontoga liige
member-actions = Toimingud: { $name }
member-make-admin = Tee adminiks
member-make-admin-hint = Saab siis projekti võtit muuta ja kedagi eemaldada.
member-made-admin = { $name } on nüüd admin.
group-security = Projekti turvalisus
group-security-admin = Projekti turvalisus · sa oled admin
group-rotate = Muuda projekti võtit
group-rotate-hint = Kui projekti link on lekkinud: vana lingi omanikud kaotavad ligipääsu projektile.
group-remove = Eemalda keegi projektist
group-remove-hint = Võtab ligipääsu ära ja muudab samal ajal võtit.
group-admins-only = Ainult adminitele.
group-admins-only-account = Ainult adminitele, kellel on konto.
group-ask-admin = Küsi projekti adminilt: { $names }.
group-ask-admins = Küsi projekti adminitelt: { $names }.
group-ask-an-admin = Küsi mõnelt projekti adminilt.
group-with-account = Kontoga
group-free = Tasuta
group-sign-in-hint = Projekti admin ({ $names }) saab sulle siis rolli anda.
group-sign-in-hint-any = Projekti admin saab sulle siis rolli anda.
group-no-admin = Sellel projektil pole adminit, seega selle võtit ei saa muuta.
group-hide = Peida keegi
group-hide-hint = Peidab ta loenditest ilma ligipääsu ära võtmata: link ja võti kehtivad edasi.
group-recreate-hint = Sellel projektil pole adminit. Kellegi eemaldamiseks loo uus projekt.
group-recreate = Loo uus projekt
group-no-admin-yet = Sellel projektil pole veel adminit.
group-creator-hint = Ainult sina saad selle projekti adminiks, kui lood konto.
group-creator-elsewhere-hint = Projekti adminiks saab ainult projekti looja, kui ta loob konto. Muidu loo kellegi eemaldamiseks uus projekt.
member-revoke-admin = Võta admini roll ära
member-revoke-admin-hint = Ei saa enam projekti võtit muuta ega kedagi eemaldada.
member-revoked-admin = { $name } pole enam admin.
member-step-down = Loobu admini rollist
member-step-down-hint = Sa ei saa enam projekti võtit muuta ega kedagi eemaldada.
member-stepped-down = Sa pole enam admin.
member-remove = Eemalda projektist
member-remove-hint = Muudab projekti võtit: { $name } ei saa enam midagi uut lugeda.
member-hide = Peida loenditest
error-user-not-admin = See liige pole admin.
error-creator-proof-invalid = See seade ei loonud seda projekti.
error-project-has-admin = Sellel projektil on juba admin.
error-stale-rev = Seda muudeti vahepeal teises seadmes. Proovi uuesti.
error-rev-required = Selle muudatuse salvestamiseks on vaja rakenduse uuemat versiooni. Uuenda rakendust.
participants-reloaded = Keegi muutis vahepeal osalejaid. Need laaditi uuesti: kontrolli neid ja salvesta uuesti.
participants-reload-unreadable = Mõnda osalejat ei saa selles seadmes lugeda, seega osalejate muudatusi ei salvestatud. Ava projekt uuesti.
error-not-project-admin = Seda saavad teha ainult projekti adminid.
error-user-not-claimed = Sellel osalejal pole kontot, seega ei saa ta olla admin.
error-project-key-rotated = Projekti võti muutus. Küsi mõnelt liikmelt uut linki.
error-project-rotating = Projekti võtit muudetakse. Proovi hetke pärast uuesti.
error-rotation-expired = Võtme muutmine võttis liiga kaua aega ja tühistati. Alusta uuesti.
error-rotation-rows-changed = Projekt muutus võtme muutmise ajal. Alusta uuesti.
project-rotated-title = Sul pole enam ligipääsu sellele projektile
project-rotated-body = Admin muutis selle projekti võtit. Küsi temalt uut linki.
store-locked-title = Sinu salvestatud andmed on lukus
store-locked-body = Counted ei saanud selles telefonis salvestatud andmeid avada. Ava telefoni lukk ja proovi uuesti.
store-lost-title = See telefon on kaotanud oma andmete võtme
store-lost-body = Counted ei saa enam selles telefonis salvestatud andmeid avada. Lähtesta see, et alustada otsast: sinu kontole salvestatud projektid tulevad sisselogimisel tagasi.
store-retry = Proovi uuesti
store-reset = Lähtesta see telefon
store-reset-warning = Projektid, mis pole kontole salvestatud, lähevad jäädavalt kaotsi.
store-reset-confirm = Lähtesta ja kaota need
store-memory-title = See telefon ei suuda su andmeid kaitsta
store-memory-body = Counted ei salvesta sellesse midagi. Logi iga kord rakendust avades sisse ja su projektid on olemas.
set-aside-title = Leitud puuduvaid projekte: { $count }
set-aside-delete-title = Kas kustutada need projektid?
set-aside-delete-message = See seade kaotab need jäädavalt.
project-rotated-open-link = Ava link
rotation-remove-title = Kas eemaldada { $name } projektist?
rotation-rotate-title = Kas muuta projekti võtit?
rotation-remove-body = Liikme eemaldamine tähendab uue võtme loomist. Uut linki tuleb jagada nendega, kellel pole kontot.
rotation-rotate-body = Vana lingi omanikud kaotavad ligipääsu projektile. Uut linki tuleb jagada nendega, kellel pole kontot.
rotation-boxed =
    { $count ->
        [0] Ükski teine liige ei saa võtit automaatselt
        [one] { $count } liige saab võtme automaatselt
       *[other] { $count } liiget saavad võtme automaatselt
    }
rotation-by-link-title = Inimesed, kellele pead uue lingi saatma
rotation-by-link-hint = Neil inimestel pole kontot. Saadad neile lingi kohe pärast seda.
rotation-names-and = { $first } ja { $last }
rotation-names-and-others = { $names } ja veel { $count }
rotation-confirm-remove = Eemalda ja muuda võtit
rotation-confirm-rotate = Muuda võtit
claims-reset = Lähtesta, kes on kes
claims-reset-title = Lähtesta, kes on kes?
claims-reset-body = Iga liige kinnitab uuesti oma osaleja.
claims-reset-first = Lähtesta enne, kes on kes
claims-unsynced = Ootab sünkroonimist
claims-readable = Kes on kes on jälle loetav
rotation-sealed =
    { $count ->
        [one] { $shown } kirje uuesti krüpteeritud
       *[other] { $shown } kirjet uuesti krüpteeritud
    }
rotation-done-title = Uus võti on kasutusel
rotation-done-removed = { $name } ei ole enam projektis.
rotation-done-rotated = Projekti võti muutus.
rotation-done-boxed =
    { $count ->
        [0] Ükski teine liige ei saanud võtit automaatselt.
        [one] { $count } liige sai võtme automaatselt.
       *[other] { $count } liiget said võtme automaatselt.
    }
rotation-new-link =
    { $count ->
        [0] Projekti uus link
        [one] Uus link saatmiseks · { $count } inimene ilma kontota
       *[other] Uus link saatmiseks · { $count } inimest ilma kontota
    }
rotation-link-renewed = Link uuendati.
security-securing = Turvamine…
login-securing-finish = Lõpeta seadmes, mida kasutasid.
login-securing-recovery = Kasuta taastevõtit
login-securing-reset = Lähtesta parool
security-recovery-check = Kontrollida
fault-title = Serveri probleem
fault-waiting = Ootel
fault-ask-link = Küsi linki
fault-replace-keys = Asenda võtmed
fault-ask-message = Kas saad mulle „{ $name }“ lingi uuesti saata?
fault-to-redo = Teha uuesti
fault-redo-remove = Eemalda: { $name }
manifest-key-change = Võti vahetub
manifest-member-check = Ootab liiget
history-key-changed = Projekti võti muudetud
history-member-removed = { $name } ei ole enam projektis
history-claim-converted = Kontoga sidumine uuendatud: { $name }
project-rotated-row-hint = Võti muutus. Küsi uut linki.

## Settings and Friends redesign (docs/plans/friends-settings-redesign.md)
settings-group-sharing = Jagamine
settings-group-help = Abi ja teave
settings-recovery-key-created = Loodud
settings-recovery-key-missing = Loomata
settings-recovery-key-replacing = Asendus ootel
settings-password = Parool
settings-recovery-key-footnote = Ilma taastevõtmeta kustutab unustatud parool sinu eelistused, makseandmed ja sõprade koodid.
erase-device-row = Tühjenda see seade
erase-device-row-hint = Logib su välja ja kustutab sellesse seadmesse salvestatud andmed.
account-delete-hint = Kohene ja jäädav.
settings-open-source = Avatud lähtekood, AGPL-3.0
settings-upsell-short = Ilma kontota jäävad su projektid sellesse seadmesse. Kontoga järgnevad nad sulle kõikjale, krüpteeritult.
settings-locked-group = Kontoga
settings-locked-payment-short = Näevad need, kes on sulle võlgu
payment-methods-title = Makseviisid
payment-methods-row-hint = Jagatud sõpradega
payment-methods-intro = Jagatud sõpradega. Krüpteeritud sinu kontoga.
payment-methods-footnote = Makseviisi jagatakse (kuni 20) sinu projektide liikmetega vahekaardil Tasaarveldus.
payment-method-shared-pill = Jagatud
payment-method-share-groups = Jaga oma gruppides
payment-method-label-optional = Nimi (valikuline)
payment-method-delete-confirm-title = Kas kustutada see makseviis?
payment-method-delete-confirm-message = { $name } ei ole enam sinu projektides nähtav.
payment-methods-empty-title = Makseviisi pole
payment-methods-empty-body = Lisa oma IBAN või makserakendus: need, kes on sulle võlgu, näevad seda.
payment-method-masked = { $kind }, lõpeb { $last }
friends-to-check = Kontrollida
friends-code-changed-row = Tema kood muutus
friends-own-code = Sinu turvakood
friends-own-code-hint = Sinu sõbrad näevad seda koodi, kui avavad sinu lehe. Kui neil on sama kood, kutsuvad nad tõesti sind.
friends-received = Saabunud
friends-received-on = Saabus { $date }
friends-pending = Ootel
friends-from-project = Projektist
friends-accept-label = Võta vastu kasutaja { $email } kutse
friends-decline-label = Lükka tagasi kasutaja { $email } kutse
friends-send = Saada
friends-sent-hint = Kontot veel pole? Anna teada: sõnum kutsub teda selle aadressiga registreeruma.
friends-add-shares = See inimene näeb sinu nime ja aadressi: { $name }, { $email }
friends-shared-projects = Ühised projektid
friends-shared-count = { $count ->
    [one] { $count } ühine projekt
   *[other] { $count } ühist projekti
}
friends-shared-all = Näita kõiki
friends-name-pending = Nime veel pole
settings-name-title = Sinu nimi
name-shared-hint = Sõbrad näevad seda nime
name-not-shown = Seda nime ei saa kuvada. Muuda seda.
friends-mail-checkbox = Saada ka kutse e-postiga
friends-mail-helper = E-kiri ei ole otsast otsani krüpteeritud ja seda töötleb meie teenusepakkuja. Sinu aadress on saadetud kirjas näha.
friends-mail-learn-more = Loe lähemalt
friends-sent-mail-hint = Counted saadab sellele aadressile e-kirja, kui see pole hiljuti kutset saanud ega kutsetest loobunud.
friends-sent-private-hint = Miski ei lahkunud krüpteeringust.
friends-add-another = Lisa veel keegi
unsubscribe-title = Kutsekirjad
unsubscribe-body = Kas peatada kõik Countedi kutsekirjad sellele aadressile? Su sõbrad saavad sind ikka rakenduses kutsuda.
unsubscribe-kept = Selle valiku järgimiseks hoiab Counted aadressi sõrmejälge, mitte kunagi aadressi ennast.
unsubscribe-confirm = Ära saada mulle kunagi kutseid e-postiga
unsubscribe-done = Valmis. Counted ei saada sellele aadressile enam kutsekirju.
friends-their-code = Tema turvakood
friends-code-compare-hint = Lugege see koos läbi. Ta peab nägema sama koodi oma Sõbrad-lehe ülaosas.
friends-no-key-hint = Pole veel valmis: tema võti luuakse, kui ta järgmine kord Countedi avab. Seni ei saa sa teda kutsuda.
friends-remove-row = Eemalda minu sõprade seast
friends-new-code = Uus kood
friends-key-changed-hint-short = Kontrollige seda koodi koos, väljaspool seda rakendust. Seni on kutsed temaga blokeeritud.
friends-kem-changed-title = Tema võti asendati
friends-kem-changed-body = Tema võtme kvantkindel osa muutus, aga kood mitte. Konto turvamine muudab mõlemat, seega võis keegi selle võtme välja vahetada. Kutsed temaga jäävad blokeerituks.
friends-kem-changed-hint = Võid ta eemaldada ja siis uue kutse saata: tema võti kinnitatakse uuesti.
friends-key-unsigned-body = Tema võtmed ei vasta tema koodile. Kutsed temaga jäävad blokeerituks.
friends-compare-again = Võrdle uuesti
friends-verified = Kinnitatud
friends-verified-hint = Iga võtme muutus palub sul uuesti võrrelda.
friends-qr = QR-kood
friends-qr-scan = Skanni tema QR
friends-qr-match = Koodid klapivad
friends-qr-mark = Märgi kinnitatuks
friends-qr-mismatch = Koodid erinevad
friends-qr-none = Koodi ei leitud
friends-pending-sheet = Kutse saadetud, ootel.
friends-withdraw-row = Tühista kutse
friends-empty-title = Sõpru veel pole
friends-empty-body = Lisa keegi e-posti kaudu ja kutsu ta siis projekti ilma linki jagamata.
friends-requests-empty-title = Kutseid pole
friends-requests-empty-body = Siin kuvatakse kutsed, mille saad ja saadad.
friends-code-hidden = Sinu kood on peidetud.
friends-code-hidden-body = Sinu kontole edastatud võti ei klapi selle seadmega. Kutsed on siin välja lülitatud.

### Link preview

share-preview-title = Meie kulud Countedis
share-preview-description = Ava link, et näha kulusid ja kes kellele mida võlgneb. Ilma kontota, krüpteeritud sinu seadmes.

### Currency names

currency-EUR = Euro
currency-AED = Araabia Ühendemiraatide dirhem
currency-AFN = Afganistani afgaani
currency-ALL = Albaania lekk
currency-AMD = Armeenia dramm
currency-AOA = Angola kvanza
currency-ARS = Argentina peeso
currency-AUD = Austraalia dollar
currency-AWG = Aruba kulden
currency-AZN = Aserbaidžaani manat
currency-BAM = Bosnia ja Hertsegoviina konverteeritav mark
currency-BBD = Barbadose dollar
currency-BDT = Bangladeshi taka
currency-BHD = Bahreini dinaar
currency-BIF = Burundi frank
currency-BMD = Bermuda dollar
currency-BND = Brunei dollar
currency-BOB = Boliivia boliviaano
currency-BRL = Brasiilia reaal
currency-BSD = Bahama dollar
currency-BTN = Bhutani ngultrum
currency-BWP = Botswana pula
currency-BYN = Valgevene rubla
currency-BZD = Belize’i dollar
currency-CAD = Kanada dollar
currency-CDF = Kongo frank
currency-CHF = Šveitsi frank
currency-CLP = Tšiili peeso
currency-CNY = Hiina jüaan
currency-COP = Colombia peeso
currency-CRC = Costa Rica koloon
currency-CUP = Kuuba peeso
currency-CVE = Cabo Verde eskuudo
currency-CZK = Tšehhi kroon
currency-DJF = Djibouti frank
currency-DKK = Taani kroon
currency-DOP = Dominikaani peeso
currency-DZD = Alžeeria dinaar
currency-EGP = Egiptuse nael
currency-ERN = Eritrea nakfa
currency-ETB = Etioopia birr
currency-FJD = Fidži dollar
currency-FKP = Falklandi saarte nael
currency-GBP = Suurbritannia naelsterling
currency-GEL = Gruusia lari
currency-GHS = Ghana sedi
currency-GIP = Gibraltari nael
currency-GMD = Gambia dalasi
currency-GNF = Guinea frank
currency-GTQ = Guatemala ketsaal
currency-GYD = Guyana dollar
currency-HKD = Hongkongi dollar
currency-HNL = Hondurase lempiira
currency-HTG = Haiti gurd
currency-HUF = Ungari forint
currency-IDR = Indoneesia ruupia
currency-ILS = Iisraeli uus seekel
currency-INR = India ruupia
currency-IQD = Iraagi dinaar
currency-IRR = Iraani riaal
currency-ISK = Islandi kroon
currency-JMD = Jamaica dollar
currency-JOD = Jordaania dinaar
currency-JPY = Jaapani jeen
currency-KES = Keenia šilling
currency-KGS = Kõrgõzstani somm
currency-KHR = Kambodža riaal
currency-KMF = Komoori frank
currency-KPW = Põhja-Korea vonn
currency-KRW = Lõuna-Korea vonn
currency-KWD = Kuveidi dinaar
currency-KYD = Kaimanisaarte dollar
currency-KZT = Kasahstani tenge
currency-LAK = Laose kiip
currency-LBP = Liibanoni nael
currency-LKR = Sri Lanka ruupia
currency-LRD = Libeeria dollar
currency-LSL = Lesotho loti
currency-LYD = Liibüa dinaar
currency-MAD = Maroko dirhem
currency-MDL = Moldova leu
currency-MGA = Madagaskari ariari
currency-MKD = Makedoonia dinaar
currency-MMK = Myanmari kjatt
currency-MNT = Mongoolia tugrik
currency-MOP = Macau pataaka
currency-MRU = Mauritaania ugia
currency-MUR = Mauritiuse ruupia
currency-MVR = Maldiivi ruupia
currency-MWK = Malawi kvatša
currency-MXN = Mehhiko peeso
currency-MYR = Malaisia ringgit
currency-MZN = Mosambiigi metikal
currency-NAD = Namiibia dollar
currency-NGN = Nigeeria naira
currency-NIO = Nicaragua kordoba
currency-NOK = Norra kroon
currency-NPR = Nepali ruupia
currency-NZD = Uus-Meremaa dollar
currency-OMR = Omaani riaal
currency-PAB = Panama balboa
currency-PEN = Peruu soll
currency-PGK = Paapua Uus-Guinea kina
currency-PHP = Filipiini peeso
currency-PKR = Pakistani ruupia
currency-PLN = Poola zlott
currency-PYG = Paraguay guaranii
currency-QAR = Katari riaal
currency-RON = Rumeenia leu
currency-RSD = Serbia dinaar
currency-RUB = Venemaa rubla
currency-RWF = Rwanda frank
currency-SAR = Saudi Araabia riaal
currency-SBD = Saalomoni Saarte dollar
currency-SCR = Seišelli ruupia
currency-SDG = Sudaani nael
currency-SEK = Rootsi kroon
currency-SGD = Singapuri dollar
currency-SHP = Saint Helena nael
currency-SLE = Sierra Leone leoone
currency-SOS = Somaalia šilling
currency-SRD = Suriname dollar
currency-SSP = Lõuna-Sudaani nael
currency-STN = São Tomé ja Príncipe dobra
currency-SVC = El Salvadori koloon
currency-SYP = Süüria nael
currency-SZL = Svaasimaa lilangeni
currency-THB = Tai baat
currency-TJS = Tadžikistani somoni
currency-TMT = Türkmenistani manat
currency-TND = Tuneesia dinaar
currency-TOP = Tonga pa’anga
currency-TRY = Türgi liir
currency-TTD = Trinidadi ja Tobago dollar
currency-TWD = Uus Taiwani dollar
currency-TZS = Tansaania šilling
currency-UAH = Ukraina grivna
currency-UGX = Uganda šilling
currency-USD = USA dollar
currency-UYU = Uruguay peeso
currency-UZS = Usbekistani somm
currency-VES = Venezuela boliivar
currency-VND = Vietnami dong
currency-VUV = Vanuatu vatu
currency-WST = Samoa taala
currency-XAF = Kesk-Aafrika CFA frank
currency-XCD = Ida-Kariibi dollar
currency-XCG = Caribbean Guilder
currency-XOF = Lääne-Aafrika CFA frank
currency-XPF = CFP frank
currency-YER = Jeemeni riaal
currency-ZAR = Lõuna-Aafrika rand
currency-ZMW = Sambia kvatša
currency-ZWG = Zimbabwe Gold
badges-title = Minu märgid
badges-row-count = { $earned } / { $total }
badges-collection = Minu kogu
badges-family-discovery = Avastamine
badges-family-security = Turvalisus
badges-family-together = Koos
badges-family-personal = Minu kulud
badges-show = Näita märke
badges-show-hint = Kogu ja teated „Märk saadud”
badges-private = Keegi teine neid märke ei näe. Need arvutatakse sinu seadmes ega ava midagi.
badges-earned-toast = Märk saadud: { $name }.
badges-earned-on = Saadud { $date }
badges-locked = Veel saamata
badge-premier-ticket = Esimene tšekk
badge-premier-ticket-how = Skanni tšekk, et kulu täita.
badge-touriste = Turist
badge-touriste-how = Lisa kulu projektist erinevas valuutas, näiteks jaotises Minu kulud.
badge-recurrent = Korduv
badge-recurrent-how = Loo korduv kulu.
badge-demenagement = Kolimine
badge-demenagement-how = Impordi projekt Tricountist.
badge-archiviste = Arhiiv
badge-archiviste-how = Ekspordi projekt CSV- või JSON-vormingus.
badge-hors-ligne = Võrguta
badge-hors-ligne-how = Muuda projekti ilma ühenduseta: muudatus saadetakse kohe, kui oled jälle võrgus.
badge-sur-mesure = Rätsepatöö
badge-sur-mesure-how = Loo oma kategooria.
badge-cle-de-secours = Varuvõti
badge-cle-de-secours-how = Salvesta oma taastevõti: sellega saad oma projektid tagasi, kui unustad parooli.
badge-code-verifie = Kood kontrollitud
badge-code-verifie-how = Kinnita sõbra turvakood pärast võtmevahetust.
badge-cle-changee = Võti vahetatud
badge-cle-changee-how = Vaheta projekti esimene võti.
badge-a-plusieurs = Seltskonnas
badge-a-plusieurs-how = Keegi liitub sinu projektiga oma kontoga.
badge-premier-ami = Esimene sõber
badge-premier-ami-how = Lisa keegi sõbraks.
badge-coordonnees-partagees = Andmed jagatud
badge-coordonnees-partagees-how = Jaga makseviisi oma sõpradega.
badge-premier-budget = Esimene eelarve
badge-premier-budget-how = Määra eelarve jaotises Minu kulud.
badge-budget-tenu = Eelarves püsitud
badge-budget-tenu-how = Minu kuludüsi terve kuu kõigi oma eelarvete piires jaotises Minu kulud.
badges-shown = Näidatav märk
badges-shown-none = Puudub
badges-shown-hint = Nähtav sinu jagatud projektide teistele liikmetele. Vaikimisi puudub.
badge-premiere-heure = Algusest peale
badge-premiere-heure-how = Konto loodud enne 1. jaanuari 2027.
badge-anniversaire = Aastapäev
badge-anniversaire-how = Aastaid Countedis: { $years }
badge-shown-note = See ei ütle midagi kellegi usaldusväärsuse kohta ega anna projektis õigusi.
members-title = Liikmed
members-hint = Puuduta märki, et näha üksikasju.
members-add = Lisa
members-share-link = Jaga linki
members-add-confirm = Lisa { $count }
members-added = { $count ->
    [one] Liige lisatud
   *[other] { $count } liiget lisatud
}
members-add-friend = Sõber

# First project (docs/plans/onboarding-ux.md)
onboarding-question = Millest alustada?
onboarding-share = Jaga sõpradega
onboarding-track = Jälgi oma kulusid
personal-signedout-title = Sinu kulud, ainult sinule
personal-signedout-line = Tasuta krüpteeritud kontol.
personal-signedout-login = Mul on juba konto
me-sign-in-title = Logi uuesti sisse
me-sign-in-line = Et avada oma kulud selles seadmes.
me-restart = Alusta uuesti
add-project-currency-fixed = Määratakse loomisel.
add-project-next = Edasi
add-project-people-title = Osalejad
add-project-me-placeholder = Sinu eesnimi
participants-with = Koos
participants-guest-name = Eesnimi
participants-from-friends = Minu sõpradest
project-invite-title = Kutsu osalejad

santa-title-tag = Secret Santa loosimine tasuta, ilma e-postita · Counted
santa-meta-description = Korralda Secret Santa jõululoos 2 minutiga: tasuta loosimine ilma konto ja e-postita, välistatud paarid ja üks link inimese kohta.
santa-h1 = Secret Santa loosimine
santa-subtitle = Tasuta nimede loosimine, 2 minutiga.
santa-chip-no-email = Ilma e-postita
santa-chip-no-account = Ilma kontota
santa-chip-nothing-stored = Midagi ei salvestata
santa-app-link = Rakendus
santa-step-event = 1 · Sündmus
santa-step-people = 2 · Osalejad
santa-step-draw = 3 · Loosimine
santa-event-name = Nimi
santa-event-name-placeholder = Perekonna jõulud
santa-event-date = Kuupäev
santa-event-budget = Eelarve
santa-event-budget-placeholder = 30 €
santa-rules = Juhised kõigile
santa-optional = (valikuline)
santa-rule-main = Käsitsi tehtud
santa-rule-occasion = Kasutatud sobib ka
santa-rule-devine = Arva, kes mida kinkis
santa-rule-emballage = Korduvkasutatav pakend
santa-rule-mot = Lisa väike sõnum
santa-rule-other = Midagi veel? (nt teema: retro)
santa-next = Edasi
santa-back = Tagasi
santa-local-note = Midagi ei lahku sinu brauserist: loosimine toimub sinu seadmes.
santa-organiser-in = Osalen ka ise
santa-organiser-name = Sinu eesnimi
santa-me = (mina)
santa-add-person = Lisa eesnimi
santa-add = Lisa
santa-remove = Eemalda { $name }
santa-pairs = Välistatud paarid
santa-pairs-hint = Need kaks ei loosi teineteist.
santa-pair = { $a } ja { $b }
santa-pair-add = Lisa
santa-pair-remove = Eemalda see paar
santa-min-people = Vähemalt { $count } inimest.
santa-problem-event = Anna sündmusele nimi.
santa-problem-name = Üks eesnimi on puudu.
santa-problem-few = Vaja on vähemalt 4 inimest.
santa-problem-many = Kõige rohkem 50 inimest.
santa-problem-same = Kahel inimesel on sama nimi.
santa-problem-no-draw = Loosimine pole võimalik: eemalda üks välistatud paar.
santa-kind = Mis tüüpi loosimine?
santa-kind-secret = Salajane
santa-kind-revealed = Kõik avalik
santa-per-person = Igaüks kingib
santa-one-person = 1 inimesele
santa-two-people = 2 inimesele
santa-summary = { $count } osalejat
santa-draw = Loosi nimed
santa-drawn = Loositud
santa-drawn-text = Loosimine on tehtud, nüüd saad igaühele tema lingi saata.
santa-see-mine = Vaata minu oma
santa-share = Jaga
santa-copy = Kopeeri link: { $name }
santa-sent = Saadetud
santa-copied = Link kopeeritud.
santa-links-note = Lingid jäävad sellesse brauserisse. Tule sellele lehele tagasi, et neid uuesti saata.
santa-redraw = Loosi uuesti
santa-redraw-warning = Juba saadetud lingid näitavad vana loosimist. Kinnitamiseks puuduta uuesti.
santa-new = Uus loosimine
santa-share-message = { $name }, siin on sinu link Secret Santa loosile „{ $event }“. Kui see ei avane, ava see oma brauseris.
santa-you-give = { $name }, sinu loos:
santa-and = { $a } ja { $b }
santa-keep-secret = Hoia saladust! See link on sinu oma, ära seda edasi saada.
santa-all-pairs = Kes kellele kingib
santa-cta-title = Õhtusöögi arve jagada?
santa-cta-text = Counted peab arvet.
santa-cta = Avasta
santa-organise-mine = Korralda oma loosimine
santa-bad-link = See link on poolik. Küsi seda korraldajalt uuesti.
santa-how = Kuidas see töötab
santa-how-1-title = Lisa nimed
santa-how-1 = Ja vajadusel välistatud paarid. Vähemalt 4 inimest.
santa-how-2-title = Loosi
santa-how-2 = Salajane või kõik avalik. Igaüks kingib 1 või 2 inimesele.
santa-how-3-title = Saada lingid
santa-how-3 = WhatsAppis, SMS-iga või kuidas soovid. Igaüks näeb ainult enda oma.
santa-faq = Küsimused
santa-faq-email-q = Kas mul on vaja e-posti aadressi?
santa-faq-email-a = Ei. Saadad lingid ise, oma valitud sõnumirakendusega.
santa-faq-organiser-q = Kas korraldaja saab osaleda?
santa-faq-organiser-a = Jah. Tema ekraan näitab talle ainult tema enda tulemust.
santa-faq-seen-q = Mida te meie loosimisest näete?
santa-faq-seen-a = Mitte midagi. Loosimine toimub sinu brauseris ja iga tulemus liigub lingis, mida meie server kunagi ei saa.
santa-faq-lost-q = Mis siis, kui ma lingid kaotan?
santa-faq-lost-a = Need jäävad 30 päevaks brauserisse, kus loosimine tehti. Muidu loosi uuesti.
santa-pair-start = Välistatud paar
santa-you = (sina)
santa-intro = Loosi kingivahetuse nimed 2 minutiga. Igaüks saab oma lingi ja saab teada, kellele ta kingi teeb.
santa-tick-free = Tasuta, ilma kontota, ilma e-posti aadressita
santa-tick-pairs = Välistatud paarid: paar ei loosi kunagi teineteist
santa-tick-private = Loosimine toimub sinu brauseris: meie ei näe midagi
santa-banner-title = Jõuluõhtusöögi arve jagada?
santa-banner-text = Counted jagab arved sõprade vahel. Krüpteeritud, tasuta.
santa-banner-cta = Avasta Counted
santa-nav-features = Funktsioonid
santa-nav-guides = Juhendid
santa-nav-help = Abi
santa-open-app = Ava rakendus
santa-copied-mark = Kopeeritud
santa-copy-short = Kopeeri
widget-pick = Vali projekt
widget-pick-action = Vali
widget-gone = Projekt pole saadaval
widget-new-month = Uus kuu
widget-open = Ava
widget-sheet-title = Vidin
widget-hide-amounts = Peida summad
widget-amounts-hidden = Summad peidetud
widget-you = Sina
widget-pays-next = maksab
widget-more =
    { $count ->
        [one] +{ $count } veel
       *[other] +{ $count } veel
    }
widget-owes-you = { $name } võlgneb sulle
widget-you-owe = Võlgned: { $name }
widget-list-empty = Projekte pole
widget-label-balance = Projekti saldo
widget-label-list = Minu projektid
app-fault-title = Counted ei vasta enam
app-fault-reload = Laadi uuesti
boot-old-title = See brauser on Countedi jaoks liiga vana
boot-old-continue = Jätka ikkagi
engine-old-title = Countedi kasutamiseks uuenda Android System WebView’d
error-certificate = Turvalist ühendust ei saa luua. Kontrolli telefoni kuupäeva ja kellaaega või proovi teist võrku.
undo = Võta tagasi
category-group-with = Rühmita…
category-group-title = Rühmita „{ $name }“
category-group-confirm = Rühmita
category-group-joined = „{ $name }“ loetakse kategooria „{ $parent }“ alla
category-group-count =
    { $count ->
        [one] { $count } kategooria
       *[other] { $count } kategooriat
    }
category-group-head = põhi
category-group-about = Rühmitamisest
category-group-about-body = Kategooriaid rühmitatakse ainult statistikas. Projektides jäävad nimed samaks.
category-group-separate = Eralda
category-group-separate-name = Eralda „{ $name }“
category-group-separate-all = Eralda kõik
category-group-separated = „{ $name }“ eraldatud
category-group-separated-all =
    { $count ->
        [one] { $count } kategooria eraldatud
       *[other] { $count } kategooriat eraldatud
    }
category-group-counted = loetakse kategooria „{ $name }“ alla
category-group-counted-title = Vaates „Kõik projektid“ loetakse kategooria alla
category-group-only-you = Ainult sina näed seda
charts-own-projects =
    { $count ->
        [one] { $count } projekt
       *[other] { $count } projekti
    }
bulk-select = Vali
bulk-selected = { $count } valitud
bulk-all = Kõik
bulk-none = Ei ühtki
bulk-category-title = Kategooria · { $count }
bulk-category-done =
    { $count ->
        [one] { $count } kulu · { $category }
       *[other] { $count } kulu · { $category }
    }
