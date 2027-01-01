# Slovenščina. Popolna razen pravnih besedil (legal-, terms-, privacy-), ki obstajajo le v angleščini
# in francoščini in se za vsako sporočilo posebej vrnejo na en.ftl.

### Common

loading = Nalaganje…
cancel = Prekliči
discard-title = Želiš zavreči spremembe?
discard-message = Vneseno bo izgubljeno.
discard = Zavrzi
confirm = Potrdi
retry = Poskusi znova
delete = Izbriši
back = Nazaj
language = Jezik
theme = Tema
theme-light = Svetla
theme-dark = Temna
theme-system = Sistemska
theme-hint-device = Shranjeno samo v tej napravi.
theme-hint-system = Sledi videzu te naprave.

### Navigation

nav-main = Glavna navigacija
nav-projects = Projekti
nav-charts = Statistika
nav-settings = Nastavitve
nav-personal = Osebno
nav-friends-requests = { $count ->
    [one] { $count } prošnja
    [two] { $count } prošnji
    [few] { $count } prošnje
   *[other] { $count } prošenj
}
nav-friends-codes = { $count ->
    [one] { $count } koda za preverjanje
    [two] { $count } kodi za preverjanje
    [few] { $count } kode za preverjanje
   *[other] { $count } kod za preverjanje
}
settings-waiting = za dokončanje
dock-notice-title = Spodnja vrstica se spreminja
dock-notice-personal = Zavihek Osebno
dock-notice-friends = Zavihek Prijatelji
dock-notice-charts = Na vrhu strani Projekti in vsakega projekta
dock-notice-settings = Zgoraj desno na strani Projekti

### Connectivity

offline-banner = Brez povezave
offline-pending =
    { $count ->
        [one] { $count } na čakanju
        [two] { $count } na čakanju
        [few] { $count } na čakanju
       *[other] { $count } na čakanju
    }

sync-conflict-edit = Spor: urejanje »{ $name }« ni uspelo (element izbrisan). Preskočeno.
sync-conflict-other = Spor: operacija na »{ $name }« ni uspela (element izbrisan). Preskočeno.
sync-error = Napaka sinhronizacije: { $reason }
sync-held = Spremembe »{ $name }« ni bilo mogoče poslati. Ostane v tej napravi.
sync-held-unnamed = Spremembe ni bilo mogoče poslati. Ostane v tej napravi.
sync-storage-full = Shramba te naprave je polna: sinhronizacija se je ustavila. Tvoje spremembe ostanejo tukaj in bodo poslane pozneje.
queue-not-saved = Te spremembe ni bilo mogoče shraniti v tej napravi. Nič ni bilo spremenjeno.
unsent-title = Neposlane spremembe
unsent-row-hint = Teh sprememb iz te naprave trenutno ni mogoče poslati. Ostanejo tukaj, dokler jih ne bo mogoče poslati ali dokler jih ne zavržeš.
unsent-body = Tapni spremembo, da jo zavržeš.
unsent-body-choice = Tapni spremembo, da jo vidiš ali zavržeš.
unsent-unnamed = Sprememba brez imena
unsent-discard-title = Želiš zavreči to spremembo?
unsent-discard-message = Izbrisana bo iz te naprave in ne bo nikoli poslana.
unsent-discard-failed = Te spremembe ni bilo mogoče zavreči: shramba te naprave je polna.
choice-toast = Tvoje spremembe »{ $name }« ni bilo mogoče poslati: čaka na tvojo izbiro.
choice-toast-unnamed = Spremembe ni bilo mogoče poslati: čaka na tvojo izbiro.
choice-badge = Čaka na izbiro
choice-unsent-waiting = Čaka na tvojo izbiro
choice-unsent-discard-only = Lahko jo le zavržeš
choice-kind-edit = Sprememba stroška
choice-kind-delete = Izbris stroška
choice-kind-add = Nov strošek
choice-kind-project = Sprememba projekta
choice-conflict-title = Kaj želiš obdržati?
choice-conflict-body = Isto je bilo v projektu spremenjeno, preden je bilo tvojo spremembo mogoče poslati. Za vsak del izberi, kaj obdržiš. Do takrat tvoja sprememba ostane v tej napravi.
choice-part-money = Znesek in razdelitev
choice-part-project = Ime in opis
choice-part-newer = Tega dela tukaj ni mogoče prikazati. Za izbiro posodobi aplikacijo.
choice-theirs = Zdaj v projektu
choice-theirs-by = Avtor spremembe: { $name }
choice-mine = Tvoja sprememba
choice-keep-mine = Obdrži mojo
choice-keep-theirs = Obdrži to iz projekta
choice-keep-theirs-hint = Tvoja sprememba v tem delu bo zavržena.
choice-pick-each = Za vsak del izberi, kaj obdržiš.
choice-apply = Uporabi moje izbire
choice-discard-mine = Zavrzi mojo spremembo
choice-changed-again = Ta strošek je bil po tvoji izbiri v projektu znova spremenjen. Izberi znova.
choice-gone-title = Ta strošek je bil izbrisan
choice-gone-body = Izbrisan je bil, preden je bilo tvojo spremembo mogoče poslati, in ostane izbrisan. Če ga še potrebuješ, kopiraj vnesene podatke ali dodaj nov strošek.
choice-gone-new-title = Tega stroška ni bilo mogoče dodati
choice-gone-new-body = Projekt je bil izbrisan ali pa nisi več del projekta. Če strošek še potrebuješ, kopiraj vnesene podatke.
choice-gone-project-title = Ta projekt je bil izbrisan
choice-gone-project-body = Izbrisan je bil, preden je bilo tvojo spremembo mogoče poslati, in ostane izbrisan. To je projekt, kot ga je videla ta naprava, s tvojo spremembo.
choice-entered = Vneseni podatki
choice-copy-all = Kopiraj vse
choice-copy-value = Kopiraj to vrednost
choice-discard = Zavrzi to spremembo
choice-remove-title = Ta strošek je bil spremenjen
choice-remove-body = V projektu je bil spremenjen, preden je bilo tvoj izbris mogoče poslati. To je strošek, kakršen je zdaj.
choice-remove-keep = Obdrži strošek
choice-remove-anyway = Vseeno izbriši
choice-remove-confirm-title = Izbrisati ta strošek?
choice-remove-confirm-body = Ta izbris čaka na tvojo potrditev. To je strošek, kakršen je zdaj.
choice-move-body = V projektu je bil spremenjen, preden je bilo tvoj premik mogoče poslati. Nič ni bilo premaknjeno. To je strošek, kakršen je zdaj. Če ga vseeno premakneš, bo ta sprememba izgubljena.
choice-move-cancel = Prekliči premik
choice-move-anyway = Vseeno premakni
choice-moved-body = Kopiran je bil v »{ $project }«, nato pa tukaj spremenjen, preden ga je bilo mogoče odstraniti iz tega projekta. Za zdaj je v obeh projektih. To je tisti iz tega projekta, kakršen je zdaj. Če ga vseeno premakneš, bo ta sprememba izgubljena.
choice-part-status = Stanje
choice-on-device = V tej napravi
choice-on-device-body = Ta sprememba čaka na tvojo potrditev. Za vsak del izberi, kaj obdržiš. Do takrat tvoja sprememba ostane v tej napravi.
choice-unreadable-expense = Tega stroška trenutno ni mogoče preveriti. Poskusi znova, ko boš povezan.
choice-unreadable-project = Tega projekta trenutno ni mogoče preveriti. Poskusi znova, ko boš povezan.
choice-nothing-left = Ničesar ni bilo več za zavreči: ta sprememba je bila že poslana ali zavržena.

### Errors

error-network = Strežnik ni dosegljiv. Preveri internetno povezavo.
error-rate-limited = Strežnik je preobremenjen. Poskusi znova čez trenutek.
error-generic = Nekaj je šlo narobe. Poskusi znova.

error-invalid-email = Ta e-poštni naslov ni veljaven.
error-invalid-password = To geslo ni veljavno.
error-password-too-short = Geslo mora imeti vsaj 12 znakov.
error-client-outdated = Ta različica aplikacije je zastarela. Posodobi jo za prijavo.
error-invalid-link = Ta povezava ni veljavna.
error-batch-too-large = Preveč elementov naenkrat.
error-payers-required = Izberi vsaj enega plačnika.
error-debtors-required = Izberi vsaj eno osebo, ki dolguje.
error-duplicate-participant = Udeleženec se na isti strani pojavi dvakrat.
error-participant-not-in-project = Ta udeleženec ni del tega projekta.
error-too-many-participants = Preveč udeležencev za en strošek.
error-invalid-credentials = Napačen e-poštni naslov ali geslo.
error-unauthenticated = Za to dejanje se prijavi.
error-email-not-verified = Tvoj e-poštni naslov še ni potrjen.
error-project-not-found = Ta projekt ne obstaja več.
error-expense-not-found = Ta strošek ne obstaja več.
error-storage-full = Shramba je polna: ključa tega projekta ni bilo mogoče shraniti v to napravo. Shrani povezavo za deljenje.
error-user-not-found = Ta udeleženec ne obstaja več.
error-tricount-not-found = Tricount ni bil najden ali je njegov API vrnil napako.
error-too-many-members = Ta projekt je dosegel omejitev števila članov.
error-identity-taken = Tega udeleženca je že prevzel drug račun.
error-claim-proof-invalid = Ta naprava nima ključa projekta, zato ne more prevzeti udeleženca. Znova odpri povezavo za deljenje.
error-user-has-payments = Ta udeleženec ima stroške v projektu in ga ni mogoče odstraniti.
error-resend-cooldown = Pred zahtevo za novo e-pošto počakaj 60 sekund.
error-self-friend-request = Sebe ne moreš dodati kot prijatelja.
error-not-a-friend = Povabiš lahko le osebe s seznama prijateljev.
error-friend-has-no-key = Ta prijatelj še ni odprl najnovejše različice aplikacije. Prosi ga, naj se enkrat prijavi, nato poskusi znova.
error-friend-request-not-found = Ta prošnja za prijateljstvo ne obstaja več.
error-invitation-not-found = To povabilo ne obstaja več.
error-too-many-friend-requests = Zaenkrat preveč prošenj za prijateljstvo. Poskusi jutri.
error-too-many-invitations = Preveč čakajočih povabil.
error-invalid-kdf-salt = Nastavitve šifriranja niso veljavne. Posodobi aplikacijo in poskusi znova.
error-mixed-project-batch = Ti udeleženci niso vsi v istem projektu.
error-invalid-payload = Ta različica aplikacije je poslala podatke, ki jih strežnik ne sprejme. Posodobi jo in poskusi znova.
error-invalid-public-key = Tvoj ključ za šifriranje ni veljaven. Posodobi aplikacijo in poskusi znova.
error-display-name-stale = Tvoje ime je bilo spremenjeno v drugi napravi. Poskusi znova.
error-payment-methods-stale = Tvoji plačilni podatki so bili spremenjeni v drugi napravi. Osveži in poskusi znova.

### Auth

field-email = E-pošta
field-email-placeholder = ti@primer.si
field-password = Geslo
field-name = Ime
field-name-placeholder = Ana Novak

login-title = Prijava
login-submit = Prijavi se
login-submitting = Prijavljanje…
login-password-placeholder = Tvoje geslo
login-no-account = Še nimaš računa?
login-unverified = Tvoj e-poštni naslov še ni potrjen. Preveri nabiralnik ali znova pošlji povezavo.
login-maybe-unverified = Nov račun? Najprej potrdi naslov s povezavo, ki smo ti jo poslali, ali jo pošlji znova.
login-resend = Znova pošlji povezavo za potrditev
login-resending = Pošiljanje…
login-resend-sent = E-pošta poslana - preveri nabiralnik.

register-submit = Ustvari račun
register-submitting = Ustvarjanje…
register-have-account = Že imaš račun?
register-password-placeholder = Vsaj 12 znakov
register-password-warning = Zapiši si geslo: nikoli ga ne vidimo in ti ga ne moremo vrniti.
register-check-email-title = Preveri e-pošto
register-email-sent = E-pošta poslana
register-email-sent-hint = Klikni povezavo v nabiralniku, da aktiviraš račun.
register-not-received-prefix = Je nisi prejel? Preveri mapo z neželeno pošto ali se
register-sign-in-link = prijavi
register-not-received-suffix = za ponovno pošiljanje povezave.
register-terms-prefix = Z ustvarjanjem računa sprejemaš naše
register-terms-link = pogoje uporabe
register-terms-and = in našo
register-privacy-link = politiko zasebnosti
register-invited-title = Čaka te prošnja za deljenje
register-invited-body = Ustvari račun z naslovom, na katerega je prišlo povabilo: prošnja se bo prikazala tam.
register-email-from-link = Izpolnjeno iz povezave: preveri, ali je to tvoj naslov.
register-perks-title = Z računom
register-perk-friends = Prijatelji te dodajo s tvojim naslovom
register-perk-payment = Deli svoje podatke za plačilo z enim dotikom
register-continue-without = Nadaljuj brez računa
register-continue-without-hint = Prošnja počaka 30 dni: ustvari račun s tem naslovom, kadar želiš.

settings-title = Nastavitve
settings-preferences = Nastavitve
settings-preferences-local = Shranjeno na tej napravi.
settings-preferences-synced = Sinhronizirano s tvojim računom, šifrirano.
settings-anonymous-title = Nisi prijavljen
settings-upsell-title = Tvoji projekti na vsaki napravi
settings-upsell-free = Brezplačno

account-logout = Odjava
account-logging-out = Odjavljanje…
account-delete-title = Izbriši moj račun
account-delete-confirm-title = Izbriši račun
account-delete-confirm-message = Tvoj račun, seje in seznam projektov bodo trajno izbrisani. Brez gesla postanejo šifrirani podatki deljenega projekta zate neberljivi - tega ni mogoče razveljaviti.
erase-device-title = Izbrisati to napravo?
erase-device-body = Projekti, njihovi ključi in predpomnilnik na tej napravi bodo izbrisani, nato bo seja končana. Tvoji projekti ostanejo v tvojem računu: znova se prijavi, da jih dobiš nazaj.
erase-device-checking = Preverjam, ali so tvoji projekti v tvojem računu…
erase-device-pending = Spremembe, ki čakajo na pošiljanje: { $count }. Znova se poveži z internetom in poskusi znova.
erase-device-pending-unsent = Spremembe, ki jih ni mogoče poslati: { $count }. Zavrzi jih v razdelku »Neposlane spremembe« in poskusi znova.
erase-device-unreachable = Ni bilo mogoče preveriti, ali so tvoji projekti v tvojem računu. Preveri povezavo z internetom in poskusi znova.
erase-device-at-risk = Ti projekti niso v tvojem računu in bodo izgubljeni. Če jih želiš obdržati, prekliči in najprej kopiraj njihovo povezavo:
erase-device-unconfirmed = Projekta, ustvarjenega v tej napravi, strežnik ni potrdil. Če obstaja, ima njegov ključ samo ta naprava, z izbrisom pa ga trajno izgubiš.
erase-device-unconfirmed-other-account = Ustvarjen je bil z drugim računom: če ga želiš obdržati, se najprej prijavi s tem računom.
erase-device-unfinished = Zavarovanje ni dokončano: po izbrisu ga ta naprava ne bo več mogla dokončati.
erase-device-confirm = Izbriši in se odjavi
erase-device-confirm-anyway = Vseeno izbriši
erase-device-erasing = Brisanje…

settings-payment-methods = Podatki za plačilo
payment-method-kind = Način
payment-method-kind-other = Drugo
payment-method-label = Ime
payment-method-label-placeholder = Glavni račun
payment-method-value = Podatki
payment-method-value-placeholder = IBAN, telefonska številka, uporabniško ime…
payment-method-add = Dodaj
payment-method-deleted = Plačilni način izbrisan.
payment-method-value-required = Izpolni podatke vsakega plačilnega načina ali ga odstrani.
payment-method-label-required = Poimenuj svoj način po meri.
payment-method-too-long = To je predolgo - skrajšaj.
payment-method-invalid-characters = Odstrani prelome vrstic ali nevidne znake.
payment-method-limit = Shraniš lahko do { $max } plačilnih načinov.
payment-methods-saved = Podatki za plačilo shranjeni.
payment-methods-offline = Za shranjevanje podatkov za plačilo moraš biti povezan.
payment-methods-stale = Tvoji podatki za plačilo so bili spremenjeni na drugi napravi. Znova so naloženi - poskusi znova.
payment-methods-key-missing = Za upravljanje podatkov za plačilo se znova prijavi.
payment-method-copy = Kopiraj { $name }
payment-method-copied = Kopirano.
payment-method-copy-failed = Kopiranje ni uspelo - označi besedilo in ga kopiraj ročno.

verify-email-checking = Preverjanje e-poštnega naslova…
verify-email-welcome = E-pošta potrjena - dobrodošel v Counted!
verify-email-request-waiting = E-pošta potrjena. Čaka te prošnja za deljenje.
verify-email-back-to-login = Nazaj na prijavo
verify-email-intro = Vnesi svoje geslo in potrdi, da je ta naslov tvoj.
verify-email-submit = Potrdi moj naslov
verify-email-link-damaged = Ta povezava je videti nepopolna. Znova jo odpri iz sporočila ali jo v celoti kopiraj v brskalnik.
verify-email-link-dead = Ta povezava ne deluje več. Morda je potekla (povezave veljajo 24 ur) ali pa jo je nadomestila novejša registracija. Odpri najnovejše sporočilo ali spodaj zahtevaj novo povezavo.
verify-email-new-link = Pošlji novo povezavo

### Project status

project-archive = Arhiviraj
project-sheet-invite = Povabi
project-sheet-recurring = Ponavljajoči
project-sheet-edit = Uredi projekt
project-sheet-close = Zapri projekt
project-sheet-archive = Arhiviraj projekt
project-sheet-reopen = Znova odpri projekt
project-sheet-unarchive = Vrni projekt iz arhiva
project-sheet-leave = Zapusti projekt

### Dates

date-long = { $day }. { $month } { $year }

month-1 = januar
month-2 = februar
month-3 = marec
month-4 = april
month-5 = maj
month-6 = junij
month-7 = julij
month-8 = avgust
month-9 = september
month-10 = oktober
month-11 = november
month-12 = december

month-short-1 = jan
month-short-2 = feb
month-short-3 = mar
month-short-4 = apr
month-short-5 = maj
month-short-6 = jun
month-short-7 = jul
month-short-8 = avg
month-short-9 = sep
month-short-10 = okt
month-short-11 = nov
month-short-12 = dec

### Actions

add = Dodaj
create = Ustvari
creating = Ustvarjanje…
edit = Uredi
duplicate = Podvoji
leave = Zapusti
close = Zapri
paste = Prilepi
join = Pridruži se
import = Uvozi
importing = Uvažanje…
field-description = Opis
field-date = Datum
date-today = Danes
date-yesterday = Včeraj
field-optional = Neobvezno

### Projects

projects-filter-active = Aktivni
projects-filter-all = Vsi
projects-count-label = Projekti
projects-empty = Ni projektov
projects-offline-banner = Podatki brez povezave - za osvežitev se znova poveži.
demo-banner = Predstavitveni projekt - samo za branje.
demo-start-own = Ustvari svoj projekt
demo-badge = Demo
demo-bar = Tvoje spremembe izginejo, ko zapreš ta zavihek.
demo-leave = Začni zares
demo-preparing = Pripravljamo tvoj demo…
demo-failed = Demota ni bilo mogoče pripraviti.
demo-sign-in-blocked = Prijava je v demu izklopljena. Zapusti ga, da se prijaviš ali ustvariš račun; tvoji projekti ostanejo nedotaknjeni.
projects-no-local-data = Ni lokalnih podatkov
projects-no-local-data-hint = Prijavi se, da prvič naložiš svoje projekte.
projects-add = Dodaj projekt
projects-create = Ustvari projekt
projects-personal-expense = Osebni strošek
personal-expense-banner = Dodano v Moje stroške
personal-create-signup = Ustvari račun
personal-default-name = Moji stroški
personal-start-line = Šifrirani na tvojih napravah.
personal-start-action = Ustvari „Moji stroški“
my-spending-prev-month = Prejšnji mesec
my-spending-next-month = Naslednji mesec
my-spending-spent = Porabil si
my-spending-groups = Skupine
my-spending-income = Prihodki
my-spending-balance = Saldo meseca
my-spending-unconverted = Deleži v drugi valuti ostanejo ob strani, dokler tečaj ni znan.
my-spending-empty = Ta mesec nič
my-spending-empty-hint = Dodaj strošek s +. Tvoji deleži v skupinah se bodo tu prikazali samodejno.
my-spending-share-of = od { $amount }
my-spending-uncounted = ni upoštevano
payer-you = ti
expense-received-by = prejel(a)
counted-switch = Upoštevaj v Moji stroški
counted-switch-on = Vklopljeno: tvoj delež se prišteje k Moji stroški
counted-switch-off = Izklopljeno: tvoj delež se v Moji stroški ne prikaže
counted-groups = Upoštevane skupine
counted-groups-intro = Tvoj delež v teh skupinah se prišteje k Moji stroški in k proračunom.
counted-groups-converted = { $from }, pretvorjeno v { $to }
counted-groups-encrypted = Ta izbira je šifrirana s tvojim računom in te spremlja na tvojih napravah.
counted-groups-empty = Na tej napravi še ni skupine.
counted-save-failed = Te izbire ni bilo mogoče shraniti. Poskusi znova.
budget-left = Ostane { $amount }
budget-over = Preseženo za { $amount }
budget-empty = Ni proračuna
budget-define = Določi proračun
budget-sheet-title = Proračun
budget-average = Povpr. zadnji 3 meseci: { $amount }
budget-month = Mesečni proračun
budget-per-day = približno { $amount } na dan
budget-month-start = Mesec se začne na dan
off-budget = Izven proračuna
off-budget-undo = Nazaj v proračun
budget-rollover = Prenesi ostanek v naslednji mesec
carry-spent = { $amount } upoštevano
month-day = { $day }. { $month }
budget-upcoming = Prihajajoče
budget-by-category = Po kategorijah
budget-ceilings =
    { $count ->
        [0] Brez meje
        [one] { $count } meja
        [two] { $count } meji
        [few] { $count } meje
       *[other] { $count } mej
    }
my-spending-groups-read = Vključeno: { $read } od { $total } skupin
budget-for = Proračun { $category }
budget-alert = Opozori me pri 80 %
budget-alert-hint = Izračunano na tej napravi
budget-invalid = Neveljaven znesek za { $category }.
budget-offline = Proračune je mogoče shraniti le s povezavo. Znova se poveži in poskusi še enkrat.
budget-alert-near = { $category }: { $percent } % mesečnega proračuna
budget-alert-over = { $category }: mesečni proračun presežen
budget-total-near = { $percent } % mesečnega proračuna
budget-total-over = Mesečni proračun presežen
my-spending-search-summary =
    { $count ->
        [one] { $count } zadetek
        [two] { $count } zadetka
        [few] { $count } zadetki
       *[other] { $count } zadetkov
    } · { $total } · osebno in skupine, vsi meseci
projects-join = Pridruži se projektu
projects-import-tricount = Uvozi iz Tricounta
project-actions = Dejanja projekta

status-ongoing = V teku
status-closed = Zaključen
status-archived = Arhiviran

nav-help = Pomoč
nav-privacy = Politika zasebnosti
nav-terms = Pogoji uporabe
nav-legal = Pravno obvestilo

leave-project-title = Zapustiti projekt?
leave-project-message = Izgubil boš dostop s te naprave. Če ne ostane noben član, se projekt in vsi njegovi stroški trajno izbrišejo.
leave-project-unsent = Spremembe, ki čakajo na pošiljanje: { $count }. Z izhodom iz projekta se izbrišejo s te naprave.

add-project-title = Nov projekt
add-project-name-label = Ime projekta
add-project-name-placeholder = Moje potovanje, Sostanovalci 2024…
add-project-participants = Udeleženci
add-project-offline = Brez povezave ni mogoče ustvariti projekta. Znova se poveži in poskusi znova.
add-project-name-required = Projekt potrebuje ime.
add-project-recovered = Prej ustvarjeni projekt »{ $name }« je bil pravkar obnovljen. Preveri ga, preden ustvariš novega.
project-still-confirming = Pravkar ustvarjeni projekt se še potrjuje. Poskusi znova čez dve minuti.

join-link-label = Povezava za deljenje
join-link-hint = Povezava vsebuje ključ za dešifriranje - kopiraj jo v celoti.
join-invalid-link = Ta povezava ni veljavna. Prilepi celotno povezavo za deljenje, vključno z delom za #.
join-wrong-project = Ta povezava je za drug projekt.

import-tricount-link-label = Povezava ali ključ Tricount
import-tricount-key-required = Vnesi povezavo ali ključ Tricount.
import-tricount-unimportable = Nič ni bilo uvoženo: ta Tricount ima člane z računom Tricount ali zneske, ki se ne ujemajo (prizadeti vnosi: { $count }).
projects-import = Uvozi projekt
import-from-tricount = Iz Tricounta
import-from-file = Iz datoteke .json
import-paste = Prilepi iz odložišča
import-privacy = Prebrano na tej napravi. Vsak strošek je pred pošiljanjem šifriran: strežnik ga ne more prebrati.
import-no-file = Še nimaš datoteke?
import-copy-prompt = Kopiraj poziv za pomočnika UI
import-guide = Opis formata (v angleščini)
import-assistant-hint = Prilepi poziv v pogovor, nato še svoje stroške. Pomočnik prebere vse: če želiš, zamenjaj imena z začetnicami.
import-prompt-copied = Poziv kopiran
import-check-title = Preveri uvoz
import-new-project = { $currency } · nov projekt
import-export-copy = { $currency } · kopija izvoza iz Counteda
import-participants = { $count ->
    [one] { $count } udeleženec
    [two] { $count } udeleženca
    [few] { $count } udeleženci
   *[other] { $count } udeležencev
}
import-balances = Stanje po uvozu · { $count ->
    [one] { $count } udeleženec
    [two] { $count } udeleženca
    [few] { $count } udeleženci
   *[other] { $count } udeležencev
}
import-see-all = Prikaži ostale ({ $count })
import-count-expense = { $count ->
    [one] { $count } strošek
    [two] { $count } stroška
    [few] { $count } stroški
   *[other] { $count } stroškov
}
import-count-transfer = { $count ->
    [one] { $count } nakazilo
    [two] { $count } nakazili
    [few] { $count } nakazila
   *[other] { $count } nakazil
}
import-count-gain = { $count ->
    [one] { $count } prejemek
    [two] { $count } prejemka
    [few] { $count } prejemki
   *[other] { $count } prejemkov
}
import-no-entries = Ni stroškov
import-period = Od { $from } do { $to }
import-converted = Pretvorjeno iz { $currencies }
import-inferred-categories = { $count ->
    [one] { $count } strošek bo dobil kategorijo po svojem imenu.
    [two] { $count } stroška bosta dobila kategorijo po svojem imenu.
    [few] { $count } stroški bodo dobili kategorijo po svojem imenu.
   *[other] { $count } stroškov bo dobilo kategorijo po svojem imenu.
}
import-cents-adjusted = { $count ->
    [one] { $count } razdelitev je bila popravljena za en cent.
    [two] { $count } razdelitvi sta bili popravljeni za en cent.
    [few] { $count } razdelitve so bile popravljene za en cent.
   *[other] { $count } razdelitev je bilo popravljenih za en cent.
}
import-legacy-negatives = { $count ->
    [one] { $count } vnos ohrani negativen znesek, kot ga je zapisala starejša različica Counteda.
    [two] { $count } vnosa ohranita negativen znesek, kot ju je zapisala starejša različica Counteda.
    [few] { $count } vnosi ohranijo negativen znesek, kot jih je zapisala starejša različica Counteda.
   *[other] { $count } vnosov ohrani negativen znesek, kot jih je zapisala starejša različica Counteda.
}
import-export-lost = Ni preneseno: ponavljajoči se stroški (že ustvarjeni ostanejo), lastne ali preimenovane kategorije, emoji in proračuni, kdo je prevzel katerega udeleženca, kdo je dodal posamezen strošek. Strežnik kopije ne more prebrati, lahko le ugiba, da ponavlja obstoječi projekt.
import-removed-unknown = Ta izvoz je iz starejše različice: odstranjeni udeleženci se vrnejo kot udeleženci.
import-compare = Primerjaj s svojimi zapiski. Counted preveri, ali se vsak strošek izide, ne more pa vedeti, ali je bil kak znesek napačno prebran.
import-clear-clipboard = Po uvozu počisti odložišče
import-clear-clipboard-hint = Počisti se le kopirani element, ne zgodovina tipkovnice.
import-clipboard-not-cleared = Odložišča ni bilo mogoče počistiti.
import-confirm = Uvozi projekt
import-confirm-empty = Ustvari projekt
import-sending-title = Uvažanje
import-sent-count = Poslani vnosi: { $sent } / { $total }
import-sending-hint = Stroški so pred pošiljanjem šifrirani na tej napravi. Pusti Counted odprt do konca.
import-failed-title = Uvoz ni uspel
import-failed-count = { $count ->
    [one] { $count } težava.
    [two] { $count } težavi.
    [few] { $count } težave.
   *[other] { $count } težav.
} Nič ni bilo ustvarjeno. Popravi in poskusi znova.
import-entry = Vnos { $number }
import-entry-named = Vnos { $number } »{ $name }«
import-field-line = { $field }: { $message }
import-more-problems = in še { $count }
import-copy-problems = Kopiraj težave
import-copy-problems-hint = Če je datoteko napisal pomočnik UI, jih prilepi v isti pogovor: vedel bo, kako jo popraviti. Sicer jih pošlji tistemu, ki ti je dal datoteko.
import-problems-copied = Težave kopirane
import-pick-again = Izberi drugo datoteko
import-paste-again = Prilepi znova
import-pick-file = Izberi datoteko
import-field-project = Projekt
import-field-participants = Udeleženci
import-field-name = Ime
import-field-date = Datum
import-field-amount = Znesek
import-field-paid-by = Plačal(a)
import-field-split = Za koga
import-field-type = Vrsta
import-field-currency = Valuta
import-field-rate = Tečaj
import-field-category = Kategorija
import-field-description = Opomba
import-problem-unknown-field = neznano polje »{ $key }«
import-problem-unknown-field-unnamed = ime polja ni del formata
import-problem-missing-field = manjka polje »{ $key }«
import-problem-null-field = »{ $key }« je null
import-problem-duplicate-key = »{ $key }« je v istem objektu zapisan dvakrat
import-problem-wrong-shape = ta vrednost je napačnega tipa
import-problem-shape-paid-by = mora biti ime ali objekt imen in zneskov
import-problem-shape-split = mora biti seznam imen, {"{"}"amounts": ...{"}"} ali {"{"}"parts": ...{"}"}
import-problem-not-a-participant = »{ $name }« ni udeleženec
import-problem-appears-twice = »{ $name }« se pojavi dvakrat
import-problem-twins = »{ $first }« in »{ $second }« bi lahko zamenjali
import-problem-hidden = vsebuje neviden znak ({ $char })
import-problem-too-many-marks = preveč diakritičnih znamenj na eni črki
import-problem-empty = polje je prazno
import-problem-too-long = več kot { $max } znakov
import-problem-not-positive = mora biti pozitivno število
import-problem-amount-out-of-range = znesek je zunaj dovoljenega obsega
import-problem-too-many-decimals = več kot dve decimalki
import-problem-bad-date = »{ $value }« mora biti zapisan kot LLLL-MM-DD
import-problem-date-out-of-range = { $value } je zunaj dovoljenega obsega
import-problem-sum-mismatch = vsota ({ $total }) se ne ujema z zneskom ({ $expected })
import-problem-bad-parts = deleži morajo biti pozitivna števila
import-problem-transfer-needs-split = nakazilo potrebuje »split«
import-problem-sends-and-receives = »{ $name }« hkrati pošilja in prejema to nakazilo
import-problem-currency-needs-rate = »currency« potrebuje »rate«
import-problem-same-currency = »{ $code }« je valuta projekta
import-problem-unknown-currency = neznana valuta »{ $code }«
import-problem-bad-rate = tečaj mora biti pozitivno število
import-problem-converted-out-of-range = pretvorjeni znesek je zunaj dovoljenega obsega
import-problem-conversion-mismatch = znesek se ne ujema z izvirnim zneskom, pomnoženim s tečajem
import-problem-unknown-category = neznana kategorija »{ $id }«
import-problem-unknown-type = neznana vrsta »{ $value }«
import-problem-too-many-entries = preveč vnosov: { $count }, največ 5000
import-problem-too-many-people = število oseb: { $count }, največ 100
import-problem-no-people = ni udeležencev
import-problem-file-total = vnosi skupaj presegajo 10.000.000.000.000
import-problem-row-unreadable = v izvozu ga ni bilo mogoče prebrati: znova izvozi projekt iz naprave, na kateri se odpre
import-refused-too-large = Datoteka ali kopirano besedilo je večje od 5 MB. Razdeli ga na dva projekta.
import-refused-not-text = To ni besedilo. Znova ga shrani kot datoteko .json.
import-refused-no-code = Odložišče ne vsebuje kode za uvoz. Kopiraj celoten odgovor pomočnika, nato tapni »Prilepi znova«.
import-refused-prompt = Odložišče vsebuje poziv, ne odgovora pomočnika. Prilepi poziv v pogovor s svojim pomočnikom, dodaj svoje stroške, nato kopiraj njegov celoten odgovor in tapni »Prilepi znova«.
import-refused-problem-list = Odložišče vsebuje seznam težav. Prilepi ga v pogovor s pomočnikom, nato kopiraj njegov popravljeni odgovor.
import-refused-tricount = Odložišče vsebuje povezavo Tricount. Raje uporabi »Iz Tricounta«.
import-refused-cut-off = Odgovor je videti odrezan. Prosi pomočnika za datoteko .json namesto besedila.
import-refused-malformed = Besedilo je napačno oblikovano v vrstici { $line }, stolpcu { $column }. Pogosto manjka vejica ali narekovaj. Pomočnika znova prosi za datoteko.
import-refused-too-complex = Besedilo je pregloboko gnezdeno ali predolgo v vrstici { $line }, stolpcu { $column }.
import-refused-not-counted = To ni datoteka za uvoz v Counted.
import-refused-newer-version = Ta datoteka je iz novejše različice: posodobi Counted.
import-refused-unreadable = Datoteke ni bilo mogoče prebrati. Znova jo shrani kot datoteko .json.
import-clipboard-empty = Odložišče ne vsebuje besedila. Znova kopiraj odgovor. Geslo, kopirano iz upravitelja gesel, se nikoli ne prebere.
import-clipboard-denied = Counted ne more prebrati odložišča. Dovoli lepljenje, ko se prikaže vprašanje, ali izberi datoteko.
import-clipboard-denied-ios = Counted ne more prebrati odložišča. Dovoli ga v Nastavitve > Counted > Prilepi iz drugih aplikacij ali izberi datoteko.
import-clipboard-blocked-web = Counted ne more prebrati odložišča. Dovoli odložišče v nastavitvah tega spletnega mesta ali izberi datoteko.
import-unfinished = Uvoz ni končan. Stanje bo nepopolno, dokler se ne konča.
import-resume = Nadaljuj
import-resume-wrong-file = To ni datoteka, s katero se je ta uvoz začel. Znova izberi isto datoteko ali kopiraj isto besedilo.
import-resume-tricount-changed = Ta Tricount se je spremenil od začetka uvoza. Zapusti projekt in ga uvozi znova.
import-elsewhere = Uvoz poteka na drugi napravi. Stanje bo nepopolno, dokler se ne konča. Projekt odpri znova pozneje.
import-finish-anyway = Vseeno končaj
import-finish-anyway-warning = Nekateri vnosi morda manjkajo. Projekt bo prikazal stanje tega, kar je bilo uvoženo.

### Expenses

save = Shrani
saving = Shranjevanje…
adding = Dodajanje…
link-copied = Povezava kopirana
missing-encryption-key = Manjka šifrirni ključ.
missing-encryption-key-title = Manjka šifrirni ključ
missing-encryption-key-hint = Uporabljena povezava ne vsebuje ključa za dešifriranje tega projekta. Uporabi celotno povezavo, ki jo je delil ustvarjalec.
project-locked-hint = Ta naprava nima ključa tega projekta. Odpri njegovo povezavo za deljenje, da ga odkleneš.
expenses-unreadable = Nekaterih vnosov na tej napravi ni mogoče prebrati in niso všteti v vsote. Posodobi aplikacijo, da jih vidiš.
project-unlock = Odkleni
project-no-local-data-hint = Prijavi se, da prvič naložiš podatke tega projekta.
project-gone-title = Ta projekt ne obstaja več
project-gone-hint = Izbrisan je bil, ko ga je zapustil zadnji član. Povezava za deljenje ne deluje več, tudi če jo znova odpreš.

expense-add = Dodaj strošek
transfer-add = Dodaj nakazilo
expense-edit-title = Uredi strošek
expense-category = Kategorija
expense-category-auto = Samodejno · { $emoji }
emoji-picker-label = Emoji
emoji-none = Brez emojija
expense-currency = Valuta zneska
amount-op-add = Plus
amount-op-subtract = Minus
amount-op-multiply = Krat
amount-op-divide = Deljeno
amount-op-equals = Enako
amount-op-done = Končano
expense-rate = Menjalni tečaj (neobvezno)
expense-rate-hint = Pusti prazno za tečaj Evropske komisije (InforEuro) za { $month }: 1 { $from } = { $rate } { $to }.
expense-rate-invalid = Vnesi menjalni tečaj, večji od 0.
expense-rate-unavailable = Samodejni tečaj ni na voljo - vnesi ga ročno.
expense-delete-title = Izbriši strošek
expense-delete-message = »{ $name }« bo trajno izbrisan. Tega ni mogoče razveljaviti.
expense-inconsistent-amounts = Zneski se ne ujemajo
expenses-empty = Ni stroškov
expenses-show-more = Prikaži več (še { $count })

expense-type-expense = Strošek
expense-type-transfer = Nakazilo
expense-type-gain = Prejemek
expense-type-group = Vrsta
expense-paid-by = plačal(a)
expense-sent-by = poslal(a)

expense-name-required = Ime je obvezno.
expense-amount-not-positive = Znesek mora biti večji od 0.
expense-amount-unclear = Nejasen znesek. Preveri rdečega.
expense-no-payer = Izberi vsaj enega plačnika.
expense-no-debtor = Izberi vsaj eno osebo, ki dolguje.
expense-invalid-date = Ta datum ni veljaven.
expense-payers-mismatch = Vsota plačnikov je { $sum }, kar se ne ujema z zneskom stroška ({ $total }).
expense-debtors-mismatch = Vsota dolžnikov je { $sum }, kar se ne ujema z zneskom stroška ({ $total }).

participants-none = Nihče
participants-everyone = Vsi ({ $count })
participants-some = { $count } od { $total }
participants-select-all = Izberi vse
participants-by-shares = Po deležih
split-amounts = Zneski
participants-remaining = Ostane { $amount }
participants-over-by = { $amount } preveč
participants-who-paid = Kdo je plačal?
participants-who-received = Kdo je prejel?
participants-who-transfers = Kdo nakazuje?
participants-who-receives = Kdo prejme?
participants-for-whom = Za koga?

stats-total-expenses = Skupni stroški
stats-my-expenses = Moji stroški

tab-expenses = Stroški
tab-balance = Stanje
tab-reimbursements = Poravnava
balance-gets-back = Dobi nazaj
balance-owes = Dolguje
balance-settled = Poravnano
reimbursements-empty-title = Vse je poravnano!
reimbursements-empty-hint = Predlogi za poravnavo se prikažejo tukaj, ko računi niso uravnoteženi
reimbursement-owes = { $debtor } dolguje { $creditor }
reimbursement-record = Poravnaj
settlement-recorded = Poravnava zabeležena.
reimbursement-pay-with = Plačaj
reimbursement-pay-shared-by-title = Delil { $name }
reimbursement-pay-check-recipient = Pred pošiljanjem preveri ime prejemnika, ki ga prikaže tvoja aplikacija.
reimbursement-pay-title = Plačaj { $name }
reimbursements-mine-title = Dolguješ
reimbursements-others-title = Druga povračila
copy = Kopiraj

user-selection-title = Kateri udeleženec si?
user-selection-hint = Izberi svoje ime s seznama.
user-selection-required = Izberi udeleženca.
identity-claimed = Povezano z računom
identity-claimed-by = Račun { $name }
identity-taken-repick = Drug račun je prevzel udeleženca, ki si ga uporabljal. Izberi drugega.
participant-gone-repick = Udeleženec, ki si ga uporabljal, je bil odstranjen iz tega projekta. Izberi drugega.

edit-project-title = Uredi projekt
edit-project-new-badge = novo
edit-project-deferred-new-members = dodajanje novih članov
edit-project-deferred-removals = odstranjevanje članov
edit-project-offline-deferred = Brez povezave: { $items } bo uveljavljeno ob ponovni povezavi.

export-failed = Izvoz ni uspel: { $reason }

history-expense-added = Strošek dodan: { $name }
history-expense-edited = Strošek urejen: { $name }
history-expense-deleted = Strošek izbrisan: { $name }
move-expense = Premakni v projekt
move-expense-title = Premakni v…
move-current = Trenutni
move-converted = { $currency }, preračunano po mesečnem tečaju
move-note-personal = V naslednjem koraku boš izbral, kdo je plačal in za koga. Strošek bo zapustil Moje stroške.
move-note-group = Strošek bo zapustil { $project } za vse člane, stanje skupine pa bo preračunano. V naslednjem koraku boš izbral, kdo je plačal in za koga.
move-banner = Iz { $from } v { $to }
move-submit = Premakni
move-done = Strošek premaknjen v { $project }
history-expense-moved = Strošek premaknjen v drug projekt: { $name }
personal-badge = Osebno
move-members =
    { $count ->
        [one] { $count } član
        [two] { $count } člana
        [few] { $count } člani
       *[other] { $count } članov
    }
history-project-edited = Projekt urejen: { $name }
history-name-changed = Ime: »{ $from }« → »{ $to }«
history-description-added = Opis dodan: »{ $value }«
history-description-removed = Opis odstranjen: »{ $value }«
history-description-changed = Opis: »{ $from }« → »{ $to }«

### Sweep

field-amount = Znesek
expense-name-placeholder = Restavracija, nakupi…
name-suggestions = Predlogi
expense-actions = Dejanja stroška
expense-your-share = Tvoj delež
expense-your-share-value = Tvoj delež: { $amount } { $currency }
expense-share-percent = { $percent } %
expense-added-by = Dodano: { $name }, { $date }
expense-inconsistent-detail = Zneski se ne ujemajo: { $paid } plačano, { $owed } dolgovano, za strošek { $total }. Uredi strošek, da to popraviš.
missing-access-key = Manjka dostopni ključ. Odpri ta projekt prek njegove povezave za deljenje.
filter-all = Vse
filter-my-payments = Moja plačila
filter-my-debts = Kaj dolgujem
expense-filter-group = Filter
expenses-search = Iskanje stroškov
expenses-no-match = Noben strošek se ne ujema.
expenses-search-open = Iskanje
expenses-search-clear = Počisti iskanje
expenses-search-summary =
    { $count ->
        [one] { $count } zadetek
        [two] { $count } zadetka
        [few] { $count } zadetki
       *[other] { $count } zadetkov
    } · { $total } · vsi meseci
participants-shares-for = Deleži za { $name }
participants-amount-for = Znesek za { $name }
participants-unfix = Odkleni znesek za { $name }
reimbursement-add = Dodaj poravnavo
project-forget = Odstrani z mojega seznama
project-history-title = Zgodovina
history-kind-add = Dodano
history-kind-delete = Izbrisano
history-kind-edit = Urejeno
export = Izvozi
export-json = Izvozi JSON
export-csv = Izvozi CSV
share-link = Deli
copy-link = Kopiraj povezavo
in-app-browser = Nadaljuj v svojem brskalniku: ta aplikacija lahko izgubi projekt.
copy-link-failed = Povezave ni bilo mogoče kopirati
open-in-app = Odpri v aplikaciji
not-found-title = Stran ni najdena
not-found-back = Nazaj na projekte

### Charts

charts-period = Obdobje
period-all = Vse
period-month = Mesec
period-3months = 3 mes.
period-year = Leto
period-custom = Po meri
charts-tab-categories = Kategorije
charts-tab-trends = Trendi
charts-total-spent = Skupaj porabljeno
charts-avg-per-person = Povp. na osebo
charts-expense-count =
    { $count ->
        [one] { $count } strošek
        [two] { $count } stroška
        [few] { $count } stroški
       *[other] { $count } stroškov
    }
charts-nothing-to-show = Ničesar za prikaz
charts-my-share-skipped =
    { $count ->
        [one] 1 projekt ni upoštevan - udeleženec ni izbran ali se njegovi podatki niso naložili.
        [two] { $count } projekta nista upoštevana - udeleženec ni izbran ali se njuni podatki niso naložili.
        [few] { $count } projekti niso upoštevani - udeleženec ni izbran ali se njihovi podatki niso naložili.
       *[other] { $count } projektov ni upoštevanih - udeleženec ni izbran ali se njihovi podatki niso naložili.
    }

### Categories

category-food = Hrana
category-transport = Prevoz
category-accommodation = Nastanitev
category-leisure = Prosti čas
category-shopping = Nakupovanje
category-services = Storitve
category-parties-gifts = Zabave in darila
category-other = Drugo
categories-manage = Upravljaj kategorije
categories-title = Kategorije
categories-yours = Tvoje kategorije
categories-builtin = Privzete
categories-add = Dodaj kategorijo
categories-in-parent = v kategoriji { $parent }
categories-renamed-from = preimenovana · prvotno { $name }
categories-hidden-hint = skrita · njeni stroški gredo v kategorijo { $other }
categories-always-shown = vedno prikazana
categories-hidden = Skrita
categories-new = Nova kategorija
categories-edit = Uredi kategorijo
categories-parent = Šteje se v kategorijo
categories-parent-hint = V statistiki vseh tvojih projektov se { $name } šteje v kategorijo { $parent }.
categories-create = Ustvari
categories-hide = Skrij to kategorijo
categories-hide-hint = Njeni stroški se vsem članom prikažejo v kategoriji { $other }.
categories-delete-title = Izbrišem „{ $name }“?
categories-delete-body = Zadevni stroški ({ $count }) se vrnejo v kategorijo { $parent }. Noben strošek ni izbrisan.
categories-delete-body-unknown = Njeni stroški se vrnejo v kategorijo { $parent }. Noben strošek ni izbrisan.
categories-delete-warning = Kategorija izgine za vse člane projekta.
categories-summary-created = Ustvarjene: { $count }
categories-summary-renamed = Preimenovane: { $count }
categories-summary-hidden = Skrite: { $count }
categories-summary-default = Ni lastnih kategorij
categories-offline = Kategorije je mogoče upravljati le s povezavo. Znova se poveži in poskusi še enkrat.
categories-error-too-many = Projekt ima največ 20 lastnih kategorij.
categories-error-full = Ta projekt je dosegel omejitev kategorij.
categories-error-name = Poimenuj kategorijo.
categories-error-missing = Ta kategorija se je medtem spremenila. Zapri in poskusi znova.
history-category-created = Kategorija ustvarjena: { $name }
history-category-edited = Kategorija urejena: { $name }
history-category-deleted = Kategorija izbrisana: { $name }
default-shares-title = Privzeta razdelitev
default-shares-caption = Privzeti deleži ob dodajanju stroška
default-shares-less = En delež manj za { $name }
default-shares-more = En delež več za { $name }
default-shares-count =
    { $count ->
        [one] { $count } delež
        [two] { $count } deleža
        [few] { $count } deleži
       *[other] { $count } deležev
    }
charts-project = Projekt
charts-all-projects = Vsi projekti
charts-date-from = Od
charts-date-to = Do
charts-total = Skupaj
charts-tab-people = Osebe
charts-tab-projects = Projekti
charts-scope = Čigavi stroški
charts-scope-group = Skupina
charts-scope-me = Jaz
charts-currency = Valuta
charts-my-share = Moj delež
charts-share-of-total = { $pct } % od { $total }
charts-i-paid = Plačal sem
charts-paid-more = { $amount } več od mojega deleža
charts-paid-less = { $amount } manj od mojega deleža
charts-paid-even = Točno moj delež
charts-part-title = Tvoj del v vsaki kategoriji
charts-part-desc = Sivo je, kar je porabila skupina, barvno, kar si porabil ti.
charts-breakdown-title = Razčlenitev po kategorijah
charts-breakdown-desc = Tapni izsek ali vrstico za prikaz stroškov.
charts-of-total = { $amount } od { $total }
charts-show-all = Pokaži vse ({ $count })
charts-show-less = Pokaži manj
charts-spend-title = Stroški skozi čas
charts-group-by = Združi po
bucket-day = Dan
bucket-week = Teden
bucket-month = Mesec
charts-avg = povp.
charts-cat-title-day = { $category }, dan za dnem
charts-cat-title-week = { $category }, teden za tednom
charts-cat-title-month = { $category }, mesec za mesecem
charts-cat-desc = Izberi kategorijo in jo spremljaj skozi čas.
charts-running-title = Skupna vsota
charts-running-desc = Od { $date }.
charts-avg-per-day = { $amount } / dan v povprečju
charts-avg-per-week = { $amount } / teden v povprečju
charts-avg-per-month = { $amount } / mesec v povprečju
charts-people-title = Kdo je nosil skupino
charts-people-desc = Kaj je kdo plačal, poleg tega, kar je porabil.
charts-paid = Plačano
charts-fair-share = Pošten delež
charts-you = (ti)
charts-net-more = plačal več
charts-net-less = plačal manj
charts-balance-title = Tvoje stanje skozi čas
charts-balance-desc = Nad črto ti skupina dolguje. Pod njo ti dolguješ skupini.
charts-owed = Dolgujejo ti
charts-owe = Dolguješ
charts-projects-title = Tvoj delež po projektih
charts-projects-desc = Vsote se vodijo po valutah.
history-empty = Ni dogodkov
history-by = { $name }
not-found-hint = Ta stran ne obstaja ali je bila premaknjena.
payers-title-paid-by = Plačal(a)
payers-title-sender = Pošiljatelj
payers-title-received-by = Prejel(a)
gain-rule-notice = Odslej tisti, ki prejme prejemek, dolguje drugim njihov delež. Stanja v tej skupini so se spremenila in poravnana skupina lahko spet kaže dolgove: poravnaj jih z nakazilom.
gain-rule-notice-dismiss = Razumem
debtors-title-debtors = Dolguje
debtors-title-recipients = Prejemniki
debtors-title-beneficiaries = Upravičenci
debtors-title-for = Za
debtors-title-recipient = Prejemnik
expense-split-between = razdeljeno med { $count }
expense-people =
    { $count ->
        [one] { $count } oseba
        [two] { $count } osebi
        [few] { $count } osebe
       *[other] { $count } oseb
    }

### Welcome

welcome-title = Tvoji računi niso nikogaršnja stvar.
welcome-subtitle = Deli stroške s prijatelji.
welcome-note = Brezplačno. Brez računa. Brez oglasov.
welcome-link-title = Ena povezava in vsi sodelujejo.
welcome-link-body = Nikomur ni treba ustvariti računa.
welcome-link-account = Račun? Nikoli obvezen. Služi temu, da svoje projekte najdeš na drugi napravi, povabiš prijatelje iz aplikacije in deliš svoje podatke za plačilo.
welcome-demo-project = Vikend v Lyonu
welcome-private-title = Nihče ne more brati tvojih računov. Niti mi.
welcome-private-body = Imena, zneski, projekti: vse se šifrira na tvoji napravi. Ključ imaš samo ti.
welcome-private-names = Imena
welcome-private-amounts = Zneski
welcome-private-projects = Projekti
welcome-scan-title = Fotografiraj račun.
welcome-scan-body = Znesek, datum in kategorija se izpolnijo sami. Vse se dogaja na tvojem telefonu. Fotografija se ne shrani.
welcome-eu-title = 100 % evropsko
welcome-no-ads = Brez oglasov
welcome-no-trackers = Brez sledilnikov
welcome-step = Korak { $current } od { $total }
welcome-next = Naprej
welcome-skip = Preskoči
welcome-start = Začni
welcome-how-it-works = Kako točno deluje?

### Help

help-intro = Pogosto vprašanje? Tapni za prikaz odgovora.
help-create-project-q = Kako ustvarim projekt?
help-create-project-a = Na začetnem zaslonu tapni gumb + spodaj. Poimenuj projekt, izberi valuto in končano.
help-add-participants-q = Kako dodam udeležence?
help-add-participants-a = Odpri projekt in dodaj udeležence s seznama članov. Vsak udeleženec lahko strošek plača ali ga dolguje.
help-share-project-q = Kako delim projekt?
help-share-project-a = Deli URL projekta (tistega v naslovni vrstici). Vsak s povezavo si lahko projekt ogleda in ga ureja.
help-add-expense-q = Kako dodam strošek?
help-add-expense-a = V projektu tapni +, vnesi znesek, povej, kdo je plačal in med koga razdeliti. Izbereš lahko tudi datum, ki ni današnji.
help-types-q = Kakšna je razlika med stroškom, nakazilom in prejemkom?
help-types-expense = - nakup ene osebe, razdeljen med več oseb.
help-types-transfer = - povračilo ene osebe drugi, brez delitve.
help-types-gain = - prejeti denar (povračilo, darilo), ki pripada več osebam: kdor ga je prejel, dolguje ostalim njihov delež.
help-gain-filter-q = Kje najdem prejemek v filtrih?
help-gain-filter-a = Prejemek, ki si ga prejel(a), je pod »Kaj dolgujem«: ostalim dolguješ njihov delež. Prejemek, v katerem imaš delež, je pod »Moja plačila«.
help-past-date-q = Lahko strošek datiram v preteklost?
help-past-date-a = Da, polje datuma je prosto. Čas ustvarjanja zapisa se hrani ločeno.
help-who-owes-q = Kako Counted ugotovi, kdo komu dolguje?
help-who-owes-a = Counted izračuna neto stanje vsakega udeleženca (kar je založil minus kar dolguje), nato predlaga najkrajše zaporedje nakazil, ki vse poravna.
help-minimal-transfers-q = Zakaj je število predlaganih nakazil minimalno?
help-minimal-transfers-a = Algoritem najprej poveže stanja, ki se natančno izničijo, nato obdela preostanek od največjega upnika do največjega dolžnika. Rezultat: manj nakazil za poravnavo vsega.
help-import-tricount-q = Kako uvozim projekt iz Tricounta?
help-import-tricount-a = Na začetnem zaslonu tapni gumb »+« spodaj, nato
help-import-tricount-b = Prilepi povezavo za deljenje Tricounta, ki ga želiš uvoziti.
help-import-json-q = Kako uvozim stroške iz druge aplikacije ali preglednice?
help-import-json-a = Counted prebere datoteko JSON v svojem formatu za uvoz, pomočnik UI pa jo lahko napiše iz skoraj česar koli. Tapni »+«, nato »Uvozi projekt« in »Kopiraj poziv za pomočnika UI« ali izberi datoteko, ki jo že imaš.
help-encryption-q = So moji podatki šifrirani?
help-encryption-a = Da. Counted združuje dve zagotovili:
help-encryption-e2ee-term = Šifriranje od konca do konca
help-encryption-e2ee-def = - vse med tabo in strežnikom potuje šifrirano.
help-encryption-zero-term = Ničelni dostop
help-encryption-zero-def = - podatke šifriraš pred pošiljanjem, strežnik pa hrani le šifrirano besedilo. Nimamo možnosti, da bi ga prebrali.
help-encryption-see = Za podrobnosti glej
help-forgot-password-q = Kaj se zgodi, če pozabim geslo?
help-forgot-password-warning = Nihče ga ne more obnoviti namesto tebe.
help-forgot-password-a = Tvoje geslo varuje tvoje šifrirne ključe in nam ni nikoli poslano: nihče - niti mi - ne more dešifrirati tvojih projektov namesto tebe. Hrani ga na varnem, najbolje v upravitelju gesel.
help-forgot-password-recovery = Z obnovitvenim ključem iz Nastavitev izbereš novo geslo in dobiš vse nazaj. Brez obnovitvenega ključa pozabljeno geslo izbriše tvoje nastavitve, plačilne podatke in kode prijateljev.
help-archive-delete-q = Kako arhiviram ali izbrišem projekt?
help-archive-delete-a = Na zaslonu projekta odpri meni in izberi
help-archive-delete-b = da ga skriješ, a ohraniš. Projekt je dokončno izbrisan, ko ga zapusti zadnji član.
help-delete-account-q = Kako izbrišem svoj račun?
help-delete-account-a = Odpri Nastavitve in uporabi »Izbriši moj račun«. Takojšnje je in ga ni mogoče razveljaviti.
help-contact = Še kakšno vprašanje? Piši nam na

# Receipt scanning (mobile only)
expense-scan = Skeniraj račun
scan-in-progress = Branje računa…
scan-error-capture = Fotografije ni bilo mogoče posneti. Poskusi znova ali vnesi strošek ročno.
scan-error-unreadable = Na tem računu ni nič berljivega. Vnesi strošek ročno.
scan-check-amount = Preveri skupni znesek - ni bil jasno natisnjen.
scan-take-photo = Posnemi fotografijo
scan-choose-photo = Izberi fotografijo
expense-converted-from = Plačano { $amount } { $from } · 1 { $from } = { $rate } { $to }
project-currency = Valuta
project-currency-locked = Valuta se določi ob ustvarjanju projekta.
currency-search = Poišči valuto

update-required-title = Potrebna je posodobitev
update-required-body = Ta različica Counteda je prestara za komunikacijo s strežnikom. Posodobi jo, da nadaljuješ z uporabo aplikacije.
update-required-button = Posodobi

notifications-label = Obvestila
notifications-title = Obvestila
notifications-empty = Nič novega
notifications-reminder = Dolguješ { $amount } v { $project }

friends-title = Prijatelji
friends-signedout-title = Povabi prijatelje brez povezave
friends-add-title = Dodaj prijatelja
friends-add-from-project = Dodaj kot prijatelja
friends-status-friend = Prijatelja
friends-status-sent = Poslano
friends-request-sent = Prošnja poslana
friends-no-account-key = Za upravljanje prijateljev na tej napravi se znova prijavi.
friends-incoming-title = Prošnje
friends-accept = Sprejmi
friends-decline = Zavrni
friends-list-title = Moji prijatelji
friends-remove = Odstrani
friends-remove-confirm-title = Odstrani prijatelja
friends-remove-confirm-message = { $email } ne bo več med tvojimi prijatelji, ti pa ne več med njegovimi. Kdorkoli od vaju lahko kasneje pošlje novo prošnjo.
friends-no-key = Še ni pripravljeno
friends-key-mismatch = Strežnik je za tvoj račun poslal javni ključ, ki se ne ujema s tvojim zasebnim ključem. Tvoja varnostna koda je skrita, povabila pa so v tej napravi izklopljena: morda nekdo posega v strežnik.
keypair-mismatch = Ključi, ki jih je strežnik poslal za tvoj račun, se ne ujemajo s tistimi na tej napravi. Povabila in menjave ključa so tu izklopljeni, dokler se ne ujamejo: nekdo morda posega v strežnik.
friends-outgoing-title = Poslano
friends-notify = Obvesti s sporočilom
friends-notify-message = Prehajam na Counted za naše skupne stroške. Brezplačna registracija na https://counted.fr z naslovom { $email }: tam čaka moja prošnja za prijateljstvo.
friends-notify-copied = Sporočilo kopirano
friends-notify-copy-failed = Sporočila ni bilo mogoče kopirati
guests-hint-later = Pozneje
invite-friends-title = Povabi prijatelje
invite-friends-hint = Ključ projekta je na tej napravi šifriran za vsakega prijatelja. Strežnik ga nikoli ne vidi.
invite-friends-empty = Še ni prijateljev za povabilo.
invite-friends-button = Povabi
invite-sent = { $count ->
    [one] Povabilo poslano
    [two] Poslani { $count } povabili
    [few] Poslana { $count } povabila
   *[other] Poslanih { $count } povabil
}
invitation-badge = Povabilo
invitation-to = Pridruži se »{ $name }«
invitation-to-unnamed = Pridruži se projektu
invitation-unreadable = Tega povabila na tej napravi ni mogoče odpreti
invitation-from = Od { $email }
invitation-accept = Pridruži se
invitation-decline = Zavrni

# Participants in the create and edit modals, and the "who are you?" picker - see
# docs/plans/friends.md §11.
participants-you-badge = Ti
participants-others = Drugi udeleženci
participants-removed = Odstranjeni
participant-restore = Obnovi
participants-duplicate = »{ $name }« je že na seznamu.
participants-input-label = Dodaj prijatelja ali vpiši ime
participants-input-placeholder = Prijatelj ali katero koli ime
participants-suggest-friend = Prijatelj · pridruži se kot »{ $name }«, prejme povabilo
participants-suggest-not-ready = Prijatelj · še ni pripravljen
participants-suggest-guest = Dodaj »{ $text }«
participants-suggest-guest-sub = Gost
participants-friends = Tvoji prijatelji
participants-all-friends = Vsi prijatelji
participants-invite-badge = Povabi
participants-guest-badge = Gost
participants-rename = Preimenuj: { $name }
participants-remove = Odstrani: { $name }
participants-rename-label = Novo ime
participants-rename-save = Shrani ime
participants-rename-hint = Ime, ki ga v tem projektu vidijo vsi. Povabilo gre še vedno na { $email }.
participants-invited-badge = Povabljen
participants-invited-sub = { $email } · še ni sprejeto
participants-invited-pending = Povabilo še ni sprejeto
participants-unlinked = Ni povezano z računom
add-project-create-invite = Ustvari in povabi: { $count }
edit-project-save-invite = Shrani in povabi: { $count }
edit-project-you-are = V tem projektu si { $name }
edit-project-no-identity = Še nisi izbral(a), kdo si
edit-project-switch = Zamenjaj
edit-project-choose = Izberi
invite-failed = Teh povabil ni bilo mogoče poslati: { $emails }
invite-waiting = Ti prijatelji morajo enkrat odpreti Counted, preden jih je mogoče povabiti: { $emails }
key-offer-title = Želiš odpreti { $name }?
key-offer-body = Zate je prispel nov dostop do tega projekta. Sprejmi ga, če prihaja od nekoga, ki ga poznaš.
key-offer-use = Odpri
invite-again = Povabi znova
friend-picker-title = Dodaj prijatelje
user-selection-invited-hint = { $email } te je povabil(a) v »{ $project }«.
user-selection-suggested = Predlagano
user-selection-suggested-sub = { $email } te je dodal(a) pod tem imenom
user-selection-confirm-as = Sem { $name }
user-selection-missing = Tvojega imena ni tukaj? Prosi udeleženca, naj te doda v nastavitvah projekta.

## Ponavljajoči se stroški

repeat-label = Ponavljaj
repeat-none = Se ne ponavlja
repeat-weekly = Vsak teden
repeat-biweekly = Vsaka 2 tedna
repeat-monthly = Vsak mesec
repeat-quarterly = Vsake 3 mesece
repeat-yearly = Vsako leto
repeat-every-weeks = Vsakih { $count } tednov
repeat-every-months = Vsakih { $count } mesecev
repeat-every-years = Vsakih { $count } let
repeat-custom = Po meri…
repeat-every = Vsakih
repeat-unit-weeks = tednov
repeat-unit-months = mesecev
repeat-unit-years = let
repeat-on-weekday = na dan: { $weekday }
repeat-on-day = { $day }. v mesecu
repeat-on-day-month = { $day }. { $month }
repeat-month-end = V krajših mesecih pade na zadnji dan.
repeat-ends = Konec
repeat-ends-never = Nikoli
repeat-ends-on = Na datum
repeat-ends-after = Po
repeat-fewer = Manj
repeat-more = Več
repeat-last-on = zadnji { $date }
repeat-variable = Znesek se vsakič spremeni
repeat-variable-hint = Vsak se doda z zadnjim zneskom in označi »za potrditev«.
repeat-done = Končano
repeat-no-end = Brez konca
repeat-until = Do { $date }
repeat-occurrences = Število ponovitev: { $count }
repeat-offline = Potrebna je povezava. Sam strošek lahko vseeno dodaš.
repeat-foreign = Ponavlja se kot { $amount } { $currency }, enkrat preračunano po današnjem tečaju. Opozorjen boš, če se tečaj spremeni za več kot 5 %.
repeat-backfill = Začne se v preteklosti. Stroški, dodani zdaj: { $count }.
add-and-repeat = Dodaj in ponavljaj
weekday-1 = ponedeljek
weekday-2 = torek
weekday-3 = sreda
weekday-4 = četrtek
weekday-5 = petek
weekday-6 = sobota
weekday-7 = nedelja
recurring-title = Ponavljajoči se stroški
recurring-strip = Ponavljajoči se stroški: { $count }
recurring-next = Naslednji: { $name }, { $date }
recurring-to-confirm = Za potrditev: { $count }
recurring-per-month = Na mesec, pribl.
recurring-your-share = Tvoj delež
recurring-active = Aktivni
recurring-paused = Zaustavljeni
recurring-finished = Končani
recurring-paid-by = plača { $name }
recurring-next-on = Naslednji { $date }
recurring-progress = { $done } od { $total }
recurring-rate-badge = Tečaj spremenjen za { $percent } %
recurring-empty = Nič se še ne ponavlja. Ko dodajaš strošek, izberi »Ponavljaj«: najemnina, naročnine, računi.
recurring-next-ones = Naslednji
recurring-added-so-far = Doslej dodano
recurring-set-up-by = Ustvaril(a)
recurring-pause = Zaustavi
recurring-resume = Nadaljuj
recurring-stop = Ustavi ponavljanje
recurring-stop-title = Ustaviti »{ $name }«?
recurring-stop-message = Ne bo se več ponavljal. Že dodani stroški ostanejo.
recurring-resume-title = Nadaljevati »{ $name }«?
recurring-resume-message = Naslednji { $date }. Datumi, zamujeni med zaustavitvijo, se ne dodajo.
recurring-edit-title = Uredi ponavljajoči se strošek
recurring-edit-banner = Spremembe veljajo od { $date }. Že dodani stroški ostanejo, kot so.
recurring-next-on-label = Naslednji
recurring-next-too-early = Naslednji datum mora biti po zadnjem že dodanem strošku.
recurring-use-stop = Za konec uporabi »Ustavi ponavljanje« pri ponavljajočem se strošku.
recurring-drift = Tečaj { $currency } se je od nastanka spremenil za { $percent } %. Vsak se še vedno doda kot { $amount } { $project_currency } (1 { $currency } = { $rate }). Po današnjem tečaju bi bilo { $today_amount } { $project_currency }.
recurring-use-rate = Uporabi današnji tečaj
recurring-keep = Obdrži { $amount } { $currency }
recurring-added = Dodani ponavljajoči se stroški: { $count }
recurring-blocks-removal = { $name } še ni mogoče odstraniti: del { $rules }. Odstrani { $name } iz njih ali jih ustavi, nato znova shrani.
history-recurring-added = Samodejno dodano: { $name } ({ $date })
history-recurring-created = Ponavljajoči se strošek ustvarjen: { $name }
history-recurring-edited = Ponavljajoči se strošek urejen: { $name }
history-recurring-paused = Ponavljajoči se strošek zaustavljen: { $name }
history-recurring-resumed = Ponavljajoči se strošek nadaljevan: { $name }
history-recurring-stopped = Ponavljajoči se strošek ustavljen: { $name }
occurrence-recurring = Ponavljajoči se strošek
occurrence-auto = Samodejno dodano iz ponavljajočega se stroška.
occurrence-auto-next = Samodejno dodano iz ponavljajočega se stroška. Naslednji { $date }.
occurrence-auto-stopped = Samodejno dodano iz ponavljajočega se stroška, ki je bil medtem ustavljen.
occurrence-manage = Upravljaj
estimate-badge = Za potrditev
planned-badge = Načrtovano
catch-up-add = Dodaj: { $day }
evening-reminder-offer = Opomnik ob { $time }?
evening-reminder-no = Ne, hvala
evening-reminder-yes = Da
evening-reminder-title = Večerni opomnik
evening-reminder-time = Čas opomnika
evening-reminder-text = Je bil danes kak strošek?
category-parts-title = Več kategorij
category-parts-single = Samo ena
category-parts-add = Kategorija
category-parts-too-much = Kategorije skupaj dosegajo ali presegajo celoten znesek.
category-parts-row =
    { $category } · { $count } { $count ->
        [two] kategoriji
        [few] kategorije
       *[other] kategorij
    }
wallets-title = Kartice in računi
wallets-unspecified = Ni navedeno
wallets-groups = Skupine
wallets-error-too-many = Največ osem: najprej nekaj arhiviraj.
wallet-sheet-title = Kartica ali račun
wallet-deferred = Odloženo plačilo
wallet-debit-day = Bremenitev dne
wallet-debit-on = Bremenitev { $day }. { $month }
wallet-paid-with = Plačano z
wallet-archive = Arhiviraj
wallets-offline = Kartice in račune je mogoče upravljati le s povezavo. Znova se poveži in poskusi še enkrat.
wallets-error-name = Vnesi ime.
wallets-error-missing = To se je medtem spremenilo. Zapri in poskusi znova.
history-wallet-added = Dodana kartica ali račun: { $name }
history-wallet-edited = Urejena kartica ali račun: { $name }
history-wallet-archived = Arhivirana kartica ali račun: { $name }
expense-pending = V čakanju
estimate-title = Znesek za potrditev.
estimate-body = Dodano s prejšnjim zneskom. Vnesi pravega, ko ga izveš.
estimate-confirm = Potrdi znesek
apply-to = Uporabi za
apply-this-only = Samo ta strošek
apply-and-next = Tega in naslednje
apply-and-next-hint = Ponavljajoči se strošek se spremeni od { $date }
apply-rule-failed = Strošek je shranjen, ponavljajoči se strošek pa ni bil spremenjen.
occurrence-delete-message = »{ $name }« z dne { $date } bo trajno izbrisan. Ponavljanje se nadaljuje in ta datum se ne vrne.
occurrence-delete-one = Izbriši samo tega
occurrence-delete-stop = Izbriši in ustavi ponavljanje
error-recurring-clock = Ura te naprave prehiteva. Preveri datum in čas.
error-recurring-not-found = Ta ponavljajoči se strošek ne obstaja več.
error-recurring-stale = Nekdo je medtem spremenil ta ponavljajoči se strošek. Znova je naložen: preveri ga in znova shrani.
error-too-many-recurring = Projekt že ima 50 ponavljajočih se stroškov. Ustavi enega, ki ga ne potrebuješ več, da dodaš novega.
error-user-in-recurring = Ta udeleženec je del ponavljajočega se stroška. Najprej ga odstrani iz njega ali strošek ustavi.

home-owed-to-you = Dolgujejo ti
home-you-owe = Dolguješ
home-details-show = Pokaži podrobnosti
home-details-hide = Skrij podrobnosti
home-all-settled = Vse je poravnano
home-pay = Plačaj
home-remind = Opomni
home-remind-message = Majhen opomnik: v { $project } so še neporavnana vračila.
home-remind-sent = Opomnik poslan
home-row-owed = dolgujejo ti
home-row-owe = dolguješ
home-row-settled = Poravnano
home-row-quits = Pri tebi poravnano
home-row-pending =
    { $count ->
        [one] { $count } čakajoče vračilo
        [two] { $count } čakajoči vračili
        [few] { $count } čakajoča vračila
       *[other] { $count } čakajočih vračil
    }
home-totals-partial = Brez projektov brez menjalnega tečaja
error-account-key-changed = Ključ tvojega računa se je spremenil v drugi napravi. Znova se prijavi za nadaljevanje.
settings-security = Varnost
settings-change-password-hint = Tvoji projekti in podatki ostanejo nespremenjeni. Tvoje druge naprave bodo odjavljene.
change-password-title = Spremeni svoje geslo
change-password-current = Trenutno geslo
change-password-new = Novo geslo
change-password-confirm = Potrdi novo geslo
change-password-mismatch = Novi gesli se ne ujemata.
change-password-submit = Spremeni geslo
change-password-submitting = Spreminjam…
change-password-done = Geslo spremenjeno. Tvoje druge naprave so bile odjavljene.
error-rotation-incomplete = Tvoj račun se je medtem spremenil. Poskusi znova.
error-key-lifecycle-unavailable = Še ni na voljo: najprej morajo vsi imeti najnovejšo različico aplikacije.
compromised-title = Spremeni geslo in ključe
compromised-body = Tvoje geslo in ključi računa se zamenjajo, vse druge naprave pa se odjavijo. Tvoji prijatelji bodo videli, da se je tvoja varnostna koda spremenila: ponovno jo primerjajte.
compromised-switch = Moje geslo je morda razkrito
compromised-switch-hint = Zamenja tudi ključe tvojega računa.
compromised-recovery-note = Dodeljen ti bo nov obnovitveni ključ.
compromised-submit = Zamenjaj geslo in ključe
compromised-done = Geslo in ključi računa so zamenjani. Prosi prijatelje, naj primerjajo tvojo novo varnostno kodo.
friends-code-matches = Koda se ujema
friends-code-trusted = Koda potrjena.
settings-recovery-key = Obnovitveni ključ
settings-recovery-key-pending = Nov ključ ga zamenja { $when }. Nisi bil ti? Prekliči s trenutnim ključem.
settings-recovery-key-pending-new = Tvoj novi ključ velja od { $when }.
recovery-key-cancel-replacement = Prekliči nov ključ
recovery-key-title = Tvoj obnovitveni ključ
recovery-key-body = Zapiši si ga ali ga shrani tja, kamor lahko dostopaš le ti. Counted ga ne more znova pokazati ali obnoviti namesto tebe.
recovery-key-copy = Kopiraj
recovery-key-copied = Kopirano
recovery-key-save = Shrani kot datoteko
recovery-key-print = Natisni
recovery-key-next = Nadaljuj
recovery-key-confirm-last = Da preveriš, ali je ključ pravilno kopiran, vpiši njegove zadnje 4 znake.
recovery-key-confirm-mismatch = Znaki se ne ujemajo. Preveri jih in poskusi znova.
recovery-key-password-body = Vpiši geslo, da ključ shraniš v račun.
recovery-key-submit = Shrani ključ
recovery-key-done = Obnovitveni ključ shranjen.
recovery-key-replacement-done = Nov ključ shranjen. Trenutnega zamenja čez 72 ur; do takrat trenutni še deluje.
recovery-key-field = Obnovitveni ključ
recovery-key-file-intro = Obnovitveni ključ Counted
recovery-key-cancel-done = Nov ključ je preklican.
recovery-check-body = Enkrat vpiši ali prilepi svoj obnovitveni ključ.
recovery-check-open-file = Odpri datoteko
recovery-check-done = Končano
compromised-new-key = Zdaj shrani nov obnovitveni ključ: zamenja starega.
pending-reset-title = Zahtevana ponastavitev
pending-reset-body = Začne veljati { $when }. Nisi bil ti? Prekliči s svojim geslom.
pending-reset-cancel = Prekliči ponastavitev
pending-reset-cancelled = Ponastavitev je preklicana.
undelivered-notice-title = Varnostno e-sporočilo ni bilo poslano
undelivered-password-changed = Tvoje geslo je bilo spremenjeno
undelivered-recovery-key-set = Obnovitveni ključ ustvarjen
undelivered-recovery-key-replacement = Zahtevan nov obnovitveni ključ
undelivered-reset-requested = Zahtevana ponastavitev računa
undelivered-reset-cancelled = Ponastavitev preklicana
undelivered-account-recovered = Račun obnovljen
undelivered-reset-undone = Račun povrnjen
undelivered-account-disabled = Račun onemogočen
login-forgot = Pozabljeno geslo?
forgot-title = Pozabljeno geslo
forgot-body = Vpiši e-poštni naslov. Če ima račun, pošljemo povezavo za izbiro novega gesla.
forgot-submit = Pošlji povezavo
forgot-sent = Če ima ta naslov račun, je povezava na poti. Poteče čez 24 ur.
reset-title = Pridobi svoj račun nazaj
reset-with-key-body = Vpiši obnovitveni ključ in novo geslo: vse se vrne, kot je bilo.
reset-submit-key = Obnovi moj račun
reset-no-key = Nimam obnovitvenega ključa
reset-without-key-title = Ponastavi brez obnovitvenega ključa
reset-without-key-body = Tvoj račun čez 72 ur začne znova z novim geslom. Projekti se vrnejo iz tvojih naprav in povezav za deljenje; nastavitve, plačilni podatki in kode prijateljev ne. Do takrat trenutno geslo deluje in lahko ponastavitev prekliče.
reset-name = Tvoje ime
reset-submit-request = Ponastavi moj račun
reset-requested = Končano. Novo geslo deluje od { $when }. Do takrat trenutno geslo deluje in lahko to prekliče.
reset-pending-already = Ponastavitev že čaka do { $when }. Nova zahteva začne 72 ur znova.
recovered-done = Račun je spet tvoj. Druge naprave so bile odjavljene.
session-ended = Seja je potekla. Prijavi se znova: tvoji projekti so še vedno tukaj.
login-reset-undoable = To geslo je v zadnjih 30 dneh zamenjala ponastavitev. Če je nisi zahteval, jo razveljavi: račun se vrne, kot je bil.
login-undo-reset = Razveljavi ponastavitev
reset-undone = Ponastavitev je razveljavljena. Račun je kot prej.
error-reset-pending = Novo geslo deluje, ko ponastavitev začne veljati, 72 ur po zahtevi.
error-reset-blocks-key-change = Ponastavitev tega računa čaka. Ta sprememba bo spet delovala, ko ponastavitev začne veljati ali je preklicana.
error-account-disabled = Ta račun je bil izbrisan kmalu po ponastavitvi in čaka na izbris. Prejšnje geslo lahko ponastavitev še razveljavi.
error-deletion-held = Ponastavitev ali menjava ključa čaka. Za brisanje zdaj vnesi obnovitveni ključ, ki si ga imel prej.
error-recovery-key-invalid = Ta obnovitveni ključ ne odpre tega računa.
error-recovery-key-held = Ta novi ključ še ni aktiven.
error-project-key-required = Ta projekt potrebuje svoj ključ. Znova ga odpri prek povezave za deljenje.
names-or = { $first } ali { $last }
participants-admin-badge = Skrbnik
edit-project-succession = Če v projektu ne ostane noben skrbnik, vlogo prevzame oseba z računom, ki je v projektu najdlje.
member-sheet-account = Član z računom
member-actions = Dejanja: { $name }
member-make-admin = Dodeli vlogo skrbnika
member-make-admin-hint = Dobi možnost spreminjanja ključa projekta in odstranjevanja članov.
member-made-admin = { $name } ima zdaj vlogo skrbnika.
group-security = Varnost projekta
group-security-admin = Varnost projekta · imaš vlogo skrbnika
group-rotate = Spremeni ključ projekta
group-rotate-hint = Če je povezava do projekta ušla v napačne roke: imetniki stare povezave izgubijo dostop do projekta.
group-remove = Odstrani koga iz projekta
group-remove-hint = Odvzame dostop in hkrati spremeni ključ.
group-admins-only = Samo za skrbnike.
group-admins-only-account = Samo za skrbnike, ki imajo račun.
group-ask-admin = Vprašaj skrbnika projekta: { $names }.
group-ask-admins = Vprašaj skrbnike projekta: { $names }.
group-ask-an-admin = Vprašaj enega od skrbnikov projekta.
group-with-account = Z računom
group-free = Brezplačno
group-sign-in-hint = Skrbnik projekta ({ $names }) ti nato lahko dodeli vlogo.
group-sign-in-hint-any = Skrbnik projekta ti nato lahko dodeli vlogo.
group-no-admin = Ta projekt nima skrbnika, zato njegovega ključa ni mogoče spremeniti.
group-hide = Skrij koga
group-hide-hint = Osebo skrije s seznamov, dostop pa ji ostane: povezava in ključ še vedno delujeta.
group-recreate-hint = Ta projekt nima skrbnika. Če želiš koga odstraniti, ustvari nov projekt.
group-recreate = Ustvari nov projekt
group-no-admin-yet = Ta projekt še nima skrbnika.
group-creator-hint = Samo ti lahko postaneš skrbnik tega projekta, če ustvariš račun.
group-creator-elsewhere-hint = Skrbnik projekta lahko postane le oseba, ki ga je ustvarila, če ustvari račun. Sicer ustvari nov projekt, če želiš koga odstraniti.
member-revoke-admin = Odvzemi vlogo skrbnika
member-revoke-admin-hint = Spreminjanje ključa projekta in odstranjevanje članov ne bosta več na voljo.
member-revoked-admin = { $name } nima več vloge skrbnika.
member-step-down = Odpovej se vlogi skrbnika
member-step-down-hint = Spreminjanje ključa projekta in odstranjevanje članov ti ne bosta več na voljo.
member-stepped-down = Nimaš več vloge skrbnika.
member-remove = Odstrani iz projekta
member-remove-hint = Spremeni ključ projekta: za { $name } nič novega ne bo več berljivo.
member-hide = Skrij s seznamov
error-user-not-admin = Ta član ni skrbnik.
error-creator-proof-invalid = Ta naprava ni ustvarila tega projekta.
error-project-has-admin = Ta projekt že ima skrbnika.
error-stale-rev = To je bilo medtem spremenjeno v drugi napravi. Poskusi znova.
error-rev-required = Za shranjevanje te spremembe potrebuješ novejšo različico aplikacije. Posodobi aplikacijo.
participants-reloaded = Nekdo je medtem spremenil udeležence. Znova so naloženi: preveri jih in znova shrani.
participants-reload-unreadable = Nekaterih udeležencev v tej napravi ni mogoče prebrati, zato spremembe udeležencev niso bile shranjene. Znova odpri projekt.
error-not-project-admin = To lahko storijo samo skrbniki projekta.
error-user-not-claimed = Ta oseba nima računa, zato ne more biti skrbnik.
error-project-key-rotated = Ključ projekta se je spremenil. Prosi člana za novo povezavo.
error-project-rotating = Ključ projekta se spreminja. Poskusi znova čez trenutek.
error-rotation-expired = Sprememba ključa je trajala predolgo in je bila preklicana. Začni znova.
error-rotation-rows-changed = Projekt se je med spremembo ključa spremenil. Začni znova.
project-rotated-title = Do tega projekta nimaš več dostopa
project-rotated-body = Ključ tega projekta je bil spremenjen. Za novo povezavo prosi skrbnika projekta.
store-locked-title = Tvoji shranjeni podatki so zaklenjeni
store-locked-body = Counted ni mogel odpreti podatkov, shranjenih v tem telefonu. Odkleni telefon in poskusi znova.
store-lost-title = Ta telefon je izgubil ključ do svojih podatkov
store-lost-body = Counted ne more več odpreti podatkov, shranjenih v tem telefonu. Ponastavi ga, da začneš znova: projekti, shranjeni v tvojem računu, se vrnejo, ko se prijaviš.
store-retry = Poskusi znova
store-reset = Ponastavi ta telefon
store-reset-warning = Projekti, ki niso shranjeni v računu, bodo za vedno izgubljeni.
store-reset-confirm = Ponastavi in jih izgubi
store-memory-title = Ta telefon ne more zaščititi tvojih podatkov
store-memory-body = Counted nanj ne shrani ničesar. Prijavi se ob vsakem odprtju aplikacije in tvoji projekti bodo tu.
set-aside-title = Najdeni manjkajoči projekti: { $count }
set-aside-delete-title = Izbrišem te projekte?
set-aside-delete-message = Ta naprava jih bo za vedno izgubila.
project-rotated-open-link = Odpri povezavo
rotation-remove-title = Odstraniti { $name } iz projekta?
rotation-rotate-title = Spremeniti ključ projekta?
rotation-remove-body = Odstranitev člana pomeni ustvarjanje novega ključa. Novo povezavo bo treba deliti z ljudmi brez računa.
rotation-rotate-body = Kdor ima staro povezavo, izgubi dostop do projekta. Novo povezavo bo treba deliti z ljudmi brez računa.
rotation-boxed =
    { $count ->
        [0] Ključ ne bo samodejno poslan nobenemu drugemu članu
        [one] Ključ bo samodejno poslan { $count } članu
        [two] Ključ bo samodejno poslan { $count } članoma
        [few] Ključ bo samodejno poslan { $count } članom
       *[other] Ključ bo samodejno poslan { $count } članom
    }
rotation-by-link-title = Ljudje, ki jim je treba poslati novo povezavo
rotation-by-link-hint = Ti ljudje nimajo računa. Povezavo jim pošlješ takoj zatem.
rotation-names-and = { $first } in { $last }
rotation-names-and-others = { $names } in še { $count }
rotation-confirm-remove = Odstrani in spremeni ključ
rotation-confirm-rotate = Spremeni ključ
claims-reset = Ponastavi, kdo je kdo
claims-reset-title = Ponastaviti, kdo je kdo?
claims-reset-body = Vsak član znova potrdi svojega udeleženca.
claims-reset-first = Najprej ponastavi, kdo je kdo
claims-unsynced = Čakanje na sinhronizacijo
claims-readable = Kdo je kdo je spet berljivo
rotation-sealed =
    { $count ->
        [one] { $shown } element ponovno šifriran
        [two] { $shown } elementa ponovno šifrirana
        [few] { $shown } elementi ponovno šifrirani
       *[other] { $shown } elementov ponovno šifriranih
    }
rotation-done-title = Nov ključ velja
rotation-done-removed = { $name } ni več del projekta.
rotation-done-rotated = Ključ projekta se je spremenil.
rotation-done-boxed =
    { $count ->
        [0] Ključ ni bil samodejno poslan nobenemu drugemu članu.
        [one] Ključ je bil samodejno poslan { $count } članu.
        [two] Ključ je bil samodejno poslan { $count } članoma.
        [few] Ključ je bil samodejno poslan { $count } članom.
       *[other] Ključ je bil samodejno poslan { $count } članom.
    }
rotation-new-link =
    { $count ->
        [0] Nova povezava do projekta
        [one] Nova povezava za pošiljanje · { $count } oseba brez računa
        [two] Nova povezava za pošiljanje · { $count } osebi brez računa
        [few] Nova povezava za pošiljanje · { $count } osebe brez računa
       *[other] Nova povezava za pošiljanje · { $count } oseb brez računa
    }
rotation-link-renewed = Povezava je bila uspešno obnovljena.
security-securing = Zavarovanje…
login-securing-finish = Dokončaj na uporabljeni napravi.
login-securing-recovery = Uporabi obnovitveni ključ
login-securing-reset = Ponastavi geslo
security-recovery-check = Za preverjanje
fault-title = Težava s strežnikom
fault-waiting = Čakanje
fault-ask-link = Prosi za povezavo
fault-replace-keys = Zamenjaj ključe
fault-ask-message = Mi lahko še enkrat pošlješ povezavo do »{ $name }«?
fault-to-redo = Za ponovitev
fault-redo-remove = Odstrani: { $name }
manifest-key-change = Ključ se menja
manifest-member-check = Čakanje na člana
history-key-changed = Ključ projekta spremenjen
history-member-removed = { $name } ni več del projekta
history-claim-converted = Povezava z računom posodobljena: { $name }
project-rotated-row-hint = Ključ je bil spremenjen. Prosi za novo povezavo.

## Settings and Friends redesign (docs/plans/friends-settings-redesign.md)
settings-group-sharing = Deljenje
settings-group-help = Pomoč in informacije
settings-recovery-key-created = Ustvarjen
settings-recovery-key-missing = Še ni ustvarjen
settings-recovery-key-replacing = Zamenjava v teku
settings-password = Geslo
settings-recovery-key-footnote = Brez obnovitvenega ključa pozabljeno geslo izbriše tvoje nastavitve, plačilne podatke in kode prijateljev.
erase-device-row = Izbriši to napravo
erase-device-row-hint = Odjavi te in izbriše podatke, shranjene na tej napravi.
account-delete-hint = Takoj in trajno.
settings-open-source = Odprta koda, AGPL-3.0
settings-upsell-short = Brez računa tvoji projekti ostanejo na tej napravi. Z računom ti sledijo povsod, šifrirani.
settings-locked-group = Z računom
settings-locked-payment-short = Vidijo ga tisti, ki ti dolgujejo
payment-methods-title = Plačilni načini
payment-methods-row-hint = Deljeno s prijatelji
payment-methods-intro = Deljeno s prijatelji. Šifrirano s tvojim računom.
payment-methods-footnote = Plačilni način se deli (največ 20) s člani tvojih projektov na zavihku Poravnava.
payment-method-shared-pill = Deljeno
payment-method-share-groups = Deli v svojih skupinah
payment-method-label-optional = Ime (neobvezno)
payment-method-delete-confirm-title = Izbrisati ta plačilni način?
payment-method-delete-confirm-message = { $name } ne bo več prikazan v tvojih projektih.
payment-methods-empty-title = Ni plačilnega načina
payment-methods-empty-body = Dodaj svoj IBAN ali plačilno aplikacijo: videli ga bodo tisti, ki ti dolgujejo.
payment-method-masked = { $kind }, ki se konča na { $last }
friends-to-check = Za preverjanje
friends-code-changed-row = Njegova koda se je spremenila
friends-own-code = Tvoja varnostna koda
friends-own-code-hint = Tvoji prijatelji vidijo to kodo, ko odprejo tvojo stran. Če je pri njih enaka, res vabijo tebe.
friends-received = Prejete
friends-received-on = Prejeto { $date }
friends-pending = V čakanju
friends-from-project = Iz projekta
friends-accept-label = Sprejmi prošnjo od { $email }
friends-decline-label = Zavrni prošnjo od { $email }
friends-send = Pošlji
friends-sent-hint = Še nima računa? Sporoči ji: sporočilo jo povabi, da se registrira s tem naslovom.
friends-add-shares = Ta oseba bo videla tvoje ime in naslov: { $name }, { $email }
friends-shared-projects = Skupni projekti
friends-shared-count = { $count ->
    [one] { $count } skupni projekt
    [two] { $count } skupna projekta
    [few] { $count } skupni projekti
   *[other] { $count } skupnih projektov
}
friends-shared-all = Pokaži vse
friends-name-pending = Še brez imena
settings-name-title = Tvoje ime
name-shared-hint = Prijatelji vidijo to ime
name-not-shown = Tega imena ni mogoče prikazati. Spremeni ga.
friends-mail-checkbox = Pošlji tudi povabilo po e-pošti
friends-mail-helper = E-pošta ni šifrirana od konca do konca in jo bo obdelal naš ponudnik. Tvoj naslov bo naveden v poslanem sporočilu.
friends-mail-learn-more = Več o tem
friends-sent-mail-hint = Counted pošlje e-pošto na ta naslov, razen če je nedavno prejel povabilo ali se je odjavil.
friends-sent-private-hint = Nič ni zapustilo šifriranja.
friends-add-another = Dodaj še nekoga
unsubscribe-title = Povabila po e-pošti
unsubscribe-body = Ustaviti vsa povabila po e-pošti od Counted na ta naslov? Prijatelji te lahko še vedno povabijo v aplikaciji.
unsubscribe-kept = Da bi se ta izbira upoštevala, Counted hrani prstni odtis naslova, nikoli samega naslova.
unsubscribe-confirm = Nikoli mi ne pošiljaj povabil po e-pošti
unsubscribe-done = Končano. Counted na ta naslov ne bo več pošiljal povabil po e-pošti.
friends-their-code = Njegova varnostna koda
friends-code-compare-hint = Preberita jo skupaj. Isto kodo mora videti na vrhu svoje strani Prijatelji.
friends-no-key-hint = Še ni pripravljeno: njegov ključ se ustvari, ko naslednjič odpre Counted. Do takrat ga ne moreš povabiti.
friends-remove-row = Odstrani iz mojih prijateljev
friends-new-code = Nova koda
friends-key-changed-hint-short = Preverita to kodo skupaj, zunaj te aplikacije. Do takrat so povabila z njim blokirana.
friends-kem-changed-title = Njegov ključ je bil zamenjan
friends-kem-changed-body = Postkvantni del njegovega ključa se je spremenil, njegova koda pa ne. Zavarovanje računa spremeni oboje, zato je morda kdo podtaknil ta ključ. Povabila z njim ostanejo blokirana.
friends-kem-changed-hint = Lahko ga odstraniš in nato pošlješ novo prošnjo: njegov ključ bo znova pripet.
friends-key-unsigned-body = Njegovi ključi se ne ujemajo z njegovo kodo. Povabila z njim ostanejo blokirana.
friends-compare-again = Primerjaj znova
friends-verified = Preverjeno
friends-verified-hint = Vsaka sprememba ključa te bo prosila, da znova primerjaš.
friends-qr = Koda QR
friends-qr-scan = Skeniraj njegovo kodo QR
friends-qr-match = Kodi se ujemata
friends-qr-mark = Označi kot preverjeno
friends-qr-mismatch = Kodi se razlikujeta
friends-qr-none = Kode ni bilo najti
friends-pending-sheet = Prošnja poslana, v čakanju.
friends-withdraw-row = Prekliči prošnjo
friends-empty-title = Še ni prijateljev
friends-empty-body = Dodaj nekoga po e-pošti, nato ga povabi v projekt, ne da bi delil povezavo.
friends-requests-empty-title = Ni prošenj
friends-requests-empty-body = Tu se prikažejo prošnje, ki jih prejmeš in pošlješ.
friends-code-hidden = Tvoja koda je skrita.
friends-code-hidden-body = Ključ, poslan za tvoj račun, se ne ujema s to napravo. Povabila so tu izklopljena.

### Link preview

share-preview-title = Naši stroški na Countedu
share-preview-description = Odpri povezavo in poglej stroške ter kdo komu koliko dolguje. Brez računa, šifrirano na tvoji napravi.

### Currency names

currency-EUR = Evro
currency-AED = Dirham Združenih arabskih emiratov
currency-AFN = Afgani
currency-ALL = Albanski lek
currency-AMD = Armenski dram
currency-AOA = Angolska kvanza
currency-ARS = Argentinski peso
currency-AUD = Avstralski dolar
currency-AWG = Arubski florin
currency-AZN = Azerbajdžanski manat
currency-BAM = Bosansko-hercegovska konvertibilna marka
currency-BBD = Barbadoški dolar
currency-BDT = Bangladeška taka
currency-BHD = Bahrajnski dinar
currency-BIF = Burundski frank
currency-BMD = Bermudski dolar
currency-BND = Brunejski dolar
currency-BOB = Bolivijski boliviano
currency-BRL = Brazilski real
currency-BSD = Bahamski dolar
currency-BTN = Butanski ngultrum
currency-BWP = Bocvanska pula
currency-BYN = Beloruski rubelj
currency-BZD = Belizejski dolar
currency-CAD = Kanadski dolar
currency-CDF = Kongovski frank
currency-CHF = Švicarski frank
currency-CLP = Čilski peso
currency-CNY = Kitajski juan
currency-COP = Kolumbijski peso
currency-CRC = Kostariški kolon
currency-CUP = Kubanski peso
currency-CVE = Zelenortski eskudo
currency-CZK = Češka krona
currency-DJF = Džibutski frank
currency-DKK = Danska krona
currency-DOP = Dominikanski peso
currency-DZD = Alžirski dinar
currency-EGP = Egiptovski funt
currency-ERN = Eritrejska nakfa
currency-ETB = Etiopski bir
currency-FJD = Fidžijski dolar
currency-FKP = Falklandski funt
currency-GBP = Britanski funt
currency-GEL = Gruzijski lari
currency-GHS = Ganski cedi
currency-GIP = Gibraltarski funt
currency-GMD = Gambijski dalasi
currency-GNF = Gvinejski frank
currency-GTQ = Gvatemalski kecal
currency-GYD = Gvajanski dolar
currency-HKD = Hongkonški dolar
currency-HNL = Honduraška lempira
currency-HTG = Haitijski gurd
currency-HUF = Madžarski forint
currency-IDR = Indonezijska rupija
currency-ILS = Izraelski šekel
currency-INR = Indijska rupija
currency-IQD = Iraški dinar
currency-IRR = Iranski rial
currency-ISK = Islandska krona
currency-JMD = Jamajški dolar
currency-JOD = Jordanski dinar
currency-JPY = Japonski jen
currency-KES = Kenijski šiling
currency-KGS = Kirgiški som
currency-KHR = Kamboški riel
currency-KMF = Komorski frank
currency-KPW = Severnokorejski von
currency-KRW = Južnokorejski von
currency-KWD = Kuvajtski dinar
currency-KYD = Kajmanski dolar
currency-KZT = Kazahstanski tenge
currency-LAK = Laoški kip
currency-LBP = Libanonski funt
currency-LKR = Šrilanška rupija
currency-LRD = Liberijski dolar
currency-LSL = Lesotski loti
currency-LYD = Libijski dinar
currency-MAD = Maroški dirham
currency-MDL = Moldavski lev
currency-MGA = Madagaskarski ariari
currency-MKD = Makedonski denar
currency-MMK = Mjanmarski kjat
currency-MNT = Mongolski tugrik
currency-MOP = Macajska pataka
currency-MRU = Mavretanska uguija
currency-MUR = Mavricijska rupija
currency-MVR = Maldivska rufija
currency-MWK = Malavijska kvača
currency-MXN = Mehiški peso
currency-MYR = Malezijski ringit
currency-MZN = Mozambiški metikal
currency-NAD = Namibijski dolar
currency-NGN = Nigerijska naira
currency-NIO = Nikaragovska kordova
currency-NOK = Norveška krona
currency-NPR = Nepalska rupija
currency-NZD = Novozelandski dolar
currency-OMR = Omanski rial
currency-PAB = Panamska balboa
currency-PEN = Perujski sol
currency-PGK = Kina Papue Nove Gvineje
currency-PHP = Filipinski peso
currency-PKR = Pakistanska rupija
currency-PLN = Poljski zlot
currency-PYG = Paragvajski gvarani
currency-QAR = Katarski rial
currency-RON = Romunski lev
currency-RSD = Srbski dinar
currency-RUB = Ruski rubelj
currency-RWF = Ruandski frank
currency-SAR = Saudski rial
currency-SBD = Solomonski dolar
currency-SCR = Sejšelska rupija
currency-SDG = Sudanski funt
currency-SEK = Švedska krona
currency-SGD = Singapurski dolar
currency-SHP = Funt Sv. Helene
currency-SLE = Sierraleonski leone
currency-SOS = Somalski šiling
currency-SRD = Surinamski dolar
currency-SSP = Južnosudanski funt
currency-STN = Dobra Svetega Tomaža in Princa
currency-SVC = Salvadorski kolon
currency-SYP = Sirijski funt
currency-SZL = Esvatinski lilangeni
currency-THB = Tajski baht
currency-TJS = Tadžikistanski somoni
currency-TMT = Turkmenistanski manat
currency-TND = Tunizijski dinar
currency-TOP = Tongovska paanga
currency-TRY = Turška lira
currency-TTD = Dolar Trinidada in Tobaga
currency-TWD = Novi tajvanski dolar
currency-TZS = Tanzanijski šiling
currency-UAH = Ukrajinska grivna
currency-UGX = Ugandski šiling
currency-USD = Ameriški dolar
currency-UYU = Urugvajski peso
currency-UZS = Uzbeški sum
currency-VES = Venezuelski bolivar
currency-VND = Vientnamski dong
currency-VUV = Vanuatujski vatu
currency-WST = Samoanska tala
currency-XAF = Srednjeafriški frank CFA
currency-XCD = Vzhodnokaribski dolar
currency-XCG = Caribbean Guilder
currency-XOF = Zahodnoafriški frank CFA
currency-XPF = Frank CFP
currency-YER = Jemenski rial
currency-ZAR = Južnoafriški rand
currency-ZMW = Zambijska kvača
currency-ZWG = Zimbabwe Gold
badges-title = Moje značke
badges-row-count = { $earned } od { $total }
badges-collection = Moja zbirka
badges-family-discovery = Odkrivanje
badges-family-security = Varnost
badges-family-together = Skupaj
badges-family-personal = Moji stroški
badges-show = Prikaži značke
badges-show-hint = Zbirka in sporočila »Značka pridobljena«
badges-private = Nihče drug ne vidi teh značk. Izračunajo se v tvoji napravi in ne odklenejo ničesar.
badges-earned-toast = Značka pridobljena: { $name }.
badges-earned-on = Pridobljena { $date }
badges-locked = Še ni pridobljena
badge-premier-ticket = Prvi račun
badge-premier-ticket-how = Skeniraj račun, da izpolniš strošek.
badge-touriste = Potovanje
badge-touriste-how = Dodaj strošek v drugi valuti, kot je valuta projekta, na primer v Moji stroški.
badge-recurrent = Ponavljanje
badge-recurrent-how = Ustvari ponavljajoči se strošek.
badge-demenagement = Selitev
badge-demenagement-how = Uvozi projekt iz Tricounta.
badge-archiviste = Arhiv
badge-archiviste-how = Izvozi projekt kot CSV ali JSON.
badge-hors-ligne = Brez povezave
badge-hors-ligne-how = Spremeni projekt brez povezave: sprememba se pošlje, takoj ko boš spet na spletu.
badge-sur-mesure = Po meri
badge-sur-mesure-how = Ustvari svojo kategorijo.
badge-cle-de-secours = Rezervni ključ
badge-cle-de-secours-how = Shrani ključ za obnovitev: z njim dobiš projekte nazaj, če pozabiš geslo.
badge-code-verifie = Koda preverjena
badge-code-verifie-how = Potrdi varnostno kodo prijatelja po menjavi ključa.
badge-cle-changee = Ključ zamenjan
badge-cle-changee-how = Zamenjaj prvi ključ projekta.
badge-a-plusieurs = V družbi
badge-a-plusieurs-how = Nekdo se s svojim računom pridruži enemu od tvojih projektov.
badge-premier-ami = Prvo prijateljstvo
badge-premier-ami-how = Dodaj nekoga med prijatelje.
badge-coordonnees-partagees = Podatki deljeni
badge-coordonnees-partagees-how = Deli način plačila s prijatelji.
badge-premier-budget = Prvi proračun
badge-premier-budget-how = Nastavi proračun v Moji stroški.
badge-budget-tenu = Proračun upoštevan
badge-budget-tenu-how = Cel mesec ostani pod vsemi proračuni v Moji stroški.
badges-shown = Prikazana značka
badges-shown-none = Brez
badges-shown-hint = Vidna drugim članom tvojih skupnih projektov. Privzeto brez.
badge-premiere-heure = Od začetka
badge-premiere-heure-how = Račun ustvarjen pred 1. januarjem 2027.
badge-anniversaire = Obletnica
badge-anniversaire-how = Leta na Countedu: { $years }
badge-shown-note = Ne pove ničesar o zanesljivosti osebe in ne daje nobenih pravic v projektu.
members-title = Člani
members-hint = Tapni značko za podrobnosti.
members-add = Dodaj
members-share-link = Deli povezavo
members-add-confirm = Dodaj { $count }
members-added = { $count ->
    [one] Član dodan
    [two] { $count } člana dodana
    [few] { $count } člani dodani
   *[other] { $count } članov dodanih
}
members-add-friend = Prijatelj

# First project (docs/plans/onboarding-ux.md)
onboarding-question = Kje začeti?
onboarding-share = Deli s prijatelji
onboarding-track = Spremljaj svoje stroške
personal-signedout-title = Tvoji stroški, samo zate
personal-signedout-line = V brezplačnem, šifriranem računu.
personal-signedout-login = Račun že imam
me-sign-in-title = Znova se prijavi
me-sign-in-line = Da odpreš svoje stroške na tej napravi.
me-restart = Začni znova
add-project-currency-fixed = Določi se ob ustvarjanju.
add-project-next = Naprej
add-project-people-title = Udeleženci
add-project-me-placeholder = Tvoje ime
participants-with = Z
participants-guest-name = Ime
participants-from-friends = Iz mojih prijateljev
project-invite-title = Povabi udeležence

santa-title-tag = Skrivni Božiček: brezplačen žreb brez e-pošte · Counted
santa-meta-description = Organiziraj skrivnega Božička v 2 minutah: brezplačen žreb brez računa in e-pošte, izključeni pari in ena povezava za vsakogar.
santa-h1 = Žreb za skrivnega Božička
santa-subtitle = Brezplačen žreb imen, v 2 minutah.
santa-chip-no-email = Brez e-pošte
santa-chip-no-account = Brez računa
santa-chip-nothing-stored = Nič se ne shrani
santa-app-link = Aplikacija
santa-step-event = 1 · Dogodek
santa-step-people = 2 · Udeleženci
santa-step-draw = 3 · Žreb
santa-event-name = Ime
santa-event-name-placeholder = Družinski božič
santa-event-date = Datum
santa-event-budget = Proračun
santa-event-budget-placeholder = 30 €
santa-rules = Navodila za vse
santa-optional = (neobvezno)
santa-rule-main = Ročno izdelano
santa-rule-occasion = Rabljeno je v redu
santa-rule-devine = Ugibamo, kdo je kaj podaril
santa-rule-emballage = Embalaža za večkratno uporabo
santa-rule-mot = Dodaj kratko sporočilce
santa-rule-other = Še kaj? (npr. tema: retro)
santa-next = Naprej
santa-back = Nazaj
santa-local-note = Nič ne zapusti tvojega brskalnika: žreb poteka na tvoji napravi.
santa-organiser-in = Sodelujem tudi jaz
santa-organiser-name = Tvoje ime
santa-me = (jaz)
santa-add-person = Dodaj ime
santa-add = Dodaj
santa-remove = Odstrani { $name }
santa-pairs = Izključeni pari
santa-pairs-hint = Ta dva se ne bosta izžrebala med sabo.
santa-pair = { $a } in { $b }
santa-pair-add = Dodaj
santa-pair-remove = Odstrani ta par
santa-min-people = Najmanjše število oseb: { $count }.
santa-problem-event = Poimenuj dogodek.
santa-problem-name = Manjka ime.
santa-problem-few = Potrebuješ vsaj 4 osebe.
santa-problem-many = Največ 50 oseb.
santa-problem-same = Dve osebi imata enako ime.
santa-problem-no-draw = Žreb ni mogoč: odstrani en izključeni par.
santa-kind = Kakšen žreb?
santa-kind-secret = Skrivni
santa-kind-revealed = Vse razkrito
santa-per-person = Vsak obdari
santa-one-person = 1 osebo
santa-two-people = 2 osebi
santa-summary = Udeleženci: { $count }
santa-draw = Izžrebaj
santa-drawn = Izžrebano
santa-drawn-text = Žreb je končan, zdaj lahko vsakemu pošlješ njegovo povezavo.
santa-see-mine = Poglej svojega
santa-share = Deli
santa-copy = Kopiraj povezavo za { $name }
santa-sent = Poslano
santa-copied = Povezava kopirana.
santa-links-note = Povezave ostanejo v tem brskalniku. Vrni se na to stran, da jih pošlješ znova.
santa-redraw = Žrebaj znova
santa-redraw-warning = Že poslane povezave bodo kazale stari žreb. Tapni še enkrat za potrditev.
santa-new = Nov žreb
santa-share-message = { $name }, tukaj je tvoja povezava za skrivnega Božička »{ $event }«. Če se ne odpre, jo odpri v brskalniku.
santa-you-give = { $name }, tvoje darilo je za
santa-and = { $a } in { $b }
santa-keep-secret = Ohrani skrivnost! Ta povezava je tvoja, ne posreduj je naprej.
santa-all-pairs = Kdo obdari koga
santa-cta-title = Si delite račun za večerjo?
santa-cta-text = Counted vodi račune.
santa-cta = Odkrij
santa-organise-mine = Organiziraj svoj žreb
santa-bad-link = Ta povezava ni popolna. Prosi organizatorja, da ti jo pošlje znova.
santa-how = Kako deluje
santa-how-1-title = Dodaj imena
santa-how-1 = Po potrebi še izključene pare. Najmanj 4 osebe.
santa-how-2-title = Izžrebaj
santa-how-2 = Skrivno ali vse razkrito. Vsak razveseli 1 ali 2 osebi.
santa-how-3-title = Pošlji povezave
santa-how-3 = Prek WhatsAppa, SMS-a ali česar koli. Vsak vidi samo svojo.
santa-faq = Vprašanja
santa-faq-email-q = Ali potrebujem e-poštni naslov?
santa-faq-email-a = Ne. Povezave pošlješ ti, prek aplikacije za sporočila po izbiri.
santa-faq-organiser-q = Lahko sodeluje tudi organizator?
santa-faq-organiser-a = Da. Na njegovem zaslonu je samo njegov rezultat.
santa-faq-seen-q = Kaj vidite vi od našega žreba?
santa-faq-seen-a = Nič. Žreb poteka v tvojem brskalniku in vsak rezultat potuje v povezavi, ki je naš strežnik nikoli ne prejme.
santa-faq-lost-q = Kaj, če izgubim povezave?
santa-faq-lost-a = 30 dni ostanejo v brskalniku, v katerem je bil žreb. Sicer žrebaj znova.
santa-pair-start = Izključen par
santa-you = (ti)
santa-intro = Izžrebaj imena za izmenjavo daril v 2 minutah. Vsak dobi svojo povezavo in izve, komu podari darilo.
santa-tick-free = Brezplačno, brez računa, brez e-poštnega naslova
santa-tick-pairs = Izključeni pari: par se nikoli ne izžreba med sabo
santa-tick-private = Žreb poteka v tvojem brskalniku: mi ne vidimo ničesar
santa-banner-title = Si delite božično večerjo?
santa-banner-text = Counted razdeli stroške med prijatelji. Šifrirano, brezplačno.
santa-banner-cta = Odkrij Counted
santa-nav-features = Funkcije
santa-nav-guides = Vodiči
santa-nav-help = Pomoč
santa-open-app = Odpri aplikacijo
santa-copied-mark = Kopirano
santa-copy-short = Kopiraj
widget-pick = Izberi projekt
widget-pick-action = Izberi
widget-gone = Projekt ni na voljo
widget-new-month = Nov mesec
widget-open = Odpri
widget-sheet-title = Pripomoček
widget-hide-amounts = Skrij zneske
widget-amounts-hidden = Zneski skriti
widget-you = Ti
widget-pays-next = plača
widget-more =
    { $count ->
        [one] +{ $count } član
        [two] +{ $count } člana
        [few] +{ $count } člani
       *[other] +{ $count } članov
    }
widget-owes-you = { $name } ti dolguje
widget-you-owe = Dolguješ: { $name }
widget-list-empty = Ni projektov
widget-label-balance = Stanje projekta
widget-label-list = Moji projekti
app-fault-title = Counted se ne odziva več
app-fault-reload = Znova naloži
boot-old-title = Ta brskalnik je prestar za Counted
boot-old-continue = Vseeno nadaljuj
engine-old-title = Za uporabo aplikacije Counted posodobi Android System WebView
error-certificate = Varna povezava ni mogoča. Preveri datum in uro v telefonu ali poskusi drugo omrežje.
undo = Razveljavi
category-group-with = Združi z…
category-group-title = Združi »{ $name }«
category-group-confirm = Združi
category-group-joined = »{ $name }« se šteje skupaj z »{ $parent }«
category-group-count =
    { $count ->
        [one] { $count } kategorija
        [two] { $count } kategoriji
        [few] { $count } kategorije
       *[other] { $count } kategorij
    }
category-group-head = glavna
category-group-about = O združevanju
category-group-about-body = Kategorije so združene samo v statistiki. Projekti ohranijo imena.
category-group-separate = Loči
category-group-separate-name = Loči »{ $name }«
category-group-separate-all = Loči vse
category-group-separated = »{ $name }« ločena
category-group-separated-all =
    { $count ->
        [one] { $count } kategorija ločena
        [two] { $count } kategoriji ločeni
        [few] { $count } kategorije ločene
       *[other] { $count } kategorij ločenih
    }
category-group-counted = šteje se skupaj z »{ $name }«
category-group-counted-title = V Vseh projektih se šteje skupaj z
category-group-only-you = To vidiš samo ti
charts-own-projects =
    { $count ->
        [one] { $count } projekt
        [two] { $count } projekta
        [few] { $count } projekti
       *[other] { $count } projektov
    }
bulk-select = Izberi
bulk-selected =
    { $count ->
        [one] { $count } izbran
        [two] { $count } izbrana
        [few] { $count } izbrani
       *[other] { $count } izbranih
    }
bulk-all = Vse
bulk-none = Nič
bulk-category-title = Kategorija · { $count }
bulk-category-done =
    { $count ->
        [one] { $count } strošek · { $category }
        [two] { $count } stroška · { $category }
        [few] { $count } stroški · { $category }
       *[other] { $count } stroškov · { $category }
    }
