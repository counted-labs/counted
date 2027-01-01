# Srpski (latinica). Potpun osim pravnih tekstova (legal-, terms-, privacy-), koji postoje samo na
# engleskom i francuskom i za svaku poruku zasebno padaju na en.ftl.

### Common

loading = Učitavanje…
cancel = Otkaži
discard-title = Odbaciti izmene?
discard-message = Uneto će biti izgubljeno.
discard = Odbaci
confirm = Potvrdi
retry = Pokušaj ponovo
delete = Obriši
back = Nazad
language = Jezik
theme = Tema
theme-light = Svetla
theme-dark = Tamna
theme-system = Sistemska
theme-hint-device = Sačuvano samo na ovom uređaju.
theme-hint-system = Prati izgled ovog uređaja.

### Navigation

nav-main = Glavna navigacija
nav-projects = Projekti
nav-charts = Statistika
nav-settings = Podešavanja
nav-personal = Lično
nav-friends-requests = { $count ->
    [one] { $count } zahtev
    [few] { $count } zahteva
   *[other] { $count } zahteva
}
nav-friends-codes = { $count ->
    [one] { $count } kod za proveru
    [few] { $count } koda za proveru
   *[other] { $count } kodova za proveru
}
settings-waiting = treba završiti
dock-notice-title = Donja traka se menja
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

sync-conflict-edit = Sukob: izmena „{ $name }” nije uspela (stavka obrisana). Preskočeno.
sync-conflict-other = Sukob: operacija na „{ $name }” nije uspela (stavka obrisana). Preskočeno.
sync-error = Greška sinhronizacije: { $reason }
sync-held = Izmena „{ $name }” nije mogla da se pošalje. Ostaje na ovom uređaju.
sync-held-unnamed = Jedna izmena nije mogla da se pošalje. Ostaje na ovom uređaju.
sync-storage-full = Memorija ovog uređaja je puna: sinhronizacija je zaustavljena. Tvoje izmene ostaju ovde i biće poslate kasnije.
queue-not-saved = Ova izmena nije mogla da se sačuva na ovom uređaju. Ništa nije promenjeno.
unsent-title = Neposlate izmene
unsent-row-hint = Ove izmene trenutno ne mogu da se pošalju sa ovog uređaja. Ostaju ovde dok ne bude moguće da se pošalju ili dok ih ne odbaciš.
unsent-body = Dodirni izmenu da je odbaciš.
unsent-body-choice = Dodirni izmenu da je vidiš ili odbaciš.
unsent-unnamed = Izmena bez naziva
unsent-discard-title = Odbaciti ovu izmenu?
unsent-discard-message = Biće izbrisana sa ovog uređaja i nikada neće biti poslata.
unsent-discard-failed = Ova izmena nije mogla da se odbaci: memorija ovog uređaja je puna.
choice-toast = Tvoja izmena „{ $name }” nije mogla da se pošalje: čeka tvoj izbor.
choice-toast-unnamed = Jedna izmena nije mogla da se pošalje: čeka tvoj izbor.
choice-badge = Čeka izbor
choice-unsent-waiting = Čeka tvoj izbor
choice-unsent-discard-only = Može samo da se odbaci
choice-kind-edit = Izmena troška
choice-kind-delete = Brisanje troška
choice-kind-add = Novi trošak
choice-kind-project = Izmena projekta
choice-conflict-title = Šta želiš da zadržiš?
choice-conflict-body = Isto je promenjeno u projektu pre nego što je tvoja izmena mogla da se pošalje. Za svaki deo izaberi šta zadržavaš. Do tada tvoja izmena ostaje na ovom uređaju.
choice-part-money = Iznos i podela
choice-part-project = Naziv i opis
choice-part-newer = Ovaj deo ne može da se prikaže ovde. Ažuriraj aplikaciju da možeš da biraš.
choice-theirs = Sada u projektu
choice-theirs-by = Autor izmene: { $name }
choice-mine = Tvoja izmena
choice-keep-mine = Zadrži moju
choice-keep-theirs = Zadrži ono iz projekta
choice-keep-theirs-hint = Tvoja izmena u ovom delu biće odbačena.
choice-pick-each = Za svaki deo izaberi šta zadržavaš.
choice-apply = Primeni moje izbore
choice-discard-mine = Odbaci moju izmenu
choice-changed-again = Ovaj trošak je ponovo promenjen u projektu posle tvog izbora. Izaberi ponovo.
choice-gone-title = Ovaj trošak je obrisan
choice-gone-body = Obrisan je pre nego što je tvoja izmena mogla da se pošalje i ostaje obrisan. Ako ti još treba, kopiraj unete podatke ili dodaj novi trošak.
choice-gone-new-title = Ovaj trošak nije mogao da se doda
choice-gone-new-body = Projekat je obrisan ili više nisi deo njega. Ako ti trošak još treba, kopiraj unete podatke.
choice-gone-project-title = Ovaj projekat je obrisan
choice-gone-project-body = Obrisan je pre nego što je tvoja izmena mogla da se pošalje i ostaje obrisan. Ovo je projekat kakav je ovaj uređaj video, sa tvojom izmenom.
choice-entered = Uneti podaci
choice-copy-all = Kopiraj sve
choice-copy-value = Kopiraj ovu vrednost
choice-discard = Odbaci ovu izmenu
choice-remove-title = Ovaj trošak je izmenjen
choice-remove-body = Izmenjen je u projektu pre nego što je tvoje brisanje moglo da se pošalje. Ovo je trošak kakav je sada.
choice-remove-keep = Zadrži trošak
choice-remove-anyway = Ipak obriši
choice-remove-confirm-title = Obrisati ovaj trošak?
choice-remove-confirm-body = Ovo brisanje čeka tvoju potvrdu. Ovo je trošak kakav je sada.
choice-move-body = Izmenjen je u projektu pre nego što je tvoje premeštanje moglo da se pošalje. Ništa nije premešteno. Ovo je trošak kakav je sada. Ako ga ipak premestiš, ta izmena će biti izgubljena.
choice-move-cancel = Odustani od premeštanja
choice-move-anyway = Ipak premesti
choice-moved-body = Kopiran je u „{ $project }”, a zatim ovde izmenjen pre nego što je mogao da se ukloni iz ovog projekta. Zasad je u oba projekta. Ovo je onaj iz ovog projekta kakav je sada. Ako ga ipak premestiš, ta izmena će biti izgubljena.
choice-part-status = Status
choice-on-device = Na ovom uređaju
choice-on-device-body = Ova izmena čeka tvoju potvrdu. Za svaki deo izaberi šta zadržavaš. Do tada tvoja izmena ostaje na ovom uređaju.
choice-unreadable-expense = Ovaj trošak trenutno ne može da se proveri. Pokušaj ponovo kad budeš na mreži.
choice-unreadable-project = Ovaj projekat trenutno ne može da se proveri. Pokušaj ponovo kad budeš na mreži.
choice-nothing-left = Više nije bilo ničega da se odbaci: ova izmena je već poslata ili odbačena.

### Errors

error-network = Server nije dostupan. Proveri internet vezu.
error-rate-limited = Server je preopterećen. Pokušaj ponovo za trenutak.
error-generic = Nešto je pošlo naopako. Pokušaj ponovo.

error-invalid-email = Ta imejl adresa nije važeća.
error-invalid-password = Ta lozinka nije važeća.
error-password-too-short = Lozinka mora imati najmanje 12 znakova.
error-client-outdated = Ova verzija aplikacije je zastarela. Ažuriraj je da bi se prijavio.
error-invalid-link = Ovaj link nije važeći.
error-batch-too-large = Previše stavki odjednom.
error-payers-required = Izaberi bar jednog platioca.
error-debtors-required = Izaberi bar jednu osobu koja duguje.
error-duplicate-participant = Učesnik se pojavljuje dvaput na istoj strani.
error-participant-not-in-project = Taj učesnik nije deo ovog projekta.
error-too-many-participants = Previše učesnika za jedan trošak.
error-invalid-credentials = Netačan imejl ili lozinka.
error-unauthenticated = Prijavi se za tu radnju.
error-email-not-verified = Tvoja imejl adresa još nije potvrđena.
error-project-not-found = Ovaj projekat više ne postoji.
error-expense-not-found = Ovaj trošak više ne postoji.
error-storage-full = Skladište je puno: ključ ovog projekta nije mogao da se sačuva na ovom uređaju. Sačuvaj link za deljenje.
error-user-not-found = Ovaj učesnik više ne postoji.
error-tricount-not-found = Tricount nije pronađen ili je njegov API vratio grešku.
error-too-many-members = Ovaj projekat je dostigao ograničenje broja članova.
error-identity-taken = Drugi nalog je već preuzeo ovog učesnika.
error-claim-proof-invalid = Ovaj uređaj nema ključ projekta pa ne može da preuzme učesnika. Ponovo otvori link za deljenje.
error-user-has-payments = Ovaj učesnik ima troškove u projektu i ne može se ukloniti.
error-resend-cooldown = Sačekaj 60 sekundi pre traženja novog imejla.
error-self-friend-request = Ne možeš da dodaš sebe kao prijatelja.
error-not-a-friend = Možeš da pozoveš samo osobe sa liste prijatelja.
error-friend-has-no-key = Ovaj prijatelj još nije otvorio najnoviju verziju aplikacije. Zamoli ga da se jednom prijavi, pa pokušaj ponovo.
error-friend-request-not-found = Ovaj zahtev za prijateljstvo više ne postoji.
error-invitation-not-found = Ova pozivnica više ne postoji.
error-too-many-friend-requests = Zasad previše zahteva za prijateljstvo. Pokušaj sutra.
error-too-many-invitations = Previše pozivnica na čekanju.
error-invalid-kdf-salt = Podešavanja šifrovanja nisu važeća. Ažuriraj aplikaciju i pokušaj ponovo.
error-mixed-project-batch = Ovi učesnici nisu svi u istom projektu.
error-invalid-payload = Ova verzija aplikacije je poslala podatke koje server ne prihvata. Ažuriraj je i pokušaj ponovo.
error-invalid-public-key = Tvoj ključ za šifrovanje nije važeći. Ažuriraj aplikaciju i pokušaj ponovo.
error-display-name-stale = Tvoje ime je promenjeno na drugom uređaju. Pokušaj ponovo.
error-payment-methods-stale = Tvoji podaci za plaćanje su promenjeni na drugom uređaju. Osveži i pokušaj ponovo.

### Auth

field-email = Imejl
field-email-placeholder = ti@primer.rs
field-password = Lozinka
field-name = Ime
field-name-placeholder = Ana Petrović

login-title = Prijava
login-submit = Prijavi se
login-submitting = Prijava…
login-password-placeholder = Tvoja lozinka
login-no-account = Još nemaš nalog?
login-unverified = Tvoja imejl adresa još nije potvrđena. Proveri sanduče ili ponovo pošalji link.
login-maybe-unverified = Nov nalog? Prvo potvrdi adresu linkom koji smo ti poslali ili ga pošalji ponovo.
login-resend = Ponovo pošalji link za potvrdu
login-resending = Slanje…
login-resend-sent = Imejl poslat - proveri sanduče.

register-submit = Napravi nalog
register-submitting = Pravljenje…
register-have-account = Već imaš nalog?
register-password-placeholder = Najmanje 12 znakova
register-password-warning = Zapiši svoju lozinku: mi je nikad ne vidimo i ne možemo da ti je vratimo.
register-check-email-title = Proveri imejl
register-email-sent = Imejl poslat
register-email-sent-hint = Klikni na link u sandučetu da aktiviraš nalog.
register-not-received-prefix = Nisi ga dobio? Proveri spam ili se
register-sign-in-link = prijavi
register-not-received-suffix = da ponovo pošalješ link.
register-terms-prefix = Pravljenjem naloga prihvataš naše
register-terms-link = uslove korišćenja
register-terms-and = i našu
register-privacy-link = politiku privatnosti
register-invited-title = Čeka te zahtev za deljenje
register-invited-body = Napravi nalog sa adresom na koju je stigla pozivnica: zahtev će se pojaviti tamo.
register-email-from-link = Popunjeno iz linka: proveri da li je to tvoja adresa.
register-perks-title = Sa nalogom
register-perk-friends = Prijatelji te dodaju preko tvoje adrese
register-perk-payment = Podeli svoje podatke za plaćanje jednim dodirom
register-continue-without = Nastavi bez naloga
register-continue-without-hint = Zahtev čeka 30 dana: napravi nalog sa ovom adresom kad god želiš.

settings-title = Podešavanja
settings-preferences = Podešavanja
settings-preferences-local = Sačuvano na ovom uređaju.
settings-preferences-synced = Sinhronizovano s tvojim nalogom, šifrovano.
settings-anonymous-title = Nisi prijavljen
settings-upsell-title = Tvoji projekti na svakom uređaju
settings-upsell-free = Besplatno

account-logout = Odjava
account-logging-out = Odjava…
account-delete-title = Obriši moj nalog
account-delete-confirm-title = Obriši nalog
account-delete-confirm-message = Tvoj nalog, sesije i lista projekata biće trajno obrisani. Bez tvoje lozinke šifrovani podaci deljenog projekta postaju ti nečitljivi - to ne može da se poništi.
erase-device-title = Obrisati ovaj uređaj?
erase-device-body = Projekti, njihovi ključevi i keš na ovom uređaju biće obrisani, a zatim će sesija biti završena. Tvoji projekti ostaju na tvom nalogu: ponovo se prijavi da ih vratiš.
erase-device-checking = Proveravam da li su tvoji projekti na tvom nalogu…
erase-device-pending = Izmene koje čekaju slanje: { $count }. Ponovo se poveži na internet i pokušaj ponovo.
erase-device-pending-unsent = Izmene koje ne mogu da se pošalju: { $count }. Odbaci ih u „Neposlate izmene“, pa pokušaj ponovo.
erase-device-unreachable = Nije moguće proveriti da li su tvoji projekti na tvom nalogu. Proveri vezu i pokušaj ponovo.
erase-device-at-risk = Ovi projekti nisu na tvom nalogu i biće izgubljeni. Ako želiš da ih zadržiš, otkaži i prvo kopiraj njihov link:
erase-device-unconfirmed = Projekat napravljen na ovom uređaju server nije potvrdio. Ako postoji, njegov ključ ima samo ovaj uređaj, a brisanjem ga zauvek gubiš.
erase-device-unconfirmed-other-account = Napravljen je na drugom nalogu: ako želiš da ga zadržiš, prvo se prijavi tim nalogom.
erase-device-unfinished = Osiguravanje nije završeno: posle brisanja ovaj uređaj ga više ne može završiti.
erase-device-confirm = Obriši i odjavi se
erase-device-confirm-anyway = Ipak obriši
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
payment-method-too-long = To je predugačko - skrati.
payment-method-invalid-characters = Ukloni prelome redova ili nevidljive znakove.
payment-method-limit = Možeš da sačuvaš do { $max } načina plaćanja.
payment-methods-saved = Podaci za plaćanje sačuvani.
payment-methods-offline = Moraš biti na mreži da sačuvaš podatke za plaćanje.
payment-methods-stale = Tvoji podaci za plaćanje promenjeni su na drugom uređaju. Ponovo su učitani - pokušaj ponovo.
payment-methods-key-missing = Prijavi se ponovo da upravljaš podacima za plaćanje.
payment-method-copy = Kopiraj { $name }
payment-method-copied = Kopirano.
payment-method-copy-failed = Kopiranje nije uspelo - označi tekst i kopiraj ga ručno.

verify-email-checking = Potvrđivanje imejl adrese…
verify-email-welcome = Imejl potvrđen - dobro došao u Counted!
verify-email-request-waiting = Imejl potvrđen. Čeka te zahtev za deljenje.
verify-email-back-to-login = Nazad na prijavu
verify-email-intro = Unesi svoju lozinku da potvrdiš da je ova adresa tvoja.
verify-email-submit = Potvrdi moju adresu
verify-email-link-damaged = Ovaj link izgleda nepotpuno. Ponovo ga otvori iz imejla ili ga celog kopiraj u pregledač.
verify-email-link-dead = Ovaj link više ne radi. Možda je istekao (linkovi važe 24 sata) ili ga je zamenila novija registracija. Otvori najnoviji imejl ili zatraži novi link ispod.
verify-email-new-link = Pošalji novi link

### Project status

project-archive = Arhiviraj
project-sheet-invite = Pozovi
project-sheet-recurring = Ponavljajući
project-sheet-edit = Izmeni projekat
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
month-8 = avgusta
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
month-short-8 = avg
month-short-9 = sep
month-short-10 = okt
month-short-11 = nov
month-short-12 = dec

### Actions

add = Dodaj
create = Napravi
creating = Pravljenje…
edit = Izmeni
duplicate = Dupliraj
leave = Napusti
close = Zatvori
paste = Nalepi
join = Pridruži se
import = Uvezi
importing = Uvoz…
field-description = Opis
field-date = Datum
date-today = Danas
date-yesterday = Juče
field-optional = Opciono

### Projects

projects-filter-active = Aktivni
projects-filter-all = Svi
projects-count-label = Projekti
projects-empty = Nema projekata
projects-offline-banner = Podaci van mreže - ponovo se poveži za osvežavanje.
demo-banner = Demo projekat - samo za čitanje.
demo-start-own = Pokreni svoj projekat
demo-badge = Demo
demo-bar = Tvoje izmene nestaju kada zatvoriš ovu karticu.
demo-leave = Počni stvarno
demo-preparing = Priprema tvog demoa…
demo-failed = Demo nije mogao da se pripremi.
demo-sign-in-blocked = Prijava je isključena u demou. Izađi iz njega da bi se prijavio ili napravio nalog; tvoji projekti ostaju netaknuti.
projects-no-local-data = Nema lokalnih podataka
projects-no-local-data-hint = Prijavi se da prvi put učitaš svoje projekte.
projects-add = Dodaj projekat
projects-create = Napravi projekat
projects-personal-expense = Lični trošak
personal-expense-banner = Dodato u Moje troškove
personal-create-signup = Napravi nalog
personal-default-name = Moji troškovi
personal-start-line = Šifrovani na tvojim uređajima.
personal-start-action = Napravi „Moji troškovi“
my-spending-prev-month = Prethodni mesec
my-spending-next-month = Sledeći mesec
my-spending-spent = Potrošio si
my-spending-groups = Grupe
my-spending-income = Prihodi
my-spending-balance = Saldo meseca
my-spending-unconverted = Udeli u drugoj valuti ostaju po strani dok kurs nije poznat.
my-spending-empty = Ništa ovog meseca
my-spending-empty-hint = Dodaj trošak pomoću +. Tvoji udeli u grupama pojaviće se ovde automatski.
my-spending-share-of = od { $amount }
my-spending-uncounted = ne računa se
payer-you = ti
expense-received-by = primio/la
counted-switch = Računaj u Moji troškovi
counted-switch-on = Uključeno: tvoj udeo se dodaje u Moji troškovi
counted-switch-off = Isključeno: tvoj udeo se ne prikazuje u Moji troškovi
counted-groups = Računate grupe
counted-groups-intro = Tvoj udeo u ovim grupama dodaje se u Moji troškovi i u budžete.
counted-groups-converted = { $from }, preračunato u { $to }
counted-groups-encrypted = Ovaj izbor je šifrovan tvojim nalogom i prati tvoje uređaje.
counted-groups-empty = Još nema grupe na ovom uređaju.
counted-save-failed = Ovaj izbor nije moguće sačuvati. Pokušaj ponovo.
budget-left = Preostalo { $amount }
budget-over = Prekoračeno za { $amount }
budget-empty = Nema budžeta
budget-define = Postavi budžet
budget-sheet-title = Budžet
budget-average = Prosek poslednja 3 meseca: { $amount }
budget-month = Mesečni budžet
budget-per-day = oko { $amount } dnevno
budget-month-start = Mesec počinje dana
off-budget = Van budžeta
off-budget-undo = Vrati u budžet
budget-rollover = Prenesi ostatak u sledeći mesec
carry-spent = { $amount } uračunato
month-day = { $day }. { $month }
budget-upcoming = Predstoji
budget-by-category = Po kategoriji
budget-ceilings =
    { $count ->
        [0] Nema granice
        [one] { $count } granica
        [few] { $count } granice
       *[other] { $count } granica
    }
my-spending-groups-read = Uračunato: { $read } od { $total } grupa
budget-for = Budžet { $category }
budget-alert = Upozori me na 80 %
budget-alert-hint = Izračunato na ovom uređaju
budget-invalid = Neispravan iznos za { $category }.
budget-offline = Budžeti se čuvaju samo uz vezu. Ponovo se poveži i pokušaj opet.
budget-alert-near = { $category }: { $percent } % mesečnog budžeta
budget-alert-over = { $category }: mesečni budžet prekoračen
budget-total-near = { $percent } % mesečnog budžeta
budget-total-over = Mesečni budžet prekoračen
my-spending-search-summary =
    { $count ->
        [one] { $count } rezultat
        [few] { $count } rezultata
       *[other] { $count } rezultata
    } · { $total } · lično i grupe, svi meseci
projects-join = Pridruži se projektu
projects-import-tricount = Uvezi iz Tricounta
project-actions = Radnje projekta

status-ongoing = U toku
status-closed = Zatvoren
status-archived = Arhiviran

nav-help = Pomoć
nav-privacy = Politika privatnosti
nav-terms = Uslovi korišćenja
nav-legal = Pravne informacije

leave-project-title = Napustiti projekat?
leave-project-message = Izgubićeš pristup sa ovog uređaja. Ako ne ostane nijedan član, projekat i svi njegovi troškovi trajno se brišu.
leave-project-unsent = Izmene koje čekaju slanje: { $count }. Napuštanjem projekta brišu se sa ovog uređaja.

add-project-title = Novi projekat
add-project-name-label = Naziv projekta
add-project-name-placeholder = Moje putovanje, Cimeri 2024…
add-project-participants = Učesnici
add-project-offline = Ne možeš da napraviš projekat van mreže. Ponovo se poveži i pokušaj ponovo.
add-project-name-required = Projekat treba naziv.
add-project-recovered = Ranije napravljen projekat „{ $name }” upravo je vraćen. Proveri ga pre nego što napraviš novi.
project-still-confirming = Upravo napravljen projekat se još potvrđuje. Pokušaj ponovo za dva minuta.

join-link-label = Link za deljenje
join-link-hint = Link sadrži ključ za dešifrovanje - kopiraj ga celog.
join-invalid-link = Taj link nije važeći. Nalepi ceo link za deljenje, uključujući deo posle #.
join-wrong-project = Taj link je za drugi projekat.

import-tricount-link-label = Tricount link ili ključ
import-tricount-key-required = Unesi Tricount link ili ključ.
import-tricount-unimportable = Ništa nije uvezeno: ovaj Tricount ima članove sa Tricount nalogom ili iznose koji se ne slažu (pogođeni unosi: { $count }).
projects-import = Uvezi projekat
import-from-tricount = Iz Tricounta
import-from-file = Iz datoteke .json
import-paste = Nalepi iz klipborda
import-privacy = Čita se na ovom uređaju. Svaki trošak se šifruje pre slanja: server ne može da ga pročita.
import-no-file = Još nemaš datoteku?
import-copy-prompt = Kopiraj upit za AI asistenta
import-guide = Vodič kroz format (na engleskom)
import-assistant-hint = Nalepi upit u razgovor, a zatim svoje troškove. Asistent čita sve: zameni imena inicijalima ako želiš.
import-prompt-copied = Upit je kopiran
import-check-title = Proveri uvoz
import-new-project = { $currency } · novi projekat
import-export-copy = { $currency } · kopija izvoza iz Counteda
import-participants = { $count ->
    [one] { $count } učesnik
    [few] { $count } učesnika
   *[other] { $count } učesnika
}
import-balances = Stanja posle uvoza · { $count ->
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
    [one] { $count } prenos
    [few] { $count } prenosa
   *[other] { $count } prenosa
}
import-count-gain = { $count ->
    [one] { $count } prihod
    [few] { $count } prihoda
   *[other] { $count } prihoda
}
import-no-entries = Nema troškova
import-period = Od { $from } do { $to }
import-converted = Konvertovano iz { $currencies }
import-inferred-categories = { $count ->
    [one] { $count } trošak će dobiti kategoriju prema svom nazivu.
    [few] { $count } troška će dobiti kategoriju prema svom nazivu.
   *[other] { $count } troškova će dobiti kategoriju prema svom nazivu.
}
import-cents-adjusted = { $count ->
    [one] { $count } podela je korigovana za jedan cent.
    [few] { $count } podele su korigovane za jedan cent.
   *[other] { $count } podela je korigovano za jedan cent.
}
import-legacy-negatives = { $count ->
    [one] { $count } unos zadržava negativan iznos, kako ga je zapisala starija verzija Counteda.
    [few] { $count } unosa zadržavaju negativan iznos, kako ih je zapisala starija verzija Counteda.
   *[other] { $count } unosa zadržava negativan iznos, kako ih je zapisala starija verzija Counteda.
}
import-export-lost = Ne prenosi se: ponavljajući troškovi (već napravljeni se zadržavaju), prilagođene ili preimenovane kategorije, emodži i budžeti, ko je preuzeo kog učesnika, ko je dodao svaki trošak. Server ne može da pročita kopiju, samo da pretpostavi da ponavlja postojeći projekat.
import-removed-unknown = Ovaj izvoz potiče iz starije verzije: uklonjeni učesnici se vraćaju kao učesnici.
import-compare = Uporedi sa svojim računima. Counted proverava da li se svaki trošak tačno sabira, ali ne može da zna da li je neki iznos pogrešno pročitan.
import-clear-clipboard = Obriši klipbord posle uvoza
import-clear-clipboard-hint = Briše se samo kopirana stavka, ne istorija tastature.
import-clipboard-not-cleared = Klipbord nije mogao da se obriše.
import-confirm = Uvezi projekat
import-confirm-empty = Napravi projekat
import-sending-title = Uvoz u toku
import-sent-count = Poslati unosi: { $sent } / { $total }
import-sending-hint = Troškovi se šifruju na ovom uređaju pre slanja. Drži Counted otvoren do kraja.
import-failed-title = Uvoz nije uspeo
import-failed-count = { $count ->
    [one] { $count } problem.
    [few] { $count } problema.
   *[other] { $count } problema.
} Ništa nije napravljeno. Ispravi, pa pokušaj ponovo.
import-entry = Unos { $number }
import-entry-named = Unos { $number } „{ $name }”
import-field-line = { $field }: { $message }
import-more-problems = i još { $count }
import-copy-problems = Kopiraj probleme
import-copy-problems-hint = Ako je AI asistent napisao datoteku, nalepi ih u isti razgovor: znaće kako da je ispravi. U suprotnom, pošalji ih osobi koja ti je dala datoteku.
import-problems-copied = Problemi su kopirani
import-pick-again = Izaberi drugu datoteku
import-paste-again = Nalepi ponovo
import-pick-file = Izaberi datoteku
import-field-project = Projekat
import-field-participants = Učesnici
import-field-name = Naziv
import-field-date = Datum
import-field-amount = Iznos
import-field-paid-by = Platio/la
import-field-split = Za koga
import-field-type = Tip
import-field-currency = Valuta
import-field-rate = Kurs
import-field-category = Kategorija
import-field-description = Beleška
import-problem-unknown-field = nepoznato polje „{ $key }”
import-problem-unknown-field-unnamed = naziv polja nije deo formata
import-problem-missing-field = nedostaje polje „{ $key }”
import-problem-null-field = „{ $key }” je null
import-problem-duplicate-key = „{ $key }” je napisano dvaput u istom objektu
import-problem-wrong-shape = ova vrednost je pogrešnog tipa
import-problem-shape-paid-by = mora biti ime ili objekat sa imenima i iznosima
import-problem-shape-split = mora biti lista imena, {"{"}"amounts": ...{"}"} ili {"{"}"parts": ...{"}"}
import-problem-not-a-participant = „{ $name }” nije učesnik
import-problem-appears-twice = „{ $name }” se pojavljuje dvaput
import-problem-twins = „{ $first }” i „{ $second }” mogu da se pomešaju
import-problem-hidden = sadrži nevidljiv znak ({ $char })
import-problem-too-many-marks = previše dijakritičkih znakova na jednom slovu
import-problem-empty = je prazno
import-problem-too-long = duže od { $max } znakova
import-problem-not-positive = mora biti pozitivan broj
import-problem-amount-out-of-range = iznos je van dozvoljenog opsega
import-problem-too-many-decimals = više od dve decimale
import-problem-bad-date = „{ $value }” mora biti napisano kao GGGG-MM-DD
import-problem-date-out-of-range = { $value } je van dozvoljenog opsega
import-problem-sum-mismatch = ukupno ({ $total }) se ne poklapa sa iznosom ({ $expected })
import-problem-bad-parts = udeli moraju biti pozitivni brojevi
import-problem-transfer-needs-split = prenosu je potreban „split”
import-problem-sends-and-receives = „{ $name }” i šalje i prima ovaj prenos
import-problem-currency-needs-rate = za „currency” je potreban „rate”
import-problem-same-currency = „{ $code }” je valuta projekta
import-problem-unknown-currency = nepoznata valuta „{ $code }”
import-problem-bad-rate = kurs mora biti pozitivan broj
import-problem-converted-out-of-range = konvertovani iznos je van dozvoljenog opsega
import-problem-conversion-mismatch = iznos se ne poklapa sa izvornim iznosom pomnoženim kursom
import-problem-unknown-category = nepoznata kategorija „{ $id }”
import-problem-unknown-type = nepoznat tip „{ $value }”
import-problem-too-many-entries = previše unosa: { $count }, najviše 5000
import-problem-too-many-people = { $count } osoba, najviše 100
import-problem-no-people = nema učesnika
import-problem-file-total = unosi ukupno prelaze 10.000.000.000.000
import-problem-row-unreadable = nije mogao da se pročita u izvozu: ponovo izvezi projekat sa uređaja na kom se otvara
import-refused-too-large = Datoteka ili kopirani tekst je veći od 5 MB. Podeli ga na dva projekta.
import-refused-not-text = Ovo nije tekst. Ponovo ga sačuvaj kao datoteku .json.
import-refused-no-code = Klipbord ne sadrži kod za uvoz. Kopiraj ceo odgovor asistenta, a zatim dodirni „Nalepi ponovo”.
import-refused-prompt = Klipbord sadrži upit, a ne odgovor asistenta. Nalepi upit u razgovor sa svojim asistentom, dodaj svoje troškove, pa kopiraj ceo njegov odgovor i dodirni „Nalepi ponovo”.
import-refused-problem-list = Klipbord sadrži listu problema. Nalepi je u razgovor sa asistentom, pa kopiraj njegov ispravljeni odgovor.
import-refused-tricount = Klipbord sadrži Tricount link. Umesto toga koristi „Iz Tricounta”.
import-refused-cut-off = Odgovor izgleda odsečeno. Traži od asistenta datoteku .json umesto teksta.
import-refused-malformed = Tekst je neispravan u redu { $line }, kolona { $column }. Često nedostaje zarez ili navodnik. Ponovo traži datoteku od asistenta.
import-refused-too-complex = Tekst je previše duboko ugnežden ili predugačak u redu { $line }, kolona { $column }.
import-refused-not-counted = Ovo nije Counted datoteka za uvoz.
import-refused-newer-version = Ova datoteka potiče iz novije verzije: ažuriraj Counted.
import-refused-unreadable = Datoteka nije mogla da se pročita. Ponovo je sačuvaj kao datoteku .json.
import-clipboard-empty = Klipbord ne sadrži tekst. Ponovo kopiraj odgovor. Lozinka kopirana iz menadžera lozinki se nikad ne čita.
import-clipboard-denied = Counted nije mogao da pročita klipbord. Dozvoli nalepljivanje kada se to zatraži, ili izaberi datoteku.
import-clipboard-denied-ios = Counted nije mogao da pročita klipbord. Dozvoli ga u Podešavanja > Counted > Nalepljivanje iz drugih aplikacija, ili izaberi datoteku.
import-clipboard-blocked-web = Counted nije mogao da pročita klipbord. Dozvoli klipbord u podešavanjima ovog sajta, ili izaberi datoteku.
import-unfinished = Uvoz nije završen. Stanja će biti nepotpuna dok se ne završi.
import-resume = Nastavi
import-resume-wrong-file = Ovo nije datoteka kojom je ovaj uvoz počeo. Ponovo izaberi istu datoteku ili kopiraj isti tekst.
import-resume-tricount-changed = Ovaj Tricount se promenio otkako je uvoz počeo. Napusti projekat i uvezi ga ponovo.
import-elsewhere = Uvoz je u toku na drugom uređaju. Stanja će biti nepotpuna dok se ne završi. Kasnije ponovo otvori projekat.
import-finish-anyway = Ipak završi
import-finish-anyway-warning = Neki unosi možda nedostaju. Projekat će prikazati stanja onoga što je uvezeno.

### Expenses

save = Sačuvaj
saving = Čuvanje…
adding = Dodavanje…
link-copied = Link kopiran
missing-encryption-key = Nedostaje ključ za šifrovanje.
missing-encryption-key-title = Nedostaje ključ za šifrovanje
missing-encryption-key-hint = Link koji si koristio ne sadrži ključ potreban za dešifrovanje ovog projekta. Koristi pun link koji je podelio onaj ko ga je napravio.
project-locked-hint = Ovaj uređaj nema ključ ovog projekta. Otvori njegov link za deljenje da ga otključaš.
expenses-unreadable = Neki unosi ne mogu da se pročitaju na ovom uređaju i nisu uračunati u zbirove. Ažuriraj aplikaciju da ih vidiš.
project-unlock = Otključaj
project-no-local-data-hint = Prijavi se da prvi put učitaš podatke ovog projekta.
project-gone-title = Ovaj projekat više ne postoji
project-gone-hint = Obrisan je kad ga je napustio poslednji član. Link za deljenje više ne radi, čak i ako ga ponovo otvoriš.

expense-add = Dodaj trošak
transfer-add = Dodaj prenos
expense-edit-title = Izmeni trošak
expense-category = Kategorija
expense-category-auto = Auto · { $emoji }
emoji-picker-label = Emoji
emoji-none = Bez emodžija
expense-currency = Valuta iznosa
amount-op-add = Plus
amount-op-subtract = Minus
amount-op-multiply = Puta
amount-op-divide = Podeljeno
amount-op-equals = Jednako
amount-op-done = Gotovo
expense-rate = Kurs (opciono)
expense-rate-hint = Ostavi prazno za kurs Evropske komisije (InforEuro) za { $month }: 1 { $from } = { $rate } { $to }.
expense-rate-invalid = Unesi kurs veći od 0.
expense-rate-unavailable = Automatski kurs nije dostupan - unesi ga ručno.
expense-delete-title = Obriši trošak
expense-delete-message = „{ $name }” biće trajno obrisan. To ne može da se poništi.
expense-inconsistent-amounts = Iznosi se ne slažu
expenses-empty = Nema troškova
expenses-show-more = Prikaži više (još { $count })

expense-type-expense = Trošak
expense-type-transfer = Prenos
expense-type-gain = Prihod
expense-type-group = Vrsta
expense-paid-by = platio/la
expense-sent-by = poslao/la

expense-name-required = Naziv je obavezan.
expense-amount-not-positive = Iznos mora biti veći od 0.
expense-amount-unclear = Nejasan iznos. Proveri onaj u crvenom.
expense-no-payer = Izaberi bar jednog platioca.
expense-no-debtor = Izaberi bar jednu osobu koja duguje.
expense-invalid-date = Taj datum nije važeći.
expense-payers-mismatch = Zbir platilaca je { $sum }, što ne odgovara iznosu troška ({ $total }).
expense-debtors-mismatch = Zbir dužnika je { $sum }, što ne odgovara iznosu troška ({ $total }).

participants-none = Niko
participants-everyone = Svi ({ $count })
participants-some = { $count } od { $total }
participants-select-all = Izaberi sve
participants-by-shares = Po udelima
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
reimbursements-empty-hint = Predlozi za izmirenje pojavljuju se ovde kad računi nisu u ravnoteži
reimbursement-owes = { $debtor } duguje { $creditor }
reimbursement-record = Izmiri
settlement-recorded = Poravnanje zabeleženo.
reimbursement-pay-with = Plati
reimbursement-pay-shared-by-title = Podelio { $name }
reimbursement-pay-check-recipient = Proveri ime primaoca koje prikazuje tvoja aplikacija pre slanja.
reimbursement-pay-title = Plati { $name }
reimbursements-mine-title = Ti duguješ
reimbursements-others-title = Ostali povraćaji
copy = Kopiraj

user-selection-title = Koji si učesnik?
user-selection-hint = Izaberi svoje ime sa liste.
user-selection-required = Izaberi učesnika.
identity-claimed = Povezano s nalogom
identity-claimed-by = Nalog { $name }
identity-taken-repick = Drugi nalog je preuzeo učesnika kojeg si koristio. Izaberi drugog.
participant-gone-repick = Učesnik kojeg si koristio uklonjen je iz ovog projekta. Izaberi drugog.

edit-project-title = Izmeni projekat
edit-project-new-badge = novo
edit-project-deferred-new-members = dodavanje novih članova
edit-project-deferred-removals = uklanjanje članova
edit-project-offline-deferred = Van mreže: { $items } primeniće se pri ponovnom povezivanju.

export-failed = Izvoz nije uspeo: { $reason }

history-expense-added = Trošak dodat: { $name }
history-expense-edited = Trošak izmenjen: { $name }
history-expense-deleted = Trošak obrisan: { $name }
move-expense = Premesti u projekat
move-expense-title = Premesti u…
move-current = Trenutni
move-converted = { $currency }, preračunato po mesečnom kursu
move-note-personal = U sledećem koraku biraš ko je platio i za koga. Trošak će napustiti Moje troškove.
move-note-group = Trošak će napustiti { $project } za sve članove, a saldo grupe biće ponovo izračunat. U sledećem koraku biraš ko je platio i za koga.
move-banner = Iz { $from } u { $to }
move-submit = Premesti
move-done = Trošak premešten u { $project }
history-expense-moved = Trošak premešten u drugi projekat: { $name }
personal-badge = Lično
move-members =
    { $count ->
        [one] { $count } član
        [few] { $count } člana
       *[other] { $count } članova
    }
history-project-edited = Projekat izmenjen: { $name }
history-name-changed = Naziv: „{ $from }” → „{ $to }”
history-description-added = Opis dodat: „{ $value }”
history-description-removed = Opis uklonjen: „{ $value }”
history-description-changed = Opis: „{ $from }” → „{ $to }”

### Sweep

field-amount = Iznos
expense-name-placeholder = Restoran, namirnice…
name-suggestions = Predlozi
expense-actions = Radnje troška
expense-your-share = Tvoj udeo
expense-your-share-value = Tvoj udeo: { $amount } { $currency }
expense-share-percent = { $percent }%
expense-added-by = Dodato: { $name }, { $date }
expense-inconsistent-detail = Iznosi se ne slažu: { $paid } plaćeno, { $owed } dugovano, za trošak od { $total }. Izmeni trošak da to ispraviš.
missing-access-key = Nedostaje pristupni ključ. Otvori ovaj projekat preko njegovog linka za deljenje.
filter-all = Sve
filter-my-payments = Moja plaćanja
filter-my-debts = Šta dugujem
expense-filter-group = Filter
expenses-search = Pretraži troškove
expenses-no-match = Nijedan trošak ne odgovara.
expenses-search-open = Pretraži
expenses-search-clear = Obriši pretragu
expenses-search-summary =
    { $count ->
        [one] { $count } rezultat
        [few] { $count } rezultata
       *[other] { $count } rezultata
    } · { $total } · svi meseci
participants-shares-for = Udeli za { $name }
participants-amount-for = Iznos za { $name }
participants-unfix = Otključaj iznos za { $name }
reimbursement-add = Dodaj izmirenje
project-forget = Ukloni sa moje liste
project-history-title = Istorija
history-kind-add = Dodato
history-kind-delete = Obrisano
history-kind-edit = Izmenjeno
export = Izvezi
export-json = Izvezi JSON
export-csv = Izvezi CSV
share-link = Podeli
copy-link = Kopiraj link
in-app-browser = Nastavi u svom pregledaču: ova aplikacija može da izgubi projekat.
copy-link-failed = Link nije mogao da se kopira
open-in-app = Otvori u aplikaciji
not-found-title = Stranica nije pronađena
not-found-back = Nazad na projekte

### Charts

charts-period = Period
period-all = Sve
period-month = Mesec
period-3months = 3 mes.
period-year = Godina
period-custom = Prilagođeno
charts-tab-categories = Kategorije
charts-tab-trends = Trendovi
charts-total-spent = Ukupno potrošeno
charts-avg-per-person = Pros. po osobi
charts-expense-count =
    { $count ->
        [one] { $count } trošak
        [few] { $count } troška
       *[other] { $count } troškova
    }
charts-nothing-to-show = Nema šta da se prikaže
charts-my-share-skipped =
    { $count ->
        [one] 1 projekat nije uračunat - nije izabran učesnik ili se njegovi podaci nisu učitali.
        [few] { $count } projekta nisu uračunata - nije izabran učesnik ili se njihovi podaci nisu učitali.
       *[other] { $count } projekata nije uračunato - nije izabran učesnik ili se njihovi podaci nisu učitali.
    }

### Categories

category-food = Hrana
category-transport = Prevoz
category-accommodation = Smeštaj
category-leisure = Slobodno vreme
category-shopping = Kupovina
category-services = Usluge
category-parties-gifts = Zabave i pokloni
category-other = Ostalo
categories-manage = Upravljaj kategorijama
categories-title = Kategorije
categories-yours = Tvoje kategorije
categories-builtin = Podrazumevane
categories-add = Dodaj kategoriju
categories-in-parent = u kategoriji { $parent }
categories-renamed-from = preimenovana · prvobitno { $name }
categories-hidden-hint = skrivena · njeni troškovi idu u kategoriju { $other }
categories-always-shown = uvek prikazana
categories-hidden = Skrivena
categories-new = Nova kategorija
categories-edit = Izmeni kategoriju
categories-parent = Računa se u kategoriju
categories-parent-hint = U statistici svih tvojih projekata { $name } se računa u kategoriju { $parent }.
categories-create = Napravi
categories-hide = Sakrij ovu kategoriju
categories-hide-hint = Njeni troškovi se svim članovima prikazuju u kategoriji { $other }.
categories-delete-title = Obrisati „{ $name }”?
categories-delete-body = Obuhvaćeni troškovi ({ $count }) vraćaju se u kategoriju { $parent }. Nijedan trošak se ne briše.
categories-delete-body-unknown = Njeni troškovi vraćaju se u kategoriju { $parent }. Nijedan trošak se ne briše.
categories-delete-warning = Kategorija nestaje za sve članove projekta.
categories-summary-created = Napravljene: { $count }
categories-summary-renamed = Preimenovane: { $count }
categories-summary-hidden = Skrivene: { $count }
categories-summary-default = Nema sopstvenih kategorija
categories-offline = Kategorijama se može upravljati samo uz vezu. Ponovo se poveži i pokušaj opet.
categories-error-too-many = Projekat ima najviše 20 sopstvenih kategorija.
categories-error-full = Ovaj projekat je dostigao ograničenje kategorija.
categories-error-name = Daj kategoriji naziv.
categories-error-missing = Ova kategorija se u međuvremenu promenila. Zatvori i pokušaj ponovo.
history-category-created = Kategorija napravljena: { $name }
history-category-edited = Kategorija izmenjena: { $name }
history-category-deleted = Kategorija obrisana: { $name }
default-shares-title = Podrazumevana podela
default-shares-caption = Podrazumevani udeli pri dodavanju troška
default-shares-less = Jedan udeo manje za { $name }
default-shares-more = Jedan udeo više za { $name }
default-shares-count =
    { $count ->
        [one] { $count } udeo
        [few] { $count } udela
       *[other] { $count } udela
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
charts-my-share = Moj udeo
charts-share-of-total = { $pct } % od { $total }
charts-i-paid = Platio sam
charts-paid-more = { $amount } više od mog udela
charts-paid-less = { $amount } manje od mog udela
charts-paid-even = Tačno moj udeo
charts-part-title = Tvoj deo svake kategorije
charts-part-desc = Sivo je šta je grupa potrošila, boja je šta si ti potrošio.
charts-breakdown-title = Raspodela po kategorijama
charts-breakdown-desc = Dodirni isečak ili red za spisak troškova.
charts-of-total = { $amount } od { $total }
charts-show-all = Prikaži sve ({ $count })
charts-show-less = Prikaži manje
charts-spend-title = Troškovi kroz vreme
charts-group-by = Grupiši po
bucket-day = Dan
bucket-week = Nedelja
bucket-month = Mesec
charts-avg = pros.
charts-cat-title-day = { $category }, dan po dan
charts-cat-title-week = { $category }, nedelju po nedelju
charts-cat-title-month = { $category }, mesec po mesec
charts-cat-desc = Izaberi kategoriju i prati je kroz vreme.
charts-running-title = Ukupno do sada
charts-running-desc = Od { $date }.
charts-avg-per-day = { $amount } / dan u proseku
charts-avg-per-week = { $amount } / nedelja u proseku
charts-avg-per-month = { $amount } / mesec u proseku
charts-people-title = Ko je nosio grupu
charts-people-desc = Šta je ko platio, pored onoga što je potrošio.
charts-paid = Plaćeno
charts-fair-share = Pošten udeo
charts-you = (ti)
charts-net-more = platio više
charts-net-less = platio manje
charts-balance-title = Tvoje stanje kroz vreme
charts-balance-desc = Iznad linije grupa duguje tebi. Ispod nje ti duguješ grupi.
charts-owed = Duguju ti
charts-owe = Duguješ
charts-projects-title = Tvoj udeo po projektu
charts-projects-desc = Zbirovi se vode po valuti.
history-empty = Nema događaja
history-by = { $name }
not-found-hint = Ova stranica ne postoji ili je premeštena.
payers-title-paid-by = Platio/la
payers-title-sender = Pošiljalac
payers-title-received-by = Primio/la
gain-rule-notice = Od sada onaj ko primi prihod duguje ostalima njihov deo. Stanja u ovoj grupi su se promenila, a izmirena grupa može ponovo da prikazuje dugove: izmiri ih prenosom.
gain-rule-notice-dismiss = Razumem
debtors-title-debtors = Duguje
debtors-title-recipients = Primaoci
debtors-title-beneficiaries = Korisnici
debtors-title-for = Za
debtors-title-recipient = Primalac
expense-split-between = podeljeno na { $count }
expense-people =
    { $count ->
        [one] { $count } osoba
        [few] { $count } osobe
       *[other] { $count } osoba
    }

### Welcome

welcome-title = Tvoji računi nisu ničija briga.
welcome-subtitle = Deli troškove s prijateljima.
welcome-note = Besplatno. Bez naloga. Bez reklama.
welcome-link-title = Jedan link i svi učestvuju.
welcome-link-body = Niko ne mora da pravi nalog.
welcome-link-account = Nalog? Nikad obavezan. Služi da pronađeš svoje projekte na drugom uređaju, pozoveš prijatelje iz aplikacije i podeliš svoje podatke za plaćanje.
welcome-demo-project = Vikend u Lionu
welcome-private-title = Niko ne može da čita tvoje račune. Čak ni mi.
welcome-private-body = Imena, iznosi, projekti: sve se šifruje na tvom uređaju. Samo ti imaš ključ.
welcome-private-names = Imena
welcome-private-amounts = Iznosi
welcome-private-projects = Projekti
welcome-scan-title = Fotografiši račun.
welcome-scan-body = Iznos, datum i kategorija se popune sami. Sve se dešava na tvom telefonu. Fotografija se ne čuva.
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
help-create-project-q = Kako da napravim projekat?
help-create-project-a = Na početnom ekranu dodirni dugme + pri dnu. Daj projektu naziv, izaberi valutu i gotovo.
help-add-participants-q = Kako da dodam učesnike?
help-add-participants-a = Otvori projekat i dodaj učesnike sa liste članova. Svaki učesnik može da plati ili duguje za trošak.
help-share-project-q = Kako da podelim projekat?
help-share-project-a = Podeli URL projekta (onaj u adresnoj traci). Svako s linkom može da pregleda i izmeni projekat.
help-add-expense-q = Kako da dodam trošak?
help-add-expense-a = U projektu dodirni +, unesi iznos, navedi ko je platio i među kime podeliti. Možeš da izabereš i datum različit od današnjeg.
help-types-q = Koja je razlika između troška, prenosa i prihoda?
help-types-expense = - kupovina koju je obavila jedna osoba i podelila među više njih.
help-types-transfer = - povraćaj od jedne osobe drugoj, bez podele.
help-types-gain = - primljeni novac (povraćaj, poklon) koji pripada više osoba: ko ga je primio, duguje ostalima njihov deo.
help-gain-filter-q = Gde da nađem prihod u filterima?
help-gain-filter-a = Prihod koji si ti primio je pod „Šta dugujem”: duguješ ostalima njihov deo. Prihod u kojem imaš svoj deo je pod „Moja plaćanja”.
help-past-date-q = Mogu li da datiram trošak u prošlost?
help-past-date-a = Da, polje datuma je slobodno. Vreme pravljenja zapisa čuva se zasebno.
help-who-owes-q = Kako Counted računa ko šta duguje?
help-who-owes-a = Counted računa neto stanje svakog učesnika (šta je platio unapred minus šta duguje), a zatim predlaže najkraći niz prenosa koji sve izmiruje.
help-minimal-transfers-q = Zašto je broj predloženih prenosa minimalan?
help-minimal-transfers-a = Algoritam prvo uparuje stanja koja se tačno poništavaju, a zatim prolazi kroz ostatak od najvećeg poverioca do najvećeg dužnika. Rezultat: manje prenosa da se sve izmiri.
help-import-tricount-q = Kako da uvezem projekat iz Tricounta?
help-import-tricount-a = Na početnom ekranu dodirni dugme „+” pri dnu, a zatim
help-import-tricount-b = Nalepi link za deljenje Tricounta koji želiš da uvezeš.
help-import-json-q = Kako da uvezem troškove iz druge aplikacije ili tabele?
help-import-json-a = Counted čita JSON datoteku u svom formatu za uvoz, a AI asistent može da je napiše od skoro bilo čega. Dodirni „+”, zatim „Uvezi projekat” i „Kopiraj upit za AI asistenta”, ili izaberi datoteku koju već imaš.
help-encryption-q = Da li su moji podaci šifrovani?
help-encryption-a = Da. Counted kombinuje dve garancije:
help-encryption-e2ee-term = Šifrovanje s kraja na kraj
help-encryption-e2ee-def = - sve između tebe i servera putuje šifrovano.
help-encryption-zero-term = Nulti pristup
help-encryption-zero-def = - podatke šifruješ pre slanja, a server čuva samo šifrovani tekst. Nemamo kako da ga pročitamo.
help-encryption-see = Za detalje pogledaj
help-forgot-password-q = Šta ako zaboravim lozinku?
help-forgot-password-warning = Niko ne može da je povrati umesto tebe.
help-forgot-password-a = Tvoja lozinka štiti tvoje ključeve za šifrovanje i nikad nam se ne šalje: niko - ni mi - ne može da dešifruje tvoje projekte umesto tebe. Čuvaj je na sigurnom, idealno u menadžeru lozinki.
help-forgot-password-recovery = Ključem za oporavak iz Podešavanja biraš novu lozinku i vraćaš sve. Bez ključa za oporavak zaboravljena lozinka briše tvoja podešavanja, podatke za plaćanje i kodove prijatelja.
help-archive-delete-q = Kako da arhiviram ili obrišem projekat?
help-archive-delete-a = Na ekranu projekta otvori meni i izaberi
help-archive-delete-b = da ga sakriješ, a zadržiš. Projekat se trajno briše kad ga napusti poslednji član.
help-delete-account-q = Kako da obrišem nalog?
help-delete-account-a = Otvori Podešavanja i koristi „Obriši moj nalog”. Trenutno je i ne može da se poništi.
help-contact = Još pitanja? Piši nam na

# Receipt scanning (mobile only)
expense-scan = Skeniraj račun
scan-in-progress = Čitanje računa…
scan-error-capture = Fotografija nije uspela. Pokušaj ponovo ili unesi trošak ručno.
scan-error-unreadable = Ništa čitljivo na tom računu. Unesi trošak ručno.
scan-check-amount = Proveri ukupan iznos - nije bio jasno odštampan.
scan-take-photo = Snimi fotografiju
scan-choose-photo = Izaberi fotografiju
expense-converted-from = Plaćeno { $amount } { $from } · 1 { $from } = { $rate } { $to }
project-currency = Valuta
project-currency-locked = Valuta se određuje pri pravljenju projekta.
currency-search = Pretraži valutu

update-required-title = Potrebno ažuriranje
update-required-body = Ova verzija Counteda prestara je za komunikaciju sa serverom. Ažuriraj je da nastaviš da koristiš aplikaciju.
update-required-button = Ažuriraj

notifications-label = Obaveštenja
notifications-title = Obaveštenja
notifications-empty = Ništa novo
notifications-reminder = Duguješ { $amount } u { $project }

friends-title = Prijatelji
friends-signedout-title = Pozovi prijatelje bez linka
friends-add-title = Dodaj prijatelja
friends-add-from-project = Dodaj kao prijatelja
friends-status-friend = Prijatelji
friends-status-sent = Poslato
friends-request-sent = Zahtev poslat
friends-no-account-key = Prijavi se ponovo da upravljaš prijateljima na ovom uređaju.
friends-incoming-title = Zahtevi
friends-accept = Prihvati
friends-decline = Odbij
friends-list-title = Moji prijatelji
friends-remove = Ukloni
friends-remove-confirm-title = Ukloni prijatelja
friends-remove-confirm-message = { $email } više neće biti među tvojim prijateljima, a ni ti među njegovima. Bilo ko od vas može kasnije poslati novi zahtev.
friends-no-key = Još nije spremno
friends-key-mismatch = Server je za tvoj nalog poslao javni ključ koji se ne poklapa s tvojim privatnim ključem. Tvoj bezbednosni kod je sakriven, a pozivnice su isključene na ovom uređaju: neko možda dira server.
keypair-mismatch = Ključevi koje je server poslao za tvoj nalog ne odgovaraju onima na ovom uređaju. Pozivnice i promene ključa su ovde isključene dok se ne poklope: neko možda manipuliše serverom.
friends-outgoing-title = Poslato
friends-notify = Javi porukom
friends-notify-message = Prelazim na Counted za naše zajedničke troškove. Besplatna registracija na https://counted.fr sa adresom { $email }: tamo čeka moj zahtev za prijateljstvo.
friends-notify-copied = Poruka kopirana
friends-notify-copy-failed = Poruku nije moguće kopirati
guests-hint-later = Kasnije
invite-friends-title = Pozovi prijatelje
invite-friends-hint = Ključ projekta šifruje se za svakog prijatelja na ovom uređaju. Server ga nikad ne vidi.
invite-friends-empty = Još nema prijatelja za pozivanje.
invite-friends-button = Pozovi
invite-sent = { $count ->
    [one] Pozivnica poslata
    [few] Poslate { $count } pozivnice
   *[other] Poslato { $count } pozivnica
}
invitation-badge = Pozivnica
invitation-to = Pridruži se „{ $name }”
invitation-to-unnamed = Pridruži se projektu
invitation-unreadable = Ova pozivnica ne može da se otvori na ovom uređaju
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
participants-unlinked = Nije povezano s nalogom
add-project-create-invite = Napravi i pozovi: { $count }
edit-project-save-invite = Sačuvaj i pozovi: { $count }
edit-project-you-are = U ovom projektu ti si { $name }
edit-project-no-identity = Još nisi izabrao/la ko si
edit-project-switch = Promeni
edit-project-choose = Izaberi
invite-failed = Ove pozivnice nije bilo moguće poslati: { $emails }
invite-waiting = Ovi prijatelji moraju jednom da otvore Counted pre nego što mogu da budu pozvani: { $emails }
key-offer-title = Otvoriti { $name }?
key-offer-body = Stigao ti je novi pristup ovom projektu. Prihvati ga ako dolazi od osobe koju poznaješ.
key-offer-use = Otvori
invite-again = Pozovi ponovo
friend-picker-title = Dodaj prijatelje
user-selection-invited-hint = { $email } te je pozvao/la u „{ $project }”.
user-selection-suggested = Predloženo
user-selection-suggested-sub = { $email } te je dodao/la pod ovim imenom
user-selection-confirm-as = Ja sam { $name }
user-selection-missing = Tvog imena nema? Zamoli učesnika da te doda u podešavanjima projekta.

## Ponavljajući troškovi

repeat-label = Ponavljaj
repeat-none = Ne ponavlja se
repeat-weekly = Svake nedelje
repeat-biweekly = Svake 2 nedelje
repeat-monthly = Svakog meseca
repeat-quarterly = Svaka 3 meseca
repeat-yearly = Svake godine
repeat-every-weeks = Svakih { $count } ned.
repeat-every-months = Svakih { $count } mes.
repeat-every-years = Svakih { $count } god.
repeat-custom = Prilagođeno…
repeat-every = Svakih
repeat-unit-weeks = ned.
repeat-unit-months = mes.
repeat-unit-years = god.
repeat-on-weekday = dan: { $weekday }
repeat-on-day = { $day }. u mesecu
repeat-on-day-month = { $day }. { $month }
repeat-month-end = U kraćim mesecima pada na poslednji dan.
repeat-ends = Završava se
repeat-ends-never = Nikad
repeat-ends-on = Na datum
repeat-ends-after = Posle
repeat-fewer = Manje
repeat-more = Više
repeat-last-on = poslednji { $date }
repeat-variable = Iznos se svaki put menja
repeat-variable-hint = Svaki se dodaje sa poslednjim iznosom i označava „za potvrdu”.
repeat-done = Gotovo
repeat-no-end = Bez kraja
repeat-until = Do { $date }
repeat-occurrences = Broj ponavljanja: { $count }
repeat-offline = Potrebna je veza. Sam trošak se ipak može dodati.
repeat-foreign = Ponavlja se kao { $amount } { $currency }, jednom preračunato po današnjem kursu. Dobićeš upozorenje ako se kurs promeni za više od 5 %.
repeat-backfill = Počinje u prošlosti. Troškovi dodati sada: { $count }.
add-and-repeat = Dodaj i ponavljaj
weekday-1 = ponedeljak
weekday-2 = utorak
weekday-3 = sreda
weekday-4 = četvrtak
weekday-5 = petak
weekday-6 = subota
weekday-7 = nedelja
recurring-title = Ponavljajući troškovi
recurring-strip = Ponavljajući troškovi: { $count }
recurring-next = Sledeći: { $name }, { $date }
recurring-to-confirm = Za potvrdu: { $count }
recurring-per-month = Mesečno, otprilike
recurring-your-share = Tvoj deo
recurring-active = Aktivni
recurring-paused = Pauzirani
recurring-finished = Završeni
recurring-paid-by = plaća { $name }
recurring-next-on = Sledeći { $date }
recurring-progress = { $done } od { $total }
recurring-rate-badge = Kurs promenjen za { $percent } %
recurring-empty = Još se ništa ne ponavlja. Izaberi „Ponavljaj” kad dodaješ trošak: kirija, pretplate, računi.
recurring-next-ones = Sledeći
recurring-added-so-far = Do sada dodato
recurring-set-up-by = Postavio/la
recurring-pause = Pauziraj
recurring-resume = Nastavi
recurring-stop = Prekini ponavljanje
recurring-stop-title = Prekinuti „{ $name }”?
recurring-stop-message = Više se neće ponavljati. Već dodati troškovi ostaju.
recurring-resume-title = Nastaviti „{ $name }”?
recurring-resume-message = Sledeći { $date }. Datumi propušteni tokom pauze neće biti dodati.
recurring-edit-title = Uredi ponavljajući trošak
recurring-edit-banner = Promene važe od { $date }. Već dodati troškovi ostaju kakvi jesu.
recurring-next-on-label = Sledeći
recurring-next-too-early = Sledeći datum mora biti posle poslednjeg već dodatog troška.
recurring-use-stop = Za završetak koristi „Prekini ponavljanje” na ponavljajućem trošku.
recurring-drift = Kurs { $currency } promenio se za { $percent } % od postavljanja. Svaki se i dalje dodaje kao { $amount } { $project_currency } (1 { $currency } = { $rate }). Po današnjem kursu bilo bi { $today_amount } { $project_currency }.
recurring-use-rate = Koristi današnji kurs
recurring-keep = Zadrži { $amount } { $currency }
recurring-added = Dodati ponavljajući troškovi: { $count }
recurring-blocks-removal = { $name } se još ne može ukloniti: deo je { $rules }. Skloni { $name } iz njih ili ih prekini pa ponovo sačuvaj.
history-recurring-added = Automatski dodato: { $name } ({ $date })
history-recurring-created = Ponavljajući trošak postavljen: { $name }
history-recurring-edited = Ponavljajući trošak izmenjen: { $name }
history-recurring-paused = Ponavljajući trošak pauziran: { $name }
history-recurring-resumed = Ponavljajući trošak nastavljen: { $name }
history-recurring-stopped = Ponavljajući trošak zaustavljen: { $name }
occurrence-recurring = Ponavljajući trošak
occurrence-auto = Automatski dodato iz ponavljajućeg troška.
occurrence-auto-next = Automatski dodato iz ponavljajućeg troška. Sledeći { $date }.
occurrence-auto-stopped = Automatski dodato iz ponavljajućeg troška koji je u međuvremenu prekinut.
occurrence-manage = Upravljaj
estimate-badge = Za potvrdu
planned-badge = Planirano
catch-up-add = Dodaj: { $day }
evening-reminder-offer = Podsetnik u { $time }?
evening-reminder-no = Ne, hvala
evening-reminder-yes = Da
evening-reminder-title = Večernji podsetnik
evening-reminder-time = Vreme podsetnika
evening-reminder-text = Neki trošak danas?
category-parts-title = Više kategorija
category-parts-single = Samo jedna
category-parts-add = Kategorija
category-parts-too-much = Kategorije zajedno dostižu ili premašuju ceo iznos.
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
wallet-deferred = Odloženo zaduženje
wallet-debit-day = Zaduženje dana
wallet-debit-on = Zaduženje { $day }. { $month }
wallet-paid-with = Plaćeno sa
wallet-archive = Arhiviraj
wallets-offline = Za upravljanje karticama i računima potrebna je veza. Ponovo se poveži i pokušaj opet.
wallets-error-name = Daj naziv.
wallets-error-missing = Ovo se u međuvremenu promenilo. Zatvori i pokušaj ponovo.
history-wallet-added = Dodata kartica ili račun: { $name }
history-wallet-edited = Izmenjena kartica ili račun: { $name }
history-wallet-archived = Arhivirana kartica ili račun: { $name }
expense-pending = Na čekanju
estimate-title = Iznos za potvrdu.
estimate-body = Dodato sa prethodnim iznosom. Unesi pravi kad ga saznaš.
estimate-confirm = Potvrdi iznos
apply-to = Primeni na
apply-this-only = Samo ovaj trošak
apply-and-next = Ovaj i sledeće
apply-and-next-hint = Ponavljajući trošak se menja od { $date }
apply-rule-failed = Trošak je sačuvan, ali ponavljajući trošak nije promenjen.
occurrence-delete-message = „{ $name }” od { $date } biće trajno izbrisan. Ponavljanje se nastavlja i ovaj datum se neće vratiti.
occurrence-delete-one = Izbriši samo ovaj
occurrence-delete-stop = Izbriši i prekini ponavljanje
error-recurring-clock = Sat ovog uređaja žuri. Proveri datum i vreme.
error-recurring-not-found = Ovaj ponavljajući trošak više ne postoji.
error-recurring-stale = Neko je u međuvremenu promenio ovaj ponavljajući trošak. Ponovo je učitan: proveri ga i ponovo sačuvaj.
error-too-many-recurring = Ovaj projekat već ima 50 ponavljajućih troškova. Prekini jedan koji ti više ne treba da bi dodao novi.
error-user-in-recurring = Ovaj učesnik je deo ponavljajućeg troška. Prvo ga skloni iz njega ili prekini trošak.

home-owed-to-you = Duguju ti
home-you-owe = Duguješ
home-details-show = Prikaži detalje
home-details-hide = Sakrij detalje
home-all-settled = Sve je izmireno
home-pay = Plati
home-remind = Podseti
home-remind-message = Mali podsetnik: u { $project } još ima neizmirenih povraćaja.
home-remind-sent = Podsetnik poslat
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
error-account-key-changed = Ključ tvog naloga promenjen je na drugom uređaju. Ponovo se prijavi da nastaviš.
settings-security = Bezbednost
settings-change-password-hint = Tvoji projekti i podaci ostaju kakvi jesu. Tvoji ostali uređaji biće odjavljeni.
change-password-title = Promeni svoju lozinku
change-password-current = Trenutna lozinka
change-password-new = Nova lozinka
change-password-confirm = Potvrdi novu lozinku
change-password-mismatch = Dve nove lozinke se ne podudaraju.
change-password-submit = Promeni lozinku
change-password-submitting = Menjam…
change-password-done = Lozinka promenjena. Tvoji ostali uređaji su odjavljeni.
error-rotation-incomplete = Tvoj nalog se u međuvremenu promenio. Pokušaj ponovo.
error-key-lifecycle-unavailable = Još nije dostupno: prvo svima treba najnovija verzija aplikacije.
compromised-title = Promeni lozinku i ključeve
compromised-body = Tvoja lozinka i ključevi naloga biće zamenjeni, a svi ostali uređaji odjavljeni. Tvoji prijatelji videće da se tvoj sigurnosni kod promenio: ponovo ga uporedite.
compromised-switch = Moja lozinka je možda otkrivena
compromised-switch-hint = Zamenjuje i ključeve tvog naloga.
compromised-recovery-note = Dobićeš novi ključ za oporavak.
compromised-submit = Zameni lozinku i ključeve
compromised-done = Lozinka i ključevi naloga su zamenjeni. Zamoli prijatelje da uporede tvoj novi sigurnosni kod.
friends-code-matches = Kod se podudara
friends-code-trusted = Kod potvrđen.
settings-recovery-key = Ključ za oporavak
settings-recovery-key-pending = Novi ključ ga zamenjuje { $when }. Nisi bio ti? Otkaži trenutnim ključem.
settings-recovery-key-pending-new = Tvoj novi ključ važi od { $when }.
recovery-key-cancel-replacement = Otkaži novi ključ
recovery-key-title = Tvoj ključ za oporavak
recovery-key-body = Zapiši ga ili sačuvaj tamo gde samo ti možeš da dođeš. Counted ne može ponovo da ga prikaže niti da ga vrati umesto tebe.
recovery-key-copy = Kopiraj
recovery-key-copied = Kopirano
recovery-key-save = Sačuvaj kao datoteku
recovery-key-print = Odštampaj
recovery-key-next = Nastavi
recovery-key-confirm-last = Da proveriš da li je ključ ispravno kopiran, upiši njegova poslednja 4 znaka.
recovery-key-confirm-mismatch = Znakovi se ne podudaraju. Proveri ih i pokušaj ponovo.
recovery-key-password-body = Upiši lozinku da sačuvaš ključ na nalog.
recovery-key-submit = Sačuvaj ključ
recovery-key-done = Ključ za oporavak sačuvan.
recovery-key-replacement-done = Novi ključ sačuvan. Zamenjuje trenutni za 72 sata; do tada trenutni još radi.
recovery-key-field = Ključ za oporavak
recovery-key-file-intro = Ključ za oporavak za Counted
recovery-key-cancel-done = Novi ključ je otkazan.
recovery-check-body = Upiši ili nalepi svoj ključ za oporavak jednom.
recovery-check-open-file = Otvori datoteku
recovery-check-done = Gotovo
compromised-new-key = Sačuvaj novi ključ za oporavak sada: zamenjuje stari.
pending-reset-title = Zatraženo ponovno postavljanje
pending-reset-body = Stupa na snagu { $when }. Nisi bio ti? Otkaži svojom lozinkom.
pending-reset-cancel = Otkaži ponovno postavljanje
pending-reset-cancelled = Ponovno postavljanje je otkazano.
undelivered-notice-title = Bezbednosni imejl nije poslat
undelivered-password-changed = Tvoja lozinka je promenjena
undelivered-recovery-key-set = Ključ za oporavak napravljen
undelivered-recovery-key-replacement = Zatražen novi ključ za oporavak
undelivered-reset-requested = Zatraženo ponovno postavljanje naloga
undelivered-reset-cancelled = Ponovno postavljanje otkazano
undelivered-account-recovered = Nalog vraćen
undelivered-reset-undone = Nalog vraćen u prethodno stanje
undelivered-account-disabled = Nalog deaktiviran
login-forgot = Zaboravljena lozinka?
forgot-title = Zaboravljena lozinka
forgot-body = Upiši svoju e-poštu. Ako ima nalog, šaljemo link za izbor nove lozinke.
forgot-submit = Pošalji link
forgot-sent = Ako ova adresa ima nalog, link je na putu. Ističe za 24 sata.
reset-title = Vrati svoj nalog
reset-with-key-body = Upiši ključ za oporavak i novu lozinku: sve se vraća kako je bilo.
reset-submit-key = Vrati moj nalog
reset-no-key = Nemam ključ za oporavak
reset-without-key-title = Ponovo postavi bez ključa za oporavak
reset-without-key-body = Tvoj nalog počinje ispočetka s novom lozinkom za 72 sata. Projekti se vraćaju s tvojih uređaja i linkova za deljenje; podešavanja, podaci za plaćanje i kodovi prijatelja ne. Do tada trenutna lozinka radi i može da otkaže ponovno postavljanje.
reset-name = Tvoje ime
reset-submit-request = Ponovo postavi moj nalog
reset-requested = Gotovo. Nova lozinka radi od { $when }. Do tada trenutna lozinka radi i može to da otkaže.
reset-pending-already = Ponovno postavljanje već čeka do { $when }. Novi zahtev pokreće 72 sata ispočetka.
recovered-done = Nalog je vraćen. Ostali uređaji su odjavljeni.
session-ended = Sesija je istekla. Prijavi se ponovo: tvoji projekti su i dalje ovde.
login-reset-undoable = Ovu lozinku je u poslednjih 30 dana zamenilo ponovno postavljanje. Ako ga nisi tražio, poništi ga: nalog se vraća kakav je bio.
login-undo-reset = Poništi ponovno postavljanje
reset-undone = Ponovno postavljanje je poništeno. Nalog je kao pre.
error-reset-pending = Nova lozinka radi kad ponovno postavljanje stupi na snagu, 72 sata nakon zahteva.
error-reset-blocks-key-change = Ponovno postavljanje ovog naloga je na čekanju. Ova promena ponovo radi kada ono stupi na snagu ili bude otkazano.
error-account-disabled = Ovaj nalog je izbrisan ubrzo nakon ponovnog postavljanja i čeka brisanje. Prethodna lozinka još može da poništi ponovno postavljanje.
error-deletion-held = Resetovanje ili promena ključa je na čekanju. Da obrišeš odmah, unesi ključ za oporavak koji si imao pre toga.
error-recovery-key-invalid = Ovaj ključ za oporavak ne otvara ovaj nalog.
error-recovery-key-held = Ovaj novi ključ još nije aktivan.
error-project-key-required = Ovaj projekat treba svoj ključ. Ponovo ga otvori preko linka za deljenje.
names-or = { $first } ili { $last }
participants-admin-badge = Admin
edit-project-succession = Ako u projektu ne ostane nijedan admin, ulogu preuzima osoba sa nalogom koja je najduže u projektu.
member-sheet-account = Član sa nalogom
member-actions = Radnje: { $name }
member-make-admin = Dodeli ulogu admina
member-make-admin-hint = Dobija mogućnost da promeni ključ projekta i ukloni članove.
member-made-admin = { $name } sada ima ulogu admina.
group-security = Bezbednost projekta
group-security-admin = Bezbednost projekta · imaš ulogu admina
group-rotate = Promeni ključ projekta
group-rotate-hint = Ako je link projekta procureo: oni koji imaju stari link gube pristup projektu.
group-remove = Ukloni nekoga iz projekta
group-remove-hint = Oduzima pristup i istovremeno menja ključ.
group-admins-only = Samo za admine.
group-admins-only-account = Samo za admine, koji imaju nalog.
group-ask-admin = Pitaj admina projekta: { $names }.
group-ask-admins = Pitaj admine projekta: { $names }.
group-ask-an-admin = Pitaj nekog od admina projekta.
group-with-account = Sa nalogom
group-free = Besplatno
group-sign-in-hint = Admin projekta ({ $names }) ti zatim može dodeliti ulogu.
group-sign-in-hint-any = Admin projekta ti zatim može dodeliti ulogu.
group-no-admin = Ovaj projekat nema admina, pa se njegov ključ ne može promeniti.
group-hide = Sakrij nekoga
group-hide-hint = Skriva osobu sa spiskova bez oduzimanja pristupa: link i ključ i dalje rade.
group-recreate-hint = Ovaj projekat nema admina. Da nekoga ukloniš, napravi novi projekat.
group-recreate = Napravi novi projekat
group-no-admin-yet = Ovaj projekat još nema admina.
group-creator-hint = Samo ti možeš da postaneš admin ovog projekta, ako napraviš nalog.
group-creator-elsewhere-hint = Samo osoba koja je napravila projekat može da postane njegov admin, ako napravi nalog. U suprotnom, napravi novi projekat da nekoga ukloniš.
member-revoke-admin = Oduzmi ulogu admina
member-revoke-admin-hint = Više neće moći da menja ključ projekta niti da uklanja članove.
member-revoked-admin = { $name } više nema ulogu admina.
member-step-down = Prestani da budeš admin
member-step-down-hint = Više nećeš moći da menjaš ključ projekta niti da uklanjaš članove.
member-stepped-down = Više nemaš ulogu admina.
member-remove = Ukloni iz projekta
member-remove-hint = Menja ključ projekta: { $name } više neće moći da čita ništa novo.
member-hide = Sakrij sa spiskova
error-user-not-admin = Ovaj član nije admin.
error-creator-proof-invalid = Ovaj uređaj nije napravio ovaj projekat.
error-project-has-admin = Ovaj projekat već ima admina.
error-stale-rev = Ovo je u međuvremenu promenjeno na drugom uređaju. Pokušaj ponovo.
error-rev-required = Za čuvanje ove promene potrebna je novija verzija aplikacije. Ažuriraj aplikaciju.
participants-reloaded = Neko je u međuvremenu promenio učesnike. Ponovo su učitani: proveri ih i ponovo sačuvaj.
participants-reload-unreadable = Neke učesnike nije moguće pročitati na ovom uređaju, pa promene učesnika nisu sačuvane. Ponovo otvori projekat.
error-not-project-admin = To mogu da urade samo admini projekta.
error-user-not-claimed = Ova osoba nema nalog, pa ne može da bude admin.
error-project-key-rotated = Ključ projekta je promenjen. Zatraži novi link od člana.
error-project-rotating = Ključ projekta se upravo menja. Pokušaj ponovo za trenutak.
error-rotation-expired = Promena ključa je trajala predugo i otkazana je. Počni ispočetka.
error-rotation-rows-changed = Projekat se promenio tokom promene ključa. Počni ispočetka.
project-rotated-title = Više nemaš pristup ovom projektu
project-rotated-body = Ključ ovog projekta je promenjen. Zatraži novi link od admina projekta.
store-locked-title = Tvoji sačuvani podaci su zaključani
store-locked-body = Counted nije mogao da otvori podatke sačuvane na ovom telefonu. Otključaj telefon pa pokušaj ponovo.
store-lost-title = Ovaj telefon je izgubio ključ svojih podataka
store-lost-body = Counted više ne može da otvori podatke sačuvane na ovom telefonu. Resetuj ga da kreneš ispočetka: projekti sačuvani na tvom nalogu vraćaju se kad se prijaviš.
store-retry = Pokušaj ponovo
store-reset = Resetuj ovaj telefon
store-reset-warning = Projekti koji nisu sačuvani na nalogu biće zauvek izgubljeni.
store-reset-confirm = Resetuj i izgubi ih
store-memory-title = Ovaj telefon ne može da zaštiti tvoje podatke
store-memory-body = Counted na njemu ništa ne čuva. Prijavi se svaki put kad otvoriš aplikaciju i tvoji projekti su tu.
set-aside-title = Pronađeni projekti koji nedostaju: { $count }
set-aside-delete-title = Obrisati ove projekte?
set-aside-delete-message = Ovaj uređaj će ih trajno izgubiti.
project-rotated-open-link = Otvori link
rotation-remove-title = Ukloniti { $name } iz projekta?
rotation-rotate-title = Promeniti ključ projekta?
rotation-remove-body = Uklanjanje člana znači pravljenje novog ključa. Novi link će trebati podeliti sa osobama bez naloga.
rotation-rotate-body = Ko ima stari link, gubi pristup projektu. Novi link će trebati podeliti sa osobama bez naloga.
rotation-boxed =
    { $count ->
        [0] Nijedan drugi član neće automatski dobiti ključ
        [one] Ključ će automatski dobiti { $count } član
        [few] Ključ će automatski dobiti { $count } člana
       *[other] Ključ će automatski dobiti { $count } članova
    }
rotation-by-link-title = Osobe kojima ćeš morati da pošalješ novi link
rotation-by-link-hint = Te osobe nemaju nalog. Poslaćeš im link odmah nakon toga.
rotation-names-and = { $first } i { $last }
rotation-names-and-others = { $names } i još { $count }
rotation-confirm-remove = Ukloni i promeni ključ
rotation-confirm-rotate = Promeni ključ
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
rotation-done-removed = { $name } više nije deo projekta.
rotation-done-rotated = Ključ projekta je promenjen.
rotation-done-boxed =
    { $count ->
        [0] Ključ nije automatski poslat nijednom drugom članu.
        [one] Ključ je automatski poslat { $count } članu.
        [few] Ključ je automatski poslat { $count } članovima.
       *[other] Ključ je automatski poslat { $count } članovima.
    }
rotation-new-link =
    { $count ->
        [0] Novi link projekta
        [one] Novi link za slanje · { $count } osoba bez naloga
        [few] Novi link za slanje · { $count } osobe bez naloga
       *[other] Novi link za slanje · { $count } osoba bez naloga
    }
rotation-link-renewed = Link je uspešno obnovljen.
security-securing = Osiguravanje…
login-securing-finish = Završi na korišćenom uređaju.
login-securing-recovery = Koristi ključ za oporavak
login-securing-reset = Resetuj lozinku
security-recovery-check = Za proveru
fault-title = Problem sa serverom
fault-waiting = Čekanje
fault-ask-link = Zatraži link
fault-replace-keys = Zameni ključeve
fault-ask-message = Možeš li mi ponovo poslati link za „{ $name }”?
fault-to-redo = Treba ponoviti
fault-redo-remove = Ukloni: { $name }
manifest-key-change = Ključ se menja
manifest-member-check = Čeka se član
history-key-changed = Ključ projekta promenjen
history-member-removed = { $name } više nije deo projekta
history-claim-converted = Veza s nalogom ažurirana: { $name }
project-rotated-row-hint = Ključ je promenjen. Zatraži novi link.

## Settings and Friends redesign (docs/plans/friends-settings-redesign.md)
settings-group-sharing = Deljenje
settings-group-help = Pomoć i informacije
settings-recovery-key-created = Napravljen
settings-recovery-key-missing = Treba napraviti
settings-recovery-key-replacing = Zamena na čekanju
settings-password = Lozinka
settings-recovery-key-footnote = Bez ključa za oporavak zaboravljena lozinka briše tvoja podešavanja, podatke za plaćanje i kodove prijatelja.
erase-device-row = Obriši ovaj uređaj
erase-device-row-hint = Odjavljuje te i briše podatke sačuvane na ovom uređaju.
account-delete-hint = Odmah i trajno.
settings-open-source = Otvoreni kod, AGPL-3.0
settings-upsell-short = Bez naloga tvoji projekti ostaju na ovom uređaju. Sa nalogom te prate svuda, šifrovani.
settings-locked-group = Sa nalogom
settings-locked-payment-short = Vide ga oni koji ti duguju
payment-methods-title = Načini plaćanja
payment-methods-row-hint = Deljeno sa prijateljima
payment-methods-intro = Deljeno sa prijateljima. Šifrovano tvojim nalogom.
payment-methods-footnote = Način plaćanja se deli (najviše 20) sa članovima tvojih projekata na kartici Izmirenje.
payment-method-shared-pill = Deljeno
payment-method-share-groups = Deli u svojim grupama
payment-method-label-optional = Naziv (opciono)
payment-method-delete-confirm-title = Obrisati ovaj način plaćanja?
payment-method-delete-confirm-message = { $name } se više neće prikazivati u tvojim projektima.
payment-methods-empty-title = Nema načina plaćanja
payment-methods-empty-body = Dodaj svoj IBAN ili aplikaciju za plaćanje: videće ga oni koji ti duguju.
payment-method-masked = { $kind } koji se završava na { $last }
friends-to-check = Za proveru
friends-code-changed-row = Njegov kod se promenio
friends-own-code = Tvoj sigurnosni kod
friends-own-code-hint = Tvoji prijatelji vide ovaj kod kad otvore tvoju stranicu. Ako je i kod njih isti, stvarno pozivaju tebe.
friends-received = Primljeno
friends-received-on = Primljeno { $date }
friends-pending = Na čekanju
friends-from-project = Iz projekta
friends-accept-label = Prihvati zahtev od { $email }
friends-decline-label = Odbij zahtev od { $email }
friends-send = Pošalji
friends-sent-hint = Još nema nalog? Javi joj: poruka je poziva da se registruje sa ovom adresom.
friends-add-shares = Ova osoba će videti tvoje ime i adresu: { $name }, { $email }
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
name-not-shown = Ovo ime ne može da se prikaže. Promeni ga.
friends-mail-checkbox = Pošalji i pozivnicu imejlom
friends-mail-helper = E-pošta nije end-to-end šifrovana i obrađivaće je naš provajder. Tvoja adresa će se pojaviti u poslatoj poruci.
friends-mail-learn-more = Saznaj više
friends-sent-mail-hint = Counted šalje imejl na ovu adresu, osim ako je nedavno dobila pozivnicu ili se odjavila.
friends-sent-private-hint = Ništa nije napustilo šifrovanje.
friends-add-another = Dodaj još nekoga
unsubscribe-title = Pozivnice imejlom
unsubscribe-body = Zaustaviti sve pozivnice imejlom od Counted na ovu adresu? Prijatelji i dalje mogu da te pozovu u aplikaciji.
unsubscribe-kept = Kako bi se ovaj izbor poštovao, Counted čuva otisak adrese, nikada samu adresu.
unsubscribe-confirm = Nikad mi ne šalji pozivnice imejlom
unsubscribe-done = Gotovo. Counted više neće slati pozivnice imejlom na ovu adresu.
friends-their-code = Njegov sigurnosni kod
friends-code-compare-hint = Pročitajte ga zajedno. Mora da vidi isti kod na vrhu svoje stranice Prijatelji.
friends-no-key-hint = Još nije spremno: njegov ključ se pravi kad sledeći put otvori Counted. Do tada ne možeš da ga pozoveš.
friends-remove-row = Ukloni iz mojih prijatelja
friends-new-code = Novi kod
friends-key-changed-hint-short = Proverite ovaj kod zajedno, van ove aplikacije. Do tada su pozivnice s njim blokirane.
friends-kem-changed-title = Njegov ključ je zamenjen
friends-kem-changed-body = Postkvantni deo njegovog ključa se promenio, ali njegov kod nije. Zaštita naloga menja oboje, pa je neko možda podmetnuo ovaj ključ. Pozivnice s njim ostaju blokirane.
friends-kem-changed-hint = Možeš da ga ukloniš, pa da pošalješ novi zahtev: njegov ključ će ponovo biti zakačen.
friends-key-unsigned-body = Njegovi ključevi ne odgovaraju njegovom kodu. Pozivnice s njim ostaju blokirane.
friends-compare-again = Uporedi ponovo
friends-verified = Provereno
friends-verified-hint = Svaka promena ključa traži da ponovo uporediš.
friends-qr = QR kod
friends-qr-scan = Skeniraj njihov QR
friends-qr-match = Kodovi se poklapaju
friends-qr-mark = Označi kao provereno
friends-qr-mismatch = Kodovi se razlikuju
friends-qr-none = Kod nije pronađen
friends-pending-sheet = Zahtev poslat, na čekanju.
friends-withdraw-row = Otkaži zahtev
friends-empty-title = Još nema prijatelja
friends-empty-body = Dodaj nekoga imejlom, pa ga pozovi u projekat bez deljenja linka.
friends-requests-empty-title = Nema zahteva
friends-requests-empty-body = Ovde se prikazuju zahtevi koje primaš i šalješ.
friends-code-hidden = Tvoj kod je sakriven.
friends-code-hidden-body = Ključ poslat za tvoj nalog ne odgovara ovom uređaju. Pozivnice su ovde isključene.

### Link preview

share-preview-title = Naši troškovi na Countedu
share-preview-description = Otvori link da vidiš troškove i ko koliko duguje. Bez naloga, šifrovano na tvom uređaju.

### Currency names

currency-EUR = Evro
currency-AED = Dirham UAE
currency-AFN = Avganistanski avgani
currency-ALL = Albanski lek
currency-AMD = Jermenski dram
currency-AOA = Angolska kvanza
currency-ARS = Argentinski pezos
currency-AUD = Australijski dolar
currency-AWG = Arubanski florin
currency-AZN = Azerbejdžanski manat
currency-BAM = Bosanskohercegovačka konvertibilna marka
currency-BBD = Barbadoški dolar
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
currency-BYN = Beloruska rublja
currency-BZD = Beliski dolar
currency-CAD = Kanadski dolar
currency-CDF = Kongoanski franak
currency-CHF = Švajcarski franak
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
currency-ETB = Etiopijski bir
currency-FJD = Fidžijski dolar
currency-FKP = Folklandska funta
currency-GBP = Britanska funta
currency-GEL = Gruzijski lari
currency-GHS = Ganski sedi
currency-GIP = Gibraltarska funta
currency-GMD = Gambijski dalasi
currency-GNF = Gvinejski franak
currency-GTQ = Gvatemalski kecal
currency-GYD = Gvajanski dolar
currency-HKD = Hongkonški dolar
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
currency-KPW = Severnokorejski von
currency-KRW = Južnokorejski von
currency-KWD = Kuvajtski dinar
currency-KYD = Kajmanski dolar
currency-KZT = Kazahstanski tenge
currency-LAK = Laoski kip
currency-LBP = Libanska funta
currency-LKR = Šrilančanska rupija
currency-LRD = Liberijski dolar
currency-LSL = Lesotski loti
currency-LYD = Libijski dinar
currency-MAD = Marokanski dirham
currency-MDL = Moldavski lej
currency-MGA = Malgaški arijari
currency-MKD = Makedonski denar
currency-MMK = Mjanmarski kjat
currency-MNT = Mongolski tugrik
currency-MOP = Makaoska pataka
currency-MRU = Mauritanska ogija
currency-MUR = Mauricijska rupija
currency-MVR = Maldivska rufija
currency-MWK = Malavijska kvača
currency-MXN = Meksički pezos
currency-MYR = Malezijski ringit
currency-MZN = Mozambički metikal
currency-NAD = Namibijski dolar
currency-NGN = Nigerijska naira
currency-NIO = Nikaragvanska kordoba
currency-NOK = Norveška kruna
currency-NPR = Nepalska rupija
currency-NZD = Novozelandski dolar
currency-OMR = Omanski rijal
currency-PAB = Panamska balboa
currency-PEN = Peruanski sol
currency-PGK = Papuanska kina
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
currency-SHP = Funta Svete Jelene
currency-SLE = Sijeraleonski leone
currency-SOS = Somalijski šiling
currency-SRD = Surinamski dolar
currency-SSP = Južnosudanska funta
currency-STN = Saotomska dobra
currency-SVC = Salvadorski kolon
currency-SYP = Sirijska funta
currency-SZL = Svazilendski lilangeni
currency-THB = Tajlandski bat
currency-TJS = Tadžikistanski somon
currency-TMT = Turkmenistanski manat
currency-TND = Tuniski dinar
currency-TOP = Tonganska panga
currency-TRY = Turska lira
currency-TTD = Trinidadskotobaški dolar
currency-TWD = Novi tajvanski dolar
currency-TZS = Tanzanijski šiling
currency-UAH = Ukrajinska grivna
currency-UGX = Ugandski šiling
currency-USD = Američki dolar
currency-UYU = Urugvajski pezos
currency-UZS = Uzbekistanski som
currency-VES = Venecuelanski bolivar
currency-VND = Vijetnamski dong
currency-VUV = Vanuatski vatu
currency-WST = Samoanska tala
currency-XAF = Centralnoafrički franak
currency-XCD = Istočnokaripski dolar
currency-XCG = Caribbean Guilder
currency-XOF = Zapadnoafrički franak
currency-XPF = CFP franak
currency-YER = Jemenski rijal
currency-ZAR = Južnoafrički rand
currency-ZMW = Zambijska kvača
currency-ZWG = Zimbabwe Gold
badges-title = Moje značke
badges-row-count = { $earned } od { $total }
badges-collection = Moja kolekcija
badges-family-discovery = Otkrivanje
badges-family-security = Bezbednost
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
badge-touriste-how = Dodaj trošak u valuti različitoj od valute projekta, na primer u Moji troškovi.
badge-recurrent = Ponavljanje
badge-recurrent-how = Napravi ponavljajući trošak.
badge-demenagement = Selidba
badge-demenagement-how = Uvezi projekat iz Tricounta.
badge-archiviste = Arhiva
badge-archiviste-how = Izvezi projekat kao CSV ili JSON.
badge-hors-ligne = Van mreže
badge-hors-ligne-how = Izmeni projekat bez veze: izmena se šalje čim ponovo budeš na mreži.
badge-sur-mesure = Po meri
badge-sur-mesure-how = Napravi sopstvenu kategoriju.
badge-cle-de-secours = Rezervni ključ
badge-cle-de-secours-how = Sačuvaj ključ za oporavak: njime vraćaš svoje projekte ako zaboraviš lozinku.
badge-code-verifie = Kod proveren
badge-code-verifie-how = Potvrdi bezbednosni kod prijatelja nakon promene ključa.
badge-cle-changee = Ključ promenjen
badge-cle-changee-how = Promeni prvi ključ projekta.
badge-a-plusieurs = U društvu
badge-a-plusieurs-how = Neko se svojim nalogom pridruži jednom od tvojih projekata.
badge-premier-ami = Prvo prijateljstvo
badge-premier-ami-how = Dodaj nekoga za prijatelja.
badge-coordonnees-partagees = Podaci podeljeni
badge-coordonnees-partagees-how = Podeli način plaćanja sa prijateljima.
badge-premier-budget = Prvi budžet
badge-premier-budget-how = Postavi budžet u Moji troškovi.
badge-budget-tenu = Budžet ispoštovan
badge-budget-tenu-how = Ceo mesec ostani ispod svih budžeta u Moji troškovi.
badges-shown = Prikazana značka
badges-shown-none = Nijedna
badges-shown-hint = Vidljiva ostalim članovima tvojih zajedničkih projekata. Podrazumevano nijedna.
badge-premiere-heure = Od početka
badge-premiere-heure-how = Nalog napravljen pre 1. januara 2027.
badge-anniversaire = Godišnjica
badge-anniversaire-how = Godine na Countedu: { $years }
badge-shown-note = Ne govori ništa o nečijoj pouzdanosti i ne daje nikakva prava u projektu.
members-title = Članovi
members-hint = Dodirni značku za detalje.
members-add = Dodaj
members-share-link = Podeli link
members-add-confirm = Dodaj { $count }
members-added = { $count ->
    [one] Član dodat
    [few] { $count } člana dodata
   *[other] { $count } članova dodato
}
members-add-friend = Prijatelj

# First project (docs/plans/onboarding-ux.md)
onboarding-question = Odakle početi?
onboarding-share = Podeli sa prijateljima
onboarding-track = Prati svoje troškove
personal-signedout-title = Tvoji troškovi, samo za tebe
personal-signedout-line = U besplatnom, šifrovanom nalogu.
personal-signedout-login = Već imam nalog
me-sign-in-title = Prijavi se ponovo
me-sign-in-line = Da otvoriš svoje troškove na ovom uređaju.
me-restart = Počni ispočetka
add-project-currency-fixed = Određuje se pri pravljenju.
add-project-next = Dalje
add-project-people-title = Učesnici
add-project-me-placeholder = Tvoje ime
participants-with = Sa
participants-guest-name = Ime
participants-from-friends = Iz mojih prijatelja
project-invite-title = Pozovi učesnike

santa-title-tag = Tajni Deda Mraz besplatno, bez imejla · Counted
santa-meta-description = Organizuj Tajnog Deda Mraza za 2 minuta: besplatno izvlačenje bez naloga i imejla, parovi koji se izbegavaju i po jedan link za svakog.
santa-h1 = Izvlačenje za Tajnog Deda Mraza
santa-subtitle = Besplatno izvlačenje imena, za 2 minuta.
santa-chip-no-email = Bez imejla
santa-chip-no-account = Bez naloga
santa-chip-nothing-stored = Ništa se ne čuva
santa-app-link = Aplikacija
santa-step-event = 1 · Događaj
santa-step-people = 2 · Učesnici
santa-step-draw = 3 · Izvlačenje
santa-event-name = Naziv
santa-event-name-placeholder = Porodični Božić
santa-event-date = Datum
santa-event-budget = Budžet
santa-event-budget-placeholder = 3000 din
santa-rules = Pravila za sve
santa-optional = (opciono)
santa-rule-main = Ručno pravljeno
santa-rule-occasion = Polovno je u redu
santa-rule-devine = Pogađamo ko je šta poklonio
santa-rule-emballage = Ambalaža za višekratnu upotrebu
santa-rule-mot = Dodaj kratku poruku
santa-rule-other = Još nešto? (npr. tema: retro)
santa-next = Dalje
santa-back = Nazad
santa-local-note = Ništa ne napušta tvoj pregledač: izvlačenje se odvija na tvom uređaju.
santa-organiser-in = I ja učestvujem
santa-organiser-name = Tvoje ime
santa-me = (ja)
santa-add-person = Dodaj ime
santa-add = Dodaj
santa-remove = Ukloni { $name }
santa-pairs = Parovi koji se izbegavaju
santa-pairs-hint = Ove dve osobe neće izvući jedna drugu.
santa-pair = { $a } i { $b }
santa-pair-add = Dodaj
santa-pair-remove = Ukloni ovaj par
santa-min-people = Najmanji broj osoba: { $count }.
santa-problem-event = Daj ime događaju.
santa-problem-name = Nedostaje ime.
santa-problem-few = Potrebne su bar 4 osobe.
santa-problem-many = Najviše 50 osoba.
santa-problem-same = Dve osobe imaju isto ime.
santa-problem-no-draw = Izvlačenje nije moguće: ukloni jedan par koji se izbegava.
santa-kind = Kakvo izvlačenje?
santa-kind-secret = Tajno
santa-kind-revealed = Sve otkriveno
santa-per-person = Svako daruje
santa-one-person = 1 osobu
santa-two-people = 2 osobe
santa-summary = Učesnici: { $count }
santa-draw = Izvuci imena
santa-drawn = Imena izvučena
santa-drawn-text = Izvlačenje je gotovo, sada svakome možeš da pošalješ njegov link.
santa-see-mine = Vidi svoj
santa-share = Podeli
santa-copy = Kopiraj link za { $name }
santa-sent = Poslato
santa-copied = Link kopiran.
santa-links-note = Linkovi ostaju u ovom pregledaču. Vrati se na ovu stranicu da ih ponovo pošalješ.
santa-redraw = Izvuci ponovo
santa-redraw-warning = Već poslati linkovi prikazaće staro izvlačenje. Dodirni ponovo da potvrdiš.
santa-new = Novo izvlačenje
santa-share-message = { $name }, evo tvog linka za Tajnog Deda Mraza „{ $event }”. Ako se ne otvori, otvori ga u pregledaču.
santa-you-give = { $name }, tvoj poklon je za
santa-and = { $a } i { $b }
santa-keep-secret = Čuvaj tajnu! Ovaj link je samo tvoj, ne prosleđuj ga.
santa-all-pairs = Ko koga daruje
santa-cta-title = Delite račun za večeru?
santa-cta-text = Counted vodi računa.
santa-cta = Otkrij
santa-organise-mine = Organizuj svoje izvlačenje
santa-bad-link = Ovaj link nije potpun. Zatraži ga ponovo od organizatora.
santa-how = Kako funkcioniše
santa-how-1-title = Dodaj imena
santa-how-1 = I parove koji se izbegavaju, ako treba. Najmanje 4 osobe.
santa-how-2-title = Izvuci
santa-how-2 = Tajno ili sve otkriveno. Svako obraduje 1 ili 2 osobe.
santa-how-3-title = Pošalji linkove
santa-how-3 = Preko WhatsAppa, SMS-a ili čega god želiš. Svako vidi samo svoj.
santa-faq = Pitanja
santa-faq-email-q = Da li mi treba imejl adresa?
santa-faq-email-a = Ne. Linkove šalješ ti, preko aplikacije za poruke po izboru.
santa-faq-organiser-q = Može li i organizator da učestvuje?
santa-faq-organiser-a = Da. Njegov ekran prikazuje samo njegov rezultat.
santa-faq-seen-q = Šta vi vidite od našeg izvlačenja?
santa-faq-seen-a = Ništa. Izvlačenje se odvija u tvom pregledaču i svaki rezultat putuje u linku, koji naš server nikada ne prima.
santa-faq-lost-q = Šta ako izgubim linkove?
santa-faq-lost-a = Ostaju 30 dana u pregledaču u kom je obavljeno izvlačenje. Inače, izvuci ponovo.
santa-pair-start = Par koji se izbegava
santa-you = (ti)
santa-intro = Izvlačenje imena za razmenu poklona, za 2 minuta. Svako dobija svoj link i saznaje kome daje poklon.
santa-tick-free = Besplatno, bez naloga, bez imejl adrese
santa-tick-pairs = Parovi koji se izbegavaju: par nikad ne izvlači jedno drugo
santa-tick-private = Izvlačenje se odvija u tvom pregledaču: mi ništa ne vidimo
santa-banner-title = Delite božićnu večeru?
santa-banner-text = Counted deli troškove među prijateljima. Šifrovano, besplatno.
santa-banner-cta = Otkrij Counted
santa-nav-features = Funkcije
santa-nav-guides = Vodiči
santa-nav-help = Pomoć
santa-open-app = Otvori aplikaciju
santa-copied-mark = Kopirano
santa-copy-short = Kopiraj
widget-pick = Izaberi projekat
widget-pick-action = Izaberi
widget-gone = Projekat nije dostupan
widget-new-month = Novi mesec
widget-open = Otvori
widget-sheet-title = Vidžet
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
boot-old-title = Ovaj pregledač je prestar za Counted
boot-old-continue = Ipak nastavi
engine-old-title = Ažuriraj Android System WebView da koristiš Counted
error-certificate = Bezbedna veza nije moguća. Proveri datum i vreme na telefonu ili probaj drugu mrežu.
undo = Opozovi
category-group-with = Grupiši sa…
category-group-title = Grupiši „{ $name }”
category-group-confirm = Grupiši
category-group-joined = „{ $name }” se računa uz „{ $parent }”
category-group-count =
    { $count ->
        [one] { $count } kategorija
        [few] { $count } kategorije
       *[other] { $count } kategorija
    }
category-group-head = glavna
category-group-about = O grupisanju
category-group-about-body = Kategorije su grupisane samo u statistici. Projekti zadržavaju nazive.
category-group-separate = Razdvoji
category-group-separate-name = Izdvoji „{ $name }”
category-group-separate-all = Razdvoji sve
category-group-separated = „{ $name }” izdvojena
category-group-separated-all =
    { $count ->
        [one] { $count } kategorija izdvojena
        [few] { $count } kategorije izdvojene
       *[other] { $count } kategorija izdvojeno
    }
category-group-counted = računa se uz „{ $name }”
category-group-counted-title = U Svim projektima se računa uz
category-group-only-you = Samo ti ovo vidiš
charts-own-projects =
    { $count ->
        [one] { $count } projekat
        [few] { $count } projekta
       *[other] { $count } projekata
    }
bulk-select = Izaberi
bulk-selected =
    { $count ->
        [one] { $count } izabran
        [few] { $count } izabrana
       *[other] { $count } izabranih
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
