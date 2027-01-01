# Magyar. Teljes, a jogi szövegek (legal-, terms-, privacy-) kivételével, amelyek csak angolul és
# franciául léteznek, és üzenetenként az en.ftl-re esnek vissza.

### Common

loading = Betöltés…
cancel = Mégse
discard-title = Elveted a módosításokat?
discard-message = Amit beírtál, elvész.
discard = Elvetés
confirm = Megerősítés
retry = Újra
delete = Törlés
back = Vissza
language = Nyelv
theme = Téma
theme-light = Világos
theme-dark = Sötét
theme-system = Rendszer
theme-hint-device = Csak ezen az eszközön van mentve.
theme-hint-system = Az eszköz megjelenését követi.

### Navigation

nav-main = Főnavigáció
nav-projects = Projektek
nav-charts = Statisztika
nav-settings = Beállítások
nav-personal = Saját
nav-friends-requests = { $count ->
    [one] { $count } kérelem
   *[other] { $count } kérelem
}
nav-friends-codes = { $count ->
    [one] { $count } ellenőrizendő kód
   *[other] { $count } ellenőrizendő kód
}
settings-waiting = befejezésre vár
dock-notice-title = Változik az alsó sáv
dock-notice-personal = Saját lap
dock-notice-friends = Barátok lap
dock-notice-charts = A Projektek oldal és minden projekt tetején
dock-notice-settings = A Projektek oldal jobb felső sarkában

### Connectivity

offline-banner = Offline
offline-pending =
    { $count ->
        [one] { $count } függőben
       *[other] { $count } függőben
    }

sync-conflict-edit = Ütközés: „{ $name }” szerkesztése nem sikerült (a tétel törölve). Kihagyva.
sync-conflict-other = Ütközés: a művelet „{ $name }” tételen nem sikerült (a tétel törölve). Kihagyva.
sync-error = Szinkronizálási hiba: { $reason }
sync-held = A(z) „{ $name }” módosítását nem sikerült elküldeni. Ezen az eszközön marad.
sync-held-unnamed = Egy módosítást nem sikerült elküldeni. Ezen az eszközön marad.
sync-storage-full = Az eszköz tárhelye megtelt: a szinkronizálás leállt. A módosításaid itt maradnak, és később lesznek elküldve.
queue-not-saved = Ezt a módosítást nem sikerült menteni ezen az eszközön. Semmi sem változott.
unsent-title = El nem küldött módosítások
unsent-row-hint = Ezeket a módosításokat most nem lehet elküldeni erről az eszközről. Itt maradnak, amíg el nem küldhetők, vagy amíg el nem veted őket.
unsent-body = Koppints egy módosításra az elvetéséhez.
unsent-body-choice = Koppints egy módosításra a megtekintéséhez vagy elvetéséhez.
unsent-unnamed = Név nélküli módosítás
unsent-discard-title = Elveted ezt a módosítást?
unsent-discard-message = Törlődik erről az eszközről, és soha nem lesz elküldve.
unsent-discard-failed = Ezt a módosítást nem sikerült elvetni: az eszköz tárhelye megtelt.
choice-toast = A(z) „{ $name }” módosításodat nem sikerült elküldeni: a döntésedre vár.
choice-toast-unnamed = Egy módosítást nem sikerült elküldeni: a döntésedre vár.
choice-badge = Döntésre vár
choice-unsent-waiting = A döntésedre vár
choice-unsent-discard-only = Csak elvethető
choice-kind-edit = Kiadás módosítása
choice-kind-delete = Kiadás törlése
choice-kind-add = Új kiadás
choice-kind-project = Projekt módosítása
choice-conflict-title = Mit szeretnél megtartani?
choice-conflict-body = Ugyanezt módosították a projektben, mielőtt a módosításodat el lehetett volna küldeni. Minden résznél válaszd ki, mit tartasz meg. Addig a módosításod ezen az eszközön marad.
choice-part-money = Összeg és felosztás
choice-part-project = Név és leírás
choice-part-newer = Ez a rész itt nem jeleníthető meg. Frissítsd az alkalmazást, hogy választhass.
choice-theirs = Most a projektben
choice-theirs-by = Módosította: { $name }
choice-mine = A te módosításod
choice-keep-mine = Az enyém megtartása
choice-keep-theirs = A projektben lévő megtartása
choice-keep-theirs-hint = Az erre a részre vonatkozó módosításod elvetésre kerül.
choice-pick-each = Minden résznél válaszd ki, mit tartasz meg.
choice-apply = Választásaim alkalmazása
choice-discard-mine = Módosításom elvetése
choice-changed-again = Ezt a kiadást a választásod óta újra módosították a projektben. Válassz újra.
choice-gone-title = Ezt a kiadást törölték
choice-gone-body = Törölték, mielőtt a módosításodat el lehetett volna küldeni, és törölve is marad. Ha még szükséged van rá, másold ki, amit beírtál, vagy adj hozzá egy új kiadást.
choice-gone-new-title = Ezt a kiadást nem sikerült hozzáadni
choice-gone-new-body = A projektet törölték, vagy már nem vagy a tagja. Ha még szükséged van a kiadásra, másold ki, amit beírtál.
choice-gone-project-title = Ezt a projektet törölték
choice-gone-project-body = Törölték, mielőtt a módosításodat el lehetett volna küldeni, és törölve is marad. Itt a projekt úgy, ahogy ez az eszköz látta, a módosításoddal.
choice-entered = Amit beírtál
choice-copy-all = Összes másolása
choice-copy-value = Érték másolása
choice-discard = Módosítás elvetése
choice-remove-title = Ezt a kiadást módosították
choice-remove-body = A projektben módosították, mielőtt a törlésedet el lehetett volna küldeni. Itt a kiadás úgy, ahogy most van.
choice-remove-keep = Kiadás megtartása
choice-remove-anyway = Törlés mégis
choice-remove-confirm-title = Törlöd ezt a kiadást?
choice-remove-confirm-body = Ez a törlés a megerősítésedre vár. Itt a kiadás úgy, ahogy most van.
choice-move-body = A projektben módosították, mielőtt az áthelyezésedet el lehetett volna küldeni. Semmi sem lett áthelyezve. Itt a kiadás úgy, ahogy most van. Ha mégis áthelyezed, az a módosítás elvész.
choice-move-cancel = Áthelyezés visszavonása
choice-move-anyway = Áthelyezés mégis
choice-moved-body = Átmásoltuk ide: „{ $project }”, majd itt módosították, mielőtt ebből a projektből el lehetett volna távolítani. Egyelőre mindkét projektben szerepel. Itt az ebben a projektben lévő kiadás úgy, ahogy most van. Ha mégis áthelyezed, az a módosítás elvész.
choice-part-status = Állapot
choice-on-device = Ezen az eszközön
choice-on-device-body = Ez a módosítás a megerősítésedre vár. Minden résznél válaszd ki, mit tartasz meg. Addig a módosításod ezen az eszközön marad.
choice-unreadable-expense = Ezt a kiadást most nem lehet ellenőrizni. Próbáld újra, ha online leszel.
choice-unreadable-project = Ezt a projektet most nem lehet ellenőrizni. Próbáld újra, ha online leszel.
choice-nothing-left = Már nem volt mit elvetni: ezt a módosítást már elküldték vagy elvetették.

### Errors

error-network = A szerver nem érhető el. Ellenőrizd az internetkapcsolatot.
error-rate-limited = A szerver túlterhelt. Próbáld újra egy kicsit később.
error-generic = Valami hiba történt. Próbáld újra.

error-invalid-email = Ez az e-mail-cím érvénytelen.
error-invalid-password = Ez a jelszó érvénytelen.
error-password-too-short = A jelszónak legalább 12 karakter hosszúnak kell lennie.
error-client-outdated = Az alkalmazás ezen verziója elavult. Frissítsd a bejelentkezéshez.
error-invalid-link = Ez a link érvénytelen.
error-batch-too-large = Túl sok elem egyszerre.
error-payers-required = Válassz legalább egy fizetőt.
error-debtors-required = Válassz legalább egy személyt, aki tartozik.
error-duplicate-participant = Egy résztvevő kétszer szerepel ugyanazon az oldalon.
error-participant-not-in-project = Ez a résztvevő nem tagja a projektnek.
error-too-many-participants = Túl sok résztvevő egy kiadáshoz.
error-invalid-credentials = Hibás e-mail-cím vagy jelszó.
error-unauthenticated = Ehhez jelentkezz be.
error-email-not-verified = Az e-mail-címed még nincs megerősítve.
error-project-not-found = Ez a projekt már nem létezik.
error-expense-not-found = Ez a kiadás már nem létezik.
error-storage-full = A tárhely megtelt: a projekt kulcsát nem sikerült menteni ezen az eszközön. Őrizd meg a megosztási linket.
error-user-not-found = Ez a résztvevő már nem létezik.
error-tricount-not-found = A Tricount nem található, vagy az API-ja hibát adott vissza.
error-too-many-members = Ez a projekt elérte a tagok számának határát.
error-identity-taken = Egy másik fiók már magáénak jelölte ezt a résztvevőt.
error-claim-proof-invalid = Ez az eszköz nem rendelkezik a projekt kulcsával, így nem jelölhet meg résztvevőt. Nyisd meg újra a megosztási linket.
error-user-has-payments = Ennek a résztvevőnek kiadásai vannak a projektben, ezért nem távolítható el.
error-resend-cooldown = Várj 60 másodpercet, mielőtt újabb e-mailt kérsz.
error-self-friend-request = Magadat nem veheted fel barátnak.
error-not-a-friend = Csak a barátlistádon szereplőket hívhatod meg.
error-friend-has-no-key = Ez a barátod még nem nyitotta meg az alkalmazás legújabb verzióját. Kérd meg, hogy egyszer jelentkezzen be, aztán próbáld újra.
error-friend-request-not-found = Ez a barátkérelem már nem létezik.
error-invitation-not-found = Ez a meghívó már nem létezik.
error-too-many-friend-requests = Egyelőre túl sok barátkérelem. Próbáld holnap.
error-too-many-invitations = Túl sok függőben lévő meghívó.
error-invalid-kdf-salt = A titkosítási beállítások érvénytelenek. Frissítsd az alkalmazást, és próbáld újra.
error-mixed-project-batch = Ezek a résztvevők nem mind ugyanahhoz a projekthez tartoznak.
error-invalid-payload = Az alkalmazás ezen verziója olyan adatokat küldött, amelyeket a kiszolgáló nem fogad el. Frissítsd, és próbáld újra.
error-invalid-public-key = A titkosítási kulcsod érvénytelen. Frissítsd az alkalmazást, és próbáld újra.
error-display-name-stale = A nevedet egy másik eszközön módosították. Próbáld újra.
error-payment-methods-stale = A fizetési adataidat egy másik eszközön módosították. Töltsd újra, és próbáld újra.

### Auth

field-email = E-mail
field-email-placeholder = te@pelda.hu
field-password = Jelszó
field-name = Név
field-name-placeholder = Kovács Anna

login-title = Bejelentkezés
login-submit = Bejelentkezés
login-submitting = Bejelentkezés…
login-password-placeholder = A jelszavad
login-no-account = Még nincs fiókod?
login-unverified = Az e-mail-címed még nincs megerősítve. Nézd meg a postaládád, vagy küldd el újra a linket.
login-maybe-unverified = Most regisztráltál? Előbb erősítsd meg a címed az általunk küldött linkkel, vagy kérd újra.
login-resend = Megerősítő link újraküldése
login-resending = Küldés…
login-resend-sent = E-mail elküldve - nézd meg a postaládád.

register-submit = Fiók létrehozása
register-submitting = Létrehozás…
register-have-account = Már van fiókod?
register-password-placeholder = Legalább 12 karakter
register-password-warning = Írd fel a jelszavad: mi sosem látjuk, és nem tudjuk visszaadni neked.
register-check-email-title = Nézd meg az e-mailjeidet
register-email-sent = E-mail elküldve
register-email-sent-hint = Kattints a postaládádban lévő linkre a fiók aktiválásához.
register-not-received-prefix = Nem kaptad meg? Nézd meg a spam mappát, vagy
register-sign-in-link = jelentkezz be
register-not-received-suffix = a link újraküldéséhez.
register-terms-prefix = A fiók létrehozásával elfogadod a
register-terms-link = felhasználási feltételeinket
register-terms-and = és az
register-privacy-link = adatvédelmi tájékoztatónkat
register-invited-title = Megosztási kérelem vár rád
register-invited-body = Hozd létre a fiókodat azzal a címmel, amelyre a meghívó érkezett: ott jelenik majd meg a kérelem.
register-email-from-link = A linkből kitöltve: ellenőrizd, hogy ez a te címed.
register-perks-title = Fiókkal
register-perk-friends = A barátaid a címeddel adnak hozzá
register-perk-payment = Oszd meg a fizetési adataidat egy érintéssel
register-continue-without = Folytatás fiók nélkül
register-continue-without-hint = A kérelem 30 napig vár: hozz létre fiókot ezzel a címmel, amikor csak akarsz.

settings-title = Beállítások
settings-preferences = Beállítások
settings-preferences-local = Ezen az eszközön tárolva.
settings-preferences-synced = A fiókoddal szinkronizálva, titkosítva.
settings-anonymous-title = Nem vagy bejelentkezve
settings-upsell-title = A projektjeid, minden eszközön
settings-upsell-free = Ingyenes

account-logout = Kijelentkezés
account-logging-out = Kijelentkezés…
account-delete-title = Fiókom törlése
account-delete-confirm-title = Fiók törlése
account-delete-confirm-message = A fiókod, a munkameneteid és a projektlistád végleg törlődik. A jelszavad nélkül a megosztott projekt titkosított adatai olvashatatlanná válnak számodra - ez nem vonható vissza.
erase-device-title = Törlöd ezt az eszközt?
erase-device-body = Az eszközön lévő projektek, kulcsaik és a gyorsítótár törlődnek, majd a munkamenet véget ér. A projektjeid megmaradnak a fiókodban: jelentkezz be újra, hogy visszakapd őket.
erase-device-checking = Ellenőrzöm, hogy a projektjeid a fiókodban vannak-e…
erase-device-pending = Elküldésre váró módosítások: { $count }. Csatlakozz újra az internethez, és próbáld újra.
erase-device-pending-unsent = El nem küldhető módosítások: { $count }. Vesd el őket az „El nem küldött módosítások” alatt, és próbáld újra.
erase-device-unreachable = Nem sikerült ellenőrizni, hogy a projektjeid a fiókodban vannak-e. Ellenőrizd a kapcsolatot, és próbáld újra.
erase-device-at-risk = Ezek a projektek nincsenek a fiókodban, és elvesznek. Ha meg akarod tartani őket, szakítsd meg, és előbb másold ki a linkjüket:
erase-device-unconfirmed = Egy ezen az eszközön létrehozott projektet a szerver nem erősített meg. Ha létezik, csak ez az eszköz őrzi a kulcsát, és a törléssel végleg elveszik.
erase-device-unconfirmed-other-account = Egy másik fiókkal jött létre: hogy megtartsd, előbb jelentkezz be azzal a fiókkal.
erase-device-unfinished = A védelem nem fejeződött be: törlés után ez az eszköz már nem tudja befejezni.
erase-device-confirm = Törlés és kijelentkezés
erase-device-confirm-anyway = Törlés mégis
erase-device-erasing = Törlés…

settings-payment-methods = Fizetési adatok
payment-method-kind = Mód
payment-method-kind-other = Egyéb
payment-method-label = Név
payment-method-label-placeholder = Fő számla
payment-method-value = Adatok
payment-method-value-placeholder = IBAN, telefonszám, felhasználónév…
payment-method-add = Hozzáadás
payment-method-deleted = Fizetési mód törölve.
payment-method-value-required = Töltsd ki minden fizetési mód adatait, vagy távolítsd el.
payment-method-label-required = Adj nevet az egyéni fizetési módnak.
payment-method-too-long = Ez túl hosszú - rövidítsd le.
payment-method-invalid-characters = Távolítsd el a sortöréseket vagy láthatatlan karaktereket.
payment-method-limit = Legfeljebb { $max } fizetési módot menthetsz.
payment-methods-saved = Fizetési adatok mentve.
payment-methods-offline = A fizetési adatok mentéséhez online kell lenned.
payment-methods-stale = A fizetési adataid egy másik eszközön módosultak. Újratöltöttük őket - próbáld újra.
payment-methods-key-missing = Jelentkezz be újra a fizetési adatok kezeléséhez.
payment-method-copy = { $name } másolása
payment-method-copied = Másolva.
payment-method-copy-failed = Nem sikerült másolni - jelöld ki a szöveget és másold kézzel.

verify-email-checking = E-mail-cím megerősítése…
verify-email-welcome = E-mail megerősítve - üdv a Countedben!
verify-email-request-waiting = E-mail megerősítve. Megosztási kérelem vár rád.
verify-email-back-to-login = Vissza a bejelentkezéshez
verify-email-intro = Add meg a jelszavad, hogy megerősítsd: ez a cím a tiéd.
verify-email-submit = Címem megerősítése
verify-email-link-damaged = Ez a link hiányosnak tűnik. Nyisd meg újra az e-mailből, vagy másold be teljes egészében a böngésződbe.
verify-email-link-dead = Ez a link már nem működik. Lehet, hogy lejárt (a linkek 24 óráig érvényesek), vagy egy újabb regisztráció váltotta fel. Nyisd meg a legfrissebb e-mailt, vagy kérj új linket lent.
verify-email-new-link = Új link kérése

### Project status

project-archive = Archiválás
project-sheet-invite = Meghívás
project-sheet-recurring = Ismétlődő
project-sheet-edit = Projekt szerkesztése
project-sheet-close = Projekt lezárása
project-sheet-archive = Projekt archiválása
project-sheet-reopen = Projekt újranyitása
project-sheet-unarchive = Projekt visszaállítása archívumból
project-sheet-leave = Kilépés a projektből

### Dates

date-long = { $year }. { $month } { $day }.

month-1 = január
month-2 = február
month-3 = március
month-4 = április
month-5 = május
month-6 = június
month-7 = július
month-8 = augusztus
month-9 = szeptember
month-10 = október
month-11 = november
month-12 = december

month-short-1 = jan
month-short-2 = feb
month-short-3 = már
month-short-4 = ápr
month-short-5 = máj
month-short-6 = jún
month-short-7 = júl
month-short-8 = aug
month-short-9 = sze
month-short-10 = okt
month-short-11 = nov
month-short-12 = dec

### Actions

add = Hozzáadás
create = Létrehozás
creating = Létrehozás…
edit = Szerkesztés
duplicate = Duplikálás
leave = Kilépés
close = Bezárás
paste = Beillesztés
join = Csatlakozás
import = Importálás
importing = Importálás…
field-description = Leírás
field-date = Dátum
date-today = Ma
date-yesterday = Tegnap
field-optional = Nem kötelező

### Projects

projects-filter-active = Aktív
projects-filter-all = Összes
projects-count-label = Projektek
projects-empty = Nincs projekt
projects-offline-banner = Offline adatok - frissítéshez csatlakozz újra.
demo-banner = Bemutató projekt - csak olvasható.
demo-start-own = Saját projekt indítása
demo-badge = Demó
demo-bar = A módosításaid eltűnnek, amikor bezárod ezt a lapot.
demo-leave = Kezdés élesben
demo-preparing = A demó előkészítése…
demo-failed = A demót nem sikerült előkészíteni.
demo-sign-in-blocked = A demóban a bejelentkezés ki van kapcsolva. Lépj ki belőle a bejelentkezéshez vagy fiók létrehozásához; a saját projektjeid érintetlenek maradnak.
projects-no-local-data = Nincsenek helyi adatok
projects-no-local-data-hint = Jelentkezz be a projektjeid első betöltéséhez.
projects-add = Projekt hozzáadása
projects-create = Projekt létrehozása
projects-personal-expense = Saját kiadás
personal-expense-banner = Hozzáadva a Saját kiadásokhoz
personal-create-signup = Fiók létrehozása
personal-default-name = Saját kiadások
personal-start-line = Titkosítva az eszközeiden.
personal-start-action = Saját kiadások létrehozása
my-spending-prev-month = Előző hónap
my-spending-next-month = Következő hónap
my-spending-spent = Elköltött összeg
my-spending-groups = Csoportok
my-spending-income = Bevételek
my-spending-balance = A hónap egyenlege
my-spending-unconverted = A más pénznemű részek kimaradnak, amíg nincs ismert árfolyam.
my-spending-empty = Ebben a hónapban semmi
my-spending-empty-hint = Adj hozzá kiadást a + gombbal. A csoportokban lévő részeid automatikusan itt jelennek meg.
my-spending-share-of = { $amount } összegből
my-spending-uncounted = nem számít bele
payer-you = te
expense-received-by = kapta:
counted-switch = Beszámítás ide: Saját kiadások
counted-switch-on = Be: a részed beleszámít ide: Saját kiadások
counted-switch-off = Ki: a részed nem jelenik meg itt: Saját kiadások
counted-groups = Beszámított csoportok
counted-groups-intro = A részed ezekben a csoportokban beleszámít ide: Saját kiadások, és a költségkeretekbe is.
counted-groups-converted = { $from }, átváltva { $to } pénznemre
counted-groups-encrypted = Ez a választás a fiókoddal titkosított, és követ az eszközeiden.
counted-groups-empty = Ezen az eszközön még nincs csoport.
counted-save-failed = Ezt a választást nem sikerült menteni. Próbáld újra.
budget-left = Maradt { $amount }
budget-over = Túllépve { $amount } összeggel
budget-empty = Nincs költségkeret
budget-define = Költségkeret beállítása
budget-sheet-title = Költségkeret
budget-average = Átl. az előző 3 hónapban: { $amount }
budget-month = Havi költségkeret
budget-per-day = kb. napi { $amount }
budget-month-start = A hónap kezdőnapja
off-budget = Költségvetésen kívül
off-budget-undo = Vissza a költségvetésbe
budget-rollover = Maradék átvitele a következő hónapra
carry-spent = { $amount } elszámolva
month-day = { $month } { $day }.
budget-upcoming = Közelgő
budget-by-category = Kategóriánként
budget-ceilings =
    { $count ->
        [0] Nincs felső határ
        [one] { $count } felső határ
       *[other] { $count } felső határ
    }
my-spending-groups-read = { $total } csoportból { $read } beleszámítva
budget-for = Költségkeret: { $category }
budget-alert = Figyelmeztess 80 %-nál
budget-alert-hint = Ezen az eszközön számolva
budget-invalid = Érvénytelen összeg: { $category }.
budget-offline = A költségkeretek csak online menthetők. Csatlakozz újra, és próbáld meg ismét.
budget-alert-near = { $category }: a havi keret { $percent } %-a
budget-alert-over = { $category }: a havi keret túllépve
budget-total-near = A havi keret { $percent } %-a
budget-total-over = A havi keret túllépve
my-spending-search-summary =
    { $count ->
        [one] { $count } találat
       *[other] { $count } találat
    } · { $total } · saját és csoportok, minden hónap
projects-join = Csatlakozás projekthez
projects-import-tricount = Importálás Tricountból
project-actions = Projektműveletek

status-ongoing = Folyamatban
status-closed = Lezárva
status-archived = Archiválva

nav-help = Súgó
nav-privacy = Adatvédelmi tájékoztató
nav-terms = Felhasználási feltételek
nav-legal = Impresszum

leave-project-title = Kilépsz a projektből?
leave-project-message = Erről az eszközről elveszíted a hozzáférést. Ha nem marad egyetlen tag sem, a projekt és minden kiadása végleg törlődik.
leave-project-unsent = Elküldésre váró módosítások: { $count }. A projekt elhagyása törli őket erről az eszközről.

add-project-title = Új projekt
add-project-name-label = Projekt neve
add-project-name-placeholder = Utazásom, Lakótársak 2024…
add-project-participants = Résztvevők
add-project-offline = Offline nem hozhatsz létre projektet. Csatlakozz újra, és próbáld meg ismét.
add-project-name-required = A projektnek névre van szüksége.
add-project-recovered = Egy korábban létrehozott projekted, a(z) „{ $name }”, most állt helyre. Nézd meg, mielőtt újat hozol létre.
project-still-confirming = Egy épp most létrehozott projekted megerősítése még folyamatban van. Próbáld újra két perc múlva.

join-link-label = Megosztási link
join-link-hint = A link tartalmazza a visszafejtő kulcsot - másold ki teljes egészében.
join-invalid-link = Ez a link érvénytelen. Illeszd be a teljes megosztási linket, a # utáni résszel együtt.
join-wrong-project = Ez a link egy másik projekthez tartozik.

import-tricount-link-label = Tricount link vagy kulcs
import-tricount-key-required = Adj meg egy Tricount linket vagy kulcsot.
import-tricount-unimportable = Semmi sem lett importálva: ebben a Tricountban Tricount-fiókkal rendelkező tagok vagy nem egyező összegek vannak (érintett tételek: { $count }).
projects-import = Projekt importálása
import-from-tricount = Tricountból
import-from-file = .json fájlból
import-paste = Beillesztés a vágólapról
import-privacy = Beolvasás ezen az eszközön. Minden kiadást titkosítunk küldés előtt: a szerver nem tudja elolvasni.
import-no-file = Még nincs fájlod?
import-copy-prompt = Prompt másolása MI-asszisztensnek
import-guide = Formátumleírás (angolul)
import-assistant-hint = Illeszd be a promptot a beszélgetésbe, utána a kiadásaidat. Az asszisztens mindent elolvas: ha szeretnéd, cseréld a neveket monogramra.
import-prompt-copied = Prompt másolva
import-check-title = Import ellenőrzése
import-new-project = { $currency } · új projekt
import-export-copy = { $currency } · Counted-export másolata
import-participants = { $count ->
    [one] 1 résztvevő
   *[other] { $count } résztvevő
}
import-balances = Egyenlegek az import után · { $count ->
    [one] 1 résztvevő
   *[other] { $count } résztvevő
}
import-see-all = A többi { $count } megtekintése
import-count-expense = { $count ->
    [one] 1 kiadás
   *[other] { $count } kiadás
}
import-count-transfer = { $count ->
    [one] 1 átutalás
   *[other] { $count } átutalás
}
import-count-gain = { $count ->
    [one] 1 bevétel
   *[other] { $count } bevétel
}
import-no-entries = Nincsenek kiadások
import-period = { $from } - { $to }
import-converted = Átváltva innen: { $currencies }
import-inferred-categories = { $count ->
    [one] 1 kiadás a neve alapján kap kategóriát.
   *[other] { $count } kiadás a neve alapján kap kategóriát.
}
import-cents-adjusted = { $count ->
    [one] 1 felosztás egy centtel módosult.
   *[other] { $count } felosztás egy centtel módosult.
}
import-legacy-negatives = { $count ->
    [one] 1 tétel negatív összeget tart meg, ahogy a Counted egy régebbi verziója írta.
   *[other] { $count } tétel negatív összeget tart meg, ahogy a Counted egy régebbi verziója írta őket.
}
import-export-lost = Nem kerül át: az ismétlődő kiadások (a már létrehozottak megmaradnak), az egyéni vagy átnevezett kategóriák, az emoji és a költségkeretek, hogy ki melyik résztvevőt jelölte meg, hogy ki adta hozzá az egyes kiadásokat. A szerver nem tudja elolvasni a másolatot, csak sejtheti, hogy egy meglévő projektet ismétel.
import-removed-unknown = Ez az export egy régebbi verzióból származik: az eltávolított résztvevők résztvevőként térnek vissza.
import-compare = Vesd össze a saját nyilvántartásoddal. A Counted ellenőrzi, hogy minden kiadás stimmel-e, de nem tudhatja, hogy egy összeget rosszul olvastak-e be.
import-clear-clipboard = Vágólap törlése az import után
import-clear-clipboard-hint = Csak a másolt elem törlődik, a billentyűzet előzményei nem.
import-clipboard-not-cleared = A vágólapot nem sikerült törölni.
import-confirm = Projekt importálása
import-confirm-empty = Projekt létrehozása
import-sending-title = Importálás
import-sent-count = Elküldött tételek: { $sent } / { $total }
import-sending-hint = A kiadásokat ezen az eszközön titkosítjuk küldés előtt. Hagyd nyitva a Countedet a végéig.
import-failed-title = Az importálás nem sikerült
import-failed-count = { $count ->
    [one] 1 probléma.
   *[other] { $count } probléma.
} Semmi sem jött létre. Javítsd, majd próbáld újra.
import-entry = { $number }. tétel
import-entry-named = { $number }. tétel „{ $name }”
import-field-line = { $field }: { $message }
import-more-problems = és még { $count }
import-copy-problems = Problémák másolása
import-copy-problems-hint = Ha a fájlt egy MI-asszisztens írta, illeszd be őket ugyanabba a beszélgetésbe: tudni fogja, hogyan javítsa. Különben küldd el őket annak, aki a fájlt adta.
import-problems-copied = Problémák másolva
import-pick-again = Másik fájl választása
import-paste-again = Beillesztés újra
import-pick-file = Fájl választása
import-field-project = Projekt
import-field-participants = Résztvevők
import-field-name = Név
import-field-date = Dátum
import-field-amount = Összeg
import-field-paid-by = Fizette
import-field-split = Kinek
import-field-type = Típus
import-field-currency = Pénznem
import-field-rate = Árfolyam
import-field-category = Kategória
import-field-description = Megjegyzés
import-problem-unknown-field = ismeretlen mező: „{ $key }”
import-problem-unknown-field-unnamed = egy mezőnév nem része a formátumnak
import-problem-missing-field = hiányzó mező: „{ $key }”
import-problem-null-field = „{ $key }” értéke null
import-problem-duplicate-key = „{ $key }” kétszer szerepel ugyanabban az objektumban
import-problem-wrong-shape = ennek az értéknek rossz a típusa
import-problem-shape-paid-by = csak név vagy nevekből és összegekből álló objektum lehet
import-problem-shape-split = csak nevek listája, {"{"}"amounts": ...{"}"} vagy {"{"}"parts": ...{"}"} lehet
import-problem-not-a-participant = „{ $name }” nem résztvevő
import-problem-appears-twice = „{ $name }” kétszer szerepel
import-problem-twins = „{ $first }” és „{ $second }” összetéveszthető
import-problem-hidden = láthatatlan karaktert tartalmaz ({ $char })
import-problem-too-many-marks = túl sok ékezet egy betűn
import-problem-empty = üres
import-problem-too-long = hosszabb { $max } karakternél
import-problem-not-positive = pozitív számnak kell lennie
import-problem-amount-out-of-range = az összeg a megengedett tartományon kívül esik
import-problem-too-many-decimals = kettőnél több tizedesjegy
import-problem-bad-date = „{ $value }” helyes formája: ÉÉÉÉ-HH-NN
import-problem-date-out-of-range = { $value } a megengedett tartományon kívül esik
import-problem-sum-mismatch = a végösszeg ({ $total }) nem egyezik az összeggel ({ $expected })
import-problem-bad-parts = a részarányoknak pozitív számoknak kell lenniük
import-problem-transfer-needs-split = az átutaláshoz „split” kell
import-problem-sends-and-receives = „{ $name }” egyszerre küldi és kapja ezt az átutalást
import-problem-currency-needs-rate = a „currency” mellé „rate” kell
import-problem-same-currency = „{ $code }” a projekt pénzneme
import-problem-unknown-currency = ismeretlen pénznem: „{ $code }”
import-problem-bad-rate = az árfolyamnak pozitív számnak kell lennie
import-problem-converted-out-of-range = az átváltott összeg a megengedett tartományon kívül esik
import-problem-conversion-mismatch = az összeg nem egyezik az eredeti összeg és az árfolyam szorzatával
import-problem-unknown-category = ismeretlen kategória: „{ $id }”
import-problem-unknown-type = ismeretlen típus: „{ $value }”
import-problem-too-many-entries = túl sok tétel: { $count }, legfeljebb 5000
import-problem-too-many-people = { $count } személy, legfeljebb 100
import-problem-no-people = nincsenek résztvevők
import-problem-file-total = a tételek összege meghaladja a 10 000 000 000 000-t
import-problem-row-unreadable = nem sikerült beolvasni az exportból: exportáld újra a projektet egy olyan eszközről, ahol megnyílik
import-refused-too-large = A fájl vagy a másolt szöveg nagyobb 5 MB-nál. Oszd két projektre.
import-refused-not-text = Ez nem szöveg. Mentsd el újra .json fájlként.
import-refused-no-code = A vágólapon nincs importkód. Másold ki az asszisztens teljes válaszát, majd koppints a „Beillesztés újra” gombra.
import-refused-prompt = A vágólapon a prompt van, nem az asszisztens válasza. Illeszd be a promptot az asszisztenssel folytatott beszélgetésbe, add hozzá a kiadásaidat, majd másold ki a teljes válaszát, és koppints a „Beillesztés újra” gombra.
import-refused-problem-list = A vágólapon a problémák listája van. Illeszd be az asszisztenssel folytatott beszélgetésbe, majd másold ki a javított válaszát.
import-refused-tricount = A vágólapon egy Tricount link van. Használd inkább a „Tricountból” lehetőséget.
import-refused-cut-off = Úgy tűnik, a válasz megszakadt. Kérj az asszisztenstől .json fájlt szöveg helyett.
import-refused-malformed = A szöveg hibás a(z) { $line }. sor { $column }. oszlopában. Gyakran egy vessző vagy idézőjel hiányzik. Kérd el újra a fájlt az asszisztenstől.
import-refused-too-complex = A szöveg túl mélyen egymásba ágyazott vagy túl hosszú a(z) { $line }. sor { $column }. oszlopában.
import-refused-not-counted = Ez nem Counted-importfájl.
import-refused-newer-version = Ez a fájl egy újabb verzióból származik: frissítsd a Countedet.
import-refused-unreadable = A fájlt nem sikerült beolvasni. Mentsd el újra .json fájlként.
import-clipboard-empty = A vágólapon nincs szöveg. Másold ki újra a választ. A jelszókezelőből másolt jelszót soha nem olvassuk be.
import-clipboard-denied = A Counted nem tudta beolvasni a vágólapot. Engedélyezd a beillesztést, amikor kéri, vagy válassz fájlt.
import-clipboard-denied-ios = A Counted nem tudta beolvasni a vágólapot. Engedélyezd itt: Beállítások > Counted > Beillesztés más appokból, vagy válassz fájlt.
import-clipboard-blocked-web = A Counted nem tudta beolvasni a vágólapot. Engedélyezd a vágólapot az oldal beállításaiban, vagy válassz fájlt.
import-unfinished = Az importálás nem fejeződött be. Az egyenlegek hiányosak lesznek, amíg be nem fejeződik.
import-resume = Folytatás
import-resume-wrong-file = Ez nem az a fájl, amellyel ez az importálás kezdődött. Válaszd ki újra ugyanazt a fájlt, vagy másold ki ugyanazt a szöveget.
import-resume-tricount-changed = Ez a Tricount megváltozott az importálás kezdete óta. Lépj ki a projektből, és importáld újra.
import-elsewhere = Egy másik eszközön importálás van folyamatban. Az egyenlegek hiányosak lesznek, amíg be nem fejeződik. Később nyisd meg újra a projektet.
import-finish-anyway = Befejezés mégis
import-finish-anyway-warning = Hiányozhatnak tételek. A projekt az importált rész egyenlegeit mutatja.

### Expenses

save = Mentés
saving = Mentés…
adding = Hozzáadás…
link-copied = Link másolva
missing-encryption-key = Hiányzik a titkosítási kulcs.
missing-encryption-key-title = Hiányzik a titkosítási kulcs
missing-encryption-key-hint = A használt link nem tartalmazza a projekt visszafejtéséhez szükséges kulcsot. Használd a teljes linket, amit a projekt létrehozója megosztott.
project-locked-hint = Ezen az eszközön nincs meg a projekt kulcsa. Nyisd meg a megosztási linkjét a feloldáshoz.
expenses-unreadable = Néhány tétel nem olvasható ezen az eszközön, és kimarad az összegekből. Frissítsd az alkalmazást, hogy lásd őket.
project-unlock = Feloldás
project-no-local-data-hint = Jelentkezz be a projekt adatainak első betöltéséhez.
project-gone-title = Ez a projekt már nem létezik
project-gone-hint = Törlődött, amikor az utolsó tagja kilépett. A megosztási link már nem működik, akkor sem, ha újra megnyitod.

expense-add = Kiadás hozzáadása
transfer-add = Átutalás hozzáadása
expense-edit-title = Kiadás szerkesztése
expense-category = Kategória
expense-category-auto = Auto · { $emoji }
emoji-picker-label = Emoji
emoji-none = Nincs emoji
expense-currency = Az összeg pénzneme
amount-op-add = Plusz
amount-op-subtract = Mínusz
amount-op-multiply = Szorzás
amount-op-divide = Osztás
amount-op-equals = Egyenlő
amount-op-done = Kész
expense-rate = Árfolyam (nem kötelező)
expense-rate-hint = Hagyd üresen az Európai Bizottság (InforEuro) { $month } havi árfolyamához: 1 { $from } = { $rate } { $to }.
expense-rate-invalid = Adj meg 0-nál nagyobb árfolyamot.
expense-rate-unavailable = Nincs automatikus árfolyam - add meg kézzel.
expense-delete-title = Kiadás törlése
expense-delete-message = „{ $name }” végleg törlődik. Ez nem vonható vissza.
expense-inconsistent-amounts = Az összegek nem egyeznek
expenses-empty = Nincs kiadás
expenses-show-more = Több mutatása (még { $count })

expense-type-expense = Kiadás
expense-type-transfer = Átutalás
expense-type-gain = Bevétel
expense-type-group = Típus
expense-paid-by = fizette:
expense-sent-by = küldte:

expense-name-required = A név kötelező.
expense-amount-not-positive = Az összegnek 0-nál nagyobbnak kell lennie.
expense-amount-unclear = Nem egyértelmű összeg. Ellenőrizd a pirosat.
expense-no-payer = Válassz legalább egy fizetőt.
expense-no-debtor = Válassz legalább egy személyt, aki tartozik.
expense-invalid-date = Ez a dátum érvénytelen.
expense-payers-mismatch = A fizetők összege { $sum }, ami nem egyezik a kiadás összegével ({ $total }).
expense-debtors-mismatch = A tartozók összege { $sum }, ami nem egyezik a kiadás összegével ({ $total }).

participants-none = Senki
participants-everyone = Mindenki ({ $count })
participants-some = { $count } / { $total }
participants-select-all = Összes kijelölése
participants-by-shares = Részarány szerint
split-amounts = Összegek
participants-remaining = Még { $amount }
participants-over-by = { $amount } többlet
participants-who-paid = Ki fizetett?
participants-who-received = Ki kapta?
participants-who-transfers = Ki utal?
participants-who-receives = Ki kapja?
participants-for-whom = Kinek?

stats-total-expenses = Összes kiadás
stats-my-expenses = Saját kiadásaim

tab-expenses = Kiadások
tab-balance = Egyenleg
tab-reimbursements = Elszámolás
balance-gets-back = Visszakap
balance-owes = Tartozik
balance-settled = Rendezve
reimbursements-empty-title = Minden el van számolva!
reimbursements-empty-hint = Az elszámolási javaslatok itt jelennek meg, ha az egyenlegek nem egyeznek
reimbursement-owes = { $debtor } tartozik { $creditor } részére
reimbursement-record = Elszámolás
settlement-recorded = Elszámolás rögzítve.
reimbursement-pay-with = Fizetés
reimbursement-pay-shared-by-title = { $name } osztotta meg
reimbursement-pay-check-recipient = Küldés előtt ellenőrizd az appod által mutatott címzett nevét.
reimbursement-pay-title = Fizetés { $name } részére
reimbursements-mine-title = Te tartozol
reimbursements-others-title = Egyéb visszafizetések
copy = Másolás

user-selection-title = Melyik résztvevő vagy?
user-selection-hint = Válaszd ki a neved a listából.
user-selection-required = Válassz egy résztvevőt.
identity-claimed = Fiókhoz kapcsolva
identity-claimed-by = { $name } fiókja
identity-taken-repick = Egy másik fiók magáénak jelölte az általad használt résztvevőt. Válassz másikat.
participant-gone-repick = Az általad használt résztvevőt eltávolították a projektből. Válassz másikat.

edit-project-title = Projekt szerkesztése
edit-project-new-badge = új
edit-project-deferred-new-members = új tagok hozzáadása
edit-project-deferred-removals = tagok eltávolítása
edit-project-offline-deferred = Offline: { $items } újracsatlakozáskor lép érvénybe.

export-failed = Az exportálás nem sikerült: { $reason }

history-expense-added = Kiadás hozzáadva: { $name }
history-expense-edited = Kiadás szerkesztve: { $name }
history-expense-deleted = Kiadás törölve: { $name }
move-expense = Áthelyezés projektbe
move-expense-title = Áthelyezés ide…
move-current = Jelenlegi
move-converted = { $currency }, havi árfolyamon átváltva
move-note-personal = A következő lépésben választod ki, ki fizetett és kinek. A kiadás kikerül a Saját kiadásokból.
move-note-group = A kiadás kikerül a(z) { $project } projektből minden tag számára, és a csoport egyenlege újraszámolódik. A következő lépésben választod ki, ki fizetett és kinek.
move-banner = { $from } → { $to }
move-submit = Áthelyezés
move-done = Kiadás áthelyezve ide: { $project }
history-expense-moved = Kiadás áthelyezve egy másik projektbe: { $name }
personal-badge = Saját
move-members =
    { $count ->
        [one] { $count } tag
       *[other] { $count } tag
    }
history-project-edited = Projekt szerkesztve: { $name }
history-name-changed = Név: „{ $from }” → „{ $to }”
history-description-added = Leírás hozzáadva: „{ $value }”
history-description-removed = Leírás eltávolítva: „{ $value }”
history-description-changed = Leírás: „{ $from }” → „{ $to }”

### Sweep

field-amount = Összeg
expense-name-placeholder = Étterem, bevásárlás…
name-suggestions = Javaslatok
expense-actions = Kiadásműveletek
expense-your-share = A te részed
expense-your-share-value = A te részed: { $amount } { $currency }
expense-share-percent = { $percent }%
expense-added-by = Hozzáadta: { $name }, { $date }
expense-inconsistent-detail = Az összegek nem egyeznek: { $paid } fizetve, { $owed } tartozás, egy { $total } összegű kiadásnál. Szerkeszd a kiadást a javításhoz.
missing-access-key = Hiányzik a hozzáférési kulcs. Nyisd meg a projektet a megosztási linkjén keresztül.
filter-all = Összes
filter-my-payments = Saját fizetéseim
filter-my-debts = Amivel tartozom
expense-filter-group = Szűrő
expenses-search = Kiadások keresése
expenses-no-match = Nincs egyező kiadás.
expenses-search-open = Keresés
expenses-search-clear = Keresés törlése
expenses-search-summary =
    { $count ->
        [one] { $count } találat
       *[other] { $count } találat
    } · { $total } · minden hónap
participants-shares-for = { $name } részaránya
participants-amount-for = { $name } összege
participants-unfix = { $name } összegének feloldása
reimbursement-add = Elszámolás hozzáadása
project-forget = Eltávolítás a listámról
project-history-title = Előzmények
history-kind-add = Hozzáadva
history-kind-delete = Törölve
history-kind-edit = Szerkesztve
export = Exportálás
export-json = Exportálás JSON-ba
export-csv = Exportálás CSV-be
share-link = Megosztás
copy-link = Link másolása
in-app-browser = Folytasd a böngésződben: ez az alkalmazás elveszítheti a projektet.
copy-link-failed = A linket nem sikerült másolni
open-in-app = Megnyitás az alkalmazásban
not-found-title = Az oldal nem található
not-found-back = Vissza a projektekhez

### Charts

charts-period = Időszak
period-all = Összes
period-month = Hónap
period-3months = 3 hó
period-year = Év
period-custom = Egyéni
charts-tab-categories = Kategóriák
charts-tab-trends = Trendek
charts-total-spent = Összes költés
charts-avg-per-person = Átlag/fő
charts-expense-count =
    { $count ->
        [one] { $count } kiadás
       *[other] { $count } kiadás
    }
charts-nothing-to-show = Nincs megjeleníthető adat
charts-my-share-skipped =
    { $count ->
        [one] 1 projekt nincs beszámítva - nincs kiválasztott résztvevő, vagy az adatai nem töltődtek be.
       *[other] { $count } projekt nincs beszámítva - nincs kiválasztott résztvevő, vagy az adataik nem töltődtek be.
    }

### Categories

category-food = Étel
category-transport = Közlekedés
category-accommodation = Szállás
category-leisure = Szabadidő
category-shopping = Vásárlás
category-services = Szolgáltatások
category-parties-gifts = Bulik és ajándékok
category-other = Egyéb
categories-manage = Kategóriák kezelése
categories-title = Kategóriák
categories-yours = A te kategóriáid
categories-builtin = Alapértelmezett
categories-add = Kategória hozzáadása
categories-in-parent = { $parent } kategóriában
categories-renamed-from = átnevezve · eredetileg { $name }
categories-hidden-hint = elrejtve · kiadásai ide kerülnek: { $other }
categories-always-shown = mindig látható
categories-hidden = Elrejtve
categories-new = Új kategória
categories-edit = Kategória szerkesztése
categories-parent = Ebbe számít bele
categories-parent-hint = Minden projekted statisztikájában „{ $name }” ide számít bele: { $parent }.
categories-create = Létrehozás
categories-hide = Kategória elrejtése
categories-hide-hint = Kiadásai minden tag számára itt jelennek meg: { $other }.
categories-delete-title = Törlöd ezt: „{ $name }”?
categories-delete-body = Az érintett kiadások ({ $count }) visszakerülnek ide: { $parent }. Egyetlen kiadás sem törlődik.
categories-delete-body-unknown = Kiadásai visszakerülnek ide: { $parent }. Egyetlen kiadás sem törlődik.
categories-delete-warning = A kategória a projekt minden tagjánál eltűnik.
categories-summary-created = Létrehozva: { $count }
categories-summary-renamed = Átnevezve: { $count }
categories-summary-hidden = Elrejtve: { $count }
categories-summary-default = Nincsenek saját kategóriák
categories-offline = A kategóriák csak online kezelhetők. Csatlakozz újra, és próbáld meg ismét.
categories-error-too-many = Egy projektnek legfeljebb 20 saját kategóriája lehet.
categories-error-full = Ez a projekt elérte a kategóriák korlátját.
categories-error-name = Adj nevet a kategóriának.
categories-error-missing = Ez a kategória közben megváltozott. Zárd be, és próbáld újra.
history-category-created = Kategória létrehozva: { $name }
history-category-edited = Kategória szerkesztve: { $name }
history-category-deleted = Kategória törölve: { $name }
default-shares-title = Alapértelmezett felosztás
default-shares-caption = Alapértelmezett részarányok új kiadás felvételekor
default-shares-less = Eggyel kevesebb részarány { $name } számára
default-shares-more = Eggyel több részarány { $name } számára
default-shares-count =
    { $count ->
        [one] { $count } részarány
       *[other] { $count } részarány
    }
charts-project = Projekt
charts-all-projects = Összes projekt
charts-date-from = Ettől
charts-date-to = Eddig
charts-total = Összesen
charts-tab-people = Emberek
charts-tab-projects = Projektek
charts-scope = Kinek a kiadásai
charts-scope-group = Csoport
charts-scope-me = Én
charts-currency = Pénznem
charts-my-share = Az én részem
charts-share-of-total = { $total } { $pct }%-a
charts-i-paid = Én fizettem
charts-paid-more = { $amount } többet, mint az én részem
charts-paid-less = { $amount } kevesebbet, mint az én részem
charts-paid-even = Pont az én részem
charts-part-title = A részed minden kategóriából
charts-part-desc = Szürke a csoport költése, színes a te fogyasztásod.
charts-breakdown-title = Bontás kategóriák szerint
charts-breakdown-desc = Koppints egy szeletre vagy sorra a kiadásokért.
charts-of-total = { $amount } / { $total }
charts-show-all = Összes mutatása ({ $count })
charts-show-less = Kevesebb
charts-spend-title = Kiadások időben
charts-group-by = Csoportosítás
bucket-day = Nap
bucket-week = Hét
bucket-month = Hónap
charts-avg = átl.
charts-cat-title-day = { $category }, napról napra
charts-cat-title-week = { $category }, hétről hétre
charts-cat-title-month = { $category }, hónapról hónapra
charts-cat-desc = Válassz kategóriát, hogy kövesd időben.
charts-running-title = Halmozott összeg
charts-running-desc = { $date } óta.
charts-avg-per-day = { $amount } / nap átlagosan
charts-avg-per-week = { $amount } / hét átlagosan
charts-avg-per-month = { $amount } / hónap átlagosan
charts-people-title = Ki vitte a csoportot
charts-people-desc = Ki mennyit fizetett, mellette mennyit fogyasztott.
charts-paid = Fizetett
charts-fair-share = Méltányos rész
charts-you = (te)
charts-net-more = többet fizetett
charts-net-less = kevesebbet fizetett
charts-balance-title = Egyenleged időben
charts-balance-desc = A vonal felett a csoport tartozik neked. Alatta te tartozol a csoportnak.
charts-owed = Tartoznak neked
charts-owe = Tartozol
charts-projects-title = A részed projektenként
charts-projects-desc = Az összegek pénznemenként külön maradnak.
history-empty = Nincs esemény
history-by = { $name }
not-found-hint = Ez az oldal nem létezik, vagy elköltözött.
payers-title-paid-by = Fizette
payers-title-sender = Küldő
payers-title-received-by = Kapta
gain-rule-notice = Mostantól aki bevételt kap, a többieknek tartozik a részükkel. A csoport egyenlegei megváltoztak, és egy rendezett csoport újra tartozást mutathat: rendezd átutalással.
gain-rule-notice-dismiss = Értem
debtors-title-debtors = Tartozik
debtors-title-recipients = Címzettek
debtors-title-beneficiaries = Kedvezményezettek
debtors-title-for = Kinek
debtors-title-recipient = Címzett
expense-split-between = { $count } fő között elosztva
expense-people =
    { $count ->
        [one] { $count } fő
       *[other] { $count } fő
    }

### Welcome

welcome-title = Az elszámolásod senki másra nem tartozik.
welcome-subtitle = Oszd meg a kiadásokat a barátaiddal.
welcome-note = Ingyenes. Nem kell fiók. Nincs reklám.
welcome-link-title = Egy link, és mindenki benne van.
welcome-link-body = Senkinek sem kell fiókot létrehoznia.
welcome-link-account = Fiók? Soha nem kötelező. Arra való, hogy másik eszközön is megtaláld a projektjeidet, meghívd a barátaidat az alkalmazásból, és megoszd a fizetési adataidat.
welcome-demo-project = Hétvége Lyonban
welcome-private-title = Senki sem olvashatja el az elszámolásaidat. Még mi sem.
welcome-private-body = Nevek, összegek, projektek: minden az eszközödön titkosítódik. Egyedül te birtoklod a kulcsot.
welcome-private-names = Nevek
welcome-private-amounts = Összegek
welcome-private-projects = Projektek
welcome-scan-title = Fotózd le a nyugtát.
welcome-scan-body = Az összeg, a dátum és a kategória magától kitöltődik. Minden a telefonodon történik. A fotót nem őrizzük meg.
welcome-eu-title = 100% európai
welcome-no-ads = Nincs reklám
welcome-no-trackers = Nincs nyomkövető
welcome-step = { $current }. lépés / { $total }
welcome-next = Tovább
welcome-skip = Kihagyás
welcome-start = Kezdjük
welcome-how-it-works = Pontosan hogyan működik?

### Help

help-intro = Gyakori kérdés? Koppints a válasz kibontásához.
help-create-project-q = Hogyan hozok létre projektet?
help-create-project-a = A kezdőképernyőn koppints az alsó + gombra. Adj nevet a projektnek, válassz pénznemet, és kész.
help-add-participants-q = Hogyan adok hozzá résztvevőket?
help-add-participants-a = Nyisd meg a projektet, majd add hozzá a résztvevőket a taglistából. Minden résztvevő fizethet vagy tartozhat egy kiadásnál.
help-share-project-q = Hogyan osztok meg egy projektet?
help-share-project-a = Oszd meg a projekt URL-jét (ami a címsorban van). Bárki, akinek megvan a link, megtekintheti és szerkesztheti a projektet.
help-add-expense-q = Hogyan adok hozzá kiadást?
help-add-expense-a = Egy projektben koppints a + gombra, add meg az összeget, hogy ki fizetett és kik között osztjuk el. A mai helyett más dátumot is választhatsz.
help-types-q = Mi a különbség kiadás, átutalás és bevétel között?
help-types-expense = - egy személy vásárlása, több személy között elosztva.
help-types-transfer = - visszafizetés egyik személytől a másiknak, elosztás nélkül.
help-types-gain = - kapott pénz (visszatérítés, ajándék), amely több személyé: aki megkapta, tartozik a többieknek a részükkel.
help-gain-filter-q = Hol találok egy bevételt a szűrőkben?
help-gain-filter-a = Egy bevétel, amelyet te kaptál, az „Amivel tartozom” alatt van: tartozol a többieknek a részükkel. Egy bevétel, amelyben részed van, a „Saját fizetéseim” alatt van.
help-past-date-q = Dátumozhatok kiadást a múltba?
help-past-date-a = Igen, a dátummező szabad. A bejegyzés létrehozási ideje külön tárolódik.
help-who-owes-q = Hogyan számolja ki a Counted, ki mivel tartozik?
help-who-owes-a = A Counted kiszámolja minden résztvevő nettó egyenlegét (amit előlegezett mínusz amivel tartozik), majd a legrövidebb átutalás-sorozatot javasolja, ami mindenkit kiegyenlít.
help-minimal-transfers-q = Miért minimális a javasolt átutalások száma?
help-minimal-transfers-a = Az algoritmus először a pontosan kioltó egyenlegeket párosítja, majd a többit a legnagyobb hitelezőtől a legnagyobb adósig dolgozza fel. Az eredmény: kevesebb átutalás mindennek a rendezéséhez.
help-import-tricount-q = Hogyan importálok projektet Tricountból?
help-import-tricount-a = A kezdőképernyőn koppints az alsó „+” gombra, majd
help-import-tricount-b = Illeszd be az importálni kívánt Tricount megosztási linkjét.
help-import-json-q = Hogyan importálok kiadásokat egy másik alkalmazásból vagy táblázatból?
help-import-json-a = A Counted beolvas egy JSON-fájlt a saját importformátumában, és egy MI-asszisztens szinte bármiből meg tudja írni. Koppints a „+” gombra, majd a „Projekt importálása” és a „Prompt másolása MI-asszisztensnek” pontra, vagy válassz egy meglévő fájlt.
help-encryption-q = Titkosítva vannak az adataim?
help-encryption-a = Igen. A Counted két garanciát egyesít:
help-encryption-e2ee-term = Végpontok közötti titkosítás
help-encryption-e2ee-def = - minden titkosítva utazik közted és a szerver között.
help-encryption-zero-term = Zéró hozzáférés
help-encryption-zero-def = - küldés előtt titkosítod az adatokat, a szerver pedig csak a titkosított szöveget tárolja. Nincs módunk elolvasni.
help-encryption-see = A részletekért lásd az
help-forgot-password-q = Mi történik, ha elfelejtem a jelszavam?
help-forgot-password-warning = Senki sem tudja helyetted visszaszerezni.
help-forgot-password-a = A jelszavad védi a titkosítási kulcsaidat, és sosem kerül hozzánk: senki - mi sem - nem tudja helyetted visszafejteni a projektjeidet. Őrizd biztonságban, ideális esetben jelszókezelőben.
help-forgot-password-recovery = A Beállításokban létrehozott helyreállítási kulccsal új jelszót választhatsz, és mindent visszakapsz. Helyreállítási kulcs nélkül egy elfelejtett jelszó törli a beállításaidat, a fizetési adataidat és a barátok kódjait.
help-archive-delete-q = Hogyan archiválok vagy törlök egy projektet?
help-archive-delete-a = A projekt képernyőjén nyisd meg a menüt, és válaszd az
help-archive-delete-b = lehetőséget, hogy elrejtsd, de megtartsd. A projekt végleg törlődik, amikor az utolsó tagja kilép belőle.
help-delete-account-q = Hogyan törlöm a fiókomat?
help-delete-account-a = Nyisd meg a Beállításokat, és használd a „Fiókom törlése” gombot. Azonnali és nem vonható vissza.
help-contact = Más kérdésed van? Írj nekünk:

# Receipt scanning (mobile only)
expense-scan = Nyugta beolvasása
scan-in-progress = Nyugta olvasása…
scan-error-capture = Nem sikerült a fotó. Próbáld újra, vagy add meg a kiadást kézzel.
scan-error-unreadable = Semmi olvasható ezen a nyugtán. Add meg a kiadást kézzel.
scan-check-amount = Ellenőrizd a végösszeget - nem volt tisztán nyomtatva.
scan-take-photo = Fotó készítése
scan-choose-photo = Fotó kiválasztása
expense-converted-from = Fizetve { $amount } { $from } · 1 { $from } = { $rate } { $to }
project-currency = Pénznem
project-currency-locked = A pénznem a projekt létrehozásakor rögzül.
currency-search = Pénznem keresése

update-required-title = Frissítés szükséges
update-required-body = A Counted ezen verziója túl régi a szerverrel való kommunikációhoz. Frissítsd az alkalmazás további használatához.
update-required-button = Frissítés

notifications-label = Értesítések
notifications-title = Értesítések
notifications-empty = Semmi új
notifications-reminder = Tartozol { $amount } összeggel itt: { $project }

friends-title = Barátok
friends-signedout-title = Hívd meg a barátaidat link nélkül
friends-add-title = Barát hozzáadása
friends-add-from-project = Hozzáadás barátként
friends-status-friend = Barátok
friends-status-sent = Elküldve
friends-request-sent = Kérelem elküldve
friends-no-account-key = Jelentkezz be újra a barátaid kezeléséhez ezen az eszközön.
friends-incoming-title = Kérelmek
friends-accept = Elfogadás
friends-decline = Elutasítás
friends-list-title = Barátaim
friends-remove = Eltávolítás
friends-remove-confirm-title = Barát eltávolítása
friends-remove-confirm-message = { $email } többé nem lesz a barátaid között, és te sem az övéi között. Bármelyikőtök küldhet később új kérést.
friends-no-key = Még nem áll készen
friends-key-mismatch = A szerver olyan nyilvános kulcsot küldött a fiókodhoz, amely nem illik a privát kulcsodhoz. A biztonsági kódod rejtve van, a meghívások ki vannak kapcsolva ezen az eszközön: lehet, hogy valaki manipulálja a szervert.
keypair-mismatch = A szerver által a fiókodhoz küldött kulcsok nem egyeznek az ezen az eszközön lévőkkel. A meghívók és a kulcscserék itt ki vannak kapcsolva, amíg nem egyeznek: lehet, hogy valaki manipulálja a szervert.
friends-outgoing-title = Elküldve
friends-notify = Szólj üzenetben
friends-notify-message = Átállok a Countedre a közös kiadásainkhoz. A barátkérelmem a https://counted.fr oldalon vár, ingyenes regisztráció után, ezzel a címmel: { $email }
friends-notify-copied = Üzenet másolva
friends-notify-copy-failed = Nem sikerült másolni az üzenetet
guests-hint-later = Később
invite-friends-title = Barátok meghívása
invite-friends-hint = A projekt kulcsa minden barátnak ezen az eszközön titkosítódik. A szerver soha nem látja.
invite-friends-empty = Még nincs meghívható barát.
invite-friends-button = Meghívás
invite-sent = { $count ->
    [one] Meghívó elküldve
   *[other] { $count } meghívó elküldve
}
invitation-badge = Meghívó
invitation-to = Csatlakozás: „{ $name }”
invitation-to-unnamed = Csatlakozás egy projekthez
invitation-unreadable = Ez a meghívó nem nyitható meg ezen az eszközön
invitation-from = Feladó: { $email }
invitation-accept = Csatlakozás
invitation-decline = Elutasítás

# Participants in the create and edit modals, and the "who are you?" picker - see
# docs/plans/friends.md §11.
participants-you-badge = Te
participants-others = További résztvevők
participants-removed = Eltávolítva
participant-restore = Visszaállítás
participants-duplicate = „{ $name }” már szerepel a listában.
participants-input-label = Barát hozzáadása vagy név beírása
participants-input-placeholder = Barát vagy bármilyen név
participants-suggest-friend = Barát · „{ $name }” néven csatlakozik, meghívót kap
participants-suggest-not-ready = Barát · még nem áll készen
participants-suggest-guest = „{ $text }” hozzáadása
participants-suggest-guest-sub = Vendég
participants-friends = A barátaid
participants-all-friends = Minden barát
participants-invite-badge = Meghívás
participants-guest-badge = Vendég
participants-rename = Átnevezés: { $name }
participants-remove = Eltávolítás: { $name }
participants-rename-label = Új név
participants-rename-save = Név mentése
participants-rename-hint = A név, amelyet mindenki lát ebben a projektben. A meghívó továbbra is ide megy: { $email }.
participants-invited-badge = Meghívva
participants-invited-sub = { $email } · még nincs elfogadva
participants-invited-pending = A meghívó még nincs elfogadva
participants-unlinked = Nincs fiókhoz kapcsolva
add-project-create-invite = Létrehozás és { $count } meghívása
edit-project-save-invite = Mentés és { $count } meghívása
edit-project-you-are = Ebben a projektben te vagy: { $name }
edit-project-no-identity = Még nem választottad ki, ki vagy
edit-project-switch = Váltás
edit-project-choose = Kiválasztás
invite-failed = Ezeket a meghívókat nem sikerült elküldeni: { $emails }
invite-waiting = Ezeknek a barátoknak egyszer meg kell nyitniuk a Countedot, mielőtt meghívhatók: { $emails }
key-offer-title = Megnyitod: { $name }?
key-offer-body = Új hozzáférést kaptál ehhez a projekthez. Fogadd el, ha olyantól érkezett, akit ismersz.
key-offer-use = Megnyitás
invite-again = Újra meghívás
friend-picker-title = Barátok hozzáadása
user-selection-invited-hint = { $email } meghívott ide: „{ $project }”.
user-selection-suggested = Javasolt
user-selection-suggested-sub = { $email } ezen a néven adott hozzá
user-selection-confirm-as = Én vagyok: { $name }
user-selection-missing = Nincs itt a neved? Kérj meg egy résztvevőt, hogy adjon hozzá a projekt beállításaiban.

## Ismétlődő kiadások

repeat-label = Ismétlés
repeat-none = Nem ismétlődik
repeat-weekly = Minden héten
repeat-biweekly = Kéthetente
repeat-monthly = Minden hónapban
repeat-quarterly = Háromhavonta
repeat-yearly = Minden évben
repeat-every-weeks = { $count } hetente
repeat-every-months = { $count } havonta
repeat-every-years = { $count } évente
repeat-custom = Egyéni…
repeat-every = Gyakoriság:
repeat-unit-weeks = hetente
repeat-unit-months = havonta
repeat-unit-years = évente
repeat-on-weekday = napja: { $weekday }
repeat-on-day = a hónap { $day }. napján
repeat-on-day-month = { $month } { $day }.
repeat-month-end = Rövidebb hónapokban az utolsó napra esik.
repeat-ends = Vége
repeat-ends-never = Soha
repeat-ends-on = Adott napon
repeat-ends-after = Utána
repeat-fewer = Kevesebb
repeat-more = Több
repeat-last-on = utoljára: { $date }
repeat-variable = Az összeg minden alkalommal változik
repeat-variable-hint = Mindegyik az utolsó összeggel kerül be, „megerősítendő” jelöléssel.
repeat-done = Kész
repeat-no-end = Nincs vége
repeat-until = Eddig: { $date }
repeat-occurrences = Alkalmak száma: { $count }
repeat-offline = Kapcsolat szükséges. Maga a kiadás így is hozzáadható.
repeat-foreign = Ismétlődik { $amount } { $currency } összeggel, egyszer átváltva a mai árfolyamon. Figyelmeztetünk, ha az árfolyam 5 %-nál többet változik.
repeat-backfill = A múltban kezdődik. Most hozzáadott kiadások: { $count }.
add-and-repeat = Hozzáadás és ismétlés
weekday-1 = hétfő
weekday-2 = kedd
weekday-3 = szerda
weekday-4 = csütörtök
weekday-5 = péntek
weekday-6 = szombat
weekday-7 = vasárnap
recurring-title = Ismétlődő kiadások
recurring-strip = Ismétlődő kiadások: { $count }
recurring-next = Következő: { $name }, { $date }
recurring-to-confirm = Megerősítendő: { $count }
recurring-per-month = Havonta kb.
recurring-your-share = A te részed
recurring-active = Aktív
recurring-paused = Szüneteltetett
recurring-finished = Befejezett
recurring-paid-by = fizeti: { $name }
recurring-next-on = Következő: { $date }
recurring-progress = { $done } / { $total }
recurring-rate-badge = Árfolyam { $percent } %-kal változott
recurring-empty = Még semmi sem ismétlődik. Kiadás hozzáadásakor válaszd az „Ismétlés” lehetőséget: lakbér, előfizetések, számlák.
recurring-next-ones = Következők
recurring-added-so-far = Eddig hozzáadva
recurring-set-up-by = Létrehozta
recurring-pause = Szüneteltetés
recurring-resume = Folytatás
recurring-stop = Ismétlés leállítása
recurring-stop-title = Leállítod: „{ $name }”?
recurring-stop-message = Többé nem ismétlődik. A már hozzáadott kiadások megmaradnak.
recurring-resume-title = Folytatod: „{ $name }”?
recurring-resume-message = Következő: { $date }. A szünet alatt kimaradt dátumok nem kerülnek hozzáadásra.
recurring-edit-title = Ismétlődő kiadás szerkesztése
recurring-edit-banner = A módosítások ettől érvényesek: { $date }. A már hozzáadott kiadások változatlanok maradnak.
recurring-next-on-label = Következő
recurring-next-too-early = A következő dátumnak a legutóbb hozzáadott kiadás utánra kell esnie.
recurring-use-stop = A befejezéshez használd az „Ismétlés leállítása” lehetőséget az ismétlődő kiadásnál.
recurring-drift = A(z) { $currency } árfolyama { $percent } %-kal változott a létrehozás óta. Mindegyik továbbra is { $amount } { $project_currency } összeggel kerül be (1 { $currency } = { $rate }). A mai árfolyamon { $today_amount } { $project_currency } lenne.
recurring-use-rate = Mai árfolyam használata
recurring-keep = { $amount } { $currency } megtartása
recurring-added = Hozzáadott ismétlődő kiadások: { $count }
recurring-blocks-removal = { $name } még nem távolítható el: része ezeknek: { $rules }. Vedd ki { $name } résztvevőt belőlük vagy állítsd le őket, majd mentsd újra.
history-recurring-added = Automatikusan hozzáadva: { $name } ({ $date })
history-recurring-created = Ismétlődő kiadás létrehozva: { $name }
history-recurring-edited = Ismétlődő kiadás szerkesztve: { $name }
history-recurring-paused = Ismétlődő kiadás szüneteltetve: { $name }
history-recurring-resumed = Ismétlődő kiadás folytatva: { $name }
history-recurring-stopped = Ismétlődő kiadás leállítva: { $name }
occurrence-recurring = Ismétlődő kiadás
occurrence-auto = Automatikusan hozzáadva egy ismétlődő kiadásból.
occurrence-auto-next = Automatikusan hozzáadva egy ismétlődő kiadásból. Következő: { $date }.
occurrence-auto-stopped = Automatikusan hozzáadva egy azóta leállított ismétlődő kiadásból.
occurrence-manage = Kezelés
estimate-badge = Megerősítendő
planned-badge = Tervezett
catch-up-add = Hozzáadás: { $day }
evening-reminder-offer = Emlékeztető ekkor: { $time }?
evening-reminder-no = Köszönöm, nem
evening-reminder-yes = Igen
evening-reminder-title = Esti emlékeztető
evening-reminder-time = Emlékeztető időpontja
evening-reminder-text = Volt ma kiadásod?
category-parts-title = Több kategória
category-parts-single = Csak egy
category-parts-add = Kategória
category-parts-too-much = A kategóriák összege eléri vagy meghaladja a teljes összeget.
category-parts-row = { $category } · { $count } kategória
wallets-title = Kártyák és számlák
wallets-unspecified = Nincs megadva
wallets-groups = Csoportok
wallets-error-too-many = Legfeljebb nyolc: előbb archiválj egyet.
wallet-sheet-title = Kártya vagy számla
wallet-deferred = Halasztott terhelés
wallet-debit-day = Terhelés napja
wallet-debit-on = Terhelés: { $month } { $day }.
wallet-paid-with = Fizetve ezzel
wallet-archive = Archiválás
wallets-offline = A kártyák és számlák csak online kezelhetők. Csatlakozz újra, és próbáld meg ismét.
wallets-error-name = Adj neki nevet.
wallets-error-missing = Ez közben megváltozott. Zárd be, és próbáld újra.
history-wallet-added = Kártya vagy számla hozzáadva: { $name }
history-wallet-edited = Kártya vagy számla szerkesztve: { $name }
history-wallet-archived = Kártya vagy számla archiválva: { $name }
expense-pending = Függőben
estimate-title = Az összeget meg kell erősíteni.
estimate-body = Az előző összeggel került be. Add meg a valódit, amikor megtudod.
estimate-confirm = Összeg megerősítése
apply-to = Alkalmazás erre
apply-this-only = Csak erre a kiadásra
apply-and-next = Erre és a következőkre
apply-and-next-hint = Az ismétlődő kiadás ettől változik: { $date }
apply-rule-failed = A kiadás mentve, de az ismétlődő kiadás nem módosult.
occurrence-delete-message = „{ $name }” ({ $date }) véglegesen törlődik. Az ismétlés folytatódik, és ez a dátum nem tér vissza.
occurrence-delete-one = Csak ennek a törlése
occurrence-delete-stop = Törlés és az ismétlés leállítása
error-recurring-clock = Az eszköz órája siet. Ellenőrizd a dátumot és az időt.
error-recurring-not-found = Ez az ismétlődő kiadás már nem létezik.
error-recurring-stale = Valaki időközben módosította ezt az ismétlődő kiadást. Újratöltöttük: ellenőrizd, és mentsd újra.
error-too-many-recurring = Ennek a projektnek már 50 ismétlődő kiadása van. Állíts le egy feleslegeset, hogy újat adhass hozzá.
error-user-in-recurring = Ez a résztvevő egy ismétlődő kiadás része. Előbb vedd ki belőle, vagy állítsd le a kiadást.

home-owed-to-you = Tartoznak neked
home-you-owe = Tartozol
home-details-show = Részletek
home-details-hide = Részletek elrejtése
home-all-settled = Minden rendezve
home-pay = Fizetés
home-remind = Emlékeztetés
home-remind-message = Kis emlékeztető: a(z) { $project } projektben még vannak rendezetlen visszafizetések.
home-remind-sent = Emlékeztető elküldve
home-row-owed = tartoznak neked
home-row-owe = tartozol
home-row-settled = Rendezve
home-row-quits = Nálad rendezve
home-row-pending =
    { $count ->
        [one] { $count } visszafizetés függőben
       *[other] { $count } visszafizetés függőben
    }
home-totals-partial = Árfolyam nélküli projektek nélkül
error-account-key-changed = A fiókod kulcsa megváltozott egy másik eszközön. Jelentkezz be újra a folytatáshoz.
settings-security = Biztonság
settings-change-password-hint = A projektjeid és adataid változatlanok maradnak. A többi eszközödön kijelentkezel.
change-password-title = Jelszó módosítása
change-password-current = Jelenlegi jelszó
change-password-new = Új jelszó
change-password-confirm = Új jelszó megerősítése
change-password-mismatch = A két új jelszó nem egyezik.
change-password-submit = Jelszó módosítása
change-password-submitting = Módosítás…
change-password-done = Jelszó módosítva. A többi eszközödön kijelentkeztél.
error-rotation-incomplete = A fiókod közben megváltozott. Próbáld újra.
error-key-lifecycle-unavailable = Még nem érhető el: előbb mindenkinek a legújabb alkalmazásverzió kell.
compromised-title = Jelszó és kulcsok módosítása
compromised-body = A jelszavad és a fiókod kulcsai lecserélődnek, és minden más eszközön kijelentkezel. A barátaid látni fogják, hogy a biztonsági kódod megváltozott: hasonlítsátok össze újra.
compromised-switch = Lehet, hogy a jelszavam kiszivárgott
compromised-switch-hint = A fiókod kulcsait is lecseréli.
compromised-recovery-note = Új helyreállítási kulcsot kapsz.
compromised-submit = Jelszó és kulcsok cseréje
compromised-done = Jelszó és fiókkulcsok lecserélve. Kérd meg a barátaidat, hogy hasonlítsák össze az új biztonsági kódodat.
friends-code-matches = A kód egyezik
friends-code-trusted = Kód megerősítve.
settings-recovery-key = Helyreállítási kulcs
settings-recovery-key-pending = Egy új kulcs váltja le { $when }. Nem te voltál? Vond vissza a jelenlegi kulcsoddal.
settings-recovery-key-pending-new = Az új kulcsod { $when } lép életbe.
recovery-key-cancel-replacement = Új kulcs visszavonása
recovery-key-title = A helyreállítási kulcsod
recovery-key-body = Írd le, vagy mentsd olyan helyre, amelyhez csak te férsz hozzá. A Counted nem tudja újra megmutatni vagy visszaszerezni helyetted.
recovery-key-copy = Másolás
recovery-key-copied = Másolva
recovery-key-save = Mentés fájlként
recovery-key-print = Nyomtatás
recovery-key-next = Tovább
recovery-key-confirm-last = Hogy ellenőrizd, jól másoltad-e a kulcsot, írd be az utolsó 4 karakterét.
recovery-key-confirm-mismatch = A karakterek nem egyeznek. Ellenőrizd őket, és próbáld újra.
recovery-key-password-body = Add meg a jelszavad, hogy a kulcsot a fiókodba mentsd.
recovery-key-submit = Kulcs mentése
recovery-key-done = Helyreállítási kulcs mentve.
recovery-key-replacement-done = Új kulcs mentve. 72 óra múlva váltja a jelenlegit; addig a jelenlegi még működik.
recovery-key-field = Helyreállítási kulcs
recovery-key-file-intro = Counted helyreállítási kulcs
recovery-key-cancel-done = Az új kulcs visszavonva.
recovery-check-body = Írd be vagy illeszd be egyszer a helyreállítási kulcsodat.
recovery-check-open-file = Fájl megnyitása
recovery-check-done = Kész
compromised-new-key = Mentsd el most az új helyreállítási kulcsod: ez váltja a régit.
pending-reset-title = Visszaállítást kértek
pending-reset-body = { $when } időpontban lép életbe. Nem te voltál? Vond vissza a jelszavaddal.
pending-reset-cancel = Visszaállítás visszavonása
pending-reset-cancelled = A visszaállítás visszavonva.
undelivered-notice-title = A biztonsági e-mail nem ment el
undelivered-password-changed = Megváltozott a jelszavad
undelivered-recovery-key-set = Helyreállítási kulcs létrehozva
undelivered-recovery-key-replacement = Új helyreállítási kulcsot kértek
undelivered-reset-requested = Fiók-visszaállítást kértek
undelivered-reset-cancelled = Visszaállítás visszavonva
undelivered-account-recovered = Fiók helyreállítva
undelivered-reset-undone = A fiókod újra a régi
undelivered-account-disabled = Fiók letiltva
login-forgot = Elfelejtett jelszó?
forgot-title = Elfelejtett jelszó
forgot-body = Add meg az e-mail-címed. Ha tartozik hozzá fiók, küldünk egy linket új jelszó választásához.
forgot-submit = Link küldése
forgot-sent = Ha ehhez a címhez tartozik fiók, úton van egy link. 24 óra múlva lejár.
reset-title = Szerezd vissza a fiókod
reset-with-key-body = Add meg a helyreállítási kulcsot és egy új jelszót: minden úgy tér vissza, ahogy volt.
reset-submit-key = Fiókom helyreállítása
reset-no-key = Nincs meg a helyreállítási kulcsom
reset-without-key-title = Visszaállítás helyreállítási kulcs nélkül
reset-without-key-body = A fiókod 72 óra múlva új jelszóval indul újra. A projektjeid visszajönnek az eszközeidről és a megosztási linkekből; a beállítások, fizetési adatok és a barátok kódjai nem. Addig a jelenlegi jelszavad működik, és vele visszavonhatod a visszaállítást.
reset-name = A neved
reset-submit-request = Fiókom visszaállítása
reset-requested = Kész. Az új jelszavad { $when } időponttól működik. Addig a jelenlegi működik, és visszavonhatja.
reset-pending-already = Már vár egy visszaállítás { $when } időpontig. Egy új kérés újraindítja a 72 órát.
recovered-done = Visszakaptad a fiókod. A többi eszközödön kijelentkeztél.
session-ended = Kijelentkeztél. Jelentkezz be újra: a projektjeid továbbra is itt vannak.
login-reset-undoable = Ezt a jelszót az elmúlt 30 napban egy visszaállítás váltotta le. Ha nem te kérted, vond vissza: a fiókod úgy tér vissza, ahogy volt.
login-undo-reset = Visszaállítás visszavonása
reset-undone = A visszaállítás visszavonva. A fiókod olyan, mint előtte.
error-reset-pending = Az új jelszó akkor működik, amikor a visszaállítás életbe lép, 72 órával a kérés után.
error-reset-blocks-key-change = A fiók visszaállítása függőben van. Ez a módosítás akkor működik újra, ha a visszaállítás életbe lép vagy visszavonják.
error-account-disabled = Ezt a fiókot nem sokkal egy visszaállítás után törölték, és törlésre vár. Az előző jelszó még visszavonhatja a visszaállítást.
error-deletion-held = Függőben van egy visszaállítás vagy kulcsváltás. A törléshez most add meg a korábbi helyreállítási kulcsodat.
error-recovery-key-invalid = Ez a helyreállítási kulcs nem nyitja meg ezt a fiókot.
error-recovery-key-held = Ez az új kulcs még nem aktív.
error-project-key-required = Ehhez a projekthez kell a kulcsa. Nyisd meg újra a megosztási linkjéről.
names-or = { $first } vagy { $last }
participants-admin-badge = Admin
edit-project-succession = Ha az utolsó admin kilép a projektből, a legrégebben ott lévő, fiókkal rendelkező tag lesz az admin.
member-sheet-account = Fiókkal rendelkező tag
member-actions = Műveletek: { $name }
member-make-admin = Admin szerep megadása
member-make-admin-hint = Ezután megváltoztathatja a projekt kulcsát és eltávolíthat valakit.
member-made-admin = { $name } mostantól admin.
group-security = Projektbiztonság
group-security-admin = Projektbiztonság · admin vagy
group-rotate = Projektkulcs cseréje
group-rotate-hint = Ha a projekt linkje kiszivárgott: a régi link birtokosai elveszítik a hozzáférést a projekthez.
group-remove = Valaki eltávolítása a projektből
group-remove-hint = Megvonja a hozzáférést, és közben a kulcsot is lecseréli.
group-admins-only = Csak adminoknak.
group-admins-only-account = Csak adminoknak, akiknek van fiókjuk.
group-ask-admin = Kérdezd a projekt adminját: { $names }.
group-ask-admins = Kérdezd a projekt adminjait: { $names }.
group-ask-an-admin = Kérdezd a projekt egyik adminját.
group-with-account = Fiókkal
group-free = Ingyenes
group-sign-in-hint = A projekt egyik adminja ({ $names }) ezután megadhatja neked a szerepet.
group-sign-in-hint-any = A projekt egyik adminja ezután megadhatja neked a szerepet.
group-no-admin = Ennek a projektnek nincs adminja, így a kulcsa nem cserélhető.
group-hide = Valaki elrejtése
group-hide-hint = Elrejti a listákból anélkül, hogy megvonná a hozzáférést: a link és a kulcs továbbra is működik.
group-recreate-hint = Ennek a projektnek nincs adminja. Ha valakit el akarsz távolítani, hozz létre egy új projektet.
group-recreate = Új projekt létrehozása
group-no-admin-yet = Ennek a projektnek még nincs adminja.
group-creator-hint = Csak te lehetsz ennek a projektnek az adminja, ha létrehozol egy fiókot.
group-creator-elsewhere-hint = Csak a projekt létrehozója lehet az adminja, ha létrehoz egy fiókot. Különben hozz létre egy új projektet, ha valakit el akarsz távolítani.
member-revoke-admin = Admin szerep visszavonása
member-revoke-admin-hint = Többé nem változtathatja meg a projekt kulcsát, és nem távolíthat el senkit.
member-revoked-admin = { $name } már nem admin.
member-step-down = Lemondás az admin szerepről
member-step-down-hint = Többé nem változtathatod meg a projekt kulcsát, és nem távolíthatsz el senkit.
member-stepped-down = Már nem vagy admin.
member-remove = Eltávolítás a projektből
member-remove-hint = Megváltoztatja a projekt kulcsát: { $name } többé semmi újat nem olvashat.
member-hide = Elrejtés a listákból
error-user-not-admin = Ez a tag nem admin.
error-creator-proof-invalid = Nem ez az eszköz hozta létre ezt a projektet.
error-project-has-admin = Ennek a projektnek már van adminja.
error-stale-rev = Ezt időközben egy másik eszközön módosították. Próbáld újra.
error-rev-required = A módosítás mentéséhez az alkalmazás újabb verziója kell. Frissítsd az alkalmazást.
participants-reloaded = Valaki időközben módosította a résztvevőket. Újratöltöttük őket: ellenőrizd, és mentsd újra.
participants-reload-unreadable = Néhány résztvevő nem olvasható ezen az eszközön, ezért a résztvevők módosításai nem lettek mentve. Nyisd meg újra a projektet.
error-not-project-admin = Ezt csak a projekt adminjai tehetik meg.
error-user-not-claimed = Ennek a résztvevőnek nincs fiókja, ezért nem lehet admin.
error-project-key-rotated = A projekt kulcsa megváltozott. Kérd el az új linket egy tagtól.
error-project-rotating = A projekt kulcsa éppen változik. Próbáld újra egy pillanat múlva.
error-rotation-expired = A kulcscsere túl sokáig tartott, és megszakadt. Kezdd újra.
error-rotation-rows-changed = A projekt megváltozott a kulcscsere közben. Kezdd újra.
project-rotated-title = Már nincs hozzáférésed ehhez a projekthez
project-rotated-body = A projekt kulcsát az admin megváltoztatta. Kérd el tőle az új linket.
store-locked-title = A mentett adataid zárolva vannak
store-locked-body = A Counted nem tudta megnyitni a telefonon mentett adatokat. Oldd fel a telefont, majd próbáld újra.
store-lost-title = Ez a telefon elvesztette az adatai kulcsát
store-lost-body = A Counted már nem tudja megnyitni a telefonon mentett adatokat. Állítsd vissza, hogy elölről kezdd: a fiókodba mentett projektek bejelentkezéskor visszajönnek.
store-retry = Próbáld újra
store-reset = A telefon visszaállítása
store-reset-warning = A fiókba nem mentett projektek végleg elvesznek.
store-reset-confirm = Visszaállítás, és elvesznek
store-memory-title = Ez a telefon nem tudja megvédeni az adataidat
store-memory-body = A Counted semmit sem ment rá. Jelentkezz be az app minden megnyitásakor, és ott lesznek a projektjeid.
set-aside-title = Megtalált hiányzó projektek: { $count }
set-aside-delete-title = Törlöd ezeket a projekteket?
set-aside-delete-message = Ez az eszköz végleg elveszíti őket.
project-rotated-open-link = Link megnyitása
rotation-remove-title = { $name } eltávolítása a projektből?
rotation-rotate-title = Lecseréled a projektkulcsot?
rotation-remove-body = Egy tag eltávolításakor új kulcs készül. Az új linket meg kell osztanod azokkal, akiknek nincs fiókjuk.
rotation-rotate-body = A régi link birtokosai elveszítik a hozzáférést a projekthez. Az új linket meg kell osztanod azokkal, akiknek nincs fiókjuk.
rotation-boxed =
    { $count ->
        [0] Más tag nem kapja meg automatikusan a kulcsot
       *[other] { $count } tag automatikusan megkapja a kulcsot
    }
rotation-by-link-title = Akiknek el kell küldened az új linket
rotation-by-link-hint = Nekik nincs fiókjuk. Rögtön ezután elküldöd nekik a linket.
rotation-names-and = { $first } és { $last }
rotation-names-and-others = { $names } és még { $count } fő
rotation-confirm-remove = Eltávolítás és kulcscsere
rotation-confirm-rotate = Kulcscsere
claims-reset = Ki kicsoda visszaállítása
claims-reset-title = Visszaállítod, ki kicsoda?
claims-reset-body = Minden tag újra megerősíti a résztvevőjét.
claims-reset-first = Előbb állítsd vissza, ki kicsoda
claims-unsynced = Szinkronizálásra vár
claims-readable = A ki kicsoda újra olvasható
rotation-sealed =
    { $count ->
        [one] { $shown } elem újratitkosítva
       *[other] { $shown } elem újratitkosítva
    }
rotation-done-title = Az új kulcs érvényben van
rotation-done-removed = { $name } már nem tagja a projektnek.
rotation-done-rotated = A projektkulcs megváltozott.
rotation-done-boxed =
    { $count ->
        [0] Más tag nem kapta meg automatikusan a kulcsot.
       *[other] { $count } tag automatikusan megkapta a kulcsot.
    }
rotation-new-link =
    { $count ->
        [0] A projekt új linkje
       *[other] Elküldendő új link · { $count } fiók nélküli személy
    }
rotation-link-renewed = A link sikeresen megújult.
security-securing = Védelem folyamatban…
login-securing-finish = Fejezd be azon az eszközön, amelyet használtál.
login-securing-recovery = Helyreállítási kulcs használata
login-securing-reset = Jelszó visszaállítása
security-recovery-check = Ellenőrizendő
fault-title = Szerverhiba
fault-waiting = Várakozás
fault-ask-link = Link kérése
fault-replace-keys = Kulcsok cseréje
fault-ask-message = Elküldenéd újra a linket ehhez: „{ $name }”?
fault-to-redo = Újra el kell végezni
fault-redo-remove = Eltávolítás: { $name }
manifest-key-change = Kulcsváltás folyamatban
manifest-member-check = Várakozás egy tagra
history-key-changed = Projektkulcs lecserélve
history-member-removed = { $name } már nem tagja a projektnek
history-claim-converted = Fiókkapcsolat frissítve: { $name }
project-rotated-row-hint = A kulcs megváltozott. Kérd el az új linket.

## Settings and Friends redesign (docs/plans/friends-settings-redesign.md)
settings-group-sharing = Megosztás
settings-group-help = Súgó és információk
settings-recovery-key-created = Létrehozva
settings-recovery-key-missing = Létrehozandó
settings-recovery-key-replacing = Csere folyamatban
settings-password = Jelszó
settings-recovery-key-footnote = Helyreállítási kulcs nélkül egy elfelejtett jelszó törli a beállításaidat, a fizetési adataidat és a barátok kódjait.
erase-device-row = Az eszköz törlése
erase-device-row-hint = Kijelentkeztet, és törli az ezen az eszközön mentett adatokat.
account-delete-hint = Azonnali és végleges.
settings-open-source = Nyílt forráskód, AGPL-3.0
settings-upsell-short = Fiók nélkül a projektjeid ezen az eszközön maradnak. Fiókkal mindenhová követnek, titkosítva.
settings-locked-group = Fiókkal
settings-locked-payment-short = Azok látják, akik tartoznak neked
payment-methods-title = Fizetési módok
payment-methods-row-hint = Megosztva a barátaiddal
payment-methods-intro = Megosztva a barátaiddal. A fiókoddal titkosítva.
payment-methods-footnote = A fizetési módot (legfeljebb 20) a projektjeid tagjaival osztod meg, az Elszámolás lapon.
payment-method-shared-pill = Megosztva
payment-method-share-groups = Megosztás a csoportjaidban
payment-method-label-optional = Név (nem kötelező)
payment-method-delete-confirm-title = Törlöd ezt a fizetési módot?
payment-method-delete-confirm-message = { $name } többé nem jelenik meg a projektjeidben.
payment-methods-empty-title = Nincs fizetési mód
payment-methods-empty-body = Add hozzá az IBAN-odat vagy a fizetési alkalmazásodat: akik tartoznak neked, látni fogják.
payment-method-masked = { $kind }, vége: { $last }
friends-to-check = Ellenőrizendő
friends-code-changed-row = Megváltozott a kódja
friends-own-code = A biztonsági kódod
friends-own-code-hint = A barátaid látják ezt a kódot, amikor megnyitják az adatlapodat. Ha náluk is ugyanez, valóban téged hívnak meg.
friends-received = Beérkezett
friends-received-on = Beérkezett: { $date }
friends-pending = Függőben
friends-from-project = Projektből
friends-accept-label = { $email } kérelmének elfogadása
friends-decline-label = { $email } kérelmének elutasítása
friends-send = Küldés
friends-sent-hint = Még nincs fiókja? Szólj neki: az üzenet arra hívja, hogy ezzel a címmel regisztráljon.
friends-add-shares = Ez a személy látni fogja a nevedet és a címedet: { $name }, { $email }
friends-shared-projects = Közös projektek
friends-shared-count = { $count ->
    [one] { $count } közös projekt
   *[other] { $count } közös projekt
}
friends-shared-all = Összes
friends-name-pending = Még nincs neve
settings-name-title = A neved
name-shared-hint = Ezt a nevet látják a barátaid
name-not-shown = Ez a név nem jeleníthető meg. Módosítsd.
friends-mail-checkbox = Meghívó küldése e-mailben is
friends-mail-helper = Az e-mail nincs végpontok közötti titkosítással védve, és a szolgáltatónk kezeli. A címed megjelenik az elküldött e-mailben.
friends-mail-learn-more = Tudj meg többet
friends-sent-mail-hint = A Counted e-mailt küld erre a címre, kivéve, ha nemrég kapott meghívót, vagy leiratkozott.
friends-sent-private-hint = Semmi sem hagyta el a titkosítást.
friends-add-another = Újabb személy hozzáadása
unsubscribe-title = Meghívó e-mailek
unsubscribe-body = Leállítod a Counted összes meghívó e-mailjét erre a címre? A barátaid továbbra is meghívhatnak az alkalmazásban.
unsubscribe-kept = A választásod betartásához a Counted a cím ujjlenyomatát őrzi meg, soha magát a címet.
unsubscribe-confirm = Soha ne küldjön nekem meghívót e-mailben
unsubscribe-done = Kész. A Counted többé nem küld meghívó e-mailt erre a címre.
friends-their-code = A biztonsági kódja
friends-code-compare-hint = Olvassátok fel együtt. Neki is ugyanezt a kódot kell látnia a Barátok oldala tetején.
friends-no-key-hint = Még nem áll készen: a kulcsa akkor jön létre, amikor legközelebb megnyitja a Countedet. Addig nem hívhatod meg.
friends-remove-row = Eltávolítás a barátaim közül
friends-new-code = Új kód
friends-key-changed-hint-short = Ellenőrizzétek ezt a kódot együtt, ezen az alkalmazáson kívül. Addig a meghívók vele le vannak tiltva.
friends-kem-changed-title = A kulcsát lecserélték
friends-kem-changed-body = A kulcsa poszt-kvantum része megváltozott, a kódja viszont nem. A fiók védelme mindkettőt megváltoztatja, így lehet, hogy valaki kicserélte ezt a kulcsot. A meghívók vele továbbra is le vannak tiltva.
friends-kem-changed-hint = Eltávolíthatod, majd új kérelmet küldhetsz: a kulcsa újra rögzítve lesz.
friends-key-unsigned-body = A kulcsai nem egyeznek a kódjával. A meghívók vele továbbra is le vannak tiltva.
friends-compare-again = Hasonlítsd össze újra
friends-verified = Ellenőrizve
friends-verified-hint = Minden kulcsváltozásnál újra össze kell hasonlítanod.
friends-qr = QR-kód
friends-qr-scan = Olvasd be a QR-t
friends-qr-match = A kódok egyeznek
friends-qr-mark = Jelöld ellenőrzöttnek
friends-qr-mismatch = A kódok eltérnek
friends-qr-none = Nem található kód
friends-pending-sheet = Kérelem elküldve, függőben.
friends-withdraw-row = Kérelem visszavonása
friends-empty-title = Még nincsenek barátaid
friends-empty-body = Adj hozzá valakit e-mailben, majd hívd meg egy projektbe link megosztása nélkül.
friends-requests-empty-title = Nincsenek kérelmek
friends-requests-empty-body = A kapott és küldött kérelmek itt jelennek meg.
friends-code-hidden = A kódod rejtve van.
friends-code-hidden-body = A fiókodhoz küldött egyik kulcs nem egyezik ezzel az eszközzel. A meghívók itt ki vannak kapcsolva.

### Link preview

share-preview-title = Közös kiadásaink a Countedon
share-preview-description = Nyisd meg a linket, és lásd a kiadásokat, meg hogy ki kinek mennyivel tartozik. Fiók nélkül, a saját eszközödön titkosítva.

### Currency names

currency-EUR = Euró
currency-AED = EAE-dirham
currency-AFN = Afgán afghani
currency-ALL = Albán lek
currency-AMD = Örmény dram
currency-AOA = Angolai kwanza
currency-ARS = Argentin peso
currency-AUD = Ausztrál dollár
currency-AWG = Arubai florin
currency-AZN = Azerbajdzsáni manat
currency-BAM = Bosznia-hercegovinai konvertibilis márka
currency-BBD = Barbadosi dollár
currency-BDT = Bangladesi taka
currency-BHD = Bahreini dinár
currency-BIF = Burundi frank
currency-BMD = Bermudai dollár
currency-BND = Brunei dollár
currency-BOB = Bolíviai boliviano
currency-BRL = Brazil real
currency-BSD = Bahamai dollár
currency-BTN = Bhutáni ngultrum
currency-BWP = Botswanai pula
currency-BYN = Belarusz rubel
currency-BZD = Belize-i dollár
currency-CAD = Kanadai dollár
currency-CDF = Kongói frank
currency-CHF = Svájci frank
currency-CLP = Chilei peso
currency-CNY = Kínai jüan
currency-COP = Kolumbiai peso
currency-CRC = Costa Rica-i colon
currency-CUP = Kubai peso
currency-CVE = Zöld-foki escudo
currency-CZK = Cseh korona
currency-DJF = Dzsibuti frank
currency-DKK = Dán korona
currency-DOP = Dominikai peso
currency-DZD = Algériai dínár
currency-EGP = Egyiptomi font
currency-ERN = Eritreai nakfa
currency-ETB = Etiópiai birr
currency-FJD = Fidzsi dollár
currency-FKP = Falkland-szigeteki font
currency-GBP = Angol font
currency-GEL = Grúz lari
currency-GHS = Ghánai cedi
currency-GIP = Gibraltári font
currency-GMD = Gambiai dalasi
currency-GNF = Guineai frank
currency-GTQ = Guatemalai quetzal
currency-GYD = Guyanai dollár
currency-HKD = Hongkongi dollár
currency-HNL = Hondurasi lempira
currency-HTG = Haiti gourde
currency-HUF = Magyar forint
currency-IDR = Indonéz rúpia
currency-ILS = Izraeli új sékel
currency-INR = Indiai rúpia
currency-IQD = Iraki dínár
currency-IRR = Iráni riál
currency-ISK = Izlandi korona
currency-JMD = Jamaicai dollár
currency-JOD = Jordániai dínár
currency-JPY = Japán jen
currency-KES = Kenyai shilling
currency-KGS = Kirgizisztáni szom
currency-KHR = Kambodzsai riel
currency-KMF = Comorei frank
currency-KPW = Észak-koreai won
currency-KRW = Dél-koreai won
currency-KWD = Kuvaiti dínár
currency-KYD = Kajmán-szigeteki dollár
currency-KZT = Kazahsztáni tenge
currency-LAK = Laoszi kip
currency-LBP = Libanoni font
currency-LKR = Srí Lanka-i rúpia
currency-LRD = Libériai dollár
currency-LSL = Lesothoi loti
currency-LYD = Líbiai dínár
currency-MAD = Marokkói dirham
currency-MDL = Moldován lei
currency-MGA = Madagaszkári ariary
currency-MKD = Macedón dénár
currency-MMK = Mianmari kyat
currency-MNT = Mongóliai tugrik
currency-MOP = Makaói pataca
currency-MRU = Mauritániai ouguiya
currency-MUR = Mauritiusi rúpia
currency-MVR = Maldív-szigeteki rufiyaa
currency-MWK = Malawi kwacha
currency-MXN = Mexikói peso
currency-MYR = Malajziai ringgit
currency-MZN = Mozambiki metikális
currency-NAD = Namíbiai dollár
currency-NGN = Nigériai naira
currency-NIO = Nicaraguai córdoba
currency-NOK = Norvég korona
currency-NPR = Nepáli rúpia
currency-NZD = Új-zélandi dollár
currency-OMR = Ománi riál
currency-PAB = Panamai balboa
currency-PEN = Perui sol
currency-PGK = Pápua új-guineai kina
currency-PHP = Fülöp-szigeteki peso
currency-PKR = Pakisztáni rúpia
currency-PLN = Lengyel zloty
currency-PYG = Paraguayi guarani
currency-QAR = Katari riál
currency-RON = Román lej
currency-RSD = Szerb dinár
currency-RUB = Orosz rubel
currency-RWF = Ruandai frank
currency-SAR = Szaúdi riál
currency-SBD = Salamon-szigeteki dollár
currency-SCR = Seychelle-szigeteki rúpia
currency-SDG = Szudáni font
currency-SEK = Svéd korona
currency-SGD = Szingapúri dollár
currency-SHP = Szent Ilona-i font
currency-SLE = Sierra Leone-i leone
currency-SOS = Szomáli shilling
currency-SRD = Suriname-i dollár
currency-SSP = Dél-szudáni font
currency-STN = São Tomé és Príncipe-i dobra
currency-SVC = Salvadori colón
currency-SYP = Szíriai font
currency-SZL = Szvázi lilangeni
currency-THB = Thai baht
currency-TJS = Tádzsikisztáni somoni
currency-TMT = Türkmenisztáni manat
currency-TND = Tunéziai dínár
currency-TOP = Tongai paanga
currency-TRY = Török líra
currency-TTD = Trinidad és Tobago-i dollár
currency-TWD = Tajvani új dollár
currency-TZS = Tanzániai shilling
currency-UAH = Ukrán hrivnya
currency-UGX = Ugandai shilling
currency-USD = USA-dollár
currency-UYU = Uruguayi peso
currency-UZS = Üzbegisztáni szom
currency-VES = Venezuelai bolivar
currency-VND = Vietnámi dong
currency-VUV = Vanuatui vatu
currency-WST = Nyugat-szamoai tala
currency-XAF = CFA frank BEAC
currency-XCD = Kelet-karibi dollár
currency-XCG = Caribbean Guilder
currency-XOF = CFA frank BCEAO
currency-XPF = Csendes-óceáni valutaközösségi frank
currency-YER = Jemeni riál
currency-ZAR = Dél-afrikai rand
currency-ZMW = Zambiai kwacha
currency-ZWG = Zimbabwe Gold
badges-title = Saját jelvényeim
badges-row-count = { $earned } / { $total }
badges-collection = Saját gyűjteményem
badges-family-discovery = Felfedezés
badges-family-security = Biztonság
badges-family-together = Együtt
badges-family-personal = Saját kiadások
badges-show = Jelvények megjelenítése
badges-show-hint = A gyűjtemény és a „Jelvény megszerezve” üzenetek
badges-private = Senki más nem látja ezeket a jelvényeket. A készülékeden számolódnak ki, és semmit sem oldanak fel.
badges-earned-toast = Jelvény megszerezve: { $name }.
badges-earned-on = Megszerezve: { $date }
badges-locked = Még nincs meg
badge-premier-ticket = Első blokk
badge-premier-ticket-how = Szkennelj be egy blokkot egy kiadás kitöltéséhez.
badge-touriste = Utazás
badge-touriste-how = Adj hozzá kiadást a projektétől eltérő pénznemben, például itt: Saját kiadások.
badge-recurrent = Ismétlődés
badge-recurrent-how = Hozz létre ismétlődő kiadást.
badge-demenagement = Költözés
badge-demenagement-how = Importálj egy projektet a Tricountból.
badge-archiviste = Archívum
badge-archiviste-how = Exportálj egy projektet CSV vagy JSON formátumban.
badge-hors-ligne = Offline
badge-hors-ligne-how = Módosíts egy projektet kapcsolat nélkül: a módosítás elküldődik, amint újra online vagy.
badge-sur-mesure = Testre szabva
badge-sur-mesure-how = Hozz létre saját kategóriát.
badge-cle-de-secours = Tartalékkulcs
badge-cle-de-secours-how = Mentsd el a helyreállítási kulcsodat: visszakapod vele a projektjeidet, ha elfelejted a jelszavad.
badge-code-verifie = Kód ellenőrizve
badge-code-verifie-how = Erősítsd meg egy barátod biztonsági kódját kulcscsere után.
badge-cle-changee = Kulcs lecserélve
badge-cle-changee-how = Cseréld le egy projekt első kulcsát.
badge-a-plusieurs = Társaságban
badge-a-plusieurs-how = Valaki saját fiókkal csatlakozik az egyik projektedhez.
badge-premier-ami = Első barátság
badge-premier-ami-how = Adj hozzá valakit barátként.
badge-coordonnees-partagees = Adatok megosztva
badge-coordonnees-partagees-how = Ossz meg egy fizetési módot a barátaiddal.
badge-premier-budget = Első költségkeret
badge-premier-budget-how = Állíts be költségkeretet itt: Saját kiadások.
badge-budget-tenu = Költségkeret betartva
badge-budget-tenu-how = Egy teljes hónapon át maradj minden költségkereted alatt itt: Saját kiadások.
badges-shown = Megjelenített jelvény
badges-shown-none = Nincs
badges-shown-hint = A megosztott projektjeid többi tagja látja. Alapértelmezés szerint nincs.
badge-premiere-heure = Kezdetektől
badge-premiere-heure-how = A fiók 2027. január 1. előtt jött létre.
badge-anniversaire = Évforduló
badge-anniversaire-how = Évek a Countedon: { $years }
badge-shown-note = Semmit sem mond arról, mennyire megbízható valaki, és nem ad jogot a projektben.
members-title = Tagok
members-hint = Koppints egy jelvényre a részletekért.
members-add = Hozzáadás
members-share-link = Link megosztása
members-add-confirm = { $count } hozzáadása
members-added = { $count ->
    [one] Tag hozzáadva
   *[other] { $count } tag hozzáadva
}
members-add-friend = Barát

# First project (docs/plans/onboarding-ux.md)
onboarding-question = Mivel kezdjük?
onboarding-share = Megosztás barátokkal
onboarding-track = Kiadásaim követése
personal-signedout-title = A kiadásaid, csak neked
personal-signedout-line = Ingyenes, titkosított fiókban.
personal-signedout-login = Már van fiókom
me-sign-in-title = Jelentkezz be újra
me-sign-in-line = Hogy megnyithasd a kiadásaidat ezen az eszközön.
me-restart = Újrakezdés
add-project-currency-fixed = A létrehozáskor rögzül.
add-project-next = Tovább
add-project-people-title = Résztvevők
add-project-me-placeholder = A keresztneved
participants-with = Velük
participants-guest-name = Keresztnév
participants-from-friends = A barátaim közül
project-invite-title = Hívd meg a résztvevőket

santa-title-tag = Ingyenes angyalka sorsoló, e-mail nélkül · Counted
santa-meta-description = Szervezd meg az angyalkázást 2 perc alatt: ingyenes Secret Santa sorsolás fiók és e-mail nélkül, kizárt párokkal és személyenként egy linkkel.
santa-h1 = Angyalka sorsoló
santa-subtitle = Ingyenes névhúzás 2 perc alatt.
santa-chip-no-email = E-mail nélkül
santa-chip-no-account = Fiók nélkül
santa-chip-nothing-stored = Semmit sem tárolunk
santa-app-link = Az app
santa-step-event = 1 · Az esemény
santa-step-people = 2 · A résztvevők
santa-step-draw = 3 · A sorsolás
santa-event-name = Név
santa-event-name-placeholder = Családi karácsony
santa-event-date = Dátum
santa-event-budget = Keret
santa-event-budget-placeholder = 10 000 Ft
santa-rules = Szabályok mindenkinek
santa-optional = (nem kötelező)
santa-rule-main = Kézzel készített
santa-rule-occasion = Használt is lehet
santa-rule-devine = Kitaláljuk, ki kitől kapta
santa-rule-emballage = Újrahasználható csomagolás
santa-rule-mot = Pár kedves sor mellé
santa-rule-other = Valami más? (pl. téma: retró)
santa-next = Tovább
santa-back = Vissza
santa-local-note = Semmi sem hagyja el a böngésződet: a sorsolás az eszközödön történik.
santa-organiser-in = Én is részt veszek
santa-organiser-name = A keresztneved
santa-me = (én)
santa-add-person = Keresztnév hozzáadása
santa-add = Hozzáadás
santa-remove = { $name } eltávolítása
santa-pairs = Kizárt párok
santa-pairs-hint = Ez a két ember nem húzhatja egymást.
santa-pair = { $a } és { $b }
santa-pair-add = Hozzáadás
santa-pair-remove = Pár eltávolítása
santa-min-people = Legalább { $count } fő.
santa-problem-event = Adj nevet az eseménynek.
santa-problem-name = Hiányzik egy keresztnév.
santa-problem-few = Legalább 4 ember kell.
santa-problem-many = Legfeljebb 50 ember.
santa-problem-same = Két embernek ugyanaz a neve.
santa-problem-no-draw = Így nem lehet sorsolni: törölj egy kizárt párt.
santa-kind = Milyen sorsolás legyen?
santa-kind-secret = Titkos
santa-kind-revealed = Minden látható
santa-per-person = Mindenki megajándékoz
santa-one-person = 1 embert
santa-two-people = 2 embert
santa-summary = { $count } fő
santa-draw = Sorsolás
santa-drawn = Kész a sorsolás
santa-drawn-text = Megvan a sorsolás, most már elküldheted mindenkinek a saját linkjét.
santa-see-mine = Az enyém
santa-share = Megosztás
santa-copy = { $name } linkjének másolása
santa-sent = Elküldve
santa-copied = Link másolva.
santa-links-note = A linkek ebben a böngészőben maradnak. Gyere vissza erre az oldalra, ha újra el akarod küldeni őket.
santa-redraw = Újrasorsolás
santa-redraw-warning = A már elküldött linkek a régi sorsolást mutatják. Koppints újra a megerősítéshez.
santa-new = Új sorsolás
santa-share-message = { $name }, itt a linked ehhez az angyalkázáshoz: „{ $event }”. Ha nem nyílik meg, nyisd meg a böngésződben.
santa-you-give = { $name }, neked őt kell megajándékoznod:
santa-and = { $a } és { $b }
santa-keep-secret = Maradjon titok! Ez a link csak a tiéd, ne küldd tovább.
santa-all-pairs = Ki kit ajándékoz meg
santa-cta-title = Közösen fizetitek a vacsorát?
santa-cta-text = A Counted vezeti a számlát.
santa-cta = Megnézem
santa-organise-mine = Saját sorsolás szervezése
santa-bad-link = Ez a link hiányos. Kérd el újra a szervezőtől.
santa-how = Hogyan működik
santa-how-1-title = Add meg a neveket
santa-how-1 = És szükség esetén a kizárt párokat. Legalább 4 fő.
santa-how-2-title = Sorsolj
santa-how-2 = Titkosan vagy mindent láthatóan. Mindenki 1 vagy 2 embert ajándékoz meg.
santa-how-3-title = Küldd el a linkeket
santa-how-3 = WhatsAppon, SMS-ben vagy ahogy szeretnéd. Mindenki csak a sajátját látja.
santa-faq = Kérdések
santa-faq-email-q = Kell hozzá e-mail-cím?
santa-faq-email-a = Nem. A linkeket te küldöd el, azon az üzenetküldőn, amelyiken szeretnéd.
santa-faq-organiser-q = A szervező is részt vehet?
santa-faq-organiser-a = Igen. Az ő képernyője csak a saját eredményét mutatja.
santa-faq-seen-q = Mit láttok a sorsolásunkból?
santa-faq-seen-a = Semmit. A sorsolás a böngésződben történik, és minden eredmény a linkben utazik, amelyet a szerverünk soha nem kap meg.
santa-faq-lost-q = Mi van, ha elvesztem a linkeket?
santa-faq-lost-a = 30 napig megmaradnak abban a böngészőben, ahol a sorsolás készült. Különben sorsolj újra.
santa-pair-start = Egy kizárt pár
santa-you = (te)
santa-intro = Sorsoljátok ki az ajándékozást 2 perc alatt. Mindenki saját linket kap, és megtudja, kit ajándékoz meg.
santa-tick-free = Ingyenes, fiók és e-mail-cím nélkül
santa-tick-pairs = Kizárt párok: egy pár sosem húzza egymást
santa-tick-private = A sorsolás a böngésződben történik: mi semmit sem látunk
santa-banner-title = Közösen álljátok a karácsonyi vacsorát?
santa-banner-text = A Counted elosztja a költségeket a barátok között. Titkosítva, ingyen.
santa-banner-cta = Ismerd meg a Countedet
santa-nav-features = Funkciók
santa-nav-guides = Útmutatók
santa-nav-help = Súgó
santa-open-app = App megnyitása
santa-copied-mark = Másolva
santa-copy-short = Másolás
widget-pick = Válassz projektet
widget-pick-action = Választás
widget-gone = A projekt nem érhető el
widget-new-month = Új hónap
widget-open = Megnyitás
widget-sheet-title = Widget
widget-hide-amounts = Összegek elrejtése
widget-amounts-hidden = Összegek elrejtve
widget-you = Te
widget-pays-next = fizet
widget-more =
    { $count ->
        [one] +{ $count } további
       *[other] +{ $count } további
    }
widget-owes-you = { $name } tartozik neked
widget-you-owe = Tartozol: { $name }
widget-list-empty = Nincs projekt
widget-label-balance = Projekt egyenlege
widget-label-list = Projektjeim
app-fault-title = A Counted már nem válaszol
app-fault-reload = Újratöltés
boot-old-title = Ez a böngésző túl régi a Countedhez
boot-old-continue = Folytatás mégis
engine-old-title = A Counted használatához frissítsd az Android System WebView-t
error-certificate = Nem jött létre biztonságos kapcsolat. Ellenőrizd a telefon dátumát és idejét, vagy próbálj másik hálózatot.
undo = Visszavonás
category-group-with = Csoportosítás ezzel…
category-group-title = „{ $name }” csoportosítása
category-group-confirm = Csoportosítás
category-group-joined = „{ $name }” mostantól ide számít: „{ $parent }”
category-group-count =
    { $count ->
        [one] { $count } kategória
       *[other] { $count } kategória
    }
category-group-head = fő
category-group-about = A csoportosításról
category-group-about-body = A kategóriák csak a statisztikákban vannak csoportosítva. A projektekben megmaradnak a nevek.
category-group-separate = Leválasztás
category-group-separate-name = „{ $name }” leválasztása
category-group-separate-all = Összes leválasztása
category-group-separated = „{ $name }” leválasztva
category-group-separated-all =
    { $count ->
        [one] { $count } kategória leválasztva
       *[other] { $count } kategória leválasztva
    }
category-group-counted = ide számít: „{ $name }”
category-group-counted-title = Az Összes projekt nézetben ide számít
category-group-only-you = Ezt csak te látod
charts-own-projects =
    { $count ->
        [one] { $count } projekt
       *[other] { $count } projekt
    }
bulk-select = Kijelölés
bulk-selected = { $count } kijelölve
bulk-all = Mind
bulk-none = Egyik sem
bulk-category-title = Kategória · { $count }
bulk-category-done =
    { $count ->
        [one] { $count } kiadás · { $category }
       *[other] { $count } kiadás · { $category }
    }
