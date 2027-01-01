# Slovenčina. Kompletné s výnimkou právnych textov (legal-, terms-, privacy-), ktoré existujú len po
# anglicky a francúzsky a pri každej správe zvlášť sa vracajú k en.ftl.

### Common

loading = Načítava sa…
cancel = Zrušiť
discard-title = Zahodiť zmeny?
discard-message = Zadané údaje sa stratia.
discard = Zahodiť
confirm = Potvrdiť
retry = Skúsiť znova
delete = Odstrániť
back = Späť
language = Jazyk
theme = Motív
theme-light = Svetlý
theme-dark = Tmavý
theme-system = Systémový
theme-hint-device = Uložené len v tomto zariadení.
theme-hint-system = Riadi sa vzhľadom tohto zariadenia.

### Navigation

nav-main = Hlavná navigácia
nav-projects = Projekty
nav-charts = Štatistiky
nav-settings = Nastavenia
nav-personal = Osobné
nav-friends-requests = { $count ->
    [one] { $count } žiadosť
    [few] { $count } žiadosti
    [many] { $count } žiadosti
   *[other] { $count } žiadostí
}
nav-friends-codes = { $count ->
    [one] { $count } kód na kontrolu
    [few] { $count } kódy na kontrolu
    [many] { $count } kódu na kontrolu
   *[other] { $count } kódov na kontrolu
}
settings-waiting = na dokončenie
dock-notice-title = Dolná lišta sa mení
dock-notice-personal = Karta Osobné
dock-notice-friends = Karta Priatelia
dock-notice-charts = Hore na stránke Projekty a v každom projekte
dock-notice-settings = Vpravo hore na stránke Projekty

### Connectivity

offline-banner = Offline
offline-pending =
    { $count ->
        [one] { $count } čakajúca
        [few] { $count } čakajúce
        [many] { $count } čakajúcich
       *[other] { $count } čakajúcich
    }

sync-conflict-edit = Konflikt: úprava „{ $name }“ zlyhala (položka odstránená). Preskočené.
sync-conflict-other = Konflikt: operácia s „{ $name }“ zlyhala (položka odstránená). Preskočené.
sync-error = Chyba synchronizácie: { $reason }
sync-held = Zmenu „{ $name }“ sa nepodarilo odoslať. Zostáva v tomto zariadení.
sync-held-unnamed = Jednu zmenu sa nepodarilo odoslať. Zostáva v tomto zariadení.
sync-storage-full = Úložisko tohto zariadenia je plné: synchronizácia sa zastavila. Tvoje zmeny zostávajú tu a odošlú sa neskôr.
queue-not-saved = Túto zmenu sa v tomto zariadení nepodarilo uložiť. Nič sa nezmenilo.
unsent-title = Neodoslané zmeny
unsent-row-hint = Tieto zmeny sa teraz z tohto zariadenia nedajú odoslať. Zostanú tu, kým ich nebude možné odoslať, alebo kým ich nezahodíš.
unsent-body = Ťuknutím na zmenu ju zahodíš.
unsent-body-choice = Ťuknutím na zmenu ju zobrazíš alebo zahodíš.
unsent-unnamed = Zmena bez názvu
unsent-discard-title = Zahodiť túto zmenu?
unsent-discard-message = Odstráni sa z tohto zariadenia a nikdy sa neodošle.
unsent-discard-failed = Túto zmenu sa nepodarilo zahodiť: úložisko tohto zariadenia je plné.
choice-toast = Tvoju zmenu „{ $name }“ sa nepodarilo odoslať: čaká na tvoju voľbu.
choice-toast-unnamed = Jednu zmenu sa nepodarilo odoslať: čaká na tvoju voľbu.
choice-badge = Čaká na voľbu
choice-unsent-waiting = Čaká na tvoju voľbu
choice-unsent-discard-only = Dá sa len zahodiť
choice-kind-edit = Úprava výdavku
choice-kind-delete = Odstránenie výdavku
choice-kind-add = Nový výdavok
choice-kind-project = Úprava projektu
choice-conflict-title = Čo si chceš ponechať?
choice-conflict-body = To isté sa v projekte zmenilo skôr, než sa tvoju zmenu podarilo odoslať. Pri každej časti vyber, čo si ponecháš. Dovtedy tvoja zmena zostáva v tomto zariadení.
choice-part-money = Suma a rozdelenie
choice-part-project = Názov a popis
choice-part-newer = Túto časť tu nemožno zobraziť. Na výber aktualizuj aplikáciu.
choice-theirs = Teraz v projekte
choice-theirs-by = Autor zmeny: { $name }
choice-mine = Tvoja zmena
choice-keep-mine = Ponechať moju
choice-keep-theirs = Ponechať to z projektu
choice-keep-theirs-hint = Tvoja zmena v tejto časti sa zahodí.
choice-pick-each = Pri každej časti vyber, čo si ponecháš.
choice-apply = Použiť moje voľby
choice-discard-mine = Zahodiť moju zmenu
choice-changed-again = Tento výdavok sa v projekte od tvojej voľby znova zmenil. Vyber znova.
choice-gone-title = Tento výdavok bol odstránený
choice-gone-body = Bol odstránený skôr, než sa tvoju zmenu podarilo odoslať, a odstránený zostane. Ak ho ešte potrebuješ, skopíruj zadané údaje alebo pridaj nový výdavok.
choice-gone-new-title = Tento výdavok sa nepodarilo pridať
choice-gone-new-body = Projekt bol odstránený alebo už doň nepatríš. Ak výdavok ešte potrebuješ, skopíruj zadané údaje.
choice-gone-project-title = Tento projekt bol odstránený
choice-gone-project-body = Bol odstránený skôr, než sa tvoju zmenu podarilo odoslať, a odstránený zostane. Tu je projekt tak, ako ho videlo toto zariadenie, s tvojou zmenou.
choice-entered = Zadané údaje
choice-copy-all = Skopírovať všetko
choice-copy-value = Skopírovať túto hodnotu
choice-discard = Zahodiť túto zmenu
choice-remove-title = Tento výdavok bol zmenený
choice-remove-body = V projekte sa zmenil skôr, než sa tvoje odstránenie podarilo odoslať. Tu je výdavok taký, aký je teraz.
choice-remove-keep = Ponechať výdavok
choice-remove-anyway = Aj tak odstrániť
choice-remove-confirm-title = Odstrániť tento výdavok?
choice-remove-confirm-body = Toto odstránenie čaká na tvoje potvrdenie. Tu je výdavok taký, aký je teraz.
choice-move-body = V projekte sa zmenil skôr, než sa tvoj presun podarilo odoslať. Nič sa nepresunulo. Tu je výdavok taký, aký je teraz. Ak ho aj tak presunieš, táto zmena sa stratí.
choice-move-cancel = Zrušiť presun
choice-move-anyway = Aj tak presunúť
choice-moved-body = Skopíroval sa do „{ $project }“ a potom sa tu zmenil skôr, než sa ho podarilo z tohto projektu odstrániť. Zatiaľ je v oboch projektoch. Tu je ten z tohto projektu taký, aký je teraz. Ak ho aj tak presunieš, táto zmena sa stratí.
choice-part-status = Stav
choice-on-device = V tomto zariadení
choice-on-device-body = Táto zmena čaká na tvoje potvrdenie. Pri každej časti vyber, čo si ponecháš. Dovtedy tvoja zmena zostáva v tomto zariadení.
choice-unreadable-expense = Tento výdavok sa teraz nedá overiť. Skús to znova, keď budeš online.
choice-unreadable-project = Tento projekt sa teraz nedá overiť. Skús to znova, keď budeš online.
choice-nothing-left = Už nebolo čo zahodiť: táto zmena už bola odoslaná alebo zahodená.

### Errors

error-network = Server je nedostupný. Skontroluj pripojenie na internet.
error-rate-limited = Server je preťažený. Skús to znova o chvíľu.
error-generic = Niečo sa pokazilo. Skús to znova.

error-invalid-email = Táto e-mailová adresa nie je platná.
error-invalid-password = Toto heslo nie je platné.
error-password-too-short = Heslo musí mať aspoň 12 znakov.
error-client-outdated = Táto verzia aplikácie je zastaraná. Na prihlásenie ju aktualizuj.
error-invalid-link = Tento odkaz nie je platný.
error-batch-too-large = Príliš veľa položiek naraz.
error-payers-required = Vyber aspoň jedného platcu.
error-debtors-required = Vyber aspoň jednu osobu, ktorá dlhuje.
error-duplicate-participant = Účastník sa na rovnakej strane objavuje dvakrát.
error-participant-not-in-project = Tento účastník nie je súčasťou projektu.
error-too-many-participants = Príliš veľa účastníkov na jeden výdavok.
error-invalid-credentials = Nesprávny e-mail alebo heslo.
error-unauthenticated = Na túto akciu sa prihlás.
error-email-not-verified = Tvoja e-mailová adresa ešte nie je overená.
error-project-not-found = Tento projekt už neexistuje.
error-expense-not-found = Tento výdavok už neexistuje.
error-storage-full = Úložisko je plné: kľúč tohto projektu sa v tomto zariadení nepodarilo uložiť. Uschovaj si odkaz na zdieľanie.
error-user-not-found = Tento účastník už neexistuje.
error-tricount-not-found = Tricount sa nenašiel alebo jeho API vrátilo chybu.
error-too-many-members = Tento projekt dosiahol limit členov.
error-identity-taken = Tohto účastníka si už nárokoval iný účet.
error-claim-proof-invalid = Toto zariadenie nemá kľúč projektu, takže si nemôže nárokovať účastníka. Znova otvor odkaz na zdieľanie.
error-user-has-payments = Tento účastník má v projekte výdavky a nedá sa odstrániť.
error-resend-cooldown = Pred vyžiadaním ďalšieho e-mailu počkaj 60 sekúnd.
error-self-friend-request = Nemôžeš si pridať sám seba ako priateľa.
error-not-a-friend = Pozvať môžeš len ľudí zo svojho zoznamu priateľov.
error-friend-has-no-key = Tento priateľ ešte neotvoril najnovšiu verziu aplikácie. Požiadaj ho, aby sa raz prihlásil, a skús to znova.
error-friend-request-not-found = Táto žiadosť o priateľstvo už neexistuje.
error-invitation-not-found = Táto pozvánka už neexistuje.
error-too-many-friend-requests = Príliš veľa žiadostí o priateľstvo. Skús to zajtra.
error-too-many-invitations = Príliš veľa čakajúcich pozvánok.
error-invalid-kdf-salt = Nastavenia šifrovania nie sú platné. Aktualizuj aplikáciu a skús to znova.
error-mixed-project-batch = Títo účastníci nie sú všetci v rovnakom projekte.
error-invalid-payload = Táto verzia aplikácie odoslala údaje, ktoré server neprijíma. Aktualizuj ju a skús to znova.
error-invalid-public-key = Tvoj šifrovací kľúč nie je platný. Aktualizuj aplikáciu a skús to znova.
error-display-name-stale = Tvoje meno sa zmenilo na inom zariadení. Skús to znova.
error-payment-methods-stale = Tvoje platobné údaje sa zmenili na inom zariadení. Načítaj znova a skús to.

### Auth

field-email = E-mail
field-email-placeholder = ty@priklad.sk
field-password = Heslo
field-name = Meno
field-name-placeholder = Jana Nováková

login-title = Prihlásiť sa
login-submit = Prihlásiť sa
login-submitting = Prihlasovanie…
login-password-placeholder = Tvoje heslo
login-no-account = Ešte nemáš účet?
login-unverified = Tvoja e-mailová adresa ešte nie je overená. Skontroluj schránku alebo si nechaj odkaz poslať znova.
login-maybe-unverified = Nový účet? Najprv over svoju adresu odkazom, ktorý sme ti poslali, alebo si ho pošli znova.
login-resend = Poslať overovací odkaz znova
login-resending = Odosiela sa…
login-resend-sent = E-mail odoslaný - skontroluj schránku.

register-submit = Vytvoriť účet
register-submitting = Vytvára sa…
register-have-account = Už máš účet?
register-password-placeholder = Aspoň 12 znakov
register-password-warning = Heslo si zapíš: nikdy ho nevidíme a nemôžeme ti ho vrátiť.
register-check-email-title = Skontroluj e-mail
register-email-sent = E-mail odoslaný
register-email-sent-hint = Na aktiváciu účtu klikni na odkaz v schránke.
register-not-received-prefix = Neprišiel? Skontroluj spam alebo sa
register-sign-in-link = prihlás
register-not-received-suffix = a nechaj si odkaz poslať znova.
register-terms-prefix = Vytvorením účtu prijímaš naše
register-terms-link = podmienky používania
register-terms-and = a naše
register-privacy-link = zásady ochrany súkromia
register-invited-title = Čaká na teba žiadosť o zdieľanie
register-invited-body = Vytvor si účet s adresou, na ktorú prišla pozvánka: žiadosť sa tam zobrazí.
register-email-from-link = Vyplnené z odkazu: skontroluj, či je to tvoja adresa.
register-perks-title = S účtom
register-perk-friends = Priatelia ťa pridajú podľa tvojej adresy
register-perk-payment = Zdieľaj svoje platobné údaje jedným ťuknutím
register-continue-without = Pokračovať bez účtu
register-continue-without-hint = Žiadosť počká 30 dní: vytvor si účet s touto adresou, kedykoľvek chceš.

settings-title = Nastavenia
settings-preferences = Predvoľby
settings-preferences-local = Uložené na tomto zariadení.
settings-preferences-synced = Synchronizované s tvojím účtom, šifrované.
settings-anonymous-title = Nie si prihlásený
settings-upsell-title = Tvoje projekty na každom zariadení
settings-upsell-free = Zadarmo

account-logout = Odhlásiť sa
account-logging-out = Odhlasovanie…
account-delete-title = Odstrániť môj účet
account-delete-confirm-title = Odstrániť účet
account-delete-confirm-message = Tvoj účet, relácie a zoznam projektov budú trvalo odstránené. Bez hesla sa pre teba šifrované dáta zdieľaného projektu stanú nečitateľnými - to sa nedá vrátiť späť.
erase-device-title = Vymazať toto zariadenie?
erase-device-body = Projekty, ich kľúče a vyrovnávacia pamäť na tomto zariadení sa vymažú a potom sa relácia ukončí. Tvoje projekty zostávajú na tvojom účte: prihlás sa znova a získaš ich späť.
erase-device-checking = Overujem, či sú tvoje projekty na tvojom účte…
erase-device-pending = Zmeny čakajúce na odoslanie: { $count }. Pripoj sa znova na internet a skús to znova.
erase-device-pending-unsent = Zmeny, ktoré sa nedajú odoslať: { $count }. Zahoď ich v časti „Neodoslané zmeny“ a skús to znova.
erase-device-unreachable = Nepodarilo sa overiť, či sú tvoje projekty na tvojom účte. Skontroluj pripojenie a skús to znova.
erase-device-at-risk = Tieto projekty nie sú na tvojom účte a stratia sa. Ak si ich chceš ponechať, zruš to a najprv skopíruj ich odkaz:
erase-device-unconfirmed = Projekt vytvorený v tomto zariadení server nepotvrdil. Ak existuje, jeho kľúč má len toto zariadenie a vymazaním ho natrvalo stratíš.
erase-device-unconfirmed-other-account = Bol vytvorený pod iným účtom: ak si ho chceš ponechať, najprv sa prihlás týmto účtom.
erase-device-unfinished = Zabezpečenie nie je dokončené: po vymazaní ho toto zariadenie už nedokončí.
erase-device-confirm = Vymazať a odhlásiť
erase-device-confirm-anyway = Napriek tomu vymazať
erase-device-erasing = Mazanie…

settings-payment-methods = Platobné údaje
payment-method-kind = Spôsob
payment-method-kind-other = Iný
payment-method-label = Názov
payment-method-label-placeholder = Hlavný účet
payment-method-value = Údaje
payment-method-value-placeholder = IBAN, telefónne číslo, používateľské meno…
payment-method-add = Pridať
payment-method-deleted = Platobná metóda odstránená.
payment-method-value-required = Vyplň údaje každej platobnej metódy alebo ju odstráň.
payment-method-label-required = Pomenuj svoju vlastnú metódu.
payment-method-too-long = To je príliš dlhé - skráť to.
payment-method-invalid-characters = Odstráň zalomenia riadkov alebo neviditeľné znaky.
payment-method-limit = Môžeš uložiť až { $max } platobných metód.
payment-methods-saved = Platobné údaje uložené.
payment-methods-offline = Na uloženie platobných údajov musíš byť online.
payment-methods-stale = Tvoje platobné údaje boli zmenené na inom zariadení. Boli znova načítané - skús to prosím znova.
payment-methods-key-missing = Na správu platobných údajov sa znova prihlás.
payment-method-copy = Kopírovať { $name }
payment-method-copied = Skopírované.
payment-method-copy-failed = Kopírovanie zlyhalo - označ text a skopíruj ho ručne.

verify-email-checking = Overuje sa e-mailová adresa…
verify-email-welcome = E-mail overený - vitaj v Counted!
verify-email-request-waiting = E-mail overený. Čaká na teba žiadosť o zdieľanie.
verify-email-back-to-login = Späť na prihlásenie
verify-email-intro = Zadaj svoje heslo a potvrď, že táto adresa je tvoja.
verify-email-submit = Overiť moju adresu
verify-email-link-damaged = Tento odkaz vyzerá neúplne. Otvor ho znova z e-mailu alebo ho celý skopíruj do prehliadača.
verify-email-link-dead = Tento odkaz už nefunguje. Možno vypršal (odkazy platia 24 hodín) alebo ho nahradila novšia registrácia. Otvor najnovší e-mail alebo si nižšie nechaj poslať nový odkaz.
verify-email-new-link = Poslať nový odkaz

### Project status

project-archive = Archivovať
project-sheet-invite = Pozvať
project-sheet-recurring = Opakované
project-sheet-edit = Upraviť projekt
project-sheet-close = Uzavrieť projekt
project-sheet-archive = Archivovať projekt
project-sheet-reopen = Znova otvoriť projekt
project-sheet-unarchive = Obnoviť projekt z archívu
project-sheet-leave = Opustiť projekt

### Dates

date-long = { $day }. { $month } { $year }

month-1 = januára
month-2 = februára
month-3 = marca
month-4 = apríla
month-5 = mája
month-6 = júna
month-7 = júla
month-8 = augusta
month-9 = septembra
month-10 = októbra
month-11 = novembra
month-12 = decembra

month-short-1 = jan
month-short-2 = feb
month-short-3 = mar
month-short-4 = apr
month-short-5 = máj
month-short-6 = jún
month-short-7 = júl
month-short-8 = aug
month-short-9 = sep
month-short-10 = okt
month-short-11 = nov
month-short-12 = dec

### Actions

add = Pridať
create = Vytvoriť
creating = Vytvára sa…
edit = Upraviť
duplicate = Duplikovať
leave = Opustiť
close = Zavrieť
paste = Prilepiť
join = Pripojiť sa
import = Importovať
importing = Importuje sa…
field-description = Popis
field-date = Dátum
date-today = Dnes
date-yesterday = Včera
field-optional = Nepovinné

### Projects

projects-filter-active = Aktívne
projects-filter-all = Všetky
projects-count-label = Projekty
projects-empty = Žiadne projekty
projects-offline-banner = Offline dáta - na obnovenie sa znova pripoj.
demo-banner = Ukážkový projekt - iba na čítanie.
demo-start-own = Založiť vlastný projekt
demo-badge = Demo
demo-bar = Tvoje zmeny zmiznú po zatvorení tejto karty.
demo-leave = Začať naostro
demo-preparing = Pripravujeme tvoje demo…
demo-failed = Demo sa nepodarilo pripraviť.
demo-sign-in-blocked = Prihlásenie je v deme vypnuté. Opusti ho, aby si sa mohol prihlásiť alebo vytvoriť účet; tvoje vlastné projekty zostanú nedotknuté.
projects-no-local-data = Žiadne miestne dáta
projects-no-local-data-hint = Prihlás sa a načítaj svoje projekty prvýkrát.
projects-add = Pridať projekt
projects-create = Vytvoriť projekt
projects-personal-expense = Osobný výdavok
personal-expense-banner = Pridané do Mojich výdavkov
personal-create-signup = Vytvoriť účet
personal-default-name = Moje výdavky
personal-start-line = Zašifrované na tvojich zariadeniach.
personal-start-action = Vytvoriť Moje výdavky
my-spending-prev-month = Predchádzajúci mesiac
my-spending-next-month = Nasledujúci mesiac
my-spending-spent = Minul si
my-spending-groups = Skupiny
my-spending-income = Príjmy
my-spending-balance = Bilancia mesiaca
my-spending-unconverted = Podiely v inej mene zostávajú bokom, kým nie je známy kurz.
my-spending-empty = Tento mesiac nič
my-spending-empty-hint = Pridaj výdavok pomocou +. Tvoje podiely v skupinách sa tu zobrazia automaticky.
my-spending-share-of = z { $amount }
my-spending-uncounted = nezapočítané
payer-you = ty
expense-received-by = prijal(a)
counted-switch = Započítať do Moje výdavky
counted-switch-on = Zapnuté: tvoj podiel sa pripočíta k Moje výdavky
counted-switch-off = Vypnuté: tvoj podiel sa v Moje výdavky nezobrazuje
counted-groups = Započítané skupiny
counted-groups-intro = Tvoj podiel v týchto skupinách sa pripočíta k Moje výdavky a k rozpočtom.
counted-groups-converted = { $from }, prepočítané na { $to }
counted-groups-encrypted = Táto voľba je šifrovaná tvojím účtom a nasleduje ťa na tvojich zariadeniach.
counted-groups-empty = Na tomto zariadení zatiaľ nie je žiadna skupina.
counted-save-failed = Túto voľbu sa nepodarilo uložiť. Skús to znova.
budget-left = Zostáva { $amount }
budget-over = Prekročené o { $amount }
budget-empty = Žiadny rozpočet
budget-define = Nastaviť rozpočet
budget-sheet-title = Rozpočet
budget-average = Priem. posledné 3 mesiace: { $amount }
budget-month = Mesačný rozpočet
budget-per-day = asi { $amount } na deň
budget-month-start = Mesiac začína dňom
off-budget = Mimo rozpočtu
off-budget-undo = Vrátiť do rozpočtu
budget-rollover = Preniesť zvyšok do ďalšieho mesiaca
carry-spent = { $amount } započítané
month-day = { $day }. { $month }
budget-upcoming = Nadchádzajúce
budget-by-category = Podľa kategórie
budget-ceilings =
    { $count ->
        [0] Žiadny strop
        [one] { $count } strop
        [few] { $count } stropy
        [many] { $count } stropu
       *[other] { $count } stropov
    }
my-spending-groups-read = Započítané: { $read } z { $total } skupín
budget-for = Rozpočet { $category }
budget-alert = Upozorniť ma pri 80 %
budget-alert-hint = Vypočítané na tomto zariadení
budget-invalid = Neplatná suma pre { $category }.
budget-offline = Rozpočty sa dajú uložiť len online. Pripoj sa a skús to znova.
budget-alert-near = { $category }: { $percent } % mesačného rozpočtu
budget-alert-over = { $category }: mesačný rozpočet prekročený
budget-total-near = { $percent } % mesačného rozpočtu
budget-total-over = Mesačný rozpočet prekročený
my-spending-search-summary =
    { $count ->
        [one] { $count } výsledok
        [few] { $count } výsledky
        [many] { $count } výsledku
       *[other] { $count } výsledkov
    } · { $total } · osobné a skupiny, všetky mesiace
projects-join = Pripojiť sa k projektu
projects-import-tricount = Importovať z Tricountu
project-actions = Akcie projektu

status-ongoing = Prebieha
status-closed = Uzavretý
status-archived = Archivovaný

nav-help = Pomocník
nav-privacy = Zásady ochrany súkromia
nav-terms = Podmienky používania
nav-legal = Právne informácie

leave-project-title = Opustiť projekt?
leave-project-message = Stratíš prístup z tohto zariadenia. Ak neostane žiadny člen, projekt a všetky jeho výdavky budú trvalo odstránené.
leave-project-unsent = Zmeny čakajúce na odoslanie: { $count }. Opustením projektu sa z tohto zariadenia vymažú.

add-project-title = Nový projekt
add-project-name-label = Názov projektu
add-project-name-placeholder = Môj výlet, Spolubývanie 2024…
add-project-participants = Účastníci
add-project-offline = Offline nemožno vytvoriť projekt. Znova sa pripoj a skús to znova.
add-project-name-required = Projekt potrebuje názov.
add-project-recovered = Skôr vytvorený projekt „{ $name }“ bol práve obnovený. Skontroluj ho, kým vytvoríš ďalší.
project-still-confirming = Práve vytvorený projekt sa ešte potvrdzuje. Skús to znova o dve minúty.

join-link-label = Odkaz na zdieľanie
join-link-hint = Odkaz obsahuje dešifrovací kľúč - skopíruj ho celý.
join-invalid-link = Tento odkaz nie je platný. Prilep celý odkaz na zdieľanie vrátane časti za #.
join-wrong-project = Tento odkaz patrí inému projektu.

import-tricount-link-label = Odkaz alebo kľúč Tricount
import-tricount-key-required = Zadaj odkaz alebo kľúč Tricount.
import-tricount-unimportable = Nič sa neimportovalo: tento Tricount má členov s účtom Tricount alebo sumy, ktoré nesedia (dotknuté položky: { $count }).
projects-import = Importovať projekt
import-from-tricount = Z Tricountu
import-from-file = Zo súboru .json
import-paste = Prilepiť zo schránky
import-privacy = Číta sa v tomto zariadení. Každý výdavok sa pred odoslaním zašifruje: server ho nemôže prečítať.
import-no-file = Ešte nemáš súbor?
import-copy-prompt = Skopírovať zadanie pre AI asistenta
import-guide = Popis formátu (v angličtine)
import-assistant-hint = Prilep zadanie do konverzácie a potom svoje výdavky. Asistent prečíta všetko: ak chceš, nahraď mená iniciálami.
import-prompt-copied = Zadanie skopírované
import-check-title = Skontrolovať import
import-new-project = { $currency } · nový projekt
import-export-copy = { $currency } · kópia exportu z Counted
import-participants = { $count ->
    [one] { $count } účastník
    [few] { $count } účastníci
    [many] { $count } účastníka
   *[other] { $count } účastníkov
}
import-balances = Bilancia po importe · { $count ->
    [one] { $count } účastník
    [few] { $count } účastníci
    [many] { $count } účastníka
   *[other] { $count } účastníkov
}
import-see-all = Zobraziť ďalšie ({ $count })
import-count-expense = { $count ->
    [one] { $count } výdavok
    [few] { $count } výdavky
    [many] { $count } výdavku
   *[other] { $count } výdavkov
}
import-count-transfer = { $count ->
    [one] { $count } prevod
    [few] { $count } prevody
    [many] { $count } prevodu
   *[other] { $count } prevodov
}
import-count-gain = { $count ->
    [one] { $count } príjem
    [few] { $count } príjmy
    [many] { $count } príjmu
   *[other] { $count } príjmov
}
import-no-entries = Žiadne výdavky
import-period = Od { $from } do { $to }
import-converted = Prepočítané z { $currencies }
import-inferred-categories = { $count ->
    [one] { $count } výdavok dostane kategóriu podľa svojho názvu.
    [few] { $count } výdavky dostanú kategóriu podľa svojho názvu.
    [many] { $count } výdavku dostane kategóriu podľa svojho názvu.
   *[other] { $count } výdavkov dostane kategóriu podľa svojho názvu.
}
import-cents-adjusted = { $count ->
    [one] { $count } rozdelenie bolo upravené o cent.
    [few] { $count } rozdelenia boli upravené o cent.
    [many] { $count } rozdelenia bolo upravené o cent.
   *[other] { $count } rozdelení bolo upravených o cent.
}
import-legacy-negatives = { $count ->
    [one] { $count } položka si ponecháva zápornú sumu, ako ju zapísala staršia verzia Counted.
    [few] { $count } položky si ponechávajú zápornú sumu, ako ich zapísala staršia verzia Counted.
    [many] { $count } položky si ponecháva zápornú sumu, ako ich zapísala staršia verzia Counted.
   *[other] { $count } položiek si ponecháva zápornú sumu, ako ich zapísala staršia verzia Counted.
}
import-export-lost = Neprenáša sa: opakované výdavky (tie už vytvorené zostanú), vlastné alebo premenované kategórie, emoji a rozpočty, kto si priradil ktorého účastníka, kto pridal ktorý výdavok. Server kópiu nemôže prečítať, môže len odhadnúť, že opakuje existujúci projekt.
import-removed-unknown = Tento export pochádza zo staršej verzie: odstránení účastníci sa vrátia ako účastníci.
import-compare = Porovnaj to so svojimi vlastnými záznamami. Counted kontroluje, či každý výdavok sedí, ale nemôže vedieť, či nebola nejaká suma zle prečítaná.
import-clear-clipboard = Po importe vymazať schránku
import-clear-clipboard-hint = Vymaže sa len skopírovaná položka, nie história klávesnice.
import-clipboard-not-cleared = Schránku sa nepodarilo vymazať.
import-confirm = Importovať projekt
import-confirm-empty = Vytvoriť projekt
import-sending-title = Importuje sa
import-sent-count = Odoslané položky: { $sent } / { $total }
import-sending-hint = Výdavky sa pred odoslaním zašifrujú v tomto zariadení. Nechaj Counted otvorený až do konca.
import-failed-title = Import zlyhal
import-failed-count = { $count ->
    [one] { $count } problém.
    [few] { $count } problémy.
    [many] { $count } problému.
   *[other] { $count } problémov.
} Nič sa nevytvorilo. Oprav to a skús to znova.
import-entry = Položka { $number }
import-entry-named = Položka { $number } „{ $name }“
import-field-line = { $field }: { $message }
import-more-problems = a ďalšie { $count }
import-copy-problems = Skopírovať problémy
import-copy-problems-hint = Ak súbor napísal AI asistent, prilep ich do tej istej konverzácie: bude vedieť, ako ho opraviť. Inak ich pošli tomu, kto ti súbor dal.
import-problems-copied = Problémy skopírované
import-pick-again = Vybrať iný súbor
import-paste-again = Prilepiť znova
import-pick-file = Vybrať súbor
import-field-project = Projekt
import-field-participants = Účastníci
import-field-name = Názov
import-field-date = Dátum
import-field-amount = Suma
import-field-paid-by = Zaplatil(a)
import-field-split = Pre koho
import-field-type = Typ
import-field-currency = Mena
import-field-rate = Kurz
import-field-category = Kategória
import-field-description = Poznámka
import-problem-unknown-field = neznáme pole „{ $key }“
import-problem-unknown-field-unnamed = názov poľa nie je súčasťou formátu
import-problem-missing-field = chýba pole „{ $key }“
import-problem-null-field = „{ $key }“ je null
import-problem-duplicate-key = „{ $key }“ je v tom istom objekte zapísané dvakrát
import-problem-wrong-shape = táto hodnota má nesprávny typ
import-problem-shape-paid-by = musí byť meno alebo objekt mien a súm
import-problem-shape-split = musí byť zoznam mien, {"{"}"amounts": ...{"}"} alebo {"{"}"parts": ...{"}"}
import-problem-not-a-participant = „{ $name }“ nie je účastník
import-problem-appears-twice = „{ $name }“ sa vyskytuje dvakrát
import-problem-twins = „{ $first }“ a „{ $second }“ sa dajú ľahko zameniť
import-problem-hidden = obsahuje neviditeľný znak ({ $char })
import-problem-too-many-marks = príliš veľa diakritických znamienok na jednom písmene
import-problem-empty = pole je prázdne
import-problem-too-long = viac ako { $max } znakov
import-problem-not-positive = musí byť kladné číslo
import-problem-amount-out-of-range = suma je mimo rozsahu
import-problem-too-many-decimals = viac ako dve desatinné miesta
import-problem-bad-date = „{ $value }“ musí byť v tvare RRRR-MM-DD
import-problem-date-out-of-range = { $value } je mimo rozsahu
import-problem-sum-mismatch = súčet ({ $total }) nezodpovedá sume ({ $expected })
import-problem-bad-parts = podiely musia byť kladné čísla
import-problem-transfer-needs-split = prevod potrebuje „split“
import-problem-sends-and-receives = „{ $name }“ tento prevod zároveň posiela aj prijíma
import-problem-currency-needs-rate = „currency“ potrebuje „rate“
import-problem-same-currency = „{ $code }“ je mena projektu
import-problem-unknown-currency = neznáma mena „{ $code }“
import-problem-bad-rate = kurz musí byť kladné číslo
import-problem-converted-out-of-range = prepočítaná suma je mimo rozsahu
import-problem-conversion-mismatch = suma nezodpovedá pôvodnej sume vynásobenej kurzom
import-problem-unknown-category = neznáma kategória „{ $id }“
import-problem-unknown-type = neznámy typ „{ $value }“
import-problem-too-many-entries = príliš veľa položiek: { $count }, najviac 5000
import-problem-too-many-people = počet osôb: { $count }, najviac 100
import-problem-no-people = žiadni účastníci
import-problem-file-total = súčet položiek presahuje 10 000 000 000 000
import-problem-row-unreadable = v exporte sa nedala prečítať: exportuj projekt znova zo zariadenia, kde sa otvára
import-refused-too-large = Súbor alebo skopírovaný text je väčší ako 5 MB. Rozdeľ ho do dvoch projektov.
import-refused-not-text = Toto nie je text. Ulož ho znova ako súbor .json.
import-refused-no-code = Schránka neobsahuje kód importu. Skopíruj celú odpoveď asistenta a potom klepni na „Prilepiť znova“.
import-refused-prompt = Schránka obsahuje zadanie, nie odpoveď asistenta. Prilep zadanie do konverzácie so svojím asistentom, pridaj svoje výdavky, potom skopíruj celú jeho odpoveď a klepni na „Prilepiť znova“.
import-refused-problem-list = Schránka obsahuje zoznam problémov. Prilep ho do konverzácie s asistentom a potom skopíruj jeho opravenú odpoveď.
import-refused-tricount = Schránka obsahuje odkaz na Tricount. Použi radšej „Z Tricountu“.
import-refused-cut-off = Odpoveď vyzerá odseknutá. Požiadaj asistenta o súbor .json namiesto textu.
import-refused-malformed = Text je chybný na riadku { $line }, v stĺpci { $column }. Často chýba čiarka alebo úvodzovka. Požiadaj asistenta o súbor znova.
import-refused-too-complex = Text je príliš hlboko vnorený alebo príliš dlhý na riadku { $line }, v stĺpci { $column }.
import-refused-not-counted = Toto nie je súbor importu Counted.
import-refused-newer-version = Tento súbor pochádza z novšej verzie: aktualizuj Counted.
import-refused-unreadable = Súbor sa nepodarilo prečítať. Ulož ho znova ako súbor .json.
import-clipboard-empty = Schránka neobsahuje text. Skopíruj odpoveď znova. Heslo skopírované zo správcu hesiel sa nikdy nečíta.
import-clipboard-denied = Counted nemôže prečítať schránku. Povoľ prilepenie, keď sa objaví otázka, alebo vyber súbor.
import-clipboard-denied-ios = Counted nemôže prečítať schránku. Povoľ to v Nastavenia > Counted > Vložiť z iných aplikácií alebo vyber súbor.
import-clipboard-blocked-web = Counted nemôže prečítať schránku. Povoľ schránku v nastaveniach tejto stránky alebo vyber súbor.
import-unfinished = Import nie je dokončený. Bilancia bude neúplná, kým sa neskončí.
import-resume = Pokračovať
import-resume-wrong-file = Toto nie je súbor, ktorým sa tento import začal. Vyber znova ten istý súbor alebo skopíruj ten istý text.
import-resume-tricount-changed = Tento Tricount sa od začiatku importu zmenil. Opusť projekt a importuj ho znova.
import-elsewhere = Import prebieha na inom zariadení. Bilancia bude neúplná, kým sa neskončí. Otvor projekt znova neskôr.
import-finish-anyway = Aj tak dokončiť
import-finish-anyway-warning = Niektoré položky môžu chýbať. Projekt zobrazí bilanciu toho, čo sa naimportovalo.

### Expenses

save = Uložiť
saving = Ukladá sa…
adding = Pridáva sa…
link-copied = Odkaz skopírovaný
missing-encryption-key = Chýba šifrovací kľúč.
missing-encryption-key-title = Chýba šifrovací kľúč
missing-encryption-key-hint = Použitý odkaz neobsahuje kľúč potrebný na dešifrovanie tohto projektu. Použi úplný odkaz od toho, kto projekt vytvoril.
project-locked-hint = Toto zariadenie nemá kľúč k tomuto projektu. Na odomknutie otvor jeho odkaz na zdieľanie.
expenses-unreadable = Niektoré položky sa na tomto zariadení nedajú prečítať a nie sú započítané do súčtov. Na ich zobrazenie aktualizuj aplikáciu.
project-unlock = Odomknúť
project-no-local-data-hint = Prihlás sa a načítaj dáta tohto projektu prvýkrát.
project-gone-title = Tento projekt už neexistuje
project-gone-hint = Bol odstránený, keď ho opustil posledný člen. Odkaz na zdieľanie už nefunguje, ani keď ho znova otvoríš.

expense-add = Pridať výdavok
transfer-add = Pridať prevod
expense-edit-title = Upraviť výdavok
expense-category = Kategória
expense-category-auto = Auto · { $emoji }
emoji-picker-label = Emoji
emoji-none = Bez emoji
expense-currency = Mena sumy
amount-op-add = Plus
amount-op-subtract = Mínus
amount-op-multiply = Krát
amount-op-divide = Delené
amount-op-equals = Rovná sa
amount-op-done = Hotovo
expense-rate = Výmenný kurz (nepovinné)
expense-rate-hint = Nechaj prázdne na použitie kurzu Európskej komisie (InforEuro) za { $month }: 1 { $from } = { $rate } { $to }.
expense-rate-invalid = Zadaj výmenný kurz väčší ako 0.
expense-rate-unavailable = Automatický kurz nie je k dispozícii - zadaj ho ručne.
expense-delete-title = Odstrániť výdavok
expense-delete-message = „{ $name }“ bude trvalo odstránený. To sa nedá vrátiť späť.
expense-inconsistent-amounts = Sumy nesedia
expenses-empty = Žiadne výdavky
expenses-show-more = Zobraziť viac (zostáva { $count })

expense-type-expense = Výdavok
expense-type-transfer = Prevod
expense-type-gain = Príjem
expense-type-group = Typ
expense-paid-by = zaplatil(a)
expense-sent-by = poslal(a)

expense-name-required = Názov je povinný.
expense-amount-not-positive = Suma musí byť väčšia ako 0.
expense-amount-unclear = Nejasná suma. Skontroluj tú červenú.
expense-no-payer = Vyber aspoň jedného platcu.
expense-no-debtor = Vyber aspoň jednu osobu, ktorá dlhuje.
expense-invalid-date = Tento dátum nie je platný.
expense-payers-mismatch = Súčet platcov je { $sum }, čo nezodpovedá sume výdavku ({ $total }).
expense-debtors-mismatch = Súčet dlžníkov je { $sum }, čo nezodpovedá sume výdavku ({ $total }).

participants-none = Nikto
participants-everyone = Všetci ({ $count })
participants-some = { $count } z { $total }
participants-select-all = Vybrať všetko
participants-by-shares = Podľa podielov
split-amounts = Sumy
participants-remaining = Zostáva { $amount }
participants-over-by = O { $amount } navyše
participants-who-paid = Kto platil?
participants-who-received = Kto prijal?
participants-who-transfers = Kto prevádza?
participants-who-receives = Kto prijíma?
participants-for-whom = Pre koho?

stats-total-expenses = Celkové výdavky
stats-my-expenses = Moje výdavky

tab-expenses = Výdavky
tab-balance = Bilancia
tab-reimbursements = Vyrovnanie
balance-gets-back = Dostane späť
balance-owes = Dlhuje
balance-settled = Vyrovnané
reimbursements-empty-title = Všetko vyrovnané!
reimbursements-empty-hint = Návrhy na vyrovnanie sa tu objavia, keď účty nesedia
reimbursement-owes = { $debtor } dlhuje { $creditor }
reimbursement-record = Vyrovnať
settlement-recorded = Vyrovnanie zaznamenané.
reimbursement-pay-with = Zaplatiť
reimbursement-pay-shared-by-title = Zdieľa { $name }
reimbursement-pay-check-recipient = Pred odoslaním skontroluj meno príjemcu, ktoré zobrazuje tvoja aplikácia.
reimbursement-pay-title = Zaplatiť { $name }
reimbursements-mine-title = Dlhuješ
reimbursements-others-title = Ostatné vyrovnania
copy = Kopírovať

user-selection-title = Ktorý účastník si ty?
user-selection-hint = Vyber svoje meno zo zoznamu.
user-selection-required = Vyber prosím účastníka.
identity-claimed = Prepojené s účtom
identity-claimed-by = Účet { $name }
identity-taken-repick = Účastníka, ktorého si používal, si nárokoval iný účet. Vyber si prosím iného.
participant-gone-repick = Účastník, ktorého si používal, bol z projektu odstránený. Vyber si prosím iného.

edit-project-title = Upraviť projekt
edit-project-new-badge = nový
edit-project-deferred-new-members = pridanie nových členov
edit-project-deferred-removals = odstránenie členov
edit-project-offline-deferred = Offline: { $items } sa použije po opätovnom pripojení.

export-failed = Export zlyhal: { $reason }

history-expense-added = Výdavok pridaný: { $name }
history-expense-edited = Výdavok upravený: { $name }
history-expense-deleted = Výdavok odstránený: { $name }
move-expense = Presunúť do projektu
move-expense-title = Presunúť do…
move-current = Aktuálny
move-converted = { $currency }, prepočítané kurzom mesiaca
move-note-personal = V ďalšom kroku zvolíš, kto platil a za koho. Výdavok opustí Moje výdavky.
move-note-group = Výdavok opustí { $project } pre všetkých členov a bilancia skupiny sa prepočíta. V ďalšom kroku zvolíš, kto platil a za koho.
move-banner = Z { $from } do { $to }
move-submit = Presunúť
move-done = Výdavok presunutý do { $project }
history-expense-moved = Výdavok presunutý do iného projektu: { $name }
personal-badge = Osobné
move-members =
    { $count ->
        [one] { $count } člen
        [few] { $count } členovia
        [many] { $count } člena
       *[other] { $count } členov
    }
history-project-edited = Projekt upravený: { $name }
history-name-changed = Názov: „{ $from }“ → „{ $to }“
history-description-added = Popis pridaný: „{ $value }“
history-description-removed = Popis odstránený: „{ $value }“
history-description-changed = Popis: „{ $from }“ → „{ $to }“

### Sweep

field-amount = Suma
expense-name-placeholder = Reštaurácia, nákup…
name-suggestions = Návrhy
expense-actions = Akcie výdavku
expense-your-share = Tvoj podiel
expense-your-share-value = Tvoj podiel: { $amount } { $currency }
expense-share-percent = { $percent } %
expense-added-by = Pridané: { $name }, { $date }
expense-inconsistent-detail = Sumy nesedia: zaplatené { $paid }, dlžné { $owed }, pri výdavku { $total }. Uprav výdavok a oprav to.
missing-access-key = Chýba prístupový kľúč. Otvor tento projekt cez jeho odkaz na zdieľanie.
filter-all = Všetko
filter-my-payments = Moje platby
filter-my-debts = Čo dlhujem
expense-filter-group = Filter
expenses-search = Hľadať výdavky
expenses-no-match = Žiadny výdavok nezodpovedá.
expenses-search-open = Hľadať
expenses-search-clear = Vymazať hľadanie
expenses-search-summary =
    { $count ->
        [one] { $count } výsledok
        [few] { $count } výsledky
        [many] { $count } výsledku
       *[other] { $count } výsledkov
    } · { $total } · všetky mesiace
participants-shares-for = Podiely pre { $name }
participants-amount-for = Suma pre { $name }
participants-unfix = Odomknúť sumu pre { $name }
reimbursement-add = Pridať vyrovnanie
project-forget = Odstrániť z môjho zoznamu
project-history-title = História
history-kind-add = Pridané
history-kind-delete = Odstránené
history-kind-edit = Upravené
export = Exportovať
export-json = Exportovať JSON
export-csv = Exportovať CSV
share-link = Zdieľať
copy-link = Kopírovať odkaz
in-app-browser = Pokračuj vo svojom prehliadači: táto aplikácia môže projekt stratiť.
copy-link-failed = Odkaz sa nepodarilo skopírovať
open-in-app = Otvoriť v aplikácii
not-found-title = Stránka sa nenašla
not-found-back = Späť na projekty

### Charts

charts-period = Obdobie
period-all = Všetko
period-month = Mesiac
period-3months = 3 mes.
period-year = Rok
period-custom = Vlastné
charts-tab-categories = Kategórie
charts-tab-trends = Trendy
charts-total-spent = Celkom minuté
charts-avg-per-person = Priem. na osobu
charts-expense-count =
    { $count ->
        [one] { $count } výdavok
        [few] { $count } výdavky
        [many] { $count } výdavku
       *[other] { $count } výdavkov
    }
charts-nothing-to-show = Nie je čo zobraziť
charts-my-share-skipped =
    { $count ->
        [one] 1 projekt sa nepočíta - nebol vybraný účastník alebo sa nepodarilo načítať jeho dáta.
        [few] { $count } projekty sa nepočítajú - nebol vybraný účastník alebo sa nepodarilo načítať ich dáta.
        [many] { $count } projektu sa nepočíta - nebol vybraný účastník alebo sa nepodarilo načítať ich dáta.
       *[other] { $count } projektov sa nepočíta - nebol vybraný účastník alebo sa nepodarilo načítať ich dáta.
    }

### Categories

category-food = Jedlo
category-transport = Doprava
category-accommodation = Ubytovanie
category-leisure = Voľný čas
category-shopping = Nákupy
category-services = Služby
category-parties-gifts = Oslavy a darčeky
category-other = Ostatné
categories-manage = Spravovať kategórie
categories-title = Kategórie
categories-yours = Tvoje kategórie
categories-builtin = Predvolené
categories-add = Pridať kategóriu
categories-in-parent = v kategórii { $parent }
categories-renamed-from = premenovaná · pôvodne { $name }
categories-hidden-hint = skrytá · jej výdavky idú do kategórie { $other }
categories-always-shown = vždy zobrazená
categories-hidden = Skrytá
categories-new = Nová kategória
categories-edit = Upraviť kategóriu
categories-parent = Počíta sa do kategórie
categories-parent-hint = V štatistikách všetkých tvojich projektov sa { $name } počíta do kategórie { $parent }.
categories-create = Vytvoriť
categories-hide = Skryť túto kategóriu
categories-hide-hint = Jej výdavky sa všetkým členom zobrazia v kategórii { $other }.
categories-delete-title = Zmazať „{ $name }“?
categories-delete-body = Dotknuté výdavky ({ $count }) sa vrátia do kategórie { $parent }. Žiadny výdavok sa nezmaže.
categories-delete-body-unknown = Jej výdavky sa vrátia do kategórie { $parent }. Žiadny výdavok sa nezmaže.
categories-delete-warning = Kategória zmizne všetkým členom projektu.
categories-summary-created = Vytvorené: { $count }
categories-summary-renamed = Premenované: { $count }
categories-summary-hidden = Skryté: { $count }
categories-summary-default = Žiadne vlastné kategórie
categories-offline = Kategórie sa dajú spravovať len online. Pripoj sa a skús to znova.
categories-error-too-many = Projekt má najviac 20 vlastných kategórií.
categories-error-full = Tento projekt dosiahol limit kategórií.
categories-error-name = Pomenuj kategóriu.
categories-error-missing = Táto kategória sa medzitým zmenila. Zavri a skús to znova.
history-category-created = Kategória vytvorená: { $name }
history-category-edited = Kategória upravená: { $name }
history-category-deleted = Kategória zmazaná: { $name }
default-shares-title = Predvolené rozdelenie
default-shares-caption = Predvolené podiely pri pridaní výdavku
default-shares-less = O jeden podiel menej pre { $name }
default-shares-more = O jeden podiel viac pre { $name }
default-shares-count =
    { $count ->
        [one] { $count } podiel
        [few] { $count } podiely
        [many] { $count } podielu
       *[other] { $count } podielov
    }
charts-project = Projekt
charts-all-projects = Všetky projekty
charts-date-from = Od
charts-date-to = Do
charts-total = Celkom
charts-tab-people = Ľudia
charts-tab-projects = Projekty
charts-scope = Čie výdavky
charts-scope-group = Skupina
charts-scope-me = Ja
charts-currency = Mena
charts-my-share = Môj podiel
charts-share-of-total = { $pct } % z { $total }
charts-i-paid = Zaplatil som
charts-paid-more = O { $amount } viac než môj podiel
charts-paid-less = O { $amount } menej než môj podiel
charts-paid-even = Presne môj podiel
charts-part-title = Tvoj podiel v každej kategórii
charts-part-desc = Sivé je, čo minula skupina, farebné, čo si spotreboval ty.
charts-breakdown-title = Rozdelenie podľa kategórií
charts-breakdown-desc = Ťukni na výsek alebo riadok a uvidíš výdavky.
charts-of-total = { $amount } z { $total }
charts-show-all = Zobraziť všetko ({ $count })
charts-show-less = Zobraziť menej
charts-spend-title = Výdavky v čase
charts-group-by = Zoskupiť podľa
bucket-day = Deň
bucket-week = Týždeň
bucket-month = Mesiac
charts-avg = priem.
charts-cat-title-day = { $category }, deň po dni
charts-cat-title-week = { $category }, týždeň po týždni
charts-cat-title-month = { $category }, mesiac po mesiaci
charts-cat-desc = Vyber kategóriu a sleduj ju v čase.
charts-running-title = Priebežný súčet
charts-running-desc = Od { $date }.
charts-avg-per-day = { $amount } / deň v priemere
charts-avg-per-week = { $amount } / týždeň v priemere
charts-avg-per-month = { $amount } / mesiac v priemere
charts-people-title = Kto ťahal skupinu
charts-people-desc = Čo kto zaplatil, vedľa toho, čo spotreboval.
charts-paid = Zaplatené
charts-fair-share = Férový podiel
charts-you = (ty)
charts-net-more = zaplatil viac
charts-net-less = zaplatil menej
charts-balance-title = Tvoj zostatok v čase
charts-balance-desc = Nad čiarou ti skupina dlží. Pod ňou dlžíš ty skupine.
charts-owed = Dlžia ti
charts-owe = Dlžíš
charts-projects-title = Tvoj podiel podľa projektu
charts-projects-desc = Súčty sa vedú podľa mien.
history-empty = Žiadne udalosti
history-by = { $name }
not-found-hint = Táto stránka neexistuje alebo sa presunula.
payers-title-paid-by = Zaplatil(a)
payers-title-sender = Odosielateľ
payers-title-received-by = Prijal(a)
gain-rule-notice = Odteraz kto dostane príjem, dlhuje ostatným ich podiel. Zostatky v tejto skupine sa zmenili a vyrovnaná skupina môže znova ukazovať dlhy: vyrovnaj ich prevodom.
gain-rule-notice-dismiss = Rozumiem
debtors-title-debtors = Dlhuje
debtors-title-recipients = Príjemcovia
debtors-title-beneficiaries = Príjemcovia
debtors-title-for = Pre
debtors-title-recipient = Príjemca
expense-split-between = rozdelené medzi { $count }
expense-people =
    { $count ->
        [one] { $count } osoba
        [few] { $count } osoby
        [many] { $count } osoby
       *[other] { $count } osôb
    }

### Welcome

welcome-title = Do tvojich účtov nikoho nič nie je.
welcome-subtitle = Deľ sa o výdavky s priateľmi.
welcome-note = Zadarmo. Bez účtu. Bez reklám.
welcome-link-title = Jeden odkaz a všetci sa zapoja.
welcome-link-body = Nikto si nemusí zakladať účet.
welcome-link-account = Účet? Nikdy nie je povinný. Slúži na nájdenie tvojich projektov na inom zariadení, pozývanie priateľov z aplikácie a zdieľanie tvojich platobných údajov.
welcome-demo-project = Víkend v Lyone
welcome-private-title = Nikto nemôže čítať tvoje vyúčtovania. Ani my.
welcome-private-body = Mená, sumy, projekty: všetko sa šifruje na tvojom zariadení. Kľúč máš len ty.
welcome-private-names = Mená
welcome-private-amounts = Sumy
welcome-private-projects = Projekty
welcome-scan-title = Odfoť účtenku.
welcome-scan-body = Suma, dátum a kategória sa vyplnia samy. Všetko prebieha v tvojom telefóne. Fotka sa neukladá.
welcome-eu-title = 100 % európske
welcome-no-ads = Žiadne reklamy
welcome-no-trackers = Žiadne sledovanie
welcome-step = Krok { $current } z { $total }
welcome-next = Ďalej
welcome-skip = Preskočiť
welcome-start = Začať
welcome-how-it-works = Ako to presne funguje?

### Help

help-intro = Častá otázka? Klepnutím rozbalíš odpoveď.
help-create-project-q = Ako vytvorím projekt?
help-create-project-a = Na domovskej obrazovke klepni na tlačidlo + dole. Pomenuj projekt, vyber menu a je hotovo.
help-add-participants-q = Ako pridám účastníkov?
help-add-participants-a = Otvor projekt a pridaj účastníkov zo zoznamu členov. Každý účastník môže za výdavok platiť alebo ho dlhovať.
help-share-project-q = Ako zdieľam projekt?
help-share-project-a = Zdieľaj URL projektu (tú v adresnom riadku). Ktokoľvek s odkazom môže projekt prezerať a upravovať.
help-add-expense-q = Ako pridám výdavok?
help-add-expense-a = V projekte klepni na +, zadaj sumu, urči, kto platil a medzi koho výdavok rozdeliť. Môžeš tiež zvoliť iný dátum ako dnešný.
help-types-q = Aký je rozdiel medzi výdavkom, prevodom a príjmom?
help-types-expense = - nákup jednej osoby rozdelený medzi viacero.
help-types-transfer = - vrátenie peňazí od jednej osoby druhej, bez rozdelenia.
help-types-gain = - prijaté peniaze (vrátenie, dar), ktoré patria viacerým osobám: kto ich prijal, dlhuje ostatným ich podiel.
help-gain-filter-q = Kde nájdem príjem vo filtroch?
help-gain-filter-a = Príjem, ktorý si prijal(a), je v „Čo dlhujem“: dlhuješ ostatným ich podiel. Príjem, na ktorom máš podiel, je v „Moje platby“.
help-past-date-q = Môžem výdavok datovať do minulosti?
help-past-date-a = Áno, pole dátumu je ľubovoľné. Čas vytvorenia záznamu sa ukladá zvlášť.
help-who-owes-q = Ako Counted zistí, kto čo dlhuje?
help-who-owes-a = Counted vypočíta čistú bilanciu každého účastníka (čo zaplatil mínus čo dlhuje) a potom navrhne najkratšiu sériu prevodov, ktorá všetkých vyrovná.
help-minimal-transfers-q = Prečo je počet navrhnutých prevodov minimálny?
help-minimal-transfers-a = Algoritmus najprv spáruje bilancie, ktoré sa presne vyrušia, a potom prejde zvyšok od najväčšieho veriteľa k najväčšiemu dlžníkovi. Výsledok: menej prevodov na úplné vyrovnanie.
help-import-tricount-q = Ako importujem projekt z Tricountu?
help-import-tricount-a = Na domovskej obrazovke klepni na tlačidlo „+“ dole a potom
help-import-tricount-b = Prilep odkaz na zdieľanie Tricountu, ktorý chceš importovať.
help-import-json-q = Ako importujem výdavky z inej aplikácie alebo tabuľky?
help-import-json-a = Counted číta súbor JSON vo svojom formáte importu a AI asistent ho dokáže napísať takmer z čohokoľvek. Klepni na „+“, potom na „Importovať projekt“ a „Skopírovať zadanie pre AI asistenta“, alebo vyber súbor, ktorý už máš.
help-encryption-q = Sú moje dáta šifrované?
help-encryption-a = Áno. Counted kombinuje dve záruky:
help-encryption-e2ee-term = End-to-end šifrovanie
help-encryption-e2ee-def = - všetko medzi tebou a serverom cestuje šifrovane.
help-encryption-zero-term = Nulový prístup
help-encryption-zero-def = - dáta šifruješ pred odoslaním a server ukladá len šifrovaný text. Nemáme ako ho prečítať.
help-encryption-see = Podrobnosti nájdeš v
help-forgot-password-q = Čo sa stane, keď zabudnem heslo?
help-forgot-password-warning = Nikto ho za teba nemôže obnoviť.
help-forgot-password-a = Tvoje heslo chráni tvoje šifrovacie kľúče a nikdy sa k nám neposiela: nikto - ani my - tvoje projekty za teba nedešifruje. Uchovaj ho v bezpečí, ideálne v správcovi hesiel.
help-forgot-password-recovery = S kľúčom na obnovenie z Nastavení si zvolíš nové heslo a dostaneš všetko späť. Bez kľúča na obnovenie zmaže zabudnuté heslo tvoje predvoľby, platobné údaje a kódy priateľov.
help-archive-delete-q = Ako projekt archivujem alebo odstránim?
help-archive-delete-a = Na obrazovke projektu otvor menu a zvoľ
help-archive-delete-b = a projekt sa skryje, ale ostane zachovaný. Projekt je trvalo odstránený, keď ho opustí posledný člen.
help-delete-account-q = Ako odstránim svoj účet?
help-delete-account-a = Otvor Nastavenia a použi „Odstrániť môj účet“. Je to okamžité a nedá sa to vrátiť späť.
help-contact = Ďalšia otázka? Napíš nám na

# Receipt scanning (mobile only)
expense-scan = Naskenovať účtenku
scan-in-progress = Číta sa účtenka…
scan-error-capture = Fotku sa nepodarilo urobiť. Skús to znova alebo zadaj výdavok ručne.
scan-error-unreadable = Na účtenke nie je nič čitateľné. Zadaj výdavok ručne.
scan-check-amount = Skontroluj súčet - nebol zreteľne vytlačený.
scan-take-photo = Odfotiť
scan-choose-photo = Vybrať fotku
expense-converted-from = Zaplatené { $amount } { $from } · 1 { $from } = { $rate } { $to }
project-currency = Mena
project-currency-locked = Mena sa nastavuje pri vytvorení projektu.
currency-search = Hľadať menu

update-required-title = Vyžaduje sa aktualizácia
update-required-body = Táto verzia Counted je príliš stará na komunikáciu so serverom. Aktualizuj ju, aby si mohol aplikáciu ďalej používať.
update-required-button = Aktualizovať

notifications-label = Oznámenia
notifications-title = Oznámenia
notifications-empty = Nič nové
notifications-reminder = Dlžíš { $amount } v { $project }

friends-title = Priatelia
friends-signedout-title = Pozvi priateľov bez odkazu
friends-add-title = Pridať priateľa
friends-add-from-project = Pridať ako priateľa
friends-status-friend = Priatelia
friends-status-sent = Odoslané
friends-request-sent = Žiadosť odoslaná
friends-no-account-key = Na správu priateľov na tomto zariadení sa znova prihlás.
friends-incoming-title = Žiadosti
friends-accept = Prijať
friends-decline = Odmietnuť
friends-list-title = Moji priatelia
friends-remove = Odstrániť
friends-remove-confirm-title = Odstrániť priateľa
friends-remove-confirm-message = { $email } už nebude medzi tvojimi priateľmi a ty medzi jeho. Ktokoľvek z vás môže neskôr poslať novú žiadosť.
friends-no-key = Zatiaľ nie je pripravené
friends-key-mismatch = Server poslal pre tvoj účet verejný kľúč, ktorý nezodpovedá tvojmu súkromnému kľúču. Tvoj bezpečnostný kód je skrytý a pozvánky sú na tomto zariadení vypnuté: niekto možno manipuluje so serverom.
keypair-mismatch = Kľúče, ktoré server poslal pre tvoj účet, nezodpovedajú tým na tomto zariadení. Pozvánky a zmeny kľúča sú tu vypnuté, kým nebudú sedieť: niekto možno manipuluje so serverom.
friends-outgoing-title = Odoslané
friends-notify = Dať vedieť správou
friends-notify-message = Prechádzam na Counted kvôli našim spoločným výdavkom. Registrácia zadarmo na https://counted.fr s adresou { $email }: čaká tam moja žiadosť o priateľstvo.
friends-notify-copied = Správa skopírovaná
friends-notify-copy-failed = Správu sa nepodarilo skopírovať
guests-hint-later = Neskôr
invite-friends-title = Pozvať priateľov
invite-friends-hint = Kľúč projektu sa na tomto zariadení šifruje pre každého priateľa. Server ho nikdy nevidí.
invite-friends-empty = Zatiaľ žiadni priatelia na pozvanie.
invite-friends-button = Pozvať
invite-sent = { $count ->
    [one] Pozvánka odoslaná
    [few] Odoslané { $count } pozvánky
    [many] Odoslaných { $count } pozvánky
   *[other] Odoslaných { $count } pozvánok
}
invitation-badge = Pozvánka
invitation-to = Pripojiť sa k „{ $name }“
invitation-to-unnamed = Pripojiť sa k projektu
invitation-unreadable = Túto pozvánku nemožno na tomto zariadení otvoriť
invitation-from = Od { $email }
invitation-accept = Pripojiť sa
invitation-decline = Odmietnuť

# Participants in the create and edit modals, and the "who are you?" picker - see
# docs/plans/friends.md §11.
participants-you-badge = Ty
participants-others = Ďalší účastníci
participants-removed = Odstránení
participant-restore = Obnoviť
participants-duplicate = „{ $name }“ už je v zozname.
participants-input-label = Pridať priateľa alebo napísať meno
participants-input-placeholder = Priateľ alebo akékoľvek meno
participants-suggest-friend = Priateľ · pripojí sa ako „{ $name }“, dostane pozvánku
participants-suggest-not-ready = Priateľ · zatiaľ nie je pripravený
participants-suggest-guest = Pridať „{ $text }“
participants-suggest-guest-sub = Hosť
participants-friends = Tvoji priatelia
participants-all-friends = Všetci priatelia
participants-invite-badge = Pozvať
participants-guest-badge = Hosť
participants-rename = Premenovať: { $name }
participants-remove = Odobrať: { $name }
participants-rename-label = Nové meno
participants-rename-save = Uložiť meno
participants-rename-hint = Meno, ktoré v tomto projekte vidia všetci. Pozvánka stále pôjde na { $email }.
participants-invited-badge = Pozvaný
participants-invited-sub = { $email } · zatiaľ neprijaté
participants-invited-pending = Pozvánka zatiaľ neprijatá
participants-unlinked = Neprepojené s účtom
add-project-create-invite = Vytvoriť a pozvať: { $count }
edit-project-save-invite = Uložiť a pozvať: { $count }
edit-project-you-are = V tomto projekte si { $name }
edit-project-no-identity = Ešte si nevybral(a), kto si
edit-project-switch = Zmeniť
edit-project-choose = Vybrať
invite-failed = Tieto pozvánky sa nepodarilo odoslať: { $emails }
invite-waiting = Títo priatelia musia raz otvoriť Counted, kým ich bude možné pozvať: { $emails }
key-offer-title = Otvoriť { $name }?
key-offer-body = Prišiel ti nový prístup k tomuto projektu. Prijmi ho, ak je od niekoho, koho poznáš.
key-offer-use = Otvoriť
invite-again = Pozvať znova
friend-picker-title = Pridať priateľov
user-selection-invited-hint = { $email } ťa pozval(a) do „{ $project }“.
user-selection-suggested = Navrhnuté
user-selection-suggested-sub = { $email } ťa pridal(a) pod týmto menom
user-selection-confirm-as = Som { $name }
user-selection-missing = Nie je tu tvoje meno? Požiadaj účastníka, nech ťa pridá v nastaveniach projektu.

## Opakované výdavky

repeat-label = Opakovať
repeat-none = Neopakuje sa
repeat-weekly = Každý týždeň
repeat-biweekly = Každé 2 týždne
repeat-monthly = Každý mesiac
repeat-quarterly = Každé 3 mesiace
repeat-yearly = Každý rok
repeat-every-weeks = Každých { $count } týž.
repeat-every-months = Každých { $count } mes.
repeat-every-years = Každých { $count } rokov
repeat-custom = Vlastné…
repeat-every = Každých
repeat-unit-weeks = týž.
repeat-unit-months = mes.
repeat-unit-years = rokov
repeat-on-weekday = v deň: { $weekday }
repeat-on-day = { $day }. deň v mesiaci
repeat-on-day-month = { $day }. { $month }
repeat-month-end = V kratších mesiacoch pripadne na posledný deň.
repeat-ends = Koniec
repeat-ends-never = Nikdy
repeat-ends-on = V dátum
repeat-ends-after = Po
repeat-fewer = Menej
repeat-more = Viac
repeat-last-on = posledný { $date }
repeat-variable = Suma sa zakaždým mení
repeat-variable-hint = Každý sa pridá s poslednou sumou a označí sa „na potvrdenie“.
repeat-done = Hotovo
repeat-no-end = Bez konca
repeat-until = Do { $date }
repeat-occurrences = Počet opakovaní: { $count }
repeat-offline = Vyžaduje pripojenie. Samotný výdavok sa dá pridať aj tak.
repeat-foreign = Opakuje sa ako { $amount } { $currency }, prepočítané raz dnešným kurzom. Upozorníme ťa, ak sa kurz zmení o viac ako 5 %.
repeat-backfill = Začína v minulosti. Výdavky pridané teraz: { $count }.
add-and-repeat = Pridať a opakovať
weekday-1 = pondelok
weekday-2 = utorok
weekday-3 = streda
weekday-4 = štvrtok
weekday-5 = piatok
weekday-6 = sobota
weekday-7 = nedeľa
recurring-title = Opakované výdavky
recurring-strip = Opakované výdavky: { $count }
recurring-next = Ďalší: { $name }, { $date }
recurring-to-confirm = Na potvrdenie: { $count }
recurring-per-month = Mesačne, cca
recurring-your-share = Tvoj podiel
recurring-active = Aktívne
recurring-paused = Pozastavené
recurring-finished = Ukončené
recurring-paid-by = platí { $name }
recurring-next-on = Ďalší { $date }
recurring-progress = { $done } z { $total }
recurring-rate-badge = Kurz sa zmenil o { $percent } %
recurring-empty = Zatiaľ sa nič neopakuje. Pri pridávaní výdavku zvoľ „Opakovať“: nájom, predplatné, účty.
recurring-next-ones = Ďalšie termíny
recurring-added-so-far = Zatiaľ pridané
recurring-set-up-by = Vytvoril(a)
recurring-pause = Pozastaviť
recurring-resume = Obnoviť
recurring-stop = Ukončiť opakovanie
recurring-stop-title = Ukončiť „{ $name }“?
recurring-stop-message = Už sa nebude opakovať. Už pridané výdavky zostanú.
recurring-resume-title = Obnoviť „{ $name }“?
recurring-resume-message = Ďalší { $date }. Termíny zmeškané počas pozastavenia sa nepridajú.
recurring-edit-title = Upraviť opakovaný výdavok
recurring-edit-banner = Zmeny platia od { $date }. Už pridané výdavky zostanú bez zmeny.
recurring-next-on-label = Ďalší
recurring-next-too-early = Ďalší dátum musí byť po poslednom už pridanom výdavku.
recurring-use-stop = Na ukončenie použi „Ukončiť opakovanie“ pri opakovanom výdavku.
recurring-drift = Kurz { $currency } sa od vytvorenia zmenil o { $percent } %. Každý sa stále pridáva ako { $amount } { $project_currency } (1 { $currency } = { $rate }). Dnešným kurzom by to bolo { $today_amount } { $project_currency }.
recurring-use-rate = Použiť dnešný kurz
recurring-keep = Ponechať { $amount } { $currency }
recurring-added = Pridané opakované výdavky: { $count }
recurring-blocks-removal = { $name } zatiaľ nemožno odstrániť: je súčasťou { $rules }. Odstráň { $name } z nich alebo ich ukonči a potom znova ulož.
history-recurring-added = Pridané automaticky: { $name } ({ $date })
history-recurring-created = Opakovaný výdavok vytvorený: { $name }
history-recurring-edited = Opakovaný výdavok upravený: { $name }
history-recurring-paused = Opakovaný výdavok pozastavený: { $name }
history-recurring-resumed = Opakovaný výdavok obnovený: { $name }
history-recurring-stopped = Opakovaný výdavok ukončený: { $name }
occurrence-recurring = Opakovaný výdavok
occurrence-auto = Pridané automaticky z opakovaného výdavku.
occurrence-auto-next = Pridané automaticky z opakovaného výdavku. Ďalší { $date }.
occurrence-auto-stopped = Pridané automaticky z opakovaného výdavku, ktorý bol medzitým ukončený.
occurrence-manage = Spravovať
estimate-badge = Na potvrdenie
planned-badge = Plánované
catch-up-add = Pridať: { $day }
evening-reminder-offer = Pripomienka o { $time }?
evening-reminder-no = Nie, vďaka
evening-reminder-yes = Áno
evening-reminder-title = Večerná pripomienka
evening-reminder-time = Čas pripomienky
evening-reminder-text = Nejaký výdavok dnes?
category-parts-title = Viac kategórií
category-parts-single = Len jedna
category-parts-add = Kategória
category-parts-too-much = Kategórie spolu dosahujú celú sumu alebo ju prekračujú.
category-parts-row =
    { $category } · { $count } { $count ->
        [few] kategórie
       *[other] kategórií
    }
wallets-title = Karty a účty
wallets-unspecified = Neuvedené
wallets-groups = Skupiny
wallets-error-too-many = Najviac osem: najprv niečo archivuj.
wallet-sheet-title = Karta alebo účet
wallet-deferred = Odložená splatnosť
wallet-debit-day = Strhnutie dňa
wallet-debit-on = Strhnutie { $day }. { $month }
wallet-paid-with = Zaplatené cez
wallet-archive = Archivovať
wallets-offline = Karty a účty sa dajú spravovať len online. Pripoj sa a skús to znova.
wallets-error-name = Pomenuj to.
wallets-error-missing = Medzitým sa to zmenilo. Zavri a skús to znova.
history-wallet-added = Pridaná karta alebo účet: { $name }
history-wallet-edited = Upravená karta alebo účet: { $name }
history-wallet-archived = Archivovaná karta alebo účet: { $name }
expense-pending = Čaká
estimate-title = Suma na potvrdenie.
estimate-body = Pridané s predchádzajúcou sumou. Zadaj skutočnú, keď ju budeš vedieť.
estimate-confirm = Potvrdiť sumu
apply-to = Použiť na
apply-this-only = Len tento výdavok
apply-and-next = Tento a ďalšie
apply-and-next-hint = Opakovaný výdavok sa mení od { $date }
apply-rule-failed = Výdavok bol uložený, ale opakovaný výdavok sa nezmenil.
occurrence-delete-message = „{ $name }“ z { $date } bude natrvalo odstránený. Opakovanie pokračuje a tento dátum sa nevráti.
occurrence-delete-one = Odstrániť len tento
occurrence-delete-stop = Odstrániť a ukončiť opakovanie
error-recurring-clock = Hodiny tohto zariadenia idú napred. Skontroluj dátum a čas.
error-recurring-not-found = Tento opakovaný výdavok už neexistuje.
error-recurring-stale = Niekto medzitým zmenil tento opakovaný výdavok. Bol znova načítaný: skontroluj ho a ulož znova.
error-too-many-recurring = Tento projekt už má 50 opakovaných výdavkov. Ukonči jeden nepotrebný, aby si mohol pridať nový.
error-user-in-recurring = Tento účastník je súčasťou opakovaného výdavku. Najprv ho z neho odstráň alebo výdavok ukonči.

home-owed-to-you = Dlhujú ti
home-you-owe = Dlhuješ
home-details-show = Zobraziť podrobnosti
home-details-hide = Skryť podrobnosti
home-all-settled = Všetko je vyrovnané
home-pay = Zaplatiť
home-remind = Pripomenúť
home-remind-message = Malá pripomienka: v { $project } ešte zostávajú vyrovnania.
home-remind-sent = Pripomienka odoslaná
home-row-owed = dlhujú ti
home-row-owe = dlhuješ
home-row-settled = Vyrovnané
home-row-quits = U teba vyrovnané
home-row-pending =
    { $count ->
        [one] { $count } čakajúca platba
        [few] { $count } čakajúce platby
        [many] { $count } čakajúcej platby
       *[other] { $count } čakajúcich platieb
    }
home-totals-partial = Bez projektov bez výmenného kurzu
error-account-key-changed = Kľúč tvojho účtu sa zmenil na inom zariadení. Prihlás sa znova a pokračuj.
settings-security = Zabezpečenie
settings-change-password-hint = Tvoje projekty a údaje zostanú, ako sú. Tvoje ostatné zariadenia budú odhlásené.
change-password-title = Zmeň svoje heslo
change-password-current = Súčasné heslo
change-password-new = Nové heslo
change-password-confirm = Potvrď nové heslo
change-password-mismatch = Obe nové heslá sa nezhodujú.
change-password-submit = Zmeniť heslo
change-password-submitting = Mením…
change-password-done = Heslo zmenené. Tvoje ostatné zariadenia boli odhlásené.
error-rotation-incomplete = Tvoj účet sa medzitým zmenil. Skús to znova.
error-key-lifecycle-unavailable = Zatiaľ nedostupné: najprv všetci potrebujú najnovšiu verziu aplikácie.
compromised-title = Zmeniť heslo a kľúče
compromised-body = Tvoje heslo a kľúče účtu sa nahradia a všetky ostatné zariadenia sa odhlásia. Tvoji priatelia uvidia, že sa tvoj bezpečnostný kód zmenil: porovnajte ho znova.
compromised-switch = Moje heslo mohlo uniknúť
compromised-switch-hint = Nahradí aj kľúče tvojho účtu.
compromised-recovery-note = Dostaneš nový kľúč na obnovenie.
compromised-submit = Nahradiť heslo a kľúče
compromised-done = Heslo a kľúče účtu sú nahradené. Požiadaj priateľov, nech porovnajú tvoj nový bezpečnostný kód.
friends-code-matches = Kód sedí
friends-code-trusted = Kód potvrdený.
settings-recovery-key = Kľúč na obnovenie
settings-recovery-key-pending = Nový kľúč ho nahradí { $when }. Nebol si to ty? Zruš ho svojím súčasným kľúčom.
settings-recovery-key-pending-new = Tvoj nový kľúč platí od { $when }.
recovery-key-cancel-replacement = Zrušiť nový kľúč
recovery-key-title = Tvoj kľúč na obnovenie
recovery-key-body = Zapíš si ho alebo ho ulož tam, kam sa dostaneš len ty. Counted ho nemôže znova ukázať ani za teba obnoviť.
recovery-key-copy = Kopírovať
recovery-key-copied = Skopírované
recovery-key-save = Uložiť ako súbor
recovery-key-print = Vytlačiť
recovery-key-next = Pokračovať
recovery-key-confirm-last = Na kontrolu správnej kópie kľúča zadaj jeho posledné 4 znaky.
recovery-key-confirm-mismatch = Znaky nesedia. Skontroluj ich a skús to znova.
recovery-key-password-body = Zadaj heslo a ulož kľúč do účtu.
recovery-key-submit = Uložiť kľúč
recovery-key-done = Kľúč na obnovenie uložený.
recovery-key-replacement-done = Nový kľúč uložený. Nahradí súčasný o 72 hodín; dovtedy súčasný stále funguje.
recovery-key-field = Kľúč na obnovenie
recovery-key-file-intro = Kľúč na obnovenie Counted
recovery-key-cancel-done = Nový kľúč je zrušený.
recovery-check-body = Napíš alebo vlož svoj kľúč na obnovenie raz.
recovery-check-open-file = Otvoriť súbor
recovery-check-done = Hotovo
compromised-new-key = Ulož si teraz nový kľúč na obnovenie: nahrádza starý.
pending-reset-title = Požiadané o obnovenie
pending-reset-body = Vstúpi do platnosti { $when }. Nebol si to ty? Zruš to svojím heslom.
pending-reset-cancel = Zrušiť obnovenie
pending-reset-cancelled = Obnovenie je zrušené.
undelivered-notice-title = Bezpečnostný e-mail nebol odoslaný
undelivered-password-changed = Tvoje heslo bolo zmenené
undelivered-recovery-key-set = Kľúč na obnovenie vytvorený
undelivered-recovery-key-replacement = Vyžiadaný nový kľúč na obnovenie
undelivered-reset-requested = Vyžiadané obnovenie účtu od začiatku
undelivered-reset-cancelled = Obnovenie zrušené
undelivered-account-recovered = Účet získaný späť
undelivered-reset-undone = Účet vrátený do pôvodného stavu
undelivered-account-disabled = Účet deaktivovaný
login-forgot = Zabudnuté heslo?
forgot-title = Zabudnuté heslo
forgot-body = Zadaj svoj e-mail. Ak k nemu existuje účet, pošleme odkaz na nové heslo.
forgot-submit = Poslať odkaz
forgot-sent = Ak k adrese existuje účet, odkaz je na ceste. Vyprší o 24 hodín.
reset-title = Získaj späť svoj účet
reset-with-key-body = Zadaj kľúč na obnovenie a nové heslo: všetko sa vráti, ako bolo.
reset-submit-key = Obnoviť môj účet
reset-no-key = Nemám kľúč na obnovenie
reset-without-key-title = Obnoviť bez kľúča na obnovenie
reset-without-key-body = Tvoj účet začne znova s novým heslom o 72 hodín. Projekty sa vrátia z tvojich zariadení a odkazov na zdieľanie; nastavenia, platobné údaje a kódy priateľov nie. Dovtedy súčasné heslo funguje a môže obnovenie zrušiť.
reset-name = Tvoje meno
reset-submit-request = Obnoviť môj účet od začiatku
reset-requested = Hotovo. Nové heslo funguje od { $when }. Dovtedy súčasné heslo funguje a môže to zrušiť.
reset-pending-already = Obnovenie už čaká do { $when }. Nová žiadosť spustí 72 hodín znova.
recovered-done = Účet je späť. Ostatné zariadenia boli odhlásené.
session-ended = Prihlásenie sa skončilo. Prihlás sa znova: tvoje projekty sú stále tu.
login-reset-undoable = Toto heslo bolo v posledných 30 dňoch nahradené obnovením. Ak si o to nežiadal, vráť to späť: účet sa vráti, ako bol.
login-undo-reset = Vrátiť obnovenie späť
reset-undone = Obnovenie je vrátené. Účet je ako predtým.
error-reset-pending = Nové heslo začne fungovať, keď obnovenie vstúpi do platnosti, 72 hodín po žiadosti.
error-reset-blocks-key-change = Obnovenie tohto účtu čaká. Táto zmena pôjde znova, keď obnovenie nadobudne účinnosť alebo bude zrušené.
error-account-disabled = Tento účet bol vymazaný krátko po obnovení a čaká na zmazanie. Predchádzajúce heslo môže obnovenie ešte vrátiť.
error-deletion-held = Čaká sa na obnovenie alebo zmenu kľúča. Ak chceš zmazať hneď, zadaj kľúč na obnovenie, ktorý si mal predtým.
error-recovery-key-invalid = Tento kľúč na obnovenie neotvára tento účet.
error-recovery-key-held = Tento nový kľúč ešte nie je aktívny.
error-project-key-required = Tento projekt potrebuje svoj kľúč. Otvor ho znova z odkazu na zdieľanie.
names-or = { $first } alebo { $last }
participants-admin-badge = Admin
edit-project-succession = Keď v projekte nezostane žiadny admin, rolu prevezme osoba s účtom, ktorá je v projekte najdlhšie.
member-sheet-account = Člen s účtom
member-actions = Akcie: { $name }
member-make-admin = Udeliť rolu admina
member-make-admin-hint = Získa možnosť zmeniť kľúč projektu a niekoho odobrať.
member-made-admin = { $name } má teraz rolu admina.
group-security = Zabezpečenie projektu
group-security-admin = Zabezpečenie projektu · máš rolu admina
group-rotate = Zmeniť kľúč projektu
group-rotate-hint = Ak odkaz na projekt unikol: držitelia starého odkazu stratia prístup k projektu.
group-remove = Odobrať niekoho z projektu
group-remove-hint = Odoberie prístup a zároveň zmení kľúč.
group-admins-only = Len pre adminov.
group-admins-only-account = Len pre adminov, ktorí majú účet.
group-ask-admin = Požiadaj admina projektu: { $names }.
group-ask-admins = Požiadaj adminov projektu: { $names }.
group-ask-an-admin = Požiadaj niektorého z adminov projektu.
group-with-account = S účtom
group-free = Zadarmo
group-sign-in-hint = Admin projektu ({ $names }) ti potom môže rolu udeliť.
group-sign-in-hint-any = Admin projektu ti potom môže rolu udeliť.
group-no-admin = Tento projekt nemá admina, takže jeho kľúč sa nedá zmeniť.
group-hide = Skryť niekoho
group-hide-hint = Skryje túto osobu v zoznamoch bez odobratia prístupu: odkaz aj kľúč naďalej fungujú.
group-recreate-hint = Tento projekt nemá admina. Ak chceš niekoho odobrať, vytvor nový projekt.
group-recreate = Vytvoriť nový projekt
group-no-admin-yet = Tento projekt zatiaľ nemá admina.
group-creator-hint = Len ty sa môžeš stať adminom tohto projektu, a to vytvorením účtu.
group-creator-elsewhere-hint = Adminom projektu sa môže stať len osoba, ktorá ho vytvorila, a to vytvorením účtu. Inak vytvor nový projekt, ak chceš niekoho odobrať.
member-revoke-admin = Odobrať rolu admina
member-revoke-admin-hint = Už nebude môcť meniť kľúč projektu ani nikoho odobrať.
member-revoked-admin = { $name } už nemá rolu admina.
member-step-down = Prestať byť adminom
member-step-down-hint = Už nebudeš môcť meniť kľúč projektu ani nikoho odobrať.
member-stepped-down = Už nemáš rolu admina.
member-remove = Odobrať z projektu
member-remove-hint = Zmení kľúč projektu: { $name } už nebude môcť čítať nič nové.
member-hide = Skryť v zoznamoch
error-user-not-admin = Tento člen nie je admin.
error-creator-proof-invalid = Toto zariadenie tento projekt nevytvorilo.
error-project-has-admin = Tento projekt už má admina.
error-stale-rev = Medzitým to bolo zmenené na inom zariadení. Skús to znova.
error-rev-required = Na uloženie tejto zmeny treba novšiu verziu aplikácie. Aktualizuj aplikáciu.
participants-reloaded = Niekto medzitým zmenil účastníkov. Boli znova načítaní: skontroluj ich a ulož znova.
participants-reload-unreadable = Niektorých účastníkov sa na tomto zariadení nedá prečítať, preto sa zmeny účastníkov neuložili. Otvor projekt znova.
error-not-project-admin = Toto môžu urobiť len admini projektu.
error-user-not-claimed = Táto osoba nemá účet, takže nemôže byť adminom.
error-project-key-rotated = Kľúč projektu sa zmenil. Požiadaj člena o nový odkaz.
error-project-rotating = Kľúč projektu sa práve mení. Skús to o chvíľu znova.
error-rotation-expired = Zmena kľúča trvala príliš dlho a bola zrušená. Začni znova.
error-rotation-rows-changed = Projekt sa počas zmeny kľúča zmenil. Začni znova.
project-rotated-title = K tomuto projektu už nemáš prístup
project-rotated-body = Kľúč tohto projektu bol zmenený. Požiadaj admina projektu o nový odkaz.
store-locked-title = Tvoje uložené údaje sú zamknuté
store-locked-body = Counted nedokázal otvoriť údaje uložené v tomto telefóne. Odomkni telefón a skús to znova.
store-lost-title = Tento telefón stratil kľúč k svojim údajom
store-lost-body = Counted už nedokáže otvoriť údaje uložené v tomto telefóne. Obnov ho a začni odznova: projekty uložené v tvojom účte sa vrátia, keď sa prihlásiš.
store-retry = Skúsiť znova
store-reset = Obnoviť tento telefón
store-reset-warning = Projekty, ktoré nie sú uložené v účte, budú navždy stratené.
store-reset-confirm = Obnoviť a prísť o ne
store-memory-title = Tento telefón nedokáže ochrániť tvoje údaje
store-memory-body = Counted naň nič neukladá. Prihlás sa pri každom otvorení aplikácie a tvoje projekty budú späť.
set-aside-title = Nájdené chýbajúce projekty: { $count }
set-aside-delete-title = Odstrániť tieto projekty?
set-aside-delete-message = Toto zariadenie o ne nadobro príde.
project-rotated-open-link = Otvoriť odkaz
rotation-remove-title = Odobrať { $name } z projektu?
rotation-rotate-title = Zmeniť kľúč projektu?
rotation-remove-body = Odobratie člena znamená vytvorenie nového kľúča. Nový odkaz bude treba zdieľať s ľuďmi bez účtu.
rotation-rotate-body = Kto má starý odkaz, stratí prístup k projektu. Nový odkaz bude treba zdieľať s ľuďmi bez účtu.
rotation-boxed =
    { $count ->
        [0] Kľúč automaticky nedostane nikto ďalší
        [one] Kľúč automaticky dostane { $count } člen
        [few] Kľúč automaticky dostanú { $count } členovia
        [many] Kľúč automaticky dostane { $count } člena
       *[other] Kľúč automaticky dostane { $count } členov
    }
rotation-by-link-title = Ľudia, ktorým budeš musieť poslať nový odkaz
rotation-by-link-hint = Títo ľudia nemajú účet. Odkaz im pošleš hneď potom.
rotation-names-and = { $first } a { $last }
rotation-names-and-others =
    { $names } a { $count ->
        [one] { $count } ďalší
        [few] { $count } ďalší
        [many] { $count } ďalšieho
       *[other] { $count } ďalších
    }
rotation-confirm-remove = Odobrať a zmeniť kľúč
rotation-confirm-rotate = Zmeniť kľúč
claims-reset = Resetovať, kto je kto
claims-reset-title = Resetovať, kto je kto?
claims-reset-body = Každý člen znova potvrdí svojho účastníka.
claims-reset-first = Najprv resetuj, kto je kto
claims-unsynced = Čaká sa na synchronizáciu
claims-readable = Kto je kto je opäť čitateľné
rotation-sealed =
    { $count ->
        [one] { $shown } položka znova zašifrovaná
        [few] { $shown } položky znova zašifrované
        [many] { $shown } položky znova zašifrovanej
       *[other] { $shown } položiek znova zašifrovaných
    }
rotation-done-title = Nový kľúč platí
rotation-done-removed = { $name } už nie je súčasťou projektu.
rotation-done-rotated = Kľúč projektu sa zmenil.
rotation-done-boxed =
    { $count ->
        [0] Kľúč nebol automaticky odovzdaný nikomu ďalšiemu.
        [one] Kľúč bol automaticky odovzdaný { $count } členovi.
        [few] Kľúč bol automaticky odovzdaný { $count } členom.
        [many] Kľúč bol automaticky odovzdaný { $count } člena.
       *[other] Kľúč bol automaticky odovzdaný { $count } členom.
    }
rotation-new-link =
    { $count ->
        [0] Nový odkaz na projekt
        [one] Nový odkaz na odoslanie · { $count } človek bez účtu
        [few] Nový odkaz na odoslanie · { $count } ľudia bez účtu
        [many] Nový odkaz na odoslanie · { $count } človeka bez účtu
       *[other] Nový odkaz na odoslanie · { $count } ľudí bez účtu
    }
rotation-link-renewed = Odkaz bol úspešne obnovený.
security-securing = Zabezpečuje sa…
login-securing-finish = Dokonči na použitom zariadení.
login-securing-recovery = Použiť kľúč na obnovenie
login-securing-reset = Resetovať heslo
security-recovery-check = Na kontrolu
fault-title = Problém so serverom
fault-waiting = Čaká sa
fault-ask-link = Požiadať o odkaz
fault-replace-keys = Nahradiť kľúče
fault-ask-message = Môžeš mi znova poslať odkaz na „{ $name }“?
fault-to-redo = Zopakovať
fault-redo-remove = Odobrať: { $name }
manifest-key-change = Kľúč sa mení
manifest-member-check = Čaká sa na člena
history-key-changed = Kľúč projektu zmenený
history-member-removed = { $name } už nie je súčasťou projektu
history-claim-converted = Prepojenie s účtom aktualizované: { $name }
project-rotated-row-hint = Kľúč bol zmenený. Požiadaj o nový odkaz.

## Settings and Friends redesign (docs/plans/friends-settings-redesign.md)
settings-group-sharing = Zdieľanie
settings-group-help = Pomoc a informácie
settings-recovery-key-created = Vytvorený
settings-recovery-key-missing = Na vytvorenie
settings-recovery-key-replacing = Výmena čaká
settings-password = Heslo
settings-recovery-key-footnote = Bez kľúča na obnovenie zmaže zabudnuté heslo tvoje predvoľby, platobné údaje a kódy priateľov.
erase-device-row = Vymazať toto zariadenie
erase-device-row-hint = Odhlási ťa a vymaže údaje uložené v tomto zariadení.
account-delete-hint = Okamžité a trvalé.
settings-open-source = Otvorený zdrojový kód, AGPL-3.0
settings-upsell-short = Bez účtu zostanú tvoje projekty na tomto zariadení. S účtom ťa sprevádzajú všade, šifrované.
settings-locked-group = S účtom
settings-locked-payment-short = Uvidia to tí, čo ti dlhujú
payment-methods-title = Platobné metódy
payment-methods-row-hint = Zdieľané s priateľmi
payment-methods-intro = Zdieľané s priateľmi. Šifrované tvojím účtom.
payment-methods-footnote = Platobná metóda sa zdieľa (max. 20) s členmi tvojich projektov na karte Vyrovnanie.
payment-method-shared-pill = Zdieľané
payment-method-share-groups = Zdieľať vo svojich skupinách
payment-method-label-optional = Názov (nepovinné)
payment-method-delete-confirm-title = Odstrániť túto platobnú metódu?
payment-method-delete-confirm-message = { $name } sa už nebude zobrazovať v tvojich projektoch.
payment-methods-empty-title = Žiadna platobná metóda
payment-methods-empty-body = Pridaj svoj IBAN alebo platobnú aplikáciu: uvidia ho tí, čo ti dlhujú.
payment-method-masked = { $kind } končiaci na { $last }
friends-to-check = Na kontrolu
friends-code-changed-row = Jeho kód sa zmenil
friends-own-code = Tvoj bezpečnostný kód
friends-own-code-hint = Tvoji priatelia vidia tento kód, keď otvoria tvoju stránku. Ak je u nich rovnaký, naozaj pozývajú teba.
friends-received = Prijaté
friends-received-on = Prijaté { $date }
friends-pending = Čaká
friends-from-project = Z projektu
friends-accept-label = Prijať žiadosť od { $email }
friends-decline-label = Odmietnuť žiadosť od { $email }
friends-send = Odoslať
friends-sent-hint = Ešte nemá účet? Daj jej vedieť: správa ju pozve zaregistrovať sa s touto adresou.
friends-add-shares = Táto osoba uvidí tvoje meno a adresu: { $name }, { $email }
friends-shared-projects = Spoločné projekty
friends-shared-count = { $count ->
    [one] { $count } spoločný projekt
    [few] { $count } spoločné projekty
   *[other] { $count } spoločných projektov
}
friends-shared-all = Zobraziť všetko
friends-name-pending = Zatiaľ bez mena
settings-name-title = Tvoje meno
name-shared-hint = Priatelia vidia toto meno
name-not-shown = Toto meno sa nedá zobraziť. Zmeň ho.
friends-mail-checkbox = Poslať aj pozvánku e-mailom
friends-mail-helper = E-mail nie je šifrovaný end-to-end a spracuje ho náš poskytovateľ. Tvoja adresa sa zobrazí v odoslanom e-maile.
friends-mail-learn-more = Zistiť viac
friends-sent-mail-hint = Counted pošle na túto adresu e-mail, ak na ňu nedávno neprišla pozvánka a neodhlásila sa.
friends-sent-private-hint = Nič neopustilo šifrovanie.
friends-add-another = Pridať ďalšiu osobu
unsubscribe-title = Pozvánky e-mailom
unsubscribe-body = Zastaviť všetky pozvánky e-mailom z Counted na túto adresu? Priatelia ťa aj tak môžu pozvať v aplikácii.
unsubscribe-kept = Aby táto voľba platila, Counted uchováva odtlačok adresy, nikdy samotnú adresu.
unsubscribe-confirm = Nikdy mi neposielať pozvánky e-mailom
unsubscribe-done = Hotovo. Counted už na túto adresu nepošle žiadne pozvánky e-mailom.
friends-their-code = Jeho bezpečnostný kód
friends-code-compare-hint = Prečítajte si ho spolu. Musí vidieť rovnaký kód hore na svojej stránke Priatelia.
friends-no-key-hint = Zatiaľ nie je pripravené: jeho kľúč sa vytvorí, keď nabudúce otvorí Counted. Dovtedy ho nemôžeš pozvať.
friends-remove-row = Odstrániť z mojich priateľov
friends-new-code = Nový kód
friends-key-changed-hint-short = Overte si tento kód spolu, mimo tejto aplikácie. Dovtedy sú pozvánky s ním zablokované.
friends-kem-changed-title = Jeho kľúč bol nahradený
friends-kem-changed-body = Postkvantová časť jeho kľúča sa zmenila, ale jeho kód nie. Zabezpečenie účtu mení oboje, takže niekto mohol tento kľúč podvrhnúť. Pozvánky s ním zostávajú zablokované.
friends-kem-changed-hint = Môžeš ho odstrániť a potom poslať novú žiadosť: jeho kľúč sa znova pripne.
friends-key-unsigned-body = Jeho kľúče nezodpovedajú jeho kódu. Pozvánky s ním zostávajú zablokované.
friends-compare-again = Porovnaj znova
friends-verified = Overené
friends-verified-hint = Každá zmena kľúča ťa požiada o nové porovnanie.
friends-qr = QR kód
friends-qr-scan = Naskenuj jeho QR
friends-qr-match = Kódy sa zhodujú
friends-qr-mark = Označiť ako overené
friends-qr-mismatch = Kódy sa líšia
friends-qr-none = Kód sa nenašiel
friends-pending-sheet = Žiadosť odoslaná, čaká.
friends-withdraw-row = Zrušiť žiadosť
friends-empty-title = Zatiaľ žiadni priatelia
friends-empty-body = Pridaj niekoho e-mailom a potom ho pozvi do projektu bez zdieľania odkazu.
friends-requests-empty-title = Žiadne žiadosti
friends-requests-empty-body = Prijaté a odoslané žiadosti sa zobrazia tu.
friends-code-hidden = Tvoj kód je skrytý.
friends-code-hidden-body = Kľúč poskytnutý pre tvoj účet nezodpovedá tomuto zariadeniu. Pozvánky sú tu vypnuté.

### Link preview

share-preview-title = Naše výdavky v Countede
share-preview-description = Otvor odkaz a uvidíš výdavky a kto komu koľko dlhuje. Bez účtu, šifrované v tvojom zariadení.

### Currency names

currency-EUR = Euro
currency-AED = SAE dirham
currency-AFN = Afganský afgání
currency-ALL = Albánsky lek
currency-AMD = Arménsky dram
currency-AOA = Angolská kwanza
currency-ARS = Argentínske peso
currency-AUD = Austrálsky dolár
currency-AWG = Arubský gulden
currency-AZN = Azerbajdžanský manat
currency-BAM = Bosniansko-hercegovinská konvertibilná marka
currency-BBD = Barbadoský dolár
currency-BDT = Bangladéšska taka
currency-BHD = Bahrajnský dinár
currency-BIF = Burundský frank
currency-BMD = Bermudský dolár
currency-BND = Brunejský dolár
currency-BOB = Bolívijské boliviano
currency-BRL = Brazílsky real
currency-BSD = Bahamský dolár
currency-BTN = Bhutánsky ngultrum
currency-BWP = Botswanská pula
currency-BYN = Bieloruský rubeľ
currency-BZD = Belizský dolár
currency-CAD = Kanadský dolár
currency-CDF = Konžský frank
currency-CHF = Švajčiarsky frank
currency-CLP = Čilské peso
currency-CNY = Čínsky jüan
currency-COP = Kolumbijské peso
currency-CRC = Kostarický colón
currency-CUP = Kubánske peso
currency-CVE = Kapverdské escudo
currency-CZK = Česká koruna
currency-DJF = Džibutský frank
currency-DKK = Dánska koruna
currency-DOP = Dominikánske peso
currency-DZD = Alžírsky dinár
currency-EGP = Egyptská libra
currency-ERN = Eritrejská nakfa
currency-ETB = Etiópsky birr
currency-FJD = Fidžijský dolár
currency-FKP = Falklandská libra
currency-GBP = Britská libra
currency-GEL = Gruzínske lari
currency-GHS = Ghanské cedi
currency-GIP = Gibraltárska libra
currency-GMD = Gambijské dalasi
currency-GNF = Guinejský frank
currency-GTQ = Guatemalský quetzal
currency-GYD = Guyanský dolár
currency-HKD = Hongkonský dolár
currency-HNL = Honduraská lempira
currency-HTG = Haitské gourde
currency-HUF = Maďarský forint
currency-IDR = Indonézska rupia
currency-ILS = Izraelský šekel
currency-INR = Indická rupia
currency-IQD = Iracký dinár
currency-IRR = Iránsky rial
currency-ISK = Islandská koruna
currency-JMD = Jamajský dolár
currency-JOD = Jordánsky dinár
currency-JPY = Japonský jen
currency-KES = Kenský šiling
currency-KGS = Kirgizský som
currency-KHR = Kambodžský riel
currency-KMF = Komorský frank
currency-KPW = Severokórejský won
currency-KRW = Juhokórejský won
currency-KWD = Kuvajtský dinár
currency-KYD = Kajmanský dolár
currency-KZT = Kazašské tenge
currency-LAK = Laoský kip
currency-LBP = Libanonská libra
currency-LKR = Srílanská rupia
currency-LRD = Libérijský dolár
currency-LSL = Lesothský loti
currency-LYD = Líbyjský dinár
currency-MAD = Marocký dirham
currency-MDL = Moldavský lei
currency-MGA = Malgašský ariary
currency-MKD = Macedónsky denár
currency-MMK = Mjanmarský kyat
currency-MNT = Mongolský tugrik
currency-MOP = Macajská pataca
currency-MRU = Mauritánska ouguiya
currency-MUR = Maurícijská rupia
currency-MVR = Maldivská rupia
currency-MWK = Malawijská kwacha
currency-MXN = Mexické peso
currency-MYR = Malajzijský ringgit
currency-MZN = Mozambický metical
currency-NAD = Namíbijský dolár
currency-NGN = Nigérijská naira
currency-NIO = Nikaragujská córdoba
currency-NOK = Nórska koruna
currency-NPR = Nepálska rupia
currency-NZD = Novozélandský dolár
currency-OMR = Ománsky rial
currency-PAB = Panamská balboa
currency-PEN = Peruánsky sol
currency-PGK = Papuánska kina
currency-PHP = Filipínske peso
currency-PKR = Pakistanská rupia
currency-PLN = Poľský zlotý
currency-PYG = Paraguajské guaraní
currency-QAR = Katarský rial
currency-RON = Rumunský lei
currency-RSD = Srbský dinár
currency-RUB = Ruský rubeľ
currency-RWF = Rwandský frank
currency-SAR = Saudskoarabský rial
currency-SBD = Šalamúnsky dolár
currency-SCR = Seychelská rupia
currency-SDG = Sudánska libra
currency-SEK = Švédska koruna
currency-SGD = Singapurský dolár
currency-SHP = Svätohelenská libra
currency-SLE = Sierraleonský leone
currency-SOS = Somálsky šiling
currency-SRD = Surinamský dolár
currency-SSP = Juhosudánska libra
currency-STN = Svätotomášska dobra
currency-SVC = Salvádorský colón
currency-SYP = Sýrska libra
currency-SZL = Svazijský lilangeni
currency-THB = Thajský baht
currency-TJS = Tadžické somoni
currency-TMT = Turkménsky manat
currency-TND = Tuniský dinár
currency-TOP = Tongská paʻanga
currency-TRY = Turecká líra
currency-TTD = Trinidadsko-tobažský dolár
currency-TWD = Nový taiwanský dolár
currency-TZS = Tanzánsky šiling
currency-UAH = Ukrajinská hrivna
currency-UGX = Ugandský šiling
currency-USD = Americký dolár
currency-UYU = Uruguajské peso
currency-UZS = Uzbecký sum
currency-VES = Venezuelský bolívar
currency-VND = Vietnamský dong
currency-VUV = Vanuatské vatu
currency-WST = Samojská tala
currency-XAF = Stredoafrický frank
currency-XCD = Východokaribský dolár
currency-XCG = Caribbean Guilder
currency-XOF = Západoafrický frank
currency-XPF = CFP frank
currency-YER = Jemenský rial
currency-ZAR = Juhoafrický rand
currency-ZMW = Zambijská kwacha
currency-ZWG = Zimbabwe Gold
badges-title = Moje odznaky
badges-row-count = { $earned } z { $total }
badges-collection = Moja zbierka
badges-family-discovery = Objavovanie
badges-family-security = Bezpečnosť
badges-family-together = Spolu
badges-family-personal = Moje výdavky
badges-show = Zobrazovať odznaky
badges-show-hint = Zbierka a správy „Odznak získaný“
badges-private = Nikto iný tieto odznaky nevidí. Počítajú sa v tvojom zariadení a nič neodomykajú.
badges-earned-toast = Odznak získaný: { $name }.
badges-earned-on = Získaný { $date }
badges-locked = Zatiaľ nezískaný
badge-premier-ticket = Prvý bloček
badge-premier-ticket-how = Naskenuj bloček a vyplň výdavok.
badge-touriste = Cestovanie
badge-touriste-how = Pridaj výdavok v inej mene, než má projekt, napríklad v Moje výdavky.
badge-recurrent = Opakovanie
badge-recurrent-how = Vytvor opakovaný výdavok.
badge-demenagement = Sťahovanie
badge-demenagement-how = Importuj projekt z Tricountu.
badge-archiviste = Archív
badge-archiviste-how = Exportuj projekt ako CSV alebo JSON.
badge-hors-ligne = Offline
badge-hors-ligne-how = Uprav projekt bez pripojenia: zmena sa odošle hneď, ako budeš znova online.
badge-sur-mesure = Na mieru
badge-sur-mesure-how = Vytvor vlastnú kategóriu.
badge-cle-de-secours = Záložný kľúč
badge-cle-de-secours-how = Ulož si kľúč na obnovenie: vráti ti projekty, ak zabudneš heslo.
badge-code-verifie = Kód overený
badge-code-verifie-how = Potvrď bezpečnostný kód priateľa po zmene kľúča.
badge-cle-changee = Kľúč zmenený
badge-cle-changee-how = Zmeň prvý kľúč projektu.
badge-a-plusieurs = V spoločnosti
badge-a-plusieurs-how = Niekto sa pripojí k jednému z tvojich projektov vlastným účtom.
badge-premier-ami = Prvé priateľstvo
badge-premier-ami-how = Pridaj si niekoho medzi priateľov.
badge-coordonnees-partagees = Údaje zdieľané
badge-coordonnees-partagees-how = Zdieľaj s priateľmi platobnú metódu.
badge-premier-budget = Prvý rozpočet
badge-premier-budget-how = Nastav rozpočet v Moje výdavky.
badge-budget-tenu = Rozpočet dodržaný
badge-budget-tenu-how = Celý mesiac zostaň v Moje výdavky pod všetkými svojimi rozpočtami.
badges-shown = Zobrazený odznak
badges-shown-none = Žiadny
badges-shown-hint = Viditeľný pre ostatných členov tvojich zdieľaných projektov. Predvolene žiadny.
badge-premiere-heure = Od začiatku
badge-premiere-heure-how = Účet vytvorený pred 1. januárom 2027.
badge-anniversaire = Výročie
badge-anniversaire-how = Roky v Countede: { $years }
badge-shown-note = Nehovorí nič o spoľahlivosti človeka a nedáva žiadne práva v projekte.
members-title = Členovia
members-hint = Ťukni na odznak a zobraz podrobnosti.
members-add = Pridať
members-share-link = Zdieľať odkaz
members-add-confirm = Pridať { $count }
members-added = { $count ->
    [one] Člen pridaný
    [few] { $count } členovia pridaní
   *[other] { $count } členov pridaných
}
members-add-friend = Priateľ

# First project (docs/plans/onboarding-ux.md)
onboarding-question = Čím začať?
onboarding-share = Zdieľať s priateľmi
onboarding-track = Sledovať svoje výdavky
personal-signedout-title = Tvoje výdavky, len pre teba
personal-signedout-line = V bezplatnom šifrovanom účte.
personal-signedout-login = Už mám účet
me-sign-in-title = Prihlás sa znova
me-sign-in-line = Na otvorenie tvojich výdavkov na tomto zariadení.
me-restart = Začať odznova
add-project-currency-fixed = Nastaví sa pri vytvorení.
add-project-next = Ďalej
add-project-people-title = Účastníci
add-project-me-placeholder = Tvoje meno
participants-with = S
participants-guest-name = Meno
participants-from-friends = Z mojich priateľov
project-invite-title = Pozvi účastníkov

santa-title-tag = Losovanie Secret Santa zadarmo, bez e-mailu · Counted
santa-meta-description = Zorganizuj Secret Santa za 2 minúty: losovanie zadarmo bez účtu a e-mailu, vylúčené dvojice a jeden odkaz pre každého.
santa-h1 = Organizátor Secret Santa
santa-subtitle = Losovanie mien zadarmo, za 2 minúty.
santa-chip-no-email = Bez e-mailu
santa-chip-no-account = Bez účtu
santa-chip-nothing-stored = Nič sa neukladá
santa-app-link = Aplikácia
santa-step-event = 1 · Udalosť
santa-step-people = 2 · Ľudia
santa-step-draw = 3 · Losovanie
santa-event-name = Názov
santa-event-name-placeholder = Rodinné Vianoce
santa-event-date = Dátum
santa-event-budget = Rozpočet
santa-event-budget-placeholder = 30 €
santa-rules = Pravidlá pre všetkých
santa-optional = (nepovinné)
santa-rule-main = Ručne vyrobené
santa-rule-occasion = Z druhej ruky je v poriadku
santa-rule-devine = Hádame, kto čo daroval
santa-rule-emballage = Opakovane použiteľný obal
santa-rule-mot = Prilož lístok s pár slovami
santa-rule-other = Ešte niečo? (napr. téma: retro)
santa-next = Ďalej
santa-back = Späť
santa-local-note = Nič neopustí tvoj prehliadač: losovanie prebehne v tvojom zariadení.
santa-organiser-in = Zúčastním sa aj ja
santa-organiser-name = Tvoje krstné meno
santa-me = (ja)
santa-add-person = Pridaj meno
santa-add = Pridať
santa-remove = Odstrániť { $name }
santa-pairs = Vylúčené dvojice
santa-pairs-hint = Tieto dve osoby sa navzájom nevylosujú.
santa-pair = { $a } a { $b }
santa-pair-add = Pridať
santa-pair-remove = Odstrániť dvojicu
santa-min-people = Minimálny počet osôb: { $count }.
santa-problem-event = Pomenuj udalosť.
santa-problem-name = Chýba meno.
santa-problem-few = Potrebuješ aspoň 4 osoby.
santa-problem-many = Najviac 50 osôb.
santa-problem-same = Dve osoby majú rovnaké meno.
santa-problem-no-draw = Losovanie nie je možné: odstráň niektorú vylúčenú dvojicu.
santa-kind = Aké losovanie?
santa-kind-secret = Tajné
santa-kind-revealed = Všetko odhalené
santa-per-person = Každý obdarí
santa-one-person = 1 osobu
santa-two-people = 2 osoby
santa-summary = Počet osôb: { $count }
santa-draw = Losovať
santa-drawn = Vylosované
santa-drawn-text = Losovanie je hotové, teraz môžeš každému poslať jeho odkaz.
santa-see-mine = Zobraziť môj
santa-share = Zdieľať
santa-copy = Kopírovať odkaz pre { $name }
santa-sent = Odoslané
santa-copied = Odkaz skopírovaný.
santa-links-note = Odkazy zostanú v tomto prehliadači. Vráť sa na túto stránku, ak ich chceš poslať znova.
santa-redraw = Losovať znova
santa-redraw-warning = Už odoslané odkazy ukážu staré losovanie. Ťukni znova na potvrdenie.
santa-new = Nové losovanie
santa-share-message = { $name }, tu je tvoj odkaz na Secret Santa „{ $event }“. Ak sa neotvorí, otvor ho v prehliadači.
santa-you-give = { $name }, tvoj darček je pre
santa-and = { $a } a { $b }
santa-keep-secret = Nikomu to neprezraď! Tento odkaz je len tvoj, ďalej ho neposielaj.
santa-all-pairs = Kto obdarúva koho
santa-cta-title = Delíte sa o účet za večeru?
santa-cta-text = Counted to zráta.
santa-cta = Objaviť
santa-organise-mine = Zorganizovať vlastné losovanie
santa-bad-link = Tento odkaz je neúplný. Popros organizátora, nech ti ho pošle znova.
santa-how = Ako to funguje
santa-how-1-title = Pridaj mená
santa-how-1 = A podľa potreby aj vylúčené dvojice. Minimálne 4 osoby.
santa-how-2-title = Losuj
santa-how-2 = Tajne alebo všetko odhalené. Každý obdarí 1 alebo 2 osoby.
santa-how-3-title = Pošli odkazy
santa-how-3 = Cez WhatsApp, SMS alebo čokoľvek iné. Každý vidí len ten svoj.
santa-faq = Otázky
santa-faq-email-q = Potrebujem e-mailovú adresu?
santa-faq-email-a = Nie. Odkazy posielaš ty, cez akúkoľvek aplikáciu na správy.
santa-faq-organiser-q = Môže sa organizátor zúčastniť?
santa-faq-organiser-a = Áno. Na svojej obrazovke uvidí len vlastný výsledok.
santa-faq-seen-q = Čo vidíte z nášho losovania?
santa-faq-seen-a = Nič. Losovanie prebieha v tvojom prehliadači a každý výsledok putuje v odkaze, ktorý náš server nikdy nedostane.
santa-faq-lost-q = Čo ak stratím odkazy?
santa-faq-lost-a = Zostanú 30 dní v prehliadači, v ktorom sa losovalo. Inak losuj znova.
santa-pair-start = Vylúčená dvojica
santa-you = (ty)
santa-intro = Vylosuj mená na výmenu darčekov za 2 minúty. Každý dostane vlastný odkaz a zistí, komu dáva darček.
santa-tick-free = Zadarmo, bez účtu, bez e-mailovej adresy
santa-tick-pairs = Vylúčené dvojice: pár sa nikdy navzájom nevylosuje
santa-tick-private = Losovanie prebehne v tvojom prehliadači: nič nevidíme
santa-banner-title = Delíte sa o vianočnú večeru?
santa-banner-text = Counted rozdelí účty medzi priateľmi. Šifrované, zadarmo.
santa-banner-cta = Objav Counted
santa-nav-features = Funkcie
santa-nav-guides = Návody
santa-nav-help = Pomoc
santa-open-app = Otvoriť aplikáciu
santa-copied-mark = Skopírované
santa-copy-short = Kopírovať
widget-pick = Vyber projekt
widget-pick-action = Vybrať
widget-gone = Projekt nie je dostupný
widget-new-month = Nový mesiac
widget-open = Otvoriť
widget-sheet-title = Widget
widget-hide-amounts = Skryť sumy
widget-amounts-hidden = Sumy skryté
widget-you = Ty
widget-pays-next = platí
widget-more =
    { $count ->
        [one] +{ $count } ďalší
        [few] +{ $count } ďalší
        [many] +{ $count } ďalšieho
       *[other] +{ $count } ďalších
    }
widget-owes-you = { $name } ti dlhuje
widget-you-owe = Dlhuješ: { $name }
widget-list-empty = Žiadne projekty
widget-label-balance = Zostatok projektu
widget-label-list = Moje projekty
app-fault-title = Counted prestal odpovedať
app-fault-reload = Načítať znova
boot-old-title = Tento prehliadač je pre Counted príliš starý
boot-old-continue = Napriek tomu pokračovať
engine-old-title = Ak chceš používať Counted, aktualizuj Android System WebView
error-certificate = Zabezpečené pripojenie zlyhalo. Skontroluj dátum a čas v telefóne alebo skús inú sieť.
undo = Vrátiť späť
category-group-with = Zoskupiť s…
category-group-title = Zoskupiť „{ $name }“
category-group-confirm = Zoskupiť
category-group-joined = „{ $name }“ sa počíta s „{ $parent }“
category-group-count =
    { $count ->
        [one] { $count } kategória
        [few] { $count } kategórie
        [many] { $count } kategórie
       *[other] { $count } kategórií
    }
category-group-head = hlavná
category-group-about = O zoskupovaní
category-group-about-body = Kategórie sú zoskupené len v štatistikách. Projekty si ponechávajú názvy.
category-group-separate = Oddeliť
category-group-separate-name = Oddeliť „{ $name }“
category-group-separate-all = Oddeliť všetko
category-group-separated = „{ $name }“ oddelená
category-group-separated-all =
    { $count ->
        [one] { $count } kategória oddelená
        [few] { $count } kategórie oddelené
        [many] { $count } kategórie oddelenej
       *[other] { $count } kategórií oddelených
    }
category-group-counted = počíta sa s „{ $name }“
category-group-counted-title = Vo Všetkých projektoch sa počíta s
category-group-only-you = Vidíš to len ty
charts-own-projects =
    { $count ->
        [one] { $count } projekt
        [few] { $count } projekty
        [many] { $count } projektu
       *[other] { $count } projektov
    }
bulk-select = Vybrať
bulk-selected =
    { $count ->
        [one] { $count } vybraný
        [few] { $count } vybrané
        [many] { $count } vybraného
       *[other] { $count } vybraných
    }
bulk-all = Všetko
bulk-none = Nič
bulk-category-title = Kategória · { $count }
bulk-category-done =
    { $count ->
        [one] { $count } výdavok · { $category }
        [few] { $count } výdavky · { $category }
        [many] { $count } výdavku · { $category }
       *[other] { $count } výdavkov · { $category }
    }
