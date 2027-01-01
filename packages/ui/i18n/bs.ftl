# Bosanski. Potpun osim pravnih tekstova (legal-, terms-, privacy-), koji postoje samo na engleskom
# i francuskom i za svaku poruku zasebno padaju na en.ftl.

### Common

loading = Učitavanje…
cancel = Otkaži
discard-title = Odbaciti izmjene?
discard-message = Uneseno će biti izgubljeno.
discard = Odbaci
confirm = Potvrdi
retry = Pokušaj ponovo
delete = Obriši
back = Nazad
language = Jezik
theme = Tema
theme-light = Svijetla
theme-dark = Tamna
theme-system = Sistemska
theme-hint-device = Sačuvano samo na ovom uređaju.
theme-hint-system = Prati izgled ovog uređaja.

### Navigation

nav-main = Glavna navigacija
nav-projects = Projekti
nav-charts = Statistika
nav-settings = Postavke
nav-personal = Lično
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
dock-notice-personal = Kartica Lično
dock-notice-friends = Kartica Prijatelji
dock-notice-charts = Na vrhu stranice Projekti i svakog projekta
dock-notice-settings = U gornjem desnom uglu stranice Projekti

### Connectivity

offline-banner = Van mreže
offline-pending =
    { $count ->
        [one] { $count } na čekanju
        [few] { $count } na čekanju
       *[other] { $count } na čekanju
    }

sync-conflict-edit = Sukob: uređivanje „{ $name }” nije uspjelo (stavka obrisana). Preskočeno.
sync-conflict-other = Sukob: operacija na „{ $name }” nije uspjela (stavka obrisana). Preskočeno.
sync-error = Greška sinhronizacije: { $reason }
sync-held = Izmjena „{ $name }” nije mogla biti poslana. Ostaje na ovom uređaju.
sync-held-unnamed = Jedna izmjena nije mogla biti poslana. Ostaje na ovom uređaju.
sync-storage-full = Memorija ovog uređaja je puna: sinhronizacija je zaustavljena. Tvoje izmjene ostaju ovdje i bit će poslane kasnije.
queue-not-saved = Ova izmjena nije mogla biti sačuvana na ovom uređaju. Ništa nije promijenjeno.
unsent-title = Neposlane izmjene
unsent-row-hint = Ove izmjene trenutno se ne mogu poslati s ovog uređaja. Ostaju ovdje dok ih ne bude moguće poslati ili dok ih ne odbaciš.
unsent-body = Dodirni izmjenu da je odbaciš.
unsent-body-choice = Dodirni izmjenu da je vidiš ili odbaciš.
unsent-unnamed = Izmjena bez naziva
unsent-discard-title = Odbaciti ovu izmjenu?
unsent-discard-message = Bit će izbrisana s ovog uređaja i nikada neće biti poslana.
unsent-discard-failed = Ova izmjena nije mogla biti odbačena: memorija ovog uređaja je puna.
choice-toast = Tvoja izmjena „{ $name }” nije mogla biti poslana: čeka tvoj izbor.
choice-toast-unnamed = Jedna izmjena nije mogla biti poslana: čeka tvoj izbor.
choice-badge = Čeka izbor
choice-unsent-waiting = Čeka tvoj izbor
choice-unsent-discard-only = Može se samo odbaciti
choice-kind-edit = Izmjena troška
choice-kind-delete = Brisanje troška
choice-kind-add = Novi trošak
choice-kind-project = Izmjena projekta
choice-conflict-title = Šta želiš zadržati?
choice-conflict-body = Isto je promijenjeno u projektu prije nego što je tvoja izmjena mogla biti poslana. Za svaki dio izaberi šta zadržavaš. Do tada tvoja izmjena ostaje na ovom uređaju.
choice-part-money = Iznos i podjela
choice-part-project = Naziv i opis
choice-part-newer = Ovaj dio se ne može prikazati ovdje. Ažuriraj aplikaciju da možeš birati.
choice-theirs = Sada u projektu
choice-theirs-by = Autor izmjene: { $name }
choice-mine = Tvoja izmjena
choice-keep-mine = Zadrži moju
choice-keep-theirs = Zadrži ono iz projekta
choice-keep-theirs-hint = Tvoja izmjena u ovom dijelu bit će odbačena.
choice-pick-each = Za svaki dio izaberi šta zadržavaš.
choice-apply = Primijeni moje izbore
choice-discard-mine = Odbaci moju izmjenu
choice-changed-again = Ovaj trošak je ponovo promijenjen u projektu nakon tvog izbora. Izaberi ponovo.
choice-gone-title = Ovaj trošak je obrisan
choice-gone-body = Obrisan je prije nego što je tvoja izmjena mogla biti poslana i ostaje obrisan. Ako ti još treba, kopiraj unesene podatke ili dodaj novi trošak.
choice-gone-new-title = Ovaj trošak nije mogao biti dodan
choice-gone-new-body = Projekat je obrisan ili više nisi dio njega. Ako ti trošak još treba, kopiraj unesene podatke.
choice-gone-project-title = Ovaj projekat je obrisan
choice-gone-project-body = Obrisan je prije nego što je tvoja izmjena mogla biti poslana i ostaje obrisan. Ovo je projekat kakav je ovaj uređaj vidio, s tvojom izmjenom.
choice-entered = Uneseni podaci
choice-copy-all = Kopiraj sve
choice-copy-value = Kopiraj ovu vrijednost
choice-discard = Odbaci ovu izmjenu
choice-remove-title = Ovaj trošak je izmijenjen
choice-remove-body = Izmijenjen je u projektu prije nego što je tvoje brisanje moglo biti poslano. Ovo je trošak kakav je sada.
choice-remove-keep = Zadrži trošak
choice-remove-anyway = Ipak obriši
choice-remove-confirm-title = Obrisati ovaj trošak?
choice-remove-confirm-body = Ovo brisanje čeka tvoju potvrdu. Ovo je trošak kakav je sada.
choice-move-body = Izmijenjen je u projektu prije nego što je tvoje premještanje moglo biti poslano. Ništa nije premješteno. Ovo je trošak kakav je sada. Ako ga ipak premjestiš, ta izmjena će biti izgubljena.
choice-move-cancel = Odustani od premještanja
choice-move-anyway = Ipak premjesti
choice-moved-body = Kopiran je u „{ $project }”, a zatim ovdje izmijenjen prije nego što je mogao biti uklonjen iz ovog projekta. Zasad je u oba projekta. Ovo je onaj iz ovog projekta kakav je sada. Ako ga ipak premjestiš, ta izmjena će biti izgubljena.
choice-part-status = Status
choice-on-device = Na ovom uređaju
choice-on-device-body = Ova izmjena čeka tvoju potvrdu. Za svaki dio izaberi šta zadržavaš. Do tada tvoja izmjena ostaje na ovom uređaju.
choice-unreadable-expense = Ovaj trošak se trenutno ne može provjeriti. Pokušaj ponovo kad budeš na mreži.
choice-unreadable-project = Ovaj projekat se trenutno ne može provjeriti. Pokušaj ponovo kad budeš na mreži.
choice-nothing-left = Više nije bilo ničega za odbaciti: ova izmjena je već poslana ili odbačena.

### Errors

error-network = Server nije dostupan. Provjeri internet vezu.
error-rate-limited = Server je preopterećen. Pokušaj ponovo za trenutak.
error-generic = Nešto je pošlo po zlu. Pokušaj ponovo.

error-invalid-email = Ta e-mail adresa nije važeća.
error-invalid-password = Ta lozinka nije važeća.
error-password-too-short = Lozinka mora imati najmanje 12 znakova.
error-client-outdated = Ova verzija aplikacije je zastarjela. Ažuriraj je za prijavu.
error-invalid-link = Ovaj link nije važeći.
error-batch-too-large = Previše stavki odjednom.
error-payers-required = Odaberi barem jednog platioca.
error-debtors-required = Odaberi barem jednu osobu koja duguje.
error-duplicate-participant = Učesnik se pojavljuje dvaput na istoj strani.
error-participant-not-in-project = Taj učesnik nije dio ovog projekta.
error-too-many-participants = Previše učesnika za jedan trošak.
error-invalid-credentials = Netačan e-mail ili lozinka.
error-unauthenticated = Prijavi se za tu radnju.
error-email-not-verified = Tvoja e-mail adresa još nije potvrđena.
error-project-not-found = Ovaj projekat više ne postoji.
error-expense-not-found = Ovaj trošak više ne postoji.
error-storage-full = Pohrana je puna: ključ ovog projekta nije se mogao sačuvati na ovom uređaju. Sačuvaj link za dijeljenje.
error-user-not-found = Ovaj učesnik više ne postoji.
error-tricount-not-found = Tricount nije pronađen ili je njegov API vratio grešku.
error-too-many-members = Ovaj projekat je dostigao ograničenje broja članova.
error-identity-taken = Drugi račun je već preuzeo ovog učesnika.
error-claim-proof-invalid = Ovaj uređaj nema ključ projekta pa ne može preuzeti učesnika. Ponovo otvori link za dijeljenje.
error-user-has-payments = Ovaj učesnik ima troškove u projektu i ne može se ukloniti.
error-resend-cooldown = Sačekaj 60 sekundi prije traženja novog e-maila.
error-self-friend-request = Ne možeš dodati sebe kao prijatelja.
error-not-a-friend = Možeš pozvati samo osobe sa liste prijatelja.
error-friend-has-no-key = Ovaj prijatelj još nije otvorio najnoviju verziju aplikacije. Zamoli ga da se jednom prijavi, pa pokušaj ponovo.
error-friend-request-not-found = Ovaj zahtjev za prijateljstvo više ne postoji.
error-invitation-not-found = Ova pozivnica više ne postoji.
error-too-many-friend-requests = Zasad previše zahtjeva za prijateljstvo. Pokušaj sutra.
error-too-many-invitations = Previše pozivnica na čekanju.
error-invalid-kdf-salt = Postavke šifriranja nisu važeće. Ažuriraj aplikaciju i pokušaj ponovo.
error-mixed-project-batch = Ovi učesnici nisu svi u istom projektu.
error-invalid-payload = Ova verzija aplikacije je poslala podatke koje server ne prihvata. Ažuriraj je i pokušaj ponovo.
error-invalid-public-key = Tvoj ključ za šifriranje nije važeći. Ažuriraj aplikaciju i pokušaj ponovo.
error-display-name-stale = Tvoje ime je promijenjeno na drugom uređaju. Pokušaj ponovo.
error-payment-methods-stale = Tvoji podaci za plaćanje su promijenjeni na drugom uređaju. Osvježi i pokušaj ponovo.

### Auth

field-email = E-mail
field-email-placeholder = ti@primjer.ba
field-password = Lozinka
field-name = Ime
field-name-placeholder = Amina Hodžić

login-title = Prijava
login-submit = Prijavi se
login-submitting = Prijava…
login-password-placeholder = Tvoja lozinka
login-no-account = Još nemaš račun?
login-unverified = Tvoja e-mail adresa još nije potvrđena. Provjeri sanduče ili ponovo pošalji link.
login-maybe-unverified = Novi račun? Prvo potvrdi adresu linkom koji smo ti poslali ili ga pošalji ponovo.
login-resend = Ponovo pošalji link za potvrdu
login-resending = Slanje…
login-resend-sent = E-mail poslan - provjeri sanduče.

register-submit = Kreiraj račun
register-submitting = Kreiranje…
register-have-account = Već imaš račun?
register-password-placeholder = Najmanje 12 znakova
register-password-warning = Zapiši svoju lozinku: mi je nikad ne vidimo i ne možemo ti je vratiti.
register-check-email-title = Provjeri e-mail
register-email-sent = E-mail poslan
register-email-sent-hint = Klikni link u sandučetu za aktivaciju računa.
register-not-received-prefix = Nisi ga dobio? Provjeri spam ili se
register-sign-in-link = prijavi
register-not-received-suffix = da ponovo pošalješ link.
register-terms-prefix = Kreiranjem računa prihvataš naše
register-terms-link = uslove korištenja
register-terms-and = i našu
register-privacy-link = politiku privatnosti
register-invited-title = Čeka te zahtjev za dijeljenje
register-invited-body = Kreiraj račun s adresom na koju je stigla pozivnica: zahtjev će se pojaviti tamo.
register-email-from-link = Popunjeno iz linka: provjeri da li je to tvoja adresa.
register-perks-title = S računom
register-perk-friends = Prijatelji te dodaju preko tvoje adrese
register-perk-payment = Podijeli svoje podatke za plaćanje jednim dodirom
register-continue-without = Nastavi bez računa
register-continue-without-hint = Zahtjev čeka 30 dana: kreiraj račun s ovom adresom kad god želiš.

settings-title = Postavke
settings-preferences = Postavke
settings-preferences-local = Sačuvano na ovom uređaju.
settings-preferences-synced = Sinhronizovano s tvojim računom, šifrovano.
settings-anonymous-title = Nisi prijavljen
settings-upsell-title = Tvoji projekti na svakom uređaju
settings-upsell-free = Besplatno

account-logout = Odjava
account-logging-out = Odjava…
account-delete-title = Obriši moj račun
account-delete-confirm-title = Obriši račun
account-delete-confirm-message = Tvoj račun, sesije i lista projekata bit će trajno obrisani. Bez tvoje lozinke šifrovani podaci dijeljenog projekta postaju ti nečitljivi - to se ne može poništiti.
erase-device-title = Izbrisati ovaj uređaj?
erase-device-body = Projekti, njihovi ključevi i keš na ovom uređaju bit će izbrisani, a zatim će sesija biti završena. Tvoji projekti ostaju na tvom računu: ponovo se prijavi da ih vratiš.
erase-device-checking = Provjeravam da li su tvoji projekti na tvom računu…
erase-device-pending = Promjene koje čekaju slanje: { $count }. Ponovo se poveži na internet i pokušaj ponovo.
erase-device-pending-unsent = Izmjene koje se ne mogu poslati: { $count }. Odbaci ih u „Neposlane izmjene“, pa pokušaj ponovo.
erase-device-unreachable = Nije moguće provjeriti da li su tvoji projekti na tvom računu. Provjeri vezu i pokušaj ponovo.
erase-device-at-risk = Ovi projekti nisu na tvom računu i bit će izgubljeni. Ako ih želiš zadržati, otkaži i prvo kopiraj njihov link:
erase-device-unconfirmed = Projekat napravljen na ovom uređaju server nije potvrdio. Ako postoji, njegov ključ ima samo ovaj uređaj, a brisanjem ga zauvijek gubiš.
erase-device-unconfirmed-other-account = Napravljen je na drugom računu: ako ga želiš zadržati, prvo se prijavi tim računom.
erase-device-unfinished = Osiguravanje nije završeno: nakon brisanja ovaj ga uređaj više ne može završiti.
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
payment-method-deleted = Način plaćanja obrisan.
payment-method-value-required = Popuni podatke svakog načina plaćanja ili ga ukloni.
payment-method-label-required = Daj naziv svom prilagođenom načinu.
payment-method-too-long = To je predugo - skrati.
payment-method-invalid-characters = Ukloni prelome redova ili nevidljive znakove.
payment-method-limit = Možeš sačuvati do { $max } načina plaćanja.
payment-methods-saved = Podaci za plaćanje sačuvani.
payment-methods-offline = Moraš biti na mreži da sačuvaš podatke za plaćanje.
payment-methods-stale = Tvoji podaci za plaćanje promijenjeni su na drugom uređaju. Ponovo su učitani - pokušaj ponovo.
payment-methods-key-missing = Prijavi se ponovo za upravljanje podacima za plaćanje.
payment-method-copy = Kopiraj { $name }
payment-method-copied = Kopirano.
payment-method-copy-failed = Kopiranje nije uspjelo - označi tekst i kopiraj ga ručno.

verify-email-checking = Potvrđivanje e-mail adrese…
verify-email-welcome = E-mail potvrđen - dobro došao u Counted!
verify-email-request-waiting = E-mail potvrđen. Čeka te zahtjev za dijeljenje.
verify-email-back-to-login = Nazad na prijavu
verify-email-intro = Unesi svoju lozinku da potvrdiš da je ova adresa tvoja.
verify-email-submit = Potvrdi moju adresu
verify-email-link-damaged = Ovaj link izgleda nepotpuno. Ponovo ga otvori iz e-maila ili ga cijelog kopiraj u preglednik.
verify-email-link-dead = Ovaj link više ne radi. Možda je istekao (linkovi važe 24 sata) ili ga je zamijenila novija registracija. Otvori najnoviji e-mail ili zatraži novi link ispod.
verify-email-new-link = Pošalji novi link

### Project status

project-archive = Arhiviraj
project-sheet-invite = Pozovi
project-sheet-recurring = Ponavljajući
project-sheet-edit = Uredi projekat
project-sheet-close = Zatvori projekat
project-sheet-archive = Arhiviraj projekat
project-sheet-reopen = Ponovo otvori projekat
project-sheet-unarchive = Vrati projekat iz arhive
project-sheet-leave = Napusti projekat

### Dates

date-long = { $day }. { $month } { $year }.

month-1 = januara
month-2 = februara
month-3 = marta
month-4 = aprila
month-5 = maja
month-6 = juna
month-7 = jula
month-8 = augusta
month-9 = septembra
month-10 = oktobra
month-11 = novembra
month-12 = decembra

month-short-1 = jan
month-short-2 = feb
month-short-3 = mar
month-short-4 = apr
month-short-5 = maj
month-short-6 = jun
month-short-7 = jul
month-short-8 = aug
month-short-9 = sep
month-short-10 = okt
month-short-11 = nov
month-short-12 = dec

### Actions

add = Dodaj
create = Kreiraj
creating = Kreiranje…
edit = Uredi
duplicate = Dupliraj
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
field-optional = Opcionalno

### Projects

projects-filter-active = Aktivni
projects-filter-all = Svi
projects-count-label = Projekti
projects-empty = Nema projekata
projects-offline-banner = Podaci van mreže - ponovo se poveži za osvježavanje.
demo-banner = Demo projekat - samo za čitanje.
demo-start-own = Pokreni svoj projekat
demo-badge = Demo
demo-bar = Tvoje izmjene nestaju kada zatvoriš ovu karticu.
demo-leave = Počni zaista
demo-preparing = Priprema demo verzije…
demo-failed = Demo verziju nije bilo moguće pripremiti.
demo-sign-in-blocked = Prijava je isključena u demo verziji. Napusti je da bi se prijavio ili kreirao račun; tvoji projekti ostaju netaknuti.
projects-no-local-data = Nema lokalnih podataka
projects-no-local-data-hint = Prijavi se da prvi put učitaš svoje projekte.
projects-add = Dodaj projekat
projects-create = Kreiraj projekat
projects-personal-expense = Lični trošak
personal-expense-banner = Dodano u Moje troškove
personal-create-signup = Kreiraj račun
personal-default-name = Moji troškovi
personal-start-line = Šifrirani na tvojim uređajima.
personal-start-action = Kreiraj „Moji troškovi“
my-spending-prev-month = Prethodni mjesec
my-spending-next-month = Sljedeći mjesec
my-spending-spent = Potrošio si
my-spending-groups = Grupe
my-spending-income = Prihodi
my-spending-balance = Saldo mjeseca
my-spending-unconverted = Udjeli u drugoj valuti ostaju po strani dok kurs nije poznat.
my-spending-empty = Ništa ovog mjeseca
my-spending-empty-hint = Dodaj trošak pomoću +. Tvoji udjeli u grupama pojavit će se ovdje automatski.
my-spending-share-of = od { $amount }
my-spending-uncounted = ne računa se
payer-you = ti
expense-received-by = primio/la
counted-switch = Računaj u Moji troškovi
counted-switch-on = Uključeno: tvoj udio se dodaje u Moji troškovi
counted-switch-off = Isključeno: tvoj udio se ne prikazuje u Moji troškovi
counted-groups = Računate grupe
counted-groups-intro = Tvoj udio u ovim grupama dodaje se u Moji troškovi i u budžete.
counted-groups-converted = { $from }, preračunato u { $to }
counted-groups-encrypted = Ovaj izbor je šifrovan tvojim računom i prati tvoje uređaje.
counted-groups-empty = Još nema grupe na ovom uređaju.
counted-save-failed = Ovaj izbor nije moguće sačuvati. Pokušaj ponovo.
budget-left = Preostalo { $amount }
budget-over = Prekoračeno za { $amount }
budget-empty = Nema budžeta
budget-define = Postavi budžet
budget-sheet-title = Budžet
budget-average = Prosj. zadnja 3 mjeseca: { $amount }
budget-month = Mjesečni budžet
budget-per-day = oko { $amount } dnevno
budget-month-start = Mjesec počinje dana
off-budget = Van budžeta
off-budget-undo = Vrati u budžet
budget-rollover = Prenesi ostatak u sljedeći mjesec
carry-spent = { $amount } uračunato
month-day = { $day }. { $month }
budget-upcoming = Uskoro
budget-by-category = Po kategoriji
budget-ceilings =
    { $count ->
        [0] Bez ograničenja
        [one] { $count } ograničenje
        [few] { $count } ograničenja
       *[other] { $count } ograničenja
    }
my-spending-groups-read = Uključeno { $read } od { $total } grupa
budget-for = Budžet { $category }
budget-alert = Upozori me na 80 %
budget-alert-hint = Izračunato na ovom uređaju
budget-invalid = Neispravan iznos za { $category }.
budget-offline = Budžeti se spremaju samo uz vezu. Ponovo se poveži i pokušaj opet.
budget-alert-near = { $category }: { $percent } % mjesečnog budžeta
budget-alert-over = { $category }: mjesečni budžet prekoračen
budget-total-near = { $percent } % mjesečnog budžeta
budget-total-over = Mjesečni budžet prekoračen
my-spending-search-summary =
    { $count ->
        [one] { $count } rezultat
        [few] { $count } rezultata
       *[other] { $count } rezultata
    } · { $total } · lično i grupe, svi mjeseci
projects-join = Pridruži se projektu
projects-import-tricount = Uvezi iz Tricounta
project-actions = Radnje projekta

status-ongoing = U toku
status-closed = Zatvoren
status-archived = Arhiviran

nav-help = Pomoć
nav-privacy = Politika privatnosti
nav-terms = Uslovi korištenja
nav-legal = Pravne informacije

leave-project-title = Napustiti projekat?
leave-project-message = Izgubit ćeš pristup s ovog uređaja. Ako ne ostane nijedan član, projekat i svi njegovi troškovi trajno se brišu.
leave-project-unsent = Promjene koje čekaju slanje: { $count }. Napuštanjem projekta brišu se s ovog uređaja.

add-project-title = Novi projekat
add-project-name-label = Naziv projekta
add-project-name-placeholder = Moje putovanje, Cimeri 2024…
add-project-participants = Učesnici
add-project-offline = Ne možeš kreirati projekat van mreže. Ponovo se poveži i pokušaj ponovo.
add-project-name-required = Projekat treba naziv.
add-project-recovered = Ranije napravljen projekat „{ $name }” upravo je vraćen. Provjeri ga prije nego što napraviš novi.
project-still-confirming = Upravo napravljen projekat se još potvrđuje. Pokušaj ponovo za dvije minute.

join-link-label = Link za dijeljenje
join-link-hint = Link sadrži ključ za dešifrovanje - kopiraj ga cijelog.
join-invalid-link = Taj link nije važeći. Zalijepi cijeli link za dijeljenje, uključujući dio nakon #.
join-wrong-project = Taj link je za drugi projekat.

import-tricount-link-label = Tricount link ili ključ
import-tricount-key-required = Unesi Tricount link ili ključ.
import-tricount-unimportable = Ništa nije uvezeno: ovaj Tricount ima članove s Tricount računom ili iznose koji se ne slažu (pogođeni unosi: { $count }).
projects-import = Uvezi projekat
import-from-tricount = Iz Tricounta
import-from-file = Iz datoteke .json
import-paste = Zalijepi iz međuspremnika
import-privacy = Čita se na ovom uređaju. Svaki trošak se šifrira prije slanja: server ga ne može pročitati.
import-no-file = Još nemaš datoteku?
import-copy-prompt = Kopiraj upit za AI asistenta
import-guide = Opis formata (na engleskom)
import-assistant-hint = Zalijepi upit u razgovor, a zatim svoje troškove. Asistent čita sve: ako želiš, zamijeni imena inicijalima.
import-prompt-copied = Upit kopiran
import-check-title = Provjeri uvoz
import-new-project = { $currency } · novi projekat
import-export-copy = { $currency } · kopija izvoza iz Counteda
import-participants = { $count ->
    [one] { $count } učesnik
    [few] { $count } učesnika
   *[other] { $count } učesnika
}
import-balances = Stanje nakon uvoza · { $count ->
    [one] { $count } učesnik
    [few] { $count } učesnika
   *[other] { $count } učesnika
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
    [one] { $count } prihod
    [few] { $count } prihoda
   *[other] { $count } prihoda
}
import-no-entries = Nema troškova
import-period = Od { $from } do { $to }
import-converted = Preračunato iz { $currencies }
import-inferred-categories = { $count ->
    [one] { $count } trošak će dobiti kategoriju prema svom nazivu.
    [few] { $count } troška će dobiti kategoriju prema svom nazivu.
   *[other] { $count } troškova će dobiti kategoriju prema svom nazivu.
}
import-cents-adjusted = { $count ->
    [one] { $count } raspodjela je ispravljena za jedan cent.
    [few] { $count } raspodjele su ispravljene za jedan cent.
   *[other] { $count } raspodjela je ispravljeno za jedan cent.
}
import-legacy-negatives = { $count ->
    [one] { $count } unos zadržava negativan iznos, kako ga je zapisala starija verzija Counteda.
    [few] { $count } unosa zadržavaju negativan iznos, kako ih je zapisala starija verzija Counteda.
   *[other] { $count } unosa zadržava negativan iznos, kako ih je zapisala starija verzija Counteda.
}
import-export-lost = Ne prenosi se: ponavljajući troškovi (već kreirani ostaju), prilagođene ili preimenovane kategorije, emoji i budžeti, ko je preuzeo kojeg učesnika, ko je dodao koji trošak. Server ne može pročitati kopiju, samo pretpostaviti da ponavlja postojeći projekat.
import-removed-unknown = Ovaj izvoz potiče iz starije verzije: uklonjeni učesnici se vraćaju kao učesnici.
import-compare = Uporedi sa svojom vlastitom evidencijom. Counted provjerava da li se svaki trošak slaže, ali ne može znati da li je neki iznos pogrešno pročitan.
import-clear-clipboard = Očisti međuspremnik nakon uvoza
import-clear-clipboard-hint = Briše se samo kopirana stavka, ne i historija tastature.
import-clipboard-not-cleared = Međuspremnik nije moguće očistiti.
import-confirm = Uvezi projekat
import-confirm-empty = Kreiraj projekat
import-sending-title = Uvoz u toku
import-sent-count = Poslani unosi: { $sent } / { $total }
import-sending-hint = Troškovi se šifriraju na ovom uređaju prije slanja. Drži Counted otvoren do kraja.
import-failed-title = Uvoz nije uspio
import-failed-count = { $count ->
    [one] { $count } problem.
    [few] { $count } problema.
   *[other] { $count } problema.
} Ništa nije kreirano. Ispravi pa pokušaj ponovo.
import-entry = Unos { $number }
import-entry-named = Unos { $number } „{ $name }”
import-field-line = { $field }: { $message }
import-more-problems = i još { $count }
import-copy-problems = Kopiraj probleme
import-copy-problems-hint = Ako je datoteku napisao AI asistent, zalijepi ih u isti razgovor: znat će kako je ispraviti. Inače ih pošalji onome ko ti je dao datoteku.
import-problems-copied = Problemi kopirani
import-pick-again = Odaberi drugu datoteku
import-paste-again = Zalijepi ponovo
import-pick-file = Odaberi datoteku
import-field-project = Projekat
import-field-participants = Učesnici
import-field-name = Naziv
import-field-date = Datum
import-field-amount = Iznos
import-field-paid-by = Platio/la
import-field-split = Za koga
import-field-type = Vrsta
import-field-currency = Valuta
import-field-rate = Kurs
import-field-category = Kategorija
import-field-description = Bilješka
import-problem-unknown-field = nepoznato polje „{ $key }”
import-problem-unknown-field-unnamed = naziv polja nije dio formata
import-problem-missing-field = nedostaje polje „{ $key }”
import-problem-null-field = „{ $key }” je null
import-problem-duplicate-key = „{ $key }” je dva puta zapisan u istom objektu
import-problem-wrong-shape = ova vrijednost je pogrešnog tipa
import-problem-shape-paid-by = mora biti ime ili objekt imena i iznosa
import-problem-shape-split = mora biti spisak imena, {"{"}"amounts": ...{"}"} ili {"{"}"parts": ...{"}"}
import-problem-not-a-participant = „{ $name }” nije učesnik
import-problem-appears-twice = „{ $name }” se pojavljuje dva puta
import-problem-twins = „{ $first }” i „{ $second }” bi se mogli zamijeniti
import-problem-hidden = sadrži nevidljiv znak ({ $char })
import-problem-too-many-marks = previše dijakritičkih znakova na jednom slovu
import-problem-empty = polje je prazno
import-problem-too-long = više od { $max } znakova
import-problem-not-positive = mora biti pozitivan broj
import-problem-amount-out-of-range = iznos je izvan opsega
import-problem-too-many-decimals = više od dvije decimale
import-problem-bad-date = „{ $value }” mora biti zapisan kao GGGG-MM-DD
import-problem-date-out-of-range = { $value } je izvan opsega
import-problem-sum-mismatch = zbir ({ $total }) ne odgovara iznosu ({ $expected })
import-problem-bad-parts = udjeli moraju biti pozitivni brojevi
import-problem-transfer-needs-split = prijenos treba „split”
import-problem-sends-and-receives = „{ $name }” istovremeno šalje i prima ovaj prijenos
import-problem-currency-needs-rate = „currency” treba „rate”
import-problem-same-currency = „{ $code }” je valuta projekta
import-problem-unknown-currency = nepoznata valuta „{ $code }”
import-problem-bad-rate = kurs mora biti pozitivan broj
import-problem-converted-out-of-range = preračunati iznos je izvan opsega
import-problem-conversion-mismatch = iznos ne odgovara izvornom iznosu pomnoženom s kursom
import-problem-unknown-category = nepoznata kategorija „{ $id }”
import-problem-unknown-type = nepoznata vrsta „{ $value }”
import-problem-too-many-entries = previše unosa: { $count }, najviše 5000
import-problem-too-many-people = broj osoba: { $count }, najviše 100
import-problem-no-people = nema učesnika
import-problem-file-total = unosi ukupno premašuju 10.000.000.000.000
import-problem-row-unreadable = nije ga moguće pročitati u izvozu: ponovo izvezi projekat s uređaja na kojem se otvara
import-refused-too-large = Datoteka ili kopirani tekst je veći od 5 MB. Podijeli ga na dva projekta.
import-refused-not-text = Ovo nije tekst. Ponovo ga sačuvaj kao datoteku .json.
import-refused-no-code = Međuspremnik ne sadrži kod za uvoz. Kopiraj cijeli odgovor asistenta, a zatim dodirni „Zalijepi ponovo”.
import-refused-prompt = Međuspremnik sadrži upit, a ne odgovor asistenta. Zalijepi upit u razgovor sa svojim asistentom, dodaj svoje troškove, zatim kopiraj cijeli njegov odgovor i dodirni „Zalijepi ponovo”.
import-refused-problem-list = Međuspremnik sadrži spisak problema. Zalijepi ga u razgovor s asistentom, a zatim kopiraj njegov ispravljeni odgovor.
import-refused-tricount = Međuspremnik sadrži link za Tricount. Umjesto toga koristi „Iz Tricounta”.
import-refused-cut-off = Odgovor izgleda odsječeno. Zatraži od asistenta datoteku .json umjesto teksta.
import-refused-malformed = Tekst je neispravan u redu { $line }, koloni { $column }. Često nedostaje zarez ili navodnik. Ponovo zatraži datoteku od asistenta.
import-refused-too-complex = Tekst je preduboko ugniježđen ili predug u redu { $line }, koloni { $column }.
import-refused-not-counted = Ovo nije Counted datoteka za uvoz.
import-refused-newer-version = Ova datoteka potiče iz novije verzije: ažuriraj Counted.
import-refused-unreadable = Datoteku nije moguće pročitati. Ponovo je sačuvaj kao datoteku .json.
import-clipboard-empty = Međuspremnik ne sadrži tekst. Ponovo kopiraj odgovor. Lozinka kopirana iz menadžera lozinki se nikada ne čita.
import-clipboard-denied = Counted ne može pročitati međuspremnik. Dozvoli lijepljenje kada se to zatraži ili odaberi datoteku.
import-clipboard-denied-ios = Counted ne može pročitati međuspremnik. Dozvoli to u Postavke > Counted > Zalijepi iz drugih aplikacija ili odaberi datoteku.
import-clipboard-blocked-web = Counted ne može pročitati međuspremnik. Dozvoli međuspremnik u postavkama ove stranice ili odaberi datoteku.
import-unfinished = Uvoz nije završen. Stanje će biti nepotpuno dok se ne završi.
import-resume = Nastavi
import-resume-wrong-file = Ovo nije datoteka kojom je ovaj uvoz započeo. Ponovo odaberi istu datoteku ili kopiraj isti tekst.
import-resume-tricount-changed = Ovaj Tricount se promijenio otkako je uvoz počeo. Napusti projekat i uvezi ga ponovo.
import-elsewhere = Uvoz je u toku na drugom uređaju. Stanje će biti nepotpuno dok se ne završi. Kasnije ponovo otvori projekat.
import-finish-anyway = Ipak završi
import-finish-anyway-warning = Neki unosi možda nedostaju. Projekat će prikazati stanje onoga što je uvezeno.

### Expenses

save = Sačuvaj
saving = Čuvanje…
adding = Dodavanje…
link-copied = Link kopiran
missing-encryption-key = Nedostaje ključ za šifrovanje.
missing-encryption-key-title = Nedostaje ključ za šifrovanje
missing-encryption-key-hint = Link koji si koristio ne sadrži ključ potreban za dešifrovanje ovog projekta. Koristi puni link koji je podijelio onaj ko ga je kreirao.
project-locked-hint = Ovaj uređaj nema ključ ovog projekta. Otvori njegov link za dijeljenje da ga otključaš.
expenses-unreadable = Neki unosi se ne mogu pročitati na ovom uređaju i nisu uračunati u zbirove. Ažuriraj aplikaciju da ih vidiš.
project-unlock = Otključaj
project-no-local-data-hint = Prijavi se da prvi put učitaš podatke ovog projekta.
project-gone-title = Ovaj projekat više ne postoji
project-gone-hint = Obrisan je kad ga je napustio posljednji član. Link za dijeljenje više ne radi, čak i ako ga ponovo otvoriš.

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
expense-rate = Kurs (opcionalno)
expense-rate-hint = Ostavi prazno za kurs Evropske komisije (InforEuro) za { $month }: 1 { $from } = { $rate } { $to }.
expense-rate-invalid = Unesi kurs veći od 0.
expense-rate-unavailable = Automatski kurs nije dostupan - unesi ga ručno.
expense-delete-title = Obriši trošak
expense-delete-message = „{ $name }” bit će trajno obrisan. To se ne može poništiti.
expense-inconsistent-amounts = Iznosi se ne slažu
expenses-empty = Nema troškova
expenses-show-more = Prikaži više (još { $count })

expense-type-expense = Trošak
expense-type-transfer = Prijenos
expense-type-gain = Prihod
expense-type-group = Vrsta
expense-paid-by = platio/la
expense-sent-by = poslao/la

expense-name-required = Naziv je obavezan.
expense-amount-not-positive = Iznos mora biti veći od 0.
expense-amount-unclear = Nejasan iznos. Provjeri onaj u crvenom.
expense-no-payer = Odaberi barem jednog platioca.
expense-no-debtor = Odaberi barem jednu osobu koja duguje.
expense-invalid-date = Taj datum nije važeći.
expense-payers-mismatch = Zbir platilaca je { $sum }, što ne odgovara iznosu troška ({ $total }).
expense-debtors-mismatch = Zbir dužnika je { $sum }, što ne odgovara iznosu troška ({ $total }).

participants-none = Niko
participants-everyone = Svi ({ $count })
participants-some = { $count } od { $total }
participants-select-all = Odaberi sve
participants-by-shares = Po udjelima
split-amounts = Iznosi
participants-remaining = Preostalo { $amount }
participants-over-by = { $amount } previše
participants-who-paid = Ko je platio?
participants-who-received = Ko je primio?
participants-who-transfers = Ko prenosi?
participants-who-receives = Ko prima?
participants-for-whom = Za koga?

stats-total-expenses = Ukupni troškovi
stats-my-expenses = Moji troškovi

tab-expenses = Troškovi
tab-balance = Stanje
tab-reimbursements = Izmirenje
balance-gets-back = Dobija nazad
balance-owes = Duguje
balance-settled = Izmireno
reimbursements-empty-title = Sve je izmireno!
reimbursements-empty-hint = Prijedlozi za izmirenje pojavljuju se ovdje kad računi nisu u ravnoteži
reimbursement-owes = { $debtor } duguje { $creditor }
reimbursement-record = Izmiri
settlement-recorded = Poravnanje zabilježeno.
reimbursement-pay-with = Plati
reimbursement-pay-shared-by-title = Podijelio { $name }
reimbursement-pay-check-recipient = Provjeri ime primaoca koje prikazuje tvoja aplikacija prije slanja.
reimbursement-pay-title = Plati { $name }
reimbursements-mine-title = Ti duguješ
reimbursements-others-title = Ostali povrati
copy = Kopiraj

user-selection-title = Koji si učesnik?
user-selection-hint = Odaberi svoje ime s liste.
user-selection-required = Odaberi učesnika.
identity-claimed = Povezano s računom
identity-claimed-by = Račun { $name }
identity-taken-repick = Drugi račun je preuzeo učesnika kojeg si koristio. Odaberi drugog.
participant-gone-repick = Učesnik kojeg si koristio uklonjen je iz ovog projekta. Odaberi drugog.

edit-project-title = Uredi projekat
edit-project-new-badge = novo
edit-project-deferred-new-members = dodavanje novih članova
edit-project-deferred-removals = uklanjanje članova
edit-project-offline-deferred = Van mreže: { $items } primijenit će se pri ponovnom povezivanju.

export-failed = Izvoz nije uspio: { $reason }

history-expense-added = Trošak dodan: { $name }
history-expense-edited = Trošak uređen: { $name }
history-expense-deleted = Trošak obrisan: { $name }
move-expense = Premjesti u projekat
move-expense-title = Premjesti u…
move-current = Trenutni
move-converted = { $currency }, preračunato po mjesečnom kursu
move-note-personal = U sljedećem koraku biraš ko je platio i za koga. Trošak će napustiti Moje troškove.
move-note-group = Trošak će napustiti { $project } za sve članove, a saldo grupe će biti ponovo izračunat. U sljedećem koraku biraš ko je platio i za koga.
move-banner = Iz { $from } u { $to }
move-submit = Premjesti
move-done = Trošak premješten u { $project }
history-expense-moved = Trošak premješten u drugi projekat: { $name }
personal-badge = Lično
move-members =
    { $count ->
        [one] { $count } član
        [few] { $count } člana
       *[other] { $count } članova
    }
history-project-edited = Projekat uređen: { $name }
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
missing-access-key = Nedostaje pristupni ključ. Otvori ovaj projekat putem njegovog linka za dijeljenje.
filter-all = Sve
filter-my-payments = Moja plaćanja
filter-my-debts = Šta dugujem
expense-filter-group = Filter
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
reimbursement-add = Dodaj izmirenje
project-forget = Ukloni s moje liste
project-history-title = Historija
history-kind-add = Dodano
history-kind-delete = Obrisano
history-kind-edit = Uređeno
export = Izvezi
export-json = Izvezi JSON
export-csv = Izvezi CSV
share-link = Podijeli
copy-link = Kopiraj link
in-app-browser = Nastavi u svom pregledniku: ova aplikacija može izgubiti projekat.
copy-link-failed = Link se nije mogao kopirati
open-in-app = Otvori u aplikaciji
not-found-title = Stranica nije pronađena
not-found-back = Nazad na projekte

### Charts

charts-period = Period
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
charts-nothing-to-show = Nema šta prikazati
charts-my-share-skipped =
    { $count ->
        [one] 1 projekat nije uračunat - nije odabran učesnik ili se njegovi podaci nisu učitali.
        [few] { $count } projekta nisu uračunata - nije odabran učesnik ili se njihovi podaci nisu učitali.
       *[other] { $count } projekata nije uračunato - nije odabran učesnik ili se njihovi podaci nisu učitali.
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
categories-renamed-from = preimenovana · prvobitno { $name }
categories-hidden-hint = skrivena · njeni troškovi idu u kategoriju { $other }
categories-always-shown = uvijek prikazana
categories-hidden = Skrivena
categories-new = Nova kategorija
categories-edit = Uredi kategoriju
categories-parent = Računa se u kategoriju
categories-parent-hint = U statistici svih tvojih projekata { $name } se računa u kategoriju { $parent }.
categories-create = Napravi
categories-hide = Sakrij ovu kategoriju
categories-hide-hint = Njeni troškovi se svim članovima prikazuju u kategoriji { $other }.
categories-delete-title = Izbrisati „{ $name }”?
categories-delete-body = Obuhvaćeni troškovi ({ $count }) vraćaju se u kategoriju { $parent }. Nijedan trošak se ne briše.
categories-delete-body-unknown = Njeni troškovi vraćaju se u kategoriju { $parent }. Nijedan trošak se ne briše.
categories-delete-warning = Kategorija nestaje za sve članove projekta.
categories-summary-created = Napravljene: { $count }
categories-summary-renamed = Preimenovane: { $count }
categories-summary-hidden = Skrivene: { $count }
categories-summary-default = Nema vlastitih kategorija
categories-offline = Kategorijama se može upravljati samo uz vezu. Ponovo se poveži i pokušaj opet.
categories-error-too-many = Projekat ima najviše 20 vlastitih kategorija.
categories-error-full = Ovaj projekat je dostigao ograničenje kategorija.
categories-error-name = Daj kategoriji naziv.
categories-error-missing = Ova kategorija se u međuvremenu promijenila. Zatvori i pokušaj ponovo.
history-category-created = Kategorija napravljena: { $name }
history-category-edited = Kategorija uređena: { $name }
history-category-deleted = Kategorija izbrisana: { $name }
default-shares-title = Zadani udjeli
default-shares-caption = Zadani udjeli pri dodavanju troška
default-shares-less = Jedan udio manje za { $name }
default-shares-more = Jedan udio više za { $name }
default-shares-count =
    { $count ->
        [one] { $count } udio
        [few] { $count } udjela
       *[other] { $count } udjela
    }
charts-project = Projekat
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
charts-paid-even = Tačno moj udio
charts-part-title = Tvoj dio svake kategorije
charts-part-desc = Sivo je šta je grupa potrošila, boja je šta si ti potrošio.
charts-breakdown-title = Raspodjela po kategorijama
charts-breakdown-desc = Dodirni isječak ili red za spisak troškova.
charts-of-total = { $amount } od { $total }
charts-show-all = Prikaži sve ({ $count })
charts-show-less = Prikaži manje
charts-spend-title = Troškovi kroz vrijeme
charts-group-by = Grupiši po
bucket-day = Dan
bucket-week = Sedmica
bucket-month = Mjesec
charts-avg = prosj.
charts-cat-title-day = { $category }, dan po dan
charts-cat-title-week = { $category }, sedmicu po sedmicu
charts-cat-title-month = { $category }, mjesec po mjesec
charts-cat-desc = Odaberi kategoriju i prati je kroz vrijeme.
charts-running-title = Ukupno do sada
charts-running-desc = Od { $date }.
charts-avg-per-day = { $amount } / dan u prosjeku
charts-avg-per-week = { $amount } / sedmica u prosjeku
charts-avg-per-month = { $amount } / mjesec u prosjeku
charts-people-title = Ko je nosio grupu
charts-people-desc = Šta je ko platio, pored onoga što je potrošio.
charts-paid = Plaćeno
charts-fair-share = Pošten udio
charts-you = (ti)
charts-net-more = platio više
charts-net-less = platio manje
charts-balance-title = Tvoje stanje kroz vrijeme
charts-balance-desc = Iznad linije grupa duguje tebi. Ispod nje ti duguješ grupi.
charts-owed = Duguju ti
charts-owe = Duguješ
charts-projects-title = Tvoj udio po projektu
charts-projects-desc = Zbirovi se vode po valuti.
history-empty = Nema događaja
history-by = { $name }
not-found-hint = Ova stranica ne postoji ili je premještena.
payers-title-paid-by = Platio/la
payers-title-sender = Pošiljalac
payers-title-received-by = Primio/la
gain-rule-notice = Od sada onaj ko primi prihod duguje ostalima njihov dio. Stanja u ovoj grupi su se promijenila, a izmirena grupa može ponovo pokazivati dugove: izmiri ih prijenosom.
gain-rule-notice-dismiss = Razumijem
debtors-title-debtors = Duguje
debtors-title-recipients = Primaoci
debtors-title-beneficiaries = Korisnici
debtors-title-for = Za
debtors-title-recipient = Primalac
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
welcome-note = Besplatno. Bez računa. Bez reklama.
welcome-link-title = Jedan link i svi učestvuju.
welcome-link-body = Niko ne mora praviti račun.
welcome-link-account = Račun? Nikad obavezan. Služi da pronađeš svoje projekte na drugom uređaju, pozoveš prijatelje iz aplikacije i podijeliš svoje podatke za plaćanje.
welcome-demo-project = Vikend u Lyonu
welcome-private-title = Niko ne može čitati tvoje račune. Čak ni mi.
welcome-private-body = Imena, iznosi, projekti: sve se šifruje na tvom uređaju. Samo ti imaš ključ.
welcome-private-names = Imena
welcome-private-amounts = Iznosi
welcome-private-projects = Projekti
welcome-scan-title = Fotografiši račun.
welcome-scan-body = Iznos, datum i kategorija popune se sami. Sve se dešava na tvom telefonu. Fotografija se ne čuva.
welcome-eu-title = 100 % evropski
welcome-no-ads = Bez reklama
welcome-no-trackers = Bez praćenja
welcome-step = Korak { $current } od { $total }
welcome-next = Dalje
welcome-skip = Preskoči
welcome-start = Započni
welcome-how-it-works = Kako to tačno radi?

### Help

help-intro = Često pitanje? Dodirni za prikaz odgovora.
help-create-project-q = Kako kreirati projekat?
help-create-project-a = Na početnom ekranu dodirni dugme + pri dnu. Daj projektu naziv, odaberi valutu i gotovo.
help-add-participants-q = Kako dodati učesnike?
help-add-participants-a = Otvori projekat i dodaj učesnike s liste članova. Svaki učesnik može platiti ili dugovati za trošak.
help-share-project-q = Kako podijeliti projekat?
help-share-project-a = Podijeli URL projekta (onaj u adresnoj traci). Svako s linkom može pregledati i uređivati projekat.
help-add-expense-q = Kako dodati trošak?
help-add-expense-a = U projektu dodirni +, unesi iznos, navedi ko je platio i među kime podijeliti. Možeš odabrati i datum različit od današnjeg.
help-types-q = Koja je razlika između troška, prijenosa i prihoda?
help-types-expense = - kupovina koju je obavila jedna osoba i podijelila među više njih.
help-types-transfer = - povrat od jedne osobe drugoj, bez podjele.
help-types-gain = - primljeni novac (povrat, poklon) koji pripada više osoba: ko ga je primio, duguje ostalima njihov dio.
help-gain-filter-q = Gdje da nađem prihod u filterima?
help-gain-filter-a = Prihod koji si ti primio je pod „Šta dugujem“: duguješ ostalima njihov dio. Prihod u kojem imaš svoj dio je pod „Moja plaćanja“.
help-past-date-q = Mogu li datirati trošak u prošlost?
help-past-date-a = Da, polje datuma je slobodno. Vrijeme kreiranja zapisa čuva se zasebno.
help-who-owes-q = Kako Counted računa ko šta duguje?
help-who-owes-a = Counted računa neto stanje svakog učesnika (šta je platio unaprijed minus šta duguje), a zatim predlaže najkraći niz prijenosa koji sve izmiruje.
help-minimal-transfers-q = Zašto je broj predloženih prijenosa minimalan?
help-minimal-transfers-a = Algoritam prvo uparuje stanja koja se tačno poništavaju, a zatim prolazi kroz ostatak od najvećeg povjerioca do najvećeg dužnika. Rezultat: manje prijenosa da se sve izmiri.
help-import-tricount-q = Kako uvesti projekat iz Tricounta?
help-import-tricount-a = Na početnom ekranu dodirni dugme „+” pri dnu, a zatim
help-import-tricount-b = Zalijepi link za dijeljenje Tricounta koji želiš uvesti.
help-import-json-q = Kako uvesti troškove iz druge aplikacije ili tabele?
help-import-json-a = Counted čita JSON datoteku u svom formatu za uvoz, a AI asistent je može napisati iz gotovo bilo čega. Dodirni „+”, zatim „Uvezi projekat” i „Kopiraj upit za AI asistenta” ili odaberi datoteku koju već imaš.
help-encryption-q = Jesu li moji podaci šifrovani?
help-encryption-a = Da. Counted kombinuje dvije garancije:
help-encryption-e2ee-term = Šifrovanje s kraja na kraj
help-encryption-e2ee-def = - sve između tebe i servera putuje šifrovano.
help-encryption-zero-term = Nulti pristup
help-encryption-zero-def = - podatke šifruješ prije slanja, a server pohranjuje samo šifrovani tekst. Nemamo ga kako pročitati.
help-encryption-see = Za detalje pogledaj
help-forgot-password-q = Šta ako zaboravim lozinku?
help-forgot-password-warning = Niko je ne može povratiti umjesto tebe.
help-forgot-password-a = Tvoja lozinka štiti tvoje ključeve za šifrovanje i nikad nam se ne šalje: niko - ni mi - ne može dešifrovati tvoje projekte umjesto tebe. Čuvaj je na sigurnom, idealno u upravitelju lozinki.
help-forgot-password-recovery = Ključem za oporavak iz Postavki biraš novu lozinku i vraćaš sve. Bez ključa za oporavak zaboravljena lozinka briše tvoje postavke, podatke za plaćanje i kodove prijatelja.
help-archive-delete-q = Kako arhivirati ili obrisati projekat?
help-archive-delete-a = Na ekranu projekta otvori meni i odaberi
help-archive-delete-b = da ga sakriješ, a zadržiš. Projekat se trajno briše kad ga napusti posljednji član.
help-delete-account-q = Kako obrisati račun?
help-delete-account-a = Otvori Postavke i koristi „Obriši moj račun”. Trenutno je i ne može se poništiti.
help-contact = Još pitanja? Piši nam na

# Receipt scanning (mobile only)
expense-scan = Skeniraj račun
scan-in-progress = Čitanje računa…
scan-error-capture = Fotografija nije uspjela. Pokušaj ponovo ili unesi trošak ručno.
scan-error-unreadable = Ništa čitljivo na tom računu. Unesi trošak ručno.
scan-check-amount = Provjeri ukupan iznos - nije bio jasno odštampan.
scan-take-photo = Snimi fotografiju
scan-choose-photo = Odaberi fotografiju
expense-converted-from = Plaćeno { $amount } { $from } · 1 { $from } = { $rate } { $to }
project-currency = Valuta
project-currency-locked = Valuta se određuje pri kreiranju projekta.
currency-search = Pretraži valutu

update-required-title = Potrebno ažuriranje
update-required-body = Ova verzija Counteda prestara je za komunikaciju sa serverom. Ažuriraj je da nastaviš koristiti aplikaciju.
update-required-button = Ažuriraj

notifications-label = Obavještenja
notifications-title = Obavještenja
notifications-empty = Ništa novo
notifications-reminder = Duguješ { $amount } u { $project }

friends-title = Prijatelji
friends-signedout-title = Pozovi prijatelje bez linka
friends-add-title = Dodaj prijatelja
friends-add-from-project = Dodaj kao prijatelja
friends-status-friend = Prijatelji
friends-status-sent = Poslano
friends-request-sent = Zahtjev poslan
friends-no-account-key = Prijavi se ponovo za upravljanje prijateljima na ovom uređaju.
friends-incoming-title = Zahtjevi
friends-accept = Prihvati
friends-decline = Odbij
friends-list-title = Moji prijatelji
friends-remove = Ukloni
friends-remove-confirm-title = Ukloni prijatelja
friends-remove-confirm-message = { $email } više neće biti među tvojim prijateljima, a ni ti među njegovima. Bilo ko od vas može kasnije poslati novi zahtjev.
friends-no-key = Još nije spremno
friends-key-mismatch = Server je za tvoj račun poslao javni ključ koji se ne podudara s tvojim privatnim ključem. Tvoj sigurnosni kod je skriven, a pozivnice su isključene na ovom uređaju: neko možda dira server.
keypair-mismatch = Ključevi koje je server poslao za tvoj račun ne odgovaraju onima na ovom uređaju. Pozivnice i promjene ključa su ovdje isključene dok se ne poklope: neko možda manipuliše serverom.
friends-outgoing-title = Poslano
friends-notify = Javi porukom
friends-notify-message = Prelazim na Counted za naše zajedničke troškove. Besplatna registracija na https://counted.fr s adresom { $email }: tamo čeka moj zahtjev za prijateljstvo.
friends-notify-copied = Poruka kopirana
friends-notify-copy-failed = Poruku nije moguće kopirati
guests-hint-later = Kasnije
invite-friends-title = Pozovi prijatelje
invite-friends-hint = Ključ projekta šifruje se za svakog prijatelja na ovom uređaju. Server ga nikad ne vidi.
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
participants-others = Ostali učesnici
participants-removed = Uklonjeni
participant-restore = Vrati
participants-duplicate = „{ $name }” je već na listi.
participants-input-label = Dodaj prijatelja ili upiši ime
participants-input-placeholder = Prijatelj ili bilo koje ime
participants-suggest-friend = Prijatelj · pridružuje se kao „{ $name }”, dobija pozivnicu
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
participants-rename-save = Sačuvaj ime
participants-rename-hint = Ime koje svi vide u ovom projektu. Pozivnica i dalje ide na { $email }.
participants-invited-badge = Pozvan
participants-invited-sub = { $email } · još nije prihvaćeno
participants-invited-pending = Pozivnica još nije prihvaćena
participants-unlinked = Nije povezano s računom
add-project-create-invite = Kreiraj i pozovi: { $count }
edit-project-save-invite = Sačuvaj i pozovi: { $count }
edit-project-you-are = U ovom projektu ti si { $name }
edit-project-no-identity = Još nisi odabrao/la ko si
edit-project-switch = Promijeni
edit-project-choose = Odaberi
invite-failed = Ove pozivnice nije bilo moguće poslati: { $emails }
invite-waiting = Ovi prijatelji moraju jednom otvoriti Counted prije nego što mogu biti pozvani: { $emails }
key-offer-title = Otvoriti { $name }?
key-offer-body = Stigao ti je novi pristup ovom projektu. Prihvati ga ako dolazi od osobe koju poznaješ.
key-offer-use = Otvori
invite-again = Pozovi ponovo
friend-picker-title = Dodaj prijatelje
user-selection-invited-hint = { $email } te pozvao/la u „{ $project }”.
user-selection-suggested = Predloženo
user-selection-suggested-sub = { $email } te dodao/la pod ovim imenom
user-selection-confirm-as = Ja sam { $name }
user-selection-missing = Tvog imena nema? Zamoli učesnika da te doda u postavkama projekta.

## Ponavljajući troškovi

repeat-label = Ponavljaj
repeat-none = Ne ponavlja se
repeat-weekly = Svake sedmice
repeat-biweekly = Svake 2 sedmice
repeat-monthly = Svakog mjeseca
repeat-quarterly = Svaka 3 mjeseca
repeat-yearly = Svake godine
repeat-every-weeks = Svakih { $count } sed.
repeat-every-months = Svakih { $count } mj.
repeat-every-years = Svakih { $count } god.
repeat-custom = Prilagođeno…
repeat-every = Svakih
repeat-unit-weeks = sed.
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
repeat-foreign = Ponavlja se kao { $amount } { $currency }, jednom preračunato po današnjem kursu. Dobit ćeš upozorenje ako se kurs promijeni za više od 5 %.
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
recurring-rate-badge = Kurs promijenjen za { $percent } %
recurring-empty = Još se ništa ne ponavlja. Odaberi „Ponavljaj” kad dodaješ trošak: kirija, pretplate, računi.
recurring-next-ones = Sljedeći
recurring-added-so-far = Dosad dodano
recurring-set-up-by = Postavio/la
recurring-pause = Pauziraj
recurring-resume = Nastavi
recurring-stop = Prekini ponavljanje
recurring-stop-title = Prekinuti „{ $name }”?
recurring-stop-message = Više se neće ponavljati. Već dodani troškovi ostaju.
recurring-resume-title = Nastaviti „{ $name }”?
recurring-resume-message = Sljedeći { $date }. Datumi propušteni tokom pauze neće se dodati.
recurring-edit-title = Uredi ponavljajući trošak
recurring-edit-banner = Promjene važe od { $date }. Već dodani troškovi ostaju kakvi jesu.
recurring-next-on-label = Sljedeći
recurring-next-too-early = Sljedeći datum mora biti nakon zadnjeg već dodanog troška.
recurring-use-stop = Za završetak koristi „Prekini ponavljanje” na ponavljajućem trošku.
recurring-drift = Kurs { $currency } promijenio se za { $percent } % od postavljanja. Svaki se i dalje dodaje kao { $amount } { $project_currency } (1 { $currency } = { $rate }). Po današnjem kursu bilo bi { $today_amount } { $project_currency }.
recurring-use-rate = Koristi današnji kurs
recurring-keep = Zadrži { $amount } { $currency }
recurring-added = Dodani ponavljajući troškovi: { $count }
recurring-blocks-removal = { $name } se još ne može ukloniti: dio je { $rules }. Skloni { $name } iz njih ili ih prekini pa ponovo sačuvaj.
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
category-parts-too-much = Kategorije zajedno dostižu ili premašuju cijeli iznos.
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
wallet-paid-with = Plaćeno sa
wallet-archive = Arhiviraj
wallets-offline = Za upravljanje karticama i računima potrebna je veza. Ponovo se poveži i pokušaj opet.
wallets-error-name = Daj naziv.
wallets-error-missing = Ovo se u međuvremenu promijenilo. Zatvori i pokušaj ponovo.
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
apply-rule-failed = Trošak je sačuvan, ali ponavljajući trošak nije promijenjen.
occurrence-delete-message = „{ $name }” od { $date } bit će trajno izbrisan. Ponavljanje se nastavlja i ovaj se datum neće vratiti.
occurrence-delete-one = Izbriši samo ovaj
occurrence-delete-stop = Izbriši i prekini ponavljanje
error-recurring-clock = Sat ovog uređaja žuri. Provjeri datum i vrijeme.
error-recurring-not-found = Ovaj ponavljajući trošak više ne postoji.
error-recurring-stale = Neko je u međuvremenu promijenio ovaj ponavljajući trošak. Ponovo je učitan: provjeri ga i ponovo sačuvaj.
error-too-many-recurring = Ovaj projekat već ima 50 ponavljajućih troškova. Prekini jedan koji ti više ne treba da bi dodao novi.
error-user-in-recurring = Ovaj učesnik je dio ponavljajućeg troška. Prvo ga skloni iz njega ili prekini trošak.

home-owed-to-you = Duguju ti
home-you-owe = Duguješ
home-details-show = Prikaži detalje
home-details-hide = Sakrij detalje
home-all-settled = Sve je izmireno
home-pay = Plati
home-remind = Podsjeti
home-remind-message = Mali podsjetnik: u { $project } još ima neizmirenih povrata.
home-remind-sent = Podsjetnik poslan
home-row-owed = duguju ti
home-row-owe = duguješ
home-row-settled = Izmireno
home-row-quits = Kod tebe izmireno
home-row-pending =
    { $count ->
        [one] { $count } uplata na čekanju
        [few] { $count } uplate na čekanju
       *[other] { $count } uplata na čekanju
    }
home-totals-partial = Bez projekata bez kursa
error-account-key-changed = Ključ tvog računa promijenjen je na drugom uređaju. Ponovo se prijavi da nastaviš.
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
error-rotation-incomplete = Tvoj račun se u međuvremenu promijenio. Pokušaj ponovo.
error-key-lifecycle-unavailable = Još nije dostupno: prvo svi trebaju najnoviju verziju aplikacije.
compromised-title = Promijeni lozinku i ključeve
compromised-body = Tvoja lozinka i ključevi računa bit će zamijenjeni, a svi ostali uređaji odjavljeni. Tvoji prijatelji vidjet će da se tvoj sigurnosni kod promijenio: ponovo ga uporedite.
compromised-switch = Moja lozinka je možda otkrivena
compromised-switch-hint = Zamjenjuje i ključeve tvog računa.
compromised-recovery-note = Dobit ćeš novi ključ za oporavak.
compromised-submit = Zamijeni lozinku i ključeve
compromised-done = Lozinka i ključevi računa su zamijenjeni. Zamoli prijatelje da uporede tvoj novi sigurnosni kod.
friends-code-matches = Kod se podudara
friends-code-trusted = Kod potvrđen.
settings-recovery-key = Ključ za oporavak
settings-recovery-key-pending = Novi ključ ga zamjenjuje { $when }. Nisi bio ti? Otkaži trenutnim ključem.
settings-recovery-key-pending-new = Tvoj novi ključ važi od { $when }.
recovery-key-cancel-replacement = Otkaži novi ključ
recovery-key-title = Tvoj ključ za oporavak
recovery-key-body = Zapiši ga ili sačuvaj tamo gdje samo ti možeš doći. Counted ga ne može ponovo prikazati niti vratiti umjesto tebe.
recovery-key-copy = Kopiraj
recovery-key-copied = Kopirano
recovery-key-save = Sačuvaj kao datoteku
recovery-key-print = Štampaj
recovery-key-next = Nastavi
recovery-key-confirm-last = Da provjeriš je li ključ ispravno kopiran, upiši njegova posljednja 4 znaka.
recovery-key-confirm-mismatch = Znakovi se ne podudaraju. Provjeri ih i pokušaj ponovo.
recovery-key-password-body = Upiši lozinku da sačuvaš ključ na račun.
recovery-key-submit = Sačuvaj ključ
recovery-key-done = Ključ za oporavak sačuvan.
recovery-key-replacement-done = Novi ključ sačuvan. Zamjenjuje trenutni za 72 sata; do tada trenutni još radi.
recovery-key-field = Ključ za oporavak
recovery-key-file-intro = Ključ za oporavak za Counted
recovery-key-cancel-done = Novi ključ je otkazan.
recovery-check-body = Upiši ili zalijepi svoj ključ za oporavak jednom.
recovery-check-open-file = Otvori datoteku
recovery-check-done = Gotovo
compromised-new-key = Sačuvaj novi ključ za oporavak sada: zamjenjuje stari.
pending-reset-title = Zatraženo ponovno postavljanje
pending-reset-body = Stupa na snagu { $when }. Nisi bio ti? Otkaži svojom lozinkom.
pending-reset-cancel = Otkaži ponovno postavljanje
pending-reset-cancelled = Ponovno postavljanje je otkazano.
undelivered-notice-title = Sigurnosni e-mail nije poslan
undelivered-password-changed = Tvoja lozinka je promijenjena
undelivered-recovery-key-set = Ključ za oporavak napravljen
undelivered-recovery-key-replacement = Zatražen novi ključ za oporavak
undelivered-reset-requested = Zatraženo ponovno postavljanje računa
undelivered-reset-cancelled = Ponovno postavljanje otkazano
undelivered-account-recovered = Račun vraćen
undelivered-reset-undone = Račun vraćen u prethodno stanje
undelivered-account-disabled = Račun deaktiviran
login-forgot = Zaboravljena lozinka?
forgot-title = Zaboravljena lozinka
forgot-body = Upiši svoju e-poštu. Ako ima račun, šaljemo link za odabir nove lozinke.
forgot-submit = Pošalji link
forgot-sent = Ako ova adresa ima račun, link je na putu. Ističe za 24 sata.
reset-title = Vrati svoj račun
reset-with-key-body = Upiši ključ za oporavak i novu lozinku: sve se vraća kako je bilo.
reset-submit-key = Vrati moj račun
reset-no-key = Nemam ključ za oporavak
reset-without-key-title = Ponovo postavi bez ključa za oporavak
reset-without-key-body = Tvoj račun počinje ispočetka s novom lozinkom za 72 sata. Projekti se vraćaju s tvojih uređaja i linkova za dijeljenje; postavke, podaci za plaćanje i kodovi prijatelja ne. Do tada trenutna lozinka radi i može otkazati ponovno postavljanje.
reset-name = Tvoje ime
reset-submit-request = Ponovo postavi moj račun
reset-requested = Gotovo. Nova lozinka radi od { $when }. Do tada trenutna lozinka radi i može to otkazati.
reset-pending-already = Ponovno postavljanje već čeka do { $when }. Novi zahtjev pokreće 72 sata ispočetka.
recovered-done = Račun je vraćen. Ostali uređaji su odjavljeni.
session-ended = Odjavljen si. Prijavi se ponovo: tvoji projekti su i dalje ovdje.
login-reset-undoable = Ovu lozinku je u posljednjih 30 dana zamijenilo ponovno postavljanje. Ako ga nisi tražio, poništi ga: račun se vraća kakav je bio.
login-undo-reset = Poništi ponovno postavljanje
reset-undone = Ponovno postavljanje je poništeno. Račun je kao prije.
error-reset-pending = Nova lozinka radi kad ponovno postavljanje stupi na snagu, 72 sata nakon zahtjeva.
error-reset-blocks-key-change = Ponovno postavljanje ovog računa je na čekanju. Ova promjena ponovo radi kada ono stupi na snagu ili bude otkazano.
error-account-disabled = Ovaj račun je izbrisan ubrzo nakon ponovnog postavljanja i čeka brisanje. Prethodna lozinka još može poništiti ponovno postavljanje.
error-deletion-held = Reset ili promjena ključa je na čekanju. Da obrišeš sada, unesi ključ za oporavak koji si imao prije toga.
error-recovery-key-invalid = Ovaj ključ za oporavak ne otvara ovaj račun.
error-recovery-key-held = Ovaj novi ključ još nije aktivan.
error-project-key-required = Ovaj projekat treba svoj ključ. Ponovo ga otvori putem linka za dijeljenje.
names-or = { $first } ili { $last }
participants-admin-badge = Admin
edit-project-succession = Ako u projektu ne ostane nijedan admin, ulogu preuzima osoba s računom koja je najduže u projektu.
member-sheet-account = Član s računom
member-actions = Radnje: { $name }
member-make-admin = Dodijeli ulogu admina
member-make-admin-hint = Dobija mogućnost promjene ključa projekta i uklanjanja članova.
member-made-admin = { $name } sada ima ulogu admina.
group-security = Sigurnost projekta
group-security-admin = Sigurnost projekta · imaš ulogu admina
group-rotate = Promijeni ključ projekta
group-rotate-hint = Ako je link projekta procurio: oni koji imaju stari link gube pristup projektu.
group-remove = Ukloni nekoga iz projekta
group-remove-hint = Oduzima pristup i istovremeno mijenja ključ.
group-admins-only = Samo za admine.
group-admins-only-account = Samo za admine, koji imaju račun.
group-ask-admin = Pitaj admina projekta: { $names }.
group-ask-admins = Pitaj admine projekta: { $names }.
group-ask-an-admin = Pitaj nekog od admina projekta.
group-with-account = S računom
group-free = Besplatno
group-sign-in-hint = Admin projekta ({ $names }) ti zatim može dodijeliti ulogu.
group-sign-in-hint-any = Admin projekta ti zatim može dodijeliti ulogu.
group-no-admin = Ovaj projekat nema admina, pa se njegov ključ ne može promijeniti.
group-hide = Sakrij nekoga
group-hide-hint = Skriva osobu sa spiskova bez oduzimanja pristupa: link i ključ i dalje rade.
group-recreate-hint = Ovaj projekat nema admina. Da nekoga ukloniš, napravi novi projekat.
group-recreate = Napravi novi projekat
group-no-admin-yet = Ovaj projekat još nema admina.
group-creator-hint = Samo ti možeš postati admin ovog projekta, ako kreiraš račun.
group-creator-elsewhere-hint = Samo osoba koja je napravila projekat može postati njegov admin, ako kreira račun. U suprotnom, napravi novi projekat da nekoga ukloniš.
member-revoke-admin = Oduzmi ulogu admina
member-revoke-admin-hint = Više neće moći mijenjati ključ projekta ni uklanjati članove.
member-revoked-admin = { $name } više nema ulogu admina.
member-step-down = Prestani biti admin
member-step-down-hint = Više nećeš moći mijenjati ključ projekta ni uklanjati članove.
member-stepped-down = Više nemaš ulogu admina.
member-remove = Ukloni iz projekta
member-remove-hint = Mijenja ključ projekta: { $name } više neće moći čitati ništa novo.
member-hide = Sakrij sa spiskova
error-user-not-admin = Ovaj član nije admin.
error-creator-proof-invalid = Ovaj uređaj nije napravio ovaj projekat.
error-project-has-admin = Ovaj projekat već ima admina.
error-stale-rev = Ovo je u međuvremenu promijenjeno na drugom uređaju. Pokušaj ponovo.
error-rev-required = Za čuvanje ove promjene potrebna je novija verzija aplikacije. Ažuriraj aplikaciju.
participants-reloaded = Neko je u međuvremenu promijenio učesnike. Ponovo su učitani: provjeri ih i ponovo sačuvaj.
participants-reload-unreadable = Neke učesnike nije moguće pročitati na ovom uređaju, pa promjene učesnika nisu sačuvane. Ponovo otvori projekat.
error-not-project-admin = To mogu uraditi samo admini projekta.
error-user-not-claimed = Ova osoba nema račun, pa ne može biti admin.
error-project-key-rotated = Ključ projekta je promijenjen. Zatraži novi link od člana.
error-project-rotating = Ključ projekta se upravo mijenja. Pokušaj ponovo za trenutak.
error-rotation-expired = Promjena ključa je trajala predugo i otkazana je. Počni ispočetka.
error-rotation-rows-changed = Projekat se promijenio tokom promjene ključa. Počni ispočetka.
project-rotated-title = Više nemaš pristup ovom projektu
project-rotated-body = Ključ ovog projekta je promijenjen. Zatraži novi link od admina projekta.
store-locked-title = Tvoji sačuvani podaci su zaključani
store-locked-body = Counted nije mogao otvoriti podatke sačuvane na ovom telefonu. Otključaj telefon pa pokušaj ponovo.
store-lost-title = Ovaj telefon je izgubio ključ svojih podataka
store-lost-body = Counted više ne može otvoriti podatke sačuvane na ovom telefonu. Resetuj ga da kreneš ispočetka: projekti sačuvani na tvom računu vraćaju se kad se prijaviš.
store-retry = Pokušaj ponovo
store-reset = Resetuj ovaj telefon
store-reset-warning = Projekti koji nisu sačuvani na računu bit će zauvijek izgubljeni.
store-reset-confirm = Resetuj i izgubi ih
store-memory-title = Ovaj telefon ne može zaštititi tvoje podatke
store-memory-body = Counted ništa ne sprema na njega. Prijavi se svaki put kad otvoriš aplikaciju i tvoji projekti su tu.
set-aside-title = Pronađeni projekti koji nedostaju: { $count }
set-aside-delete-title = Izbrisati ove projekte?
set-aside-delete-message = Ovaj uređaj će ih trajno izgubiti.
project-rotated-open-link = Otvori link
rotation-remove-title = Ukloniti { $name } iz projekta?
rotation-rotate-title = Promijeniti ključ projekta?
rotation-remove-body = Uklanjanje člana znači pravljenje novog ključa. Novi link trebat će podijeliti s osobama bez računa.
rotation-rotate-body = Ko ima stari link, gubi pristup projektu. Novi link trebat će podijeliti s osobama bez računa.
rotation-boxed =
    { $count ->
        [0] Nijedan drugi član neće automatski dobiti ključ
        [one] Ključ će automatski dobiti { $count } član
        [few] Ključ će automatski dobiti { $count } člana
       *[other] Ključ će automatski dobiti { $count } članova
    }
rotation-by-link-title = Osobe kojima ćeš morati poslati novi link
rotation-by-link-hint = Te osobe nemaju račun. Poslat ćeš im link odmah nakon toga.
rotation-names-and = { $first } i { $last }
rotation-names-and-others = { $names } i još { $count }
rotation-confirm-remove = Ukloni i promijeni ključ
rotation-confirm-rotate = Promijeni ključ
claims-reset = Poništi ko je ko
claims-reset-title = Poništiti ko je ko?
claims-reset-body = Svaki član ponovo potvrđuje svog učesnika.
claims-reset-first = Prvo poništi ko je ko
claims-unsynced = Čeka se sinhronizacija
claims-readable = Ko je ko ponovo je čitljivo
rotation-sealed =
    { $count ->
        [one] { $shown } stavka ponovo šifrovana
        [few] { $shown } stavke ponovo šifrovane
       *[other] { $shown } stavki ponovo šifrovano
    }
rotation-done-title = Novi ključ važi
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
        [0] Novi link projekta
        [one] Novi link za slanje · { $count } osoba bez računa
        [few] Novi link za slanje · { $count } osobe bez računa
       *[other] Novi link za slanje · { $count } osoba bez računa
    }
rotation-link-renewed = Link je uspješno obnovljen.
security-securing = Osiguravanje…
login-securing-finish = Završi na korištenom uređaju.
login-securing-recovery = Koristi ključ za oporavak
login-securing-reset = Resetuj lozinku
security-recovery-check = Za provjeru
fault-title = Problem sa serverom
fault-waiting = Čekanje
fault-ask-link = Zatraži link
fault-replace-keys = Zamijeni ključeve
fault-ask-message = Možeš li mi ponovo poslati link za „{ $name }”?
fault-to-redo = Treba ponoviti
fault-redo-remove = Ukloni: { $name }
manifest-key-change = Ključ se mijenja
manifest-member-check = Čeka se član
history-key-changed = Ključ projekta promijenjen
history-member-removed = { $name } više nije dio projekta
history-claim-converted = Veza s računom ažurirana: { $name }
project-rotated-row-hint = Ključ je promijenjen. Zatraži novi link.

## Settings and Friends redesign (docs/plans/friends-settings-redesign.md)
settings-group-sharing = Dijeljenje
settings-group-help = Pomoć i informacije
settings-recovery-key-created = Napravljen
settings-recovery-key-missing = Treba napraviti
settings-recovery-key-replacing = Zamjena na čekanju
settings-password = Lozinka
settings-recovery-key-footnote = Bez ključa za oporavak zaboravljena lozinka briše tvoje postavke, podatke za plaćanje i kodove prijatelja.
erase-device-row = Izbriši ovaj uređaj
erase-device-row-hint = Odjavljuje te i briše podatke sačuvane na ovom uređaju.
account-delete-hint = Odmah i trajno.
settings-open-source = Otvoreni kod, AGPL-3.0
settings-upsell-short = Bez računa tvoji projekti ostaju na ovom uređaju. S računom te prate svuda, šifrovani.
settings-locked-group = S računom
settings-locked-payment-short = Vide ga oni koji ti duguju
payment-methods-title = Načini plaćanja
payment-methods-row-hint = Dijeljeno s prijateljima
payment-methods-intro = Dijeljeno s prijateljima. Šifrovano tvojim računom.
payment-methods-footnote = Način plaćanja se dijeli (najviše 20) s članovima tvojih projekata na kartici Izmirenje.
payment-method-shared-pill = Dijeljeno
payment-method-share-groups = Dijeli u svojim grupama
payment-method-label-optional = Naziv (neobavezno)
payment-method-delete-confirm-title = Izbrisati ovaj način plaćanja?
payment-method-delete-confirm-message = { $name } se više neće prikazivati u tvojim projektima.
payment-methods-empty-title = Nema načina plaćanja
payment-methods-empty-body = Dodaj svoj IBAN ili aplikaciju za plaćanje: vidjet će ga oni koji ti duguju.
payment-method-masked = { $kind } koji završava na { $last }
friends-to-check = Za provjeru
friends-code-changed-row = Njegov kod se promijenio
friends-own-code = Tvoj sigurnosni kod
friends-own-code-hint = Tvoji prijatelji vide ovaj kod kad otvore tvoju stranicu. Ako je i kod njih isti, zaista pozivaju tebe.
friends-received = Primljeno
friends-received-on = Primljeno { $date }
friends-pending = Na čekanju
friends-from-project = Iz projekta
friends-accept-label = Prihvati zahtjev od { $email }
friends-decline-label = Odbij zahtjev od { $email }
friends-send = Pošalji
friends-sent-hint = Još nema račun? Javi joj: poruka je poziva da se registruje s ovom adresom.
friends-add-shares = Ova osoba će vidjeti tvoje ime i adresu: { $name }, { $email }
friends-shared-projects = Zajednički projekti
friends-shared-count = { $count ->
    [one] { $count } zajednički projekat
    [few] { $count } zajednička projekta
   *[other] { $count } zajedničkih projekata
}
friends-shared-all = Prikaži sve
friends-name-pending = Još nema imena
settings-name-title = Tvoje ime
name-shared-hint = Prijatelji vide ovo ime
name-not-shown = Ovo ime se ne može prikazati. Promijeni ga.
friends-mail-checkbox = Pošalji i pozivnicu e-mailom
friends-mail-helper = E-pošta nije end-to-end šifrirana i obrađivat će je naš pružatelj usluge. Tvoja adresa bit će navedena u poslanoj poruci.
friends-mail-learn-more = Saznaj više
friends-sent-mail-hint = Counted šalje e-mail na ovu adresu, osim ako je nedavno dobila pozivnicu ili se odjavila.
friends-sent-private-hint = Ništa nije napustilo šifrovanje.
friends-add-another = Dodaj još nekoga
unsubscribe-title = Pozivnice e-mailom
unsubscribe-body = Zaustaviti sve pozivnice e-mailom od Counted na ovu adresu? Prijatelji te i dalje mogu pozvati u aplikaciji.
unsubscribe-kept = Kako bi se ovaj izbor poštovao, Counted čuva otisak adrese, nikada samu adresu.
unsubscribe-confirm = Nikad mi ne šalji pozivnice e-mailom
unsubscribe-done = Gotovo. Counted više neće slati pozivnice e-mailom na ovu adresu.
friends-their-code = Njegov sigurnosni kod
friends-code-compare-hint = Pročitajte ga zajedno. Mora vidjeti isti kod na vrhu svoje stranice Prijatelji.
friends-no-key-hint = Još nije spremno: njegov ključ se pravi kad sljedeći put otvori Counted. Do tada ga ne možeš pozvati.
friends-remove-row = Ukloni iz mojih prijatelja
friends-new-code = Novi kod
friends-key-changed-hint-short = Provjerite ovaj kod zajedno, izvan ove aplikacije. Do tada su pozivnice s njim blokirane.
friends-kem-changed-title = Njegov ključ je zamijenjen
friends-kem-changed-body = Postkvantni dio njegovog ključa se promijenio, ali njegov kod nije. Zaštita računa mijenja oboje, pa je neko možda podmetnuo ovaj ključ. Pozivnice s njim ostaju blokirane.
friends-kem-changed-hint = Možeš ga ukloniti, pa poslati novi zahtjev: njegov ključ će ponovo biti zakačen.
friends-key-unsigned-body = Njegovi ključevi ne odgovaraju njegovom kodu. Pozivnice s njim ostaju blokirane.
friends-compare-again = Uporedi ponovo
friends-verified = Provjereno
friends-verified-hint = Svaka promjena ključa traži da ponovo uporediš.
friends-qr = QR kod
friends-qr-scan = Skeniraj njihov QR
friends-qr-match = Kodovi se poklapaju
friends-qr-mark = Označi provjerenim
friends-qr-mismatch = Kodovi se razlikuju
friends-qr-none = Kod nije pronađen
friends-pending-sheet = Zahtjev poslan, na čekanju.
friends-withdraw-row = Otkaži zahtjev
friends-empty-title = Još nema prijatelja
friends-empty-body = Dodaj nekoga e-mailom, pa ga pozovi u projekat bez dijeljenja linka.
friends-requests-empty-title = Nema zahtjeva
friends-requests-empty-body = Ovdje se prikazuju zahtjevi koje primaš i šalješ.
friends-code-hidden = Tvoj kod je sakriven.
friends-code-hidden-body = Ključ poslan za tvoj račun ne odgovara ovom uređaju. Pozivnice su ovdje isključene.

### Link preview

share-preview-title = Naši troškovi na Countedu
share-preview-description = Otvori link da vidiš troškove i ko koliko duguje. Bez računa, šifrirano na tvom uređaju.

### Currency names

currency-EUR = Euro
currency-AED = Dirham Ujedinjenih Arapskih Emirata
currency-AFN = Afganistanski afgan
currency-ALL = Albanski lek
currency-AMD = Armenski dram
currency-AOA = Angolska kvanza
currency-ARS = Argentinski pezos
currency-AUD = Australijski dolar
currency-AWG = Arubanski florin
currency-AZN = Azerbejdžanski manat
currency-BAM = Bosanskohercegovačka konvertibilna marka
currency-BBD = Barbadoski dolar
currency-BDT = Bangladeška taka
currency-BHD = Bahreinski dinar
currency-BIF = Burundski franak
currency-BMD = Bermudski dolar
currency-BND = Brunejski dolar
currency-BOB = Bolivijski boliviano
currency-BRL = Brazilski real
currency-BSD = Bahamski dolar
currency-BTN = Butanski ngultrum
currency-BWP = Bocvanska pula
currency-BYN = Bjeloruska rublja
currency-BZD = Belizeanski dolar
currency-CAD = Kanadski dolar
currency-CDF = Kongoanski franak
currency-CHF = Švicarski franak
currency-CLP = Čileanski pezos
currency-CNY = Kineski juan
currency-COP = Kolumbijski pezos
currency-CRC = Kostarikanski kolon
currency-CUP = Kubanski pezos
currency-CVE = Zelenortski eskudo
currency-CZK = Češka kruna
currency-DJF = Džibutski franak
currency-DKK = Danska kruna
currency-DOP = Dominikanski pezos
currency-DZD = Alžirski dinar
currency-EGP = Egipatska funta
currency-ERN = Eritrejska nakfa
currency-ETB = Etiopski bir
currency-FJD = Fidžijski dolar
currency-FKP = Folklandska funta
currency-GBP = Britanska funta
currency-GEL = Gruzijski lari
currency-GHS = Ganski cedi
currency-GIP = Gibraltarska funta
currency-GMD = Gambijski dalasi
currency-GNF = Gvinejski franak
currency-GTQ = Gvatemalski kecal
currency-GYD = Gvajanski dolar
currency-HKD = Honkonški dolar
currency-HNL = Honduraška lempira
currency-HTG = Haićanski gurd
currency-HUF = Mađarska forinta
currency-IDR = Indonežanska rupija
currency-ILS = Izraelski novi šekel
currency-INR = Indijska rupija
currency-IQD = Irački dinar
currency-IRR = Iranski rijal
currency-ISK = Islandska kruna
currency-JMD = Jamajčanski dolar
currency-JOD = Jordanski dinar
currency-JPY = Japanski jen
currency-KES = Kenijski šiling
currency-KGS = Kirgistanski som
currency-KHR = Kambodžanski rijel
currency-KMF = Komorski franak
currency-KPW = Sjevernokorejski von
currency-KRW = Južnokorejski von
currency-KWD = Kuvajtski dinar
currency-KYD = Kajmanski dolar
currency-KZT = Kazahstanski tenge
currency-LAK = Laoski kip
currency-LBP = Libanska funta
currency-LKR = Šrilankanska rupija
currency-LRD = Liberijski dolar
currency-LSL = Lesotski loti
currency-LYD = Libijski dinar
currency-MAD = Marokanski dirham
currency-MDL = Moldavski lej
currency-MGA = Malagaški arijari
currency-MKD = Makedonski denar
currency-MMK = Mijanmarski kjat
currency-MNT = Mongolski tugrik
currency-MOP = Makaonska pataka
currency-MRU = Mauritanijska ugvija
currency-MUR = Mauricijska rupija
currency-MVR = Maldivska rufija
currency-MWK = Malavijska kvača
currency-MXN = Meksički pezos
currency-MYR = Malezijski ringit
currency-MZN = Mozambijski metikal
currency-NAD = Namibijski dolar
currency-NGN = Nigerijska naira
currency-NIO = Nikaragvanska kordoba
currency-NOK = Norveška kruna
currency-NPR = Nepalska rupija
currency-NZD = Novozelandski dolar
currency-OMR = Omanski rijal
currency-PAB = Panamska balboa
currency-PEN = Peruanski sol
currency-PGK = Kina Papue Nove Gvineje
currency-PHP = Filipinski pezos
currency-PKR = Pakistanska rupija
currency-PLN = Poljski zlot
currency-PYG = Paragvajski gvarani
currency-QAR = Katarski rijal
currency-RON = Rumunski lej
currency-RSD = Srpski dinar
currency-RUB = Ruska rublja
currency-RWF = Ruandski franak
currency-SAR = Saudijski rijal
currency-SBD = Solomonski dolar
currency-SCR = Sejšelska rupija
currency-SDG = Sudanska funta
currency-SEK = Švedska kruna
currency-SGD = Singapurski dolar
currency-SHP = Svetohelenska funta
currency-SLE = Sijeraleonski leone
currency-SOS = Somalski šiling
currency-SRD = Surinamski dolar
currency-SSP = Južnosudanska funta
currency-STN = Dobra Sao Toma i Principa
currency-SVC = Salvadorski kolon
currency-SYP = Sirijska funta
currency-SZL = Svazilendski lilangeni
currency-THB = Tajlandski baht
currency-TJS = Tadžikistanski somoni
currency-TMT = Turkmenistanski manat
currency-TND = Tuniški dinar
currency-TOP = Tonganska panga
currency-TRY = Turska lira
currency-TTD = Trinidadtobaški dolar
currency-TWD = Novi tajvanski dolar
currency-TZS = Tanzanijski šiling
currency-UAH = Ukrajinska hrivnja
currency-UGX = Ugandski šiling
currency-USD = Američki dolar
currency-UYU = Urugvajski pezos
currency-UZS = Uzbekistanski som
currency-VES = Venecuelanski bolivar
currency-VND = Vijetnamski dong
currency-VUV = Vanuatski vatu
currency-WST = Samoanska tala
currency-XAF = Centralnoafrički franak (CFA)
currency-XCD = Istočnokaripski dolar
currency-XCG = Caribbean Guilder
currency-XOF = Zapadnoafrički franak (CFA)
currency-XPF = Franak (CFP)
currency-YER = Jemenski rijal
currency-ZAR = Južnoafrički rand
currency-ZMW = Zambijska kvača
currency-ZWG = Zimbabwe Gold
badges-title = Moje značke
badges-row-count = { $earned } od { $total }
badges-collection = Moja kolekcija
badges-family-discovery = Otkrivanje
badges-family-security = Sigurnost
badges-family-together = Zajedno
badges-family-personal = Moji troškovi
badges-show = Prikaži značke
badges-show-hint = Kolekcija i poruke „Značka osvojena”
badges-private = Niko drugi ne vidi ove značke. Računaju se na tvom uređaju i ništa ne otključavaju.
badges-earned-toast = Značka osvojena: { $name }.
badges-earned-on = Osvojena { $date }
badges-locked = Još nije osvojena
badge-premier-ticket = Prvi račun
badge-premier-ticket-how = Skeniraj račun da popuniš trošak.
badge-touriste = Putovanje
badge-touriste-how = Dodaj trošak u valuti različitoj od valute projekta, naprimjer u Moji troškovi.
badge-recurrent = Ponavljanje
badge-recurrent-how = Napravi ponavljajući trošak.
badge-demenagement = Selidba
badge-demenagement-how = Uvezi projekat iz Tricounta.
badge-archiviste = Arhiva
badge-archiviste-how = Izvezi projekat kao CSV ili JSON.
badge-hors-ligne = Van mreže
badge-hors-ligne-how = Promijeni projekat bez veze: promjena se šalje čim ponovo budeš na mreži.
badge-sur-mesure = Po mjeri
badge-sur-mesure-how = Napravi vlastitu kategoriju.
badge-cle-de-secours = Rezervni ključ
badge-cle-de-secours-how = Sačuvaj ključ za oporavak: njime vraćaš svoje projekte ako zaboraviš lozinku.
badge-code-verifie = Kod provjeren
badge-code-verifie-how = Potvrdi sigurnosni kod prijatelja nakon promjene ključa.
badge-cle-changee = Ključ promijenjen
badge-cle-changee-how = Promijeni prvi ključ projekta.
badge-a-plusieurs = U društvu
badge-a-plusieurs-how = Neko se svojim računom pridruži jednom od tvojih projekata.
badge-premier-ami = Prvo prijateljstvo
badge-premier-ami-how = Dodaj nekoga za prijatelja.
badge-coordonnees-partagees = Podaci podijeljeni
badge-coordonnees-partagees-how = Podijeli način plaćanja s prijateljima.
badge-premier-budget = Prvi budžet
badge-premier-budget-how = Postavi budžet u Moji troškovi.
badge-budget-tenu = Budžet ispoštovan
badge-budget-tenu-how = Cijeli mjesec ostani ispod svih budžeta u Moji troškovi.
badges-shown = Prikazana značka
badges-shown-none = Nijedna
badges-shown-hint = Vidljiva ostalim članovima tvojih zajedničkih projekata. Zadano nijedna.
badge-premiere-heure = Od početka
badge-premiere-heure-how = Račun napravljen prije 1. januara 2027.
badge-anniversaire = Godišnjica
badge-anniversaire-how = Godine na Countedu: { $years }
badge-shown-note = Ne govori ništa o nečijoj pouzdanosti i ne daje nikakva prava u projektu.
members-title = Članovi
members-hint = Dodirni značku za detalje.
members-add = Dodaj
members-share-link = Podijeli link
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
personal-signedout-line = U besplatnom, šifrovanom računu.
personal-signedout-login = Već imam račun
me-sign-in-title = Prijavi se ponovo
me-sign-in-line = Da otvoriš svoje troškove na ovom uređaju.
me-restart = Počni ispočetka
add-project-currency-fixed = Određuje se pri kreiranju.
add-project-next = Dalje
add-project-people-title = Učesnici
add-project-me-placeholder = Tvoje ime
participants-with = Sa
participants-guest-name = Ime
participants-from-friends = Iz mojih prijatelja
project-invite-title = Pozovi učesnike

santa-title-tag = Tajni Djed Mraz: besplatno izvlačenje, bez e-maila · Counted
santa-meta-description = Organizuj Tajnog Djeda Mraza (Secret Santa) za 2 minute: besplatno izvlačenje bez računa i e-maila, parovi za izbjegavanje i jedan link po osobi.
santa-h1 = Organizacija Tajnog Djeda Mraza
santa-subtitle = Besplatno izvlačenje imena, za 2 minute.
santa-chip-no-email = Bez e-maila
santa-chip-no-account = Bez računa
santa-chip-nothing-stored = Ništa se ne čuva
santa-app-link = Aplikacija
santa-step-event = 1 · Događaj
santa-step-people = 2 · Učesnici
santa-step-draw = 3 · Izvlačenje
santa-event-name = Naziv
santa-event-name-placeholder = Porodični Božić
santa-event-date = Datum
santa-event-budget = Budžet
santa-event-budget-placeholder = 30 KM
santa-rules = Upute za sve
santa-optional = (neobavezno)
santa-rule-main = Ručno rađeno
santa-rule-occasion = Polovno je u redu
santa-rule-devine = Pogađa se ko je šta poklonio
santa-rule-emballage = Višekratno pakovanje
santa-rule-mot = Dodaj malu poruku
santa-rule-other = Još nešto? (npr. tema: retro)
santa-next = Dalje
santa-back = Nazad
santa-local-note = Ništa ne napušta tvoj preglednik: izvlačenje se odvija na tvom uređaju.
santa-organiser-in = I ja učestvujem
santa-organiser-name = Tvoje ime
santa-me = (ja)
santa-add-person = Dodaj ime
santa-add = Dodaj
santa-remove = Ukloni { $name }
santa-pairs = Parovi za izbjegavanje
santa-pairs-hint = Ove dvije osobe neće izvući jedna drugu.
santa-pair = { $a } i { $b }
santa-pair-add = Dodaj
santa-pair-remove = Ukloni ovaj par
santa-min-people = Broj osoba: najmanje { $count }.
santa-problem-event = Daj ime događaju.
santa-problem-name = Nedostaje ime.
santa-problem-few = Potrebne su najmanje 4 osobe.
santa-problem-many = Najviše 50 osoba.
santa-problem-same = Dvije osobe imaju isto ime.
santa-problem-no-draw = Izvlačenje nije moguće: ukloni jedan par za izbjegavanje.
santa-kind = Kakvo izvlačenje?
santa-kind-secret = Tajno
santa-kind-revealed = Sve otkriveno
santa-per-person = Svako daruje
santa-one-person = 1 osobu
santa-two-people = 2 osobe
santa-summary = Učesnika: { $count }
santa-draw = Izvuci imena
santa-drawn = Imena izvučena
santa-drawn-text = Izvlačenje je gotovo, sada svakome možeš poslati njegov link.
santa-see-mine = Vidi moj
santa-share = Podijeli
santa-copy = Kopiraj link za { $name }
santa-sent = Poslano
santa-copied = Link kopiran.
santa-links-note = Linkovi ostaju u ovom pregledniku. Vrati se na ovu stranicu da ih ponovo pošalješ.
santa-redraw = Izvuci ponovo
santa-redraw-warning = Već poslani linkovi će prikazivati staro izvlačenje. Dodirni ponovo za potvrdu.
santa-new = Novo izvlačenje
santa-share-message = { $name }, evo tvog linka za Tajnog Djeda Mraza „{ $event }“. Ako se ne otvori, otvori ga u svom pregledniku.
santa-you-give = { $name }, ti daruješ
santa-and = { $a } i { $b }
santa-keep-secret = Čuvaj tajnu! Ovaj link je tvoj, nemoj ga prosljeđivati.
santa-all-pairs = Ko koga daruje
santa-cta-title = Dijelite račun za večeru?
santa-cta-text = Counted vodi računa.
santa-cta = Otkrij
santa-organise-mine = Organizuj svoje izvlačenje
santa-bad-link = Ovaj link je nepotpun. Zatraži ga ponovo od organizatora.
santa-how = Kako funkcioniše
santa-how-1-title = Dodaj imena
santa-how-1 = I parove za izbjegavanje, ako treba. Najmanje 4 osobe.
santa-how-2-title = Izvuci
santa-how-2 = Tajno ili sve otkriveno. Svako daruje 1 ili 2 osobe.
santa-how-3-title = Pošalji linkove
santa-how-3 = Preko WhatsAppa, SMS-a ili čega god želiš. Svako vidi samo svoj.
santa-faq = Pitanja
santa-faq-email-q = Treba li mi e-mail adresa?
santa-faq-email-a = Ne. Linkove šalješ sam, putem aplikacije za poruke po izboru.
santa-faq-organiser-q = Može li organizator učestvovati?
santa-faq-organiser-a = Da. Njegov ekran mu pokazuje samo njegov rezultat.
santa-faq-seen-q = Šta vi vidite od našeg izvlačenja?
santa-faq-seen-a = Ništa. Izvlačenje se odvija u tvom pregledniku, a svaki rezultat putuje u linku, koji naš server nikad ne prima.
santa-faq-lost-q = Šta ako izgubim linkove?
santa-faq-lost-a = Ostaju 30 dana u pregledniku u kojem je obavljeno izvlačenje. Inače, izvuci ponovo.
santa-pair-start = Par za izbjegavanje
santa-you = (ti)
santa-intro = Izvuci imena za razmjenu poklona za 2 minute. Svako dobija svoj link i saznaje kome daruje poklon.
santa-tick-free = Besplatno, bez računa, bez e-mail adrese
santa-tick-pairs = Parovi za izbjegavanje: par nikad ne izvuče jedno drugo
santa-tick-private = Izvlačenje se odvija u tvom pregledniku: mi ništa ne vidimo
santa-banner-title = Dijelite račun za božićnu večeru?
santa-banner-text = Counted dijeli račune među prijateljima. Šifrovano, besplatno.
santa-banner-cta = Otkrij Counted
santa-nav-features = Funkcije
santa-nav-guides = Vodiči
santa-nav-help = Pomoć
santa-open-app = Otvori aplikaciju
santa-copied-mark = Kopirano
santa-copy-short = Kopiraj
widget-pick = Odaberi projekat
widget-pick-action = Odaberi
widget-gone = Projekat nije dostupan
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
app-fault-reload = Učitaj ponovo
boot-old-title = Ovaj preglednik je prestar za Counted
boot-old-continue = Ipak nastavi
engine-old-title = Ažuriraj Android System WebView da koristiš Counted
error-certificate = Sigurna veza nije moguća. Provjeri datum i vrijeme na telefonu ili probaj drugu mrežu.
undo = Poništi
category-group-with = Grupiši sa…
category-group-title = Grupiši „{ $name }”
category-group-confirm = Grupiši
category-group-joined = „{ $name }” se računa pod „{ $parent }”
category-group-count =
    { $count ->
        [one] { $count } kategorija
        [few] { $count } kategorije
       *[other] { $count } kategorija
    }
category-group-head = glavna
category-group-about = O grupisanju
category-group-about-body = Kategorije se grupišu samo u statistici. Projekti zadržavaju svoje nazive.
category-group-separate = Izdvoji
category-group-separate-name = Izdvoji „{ $name }”
category-group-separate-all = Izdvoji sve
category-group-separated = „{ $name }” izdvojena
category-group-separated-all =
    { $count ->
        [one] { $count } kategorija izdvojena
        [few] { $count } kategorije izdvojene
       *[other] { $count } kategorija izdvojeno
    }
category-group-counted = računa se pod „{ $name }”
category-group-counted-title = U prikazu Svi projekti računa se pod
category-group-only-you = Vidiš samo ti
charts-own-projects =
    { $count ->
        [one] { $count } projekat
        [few] { $count } projekta
       *[other] { $count } projekata
    }
bulk-select = Odaberi
bulk-selected = Odabrano: { $count }
bulk-all = Sve
bulk-none = Ništa
bulk-category-title = Kategorija · { $count }
bulk-category-done =
    { $count ->
        [one] { $count } trošak · { $category }
        [few] { $count } troška · { $category }
       *[other] { $count } troškova · { $category }
    }
