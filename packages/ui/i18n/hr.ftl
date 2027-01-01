# Hrvatski. Potpun osim pravnih tekstova (legal-, terms-, privacy-), koji postoje samo na engleskom
# i francuskom i za svaku poruku zasebno padaju na en.ftl.

### Common

loading = Učitavanje…
cancel = Odustani
discard-title = Odbaciti promjene?
discard-message = Uneseno će biti izgubljeno.
discard = Odbaci
confirm = Potvrdi
retry = Pokušaj ponovno
delete = Izbriši
back = Natrag
language = Jezik
theme = Tema
theme-light = Svijetla
theme-dark = Tamna
theme-system = Sustav
theme-hint-device = Spremljeno samo na ovom uređaju.
theme-hint-system = Prati izgled ovog uređaja.

### Navigation

nav-main = Glavna navigacija
nav-projects = Projekti
nav-charts = Statistika
nav-settings = Postavke
nav-personal = Osobno
nav-friends-requests = { $count ->
    [one] { $count } zahtjev
    [few] { $count } zahtjeva
   *[other] { $count } zahtjeva
}
nav-friends-codes = { $count ->
    [one] { $count } kod za provjeru
    [few] { $count } koda za provjeru
   *[other] { $count } kodova za provjeru
}
settings-waiting = za dovršiti
dock-notice-title = Donja traka se mijenja
dock-notice-personal = Kartica Osobno
dock-notice-friends = Kartica Prijatelji
dock-notice-charts = Na vrhu stranice Projekti i svakog projekta
dock-notice-settings = U gornjem desnom kutu stranice Projekti

### Connectivity

offline-banner = Izvan mreže
offline-pending =
    { $count ->
        [one] { $count } na čekanju
        [few] { $count } na čekanju
       *[other] { $count } na čekanju
    }

sync-conflict-edit = Sukob: uređivanje „{ $name }” nije uspjelo (stavka izbrisana). Preskočeno.
sync-conflict-other = Sukob: operacija na „{ $name }” nije uspjela (stavka izbrisana). Preskočeno.
sync-error = Greška sinkronizacije: { $reason }
sync-held = Izmjena „{ $name }” nije mogla biti poslana. Ostaje na ovom uređaju.
sync-held-unnamed = Jedna izmjena nije mogla biti poslana. Ostaje na ovom uređaju.
sync-storage-full = Pohrana ovog uređaja je puna: sinkronizacija je zaustavljena. Tvoje izmjene ostaju ovdje i bit će poslane kasnije.
queue-not-saved = Ova izmjena nije mogla biti spremljena na ovom uređaju. Ništa nije promijenjeno.
unsent-title = Neposlane izmjene
unsent-row-hint = Ove izmjene trenutačno se ne mogu poslati s ovog uređaja. Ostaju ovdje dok ih ne bude moguće poslati ili dok ih ne odbaciš.
unsent-body = Dodirni izmjenu da je odbaciš.
unsent-body-choice = Dodirni izmjenu da je vidiš ili odbaciš.
unsent-unnamed = Izmjena bez naziva
unsent-discard-title = Odbaciti ovu izmjenu?
unsent-discard-message = Bit će izbrisana s ovog uređaja i nikad neće biti poslana.
unsent-discard-failed = Ova izmjena nije mogla biti odbačena: pohrana ovog uređaja je puna.
choice-toast = Tvoja izmjena „{ $name }” nije mogla biti poslana: čeka tvoj odabir.
choice-toast-unnamed = Jedna izmjena nije mogla biti poslana: čeka tvoj odabir.
choice-badge = Čeka odabir
choice-unsent-waiting = Čeka tvoj odabir
choice-unsent-discard-only = Može se samo odbaciti
choice-kind-edit = Izmjena troška
choice-kind-delete = Brisanje troška
choice-kind-add = Novi trošak
choice-kind-project = Izmjena projekta
choice-conflict-title = Što želiš zadržati?
choice-conflict-body = Isto je promijenjeno u projektu prije nego što je tvoja izmjena mogla biti poslana. Za svaki dio odaberi što zadržavaš. Do tada tvoja izmjena ostaje na ovom uređaju.
choice-part-money = Iznos i podjela
choice-part-project = Naziv i opis
choice-part-newer = Ovaj dio ne može se prikazati ovdje. Ažuriraj aplikaciju da možeš odabrati.
choice-theirs = Sada u projektu
choice-theirs-by = Autor izmjene: { $name }
choice-mine = Tvoja izmjena
choice-keep-mine = Zadrži moju
choice-keep-theirs = Zadrži ono iz projekta
choice-keep-theirs-hint = Tvoja izmjena u ovom dijelu bit će odbačena.
choice-pick-each = Za svaki dio odaberi što zadržavaš.
choice-apply = Primijeni moje odabire
choice-discard-mine = Odbaci moju izmjenu
choice-changed-again = Ovaj trošak ponovno je promijenjen u projektu nakon tvog odabira. Odaberi ponovno.
choice-gone-title = Ovaj trošak je izbrisan
choice-gone-body = Izbrisan je prije nego što je tvoja izmjena mogla biti poslana i ostaje izbrisan. Ako ti još treba, kopiraj unesene podatke ili dodaj novi trošak.
choice-gone-new-title = Ovaj trošak nije mogao biti dodan
choice-gone-new-body = Projekt je izbrisan ili više nisi dio njega. Ako ti trošak još treba, kopiraj unesene podatke.
choice-gone-project-title = Ovaj projekt je izbrisan
choice-gone-project-body = Izbrisan je prije nego što je tvoja izmjena mogla biti poslana i ostaje izbrisan. Ovo je projekt kakav je ovaj uređaj vidio, s tvojom izmjenom.
choice-entered = Uneseni podaci
choice-copy-all = Kopiraj sve
choice-copy-value = Kopiraj ovu vrijednost
choice-discard = Odbaci ovu izmjenu
choice-remove-title = Ovaj trošak je izmijenjen
choice-remove-body = Izmijenjen je u projektu prije nego što je tvoje brisanje moglo biti poslano. Ovo je trošak kakav je sada.
choice-remove-keep = Zadrži trošak
choice-remove-anyway = Ipak izbriši
choice-remove-confirm-title = Izbrisati ovaj trošak?
choice-remove-confirm-body = Ovo brisanje čeka tvoju potvrdu. Ovo je trošak kakav je sada.
choice-move-body = Izmijenjen je u projektu prije nego što je tvoje premještanje moglo biti poslano. Ništa nije premješteno. Ovo je trošak kakav je sada. Ako ga ipak premjestiš, ta će izmjena biti izgubljena.
choice-move-cancel = Odustani od premještanja
choice-move-anyway = Ipak premjesti
choice-moved-body = Kopiran je u „{ $project }”, a zatim ovdje izmijenjen prije nego što je mogao biti uklonjen iz ovog projekta. Zasad je u oba projekta. Ovo je onaj iz ovog projekta kakav je sada. Ako ga ipak premjestiš, ta će izmjena biti izgubljena.
choice-part-status = Status
choice-on-device = Na ovom uređaju
choice-on-device-body = Ova izmjena čeka tvoju potvrdu. Za svaki dio odaberi što zadržavaš. Do tada tvoja izmjena ostaje na ovom uređaju.
choice-unreadable-expense = Ovaj trošak trenutačno se ne može provjeriti. Pokušaj ponovno kad budeš na mreži.
choice-unreadable-project = Ovaj projekt trenutačno se ne može provjeriti. Pokušaj ponovno kad budeš na mreži.
choice-nothing-left = Više nije bilo ničega za odbaciti: ova izmjena već je poslana ili odbačena.

### Errors

error-network = Poslužitelj nije dostupan. Provjeri internetsku vezu.
error-rate-limited = Poslužitelj je preopterećen. Pokušaj ponovno za trenutak.
error-generic = Nešto je pošlo po zlu. Pokušaj ponovno.

error-invalid-email = Ta e-mail adresa nije valjana.
error-invalid-password = Ta lozinka nije valjana.
error-password-too-short = Lozinka mora imati najmanje 12 znakova.
error-client-outdated = Ova verzija aplikacije je zastarjela. Ažuriraj je za prijavu.
error-invalid-link = Ova poveznica nije valjana.
error-batch-too-large = Previše stavki odjednom.
error-payers-required = Odaberi barem jednog platitelja.
error-debtors-required = Odaberi barem jednu osobu koja duguje.
error-duplicate-participant = Sudionik se pojavljuje dvaput na istoj strani.
error-participant-not-in-project = Taj sudionik nije dio ovog projekta.
error-too-many-participants = Previše sudionika za jedan trošak.
error-invalid-credentials = Netočan e-mail ili lozinka.
error-unauthenticated = Prijavi se za tu radnju.
error-email-not-verified = Tvoja e-mail adresa još nije potvrđena.
error-project-not-found = Ovaj projekt više ne postoji.
error-expense-not-found = Ovaj trošak više ne postoji.
error-storage-full = Pohrana je puna: ključ ovog projekta nije bilo moguće spremiti na ovaj uređaj. Sačuvaj poveznicu za dijeljenje.
error-user-not-found = Ovaj sudionik više ne postoji.
error-tricount-not-found = Tricount nije pronađen ili je njegov API vratio grešku.
error-too-many-members = Ovaj projekt je dosegao ograničenje broja članova.
error-identity-taken = Drugi račun već je preuzeo ovog sudionika.
error-claim-proof-invalid = Ovaj uređaj nema ključ projekta pa ne može preuzeti sudionika. Ponovno otvori poveznicu za dijeljenje.
error-user-has-payments = Ovaj sudionik ima troškove u projektu i ne može se ukloniti.
error-resend-cooldown = Pričekaj 60 sekundi prije traženja novog e-maila.
error-self-friend-request = Ne možeš dodati sebe kao prijatelja.
error-not-a-friend = Možeš pozvati samo osobe s popisa prijatelja.
error-friend-has-no-key = Ovaj prijatelj još nije otvorio najnoviju verziju aplikacije. Zamoli ga da se jednom prijavi, pa pokušaj ponovno.
error-friend-request-not-found = Ovaj zahtjev za prijateljstvo više ne postoji.
error-invitation-not-found = Ova pozivnica više ne postoji.
error-too-many-friend-requests = Zasad previše zahtjeva za prijateljstvo. Pokušaj sutra.
error-too-many-invitations = Previše pozivnica na čekanju.
error-invalid-kdf-salt = Postavke šifriranja nisu valjane. Ažuriraj aplikaciju i pokušaj ponovno.
error-mixed-project-batch = Ti sudionici nisu svi u istom projektu.
error-invalid-payload = Ova verzija aplikacije poslala je podatke koje poslužitelj ne prihvaća. Ažuriraj je i pokušaj ponovno.
error-invalid-public-key = Tvoj ključ za šifriranje nije valjan. Ažuriraj aplikaciju i pokušaj ponovno.
error-display-name-stale = Tvoje je ime promijenjeno na drugom uređaju. Pokušaj ponovno.
error-payment-methods-stale = Tvoji podaci za plaćanje promijenjeni su na drugom uređaju. Osvježi i pokušaj ponovno.

### Auth

field-email = E-mail
field-email-placeholder = ti@primjer.hr
field-password = Lozinka
field-name = Ime
field-name-placeholder = Ana Horvat

login-title = Prijava
login-submit = Prijavi se
login-submitting = Prijava…
login-password-placeholder = Tvoja lozinka
login-no-account = Još nemaš račun?
login-unverified = Tvoja e-mail adresa još nije potvrđena. Provjeri sandučić ili ponovno pošalji poveznicu.
login-maybe-unverified = Novi račun? Prvo potvrdi adresu poveznicom koju smo ti poslali ili je pošalji ponovno.
login-resend = Ponovno pošalji poveznicu za potvrdu
login-resending = Slanje…
login-resend-sent = E-mail poslan - provjeri sandučić.

register-submit = Stvori račun
register-submitting = Stvaranje…
register-have-account = Već imaš račun?
register-password-placeholder = Najmanje 12 znakova
register-password-warning = Zapiši svoju lozinku: mi je nikad ne vidimo i ne možemo ti je vratiti.
register-check-email-title = Provjeri e-mail
register-email-sent = E-mail poslan
register-email-sent-hint = Klikni poveznicu u sandučiću za aktivaciju računa.
register-not-received-prefix = Nisi ga dobio? Provjeri spam ili se
register-sign-in-link = prijavi
register-not-received-suffix = da ponovno pošalješ poveznicu.
register-terms-prefix = Stvaranjem računa prihvaćaš naše
register-terms-link = uvjete korištenja
register-terms-and = i našu
register-privacy-link = politiku privatnosti
register-invited-title = Čeka te zahtjev za dijeljenje
register-invited-body = Stvori račun s adresom na koju je stigla pozivnica: zahtjev će se pojaviti ondje.
register-email-from-link = Popunjeno iz poveznice: provjeri je li to tvoja adresa.
register-perks-title = S računom
register-perk-friends = Prijatelji te dodaju putem tvoje adrese
register-perk-payment = Podijeli svoje podatke za plaćanje jednim dodirom
register-continue-without = Nastavi bez računa
register-continue-without-hint = Zahtjev čeka 30 dana: stvori račun s ovom adresom kad god želiš.

settings-title = Postavke
settings-preferences = Postavke
settings-preferences-local = Spremljeno na ovom uređaju.
settings-preferences-synced = Sinkronizirano s tvojim računom, šifrirano.
settings-anonymous-title = Nisi prijavljen
settings-upsell-title = Tvoji projekti na svakom uređaju
settings-upsell-free = Besplatno

account-logout = Odjava
account-logging-out = Odjava…
account-delete-title = Izbriši moj račun
account-delete-confirm-title = Izbriši račun
account-delete-confirm-message = Tvoj račun, sesije i popis projekata bit će trajno izbrisani. Bez tvoje lozinke šifrirani podaci dijeljenog projekta postaju ti nečitljivi - to se ne može poništiti.
erase-device-title = Izbrisati ovaj uređaj?
erase-device-body = Projekti, njihovi ključevi i predmemorija na ovom uređaju bit će izbrisani, a zatim će sesija biti završena. Tvoji projekti ostaju na tvom računu: ponovno se prijavi da ih vratiš.
erase-device-checking = Provjeravam jesu li tvoji projekti na tvom računu…
erase-device-pending = Promjene koje čekaju slanje: { $count }. Ponovno se spoji na internet i pokušaj ponovno.
erase-device-pending-unsent = Izmjene koje se ne mogu poslati: { $count }. Odbaci ih u „Neposlane izmjene“, pa pokušaj ponovno.
erase-device-unreachable = Nije bilo moguće provjeriti jesu li tvoji projekti na tvom računu. Provjeri vezu i pokušaj ponovno.
erase-device-at-risk = Ovi projekti nisu na tvom računu i bit će izgubljeni. Ako ih želiš zadržati, odustani i najprije kopiraj njihovu poveznicu:
erase-device-unconfirmed = Projekt izrađen na ovom uređaju poslužitelj nije potvrdio. Ako postoji, njegov ključ ima samo ovaj uređaj, a brisanjem ga zauvijek gubiš.
erase-device-unconfirmed-other-account = Izrađen je na drugom računu: ako ga želiš zadržati, najprije se prijavi tim računom.
erase-device-unfinished = Osiguravanje nije dovršeno: nakon brisanja ovaj ga uređaj više ne može dovršiti.
erase-device-confirm = Izbriši i odjavi se
erase-device-confirm-anyway = Ipak izbriši
erase-device-erasing = Brisanje…

settings-payment-methods = Podaci za plaćanje
payment-method-kind = Način
payment-method-kind-other = Ostalo
payment-method-label = Naziv
payment-method-label-placeholder = Glavni račun
payment-method-value = Podaci
payment-method-value-placeholder = IBAN, broj telefona, korisničko ime…
payment-method-add = Dodaj
payment-method-deleted = Način plaćanja izbrisan.
payment-method-value-required = Ispuni podatke svakog načina plaćanja ili ga ukloni.
payment-method-label-required = Daj naziv svom prilagođenom načinu.
payment-method-too-long = To je predugo - skrati.
payment-method-invalid-characters = Ukloni prijelome redaka ili nevidljive znakove.
payment-method-limit = Možeš spremiti do { $max } načina plaćanja.
payment-methods-saved = Podaci za plaćanje spremljeni.
payment-methods-offline = Moraš biti na mreži da spremiš podatke za plaćanje.
payment-methods-stale = Tvoji podaci za plaćanje promijenjeni su na drugom uređaju. Ponovno su učitani - pokušaj ponovno.
payment-methods-key-missing = Prijavi se ponovno za upravljanje podacima za plaćanje.
payment-method-copy = Kopiraj { $name }
payment-method-copied = Kopirano.
payment-method-copy-failed = Kopiranje nije uspjelo - označi tekst i kopiraj ga ručno.

verify-email-checking = Potvrđivanje e-mail adrese…
verify-email-welcome = E-mail potvrđen - dobro došao u Counted!
verify-email-request-waiting = E-mail potvrđen. Čeka te zahtjev za dijeljenje.
verify-email-back-to-login = Natrag na prijavu
verify-email-intro = Unesi svoju lozinku i potvrdi da je ova adresa tvoja.
verify-email-submit = Potvrdi moju adresu
verify-email-link-damaged = Ova poveznica izgleda nepotpuno. Ponovno je otvori iz e-maila ili je cijelu kopiraj u preglednik.
verify-email-link-dead = Ova poveznica više ne radi. Možda je istekla (poveznice vrijede 24 sata) ili ju je zamijenila novija registracija. Otvori najnoviji e-mail ili zatraži novu poveznicu ispod.
verify-email-new-link = Pošalji novu poveznicu

### Project status

project-archive = Arhiviraj
project-sheet-invite = Pozovi
project-sheet-recurring = Ponavljajući
project-sheet-edit = Uredi projekt
project-sheet-close = Zatvori projekt
project-sheet-archive = Arhiviraj projekt
project-sheet-reopen = Ponovno otvori projekt
project-sheet-unarchive = Vrati projekt iz arhive
project-sheet-leave = Napusti projekt

### Dates

date-long = { $day }. { $month } { $year }.

month-1 = siječnja
month-2 = veljače
month-3 = ožujka
month-4 = travnja
month-5 = svibnja
month-6 = lipnja
month-7 = srpnja
month-8 = kolovoza
month-9 = rujna
month-10 = listopada
month-11 = studenoga
month-12 = prosinca

month-short-1 = sij
month-short-2 = velj
month-short-3 = ožu
month-short-4 = tra
month-short-5 = svi
month-short-6 = lip
month-short-7 = srp
month-short-8 = kol
month-short-9 = ruj
month-short-10 = lis
month-short-11 = stu
month-short-12 = pro

### Actions

add = Dodaj
create = Stvori
creating = Stvaranje…
edit = Uredi
duplicate = Dupliciraj
leave = Napusti
close = Zatvori
paste = Zalijepi
join = Pridruži se
import = Uvezi
importing = Uvoz…
field-description = Opis
field-date = Datum
date-today = Danas
date-yesterday = Jučer
field-optional = Neobavezno

### Projects

projects-filter-active = Aktivni
projects-filter-all = Svi
projects-count-label = Projekti
projects-empty = Nema projekata
projects-offline-banner = Podaci izvan mreže - ponovno se spoji za osvježavanje.
demo-banner = Demo projekt - samo za čitanje.
demo-start-own = Pokreni vlastiti projekt
demo-badge = Demo
demo-bar = Tvoje promjene nestaju kada zatvoriš ovu karticu.
demo-leave = Započni stvarno
demo-preparing = Pripremamo tvoju demo verziju…
demo-failed = Demo verziju nije bilo moguće pripremiti.
demo-sign-in-blocked = Prijava je isključena u demo verziji. Napusti je kako bi se prijavio ili stvorio račun; tvoji projekti ostaju netaknuti.
projects-no-local-data = Nema lokalnih podataka
projects-no-local-data-hint = Prijavi se da prvi put učitaš svoje projekte.
projects-add = Dodaj projekt
projects-create = Stvori projekt
projects-personal-expense = Osobni trošak
personal-expense-banner = Dodano u Moje troškove
personal-create-signup = Izradi račun
personal-default-name = Moji troškovi
personal-start-line = Šifrirani na tvojim uređajima.
personal-start-action = Stvori „Moji troškovi“
my-spending-prev-month = Prethodni mjesec
my-spending-next-month = Sljedeći mjesec
my-spending-spent = Potrošio si
my-spending-groups = Grupe
my-spending-income = Prihodi
my-spending-balance = Saldo mjeseca
my-spending-unconverted = Udjeli u drugoj valuti ostaju po strani dok tečaj nije poznat.
my-spending-empty = Ništa ovog mjeseca
my-spending-empty-hint = Dodaj trošak pomoću +. Tvoji udjeli u grupama pojavit će se ovdje automatski.
my-spending-share-of = od { $amount }
my-spending-uncounted = ne računa se
payer-you = ti
expense-received-by = primio/la
counted-switch = Računaj u Moji troškovi
counted-switch-on = Uključeno: tvoj udio dodaje se u Moji troškovi
counted-switch-off = Isključeno: tvoj udio ne prikazuje se u Moji troškovi
counted-groups = Računate grupe
counted-groups-intro = Tvoj udio u ovim grupama dodaje se u Moji troškovi i u proračune.
counted-groups-converted = { $from }, preračunato u { $to }
counted-groups-encrypted = Ovaj je izbor šifriran tvojim računom i prati tvoje uređaje.
counted-groups-empty = Još nema grupe na ovom uređaju.
counted-save-failed = Ovaj izbor nije moguće spremiti. Pokušaj ponovno.
budget-left = Preostalo { $amount }
budget-over = Prekoračeno za { $amount }
budget-empty = Nema proračuna
budget-define = Postavi proračun
budget-sheet-title = Proračun
budget-average = Prosj. zadnja 3 mjeseca: { $amount }
budget-month = Mjesečni proračun
budget-per-day = oko { $amount } dnevno
budget-month-start = Mjesec počinje dana
off-budget = Izvan budžeta
off-budget-undo = Vrati u budžet
budget-rollover = Prenesi ostatak u sljedeći mjesec
carry-spent = { $amount } uračunato
month-day = { $day }. { $month }
budget-upcoming = Uskoro
budget-by-category = Po kategoriji
budget-ceilings =
    { $count ->
        [0] Nema granica
        [one] { $count } granica
        [few] { $count } granice
       *[other] { $count } granica
    }
my-spending-groups-read = Uključene grupe: { $read } od { $total }
budget-for = Proračun { $category }
budget-alert = Upozori me na 80 %
budget-alert-hint = Izračunato na ovom uređaju
budget-invalid = Neispravan iznos za { $category }.
budget-offline = Proračuni se spremaju samo uz vezu. Ponovno se poveži i pokušaj opet.
budget-alert-near = { $category }: { $percent } % mjesečnog proračuna
budget-alert-over = { $category }: mjesečni proračun prekoračen
budget-total-near = { $percent } % mjesečnog proračuna
budget-total-over = Mjesečni proračun prekoračen
my-spending-search-summary =
    { $count ->
        [one] { $count } rezultat
        [few] { $count } rezultata
       *[other] { $count } rezultata
    } · { $total } · osobno i grupe, svi mjeseci
projects-join = Pridruži se projektu
projects-import-tricount = Uvezi iz Tricounta
project-actions = Radnje projekta

status-ongoing = U tijeku
status-closed = Zatvoren
status-archived = Arhiviran

nav-help = Pomoć
nav-privacy = Politika privatnosti
nav-terms = Uvjeti korištenja
nav-legal = Pravne informacije

leave-project-title = Napustiti projekt?
leave-project-message = Izgubit ćeš pristup s ovog uređaja. Ako ne ostane nijedan član, projekt i svi njegovi troškovi trajno se brišu.
leave-project-unsent = Promjene koje čekaju slanje: { $count }. Napuštanjem projekta brišu se s ovog uređaja.

add-project-title = Novi projekt
add-project-name-label = Naziv projekta
add-project-name-placeholder = Moje putovanje, Cimeri 2024…
add-project-participants = Sudionici
add-project-offline = Ne možeš stvoriti projekt izvan mreže. Ponovno se spoji i pokušaj ponovno.
add-project-name-required = Projekt treba naziv.
add-project-recovered = Ranije izrađen projekt „{ $name }” upravo je vraćen. Provjeri ga prije nego što izradiš novi.
project-still-confirming = Upravo izrađen projekt još se potvrđuje. Pokušaj ponovno za dvije minute.

join-link-label = Poveznica za dijeljenje
join-link-hint = Poveznica sadrži ključ za dešifriranje - kopiraj je cijelu.
join-invalid-link = Ta poveznica nije valjana. Zalijepi cijelu poveznicu za dijeljenje, uključujući dio nakon #.
join-wrong-project = Ta poveznica je za drugi projekt.

import-tricount-link-label = Tricount poveznica ili ključ
import-tricount-key-required = Unesi Tricount poveznicu ili ključ.
import-tricount-unimportable = Ništa nije uvezeno: ovaj Tricount ima članove s Tricount računom ili iznose koji se ne slažu (zahvaćeni unosi: { $count }).
projects-import = Uvezi projekt
import-from-tricount = Iz Tricounta
import-from-file = Iz datoteke .json
import-paste = Zalijepi iz međuspremnika
import-privacy = Čita se na ovom uređaju. Svaki trošak šifrira se prije slanja: poslužitelj ga ne može pročitati.
import-no-file = Još nemaš datoteku?
import-copy-prompt = Kopiraj upit za AI asistenta
import-guide = Opis formata (na engleskom)
import-assistant-hint = Zalijepi upit u razgovor, a zatim svoje troškove. Asistent čita sve: ako želiš, zamijeni imena inicijalima.
import-prompt-copied = Upit kopiran
import-check-title = Provjeri uvoz
import-new-project = { $currency } · novi projekt
import-export-copy = { $currency } · kopija izvoza iz Counteda
import-participants = { $count ->
    [one] { $count } sudionik
    [few] { $count } sudionika
   *[other] { $count } sudionika
}
import-balances = Stanje nakon uvoza · { $count ->
    [one] { $count } sudionik
    [few] { $count } sudionika
   *[other] { $count } sudionika
}
import-see-all = Prikaži ostale ({ $count })
import-count-expense = { $count ->
    [one] { $count } trošak
    [few] { $count } troška
   *[other] { $count } troškova
}
import-count-transfer = { $count ->
    [one] { $count } prijenos
    [few] { $count } prijenosa
   *[other] { $count } prijenosa
}
import-count-gain = { $count ->
    [one] { $count } primitak
    [few] { $count } primitka
   *[other] { $count } primitaka
}
import-no-entries = Nema troškova
import-period = Od { $from } do { $to }
import-converted = Preračunato iz { $currencies }
import-inferred-categories = { $count ->
    [one] { $count } trošak dobit će kategoriju prema svom nazivu.
    [few] { $count } troška dobit će kategoriju prema svom nazivu.
   *[other] { $count } troškova dobit će kategoriju prema svom nazivu.
}
import-cents-adjusted = { $count ->
    [one] { $count } raspodjela ispravljena je za jedan cent.
    [few] { $count } raspodjele ispravljene su za jedan cent.
   *[other] { $count } raspodjela ispravljeno je za jedan cent.
}
import-legacy-negatives = { $count ->
    [one] { $count } unos zadržava negativan iznos, kako ga je zapisala starija verzija Counteda.
    [few] { $count } unosa zadržavaju negativan iznos, kako ih je zapisala starija verzija Counteda.
   *[other] { $count } unosa zadržava negativan iznos, kako ih je zapisala starija verzija Counteda.
}
import-export-lost = Ne prenosi se: ponavljajući troškovi (već stvoreni ostaju), prilagođene ili preimenovane kategorije, emoji i proračuni, tko je preuzeo kojeg sudionika, tko je dodao koji trošak. Poslužitelj ne može pročitati kopiju, samo pretpostaviti da ponavlja postojeći projekt.
import-removed-unknown = Ovaj izvoz potječe iz starije verzije: uklonjeni sudionici vraćaju se kao sudionici.
import-compare = Usporedi sa svojom vlastitom evidencijom. Counted provjerava slaže li se svaki trošak, ali ne može znati je li neki iznos krivo pročitan.
import-clear-clipboard = Očisti međuspremnik nakon uvoza
import-clear-clipboard-hint = Briše se samo kopirana stavka, ne i povijest tipkovnice.
import-clipboard-not-cleared = Međuspremnik nije moguće očistiti.
import-confirm = Uvezi projekt
import-confirm-empty = Stvori projekt
import-sending-title = Uvoz u tijeku
import-sent-count = Poslani unosi: { $sent } / { $total }
import-sending-hint = Troškovi se šifriraju na ovom uređaju prije slanja. Drži Counted otvoren do kraja.
import-failed-title = Uvoz nije uspio
import-failed-count = { $count ->
    [one] { $count } problem.
    [few] { $count } problema.
   *[other] { $count } problema.
} Ništa nije stvoreno. Ispravi pa pokušaj ponovno.
import-entry = Unos { $number }
import-entry-named = Unos { $number } „{ $name }”
import-field-line = { $field }: { $message }
import-more-problems = i još { $count }
import-copy-problems = Kopiraj probleme
import-copy-problems-hint = Ako je datoteku napisao AI asistent, zalijepi ih u isti razgovor: znat će kako je ispraviti. Inače ih pošalji onome tko ti je dao datoteku.
import-problems-copied = Problemi kopirani
import-pick-again = Odaberi drugu datoteku
import-paste-again = Zalijepi ponovno
import-pick-file = Odaberi datoteku
import-field-project = Projekt
import-field-participants = Sudionici
import-field-name = Naziv
import-field-date = Datum
import-field-amount = Iznos
import-field-paid-by = Platio/la
import-field-split = Za koga
import-field-type = Vrsta
import-field-currency = Valuta
import-field-rate = Tečaj
import-field-category = Kategorija
import-field-description = Bilješka
import-problem-unknown-field = nepoznato polje „{ $key }”
import-problem-unknown-field-unnamed = naziv polja nije dio formata
import-problem-missing-field = nedostaje polje „{ $key }”
import-problem-null-field = „{ $key }” je null
import-problem-duplicate-key = „{ $key }” je dvaput zapisan u istom objektu
import-problem-wrong-shape = ova vrijednost je pogrešnog tipa
import-problem-shape-paid-by = mora biti ime ili objekt imena i iznosa
import-problem-shape-split = mora biti popis imena, {"{"}"amounts": ...{"}"} ili {"{"}"parts": ...{"}"}
import-problem-not-a-participant = „{ $name }” nije sudionik
import-problem-appears-twice = „{ $name }” se pojavljuje dvaput
import-problem-twins = „{ $first }” i „{ $second }” mogli bi se zamijeniti
import-problem-hidden = sadrži nevidljiv znak ({ $char })
import-problem-too-many-marks = previše dijakritičkih znakova na jednom slovu
import-problem-empty = polje je prazno
import-problem-too-long = više od { $max } znakova
import-problem-not-positive = mora biti pozitivan broj
import-problem-amount-out-of-range = iznos je izvan raspona
import-problem-too-many-decimals = više od dvije decimale
import-problem-bad-date = „{ $value }” mora biti zapisan kao GGGG-MM-DD
import-problem-date-out-of-range = { $value } je izvan raspona
import-problem-sum-mismatch = zbroj ({ $total }) ne odgovara iznosu ({ $expected })
import-problem-bad-parts = udjeli moraju biti pozitivni brojevi
import-problem-transfer-needs-split = prijenos treba „split”
import-problem-sends-and-receives = „{ $name }” istodobno šalje i prima ovaj prijenos
import-problem-currency-needs-rate = „currency” treba „rate”
import-problem-same-currency = „{ $code }” je valuta projekta
import-problem-unknown-currency = nepoznata valuta „{ $code }”
import-problem-bad-rate = tečaj mora biti pozitivan broj
import-problem-converted-out-of-range = preračunati iznos je izvan raspona
import-problem-conversion-mismatch = iznos ne odgovara izvornom iznosu pomnoženom s tečajem
import-problem-unknown-category = nepoznata kategorija „{ $id }”
import-problem-unknown-type = nepoznata vrsta „{ $value }”
import-problem-too-many-entries = previše unosa: { $count }, najviše 5000
import-problem-too-many-people = broj osoba: { $count }, najviše 100
import-problem-no-people = nema sudionika
import-problem-file-total = unosi ukupno premašuju 10.000.000.000.000
import-problem-row-unreadable = nije ga moguće pročitati u izvozu: ponovno izvezi projekt s uređaja na kojem se otvara
import-refused-too-large = Datoteka ili kopirani tekst veći je od 5 MB. Podijeli ga na dva projekta.
import-refused-not-text = Ovo nije tekst. Ponovno ga spremi kao datoteku .json.
import-refused-no-code = Međuspremnik ne sadrži kod za uvoz. Kopiraj cijeli odgovor asistenta, a zatim dodirni „Zalijepi ponovno”.
import-refused-prompt = Međuspremnik sadrži upit, a ne odgovor asistenta. Zalijepi upit u razgovor sa svojim asistentom, dodaj svoje troškove, zatim kopiraj cijeli njegov odgovor i dodirni „Zalijepi ponovno”.
import-refused-problem-list = Međuspremnik sadrži popis problema. Zalijepi ga u razgovor s asistentom, a zatim kopiraj njegov ispravljeni odgovor.
import-refused-tricount = Međuspremnik sadrži poveznicu na Tricount. Umjesto toga upotrijebi „Iz Tricounta”.
import-refused-cut-off = Odgovor izgleda odrezano. Zatraži od asistenta datoteku .json umjesto teksta.
import-refused-malformed = Tekst je neispravan u retku { $line }, stupcu { $column }. Često nedostaje zarez ili navodnik. Ponovno zatraži datoteku od asistenta.
import-refused-too-complex = Tekst je preduboko ugniježđen ili predug u retku { $line }, stupcu { $column }.
import-refused-not-counted = Ovo nije Counted datoteka za uvoz.
import-refused-newer-version = Ova datoteka potječe iz novije verzije: ažuriraj Counted.
import-refused-unreadable = Datoteku nije moguće pročitati. Ponovno je spremi kao datoteku .json.
import-clipboard-empty = Međuspremnik ne sadrži tekst. Ponovno kopiraj odgovor. Lozinka kopirana iz upravitelja lozinki nikada se ne čita.
import-clipboard-denied = Counted ne može pročitati međuspremnik. Dopusti lijepljenje kada se to zatraži ili odaberi datoteku.
import-clipboard-denied-ios = Counted ne može pročitati međuspremnik. Dopusti to u Postavke > Counted > Zalijepi iz drugih aplikacija ili odaberi datoteku.
import-clipboard-blocked-web = Counted ne može pročitati međuspremnik. Dopusti međuspremnik u postavkama ove stranice ili odaberi datoteku.
import-unfinished = Uvoz nije dovršen. Stanje će biti nepotpuno dok ne završi.
import-resume = Nastavi
import-resume-wrong-file = Ovo nije datoteka kojom je ovaj uvoz započeo. Ponovno odaberi istu datoteku ili kopiraj isti tekst.
import-resume-tricount-changed = Ovaj Tricount se promijenio otkako je uvoz započeo. Napusti projekt i uvezi ga ponovno.
import-elsewhere = Uvoz je u tijeku na drugom uređaju. Stanje će biti nepotpuno dok ne završi. Kasnije ponovno otvori projekt.
import-finish-anyway = Ipak završi
import-finish-anyway-warning = Neki unosi možda nedostaju. Projekt će prikazati stanje onoga što je uvezeno.

### Expenses

save = Spremi
saving = Spremanje…
adding = Dodavanje…
link-copied = Poveznica kopirana
missing-encryption-key = Nedostaje ključ za šifriranje.
missing-encryption-key-title = Nedostaje ključ za šifriranje
missing-encryption-key-hint = Poveznica koju si koristio ne sadrži ključ potreban za dešifriranje ovog projekta. Koristi punu poveznicu koju je podijelio onaj tko ga je stvorio.
project-locked-hint = Ovaj uređaj nema ključ ovog projekta. Otvori njegovu poveznicu za dijeljenje da ga otključaš.
expenses-unreadable = Neki unosi ne mogu se pročitati na ovom uređaju i nisu uračunati u zbrojeve. Ažuriraj aplikaciju da ih vidiš.
project-unlock = Otključaj
project-no-local-data-hint = Prijavi se da prvi put učitaš podatke ovog projekta.
project-gone-title = Ovaj projekt više ne postoji
project-gone-hint = Izbrisan je kad ga je napustio posljednji član. Poveznica za dijeljenje više ne radi, čak i ako je ponovno otvoriš.

expense-add = Dodaj trošak
transfer-add = Dodaj prijenos
expense-edit-title = Uredi trošak
expense-category = Kategorija
expense-category-auto = Auto · { $emoji }
emoji-picker-label = Emoji
emoji-none = Bez emojija
expense-currency = Valuta iznosa
amount-op-add = Plus
amount-op-subtract = Minus
amount-op-multiply = Puta
amount-op-divide = Podijeljeno
amount-op-equals = Jednako
amount-op-done = Gotovo
expense-rate = Tečaj (neobavezno)
expense-rate-hint = Ostavi prazno za tečaj Europske komisije (InforEuro) za { $month }: 1 { $from } = { $rate } { $to }.
expense-rate-invalid = Unesi tečaj veći od 0.
expense-rate-unavailable = Automatski tečaj nije dostupan - unesi ga ručno.
expense-delete-title = Izbriši trošak
expense-delete-message = „{ $name }” bit će trajno izbrisan. To se ne može poništiti.
expense-inconsistent-amounts = Iznosi se ne slažu
expenses-empty = Nema troškova
expenses-show-more = Prikaži više (još { $count })

expense-type-expense = Trošak
expense-type-transfer = Prijenos
expense-type-gain = Primitak
expense-type-group = Vrsta
expense-paid-by = platio/la
expense-sent-by = poslao/la

expense-name-required = Naziv je obavezan.
expense-amount-not-positive = Iznos mora biti veći od 0.
expense-amount-unclear = Nejasan iznos. Provjeri onaj u crvenom.
expense-no-payer = Odaberi barem jednog platitelja.
expense-no-debtor = Odaberi barem jednu osobu koja duguje.
expense-invalid-date = Taj datum nije valjan.
expense-payers-mismatch = Zbroj platitelja je { $sum }, što ne odgovara iznosu troška ({ $total }).
expense-debtors-mismatch = Zbroj dužnika je { $sum }, što ne odgovara iznosu troška ({ $total }).

participants-none = Nitko
participants-everyone = Svi ({ $count })
participants-some = { $count } od { $total }
participants-select-all = Odaberi sve
participants-by-shares = Po udjelima
split-amounts = Iznosi
participants-remaining = Preostalo { $amount }
participants-over-by = { $amount } previše
participants-who-paid = Tko je platio?
participants-who-received = Tko je primio?
participants-who-transfers = Tko prenosi?
participants-who-receives = Tko prima?
participants-for-whom = Za koga?

stats-total-expenses = Ukupni troškovi
stats-my-expenses = Moji troškovi

tab-expenses = Troškovi
tab-balance = Stanje
tab-reimbursements = Podmirenje
balance-gets-back = Dobiva natrag
balance-owes = Duguje
balance-settled = Podmireno
reimbursements-empty-title = Sve je podmireno!
reimbursements-empty-hint = Prijedlozi za podmirenje pojavljuju se ovdje kad računi nisu u ravnoteži
reimbursement-owes = { $debtor } duguje { $creditor }
reimbursement-record = Podmiri
settlement-recorded = Podmirenje zabilježeno.
reimbursement-pay-with = Plati
reimbursement-pay-shared-by-title = Podijelio { $name }
reimbursement-pay-check-recipient = Provjeri ime primatelja koje prikazuje tvoja aplikacija prije slanja.
reimbursement-pay-title = Plati { $name }
reimbursements-mine-title = Ti duguješ
reimbursements-others-title = Ostali povrati
copy = Kopiraj

user-selection-title = Koji si sudionik?
user-selection-hint = Odaberi svoje ime s popisa.
user-selection-required = Odaberi sudionika.
identity-claimed = Povezano s računom
identity-claimed-by = Račun { $name }
identity-taken-repick = Drugi račun preuzeo je sudionika kojeg si koristio. Odaberi drugog.
participant-gone-repick = Sudionik kojeg si koristio uklonjen je iz ovog projekta. Odaberi drugog.

edit-project-title = Uredi projekt
edit-project-new-badge = novo
edit-project-deferred-new-members = dodavanje novih članova
edit-project-deferred-removals = uklanjanje članova
edit-project-offline-deferred = Izvan mreže: { $items } primijenit će se pri ponovnom spajanju.

export-failed = Izvoz nije uspio: { $reason }

history-expense-added = Trošak dodan: { $name }
history-expense-edited = Trošak uređen: { $name }
history-expense-deleted = Trošak izbrisan: { $name }
move-expense = Premjesti u projekt
move-expense-title = Premjesti u…
move-current = Trenutni
move-converted = { $currency }, preračunato po mjesečnom tečaju
move-note-personal = U sljedećem koraku biraš tko je platio i za koga. Trošak će napustiti Moje troškove.
move-note-group = Trošak će napustiti { $project } za sve članove, a saldo grupe bit će ponovno izračunat. U sljedećem koraku biraš tko je platio i za koga.
move-banner = Iz { $from } u { $to }
move-submit = Premjesti
move-done = Trošak premješten u { $project }
history-expense-moved = Trošak premješten u drugi projekt: { $name }
personal-badge = Osobno
move-members =
    { $count ->
        [one] { $count } član
        [few] { $count } člana
       *[other] { $count } članova
    }
history-project-edited = Projekt uređen: { $name }
history-name-changed = Naziv: „{ $from }” → „{ $to }”
history-description-added = Opis dodan: „{ $value }”
history-description-removed = Opis uklonjen: „{ $value }”
history-description-changed = Opis: „{ $from }” → „{ $to }”

### Sweep

field-amount = Iznos
expense-name-placeholder = Restoran, namirnice…
name-suggestions = Prijedlozi
expense-actions = Radnje troška
expense-your-share = Tvoj udio
expense-your-share-value = Tvoj udio: { $amount } { $currency }
expense-share-percent = { $percent } %
expense-added-by = Dodano: { $name }, { $date }
expense-inconsistent-detail = Iznosi se ne slažu: { $paid } plaćeno, { $owed } dugovano, za trošak od { $total }. Uredi trošak da to ispraviš.
missing-access-key = Nedostaje pristupni ključ. Otvori ovaj projekt putem njegove poveznice za dijeljenje.
filter-all = Sve
filter-my-payments = Moja plaćanja
filter-my-debts = Što dugujem
expense-filter-group = Filtar
expenses-search = Pretraži troškove
expenses-no-match = Nijedan trošak ne odgovara.
expenses-search-open = Pretraži
expenses-search-clear = Očisti pretragu
expenses-search-summary =
    { $count ->
        [one] { $count } rezultat
        [few] { $count } rezultata
       *[other] { $count } rezultata
    } · { $total } · svi mjeseci
participants-shares-for = Udjeli za { $name }
participants-amount-for = Iznos za { $name }
participants-unfix = Otključaj iznos za { $name }
reimbursement-add = Dodaj podmirenje
project-forget = Ukloni s mog popisa
project-history-title = Povijest
history-kind-add = Dodano
history-kind-delete = Izbrisano
history-kind-edit = Uređeno
export = Izvezi
export-json = Izvezi JSON
export-csv = Izvezi CSV
share-link = Podijeli
copy-link = Kopiraj poveznicu
in-app-browser = Nastavi u svom pregledniku: ova aplikacija može izgubiti projekt.
copy-link-failed = Poveznica se nije mogla kopirati
open-in-app = Otvori u aplikaciji
not-found-title = Stranica nije pronađena
not-found-back = Natrag na projekte

### Charts

charts-period = Razdoblje
period-all = Sve
period-month = Mjesec
period-3months = 3 mj.
period-year = Godina
period-custom = Prilagođeno
charts-tab-categories = Kategorije
charts-tab-trends = Trendovi
charts-total-spent = Ukupno potrošeno
charts-avg-per-person = Prosj. po osobi
charts-expense-count =
    { $count ->
        [one] { $count } trošak
        [few] { $count } troška
       *[other] { $count } troškova
    }
charts-nothing-to-show = Nema što prikazati
charts-my-share-skipped =
    { $count ->
        [one] 1 projekt nije uračunat - nije odabran sudionik ili se njegovi podaci nisu učitali.
        [few] { $count } projekta nisu uračunata - nije odabran sudionik ili se njihovi podaci nisu učitali.
       *[other] { $count } projekata nije uračunato - nije odabran sudionik ili se njihovi podaci nisu učitali.
    }

### Categories

category-food = Hrana
category-transport = Prijevoz
category-accommodation = Smještaj
category-leisure = Slobodno vrijeme
category-shopping = Kupovina
category-services = Usluge
category-parties-gifts = Zabave i pokloni
category-other = Ostalo
categories-manage = Upravljaj kategorijama
categories-title = Kategorije
categories-yours = Tvoje kategorije
categories-builtin = Zadane
categories-add = Dodaj kategoriju
categories-in-parent = u kategoriji { $parent }
categories-renamed-from = preimenovana · izvorno { $name }
categories-hidden-hint = skrivena · njezini troškovi idu u kategoriju { $other }
categories-always-shown = uvijek prikazana
categories-hidden = Skrivena
categories-new = Nova kategorija
categories-edit = Uredi kategoriju
categories-parent = Računa se u kategoriju
categories-parent-hint = U statistici svih tvojih projekata { $name } se računa u kategoriju { $parent }.
categories-create = Stvori
categories-hide = Sakrij ovu kategoriju
categories-hide-hint = Njezini troškovi svim se članovima prikazuju u kategoriji { $other }.
categories-delete-title = Izbrisati „{ $name }”?
categories-delete-body = Obuhvaćeni troškovi ({ $count }) vraćaju se u kategoriju { $parent }. Nijedan trošak se ne briše.
categories-delete-body-unknown = Njezini troškovi vraćaju se u kategoriju { $parent }. Nijedan trošak se ne briše.
categories-delete-warning = Kategorija nestaje za sve članove projekta.
categories-summary-created = Stvorene: { $count }
categories-summary-renamed = Preimenovane: { $count }
categories-summary-hidden = Skrivene: { $count }
categories-summary-default = Nema vlastitih kategorija
categories-offline = Kategorijama se može upravljati samo uz vezu. Ponovno se poveži i pokušaj opet.
categories-error-too-many = Projekt ima najviše 20 vlastitih kategorija.
categories-error-full = Ovaj projekt je dosegao ograničenje kategorija.
categories-error-name = Daj kategoriji naziv.
categories-error-missing = Ova kategorija se u međuvremenu promijenila. Zatvori i pokušaj ponovno.
history-category-created = Kategorija stvorena: { $name }
history-category-edited = Kategorija uređena: { $name }
history-category-deleted = Kategorija izbrisana: { $name }
default-shares-title = Zadana podjela
default-shares-caption = Zadani udjeli pri dodavanju troška
default-shares-less = Jedan udio manje za { $name }
default-shares-more = Jedan udio više za { $name }
default-shares-count =
    { $count ->
        [one] { $count } udio
        [few] { $count } udjela
       *[other] { $count } udjela
    }
charts-project = Projekt
charts-all-projects = Svi projekti
charts-date-from = Od
charts-date-to = Do
charts-total = Ukupno
charts-tab-people = Osobe
charts-tab-projects = Projekti
charts-scope = Čiji troškovi
charts-scope-group = Grupa
charts-scope-me = Ja
charts-currency = Valuta
charts-my-share = Moj udio
charts-share-of-total = { $pct } % od { $total }
charts-i-paid = Platio sam
charts-paid-more = { $amount } više od mog udjela
charts-paid-less = { $amount } manje od mog udjela
charts-paid-even = Točno moj udio
charts-part-title = Tvoj dio svake kategorije
charts-part-desc = Sivo je što je grupa potrošila, boja je što si ti potrošio.
charts-breakdown-title = Raspodjela po kategorijama
charts-breakdown-desc = Dodirni isječak ili redak za popis troškova.
charts-of-total = { $amount } od { $total }
charts-show-all = Prikaži sve ({ $count })
charts-show-less = Prikaži manje
charts-spend-title = Troškovi kroz vrijeme
charts-group-by = Grupiraj po
bucket-day = Dan
bucket-week = Tjedan
bucket-month = Mjesec
charts-avg = prosj.
charts-cat-title-day = { $category }, dan po dan
charts-cat-title-week = { $category }, tjedan po tjedan
charts-cat-title-month = { $category }, mjesec po mjesec
charts-cat-desc = Odaberi kategoriju i prati je kroz vrijeme.
charts-running-title = Ukupno do sada
charts-running-desc = Od { $date }.
charts-avg-per-day = { $amount } / dan u prosjeku
charts-avg-per-week = { $amount } / tjedan u prosjeku
charts-avg-per-month = { $amount } / mjesec u prosjeku
charts-people-title = Tko je nosio grupu
charts-people-desc = Što je tko platio, uz ono što je potrošio.
charts-paid = Plaćeno
charts-fair-share = Pošten udio
charts-you = (ti)
charts-net-more = platio više
charts-net-less = platio manje
charts-balance-title = Tvoje stanje kroz vrijeme
charts-balance-desc = Iznad crte grupa duguje tebi. Ispod nje ti duguješ grupi.
charts-owed = Duguju ti
charts-owe = Duguješ
charts-projects-title = Tvoj udio po projektu
charts-projects-desc = Zbrojevi se vode po valuti.
history-empty = Nema događaja
history-by = { $name }
not-found-hint = Ova stranica ne postoji ili je premještena.
payers-title-paid-by = Platio/la
payers-title-sender = Pošiljatelj
payers-title-received-by = Primio/la
gain-rule-notice = Od sada onaj tko primi primitak duguje ostalima njihov dio. Stanja u ovoj grupi su se promijenila, a podmirena grupa može ponovno prikazivati dugove: podmiri ih prijenosom.
gain-rule-notice-dismiss = Razumijem
debtors-title-debtors = Duguje
debtors-title-recipients = Primatelji
debtors-title-beneficiaries = Korisnici
debtors-title-for = Za
debtors-title-recipient = Primatelj
expense-split-between = podijeljeno na { $count }
expense-people =
    { $count ->
        [one] { $count } osoba
        [few] { $count } osobe
       *[other] { $count } osoba
    }

### Welcome

welcome-title = Tvoji računi nisu ničija briga.
welcome-subtitle = Dijeli troškove s prijateljima.
welcome-note = Besplatno. Bez računa. Bez oglasa.
welcome-link-title = Jedna poveznica i svi sudjeluju.
welcome-link-body = Nitko ne mora stvarati račun.
welcome-link-account = Račun? Nikad obavezan. Služi da pronađeš svoje projekte na drugom uređaju, pozoveš prijatelje iz aplikacije i podijeliš svoje podatke za plaćanje.
welcome-demo-project = Vikend u Lyonu
welcome-private-title = Nitko ne može čitati tvoje račune. Čak ni mi.
welcome-private-body = Imena, iznosi, projekti: sve se šifrira na tvom uređaju. Samo ti imaš ključ.
welcome-private-names = Imena
welcome-private-amounts = Iznosi
welcome-private-projects = Projekti
welcome-scan-title = Fotografiraj račun.
welcome-scan-body = Iznos, datum i kategorija ispune se sami. Sve se odvija na tvom telefonu. Fotografija se ne čuva.
welcome-eu-title = 100 % europski
welcome-no-ads = Bez oglasa
welcome-no-trackers = Bez praćenja
welcome-step = Korak { $current } od { $total }
welcome-next = Dalje
welcome-skip = Preskoči
welcome-start = Započni
welcome-how-it-works = Kako to točno radi?

### Help

help-intro = Često pitanje? Dodirni za prikaz odgovora.
help-create-project-q = Kako stvoriti projekt?
help-create-project-a = Na početnom zaslonu dodirni gumb + pri dnu. Daj projektu naziv, odaberi valutu i gotovo.
help-add-participants-q = Kako dodati sudionike?
help-add-participants-a = Otvori projekt i dodaj sudionike s popisa članova. Svaki sudionik može platiti ili dugovati za trošak.
help-share-project-q = Kako podijeliti projekt?
help-share-project-a = Podijeli URL projekta (onaj u adresnoj traci). Svatko s poveznicom može pregledavati i uređivati projekt.
help-add-expense-q = Kako dodati trošak?
help-add-expense-a = U projektu dodirni +, unesi iznos, navedi tko je platio i među kime podijeliti. Možeš odabrati i datum različit od današnjeg.
help-types-q = Koja je razlika između troška, prijenosa i primitka?
help-types-expense = - kupnja koju je obavila jedna osoba i podijelila među više njih.
help-types-transfer = - povrat od jedne osobe drugoj, bez podjele.
help-types-gain = - primljeni novac (povrat, poklon) koji pripada više osoba: tko ga je primio, duguje ostalima njihov dio.
help-gain-filter-q = Gdje pronaći primitak u filtrima?
help-gain-filter-a = Primitak koji si ti primio je pod „Što dugujem”: duguješ ostalima njihov dio. Primitak u kojem imaš svoj dio je pod „Moja plaćanja”.
help-past-date-q = Mogu li datirati trošak u prošlost?
help-past-date-a = Da, polje datuma je slobodno. Vrijeme stvaranja zapisa čuva se zasebno.
help-who-owes-q = Kako Counted izračunava tko što duguje?
help-who-owes-a = Counted računa neto stanje svakog sudionika (što je platio unaprijed minus što duguje), a zatim predlaže najkraći niz prijenosa koji sve podmiruje.
help-minimal-transfers-q = Zašto je broj predloženih prijenosa minimalan?
help-minimal-transfers-a = Algoritam prvo uparuje stanja koja se točno poništavaju, a zatim prolazi kroz ostatak od najvećeg vjerovnika do najvećeg dužnika. Rezultat: manje prijenosa za sve podmiriti.
help-import-tricount-q = Kako uvesti projekt iz Tricounta?
help-import-tricount-a = Na početnom zaslonu dodirni gumb „+” pri dnu, a zatim
help-import-tricount-b = Zalijepi poveznicu za dijeljenje Tricounta koji želiš uvesti.
help-import-json-q = Kako uvesti troškove iz druge aplikacije ili proračunske tablice?
help-import-json-a = Counted čita JSON datoteku u svom formatu za uvoz, a AI asistent može je napisati iz gotovo bilo čega. Dodirni „+”, zatim „Uvezi projekt” i „Kopiraj upit za AI asistenta” ili odaberi datoteku koju već imaš.
help-encryption-q = Jesu li moji podaci šifrirani?
help-encryption-a = Da. Counted kombinira dva jamstva:
help-encryption-e2ee-term = Šifriranje s kraja na kraj
help-encryption-e2ee-def = - sve između tebe i poslužitelja putuje šifrirano.
help-encryption-zero-term = Nulti pristup
help-encryption-zero-def = - podatke šifriraš prije slanja, a poslužitelj pohranjuje samo šifrirani tekst. Nemamo ga kako pročitati.
help-encryption-see = Za detalje pogledaj
help-forgot-password-q = Što ako zaboravim lozinku?
help-forgot-password-warning = Nitko je ne može vratiti umjesto tebe.
help-forgot-password-a = Tvoja lozinka štiti tvoje ključeve za šifriranje i nikad nam se ne šalje: nitko - ni mi - ne može dešifrirati tvoje projekte umjesto tebe. Čuvaj je na sigurnom, idealno u upravitelju lozinki.
help-forgot-password-recovery = Ključem za oporavak iz Postavki biraš novu lozinku i vraćaš sve. Bez ključa za oporavak zaboravljena lozinka briše tvoje postavke, podatke za plaćanje i kodove prijatelja.
help-archive-delete-q = Kako arhivirati ili izbrisati projekt?
help-archive-delete-a = Na zaslonu projekta otvori izbornik i odaberi
help-archive-delete-b = da ga sakriješ, a zadržiš. Projekt se trajno briše kad ga napusti posljednji član.
help-delete-account-q = Kako izbrisati račun?
help-delete-account-a = Otvori Postavke i upotrijebi „Izbriši moj račun”. Trenutno je i ne može se poništiti.
help-contact = Još pitanja? Piši nam na

# Receipt scanning (mobile only)
expense-scan = Skeniraj račun
scan-in-progress = Čitanje računa…
scan-error-capture = Fotografija nije uspjela. Pokušaj ponovno ili unesi trošak ručno.
scan-error-unreadable = Ništa čitljivo na tom računu. Unesi trošak ručno.
scan-check-amount = Provjeri ukupan iznos - nije bio jasno otisnut.
scan-take-photo = Snimi fotografiju
scan-choose-photo = Odaberi fotografiju
expense-converted-from = Plaćeno { $amount } { $from } · 1 { $from } = { $rate } { $to }
project-currency = Valuta
project-currency-locked = Valuta se određuje pri stvaranju projekta.
currency-search = Pretraži valutu

update-required-title = Potrebno ažuriranje
update-required-body = Ova verzija Counteda prestara je za komunikaciju s poslužiteljem. Ažuriraj je da nastaviš koristiti aplikaciju.
update-required-button = Ažuriraj

notifications-label = Obavijesti
notifications-title = Obavijesti
notifications-empty = Ništa novo
notifications-reminder = Duguješ { $amount } u { $project }

friends-title = Prijatelji
friends-signedout-title = Pozovi prijatelje bez poveznice
friends-add-title = Dodaj prijatelja
friends-add-from-project = Dodaj kao prijatelja
friends-status-friend = Prijatelji
friends-status-sent = Poslano
friends-request-sent = Zahtjev poslan
friends-no-account-key = Prijavi se ponovno za upravljanje prijateljima na ovom uređaju.
friends-incoming-title = Zahtjevi
friends-accept = Prihvati
friends-decline = Odbij
friends-list-title = Moji prijatelji
friends-remove = Ukloni
friends-remove-confirm-title = Ukloni prijatelja
friends-remove-confirm-message = { $email } više neće biti među tvojim prijateljima, a ni ti među njegovima. Bilo tko od vas može kasnije poslati novi zahtjev.
friends-no-key = Još nije spremno
friends-key-mismatch = Poslužitelj je za tvoj račun poslao javni ključ koji se ne podudara s tvojim privatnim ključem. Tvoj sigurnosni kod je skriven, a pozivnice su isključene na ovom uređaju: netko možda dira poslužitelj.
keypair-mismatch = Ključevi koje je poslužitelj poslao za tvoj račun ne odgovaraju onima na ovom uređaju. Pozivnice i promjene ključa ovdje su isključene dok se ne poklope: netko možda manipulira poslužiteljem.
friends-outgoing-title = Poslano
friends-notify = Javi porukom
friends-notify-message = Prelazim na Counted za naše zajedničke troškove. Besplatna registracija na https://counted.fr s adresom { $email }: tamo čeka moj zahtjev za prijateljstvo.
friends-notify-copied = Poruka kopirana
friends-notify-copy-failed = Poruku nije moguće kopirati
guests-hint-later = Kasnije
invite-friends-title = Pozovi prijatelje
invite-friends-hint = Ključ projekta šifrira se za svakog prijatelja na ovom uređaju. Poslužitelj ga nikad ne vidi.
invite-friends-empty = Još nema prijatelja za pozvati.
invite-friends-button = Pozovi
invite-sent = { $count ->
    [one] Pozivnica poslana
    [few] Poslane { $count } pozivnice
   *[other] Poslano { $count } pozivnica
}
invitation-badge = Pozivnica
invitation-to = Pridruži se „{ $name }”
invitation-to-unnamed = Pridruži se projektu
invitation-unreadable = Ova pozivnica ne može se otvoriti na ovom uređaju
invitation-from = Od { $email }
invitation-accept = Pridruži se
invitation-decline = Odbij

# Participants in the create and edit modals, and the "who are you?" picker - see
# docs/plans/friends.md §11.
participants-you-badge = Ti
participants-others = Ostali sudionici
participants-removed = Uklonjeni
participant-restore = Vrati
participants-duplicate = „{ $name }” je već na popisu.
participants-input-label = Dodaj prijatelja ili upiši ime
participants-input-placeholder = Prijatelj ili bilo koje ime
participants-suggest-friend = Prijatelj · pridružuje se kao „{ $name }”, dobiva pozivnicu
participants-suggest-not-ready = Prijatelj · još nije spreman
participants-suggest-guest = Dodaj „{ $text }”
participants-suggest-guest-sub = Gost
participants-friends = Tvoji prijatelji
participants-all-friends = Svi prijatelji
participants-invite-badge = Pozovi
participants-guest-badge = Gost
participants-rename = Preimenuj: { $name }
participants-remove = Ukloni: { $name }
participants-rename-label = Novo ime
participants-rename-save = Spremi ime
participants-rename-hint = Ime koje svi vide u ovom projektu. Pozivnica i dalje ide na { $email }.
participants-invited-badge = Pozvan
participants-invited-sub = { $email } · još nije prihvaćeno
participants-invited-pending = Pozivnica još nije prihvaćena
participants-unlinked = Nije povezano s računom
add-project-create-invite = Stvori i pozovi: { $count }
edit-project-save-invite = Spremi i pozovi: { $count }
edit-project-you-are = U ovom projektu ti si { $name }
edit-project-no-identity = Još nisi odabrao/la tko si
edit-project-switch = Promijeni
edit-project-choose = Odaberi
invite-failed = Ove pozivnice nije bilo moguće poslati: { $emails }
invite-waiting = Ovi prijatelji moraju jednom otvoriti Counted prije nego što ih se može pozvati: { $emails }
key-offer-title = Otvoriti { $name }?
key-offer-body = Stigao ti je novi pristup ovom projektu. Prihvati ga ako dolazi od osobe koju poznaješ.
key-offer-use = Otvori
invite-again = Pozovi ponovno
friend-picker-title = Dodaj prijatelje
user-selection-invited-hint = { $email } te pozvao/la u „{ $project }”.
user-selection-suggested = Predloženo
user-selection-suggested-sub = { $email } te dodao/la pod ovim imenom
user-selection-confirm-as = Ja sam { $name }
user-selection-missing = Tvog imena nema? Zamoli sudionika da te doda u postavkama projekta.

## Ponavljajući troškovi

repeat-label = Ponavljaj
repeat-none = Ne ponavlja se
repeat-weekly = Svaki tjedan
repeat-biweekly = Svaka 2 tjedna
repeat-monthly = Svaki mjesec
repeat-quarterly = Svaka 3 mjeseca
repeat-yearly = Svake godine
repeat-every-weeks = Svakih { $count } tj.
repeat-every-months = Svakih { $count } mj.
repeat-every-years = Svakih { $count } god.
repeat-custom = Prilagođeno…
repeat-every = Svakih
repeat-unit-weeks = tj.
repeat-unit-months = mj.
repeat-unit-years = god.
repeat-on-weekday = dan: { $weekday }
repeat-on-day = { $day }. u mjesecu
repeat-on-day-month = { $day }. { $month }
repeat-month-end = U kraćim mjesecima pada na zadnji dan.
repeat-ends = Završava
repeat-ends-never = Nikad
repeat-ends-on = Na datum
repeat-ends-after = Nakon
repeat-fewer = Manje
repeat-more = Više
repeat-last-on = zadnji { $date }
repeat-variable = Iznos se svaki put mijenja
repeat-variable-hint = Svaki se dodaje s posljednjim iznosom i označava „za potvrdu”.
repeat-done = Gotovo
repeat-no-end = Bez kraja
repeat-until = Do { $date }
repeat-occurrences = Broj ponavljanja: { $count }
repeat-offline = Potrebna je veza. Sam trošak se ipak može dodati.
repeat-foreign = Ponavlja se kao { $amount } { $currency }, jednom preračunato po današnjem tečaju. Dobit ćeš upozorenje ako se tečaj promijeni za više od 5 %.
repeat-backfill = Počinje u prošlosti. Troškovi dodani sada: { $count }.
add-and-repeat = Dodaj i ponavljaj
weekday-1 = ponedjeljak
weekday-2 = utorak
weekday-3 = srijeda
weekday-4 = četvrtak
weekday-5 = petak
weekday-6 = subota
weekday-7 = nedjelja
recurring-title = Ponavljajući troškovi
recurring-strip = Ponavljajući troškovi: { $count }
recurring-next = Sljedeći: { $name }, { $date }
recurring-to-confirm = Za potvrdu: { $count }
recurring-per-month = Mjesečno, otprilike
recurring-your-share = Tvoj udio
recurring-active = Aktivni
recurring-paused = Pauzirani
recurring-finished = Završeni
recurring-paid-by = plaća { $name }
recurring-next-on = Sljedeći { $date }
recurring-progress = { $done } od { $total }
recurring-rate-badge = Tečaj promijenjen za { $percent } %
recurring-empty = Još se ništa ne ponavlja. Odaberi „Ponavljaj” kad dodaješ trošak: najam, pretplate, računi.
recurring-next-ones = Sljedeći
recurring-added-so-far = Dosad dodano
recurring-set-up-by = Postavio/la
recurring-pause = Pauziraj
recurring-resume = Nastavi
recurring-stop = Prekini ponavljanje
recurring-stop-title = Prekinuti „{ $name }”?
recurring-stop-message = Više se neće ponavljati. Već dodani troškovi ostaju.
recurring-resume-title = Nastaviti „{ $name }”?
recurring-resume-message = Sljedeći { $date }. Datumi propušteni tijekom pauze neće se dodati.
recurring-edit-title = Uredi ponavljajući trošak
recurring-edit-banner = Promjene vrijede od { $date }. Već dodani troškovi ostaju kakvi jesu.
recurring-next-on-label = Sljedeći
recurring-next-too-early = Sljedeći datum mora biti nakon zadnjeg već dodanog troška.
recurring-use-stop = Za završetak upotrijebi „Prekini ponavljanje” na ponavljajućem trošku.
recurring-drift = Tečaj { $currency } promijenio se za { $percent } % od postavljanja. Svaki se i dalje dodaje kao { $amount } { $project_currency } (1 { $currency } = { $rate }). Po današnjem tečaju bilo bi { $today_amount } { $project_currency }.
recurring-use-rate = Koristi današnji tečaj
recurring-keep = Zadrži { $amount } { $currency }
recurring-added = Dodani ponavljajući troškovi: { $count }
recurring-blocks-removal = { $name } se još ne može ukloniti: dio je { $rules }. Makni { $name } iz njih ili ih prekini pa ponovno spremi.
history-recurring-added = Automatski dodano: { $name } ({ $date })
history-recurring-created = Ponavljajući trošak postavljen: { $name }
history-recurring-edited = Ponavljajući trošak uređen: { $name }
history-recurring-paused = Ponavljajući trošak pauziran: { $name }
history-recurring-resumed = Ponavljajući trošak nastavljen: { $name }
history-recurring-stopped = Ponavljajući trošak zaustavljen: { $name }
occurrence-recurring = Ponavljajući trošak
occurrence-auto = Automatski dodano iz ponavljajućeg troška.
occurrence-auto-next = Automatski dodano iz ponavljajućeg troška. Sljedeći { $date }.
occurrence-auto-stopped = Automatski dodano iz ponavljajućeg troška koji je u međuvremenu prekinut.
occurrence-manage = Upravljaj
estimate-badge = Za potvrdu
planned-badge = Planirano
catch-up-add = Dodaj: { $day }
evening-reminder-offer = Podsjetnik u { $time }?
evening-reminder-no = Ne, hvala
evening-reminder-yes = Da
evening-reminder-title = Večernji podsjetnik
evening-reminder-time = Vrijeme podsjetnika
evening-reminder-text = Neki trošak danas?
category-parts-title = Više kategorija
category-parts-single = Samo jedna
category-parts-add = Kategorija
category-parts-too-much = Kategorije zajedno dosežu ili premašuju cijeli iznos.
category-parts-row =
    { $category } · { $count } { $count ->
        [few] kategorije
       *[other] kategorija
    }
wallets-title = Kartice i računi
wallets-unspecified = Nije navedeno
wallets-groups = Grupe
wallets-error-too-many = Najviše osam: prvo nešto arhiviraj.
wallet-sheet-title = Kartica ili račun
wallet-deferred = Odgođeno terećenje
wallet-debit-day = Terećenje dana
wallet-debit-on = Terećenje { $day }. { $month }
wallet-paid-with = Plaćeno s
wallet-archive = Arhiviraj
wallets-offline = Za upravljanje karticama i računima potrebna je veza. Ponovno se poveži i pokušaj opet.
wallets-error-name = Daj naziv.
wallets-error-missing = Ovo se u međuvremenu promijenilo. Zatvori i pokušaj ponovno.
history-wallet-added = Dodana kartica ili račun: { $name }
history-wallet-edited = Izmijenjena kartica ili račun: { $name }
history-wallet-archived = Arhivirana kartica ili račun: { $name }
expense-pending = Na čekanju
estimate-title = Iznos za potvrdu.
estimate-body = Dodano s prethodnim iznosom. Unesi pravi kad ga saznaš.
estimate-confirm = Potvrdi iznos
apply-to = Primijeni na
apply-this-only = Samo ovaj trošak
apply-and-next = Ovaj i sljedeće
apply-and-next-hint = Ponavljajući trošak mijenja se od { $date }
apply-rule-failed = Trošak je spremljen, ali ponavljajući trošak nije promijenjen.
occurrence-delete-message = „{ $name }” od { $date } bit će trajno izbrisan. Ponavljanje se nastavlja i ovaj se datum neće vratiti.
occurrence-delete-one = Izbriši samo ovaj
occurrence-delete-stop = Izbriši i prekini ponavljanje
error-recurring-clock = Sat ovog uređaja žuri. Provjeri datum i vrijeme.
error-recurring-not-found = Ovaj ponavljajući trošak više ne postoji.
error-recurring-stale = Netko je u međuvremenu promijenio ovaj ponavljajući trošak. Ponovno je učitan: provjeri ga i spremi ponovno.
error-too-many-recurring = Ovaj projekt već ima 50 ponavljajućih troškova. Prekini jedan koji ti više ne treba da bi dodao novi.
error-user-in-recurring = Ovaj sudionik dio je ponavljajućeg troška. Prvo ga makni iz njega ili prekini trošak.

home-owed-to-you = Duguju ti
home-you-owe = Duguješ
home-details-show = Prikaži pojedinosti
home-details-hide = Sakrij pojedinosti
home-all-settled = Sve je podmireno
home-pay = Plati
home-remind = Podsjeti
home-remind-message = Mali podsjetnik: u { $project } još ima nepodmirenih povrata.
home-remind-sent = Podsjetnik poslan
home-row-owed = duguju ti
home-row-owe = duguješ
home-row-settled = Podmireno
home-row-quits = Kod tebe podmireno
home-row-pending =
    { $count ->
        [one] { $count } uplata na čekanju
        [few] { $count } uplate na čekanju
       *[other] { $count } uplata na čekanju
    }
home-totals-partial = Bez projekata bez tečaja
error-account-key-changed = Ključ tvog računa promijenjen je na drugom uređaju. Ponovno se prijavi za nastavak.
settings-security = Sigurnost
settings-change-password-hint = Tvoji projekti i podaci ostaju kakvi jesu. Tvoji ostali uređaji bit će odjavljeni.
change-password-title = Promijeni svoju lozinku
change-password-current = Trenutna lozinka
change-password-new = Nova lozinka
change-password-confirm = Potvrdi novu lozinku
change-password-mismatch = Dvije nove lozinke se ne podudaraju.
change-password-submit = Promijeni lozinku
change-password-submitting = Mijenjam…
change-password-done = Lozinka promijenjena. Tvoji ostali uređaji su odjavljeni.
error-rotation-incomplete = Tvoj račun se u međuvremenu promijenio. Pokušaj ponovno.
error-key-lifecycle-unavailable = Još nije dostupno: najprije svi trebaju najnoviju verziju aplikacije.
compromised-title = Promijeni lozinku i ključeve
compromised-body = Tvoja lozinka i ključevi računa bit će zamijenjeni, a svi ostali uređaji odjavljeni. Tvoji prijatelji vidjet će da se tvoj sigurnosni kôd promijenio: ponovno ga usporedite.
compromised-switch = Moja lozinka je možda otkrivena
compromised-switch-hint = Zamjenjuje i ključeve tvog računa.
compromised-recovery-note = Dobit ćeš novi ključ za oporavak.
compromised-submit = Zamijeni lozinku i ključeve
compromised-done = Lozinka i ključevi računa su zamijenjeni. Zamoli prijatelje da usporede tvoj novi sigurnosni kôd.
friends-code-matches = Kôd se podudara
friends-code-trusted = Kôd potvrđen.
settings-recovery-key = Ključ za oporavak
settings-recovery-key-pending = Novi ključ zamjenjuje ga { $when }. Nisi bio ti? Otkaži trenutnim ključem.
settings-recovery-key-pending-new = Tvoj novi ključ vrijedi od { $when }.
recovery-key-cancel-replacement = Otkaži novi ključ
recovery-key-title = Tvoj ključ za oporavak
recovery-key-body = Zapiši ga ili ga spremi gdje samo ti možeš doći. Counted ga ne može ponovno prikazati ni vratiti umjesto tebe.
recovery-key-copy = Kopiraj
recovery-key-copied = Kopirano
recovery-key-save = Spremi kao datoteku
recovery-key-print = Ispiši
recovery-key-next = Nastavi
recovery-key-confirm-last = Da provjeriš je li ključ ispravno kopiran, upiši njegova zadnja 4 znaka.
recovery-key-confirm-mismatch = Znakovi se ne podudaraju. Provjeri ih i pokušaj ponovno.
recovery-key-password-body = Upiši lozinku da spremiš ključ na račun.
recovery-key-submit = Spremi ključ
recovery-key-done = Ključ za oporavak spremljen.
recovery-key-replacement-done = Novi ključ spremljen. Zamjenjuje trenutni za 72 sata; do tada trenutni još radi.
recovery-key-field = Ključ za oporavak
recovery-key-file-intro = Ključ za oporavak za Counted
recovery-key-cancel-done = Novi ključ je otkazan.
recovery-check-body = Upiši ili zalijepi svoj ključ za oporavak jednom.
recovery-check-open-file = Otvori datoteku
recovery-check-done = Gotovo
compromised-new-key = Spremi novi ključ za oporavak sada: zamjenjuje stari.
pending-reset-title = Zatraženo ponovno postavljanje
pending-reset-body = Stupa na snagu { $when }. Nisi bio ti? Otkaži svojom lozinkom.
pending-reset-cancel = Otkaži ponovno postavljanje
pending-reset-cancelled = Ponovno postavljanje je otkazano.
undelivered-notice-title = Sigurnosni e-mail nije poslan
undelivered-password-changed = Tvoja lozinka je promijenjena
undelivered-recovery-key-set = Ključ za oporavak izrađen
undelivered-recovery-key-replacement = Zatražen novi ključ za oporavak
undelivered-reset-requested = Zatraženo ponovno postavljanje računa
undelivered-reset-cancelled = Ponovno postavljanje otkazano
undelivered-account-recovered = Račun vraćen
undelivered-reset-undone = Račun vraćen u prijašnje stanje
undelivered-account-disabled = Račun deaktiviran
login-forgot = Zaboravljena lozinka?
forgot-title = Zaboravljena lozinka
forgot-body = Upiši svoju e-poštu. Ako ima račun, šaljemo poveznicu za odabir nove lozinke.
forgot-submit = Pošalji poveznicu
forgot-sent = Ako ova adresa ima račun, poveznica je na putu. Istječe za 24 sata.
reset-title = Vrati svoj račun
reset-with-key-body = Upiši ključ za oporavak i novu lozinku: sve se vraća kako je bilo.
reset-submit-key = Vrati moj račun
reset-no-key = Nemam ključ za oporavak
reset-without-key-title = Ponovno postavi bez ključa za oporavak
reset-without-key-body = Tvoj račun počinje ispočetka s novom lozinkom za 72 sata. Projekti se vraćaju s tvojih uređaja i poveznica za dijeljenje; postavke, podaci za plaćanje i kodovi prijatelja ne. Do tada trenutna lozinka radi i može otkazati ponovno postavljanje.
reset-name = Tvoje ime
reset-submit-request = Ponovno postavi moj račun
reset-requested = Gotovo. Nova lozinka radi od { $when }. Do tada trenutna lozinka radi i može to otkazati.
reset-pending-already = Ponovno postavljanje već čeka do { $when }. Novi zahtjev pokreće 72 sata ispočetka.
recovered-done = Račun je vraćen. Ostali uređaji su odjavljeni.
session-ended = Odjavljen si. Prijavi se ponovno: tvoji su projekti i dalje ovdje.
login-reset-undoable = Ovu je lozinku u posljednjih 30 dana zamijenilo ponovno postavljanje. Ako ga nisi tražio, poništi ga: račun se vraća kakav je bio.
login-undo-reset = Poništi ponovno postavljanje
reset-undone = Ponovno postavljanje je poništeno. Račun je kao prije.
error-reset-pending = Nova lozinka radi kad ponovno postavljanje stupi na snagu, 72 sata nakon zahtjeva.
error-reset-blocks-key-change = Ponovno postavljanje ovog računa je na čekanju. Ova promjena opet radi kada ono stupi na snagu ili bude otkazano.
error-account-disabled = Ovaj je račun izbrisan ubrzo nakon ponovnog postavljanja i čeka brisanje. Prethodna lozinka još može poništiti ponovno postavljanje.
error-deletion-held = Reset ili promjena ključa je na čekanju. Za brisanje sada unesi ključ za oporavak koji si imao prije.
error-recovery-key-invalid = Ovaj ključ za oporavak ne otvara ovaj račun.
error-recovery-key-held = Ovaj novi ključ još nije aktivan.
error-project-key-required = Ovaj projekt treba svoj ključ. Ponovno ga otvori putem poveznice za dijeljenje.
names-or = { $first } ili { $last }
participants-admin-badge = Admin
edit-project-succession = Ako u projektu ne ostane nijedan admin, ulogu preuzima osoba s računom koja je najduže u projektu.
member-sheet-account = Član s računom
member-actions = Radnje: { $name }
member-make-admin = Dodijeli ulogu admina
member-make-admin-hint = Dobiva mogućnost promjene ključa projekta i uklanjanja članova.
member-made-admin = { $name } sada ima ulogu admina.
group-security = Sigurnost projekta
group-security-admin = Sigurnost projekta · imaš ulogu admina
group-rotate = Promijeni ključ projekta
group-rotate-hint = Ako je poveznica projekta procurila: oni koji imaju staru poveznicu gube pristup projektu.
group-remove = Ukloni nekoga iz projekta
group-remove-hint = Oduzima pristup i istodobno mijenja ključ.
group-admins-only = Samo za admine.
group-admins-only-account = Samo za admine, koji imaju račun.
group-ask-admin = Pitaj admina projekta: { $names }.
group-ask-admins = Pitaj admine projekta: { $names }.
group-ask-an-admin = Pitaj nekog od admina projekta.
group-with-account = S računom
group-free = Besplatno
group-sign-in-hint = Admin projekta ({ $names }) ti zatim može dodijeliti ulogu.
group-sign-in-hint-any = Admin projekta ti zatim može dodijeliti ulogu.
group-no-admin = Ovaj projekt nema admina, pa se njegov ključ ne može promijeniti.
group-hide = Sakrij nekoga
group-hide-hint = Skriva osobu s popisa bez oduzimanja pristupa: poveznica i ključ i dalje rade.
group-recreate-hint = Ovaj projekt nema admina. Da nekoga ukloniš, stvori novi projekt.
group-recreate = Stvori novi projekt
group-no-admin-yet = Ovaj projekt još nema admina.
group-creator-hint = Samo ti možeš postati admin ovog projekta, ako stvoriš račun.
group-creator-elsewhere-hint = Samo osoba koja je stvorila projekt može postati njegov admin, ako stvori račun. Inače stvori novi projekt da nekoga ukloniš.
member-revoke-admin = Oduzmi ulogu admina
member-revoke-admin-hint = Više neće moći mijenjati ključ projekta ni uklanjati članove.
member-revoked-admin = { $name } više nema ulogu admina.
member-step-down = Prestani biti admin
member-step-down-hint = Više nećeš moći mijenjati ključ projekta ni uklanjati članove.
member-stepped-down = Više nemaš ulogu admina.
member-remove = Ukloni iz projekta
member-remove-hint = Mijenja ključ projekta: { $name } više neće moći čitati ništa novo.
member-hide = Sakrij s popisa
error-user-not-admin = Ovaj član nije admin.
error-creator-proof-invalid = Ovaj uređaj nije stvorio ovaj projekt.
error-project-has-admin = Ovaj projekt već ima admina.
error-stale-rev = Ovo je u međuvremenu promijenjeno na drugom uređaju. Pokušaj ponovno.
error-rev-required = Za spremanje ove promjene potrebna je novija verzija aplikacije. Ažuriraj aplikaciju.
participants-reloaded = Netko je u međuvremenu promijenio sudionike. Ponovno su učitani: provjeri ih i spremi ponovno.
participants-reload-unreadable = Neke sudionike nije moguće pročitati na ovom uređaju, pa promjene sudionika nisu spremljene. Ponovno otvori projekt.
error-not-project-admin = To mogu napraviti samo admini projekta.
error-user-not-claimed = Ova osoba nema račun, pa ne može biti admin.
error-project-key-rotated = Ključ projekta je promijenjen. Zatraži novu poveznicu od člana.
error-project-rotating = Ključ projekta se upravo mijenja. Pokušaj ponovno za trenutak.
error-rotation-expired = Promjena ključa trajala je predugo i otkazana je. Počni ispočetka.
error-rotation-rows-changed = Projekt se promijenio tijekom promjene ključa. Počni ispočetka.
project-rotated-title = Više nemaš pristup ovom projektu
project-rotated-body = Ključ ovog projekta je promijenjen. Zatraži novu poveznicu od admina projekta.
store-locked-title = Tvoji spremljeni podaci su zaključani
store-locked-body = Counted nije mogao otvoriti podatke spremljene na ovom telefonu. Otključaj telefon pa pokušaj ponovno.
store-lost-title = Ovaj telefon izgubio je ključ svojih podataka
store-lost-body = Counted više ne može otvoriti podatke spremljene na ovom telefonu. Resetiraj ga da kreneš ispočetka: projekti spremljeni na tvom računu vraćaju se kad se prijaviš.
store-retry = Pokušaj ponovno
store-reset = Resetiraj ovaj telefon
store-reset-warning = Projekti koji nisu spremljeni na računu bit će zauvijek izgubljeni.
store-reset-confirm = Resetiraj i izgubi ih
store-memory-title = Ovaj telefon ne može zaštititi tvoje podatke
store-memory-body = Counted na njega ništa ne sprema. Prijavi se svaki put kad otvoriš aplikaciju i tvoji su projekti tu.
set-aside-title = Pronađeni projekti koji nedostaju: { $count }
set-aside-delete-title = Izbrisati ove projekte?
set-aside-delete-message = Ovaj će ih uređaj trajno izgubiti.
project-rotated-open-link = Otvori poveznicu
rotation-remove-title = Ukloniti { $name } iz projekta?
rotation-rotate-title = Promijeniti ključ projekta?
rotation-remove-body = Uklanjanje člana znači stvaranje novog ključa. Novu poveznicu trebat će podijeliti s osobama bez računa.
rotation-rotate-body = Tko ima staru poveznicu, gubi pristup projektu. Novu poveznicu trebat će podijeliti s osobama bez računa.
rotation-boxed =
    { $count ->
        [0] Nijedan drugi član neće automatski dobiti ključ
        [one] Ključ će automatski dobiti { $count } član
        [few] Ključ će automatski dobiti { $count } člana
       *[other] Ključ će automatski dobiti { $count } članova
    }
rotation-by-link-title = Osobe kojima ćeš morati poslati novu poveznicu
rotation-by-link-hint = Te osobe nemaju račun. Poslat ćeš im poveznicu odmah nakon toga.
rotation-names-and = { $first } i { $last }
rotation-names-and-others = { $names } i još { $count }
rotation-confirm-remove = Ukloni i promijeni ključ
rotation-confirm-rotate = Promijeni ključ
claims-reset = Poništi tko je tko
claims-reset-title = Poništiti tko je tko?
claims-reset-body = Svaki član ponovno potvrđuje svog sudionika.
claims-reset-first = Prvo poništi tko je tko
claims-unsynced = Čeka se sinkronizacija
claims-readable = Tko je tko opet je čitljivo
rotation-sealed =
    { $count ->
        [one] { $shown } stavka ponovno šifrirana
        [few] { $shown } stavke ponovno šifrirane
       *[other] { $shown } stavki ponovno šifrirano
    }
rotation-done-title = Novi ključ vrijedi
rotation-done-removed = { $name } više nije dio projekta.
rotation-done-rotated = Ključ projekta je promijenjen.
rotation-done-boxed =
    { $count ->
        [0] Ključ nije automatski poslan nijednom drugom članu.
        [one] Ključ je automatski poslan { $count } članu.
        [few] Ključ je automatski poslan { $count } članovima.
       *[other] Ključ je automatski poslan { $count } članovima.
    }
rotation-new-link =
    { $count ->
        [0] Nova poveznica na projekt
        [one] Nova poveznica za slanje · { $count } osoba bez računa
        [few] Nova poveznica za slanje · { $count } osobe bez računa
       *[other] Nova poveznica za slanje · { $count } osoba bez računa
    }
rotation-link-renewed = Poveznica je uspješno obnovljena.
security-securing = Osiguravanje…
login-securing-finish = Dovrši na korištenom uređaju.
login-securing-recovery = Koristi ključ za oporavak
login-securing-reset = Resetiraj lozinku
security-recovery-check = Za provjeru
fault-title = Problem s poslužiteljem
fault-waiting = Čekanje
fault-ask-link = Zatraži poveznicu
fault-replace-keys = Zamijeni ključeve
fault-ask-message = Možeš li mi ponovno poslati poveznicu za „{ $name }”?
fault-to-redo = Treba ponoviti
fault-redo-remove = Ukloni: { $name }
manifest-key-change = Ključ se mijenja
manifest-member-check = Čeka se član
history-key-changed = Ključ projekta promijenjen
history-member-removed = { $name } više nije dio projekta
history-claim-converted = Poveznica s računom ažurirana: { $name }
project-rotated-row-hint = Ključ je promijenjen. Zatraži novu poveznicu.

## Settings and Friends redesign (docs/plans/friends-settings-redesign.md)
settings-group-sharing = Dijeljenje
settings-group-help = Pomoć i informacije
settings-recovery-key-created = Izrađen
settings-recovery-key-missing = Treba izraditi
settings-recovery-key-replacing = Zamjena na čekanju
settings-password = Lozinka
settings-recovery-key-footnote = Bez ključa za oporavak zaboravljena lozinka briše tvoje postavke, podatke za plaćanje i kodove prijatelja.
erase-device-row = Izbriši ovaj uređaj
erase-device-row-hint = Odjavljuje te i briše podatke spremljene na ovom uređaju.
account-delete-hint = Odmah i trajno.
settings-open-source = Otvoreni kod, AGPL-3.0
settings-upsell-short = Bez računa tvoji projekti ostaju na ovom uređaju. S računom te prate svugdje, šifrirani.
settings-locked-group = S računom
settings-locked-payment-short = Vide ga oni koji ti duguju
payment-methods-title = Načini plaćanja
payment-methods-row-hint = Dijeljeno s prijateljima
payment-methods-intro = Dijeljeno s prijateljima. Šifrirano tvojim računom.
payment-methods-footnote = Način plaćanja dijeli se (najviše 20) s članovima tvojih projekata na kartici Podmirenje.
payment-method-shared-pill = Dijeljeno
payment-method-share-groups = Dijeli u svojim grupama
payment-method-label-optional = Naziv (neobavezno)
payment-method-delete-confirm-title = Izbrisati ovaj način plaćanja?
payment-method-delete-confirm-message = { $name } više se neće prikazivati u tvojim projektima.
payment-methods-empty-title = Nema načina plaćanja
payment-methods-empty-body = Dodaj svoj IBAN ili aplikaciju za plaćanje: vidjet će ga oni koji ti duguju.
payment-method-masked = { $kind } koji završava na { $last }
friends-to-check = Za provjeru
friends-code-changed-row = Njegov kod se promijenio
friends-own-code = Tvoj sigurnosni kod
friends-own-code-hint = Tvoji prijatelji vide ovaj kod kad otvore tvoju stranicu. Ako je isti i kod njih, stvarno pozivaju tebe.
friends-received = Primljeno
friends-received-on = Primljeno { $date }
friends-pending = Na čekanju
friends-from-project = Iz projekta
friends-accept-label = Prihvati zahtjev od { $email }
friends-decline-label = Odbij zahtjev od { $email }
friends-send = Pošalji
friends-sent-hint = Još nema račun? Javi joj: poruka je poziva da se registrira s ovom adresom.
friends-add-shares = Ova osoba vidjet će tvoje ime i adresu: { $name }, { $email }
friends-shared-projects = Zajednički projekti
friends-shared-count = { $count ->
    [one] { $count } zajednički projekt
    [few] { $count } zajednička projekta
   *[other] { $count } zajedničkih projekata
}
friends-shared-all = Prikaži sve
friends-name-pending = Još nema imena
settings-name-title = Tvoje ime
name-shared-hint = Tvoji prijatelji vide ovo ime
name-not-shown = Ovo se ime ne može prikazati. Promijeni ga.
friends-mail-checkbox = Pošalji i pozivnicu e-mailom
friends-mail-helper = E-pošta nije end-to-end šifrirana i obrađivat će je naš pružatelj usluge. Tvoja će se adresa pojaviti u poslanoj poruci.
friends-mail-learn-more = Saznaj više
friends-sent-mail-hint = Counted šalje e-mail na ovu adresu, osim ako je nedavno primila pozivnicu ili se odjavila.
friends-sent-private-hint = Ništa nije napustilo šifriranje.
friends-add-another = Dodaj još nekoga
unsubscribe-title = Pozivnice e-mailom
unsubscribe-body = Zaustaviti sve pozivnice e-mailom od Counted na ovu adresu? Prijatelji te i dalje mogu pozvati u aplikaciji.
unsubscribe-kept = Kako bi se taj izbor poštovao, Counted čuva otisak adrese, nikada samu adresu.
unsubscribe-confirm = Nikad mi ne šalji pozivnice e-mailom
unsubscribe-done = Gotovo. Counted više neće slati pozivnice e-mailom na ovu adresu.
friends-their-code = Njegov sigurnosni kod
friends-code-compare-hint = Pročitajte ga zajedno. Mora vidjeti isti kod na vrhu svoje stranice Prijatelji.
friends-no-key-hint = Još nije spremno: njegov ključ stvara se kad sljedeći put otvori Counted. Do tada ga ne možeš pozvati.
friends-remove-row = Ukloni iz mojih prijatelja
friends-new-code = Novi kod
friends-key-changed-hint-short = Provjerite ovaj kod zajedno, izvan ove aplikacije. Do tada su pozivnice s njim blokirane.
friends-kem-changed-title = Njegov ključ je zamijenjen
friends-kem-changed-body = Postkvantni dio njegova ključa promijenio se, ali njegov kod nije. Zaštita računa mijenja oboje, pa je netko možda podmetnuo ovaj ključ. Pozivnice s njim ostaju blokirane.
friends-kem-changed-hint = Možeš ga ukloniti, a zatim poslati novi zahtjev: njegov ključ bit će ponovno prikvačen.
friends-key-unsigned-body = Njegovi ključevi ne odgovaraju njegovu kodu. Pozivnice s njim ostaju blokirane.
friends-compare-again = Usporedi ponovno
friends-verified = Provjereno
friends-verified-hint = Svaka promjena ključa traži da ponovno usporediš.
friends-qr = QR kod
friends-qr-scan = Skeniraj njihov QR
friends-qr-match = Kodovi se podudaraju
friends-qr-mark = Označi provjerenim
friends-qr-mismatch = Kodovi se razlikuju
friends-qr-none = Kod nije pronađen
friends-pending-sheet = Zahtjev poslan, na čekanju.
friends-withdraw-row = Otkaži zahtjev
friends-empty-title = Još nema prijatelja
friends-empty-body = Dodaj nekoga e-mailom, a zatim ga pozovi u projekt bez dijeljenja poveznice.
friends-requests-empty-title = Nema zahtjeva
friends-requests-empty-body = Ovdje se prikazuju zahtjevi koje primaš i šalješ.
friends-code-hidden = Tvoj kod je skriven.
friends-code-hidden-body = Ključ poslan za tvoj račun ne odgovara ovom uređaju. Pozivnice su ovdje isključene.

### Link preview

share-preview-title = Naši troškovi na Countedu
share-preview-description = Otvori poveznicu da vidiš troškove i tko koliko duguje. Bez računa, šifrirano na tvom uređaju.

### Currency names

currency-EUR = Euro
currency-AED = UAE dirham
currency-AFN = Afganistanski afgani
currency-ALL = Albanski lek
currency-AMD = Armenski dram
currency-AOA = Angolska kvanza
currency-ARS = Argentinski pezo
currency-AUD = Australski dolar
currency-AWG = Arupski florin
currency-AZN = Azerbajdžanski manat
currency-BAM = Konvertibilna marka
currency-BBD = Barbadoski dolar
currency-BDT = Bangladeška taka
currency-BHD = Bahreinski dinar
currency-BIF = Burundski franak
currency-BMD = Bermudski dolar
currency-BND = Brunejski dolar
currency-BOB = Bolivijski bolivijano
currency-BRL = Brazilski real
currency-BSD = Bahamski dolar
currency-BTN = Butanski ngultrum
currency-BWP = Bocvanska pula
currency-BYN = Bjeloruski rubalj
currency-BZD = Belizeanski dolar
currency-CAD = Kanadski dolar
currency-CDF = Kongoanski franak
currency-CHF = Švicarski franak
currency-CLP = Čileanski pezo
currency-CNY = Kineski yuan
currency-COP = Kolumbijski pezo
currency-CRC = Kostarikanski kolon
currency-CUP = Kubanski pezo
currency-CVE = Zelenortski eskudo
currency-CZK = Češka kruna
currency-DJF = Džibutski franak
currency-DKK = Danska kruna
currency-DOP = Dominikanski pezo
currency-DZD = Alžirski dinar
currency-EGP = Egipatska funta
currency-ERN = Eritrejska nakfa
currency-ETB = Etiopski bir
currency-FJD = Fidžijski dolar
currency-FKP = Falklandska funta
currency-GBP = Britanska funta
currency-GEL = Gruzijski lari
currency-GHS = Ganski cedi
currency-GIP = Gibraltarska funta
currency-GMD = Gambijski dalas
currency-GNF = Gvinejski franak
currency-GTQ = Gvatemalski kvecal
currency-GYD = Gvajanski dolar
currency-HKD = Hongkonški dolar
currency-HNL = Honduraška lempira
currency-HTG = Haićanski gourd
currency-HUF = Mađarska forinta
currency-IDR = Indonezijska rupija
currency-ILS = Novi izraelski šekel
currency-INR = Indijska rupija
currency-IQD = Irački dinar
currency-IRR = Iranski rijal
currency-ISK = Islandska kruna
currency-JMD = Jamajčanski dolar
currency-JOD = Jordanski dinar
currency-JPY = Japanski jen
currency-KES = Kenijski šiling
currency-KGS = Kirgiski som
currency-KHR = Kambodžanski rijal
currency-KMF = Komorski franak
currency-KPW = Sjevernokorejski won
currency-KRW = Južnokorejski won
currency-KWD = Kuvajtski dinar
currency-KYD = Kajmanski dolar
currency-KZT = Kazahstanski tenge
currency-LAK = Laoski kip
currency-LBP = Libanonska funta
currency-LKR = Šrilankanska rupija
currency-LRD = Liberijski dolar
currency-LSL = Lesotski loti
currency-LYD = Libijski dinar
currency-MAD = Marokanski dirham
currency-MDL = Moldavski lej
currency-MGA = Malgaški arijari
currency-MKD = Makedonski denar
currency-MMK = Mjanmarski kjat
currency-MNT = Mongolski tugrik
currency-MOP = Makaoška pataka
currency-MRU = Mauretanska ouguja
currency-MUR = Mauricijska rupija
currency-MVR = Maldivijska rufija
currency-MWK = Malavijska kvača
currency-MXN = Meksički pezo
currency-MYR = Malezijski ringit
currency-MZN = Mozambički metikal
currency-NAD = Namibijski dolar
currency-NGN = Nigerijska naira
currency-NIO = Nikaragvanska zlatna kordoba
currency-NOK = Norveška kruna
currency-NPR = Nepalska rupija
currency-NZD = Novozelandski dolar
currency-OMR = Omanski rijal
currency-PAB = Panamska balboa
currency-PEN = Peruanski sol
currency-PGK = Kina Papue Nove Gvineje
currency-PHP = Filipinski pezo
currency-PKR = Pakistanska rupija
currency-PLN = Poljska zlota
currency-PYG = Paragvajski gvarani
currency-QAR = Katarski rial
currency-RON = Rumunjski lej
currency-RSD = Srpski dinar
currency-RUB = Ruski rubalj
currency-RWF = Ruandski franak
currency-SAR = Saudijski rijal
currency-SBD = Solmonskootočni dolar
currency-SCR = Sejšelska rupija
currency-SDG = Sudanska funta
currency-SEK = Švedska kruna
currency-SGD = Singapurski dolar
currency-SHP = Svetohelenska funta
currency-SLE = Sijeraleonski leone
currency-SOS = Somalijski šiling
currency-SRD = Surinamski dolar
currency-SSP = Južnosudanska funta
currency-STN = Dobra Svetog Tome i Principa
currency-SVC = Salvadorski kolon
currency-SYP = Sirijska funta
currency-SZL = Svazi lilangeni
currency-THB = Tajlandski baht
currency-TJS = Tadžikistanski somoni
currency-TMT = Turkmenistanski manat
currency-TND = Tuniski dinar
currency-TOP = Tongaška pa’anga
currency-TRY = Turska lira
currency-TTD = Trininadtobaški dolar
currency-TWD = Novotajvanski dolar
currency-TZS = Tanzanijski šiling
currency-UAH = Ukrajinska hrivnja
currency-UGX = Ugandski šiling
currency-USD = Američki dolar
currency-UYU = Urugvajski pezo
currency-UZS = Uzbekistanski som
currency-VES = Venezuelanski bolivar
currency-VND = Vijetnamski dong
currency-VUV = Vanuatski vatu
currency-WST = Samoanska tala
currency-XAF = CFA franak BEAC
currency-XCD = Istočnokaripski dolar
currency-XCG = Caribbean Guilder
currency-XOF = CFA franak BCEAO
currency-XPF = CFP franak
currency-YER = Jemenski rijal
currency-ZAR = Južnoafrički rand
currency-ZMW = Zambijska kvača
currency-ZWG = Zimbabwe Gold
badges-title = Moje značke
badges-row-count = { $earned } od { $total }
badges-collection = Moja zbirka
badges-family-discovery = Otkrivanje
badges-family-security = Sigurnost
badges-family-together = Zajedno
badges-family-personal = Moji troškovi
badges-show = Prikaži značke
badges-show-hint = Zbirka i poruke „Značka osvojena”
badges-private = Nitko drugi ne vidi ove značke. Izračunavaju se na tvom uređaju i ništa ne otključavaju.
badges-earned-toast = Značka osvojena: { $name }.
badges-earned-on = Osvojena { $date }
badges-locked = Još nije osvojena
badge-premier-ticket = Prvi račun
badge-premier-ticket-how = Skeniraj račun da ispuniš trošak.
badge-touriste = Putovanje
badge-touriste-how = Dodaj trošak u valuti različitoj od valute projekta, na primjer u Moji troškovi.
badge-recurrent = Ponavljanje
badge-recurrent-how = Izradi ponavljajući trošak.
badge-demenagement = Selidba
badge-demenagement-how = Uvezi projekt iz Tricounta.
badge-archiviste = Arhiva
badge-archiviste-how = Izvezi projekt kao CSV ili JSON.
badge-hors-ligne = Izvanmrežno
badge-hors-ligne-how = Promijeni projekt bez veze: promjena se šalje čim ponovno budeš na mreži.
badge-sur-mesure = Po mjeri
badge-sur-mesure-how = Izradi vlastitu kategoriju.
badge-cle-de-secours = Rezervni ključ
badge-cle-de-secours-how = Spremi ključ za oporavak: njime vraćaš svoje projekte ako zaboraviš lozinku.
badge-code-verifie = Kôd provjeren
badge-code-verifie-how = Potvrdi sigurnosni kôd prijatelja nakon promjene ključa.
badge-cle-changee = Ključ promijenjen
badge-cle-changee-how = Promijeni prvi ključ projekta.
badge-a-plusieurs = U društvu
badge-a-plusieurs-how = Netko se svojim računom pridruži jednom od tvojih projekata.
badge-premier-ami = Prvo prijateljstvo
badge-premier-ami-how = Dodaj nekoga za prijatelja.
badge-coordonnees-partagees = Podaci podijeljeni
badge-coordonnees-partagees-how = Podijeli način plaćanja s prijateljima.
badge-premier-budget = Prvi proračun
badge-premier-budget-how = Postavi proračun u Moji troškovi.
badge-budget-tenu = Proračun poštovan
badge-budget-tenu-how = Cijeli mjesec ostani ispod svih proračuna u Moji troškovi.
badges-shown = Prikazana značka
badges-shown-none = Nijedna
badges-shown-hint = Vidljiva ostalim članovima tvojih zajedničkih projekata. Zadano nijedna.
badge-premiere-heure = Od početka
badge-premiere-heure-how = Račun izrađen prije 1. siječnja 2027.
badge-anniversaire = Godišnjica
badge-anniversaire-how = Godine na Countedu: { $years }
badge-shown-note = Ne govori ništa o nečijoj pouzdanosti i ne daje nikakva prava u projektu.
members-title = Članovi
members-hint = Dodirni značku za pojedinosti.
members-add = Dodaj
members-share-link = Podijeli poveznicu
members-add-confirm = Dodaj { $count }
members-added = { $count ->
    [one] Član dodan
    [few] { $count } člana dodana
   *[other] { $count } članova dodano
}
members-add-friend = Prijatelj

# First project (docs/plans/onboarding-ux.md)
onboarding-question = Odakle početi?
onboarding-share = Podijeli s prijateljima
onboarding-track = Prati svoje troškove
personal-signedout-title = Tvoji troškovi, samo za tebe
personal-signedout-line = U besplatnom, šifriranom računu.
personal-signedout-login = Već imam račun
me-sign-in-title = Prijavi se ponovno
me-sign-in-line = Da otvoriš svoje troškove na ovom uređaju.
me-restart = Počni ispočetka
add-project-currency-fixed = Određuje se pri stvaranju.
add-project-next = Dalje
add-project-people-title = Sudionici
add-project-me-placeholder = Tvoje ime
participants-with = S
participants-guest-name = Ime
participants-from-friends = Iz mojih prijatelja
project-invite-title = Pozovi sudionike

santa-title-tag = Tajni Djed Božićnjak online besplatno, bez e-maila · Counted
santa-meta-description = Organiziraj Tajnog Djeda Božićnjaka za 2 minute: besplatno izvlačenje bez računa i e-maila, parovi koje treba izbjeći i poveznica za svakoga.
santa-h1 = Organiziraj Tajnog Djeda Božićnjaka
santa-subtitle = Besplatno izvlačenje imena, za 2 minute.
santa-chip-no-email = Bez e-maila
santa-chip-no-account = Bez računa
santa-chip-nothing-stored = Ništa se ne sprema
santa-app-link = Aplikacija
santa-step-event = 1 · Događaj
santa-step-people = 2 · Sudionici
santa-step-draw = 3 · Izvlačenje
santa-event-name = Naziv
santa-event-name-placeholder = Obiteljski Božić
santa-event-date = Datum
santa-event-budget = Budžet
santa-event-budget-placeholder = 30 €
santa-rules = Upute za sve
santa-optional = (neobavezno)
santa-rule-main = Ručno izrađeno
santa-rule-occasion = Može i rabljeno
santa-rule-devine = Pogađa se tko je što darovao
santa-rule-emballage = Višekratno pakiranje
santa-rule-mot = Uz malu poruku
santa-rule-other = Još nešto? (npr. tema: retro)
santa-next = Dalje
santa-back = Natrag
santa-local-note = Ništa ne napušta tvoj preglednik: izvlačenje se odvija na tvom uređaju.
santa-organiser-in = I ja sudjelujem
santa-organiser-name = Tvoje ime
santa-me = (ja)
santa-add-person = Dodaj ime
santa-add = Dodaj
santa-remove = Ukloni { $name }
santa-pairs = Parovi koje treba izbjeći
santa-pairs-hint = Ove dvije osobe neće izvući jedna drugu.
santa-pair = { $a } i { $b }
santa-pair-add = Dodaj
santa-pair-remove = Ukloni ovaj par
santa-min-people = Najmanje { $count } osobe.
santa-problem-event = Daj događaju naziv.
santa-problem-name = Nedostaje ime.
santa-problem-few = Potrebne su najmanje 4 osobe.
santa-problem-many = Najviše 50 osoba.
santa-problem-same = Dvije osobe imaju isto ime.
santa-problem-no-draw = Izvlačenje nije moguće: ukloni jedan par koji treba izbjeći.
santa-kind = Kakvo izvlačenje?
santa-kind-secret = Tajno
santa-kind-revealed = Sve otkriveno
santa-per-person = Svatko daruje
santa-one-person = 1 osobu
santa-two-people = 2 osobe
santa-summary = Sudionika: { $count }
santa-draw = Izvuci imena
santa-drawn = Imena izvučena
santa-drawn-text = Izvlačenje je gotovo, sada svakome možeš poslati njegovu poveznicu.
santa-see-mine = Pogledaj moje
santa-share = Podijeli
santa-copy = Kopiraj poveznicu za { $name }
santa-sent = Poslano
santa-copied = Poveznica kopirana.
santa-links-note = Poveznice ostaju u ovom pregledniku. Vrati se na ovu stranicu da ih ponovno pošalješ.
santa-redraw = Izvuci ponovno
santa-redraw-warning = Već poslane poveznice prikazat će staro izvlačenje. Dodirni ponovno za potvrdu.
santa-new = Novo izvlačenje
santa-share-message = { $name }, evo tvoje poveznice za Tajnog Djeda Božićnjaka „{ $event }”. Ako se ne otvori, otvori je u pregledniku.
santa-you-give = { $name }, daruješ
santa-and = { $a } i { $b }
santa-keep-secret = Čuvaj tajnu! Ova poveznica je tvoja, nemoj je prosljeđivati.
santa-all-pairs = Tko koga daruje
santa-cta-title = Dijelite račun za večeru?
santa-cta-text = Counted vodi račune.
santa-cta = Otkrij
santa-organise-mine = Organiziraj svoje izvlačenje
santa-bad-link = Ova poveznica nije potpuna. Zatraži je ponovno od organizatora.
santa-how = Kako funkcionira
santa-how-1-title = Dodaj imena
santa-how-1 = I parove koje treba izbjeći, ako treba. Najmanje 4 osobe.
santa-how-2-title = Izvuci
santa-how-2 = Tajno ili sve otkriveno. Svatko daruje 1 ili 2 osobe.
santa-how-3-title = Pošalji poveznice
santa-how-3 = Preko WhatsAppa, SMS-a ili kako god želiš. Svatko vidi samo svoju.
santa-faq = Pitanja
santa-faq-email-q = Treba li mi adresa e-pošte?
santa-faq-email-a = Ne. Poveznice šalješ ti, putem aplikacije za poruke po izboru.
santa-faq-organiser-q = Može li organizator sudjelovati?
santa-faq-organiser-a = Da. Na svom zaslonu vidi samo svoj rezultat.
santa-faq-seen-q = Što vi vidite od našeg izvlačenja?
santa-faq-seen-a = Ništa. Izvlačenje se odvija u tvom pregledniku, a svaki rezultat putuje u poveznici koju naš poslužitelj nikad ne prima.
santa-faq-lost-q = Što ako izgubim poveznice?
santa-faq-lost-a = Ostaju 30 dana u pregledniku u kojem je obavljeno izvlačenje. Inače izvuci ponovno.
santa-pair-start = Par koji treba izbjeći
santa-you = (ti)
santa-intro = Izvlačenje imena za tvoju razmjenu darova, za 2 minute. Svatko dobiva svoju poveznicu i saznaje koga daruje.
santa-tick-free = Besplatno, bez računa, bez e-mail adrese
santa-tick-pairs = Parovi koje treba izbjeći: par nikad ne izvlači jedno drugo
santa-tick-private = Izvlačenje se odvija u tvom pregledniku: mi ne vidimo ništa
santa-banner-title = Dijelite božićnu večeru?
santa-banner-text = Counted dijeli račune među prijateljima. Šifrirano, besplatno.
santa-banner-cta = Otkrij Counted
santa-nav-features = Značajke
santa-nav-guides = Vodiči
santa-nav-help = Pomoć
santa-open-app = Otvori aplikaciju
santa-copied-mark = Kopirano
santa-copy-short = Kopiraj
widget-pick = Odaberi projekt
widget-pick-action = Odaberi
widget-gone = Projekt nije dostupan
widget-new-month = Novi mjesec
widget-open = Otvori
widget-sheet-title = Widget
widget-hide-amounts = Sakrij iznose
widget-amounts-hidden = Iznosi skriveni
widget-you = Ti
widget-pays-next = plaća
widget-more =
    { $count ->
        [one] +{ $count } član
        [few] +{ $count } člana
       *[other] +{ $count } članova
    }
widget-owes-you = { $name } ti duguje
widget-you-owe = Duguješ: { $name }
widget-list-empty = Nema projekata
widget-label-balance = Stanje projekta
widget-label-list = Moji projekti
app-fault-title = Counted više ne odgovara
app-fault-reload = Učitaj ponovno
boot-old-title = Ovaj je preglednik prestar za Counted
boot-old-continue = Svejedno nastavi
engine-old-title = Ažuriraj Android System WebView za korištenje aplikacije Counted
error-certificate = Sigurna veza nije moguća. Provjeri datum i vrijeme na telefonu ili pokušaj s drugom mrežom.
undo = Poništi
category-group-with = Grupiraj s…
category-group-title = Grupiraj „{ $name }”
category-group-confirm = Grupiraj
category-group-joined = „{ $name }” se računa s kategorijom „{ $parent }”
category-group-count =
    { $count ->
        [one] { $count } kategorija
        [few] { $count } kategorije
       *[other] { $count } kategorija
    }
category-group-head = glavna
category-group-about = O grupiranju
category-group-about-body = Kategorije se grupiraju samo u statistici. Projekti zadržavaju svoje nazive.
category-group-separate = Odvoji
category-group-separate-name = Odvoji „{ $name }”
category-group-separate-all = Odvoji sve
category-group-separated = „{ $name }” odvojena
category-group-separated-all =
    { $count ->
        [one] { $count } kategorija odvojena
        [few] { $count } kategorije odvojene
       *[other] { $count } kategorija odvojeno
    }
category-group-counted = računa se s „{ $name }”
category-group-counted-title = U prikazu „Svi projekti” računa se s
category-group-only-you = Vidiš samo ti
charts-own-projects =
    { $count ->
        [one] { $count } projekt
        [few] { $count } projekta
       *[other] { $count } projekata
    }
bulk-select = Odaberi
bulk-selected =
    { $count ->
        [one] { $count } odabran
        [few] { $count } odabrana
       *[other] { $count } odabranih
    }
bulk-all = Sve
bulk-none = Ništa
bulk-category-title = Kategorija · { $count }
bulk-category-done =
    { $count ->
        [one] { $count } trošak · { $category }
        [few] { $count } troška · { $category }
       *[other] { $count } troškova · { $category }
    }
