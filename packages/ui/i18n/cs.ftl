# Čeština. Kompletní s výjimkou právních textů (legal-, terms-, privacy-), které existují jen anglicky
# a francouzsky a u každé zprávy zvlášť se vracejí k en.ftl.

### Common

loading = Načítání…
cancel = Zrušit
discard-title = Zahodit změny?
discard-message = Zadané údaje se ztratí.
discard = Zahodit
confirm = Potvrdit
retry = Zkusit znovu
delete = Smazat
back = Zpět
language = Jazyk
theme = Motiv
theme-light = Světlý
theme-dark = Tmavý
theme-system = Systémový
theme-hint-device = Uloženo jen v tomto zařízení.
theme-hint-system = Řídí se vzhledem tohoto zařízení.

### Navigation

nav-main = Hlavní navigace
nav-projects = Projekty
nav-charts = Statistiky
nav-settings = Nastavení
nav-personal = Osobní
nav-friends-requests = { $count ->
    [one] { $count } žádost
    [few] { $count } žádosti
    [many] { $count } žádosti
   *[other] { $count } žádostí
}
nav-friends-codes = { $count ->
    [one] { $count } kód ke kontrole
    [few] { $count } kódy ke kontrole
    [many] { $count } kódu ke kontrole
   *[other] { $count } kódů ke kontrole
}
settings-waiting = k dokončení
dock-notice-title = Dolní lišta se mění
dock-notice-personal = Karta Osobní
dock-notice-friends = Karta Přátelé
dock-notice-charts = Nahoře na stránce Projekty a v každém projektu
dock-notice-settings = Vpravo nahoře na stránce Projekty

### Connectivity

offline-banner = Offline
offline-pending =
    { $count ->
        [one] { $count } čekající
        [few] { $count } čekající
        [many] { $count } čekajících
       *[other] { $count } čekajících
    }

sync-conflict-edit = Konflikt: úprava „{ $name }“ selhala (položka smazána). Přeskočeno.
sync-conflict-other = Konflikt: operace s „{ $name }“ selhala (položka smazána). Přeskočeno.
sync-error = Chyba synchronizace: { $reason }
sync-held = Změnu „{ $name }“ se nepodařilo odeslat. Zůstává v tomto zařízení.
sync-held-unnamed = Jednu změnu se nepodařilo odeslat. Zůstává v tomto zařízení.
sync-storage-full = Úložiště tohoto zařízení je plné: synchronizace se zastavila. Tvoje změny zůstávají tady a odešlou se později.
queue-not-saved = Tuto změnu se v tomto zařízení nepodařilo uložit. Nic se nezměnilo.
unsent-title = Neodeslané změny
unsent-row-hint = Tyto změny teď z tohoto zařízení nelze odeslat. Zůstanou tady, dokud je nepůjde odeslat, nebo dokud je nezahodíš.
unsent-body = Klepnutím na změnu ji zahodíš.
unsent-body-choice = Klepnutím na změnu ji zobrazíš nebo zahodíš.
unsent-unnamed = Změna bez názvu
unsent-discard-title = Zahodit tuto změnu?
unsent-discard-message = Bude smazána z tohoto zařízení a nikdy se neodešle.
unsent-discard-failed = Tuto změnu se nepodařilo zahodit: úložiště tohoto zařízení je plné.
choice-toast = Tvou změnu „{ $name }“ se nepodařilo odeslat: čeká na tvou volbu.
choice-toast-unnamed = Jednu změnu se nepodařilo odeslat: čeká na tvou volbu.
choice-badge = Čeká na volbu
choice-unsent-waiting = Čeká na tvou volbu
choice-unsent-discard-only = Lze jen zahodit
choice-kind-edit = Úprava výdaje
choice-kind-delete = Smazání výdaje
choice-kind-add = Nový výdaj
choice-kind-project = Úprava projektu
choice-conflict-title = Co si chceš ponechat?
choice-conflict-body = Totéž se v projektu změnilo dřív, než se tvou změnu podařilo odeslat. U každé části vyber, co si ponecháš. Do té doby tvoje změna zůstává v tomto zařízení.
choice-part-money = Částka a rozdělení
choice-part-project = Název a popis
choice-part-newer = Tuto část tu nejde zobrazit. Pro výběr aktualizuj aplikaci.
choice-theirs = Teď v projektu
choice-theirs-by = Autor změny: { $name }
choice-mine = Tvoje změna
choice-keep-mine = Ponechat moji
choice-keep-theirs = Ponechat to z projektu
choice-keep-theirs-hint = Tvoje změna v této části se zahodí.
choice-pick-each = U každé části vyber, co si ponecháš.
choice-apply = Použít moje volby
choice-discard-mine = Zahodit moji změnu
choice-changed-again = Tento výdaj se v projektu od tvé volby znovu změnil. Vyber znovu.
choice-gone-title = Tento výdaj byl smazán
choice-gone-body = Byl smazán dřív, než se tvou změnu podařilo odeslat, a smazaný zůstane. Pokud ho ještě potřebuješ, zkopíruj zadané údaje nebo přidej nový výdaj.
choice-gone-new-title = Tento výdaj se nepodařilo přidat
choice-gone-new-body = Projekt byl smazán, nebo už do něj nepatříš. Pokud výdaj ještě potřebuješ, zkopíruj zadané údaje.
choice-gone-project-title = Tento projekt byl smazán
choice-gone-project-body = Byl smazán dřív, než se tvou změnu podařilo odeslat, a smazaný zůstane. Tady je projekt tak, jak ho vidělo toto zařízení, s tvou změnou.
choice-entered = Zadané údaje
choice-copy-all = Zkopírovat vše
choice-copy-value = Zkopírovat tuto hodnotu
choice-discard = Zahodit tuto změnu
choice-remove-title = Tento výdaj byl změněn
choice-remove-body = V projektu se změnil dřív, než se tvoje smazání podařilo odeslat. Tady je výdaj tak, jak vypadá teď.
choice-remove-keep = Ponechat výdaj
choice-remove-anyway = Přesto smazat
choice-remove-confirm-title = Smazat tento výdaj?
choice-remove-confirm-body = Toto smazání čeká na tvoje potvrzení. Tady je výdaj tak, jak vypadá teď.
choice-move-body = V projektu se změnil dřív, než se tvoje přesunutí podařilo odeslat. Nic se nepřesunulo. Tady je výdaj tak, jak vypadá teď. Pokud ho přesto přesuneš, tahle změna se ztratí.
choice-move-cancel = Zrušit přesun
choice-move-anyway = Přesto přesunout
choice-moved-body = Zkopíroval se do „{ $project }“ a pak se tady změnil dřív, než se ho podařilo z tohoto projektu odebrat. Zatím je v obou projektech. Tady je ten z tohoto projektu tak, jak vypadá teď. Pokud ho přesto přesuneš, tahle změna se ztratí.
choice-part-status = Stav
choice-on-device = V tomto zařízení
choice-on-device-body = Tato změna čeká na tvoje potvrzení. U každé části vyber, co si ponecháš. Do té doby tvoje změna zůstává v tomto zařízení.
choice-unreadable-expense = Tento výdaj teď nejde ověřit. Zkus to znovu, až budeš online.
choice-unreadable-project = Tento projekt teď nejde ověřit. Zkus to znovu, až budeš online.
choice-nothing-left = Už nebylo co zahodit: tato změna už byla odeslána nebo zahozena.

### Errors

error-network = Server je nedostupný. Zkontroluj připojení k internetu.
error-rate-limited = Server je přetížený. Zkus to znovu za chvíli.
error-generic = Něco se pokazilo. Zkus to znovu.

error-invalid-email = Tato e-mailová adresa není platná.
error-invalid-password = Toto heslo není platné.
error-password-too-short = Heslo musí mít alespoň 12 znaků.
error-client-outdated = Tato verze aplikace je zastaralá. Pro přihlášení ji aktualizuj.
error-invalid-link = Tento odkaz není platný.
error-batch-too-large = Příliš mnoho položek najednou.
error-payers-required = Vyber alespoň jednoho plátce.
error-debtors-required = Vyber alespoň jednu osobu, která dluží.
error-duplicate-participant = Účastník se na stejné straně objevuje dvakrát.
error-participant-not-in-project = Tento účastník není součástí projektu.
error-too-many-participants = Příliš mnoho účastníků na jeden výdaj.
error-invalid-credentials = Nesprávný e-mail nebo heslo.
error-unauthenticated = Pro tuto akci se přihlas.
error-email-not-verified = Tvoje e-mailová adresa ještě není ověřená.
error-project-not-found = Tento projekt už neexistuje.
error-expense-not-found = Tento výdaj už neexistuje.
error-storage-full = Úložiště je plné: klíč tohoto projektu se na tomto zařízení nepodařilo uložit. Uschovej si odkaz ke sdílení.
error-user-not-found = Tento účastník už neexistuje.
error-tricount-not-found = Tricount nenalezen, nebo jeho API vrátilo chybu.
error-too-many-members = Tento projekt dosáhl limitu členů.
error-identity-taken = Tohoto účastníka si už nárokoval jiný účet.
error-claim-proof-invalid = Toto zařízení nemá klíč projektu, takže si nemůže nárokovat účastníka. Otevři znovu odkaz pro sdílení.
error-user-has-payments = Tento účastník má v projektu výdaje a nelze ho odebrat.
error-resend-cooldown = Před vyžádáním dalšího e-mailu počkej 60 sekund.
error-self-friend-request = Nemůžeš si přidat sám sebe jako přítele.
error-not-a-friend = Pozvat můžeš jen lidi ze svého seznamu přátel.
error-friend-has-no-key = Tento přítel ještě neotevřel nejnovější verzi aplikace. Požádej ho, ať se jednou přihlásí, a zkus to znovu.
error-friend-request-not-found = Tato žádost o přátelství už neexistuje.
error-invitation-not-found = Tato pozvánka už neexistuje.
error-too-many-friend-requests = Příliš mnoho žádostí o přátelství. Zkus to zítra.
error-too-many-invitations = Příliš mnoho čekajících pozvánek.
error-invalid-kdf-salt = Nastavení šifrování není platné. Aktualizuj aplikaci a zkus to znovu.
error-mixed-project-batch = Tito účastníci nejsou všichni ve stejném projektu.
error-invalid-payload = Tato verze aplikace odeslala data, která server nepřijímá. Aktualizuj ji a zkus to znovu.
error-invalid-public-key = Tvůj šifrovací klíč není platný. Aktualizuj aplikaci a zkus to znovu.
error-display-name-stale = Tvoje jméno bylo změněno na jiném zařízení. Zkus to znovu.
error-payment-methods-stale = Tvoje platební údaje byly změněny na jiném zařízení. Načti znovu a zkus to.

### Auth

field-email = E-mail
field-email-placeholder = ty@priklad.cz
field-password = Heslo
field-name = Jméno
field-name-placeholder = Jana Nováková

login-title = Přihlásit se
login-submit = Přihlásit se
login-submitting = Přihlašování…
login-password-placeholder = Tvoje heslo
login-no-account = Ještě nemáš účet?
login-unverified = Tvoje e-mailová adresa ještě není ověřená. Zkontroluj schránku, nebo si nech odkaz poslat znovu.
login-maybe-unverified = Nový účet? Nejdřív ověř svou adresu odkazem, který jsme ti poslali, nebo si ho pošli znovu.
login-resend = Poslat ověřovací odkaz znovu
login-resending = Odesílání…
login-resend-sent = E-mail odeslán - zkontroluj schránku.

register-submit = Vytvořit účet
register-submitting = Vytváření…
register-have-account = Už máš účet?
register-password-placeholder = Alespoň 12 znaků
register-password-warning = Heslo si zapiš: nikdy ho nevidíme a nemůžeme ti ho vrátit.
register-check-email-title = Zkontroluj e-mail
register-email-sent = E-mail odeslán
register-email-sent-hint = Pro aktivaci účtu klikni na odkaz ve schránce.
register-not-received-prefix = Nepřišel? Zkontroluj spam, nebo se
register-sign-in-link = přihlas
register-not-received-suffix = a nech si odkaz poslat znovu.
register-terms-prefix = Vytvořením účtu přijímáš naše
register-terms-link = podmínky použití
register-terms-and = a naše
register-privacy-link = zásady ochrany soukromí
register-invited-title = Čeká na tebe žádost o sdílení
register-invited-body = Vytvoř si účet s adresou, na kterou přišla pozvánka: žádost se tam zobrazí.
register-email-from-link = Vyplněno z odkazu: zkontroluj, že je to tvoje adresa.
register-perks-title = S účtem
register-perk-friends = Přátelé tě přidají podle tvé adresy
register-perk-payment = Sdílej své platební údaje jedním klepnutím
register-continue-without = Pokračovat bez účtu
register-continue-without-hint = Žádost počká 30 dní: účet s touto adresou si vytvoř, kdykoli budeš chtít.

settings-title = Nastavení
settings-preferences = Předvolby
settings-preferences-local = Uloženo na tomto zařízení.
settings-preferences-synced = Synchronizováno s tvým účtem, šifrováno.
settings-anonymous-title = Nejsi přihlášen
settings-upsell-title = Tvoje projekty na každém zařízení
settings-upsell-free = Zdarma

account-logout = Odhlásit se
account-logging-out = Odhlašování…
account-delete-title = Smazat můj účet
account-delete-confirm-title = Smazat účet
account-delete-confirm-message = Tvůj účet, relace a seznam projektů budou trvale smazány. Bez hesla se pro tebe šifrovaná data sdíleného projektu stanou nečitelnými - to nelze vrátit zpět.
erase-device-title = Vymazat toto zařízení?
erase-device-body = Projekty, jejich klíče a mezipaměť na tomto zařízení budou smazány a potom bude relace ukončena. Tvoje projekty zůstávají na tvém účtu: přihlas se znovu a získáš je zpět.
erase-device-checking = Ověřuji, že tvoje projekty jsou na tvém účtu…
erase-device-pending = Změny čekající na odeslání: { $count }. Připoj se znovu k internetu a zkus to znovu.
erase-device-pending-unsent = Změny, které nejde odeslat: { $count }. Zahoď je v části „Neodeslané změny“ a zkus to znovu.
erase-device-unreachable = Nepodařilo se ověřit, že tvoje projekty jsou na tvém účtu. Zkontroluj připojení a zkus to znovu.
erase-device-at-risk = Tyto projekty nejsou na tvém účtu a budou ztraceny. Pokud si je chceš ponechat, zruš to a nejdřív zkopíruj jejich odkaz:
erase-device-unconfirmed = Projekt vytvořený na tomto zařízení server nepotvrdil. Pokud existuje, jeho klíč má jen toto zařízení a vymazáním ho nenávratně ztratíš.
erase-device-unconfirmed-other-account = Byl vytvořen pod jiným účtem: pokud si ho chceš ponechat, nejdřív se přihlas tímto účtem.
erase-device-unfinished = Zabezpečení není dokončeno: po vymazání ho toto zařízení už nedokončí.
erase-device-confirm = Vymazat a odhlásit
erase-device-confirm-anyway = Přesto vymazat
erase-device-erasing = Mazání…

settings-payment-methods = Platební údaje
payment-method-kind = Způsob
payment-method-kind-other = Jiný
payment-method-label = Název
payment-method-label-placeholder = Hlavní účet
payment-method-value = Údaje
payment-method-value-placeholder = IBAN, telefonní číslo, uživatelské jméno…
payment-method-add = Přidat
payment-method-deleted = Platební metoda smazána.
payment-method-value-required = Vyplň údaje každé platební metody, nebo ji odeber.
payment-method-label-required = Pojmenuj svou vlastní metodu.
payment-method-too-long = To je příliš dlouhé - zkrať to.
payment-method-invalid-characters = Odstraň zalomení řádků nebo neviditelné znaky.
payment-method-limit = Můžeš uložit až { $max } platebních metod.
payment-methods-saved = Platební údaje uloženy.
payment-methods-offline = Pro uložení platebních údajů musíš být online.
payment-methods-stale = Tvoje platební údaje byly změněny na jiném zařízení. Byly znovu načteny - zkus to prosím znovu.
payment-methods-key-missing = Pro správu platebních údajů se znovu přihlas.
payment-method-copy = Kopírovat { $name }
payment-method-copied = Zkopírováno.
payment-method-copy-failed = Kopírování selhalo - označ text a zkopíruj ho ručně.

verify-email-checking = Ověřování e-mailové adresy…
verify-email-welcome = E-mail ověřen - vítej v Counted!
verify-email-request-waiting = E-mail ověřen. Čeká na tebe žádost o sdílení.
verify-email-back-to-login = Zpět na přihlášení
verify-email-intro = Zadej své heslo a potvrď, že tahle adresa je tvoje.
verify-email-submit = Ověřit moji adresu
verify-email-link-damaged = Tento odkaz vypadá neúplně. Otevři ho znovu z e-mailu nebo ho celý zkopíruj do prohlížeče.
verify-email-link-dead = Tento odkaz už nefunguje. Možná vypršel (odkazy platí 24 hodin) nebo ho nahradila novější registrace. Otevři nejnovější e-mail nebo si níže nech poslat nový odkaz.
verify-email-new-link = Poslat nový odkaz

### Project status

project-archive = Archivovat
project-sheet-invite = Pozvat
project-sheet-recurring = Opakované
project-sheet-edit = Upravit projekt
project-sheet-close = Uzavřít projekt
project-sheet-archive = Archivovat projekt
project-sheet-reopen = Znovu otevřít projekt
project-sheet-unarchive = Obnovit projekt z archivu
project-sheet-leave = Opustit projekt

### Dates

date-long = { $day }. { $month } { $year }

month-1 = ledna
month-2 = února
month-3 = března
month-4 = dubna
month-5 = května
month-6 = června
month-7 = července
month-8 = srpna
month-9 = září
month-10 = října
month-11 = listopadu
month-12 = prosince

month-short-1 = led
month-short-2 = úno
month-short-3 = bře
month-short-4 = dub
month-short-5 = kvě
month-short-6 = čvn
month-short-7 = čvc
month-short-8 = srp
month-short-9 = zář
month-short-10 = říj
month-short-11 = lis
month-short-12 = pro

### Actions

add = Přidat
create = Vytvořit
creating = Vytváření…
edit = Upravit
duplicate = Duplikovat
leave = Opustit
close = Zavřít
paste = Vložit
join = Připojit se
import = Importovat
importing = Importování…
field-description = Popis
field-date = Datum
date-today = Dnes
date-yesterday = Včera
field-optional = Nepovinné

### Projects

projects-filter-active = Aktivní
projects-filter-all = Vše
projects-count-label = Projekty
projects-empty = Žádné projekty
projects-offline-banner = Offline data - pro obnovení se znovu připoj.
demo-banner = Ukázkový projekt - pouze pro čtení.
demo-start-own = Založit vlastní projekt
demo-badge = Demo
demo-bar = Tvoje změny zmizí po zavření této karty.
demo-leave = Začít naostro
demo-preparing = Připravujeme tvoje demo…
demo-failed = Demo se nepodařilo připravit.
demo-sign-in-blocked = Přihlášení je v demu vypnuté. Opusť ho, aby ses mohl přihlásit nebo vytvořit účet; tvoje vlastní projekty zůstanou nedotčené.
projects-no-local-data = Žádná místní data
projects-no-local-data-hint = Přihlas se a načti své projekty poprvé.
projects-add = Přidat projekt
projects-create = Vytvořit projekt
projects-personal-expense = Osobní výdaj
personal-expense-banner = Přidáno do Mých výdajů
personal-create-signup = Vytvořit účet
personal-default-name = Moje výdaje
personal-start-line = Zašifrované na tvých zařízeních.
personal-start-action = Vytvořit Moje výdaje
my-spending-prev-month = Předchozí měsíc
my-spending-next-month = Další měsíc
my-spending-spent = Utratil jsi
my-spending-groups = Skupiny
my-spending-income = Příjmy
my-spending-balance = Bilance měsíce
my-spending-unconverted = Podíly v jiné měně zůstávají stranou, dokud není znám kurz.
my-spending-empty = Tento měsíc nic
my-spending-empty-hint = Přidej výdaj pomocí +. Tvoje podíly ve skupinách se tu zobrazí automaticky.
my-spending-share-of = z { $amount }
my-spending-uncounted = nezapočteno
payer-you = ty
expense-received-by = přijal(a)
counted-switch = Započítat do Moje výdaje
counted-switch-on = Zapnuto: tvůj podíl se přičítá k Moje výdaje
counted-switch-off = Vypnuto: tvůj podíl se v Moje výdaje nezobrazuje
counted-groups = Započtené skupiny
counted-groups-intro = Tvůj podíl v těchto skupinách se přičítá k Moje výdaje a k rozpočtům.
counted-groups-converted = { $from }, převedeno na { $to }
counted-groups-encrypted = Tato volba je šifrována tvým účtem a následuje tě na tvých zařízeních.
counted-groups-empty = Na tomto zařízení zatím není žádná skupina.
counted-save-failed = Tuto volbu se nepodařilo uložit. Zkus to znovu.
budget-left = Zbývá { $amount }
budget-over = Překročeno o { $amount }
budget-empty = Žádný rozpočet
budget-define = Nastavit rozpočet
budget-sheet-title = Rozpočet
budget-average = Prům. poslední 3 měsíce: { $amount }
budget-month = Měsíční rozpočet
budget-per-day = asi { $amount } denně
budget-month-start = Měsíc začíná dnem
off-budget = Mimo rozpočet
off-budget-undo = Vrátit do rozpočtu
budget-rollover = Převést zbytek do dalšího měsíce
carry-spent = { $amount } započteno
month-day = { $day }. { $month }
budget-upcoming = Nadcházející
budget-by-category = Podle kategorie
budget-ceilings =
    { $count ->
        [0] Žádný strop
        [one] { $count } strop
        [few] { $count } stropy
        [many] { $count } stropu
       *[other] { $count } stropů
    }
my-spending-groups-read = Zahrnuto { $read } z { $total } skupin
budget-for = Rozpočet { $category }
budget-alert = Upozornit mě při 80 %
budget-alert-hint = Počítáno na tomto zařízení
budget-invalid = Neplatná částka pro { $category }.
budget-offline = Rozpočty lze uložit jen online. Připoj se a zkus to znovu.
budget-alert-near = { $category }: { $percent } % měsíčního rozpočtu
budget-alert-over = { $category }: měsíční rozpočet překročen
budget-total-near = { $percent } % měsíčního rozpočtu
budget-total-over = Měsíční rozpočet překročen
my-spending-search-summary =
    { $count ->
        [one] { $count } výsledek
        [few] { $count } výsledky
        [many] { $count } výsledku
       *[other] { $count } výsledků
    } · { $total } · osobní a skupiny, všechny měsíce
projects-join = Připojit se k projektu
projects-import-tricount = Importovat z Tricountu
project-actions = Akce projektu

status-ongoing = Probíhá
status-closed = Uzavřený
status-archived = Archivovaný

nav-help = Nápověda
nav-privacy = Zásady ochrany soukromí
nav-terms = Podmínky použití
nav-legal = Právní informace

leave-project-title = Opustit projekt?
leave-project-message = Ztratíš přístup z tohoto zařízení. Pokud nezůstane žádný člen, projekt a všechny jeho výdaje budou trvale smazány.
leave-project-unsent = Změny čekající na odeslání: { $count }. Opuštěním projektu se z tohoto zařízení smažou.

add-project-title = Nový projekt
add-project-name-label = Název projektu
add-project-name-placeholder = Můj výlet, Spolubydlení 2024…
add-project-participants = Účastníci
add-project-offline = Offline nelze projekt vytvořit. Znovu se připoj a zkus to znovu.
add-project-name-required = Projekt potřebuje název.
add-project-recovered = Dříve vytvořený projekt „{ $name }“ byl právě obnoven. Zkontroluj ho, než vytvoříš další.
project-still-confirming = Právě vytvořený projekt se ještě potvrzuje. Zkus to znovu za dvě minuty.

join-link-label = Odkaz pro sdílení
join-link-hint = Odkaz obsahuje dešifrovací klíč - zkopíruj ho celý.
join-invalid-link = Tento odkaz není platný. Vlož celý odkaz pro sdílení včetně části za #.
join-wrong-project = Tento odkaz patří jinému projektu.

import-tricount-link-label = Odkaz nebo klíč Tricount
import-tricount-key-required = Zadej odkaz nebo klíč Tricount.
import-tricount-unimportable = Nic nebylo importováno: tento Tricount má členy s účtem Tricount nebo částky, které nesedí (dotčené položky: { $count }).
projects-import = Importovat projekt
import-from-tricount = Z Tricountu
import-from-file = Ze souboru .json
import-paste = Vložit ze schránky
import-privacy = Čte se na tomto zařízení. Každý výdaj se před odesláním zašifruje: server ho nemůže přečíst.
import-no-file = Ještě nemáš soubor?
import-copy-prompt = Zkopírovat zadání pro AI asistenta
import-guide = Popis formátu (anglicky)
import-assistant-hint = Vlož zadání do konverzace a pak své výdaje. Asistent přečte všechno: jestli chceš, nahraď jména iniciálami.
import-prompt-copied = Zadání zkopírováno
import-check-title = Zkontrolovat import
import-new-project = { $currency } · nový projekt
import-export-copy = { $currency } · kopie exportu z Counted
import-participants = { $count ->
    [one] { $count } účastník
    [few] { $count } účastníci
    [many] { $count } účastníka
   *[other] { $count } účastníků
}
import-balances = Bilance po importu · { $count ->
    [one] { $count } účastník
    [few] { $count } účastníci
    [many] { $count } účastníka
   *[other] { $count } účastníků
}
import-see-all = Zobrazit další ({ $count })
import-count-expense = { $count ->
    [one] { $count } výdaj
    [few] { $count } výdaje
    [many] { $count } výdaje
   *[other] { $count } výdajů
}
import-count-transfer = { $count ->
    [one] { $count } převod
    [few] { $count } převody
    [many] { $count } převodu
   *[other] { $count } převodů
}
import-count-gain = { $count ->
    [one] { $count } příjem
    [few] { $count } příjmy
    [many] { $count } příjmu
   *[other] { $count } příjmů
}
import-no-entries = Žádné výdaje
import-period = Od { $from } do { $to }
import-converted = Převedeno z { $currencies }
import-inferred-categories = { $count ->
    [one] { $count } výdaj dostane kategorii podle svého názvu.
    [few] { $count } výdaje dostanou kategorii podle svého názvu.
    [many] { $count } výdaje dostane kategorii podle svého názvu.
   *[other] { $count } výdajů dostane kategorii podle svého názvu.
}
import-cents-adjusted = { $count ->
    [one] { $count } rozdělení bylo upraveno o cent.
    [few] { $count } rozdělení byla upravena o cent.
    [many] { $count } rozdělení bylo upraveno o cent.
   *[other] { $count } rozdělení bylo upraveno o cent.
}
import-legacy-negatives = { $count ->
    [one] { $count } položka si ponechává zápornou částku, jak ji zapsala starší verze Counted.
    [few] { $count } položky si ponechávají zápornou částku, jak je zapsala starší verze Counted.
    [many] { $count } položky si ponechává zápornou částku, jak je zapsala starší verze Counted.
   *[other] { $count } položek si ponechává zápornou částku, jak je zapsala starší verze Counted.
}
import-export-lost = Nepřenáší se: opakované výdaje (ty už vytvořené zůstanou), vlastní nebo přejmenované kategorie, emoji a rozpočty, kdo si přiřadil kterého účastníka, kdo přidal který výdaj. Server kopii nemůže přečíst, může jen odhadnout, že opakuje existující projekt.
import-removed-unknown = Tento export pochází ze starší verze: odebraní účastníci se vrátí jako účastníci.
import-compare = Porovnej to se svými vlastními záznamy. Counted kontroluje, že každý výdaj sedí, ale nemůže vědět, jestli nebyla nějaká částka špatně přečtena.
import-clear-clipboard = Po importu vymazat schránku
import-clear-clipboard-hint = Vymaže se jen zkopírovaná položka, ne historie klávesnice.
import-clipboard-not-cleared = Schránku se nepodařilo vymazat.
import-confirm = Importovat projekt
import-confirm-empty = Vytvořit projekt
import-sending-title = Importování
import-sent-count = Odeslané položky: { $sent } / { $total }
import-sending-hint = Výdaje se před odesláním zašifrují na tomto zařízení. Nech Counted otevřený až do konce.
import-failed-title = Import se nezdařil
import-failed-count = { $count ->
    [one] { $count } problém.
    [few] { $count } problémy.
    [many] { $count } problému.
   *[other] { $count } problémů.
} Nic nebylo vytvořeno. Oprav to a zkus to znovu.
import-entry = Položka { $number }
import-entry-named = Položka { $number } „{ $name }“
import-field-line = { $field }: { $message }
import-more-problems = a další { $count }
import-copy-problems = Zkopírovat problémy
import-copy-problems-hint = Pokud soubor napsal AI asistent, vlož je do stejné konverzace: bude vědět, jak ho opravit. Jinak je pošli tomu, kdo ti soubor dal.
import-problems-copied = Problémy zkopírovány
import-pick-again = Vybrat jiný soubor
import-paste-again = Vložit znovu
import-pick-file = Vybrat soubor
import-field-project = Projekt
import-field-participants = Účastníci
import-field-name = Název
import-field-date = Datum
import-field-amount = Částka
import-field-paid-by = Zaplatil(a)
import-field-split = Pro koho
import-field-type = Typ
import-field-currency = Měna
import-field-rate = Kurz
import-field-category = Kategorie
import-field-description = Poznámka
import-problem-unknown-field = neznámé pole „{ $key }“
import-problem-unknown-field-unnamed = název pole není součástí formátu
import-problem-missing-field = chybí pole „{ $key }“
import-problem-null-field = „{ $key }“ je null
import-problem-duplicate-key = „{ $key }“ je ve stejném objektu zapsáno dvakrát
import-problem-wrong-shape = tato hodnota má špatný typ
import-problem-shape-paid-by = musí být jméno nebo objekt jmen a částek
import-problem-shape-split = musí být seznam jmen, {"{"}"amounts": ...{"}"} nebo {"{"}"parts": ...{"}"}
import-problem-not-a-participant = „{ $name }“ není účastník
import-problem-appears-twice = „{ $name }“ se objevuje dvakrát
import-problem-twins = „{ $first }“ a „{ $second }“ se dají snadno splést
import-problem-hidden = obsahuje neviditelný znak ({ $char })
import-problem-too-many-marks = příliš mnoho diakritických znamének na jednom písmenu
import-problem-empty = pole je prázdné
import-problem-too-long = více než { $max } znaků
import-problem-not-positive = musí být kladné číslo
import-problem-amount-out-of-range = částka je mimo rozsah
import-problem-too-many-decimals = více než dvě desetinná místa
import-problem-bad-date = „{ $value }“ musí být ve tvaru RRRR-MM-DD
import-problem-date-out-of-range = { $value } je mimo rozsah
import-problem-sum-mismatch = součet ({ $total }) neodpovídá částce ({ $expected })
import-problem-bad-parts = podíly musí být kladná čísla
import-problem-transfer-needs-split = převod potřebuje „split“
import-problem-sends-and-receives = „{ $name }“ tento převod zároveň posílá i přijímá
import-problem-currency-needs-rate = „currency“ potřebuje „rate“
import-problem-same-currency = „{ $code }“ je měna projektu
import-problem-unknown-currency = neznámá měna „{ $code }“
import-problem-bad-rate = kurz musí být kladné číslo
import-problem-converted-out-of-range = převedená částka je mimo rozsah
import-problem-conversion-mismatch = částka neodpovídá původní částce vynásobené kurzem
import-problem-unknown-category = neznámá kategorie „{ $id }“
import-problem-unknown-type = neznámý typ „{ $value }“
import-problem-too-many-entries = příliš mnoho položek: { $count }, nejvýše 5000
import-problem-too-many-people = počet osob: { $count }, nejvýše 100
import-problem-no-people = žádní účastníci
import-problem-file-total = součet položek přesahuje 10 000 000 000 000
import-problem-row-unreadable = v exportu nešla přečíst: exportuj projekt znovu ze zařízení, kde se otevírá
import-refused-too-large = Soubor nebo zkopírovaný text je větší než 5 MB. Rozděl ho do dvou projektů.
import-refused-not-text = Tohle není text. Ulož ho znovu jako soubor .json.
import-refused-no-code = Schránka neobsahuje kód importu. Zkopíruj celou odpověď asistenta a pak klepni na „Vložit znovu“.
import-refused-prompt = Schránka obsahuje zadání, ne odpověď asistenta. Vlož zadání do konverzace se svým asistentem, přidej své výdaje, pak zkopíruj celou jeho odpověď a klepni na „Vložit znovu“.
import-refused-problem-list = Schránka obsahuje seznam problémů. Vlož ho do konverzace s asistentem a pak zkopíruj jeho opravenou odpověď.
import-refused-tricount = Schránka obsahuje odkaz na Tricount. Použij místo toho „Z Tricountu“.
import-refused-cut-off = Odpověď vypadá useknutá. Požádej asistenta o soubor .json místo textu.
import-refused-malformed = Text je chybný na řádku { $line }, ve sloupci { $column }. Často chybí čárka nebo uvozovka. Požádej asistenta o soubor znovu.
import-refused-too-complex = Text je příliš hluboko vnořený nebo příliš dlouhý na řádku { $line }, ve sloupci { $column }.
import-refused-not-counted = Toto není soubor importu Counted.
import-refused-newer-version = Tento soubor pochází z novější verze: aktualizuj Counted.
import-refused-unreadable = Soubor nešlo přečíst. Ulož ho znovu jako soubor .json.
import-clipboard-empty = Schránka neobsahuje text. Zkopíruj odpověď znovu. Heslo zkopírované ze správce hesel se nikdy nečte.
import-clipboard-denied = Counted nemůže přečíst schránku. Povol vkládání, až se objeví dotaz, nebo vyber soubor.
import-clipboard-denied-ios = Counted nemůže přečíst schránku. Povol to v Nastavení > Counted > Vložit z jiných aplikací, nebo vyber soubor.
import-clipboard-blocked-web = Counted nemůže přečíst schránku. Povol schránku v nastavení tohoto webu, nebo vyber soubor.
import-unfinished = Import není dokončený. Bilance bude neúplná, dokud neskončí.
import-resume = Pokračovat
import-resume-wrong-file = Tohle není soubor, kterým tento import začal. Vyber znovu stejný soubor nebo zkopíruj stejný text.
import-resume-tricount-changed = Tento Tricount se od začátku importu změnil. Opusť projekt a importuj ho znovu.
import-elsewhere = Import probíhá na jiném zařízení. Bilance bude neúplná, dokud neskončí. Otevři projekt znovu později.
import-finish-anyway = Přesto dokončit
import-finish-anyway-warning = Některé položky mohou chybět. Projekt ukáže bilanci toho, co bylo importováno.

### Expenses

save = Uložit
saving = Ukládání…
adding = Přidávání…
link-copied = Odkaz zkopírován
missing-encryption-key = Chybí šifrovací klíč.
missing-encryption-key-title = Chybí šifrovací klíč
missing-encryption-key-hint = Použitý odkaz neobsahuje klíč potřebný k dešifrování tohoto projektu. Použij úplný odkaz od toho, kdo projekt vytvořil.
project-locked-hint = Toto zařízení nemá klíč k tomuto projektu. Pro odemknutí otevři jeho odkaz pro sdílení.
expenses-unreadable = Některé položky nejdou na tomto zařízení přečíst a nejsou započítané do součtů. Pro jejich zobrazení aktualizuj aplikaci.
project-unlock = Odemknout
project-no-local-data-hint = Přihlas se a načti data tohoto projektu poprvé.
project-gone-title = Tento projekt už neexistuje
project-gone-hint = Byl smazán, když ho opustil poslední člen. Odkaz pro sdílení už nefunguje, ani když ho znovu otevřeš.

expense-add = Přidat výdaj
transfer-add = Přidat převod
expense-edit-title = Upravit výdaj
expense-category = Kategorie
expense-category-auto = Auto · { $emoji }
emoji-picker-label = Emoji
emoji-none = Bez emoji
expense-currency = Měna částky
amount-op-add = Plus
amount-op-subtract = Minus
amount-op-multiply = Krát
amount-op-divide = Děleno
amount-op-equals = Rovná se
amount-op-done = Hotovo
expense-rate = Směnný kurz (nepovinné)
expense-rate-hint = Nech prázdné pro použití kurzu Evropské komise (InforEuro) za { $month }: 1 { $from } = { $rate } { $to }.
expense-rate-invalid = Zadej směnný kurz větší než 0.
expense-rate-unavailable = Automatický kurz není k dispozici - zadej ho ručně.
expense-delete-title = Smazat výdaj
expense-delete-message = „{ $name }“ bude trvale smazán. To nelze vrátit zpět.
expense-inconsistent-amounts = Částky nesouhlasí
expenses-empty = Žádné výdaje
expenses-show-more = Zobrazit více (zbývá { $count })

expense-type-expense = Výdaj
expense-type-transfer = Převod
expense-type-gain = Příjem
expense-type-group = Typ
expense-paid-by = zaplatil(a)
expense-sent-by = poslal(a)

expense-name-required = Název je povinný.
expense-amount-not-positive = Částka musí být větší než 0.
expense-amount-unclear = Nejasná částka. Zkontroluj tu červenou.
expense-no-payer = Vyber alespoň jednoho plátce.
expense-no-debtor = Vyber alespoň jednu osobu, která dluží.
expense-invalid-date = Toto datum není platné.
expense-payers-mismatch = Součet plátců je { $sum }, což neodpovídá částce výdaje ({ $total }).
expense-debtors-mismatch = Součet dlužníků je { $sum }, což neodpovídá částce výdaje ({ $total }).

participants-none = Nikdo
participants-everyone = Všichni ({ $count })
participants-some = { $count } z { $total }
participants-select-all = Vybrat vše
participants-by-shares = Podle podílů
split-amounts = Částky
participants-remaining = Zbývá { $amount }
participants-over-by = O { $amount } navíc
participants-who-paid = Kdo platil?
participants-who-received = Kdo přijal?
participants-who-transfers = Kdo převádí?
participants-who-receives = Kdo přijímá?
participants-for-whom = Pro koho?

stats-total-expenses = Celkové výdaje
stats-my-expenses = Moje výdaje

tab-expenses = Výdaje
tab-balance = Bilance
tab-reimbursements = Vyrovnání
balance-gets-back = Dostane zpět
balance-owes = Dluží
balance-settled = Vyrovnáno
reimbursements-empty-title = Vše vyrovnáno!
reimbursements-empty-hint = Návrhy na vyrovnání se zde objeví, když účty nesedí
reimbursement-owes = { $debtor } dluží { $creditor }
reimbursement-record = Vyrovnat
settlement-recorded = Vyrovnání zaznamenáno.
reimbursement-pay-with = Zaplatit
reimbursement-pay-shared-by-title = Sdílí { $name }
reimbursement-pay-check-recipient = Před odesláním zkontroluj jméno příjemce, které zobrazuje tvoje aplikace.
reimbursement-pay-title = Zaplatit { $name }
reimbursements-mine-title = Dlužíš
reimbursements-others-title = Ostatní vyrovnání
copy = Kopírovat

user-selection-title = Který účastník jsi ty?
user-selection-hint = Vyber své jméno ze seznamu.
user-selection-required = Vyber prosím účastníka.
identity-claimed = Propojeno s účtem
identity-claimed-by = Účet { $name }
identity-taken-repick = Účastníka, kterého jsi používal, si nárokoval jiný účet. Vyber si prosím jiného.
participant-gone-repick = Účastník, kterého jsi používal, byl z projektu odebrán. Vyber si prosím jiného.

edit-project-title = Upravit projekt
edit-project-new-badge = nový
edit-project-deferred-new-members = přidání nových členů
edit-project-deferred-removals = odebrání členů
edit-project-offline-deferred = Offline: { $items } se použije po opětovném připojení.

export-failed = Export selhal: { $reason }

history-expense-added = Výdaj přidán: { $name }
history-expense-edited = Výdaj upraven: { $name }
history-expense-deleted = Výdaj smazán: { $name }
move-expense = Přesunout do projektu
move-expense-title = Přesunout do…
move-current = Aktuální
move-converted = { $currency }, přepočteno kurzem měsíce
move-note-personal = V dalším kroku zvolíš, kdo platil a za koho. Výdaj opustí Moje výdaje.
move-note-group = Výdaj opustí { $project } pro všechny členy a bilance skupiny se přepočítá. V dalším kroku zvolíš, kdo platil a za koho.
move-banner = Z { $from } do { $to }
move-submit = Přesunout
move-done = Výdaj přesunut do { $project }
history-expense-moved = Výdaj přesunut do jiného projektu: { $name }
personal-badge = Osobní
move-members =
    { $count ->
        [one] { $count } člen
        [few] { $count } členové
        [many] { $count } člena
       *[other] { $count } členů
    }
history-project-edited = Projekt upraven: { $name }
history-name-changed = Název: „{ $from }“ → „{ $to }“
history-description-added = Popis přidán: „{ $value }“
history-description-removed = Popis odebrán: „{ $value }“
history-description-changed = Popis: „{ $from }“ → „{ $to }“

### Sweep

field-amount = Částka
expense-name-placeholder = Restaurace, nákup…
name-suggestions = Návrhy
expense-actions = Akce výdaje
expense-your-share = Tvůj podíl
expense-your-share-value = Tvůj podíl: { $amount } { $currency }
expense-share-percent = { $percent } %
expense-added-by = Přidáno: { $name }, { $date }
expense-inconsistent-detail = Částky nesouhlasí: zaplaceno { $paid }, dluženo { $owed }, u výdaje { $total }. Uprav výdaj a oprav to.
missing-access-key = Chybí přístupový klíč. Otevři tento projekt přes jeho odkaz pro sdílení.
filter-all = Vše
filter-my-payments = Moje platby
filter-my-debts = Co dlužím
expense-filter-group = Filtr
expenses-search = Hledat výdaje
expenses-no-match = Žádný výdaj neodpovídá.
expenses-search-open = Hledat
expenses-search-clear = Vymazat hledání
expenses-search-summary =
    { $count ->
        [one] { $count } výsledek
        [few] { $count } výsledky
        [many] { $count } výsledku
       *[other] { $count } výsledků
    } · { $total } · všechny měsíce
participants-shares-for = Podíly pro { $name }
participants-amount-for = Částka pro { $name }
participants-unfix = Odemknout částku pro { $name }
reimbursement-add = Přidat vyrovnání
project-forget = Odebrat z mého seznamu
project-history-title = Historie
history-kind-add = Přidáno
history-kind-delete = Smazáno
history-kind-edit = Upraveno
export = Exportovat
export-json = Exportovat JSON
export-csv = Exportovat CSV
share-link = Sdílet
copy-link = Kopírovat odkaz
in-app-browser = Pokračuj ve svém prohlížeči: tato aplikace může projekt ztratit.
copy-link-failed = Odkaz se nepodařilo zkopírovat
open-in-app = Otevřít v aplikaci
not-found-title = Stránka nenalezena
not-found-back = Zpět na projekty

### Charts

charts-period = Období
period-all = Vše
period-month = Měsíc
period-3months = 3 měs.
period-year = Rok
period-custom = Vlastní
charts-tab-categories = Kategorie
charts-tab-trends = Trendy
charts-total-spent = Celkem utraceno
charts-avg-per-person = Prům. na osobu
charts-expense-count =
    { $count ->
        [one] { $count } výdaj
        [few] { $count } výdaje
        [many] { $count } výdaje
       *[other] { $count } výdajů
    }
charts-nothing-to-show = Není co zobrazit
charts-my-share-skipped =
    { $count ->
        [one] 1 projekt se nepočítá - nebyl vybrán účastník, nebo se nepodařilo načíst jeho data.
        [few] { $count } projekty se nepočítají - nebyl vybrán účastník, nebo se nepodařilo načíst jejich data.
        [many] { $count } projektu se nepočítá - nebyl vybrán účastník, nebo se nepodařilo načíst jejich data.
       *[other] { $count } projektů se nepočítá - nebyl vybrán účastník, nebo se nepodařilo načíst jejich data.
    }

### Categories

category-food = Jídlo
category-transport = Doprava
category-accommodation = Ubytování
category-leisure = Volný čas
category-shopping = Nákupy
category-services = Služby
category-parties-gifts = Oslavy a dárky
category-other = Ostatní
categories-manage = Spravovat kategorie
categories-title = Kategorie
categories-yours = Tvoje kategorie
categories-builtin = Výchozí
categories-add = Přidat kategorii
categories-in-parent = v kategorii { $parent }
categories-renamed-from = přejmenována · původně { $name }
categories-hidden-hint = skryta · její výdaje jdou do kategorie { $other }
categories-always-shown = vždy zobrazena
categories-hidden = Skrytá
categories-new = Nová kategorie
categories-edit = Upravit kategorii
categories-parent = Počítá se do kategorie
categories-parent-hint = Ve statistikách všech tvých projektů se { $name } počítá do kategorie { $parent }.
categories-create = Vytvořit
categories-hide = Skrýt tuto kategorii
categories-hide-hint = Její výdaje se všem členům zobrazí v kategorii { $other }.
categories-delete-title = Smazat „{ $name }“?
categories-delete-body = Dotčené výdaje ({ $count }) se vrátí do kategorie { $parent }. Žádný výdaj se nesmaže.
categories-delete-body-unknown = Její výdaje se vrátí do kategorie { $parent }. Žádný výdaj se nesmaže.
categories-delete-warning = Kategorie zmizí všem členům projektu.
categories-summary-created = Vytvořené: { $count }
categories-summary-renamed = Přejmenované: { $count }
categories-summary-hidden = Skryté: { $count }
categories-summary-default = Žádné vlastní kategorie
categories-offline = Kategorie lze spravovat jen online. Připoj se a zkus to znovu.
categories-error-too-many = Projekt má nejvýše 20 vlastních kategorií.
categories-error-full = Tento projekt dosáhl limitu kategorií.
categories-error-name = Pojmenuj kategorii.
categories-error-missing = Tato kategorie se mezitím změnila. Zavři a zkus to znovu.
history-category-created = Kategorie vytvořena: { $name }
history-category-edited = Kategorie upravena: { $name }
history-category-deleted = Kategorie smazána: { $name }
default-shares-title = Výchozí rozdělení
default-shares-caption = Výchozí podíly při přidání výdaje
default-shares-less = O jeden podíl méně pro { $name }
default-shares-more = O jeden podíl více pro { $name }
default-shares-count =
    { $count ->
        [one] { $count } podíl
        [few] { $count } podíly
        [many] { $count } podílu
       *[other] { $count } podílů
    }
charts-project = Projekt
charts-all-projects = Všechny projekty
charts-date-from = Od
charts-date-to = Do
charts-total = Celkem
charts-tab-people = Lidé
charts-tab-projects = Projekty
charts-scope = Čí výdaje
charts-scope-group = Skupina
charts-scope-me = Já
charts-currency = Měna
charts-my-share = Můj podíl
charts-share-of-total = { $pct } % z { $total }
charts-i-paid = Zaplatil jsem
charts-paid-more = O { $amount } víc než můj podíl
charts-paid-less = O { $amount } méně než můj podíl
charts-paid-even = Přesně můj podíl
charts-part-title = Tvůj podíl v každé kategorii
charts-part-desc = Šedě je, co utratila skupina, barevně, co jsi spotřeboval ty.
charts-breakdown-title = Rozdělení podle kategorií
charts-breakdown-desc = Klepni na výseč nebo řádek a uvidíš výdaje.
charts-of-total = { $amount } z { $total }
charts-show-all = Zobrazit vše ({ $count })
charts-show-less = Zobrazit méně
charts-spend-title = Výdaje v čase
charts-group-by = Seskupit podle
bucket-day = Den
bucket-week = Týden
bucket-month = Měsíc
charts-avg = prům.
charts-cat-title-day = { $category }, den po dni
charts-cat-title-week = { $category }, týden po týdnu
charts-cat-title-month = { $category }, měsíc po měsíci
charts-cat-desc = Vyber kategorii a sleduj ji v čase.
charts-running-title = Průběžný součet
charts-running-desc = Od { $date }.
charts-avg-per-day = { $amount } / den v průměru
charts-avg-per-week = { $amount } / týden v průměru
charts-avg-per-month = { $amount } / měsíc v průměru
charts-people-title = Kdo táhl skupinu
charts-people-desc = Co kdo zaplatil, vedle toho, co spotřeboval.
charts-paid = Zaplaceno
charts-fair-share = Férový podíl
charts-you = (ty)
charts-net-more = zaplatil víc
charts-net-less = zaplatil méně
charts-balance-title = Tvůj zůstatek v čase
charts-balance-desc = Nad čarou ti skupina dluží. Pod ní dlužíš ty skupině.
charts-owed = Dluží ti
charts-owe = Dlužíš
charts-projects-title = Tvůj podíl podle projektu
charts-projects-desc = Součty se vedou po měnách.
history-empty = Žádné události
history-by = { $name }
not-found-hint = Tato stránka neexistuje, nebo se přesunula.
payers-title-paid-by = Zaplatil(a)
payers-title-sender = Odesílatel
payers-title-received-by = Přijal(a)
gain-rule-notice = Nově ten, kdo obdrží příjem, dluží ostatním jejich podíl. Zůstatky v této skupině se změnily a vyrovnaná skupina může znovu ukazovat dluhy: vyrovnej je převodem.
gain-rule-notice-dismiss = Rozumím
debtors-title-debtors = Dluží
debtors-title-recipients = Příjemci
debtors-title-beneficiaries = Příjemci
debtors-title-for = Pro
debtors-title-recipient = Příjemce
expense-split-between = rozděleno mezi { $count }
expense-people =
    { $count ->
        [one] { $count } osoba
        [few] { $count } osoby
        [many] { $count } osoby
       *[other] { $count } osob
    }

### Welcome

welcome-title = Do tvých účtů nikomu nic není.
welcome-subtitle = Děl se o výdaje s přáteli.
welcome-note = Zdarma. Bez účtu. Bez reklam.
welcome-link-title = Jeden odkaz a všichni se zapojí.
welcome-link-body = Nikdo si nemusí zakládat účet.
welcome-link-account = Účet? Nikdy není povinný. Slouží k nalezení tvých projektů na jiném zařízení, zvaní přátel z aplikace a sdílení tvých platebních údajů.
welcome-demo-project = Víkend v Lyonu
welcome-private-title = Nikdo nemůže číst tvoje vyúčtování. Ani my.
welcome-private-body = Jména, částky, projekty: vše se šifruje na tvém zařízení. Klíč máš jen ty.
welcome-private-names = Jména
welcome-private-amounts = Částky
welcome-private-projects = Projekty
welcome-scan-title = Vyfoť účtenku.
welcome-scan-body = Částka, datum a kategorie se vyplní samy. Vše probíhá v tvém telefonu. Fotka se neukládá.
welcome-eu-title = 100% evropské
welcome-no-ads = Žádné reklamy
welcome-no-trackers = Žádné sledování
welcome-step = Krok { $current } z { $total }
welcome-next = Další
welcome-skip = Přeskočit
welcome-start = Začít
welcome-how-it-works = Jak to přesně funguje?

### Help

help-intro = Častá otázka? Klepnutím rozbalíš odpověď.
help-create-project-q = Jak vytvořím projekt?
help-create-project-a = Na domovské obrazovce klepni na tlačítko + dole. Pojmenuj projekt, vyber měnu a je hotovo.
help-add-participants-q = Jak přidám účastníky?
help-add-participants-a = Otevři projekt a přidej účastníky ze seznamu členů. Každý účastník může za výdaj platit nebo ho dlužit.
help-share-project-q = Jak sdílím projekt?
help-share-project-a = Sdílej URL projektu (tu v adresním řádku). Kdokoli s odkazem může projekt prohlížet a upravovat.
help-add-expense-q = Jak přidám výdaj?
help-add-expense-a = V projektu klepni na +, zadej částku, urči, kdo platil a mezi koho výdaj rozdělit. Můžeš také zvolit jiné datum než dnešní.
help-types-q = Jaký je rozdíl mezi výdajem, převodem a příjmem?
help-types-expense = - nákup jedné osoby rozdělený mezi několik.
help-types-transfer = - vrácení peněz od jedné osoby druhé, bez rozdělení.
help-types-gain = - přijaté peníze (vratka, dar), které patří více osobám: kdo je přijal, dluží ostatním jejich podíl.
help-gain-filter-q = Kde najdu příjem ve filtrech?
help-gain-filter-a = Příjem, který jsi přijal(a), je v „Co dlužím“: dlužíš ostatním jejich podíl. Příjem, na kterém máš podíl, je v „Moje platby“.
help-past-date-q = Mohu výdaj datovat do minulosti?
help-past-date-a = Ano, pole data je libovolné. Čas vytvoření záznamu se ukládá zvlášť.
help-who-owes-q = Jak Counted zjistí, kdo co dluží?
help-who-owes-a = Counted spočítá čistou bilanci každého účastníka (co zaplatil minus co dluží) a pak navrhne nejkratší sérii převodů, která všechny vyrovná.
help-minimal-transfers-q = Proč je počet navržených převodů minimální?
help-minimal-transfers-a = Algoritmus nejprve spáruje bilance, které se přesně vyruší, a pak projde zbytek od největšího věřitele k největšímu dlužníkovi. Výsledek: méně převodů k úplnému vyrovnání.
help-import-tricount-q = Jak importuji projekt z Tricountu?
help-import-tricount-a = Na domovské obrazovce klepni na tlačítko „+“ dole a pak
help-import-tricount-b = Vlož odkaz pro sdílení Tricountu, který chceš importovat.
help-import-json-q = Jak importuji výdaje z jiné aplikace nebo tabulky?
help-import-json-a = Counted čte soubor JSON ve svém formátu importu a AI asistent ho dokáže napsat téměř z čehokoli. Klepni na „+“, pak na „Importovat projekt“ a „Zkopírovat zadání pro AI asistenta“, nebo vyber soubor, který už máš.
help-encryption-q = Jsou moje data šifrovaná?
help-encryption-a = Ano. Counted kombinuje dvě záruky:
help-encryption-e2ee-term = End-to-end šifrování
help-encryption-e2ee-def = - vše mezi tebou a serverem cestuje šifrovaně.
help-encryption-zero-term = Nulový přístup
help-encryption-zero-def = - data šifruješ před odesláním a server ukládá jen šifrovaný text. Nemáme jak ho přečíst.
help-encryption-see = Podrobnosti najdeš v
help-forgot-password-q = Co se stane, když zapomenu heslo?
help-forgot-password-warning = Nikdo ho za tebe nemůže obnovit.
help-forgot-password-a = Tvoje heslo chrání tvé šifrovací klíče a nikdy se k nám neposílá: nikdo - ani my - tvoje projekty za tebe nedešifruje. Uchovej ho v bezpečí, ideálně ve správci hesel.
help-forgot-password-recovery = S klíčem pro obnovení z Nastavení si zvolíš nové heslo a dostaneš všechno zpět. Bez klíče pro obnovení smaže zapomenuté heslo tvé předvolby, platební údaje a kódy přátel.
help-archive-delete-q = Jak projekt archivuji nebo smažu?
help-archive-delete-a = Na obrazovce projektu otevři menu a zvol
help-archive-delete-b = a projekt se skryje, ale zůstane zachován. Projekt je trvale smazán, jakmile ho opustí poslední člen.
help-delete-account-q = Jak smažu svůj účet?
help-delete-account-a = Otevři Nastavení a použij „Smazat můj účet“. Je to okamžité a nelze to vrátit zpět.
help-contact = Další otázka? Napiš nám na

# Receipt scanning (mobile only)
expense-scan = Naskenovat účtenku
scan-in-progress = Čtení účtenky…
scan-error-capture = Fotku se nepodařilo pořídit. Zkus to znovu, nebo zadej výdaj ručně.
scan-error-unreadable = Na účtence není nic čitelného. Zadej výdaj ručně.
scan-check-amount = Zkontroluj součet - nebyl zřetelně vytištěn.
scan-take-photo = Vyfotit
scan-choose-photo = Vybrat fotku
expense-converted-from = Zaplaceno { $amount } { $from } · 1 { $from } = { $rate } { $to }
project-currency = Měna
project-currency-locked = Měna se nastavuje při vytvoření projektu.
currency-search = Hledat měnu

update-required-title = Vyžadována aktualizace
update-required-body = Tato verze Counted je příliš stará na komunikaci se serverem. Aktualizuj ji, abys mohl aplikaci dál používat.
update-required-button = Aktualizovat

notifications-label = Oznámení
notifications-title = Oznámení
notifications-empty = Nic nového
notifications-reminder = Dlužíš { $amount } v { $project }

friends-title = Přátelé
friends-signedout-title = Pozvi přátele bez odkazu
friends-add-title = Přidat přítele
friends-add-from-project = Přidat jako přítele
friends-status-friend = Přátelé
friends-status-sent = Odesláno
friends-request-sent = Žádost odeslána
friends-no-account-key = Pro správu přátel na tomto zařízení se znovu přihlas.
friends-incoming-title = Žádosti
friends-accept = Přijmout
friends-decline = Odmítnout
friends-list-title = Moji přátelé
friends-remove = Odebrat
friends-remove-confirm-title = Odebrat přítele
friends-remove-confirm-message = { $email } už nebude mezi tvými přáteli a ty mezi jeho. Kdokoli z vás může později poslat novou žádost.
friends-no-key = Zatím není připraveno
friends-key-mismatch = Server poslal pro tvůj účet veřejný klíč, který neodpovídá tvému soukromému klíči. Tvůj bezpečnostní kód je skrytý a pozvánky jsou na tomto zařízení vypnuté: někdo možná manipuluje se serverem.
keypair-mismatch = Klíče, které server poslal pro tvůj účet, neodpovídají těm na tomto zařízení. Pozvánky a změny klíče jsou tu vypnuté, dokud nebudou sedět: někdo možná manipuluje se serverem.
friends-outgoing-title = Odeslané
friends-notify = Dát vědět zprávou
friends-notify-message = Přecházím na Counted kvůli našim společným výdajům. Registrace zdarma na https://counted.fr s adresou { $email }: čeká tam moje žádost o přátelství.
friends-notify-copied = Zpráva zkopírována
friends-notify-copy-failed = Zprávu se nepodařilo zkopírovat
guests-hint-later = Později
invite-friends-title = Pozvat přátele
invite-friends-hint = Klíč projektu se na tomto zařízení šifruje pro každého přítele. Server ho nikdy nevidí.
invite-friends-empty = Zatím žádní přátelé k pozvání.
invite-friends-button = Pozvat
invite-sent = { $count ->
    [one] Pozvánka odeslána
    [few] Odeslány { $count } pozvánky
    [many] Odesláno { $count } pozvánky
   *[other] Odesláno { $count } pozvánek
}
invitation-badge = Pozvánka
invitation-to = Připojit se k „{ $name }“
invitation-to-unnamed = Připojit se k projektu
invitation-unreadable = Tuto pozvánku nelze na tomto zařízení otevřít
invitation-from = Od { $email }
invitation-accept = Připojit se
invitation-decline = Odmítnout

# Participants in the create and edit modals, and the "who are you?" picker - see
# docs/plans/friends.md §11.
participants-you-badge = Ty
participants-others = Další účastníci
participants-removed = Odebraní
participant-restore = Obnovit
participants-duplicate = „{ $name }“ už v seznamu je.
participants-input-label = Přidat přítele nebo napsat jméno
participants-input-placeholder = Přítel nebo jakékoli jméno
participants-suggest-friend = Přítel · připojí se jako „{ $name }“, dostane pozvánku
participants-suggest-not-ready = Přítel · zatím není připraven
participants-suggest-guest = Přidat „{ $text }“
participants-suggest-guest-sub = Host
participants-friends = Tvoji přátelé
participants-all-friends = Všichni přátelé
participants-invite-badge = Pozvat
participants-guest-badge = Host
participants-rename = Přejmenovat: { $name }
participants-remove = Odebrat: { $name }
participants-rename-label = Nové jméno
participants-rename-save = Uložit jméno
participants-rename-hint = Jméno, které v tomto projektu vidí všichni. Pozvánka stále půjde na { $email }.
participants-invited-badge = Pozván
participants-invited-sub = { $email } · zatím nepřijato
participants-invited-pending = Pozvánka zatím nepřijata
participants-unlinked = Nepropojeno s účtem
add-project-create-invite = Vytvořit a pozvat: { $count }
edit-project-save-invite = Uložit a pozvat: { $count }
edit-project-you-are = V tomto projektu jsi { $name }
edit-project-no-identity = Ještě jsi nevybral(a), kdo jsi
edit-project-switch = Změnit
edit-project-choose = Vybrat
invite-failed = Tyto pozvánky se nepodařilo odeslat: { $emails }
invite-waiting = Tito přátelé musí jednou otevřít Counted, než je bude možné pozvat: { $emails }
key-offer-title = Otevřít { $name }?
key-offer-body = Přišel ti nový přístup k tomuto projektu. Přijmi ho, pokud je od někoho, koho znáš.
key-offer-use = Otevřít
invite-again = Pozvat znovu
friend-picker-title = Přidat přátele
user-selection-invited-hint = { $email } tě pozval(a) do „{ $project }“.
user-selection-suggested = Navrženo
user-selection-suggested-sub = { $email } tě přidal(a) pod tímto jménem
user-selection-confirm-as = Jsem { $name }
user-selection-missing = Není tu tvoje jméno? Požádej účastníka, ať tě přidá v nastavení projektu.

## Opakované výdaje

repeat-label = Opakovat
repeat-none = Neopakuje se
repeat-weekly = Každý týden
repeat-biweekly = Každé 2 týdny
repeat-monthly = Každý měsíc
repeat-quarterly = Každé 3 měsíce
repeat-yearly = Každý rok
repeat-every-weeks = Každých { $count } týd.
repeat-every-months = Každých { $count } měs.
repeat-every-years = Každých { $count } let
repeat-custom = Vlastní…
repeat-every = Každých
repeat-unit-weeks = týd.
repeat-unit-months = měs.
repeat-unit-years = let
repeat-on-weekday = v den: { $weekday }
repeat-on-day = { $day }. den v měsíci
repeat-on-day-month = { $day }. { $month }
repeat-month-end = V kratších měsících připadne na poslední den.
repeat-ends = Konec
repeat-ends-never = Nikdy
repeat-ends-on = V datum
repeat-ends-after = Po
repeat-fewer = Méně
repeat-more = Více
repeat-last-on = poslední { $date }
repeat-variable = Částka se pokaždé mění
repeat-variable-hint = Každý se přidá s poslední částkou a označí „k potvrzení“.
repeat-done = Hotovo
repeat-no-end = Bez konce
repeat-until = Do { $date }
repeat-occurrences = Počet opakování: { $count }
repeat-offline = Vyžaduje připojení. Samotný výdaj lze přidat i tak.
repeat-foreign = Opakuje se jako { $amount } { $currency }, přepočteno jednou dnešním kurzem. Upozorníme tě, pokud se kurz změní o více než 5 %.
repeat-backfill = Začíná v minulosti. Výdaje přidané teď: { $count }.
add-and-repeat = Přidat a opakovat
weekday-1 = pondělí
weekday-2 = úterý
weekday-3 = středa
weekday-4 = čtvrtek
weekday-5 = pátek
weekday-6 = sobota
weekday-7 = neděle
recurring-title = Opakované výdaje
recurring-strip = Opakované výdaje: { $count }
recurring-next = Další: { $name }, { $date }
recurring-to-confirm = K potvrzení: { $count }
recurring-per-month = Měsíčně, cca
recurring-your-share = Tvůj podíl
recurring-active = Aktivní
recurring-paused = Pozastavené
recurring-finished = Ukončené
recurring-paid-by = platí { $name }
recurring-next-on = Další { $date }
recurring-progress = { $done } z { $total }
recurring-rate-badge = Kurz se změnil o { $percent } %
recurring-empty = Zatím se nic neopakuje. Při přidávání výdaje zvol „Opakovat“: nájem, předplatné, účty.
recurring-next-ones = Další termíny
recurring-added-so-far = Zatím přidáno
recurring-set-up-by = Vytvořil(a)
recurring-pause = Pozastavit
recurring-resume = Obnovit
recurring-stop = Ukončit opakování
recurring-stop-title = Ukončit „{ $name }“?
recurring-stop-message = Už se nebude opakovat. Již přidané výdaje zůstanou.
recurring-resume-title = Obnovit „{ $name }“?
recurring-resume-message = Další { $date }. Termíny zmeškané během pozastavení se nepřidají.
recurring-edit-title = Upravit opakovaný výdaj
recurring-edit-banner = Změny platí od { $date }. Již přidané výdaje zůstanou beze změny.
recurring-next-on-label = Další
recurring-next-too-early = Další datum musí být po posledním již přidaném výdaji.
recurring-use-stop = K ukončení použij „Ukončit opakování“ u opakovaného výdaje.
recurring-drift = Kurz { $currency } se od vytvoření změnil o { $percent } %. Každý se stále přidává jako { $amount } { $project_currency } (1 { $currency } = { $rate }). Dnešním kurzem by to bylo { $today_amount } { $project_currency }.
recurring-use-rate = Použít dnešní kurz
recurring-keep = Ponechat { $amount } { $currency }
recurring-added = Přidané opakované výdaje: { $count }
recurring-blocks-removal = { $name } zatím nelze odebrat: je součástí { $rules }. Odeber { $name } z nich nebo je ukonči a pak znovu ulož.
history-recurring-added = Přidáno automaticky: { $name } ({ $date })
history-recurring-created = Opakovaný výdaj vytvořen: { $name }
history-recurring-edited = Opakovaný výdaj upraven: { $name }
history-recurring-paused = Opakovaný výdaj pozastaven: { $name }
history-recurring-resumed = Opakovaný výdaj obnoven: { $name }
history-recurring-stopped = Opakovaný výdaj ukončen: { $name }
occurrence-recurring = Opakovaný výdaj
occurrence-auto = Přidáno automaticky z opakovaného výdaje.
occurrence-auto-next = Přidáno automaticky z opakovaného výdaje. Další { $date }.
occurrence-auto-stopped = Přidáno automaticky z opakovaného výdaje, který byl mezitím ukončen.
occurrence-manage = Spravovat
estimate-badge = K potvrzení
planned-badge = Plánováno
catch-up-add = Přidat: { $day }
evening-reminder-offer = Připomínka v { $time }?
evening-reminder-no = Ne, díky
evening-reminder-yes = Ano
evening-reminder-title = Večerní připomínka
evening-reminder-time = Čas připomínky
evening-reminder-text = Nějaký dnešní výdaj?
category-parts-title = Více kategorií
category-parts-single = Jen jedna
category-parts-add = Kategorie
category-parts-too-much = Kategorie dohromady dosahují celé částky nebo ji překračují.
category-parts-row =
    { $category } · { $count } { $count ->
        [few] kategorie
       *[other] kategorií
    }
wallets-title = Karty a účty
wallets-unspecified = Neuvedeno
wallets-groups = Skupiny
wallets-error-too-many = Nejvýše osm: nejdřív něco archivuj.
wallet-sheet-title = Karta nebo účet
wallet-deferred = Odložená splatnost
wallet-debit-day = Stržení dne
wallet-debit-on = Stržení { $day }. { $month }
wallet-paid-with = Zaplaceno přes
wallet-archive = Archivovat
wallets-offline = Správa karet a účtů vyžaduje připojení. Připoj se a zkus to znovu.
wallets-error-name = Pojmenuj to.
wallets-error-missing = Mezitím se to změnilo. Zavři a zkus to znovu.
history-wallet-added = Přidána karta nebo účet: { $name }
history-wallet-edited = Upravena karta nebo účet: { $name }
history-wallet-archived = Archivována karta nebo účet: { $name }
expense-pending = Čeká
estimate-title = Částka k potvrzení.
estimate-body = Přidáno s předchozí částkou. Zadej skutečnou, až ji budeš znát.
estimate-confirm = Potvrdit částku
apply-to = Použít na
apply-this-only = Jen tento výdaj
apply-and-next = Tento a další
apply-and-next-hint = Opakovaný výdaj se mění od { $date }
apply-rule-failed = Výdaj byl uložen, ale opakovaný výdaj se nezměnil.
occurrence-delete-message = „{ $name }“ z { $date } bude trvale smazán. Opakování pokračuje a toto datum se nevrátí.
occurrence-delete-one = Smazat jen tento
occurrence-delete-stop = Smazat a ukončit opakování
error-recurring-clock = Hodiny tohoto zařízení jdou napřed. Zkontroluj datum a čas.
error-recurring-not-found = Tento opakovaný výdaj už neexistuje.
error-recurring-stale = Někdo mezitím tento opakovaný výdaj změnil. Byl znovu načten: zkontroluj ho a ulož znovu.
error-too-many-recurring = Tento projekt už má 50 opakovaných výdajů. Ukonči jeden, který už nepotřebuješ, a přidej nový.
error-user-in-recurring = Tento účastník je součástí opakovaného výdaje. Nejdřív ho z něj odeber nebo výdaj ukonči.

home-owed-to-you = Dluží ti
home-you-owe = Dlužíš
home-details-show = Zobrazit podrobnosti
home-details-hide = Skrýt podrobnosti
home-all-settled = Vše je vyrovnáno
home-pay = Zaplatit
home-remind = Připomenout
home-remind-message = Malá připomínka: v { $project } ještě zbývají vyrovnání.
home-remind-sent = Připomínka odeslána
home-row-owed = dluží ti
home-row-owe = dlužíš
home-row-settled = Vyrovnáno
home-row-quits = U tebe vyrovnáno
home-row-pending =
    { $count ->
        [one] { $count } čekající platba
        [few] { $count } čekající platby
        [many] { $count } čekající platby
       *[other] { $count } čekajících plateb
    }
home-totals-partial = Bez projektů bez směnného kurzu
error-account-key-changed = Klíč tvého účtu se změnil na jiném zařízení. Přihlas se znovu a pokračuj.
settings-security = Zabezpečení
settings-change-password-hint = Tvé projekty a data zůstanou, jak jsou. Tvá ostatní zařízení budou odhlášena.
change-password-title = Změň své heslo
change-password-current = Současné heslo
change-password-new = Nové heslo
change-password-confirm = Potvrď nové heslo
change-password-mismatch = Obě nová hesla se neshodují.
change-password-submit = Změnit heslo
change-password-submitting = Měním…
change-password-done = Heslo změněno. Tvá ostatní zařízení byla odhlášena.
error-rotation-incomplete = Tvůj účet se mezitím změnil. Zkus to znovu.
error-key-lifecycle-unavailable = Zatím nedostupné: nejdřív všichni potřebují nejnovější verzi aplikace.
compromised-title = Změnit heslo a klíče
compromised-body = Tvé heslo a klíče účtu se nahradí a všechna ostatní zařízení se odhlásí. Tví přátelé uvidí, že se tvůj bezpečnostní kód změnil: porovnejte ho znovu.
compromised-switch = Moje heslo mohlo uniknout
compromised-switch-hint = Nahradí i klíče tvého účtu.
compromised-recovery-note = Dostaneš nový klíč pro obnovení.
compromised-submit = Nahradit heslo a klíče
compromised-done = Heslo a klíče účtu jsou nahrazeny. Požádej přátele, ať porovnají tvůj nový bezpečnostní kód.
friends-code-matches = Kód sedí
friends-code-trusted = Kód potvrzen.
settings-recovery-key = Klíč pro obnovení
settings-recovery-key-pending = Nový klíč ho nahradí { $when }. Nebyl jsi to ty? Zruš ho svým současným klíčem.
settings-recovery-key-pending-new = Tvůj nový klíč platí od { $when }.
recovery-key-cancel-replacement = Zrušit nový klíč
recovery-key-title = Tvůj klíč pro obnovení
recovery-key-body = Zapiš si ho nebo ho ulož tam, kam se dostaneš jen ty. Counted ho nemůže znovu ukázat ani za tebe obnovit.
recovery-key-copy = Kopírovat
recovery-key-copied = Zkopírováno
recovery-key-save = Uložit jako soubor
recovery-key-print = Vytisknout
recovery-key-next = Pokračovat
recovery-key-confirm-last = Pro kontrolu správné kopie klíče zadej jeho poslední 4 znaky.
recovery-key-confirm-mismatch = Znaky nesedí. Zkontroluj je a zkus to znovu.
recovery-key-password-body = Zadej heslo a ulož klíč do účtu.
recovery-key-submit = Uložit klíč
recovery-key-done = Klíč pro obnovení uložen.
recovery-key-replacement-done = Nový klíč uložen. Nahradí současný za 72 hodin; do té doby současný stále funguje.
recovery-key-field = Klíč pro obnovení
recovery-key-file-intro = Klíč pro obnovení Counted
recovery-key-cancel-done = Nový klíč je zrušen.
recovery-check-body = Napiš nebo vlož svůj klíč pro obnovení jednou.
recovery-check-open-file = Otevřít soubor
recovery-check-done = Hotovo
compromised-new-key = Ulož si teď nový klíč pro obnovení: nahrazuje starý.
pending-reset-title = Požádáno o obnovení
pending-reset-body = Vstoupí v platnost { $when }. Nebyl jsi to ty? Zruš to svým heslem.
pending-reset-cancel = Zrušit obnovení
pending-reset-cancelled = Obnovení je zrušeno.
undelivered-notice-title = Bezpečnostní e-mail nebyl odeslán
undelivered-password-changed = Tvé heslo bylo změněno
undelivered-recovery-key-set = Klíč pro obnovení vytvořen
undelivered-recovery-key-replacement = Vyžádán nový klíč pro obnovení
undelivered-reset-requested = Vyžádáno obnovení účtu od začátku
undelivered-reset-cancelled = Obnovení zrušeno
undelivered-account-recovered = Účet získán zpět
undelivered-reset-undone = Účet vrácen do původního stavu
undelivered-account-disabled = Účet deaktivován
login-forgot = Zapomenuté heslo?
forgot-title = Zapomenuté heslo
forgot-body = Zadej svůj e-mail. Pokud k němu existuje účet, pošleme odkaz pro nové heslo.
forgot-submit = Poslat odkaz
forgot-sent = Pokud k adrese existuje účet, odkaz je na cestě. Vyprší za 24 hodin.
reset-title = Získej zpět svůj účet
reset-with-key-body = Zadej klíč pro obnovení a nové heslo: vše se vrátí, jak bylo.
reset-submit-key = Obnovit můj účet
reset-no-key = Nemám klíč pro obnovení
reset-without-key-title = Obnovit bez klíče pro obnovení
reset-without-key-body = Tvůj účet začne znovu s novým heslem za 72 hodin. Projekty se vrátí z tvých zařízení a odkazů pro sdílení; nastavení, platební údaje a kódy přátel ne. Do té doby současné heslo funguje a může obnovení zrušit.
reset-name = Tvé jméno
reset-submit-request = Obnovit můj účet od začátku
reset-requested = Hotovo. Nové heslo funguje od { $when }. Do té doby současné heslo funguje a může to zrušit.
reset-pending-already = Obnovení už čeká do { $when }. Nová žádost spustí 72 hodin znovu.
recovered-done = Účet je zpět. Ostatní zařízení byla odhlášena.
session-ended = Přihlášení skončilo. Přihlas se znovu: tvé projekty tu pořád jsou.
login-reset-undoable = Toto heslo bylo v posledních 30 dnech nahrazeno obnovením. Pokud jsi o to nežádal, vrať to zpět: účet se vrátí, jak byl.
login-undo-reset = Vrátit obnovení zpět
reset-undone = Obnovení je vráceno. Účet je jako dřív.
error-reset-pending = Nové heslo začne fungovat, až obnovení vstoupí v platnost, 72 hodin po žádosti.
error-reset-blocks-key-change = Obnovení tohoto účtu čeká na provedení. Tato změna půjde znovu, až obnovení nabude účinnosti nebo bude zrušeno.
error-account-disabled = Tento účet byl smazán krátce po obnovení a čeká na vymazání. Předchozí heslo může obnovení ještě vrátit.
error-deletion-held = Čeká se na obnovení nebo změnu klíče. Chceš-li smazat hned, zadej klíč pro obnovení, který jsi měl předtím.
error-recovery-key-invalid = Tento klíč pro obnovení neotevírá tento účet.
error-recovery-key-held = Tento nový klíč ještě není aktivní.
error-project-key-required = Tento projekt potřebuje svůj klíč. Otevři ho znovu z odkazu pro sdílení.
names-or = { $first } nebo { $last }
participants-admin-badge = Admin
edit-project-succession = Když v projektu nezůstane žádný admin, roli převezme osoba s účtem, která je v projektu nejdéle.
member-sheet-account = Člen s účtem
member-actions = Akce: { $name }
member-make-admin = Udělit roli admina
member-make-admin-hint = Získá možnost změnit klíč projektu a někoho odebrat.
member-made-admin = { $name } má teď roli admina.
group-security = Zabezpečení projektu
group-security-admin = Zabezpečení projektu · máš roli admina
group-rotate = Změnit klíč projektu
group-rotate-hint = Pokud odkaz na projekt unikl: držitelé starého odkazu ztratí přístup k projektu.
group-remove = Odebrat někoho z projektu
group-remove-hint = Odebere přístup a zároveň změní klíč.
group-admins-only = Jen pro adminy.
group-admins-only-account = Jen pro adminy, kteří mají účet.
group-ask-admin = Požádej admina projektu: { $names }.
group-ask-admins = Požádej adminy projektu: { $names }.
group-ask-an-admin = Požádej některého z adminů projektu.
group-with-account = S účtem
group-free = Zdarma
group-sign-in-hint = Admin projektu ({ $names }) ti pak může roli udělit.
group-sign-in-hint-any = Admin projektu ti pak může roli udělit.
group-no-admin = Tento projekt nemá admina, takže jeho klíč nejde změnit.
group-hide = Skrýt někoho
group-hide-hint = Skryje tuto osobu v seznamech, ale přístup jí ponechá: odkaz i klíč dál fungují.
group-recreate-hint = Tento projekt nemá admina. Chceš-li někoho odebrat, vytvoř nový projekt.
group-recreate = Vytvořit nový projekt
group-no-admin-yet = Tento projekt zatím nemá admina.
group-creator-hint = Jen ty se můžeš stát adminem tohoto projektu, a to vytvořením účtu.
group-creator-elsewhere-hint = Adminem projektu se může stát jen osoba, která ho vytvořila, a to vytvořením účtu. Jinak vytvoř nový projekt, chceš-li někoho odebrat.
member-revoke-admin = Odebrat roli admina
member-revoke-admin-hint = Už nebude moct měnit klíč projektu ani nikoho odebrat.
member-revoked-admin = { $name } už nemá roli admina.
member-step-down = Přestat být adminem
member-step-down-hint = Už nebudeš moct měnit klíč projektu ani nikoho odebrat.
member-stepped-down = Už nemáš roli admina.
member-remove = Odebrat z projektu
member-remove-hint = Změní klíč projektu: { $name } už nebude moct číst nic nového.
member-hide = Skrýt v seznamech
error-user-not-admin = Tento člen není admin.
error-creator-proof-invalid = Toto zařízení tento projekt nevytvořilo.
error-project-has-admin = Tento projekt už má admina.
error-stale-rev = Mezitím to bylo změněno na jiném zařízení. Zkus to znovu.
error-rev-required = K uložení této změny je potřeba novější verze aplikace. Aktualizuj aplikaci.
participants-reloaded = Někdo mezitím změnil účastníky. Byli znovu načteni: zkontroluj je a ulož znovu.
participants-reload-unreadable = Některé účastníky nelze na tomto zařízení přečíst, proto se změny účastníků neuložily. Otevři projekt znovu.
error-not-project-admin = Tohle mohou udělat jen admini projektu.
error-user-not-claimed = Tato osoba nemá účet, takže nemůže být adminem.
error-project-key-rotated = Klíč projektu se změnil. Požádej člena o nový odkaz.
error-project-rotating = Klíč projektu se právě mění. Zkus to za chvíli znovu.
error-rotation-expired = Změna klíče trvala příliš dlouho a byla zrušena. Začni znovu.
error-rotation-rows-changed = Projekt se během změny klíče změnil. Začni znovu.
project-rotated-title = K tomuto projektu už nemáš přístup
project-rotated-body = Klíč tohoto projektu byl změněn. Požádej admina projektu o nový odkaz.
store-locked-title = Tvoje uložená data jsou zamčená
store-locked-body = Counted nedokázal otevřít data uložená v tomto telefonu. Odemkni telefon a zkus to znovu.
store-lost-title = Tento telefon ztratil klíč ke svým datům
store-lost-body = Counted už nedokáže otevřít data uložená v tomto telefonu. Obnov ho a začni znovu: projekty uložené ve tvém účtu se vrátí, až se přihlásíš.
store-retry = Zkusit znovu
store-reset = Obnovit tento telefon
store-reset-warning = Projekty, které nejsou uložené v účtu, budou navždy ztracené.
store-reset-confirm = Obnovit a přijít o ně
store-memory-title = Tento telefon nedokáže ochránit tvá data
store-memory-body = Counted na něj nic neukládá. Přihlas se při každém otevření aplikace a tvé projekty budou zpět.
set-aside-title = Nalezené chybějící projekty: { $count }
set-aside-delete-title = Smazat tyto projekty?
set-aside-delete-message = Toto zařízení o ně nadobro přijde.
project-rotated-open-link = Otevřít odkaz
rotation-remove-title = Odebrat { $name } z projektu?
rotation-rotate-title = Změnit klíč projektu?
rotation-remove-body = Odebrání člena znamená vytvoření nového klíče. Nový odkaz bude potřeba sdílet s lidmi bez účtu.
rotation-rotate-body = Kdo má starý odkaz, ztratí přístup k projektu. Nový odkaz bude potřeba sdílet s lidmi bez účtu.
rotation-boxed =
    { $count ->
        [0] Klíč automaticky neobdrží nikdo další
        [one] Klíč automaticky obdrží { $count } člen
        [few] Klíč automaticky obdrží { $count } členové
        [many] Klíč automaticky obdrží { $count } člena
       *[other] Klíč automaticky obdrží { $count } členů
    }
rotation-by-link-title = Lidé, kterým budeš muset poslat nový odkaz
rotation-by-link-hint = Tito lidé nemají účet. Odkaz jim pošleš hned potom.
rotation-names-and = { $first } a { $last }
rotation-names-and-others =
    { $names } a { $count ->
        [one] { $count } další
        [few] { $count } další
        [many] { $count } dalšího
       *[other] { $count } dalších
    }
rotation-confirm-remove = Odebrat a změnit klíč
rotation-confirm-rotate = Změnit klíč
claims-reset = Resetovat, kdo je kdo
claims-reset-title = Resetovat, kdo je kdo?
claims-reset-body = Každý člen znovu potvrdí svého účastníka.
claims-reset-first = Nejdřív resetuj, kdo je kdo
claims-unsynced = Čeká se na synchronizaci
claims-readable = Kdo je kdo je zase čitelné
rotation-sealed =
    { $count ->
        [one] { $shown } položka znovu zašifrována
        [few] { $shown } položky znovu zašifrovány
        [many] { $shown } položky znovu zašifrováno
       *[other] { $shown } položek znovu zašifrováno
    }
rotation-done-title = Nový klíč platí
rotation-done-removed = { $name } už není součástí projektu.
rotation-done-rotated = Klíč projektu se změnil.
rotation-done-boxed =
    { $count ->
        [0] Klíč nebyl automaticky předán nikomu dalšímu.
        [one] Klíč byl automaticky předán { $count } členovi.
        [few] Klíč byl automaticky předán { $count } členům.
        [many] Klíč byl automaticky předán { $count } člena.
       *[other] Klíč byl automaticky předán { $count } členům.
    }
rotation-new-link =
    { $count ->
        [0] Nový odkaz na projekt
        [one] Nový odkaz k odeslání · { $count } člověk bez účtu
        [few] Nový odkaz k odeslání · { $count } lidé bez účtu
        [many] Nový odkaz k odeslání · { $count } člověka bez účtu
       *[other] Nový odkaz k odeslání · { $count } lidí bez účtu
    }
rotation-link-renewed = Odkaz byl úspěšně obnoven.
security-securing = Zabezpečování…
login-securing-finish = Dokonči na použitém zařízení.
login-securing-recovery = Použít klíč pro obnovení
login-securing-reset = Resetovat heslo
security-recovery-check = Ke kontrole
fault-title = Problém se serverem
fault-waiting = Čeká se
fault-ask-link = Požádat o odkaz
fault-replace-keys = Nahradit klíče
fault-ask-message = Můžeš mi znovu poslat odkaz na „{ $name }“?
fault-to-redo = Zopakovat
fault-redo-remove = Odebrat: { $name }
manifest-key-change = Klíč se mění
manifest-member-check = Čeká se na člena
history-key-changed = Klíč projektu změněn
history-member-removed = { $name } už není součástí projektu
history-claim-converted = Propojení s účtem aktualizováno: { $name }
project-rotated-row-hint = Klíč byl změněn. Požádej o nový odkaz.

## Settings and Friends redesign (docs/plans/friends-settings-redesign.md)
settings-group-sharing = Sdílení
settings-group-help = Nápověda a informace
settings-recovery-key-created = Vytvořen
settings-recovery-key-missing = K vytvoření
settings-recovery-key-replacing = Výměna čeká
settings-password = Heslo
settings-recovery-key-footnote = Bez klíče pro obnovení smaže zapomenuté heslo tvé předvolby, platební údaje a kódy přátel.
erase-device-row = Vymazat toto zařízení
erase-device-row-hint = Odhlásí tě a smaže data uložená v tomto zařízení.
account-delete-hint = Okamžité a trvalé.
settings-open-source = Otevřený zdrojový kód, AGPL-3.0
settings-upsell-short = Bez účtu zůstanou tvé projekty na tomto zařízení. S účtem tě následují všude, šifrované.
settings-locked-group = S účtem
settings-locked-payment-short = Uvidí to ti, kdo ti dluží
payment-methods-title = Platební metody
payment-methods-row-hint = Sdíleno s přáteli
payment-methods-intro = Sdíleno s přáteli. Šifrováno tvým účtem.
payment-methods-footnote = Platební metoda se sdílí (max. 20) se členy tvých projektů na kartě Vyrovnání.
payment-method-shared-pill = Sdíleno
payment-method-share-groups = Sdílet ve svých skupinách
payment-method-label-optional = Název (nepovinné)
payment-method-delete-confirm-title = Smazat tuto platební metodu?
payment-method-delete-confirm-message = { $name } se už nebude zobrazovat ve tvých projektech.
payment-methods-empty-title = Žádná platební metoda
payment-methods-empty-body = Přidej svůj IBAN nebo platební aplikaci: uvidí ho ti, kdo ti dluží.
payment-method-masked = { $kind } končící na { $last }
friends-to-check = Ke kontrole
friends-code-changed-row = Jeho kód se změnil
friends-own-code = Tvůj bezpečnostní kód
friends-own-code-hint = Tví přátelé vidí tento kód, když otevřou tvou stránku. Pokud je u nich stejný, opravdu zvou tebe.
friends-received = Přijaté
friends-received-on = Přijato { $date }
friends-pending = Čeká
friends-from-project = Z projektu
friends-accept-label = Přijmout žádost od { $email }
friends-decline-label = Odmítnout žádost od { $email }
friends-send = Odeslat
friends-sent-hint = Ještě nemá účet? Dej jí vědět: zpráva ji pozve k registraci s touto adresou.
friends-add-shares = Tato osoba uvidí tvé jméno a adresu: { $name }, { $email }
friends-shared-projects = Společné projekty
friends-shared-count = { $count ->
    [one] { $count } společný projekt
    [few] { $count } společné projekty
   *[other] { $count } společných projektů
}
friends-shared-all = Zobrazit vše
friends-name-pending = Zatím bez jména
settings-name-title = Tvoje jméno
name-shared-hint = Toto jméno vidí přátelé
name-not-shown = Toto jméno nelze zobrazit. Změň ho.
friends-mail-checkbox = Poslat také pozvánku e-mailem
friends-mail-helper = E-mail není šifrovaný end-to-end a zpracuje ho náš poskytovatel. Tvoje adresa bude uvedena v odeslaném e-mailu.
friends-mail-learn-more = Zjistit víc
friends-sent-mail-hint = Counted na tuto adresu pošle e-mail, pokud na ni nedávno nepřišla pozvánka a neodhlásila se.
friends-sent-private-hint = Nic neopustilo šifrování.
friends-add-another = Přidat další osobu
unsubscribe-title = Pozvánky e-mailem
unsubscribe-body = Zastavit všechny pozvánky e-mailem z Counted na tuto adresu? Přátelé tě i tak mohou pozvat v aplikaci.
unsubscribe-kept = Aby tato volba platila, Counted uchovává otisk adresy, nikdy samotnou adresu.
unsubscribe-confirm = Nikdy mi neposílat pozvánky e-mailem
unsubscribe-done = Hotovo. Counted už na tuto adresu nepošle žádné pozvánky e-mailem.
friends-their-code = Jeho bezpečnostní kód
friends-code-compare-hint = Přečtěte si ho spolu. Musí vidět stejný kód nahoře na své stránce Přátelé.
friends-no-key-hint = Zatím není připraveno: jeho klíč se vytvoří, až příště otevře Counted. Do té doby ho nemůžeš pozvat.
friends-remove-row = Odebrat z mých přátel
friends-new-code = Nový kód
friends-key-changed-hint-short = Ověřte si tento kód spolu, mimo tuto aplikaci. Do té doby jsou pozvánky s ním zablokované.
friends-kem-changed-title = Jeho klíč byl nahrazen
friends-kem-changed-body = Postkvantová část jeho klíče se změnila, ale jeho kód ne. Zabezpečení účtu mění obojí, takže někdo mohl tento klíč podvrhnout. Pozvánky s ním zůstávají zablokované.
friends-kem-changed-hint = Můžeš ho odebrat a pak poslat novou žádost: jeho klíč se znovu připne.
friends-key-unsigned-body = Jeho klíče neodpovídají jeho kódu. Pozvánky s ním zůstávají zablokované.
friends-compare-again = Porovnej znovu
friends-verified = Ověřeno
friends-verified-hint = Každá změna klíče tě požádá o nové porovnání.
friends-qr = QR kód
friends-qr-scan = Naskenuj jejich QR
friends-qr-match = Kódy se shodují
friends-qr-mark = Označit jako ověřené
friends-qr-mismatch = Kódy se liší
friends-qr-none = Kód nenalezen
friends-pending-sheet = Žádost odeslána, čeká.
friends-withdraw-row = Zrušit žádost
friends-empty-title = Zatím žádní přátelé
friends-empty-body = Přidej někoho e-mailem a pak ho pozvi do projektu bez sdílení odkazu.
friends-requests-empty-title = Žádné žádosti
friends-requests-empty-body = Přijaté a odeslané žádosti se zobrazí tady.
friends-code-hidden = Tvůj kód je skrytý.
friends-code-hidden-body = Klíč poskytnutý pro tvůj účet neodpovídá tomuto zařízení. Pozvánky jsou tu vypnuté.

### Link preview

share-preview-title = Naše výdaje v Countedu
share-preview-description = Otevři odkaz a uvidíš výdaje a kdo komu kolik dluží. Bez účtu, šifrováno ve tvém zařízení.

### Currency names

currency-EUR = Euro
currency-AED = SAE dirham
currency-AFN = Afghánský afghán
currency-ALL = Albánský lek
currency-AMD = Arménský dram
currency-AOA = Angolská kwanza
currency-ARS = Argentinské peso
currency-AUD = Australský dolar
currency-AWG = Arubský zlatý
currency-AZN = Ázerbájdžánský manat
currency-BAM = Bosenská konvertibilní marka
currency-BBD = Barbadoský dolar
currency-BDT = Bangladéšská taka
currency-BHD = Bahrajnský dinár
currency-BIF = Burundský frank
currency-BMD = Bermudský dolar
currency-BND = Brunejský dolar
currency-BOB = Bolivijský boliviano
currency-BRL = Brazilský real
currency-BSD = Bahamský dolar
currency-BTN = Bhútánský ngultrum
currency-BWP = Botswanská pula
currency-BYN = Běloruský rubl
currency-BZD = Belizský dolar
currency-CAD = Kanadský dolar
currency-CDF = Konžský frank
currency-CHF = Švýcarský frank
currency-CLP = Chilské peso
currency-CNY = Čínský jüan
currency-COP = Kolumbijské peso
currency-CRC = Kostarický colón
currency-CUP = Kubánské peso
currency-CVE = Kapverdské escudo
currency-CZK = Česká koruna
currency-DJF = Džibutský frank
currency-DKK = Dánská koruna
currency-DOP = Dominikánské peso
currency-DZD = Alžírský dinár
currency-EGP = Egyptská libra
currency-ERN = Eritrejská nakfa
currency-ETB = Etiopský birr
currency-FJD = Fidžijský dolar
currency-FKP = Falklandská libra
currency-GBP = Britská libra
currency-GEL = Gruzínské lari
currency-GHS = Ghanský cedi
currency-GIP = Gibraltarská libra
currency-GMD = Gambijský dalasi
currency-GNF = Guinejský frank
currency-GTQ = Guatemalský quetzal
currency-GYD = Guyanský dolar
currency-HKD = Hongkongský dolar
currency-HNL = Honduraská lempira
currency-HTG = Haitský gourde
currency-HUF = Maďarský forint
currency-IDR = Indonéská rupie
currency-ILS = Izraelský nový šekel
currency-INR = Indická rupie
currency-IQD = Irácký dinár
currency-IRR = Íránský rijál
currency-ISK = Islandská koruna
currency-JMD = Jamajský dolar
currency-JOD = Jordánský dinár
currency-JPY = Japonský jen
currency-KES = Keňský šilink
currency-KGS = Kyrgyzský som
currency-KHR = Kambodžský riel
currency-KMF = Komorský frank
currency-KPW = Severokorejský won
currency-KRW = Jihokorejský won
currency-KWD = Kuvajtský dinár
currency-KYD = Kajmanský dolar
currency-KZT = Kazašské tenge
currency-LAK = Laoský kip
currency-LBP = Libanonská libra
currency-LKR = Srílanská rupie
currency-LRD = Liberijský dolar
currency-LSL = Lesothský loti
currency-LYD = Libyjský dinár
currency-MAD = Marocký dinár
currency-MDL = Moldavský leu
currency-MGA = Madagaskarský ariary
currency-MKD = Makedonský denár
currency-MMK = Myanmarský kyat
currency-MNT = Mongolský tugrik
currency-MOP = Macajská pataca
currency-MRU = Mauritánská ouguiya
currency-MUR = Mauricijská rupie
currency-MVR = Maledivská rupie
currency-MWK = Malawijská kwacha
currency-MXN = Mexické peso
currency-MYR = Malajsijský ringgit
currency-MZN = Mozambický metical
currency-NAD = Namibijský dolar
currency-NGN = Nigerijská naira
currency-NIO = Nikaragujská córdoba
currency-NOK = Norská koruna
currency-NPR = Nepálská rupie
currency-NZD = Novozélandský dolar
currency-OMR = Ománský rijál
currency-PAB = Panamská balboa
currency-PEN = Peruánský sol
currency-PGK = Papuánská nová kina
currency-PHP = Filipínské peso
currency-PKR = Pákistánská rupie
currency-PLN = Polský zlotý
currency-PYG = Paraguajské guarani
currency-QAR = Katarský rijál
currency-RON = Rumunský leu
currency-RSD = Srbský dinár
currency-RUB = Ruský rubl
currency-RWF = Rwandský frank
currency-SAR = Saúdský rijál
currency-SBD = Šalamounský dolar
currency-SCR = Seychelská rupie
currency-SDG = Súdánská libra
currency-SEK = Švédská koruna
currency-SGD = Singapurský dolar
currency-SHP = Svatohelenská libra
currency-SLE = Sierraleonský leone
currency-SOS = Somálský šilink
currency-SRD = Surinamský dolar
currency-SSP = Jihosúdánská libra
currency-STN = Svatotomášská dobra
currency-SVC = Salvadorský colón
currency-SYP = Syrská libra
currency-SZL = Svazijský lilangeni
currency-THB = Thajský baht
currency-TJS = Tádžické somoni
currency-TMT = Turkmenský manat
currency-TND = Tuniský dinár
currency-TOP = Tonžská paanga
currency-TRY = Turecká lira
currency-TTD = Trinidadský dolar
currency-TWD = Tchajwanský dolar
currency-TZS = Tanzanský šilink
currency-UAH = Ukrajinská hřivna
currency-UGX = Ugandský šilink
currency-USD = Americký dolar
currency-UYU = Uruguayské peso
currency-UZS = Uzbecký sum
currency-VES = Venezuelský bolívar
currency-VND = Vietnamský dong
currency-VUV = Vanuatský vatu
currency-WST = Samojská tala
currency-XAF = CFA/BEAC frank
currency-XCD = Východokaribský dolar
currency-XCG = Caribbean Guilder
currency-XOF = CFA/BCEAO frank
currency-XPF = CFP frank
currency-YER = Jemenský rijál
currency-ZAR = Jihoafrický rand
currency-ZMW = Zambijská kwacha
currency-ZWG = Zimbabwe Gold
badges-title = Moje odznaky
badges-row-count = { $earned } z { $total }
badges-collection = Moje sbírka
badges-family-discovery = Objevování
badges-family-security = Bezpečnost
badges-family-together = Spolu
badges-family-personal = Moje výdaje
badges-show = Zobrazovat odznaky
badges-show-hint = Sbírka a zprávy „Odznak získán“
badges-private = Nikdo jiný tyto odznaky nevidí. Počítají se ve tvém zařízení a nic neodemykají.
badges-earned-toast = Odznak získán: { $name }.
badges-earned-on = Získán { $date }
badges-locked = Zatím nezískán
badge-premier-ticket = První účtenka
badge-premier-ticket-how = Naskenuj účtenku a vyplň výdaj.
badge-touriste = Cestování
badge-touriste-how = Moje výdajeřidej výdaj v jiné měně, než má projekt, například v Moje výdaje.
badge-recurrent = Opakování
badge-recurrent-how = Vytvoř opakovaný výdaj.
badge-demenagement = Stěhování
badge-demenagement-how = Importuj projekt z Tricountu.
badge-archiviste = Archiv
badge-archiviste-how = Exportuj projekt jako CSV nebo JSON.
badge-hors-ligne = Offline
badge-hors-ligne-how = Uprav projekt bez připojení: změna se odešle, jakmile budeš znovu online.
badge-sur-mesure = Na míru
badge-sur-mesure-how = Vytvoř vlastní kategorii.
badge-cle-de-secours = Záložní klíč
badge-cle-de-secours-how = Ulož si obnovovací klíč: vrátí ti projekty, když zapomeneš heslo.
badge-code-verifie = Kód ověřen
badge-code-verifie-how = Potvrď bezpečnostní kód přítele po změně klíče.
badge-cle-changee = Klíč změněn
badge-cle-changee-how = Změň první klíč projektu.
badge-a-plusieurs = Ve společnosti
badge-a-plusieurs-how = Někdo se připojí k jednomu z tvých projektů vlastním účtem.
badge-premier-ami = První přátelství
badge-premier-ami-how = Moje výdajeřidej si někoho do přátel.
badge-coordonnees-partagees = Údaje sdíleny
badge-coordonnees-partagees-how = Sdílej s přáteli platební metodu.
badge-premier-budget = První rozpočet
badge-premier-budget-how = Nastav rozpočet v Moje výdaje.
badge-budget-tenu = Rozpočet dodržen
badge-budget-tenu-how = Celý měsíc zůstaň v Moje výdaje pod všemi svými rozpočty.
badges-shown = Zobrazený odznak
badges-shown-none = Žádný
badges-shown-hint = Viditelný pro ostatní členy tvých sdílených projektů. Ve výchozím stavu žádný.
badge-premiere-heure = Od začátku
badge-premiere-heure-how = Účet vytvořen před 1. lednem 2027.
badge-anniversaire = Výročí
badge-anniversaire-how = Roky v Countedu: { $years }
badge-shown-note = Neříká nic o spolehlivosti člověka a nedává žádná práva v projektu.
members-title = Členové
members-hint = Klepni na odznak a zobraz podrobnosti.
members-add = Přidat
members-share-link = Sdílet odkaz
members-add-confirm = Přidat { $count }
members-added = { $count ->
    [one] Člen přidán
    [few] { $count } členové přidáni
   *[other] { $count } členů přidáno
}
members-add-friend = Přítel

# First project (docs/plans/onboarding-ux.md)
onboarding-question = Čím začít?
onboarding-share = Sdílet s přáteli
onboarding-track = Sledovat své výdaje
personal-signedout-title = Tvoje výdaje, jen pro tebe
personal-signedout-line = V bezplatném šifrovaném účtu.
personal-signedout-login = Už mám účet
me-sign-in-title = Přihlas se znovu
me-sign-in-line = Pro otevření tvých výdajů na tomto zařízení.
me-restart = Začít znovu
add-project-currency-fixed = Nastaví se při vytvoření.
add-project-next = Další
add-project-people-title = Účastníci
add-project-me-placeholder = Tvoje jméno
participants-with = S
participants-guest-name = Jméno
participants-from-friends = Z mých přátel
project-invite-title = Pozvi účastníky

santa-title-tag = Secret Santa (tajný Santa) zdarma, bez e-mailu · Counted
santa-meta-description = Uspořádej Secret Santa za 2 minuty: losování zdarma bez účtu a e-mailu, vyloučené dvojice a jeden odkaz pro každého.
santa-h1 = Losování Secret Santa
santa-subtitle = Losování jmen zdarma, za 2 minuty.
santa-chip-no-email = Bez e-mailu
santa-chip-no-account = Bez účtu
santa-chip-nothing-stored = Nic se neukládá
santa-app-link = Aplikace
santa-step-event = 1 · Událost
santa-step-people = 2 · Účastníci
santa-step-draw = 3 · Losování
santa-event-name = Název
santa-event-name-placeholder = Vánoce s rodinou
santa-event-date = Datum
santa-event-budget = Rozpočet
santa-event-budget-placeholder = 500 Kč
santa-rules = Pokyny pro všechny
santa-optional = (nepovinné)
santa-rule-main = Vyrobené ručně
santa-rule-occasion = Z druhé ruky nevadí
santa-rule-devine = Hádáme, kdo co dal
santa-rule-emballage = Opakovaně použitelný obal
santa-rule-mot = Přidej krátký vzkaz
santa-rule-other = Ještě něco? (např. téma: retro)
santa-next = Další
santa-back = Zpět
santa-local-note = Nic neopouští tvůj prohlížeč: losování probíhá na tvém zařízení.
santa-organiser-in = Taky se účastním
santa-organiser-name = Tvoje křestní jméno
santa-me = (já)
santa-add-person = Přidat jméno
santa-add = Přidat
santa-remove = Odebrat { $name }
santa-pairs = Vyloučené dvojice
santa-pairs-hint = Tihle dva se navzájem nevylosují.
santa-pair = { $a } a { $b }
santa-pair-add = Přidat
santa-pair-remove = Odebrat tuto dvojici
santa-min-people = Počet lidí: aspoň { $count }.
santa-problem-event = Pojmenuj událost.
santa-problem-name = Chybí jméno.
santa-problem-few = Potřebuješ aspoň 4 lidi.
santa-problem-many = Nejvýš 50 lidí.
santa-problem-same = Dva lidé mají stejné jméno.
santa-problem-no-draw = Losování není možné: odeber vyloučenou dvojici.
santa-kind = Jaké losování?
santa-kind-secret = Tajné
santa-kind-revealed = Vše odhalené
santa-per-person = Každý dává dárek
santa-one-person = 1 osobě
santa-two-people = 2 osobám
santa-summary = Účastníci: { $count }
santa-draw = Vylosovat
santa-drawn = Vylosováno
santa-drawn-text = Losování je hotové, teď můžeš každému poslat jeho odkaz.
santa-see-mine = Zobrazit můj
santa-share = Sdílet
santa-copy = Kopírovat odkaz pro { $name }
santa-sent = Odesláno
santa-copied = Odkaz zkopírován.
santa-links-note = Odkazy zůstávají v tomto prohlížeči. Vrať se na tuto stránku a pošli je znovu.
santa-redraw = Losovat znovu
santa-redraw-warning = Už odeslané odkazy ukážou staré losování. Klepni znovu pro potvrzení.
santa-new = Nové losování
santa-share-message = { $name }, tady je tvůj odkaz na Secret Santa „{ $event }“. Pokud se neotevře, otevři ho v prohlížeči.
santa-you-give = { $name }, dáváš dárek
santa-and = { $a } a { $b }
santa-keep-secret = Drž to v tajnosti! Tento odkaz je jen tvůj, nepřeposílej ho.
santa-all-pairs = Kdo dává komu
santa-cta-title = Dělíte se o účet za večeři?
santa-cta-text = Counted to spočítá.
santa-cta = Objevit
santa-organise-mine = Uspořádat vlastní losování
santa-bad-link = Tento odkaz je neúplný. Požádej organizátora, ať ti ho pošle znovu.
santa-how = Jak to funguje
santa-how-1-title = Přidej jména
santa-how-1 = A případně vyloučené dvojice. Aspoň 4 lidé.
santa-how-2-title = Vylosuj
santa-how-2 = Tajně, nebo vše odhalené. Každý obdaruje 1 nebo 2 lidi.
santa-how-3-title = Pošli odkazy
santa-how-3 = Přes WhatsApp, SMS nebo cokoli chceš. Každý vidí jen ten svůj.
santa-faq = Otázky
santa-faq-email-q = Potřebuju e-mailovou adresu?
santa-faq-email-a = Ne. Odkazy posíláš sám, přes libovolnou aplikaci na zprávy.
santa-faq-organiser-q = Může se organizátor zúčastnit?
santa-faq-organiser-a = Ano. Jeho obrazovka mu ukáže jen jeho vlastní výsledek.
santa-faq-seen-q = Co z našeho losování vidíte?
santa-faq-seen-a = Nic. Losování probíhá v tvém prohlížeči a každý výsledek putuje v odkazu, který náš server nikdy nedostane.
santa-faq-lost-q = Co když odkazy ztratím?
santa-faq-lost-a = Zůstávají 30 dní v prohlížeči, ve kterém proběhlo losování. Jinak losuj znovu.
santa-pair-start = Vyloučená dvojice
santa-you = (ty)
santa-intro = Vylosuj jména pro výměnu dárků za 2 minuty. Každý dostane vlastní odkaz a zjistí, komu dává dárek.
santa-tick-free = Zdarma, bez účtu, bez e-mailové adresy
santa-tick-pairs = Vyloučené dvojice: pár se nikdy nevylosuje navzájem
santa-tick-private = Losování probíhá v tvém prohlížeči: nic nevidíme
santa-banner-title = Dělíte se o účet za vánoční večeři?
santa-banner-text = Counted rozpočítá účty mezi přáteli. Šifrovaně, zdarma.
santa-banner-cta = Objevit Counted
santa-nav-features = Funkce
santa-nav-guides = Návody
santa-nav-help = Nápověda
santa-open-app = Otevřít aplikaci
santa-copied-mark = Zkopírováno
santa-copy-short = Kopírovat
widget-pick = Vyber projekt
widget-pick-action = Vybrat
widget-gone = Projekt není dostupný
widget-new-month = Nový měsíc
widget-open = Otevřít
widget-sheet-title = Widget
widget-hide-amounts = Skrýt částky
widget-amounts-hidden = Částky skryty
widget-you = Ty
widget-pays-next = platí
widget-more =
    { $count ->
        [one] +{ $count } další
        [few] +{ $count } další
        [many] +{ $count } dalšího
       *[other] +{ $count } dalších
    }
widget-owes-you = { $name } ti dluží
widget-you-owe = Dlužíš: { $name }
widget-list-empty = Žádné projekty
widget-label-balance = Zůstatek projektu
widget-label-list = Moje projekty
app-fault-title = Counted přestal odpovídat
app-fault-reload = Načíst znovu
boot-old-title = Tento prohlížeč je pro Counted příliš starý
boot-old-continue = Přesto pokračovat
engine-old-title = Pro používání Counted aktualizuj Android System WebView
error-certificate = Zabezpečené připojení se nezdařilo. Zkontroluj datum a čas v telefonu nebo zkus jinou síť.
undo = Zpět
category-group-with = Seskupit s…
category-group-title = Seskupit „{ $name }“
category-group-confirm = Seskupit
category-group-joined = „{ $name }“ se počítá do „{ $parent }“
category-group-count =
    { $count ->
        [one] { $count } kategorie
        [few] { $count } kategorie
        [many] { $count } kategorie
       *[other] { $count } kategorií
    }
category-group-head = hlavní
category-group-about = O seskupování
category-group-about-body = Kategorie se seskupují jen ve statistikách. V projektech si ponechají své názvy.
category-group-separate = Oddělit
category-group-separate-name = Oddělit „{ $name }“
category-group-separate-all = Oddělit vše
category-group-separated = „{ $name }“ oddělena
category-group-separated-all =
    { $count ->
        [one] { $count } kategorie oddělena
        [few] { $count } kategorie odděleny
        [many] { $count } kategorie odděleno
       *[other] { $count } kategorií odděleno
    }
category-group-counted = počítá se do „{ $name }“
category-group-counted-title = Ve Všech projektech se počítá do
category-group-only-you = Vidíš to jen ty
charts-own-projects =
    { $count ->
        [one] { $count } projekt
        [few] { $count } projekty
        [many] { $count } projektu
       *[other] { $count } projektů
    }
bulk-select = Vybrat
bulk-selected = Vybráno: { $count }
bulk-all = Vše
bulk-none = Nic
bulk-category-title = Kategorie · { $count }
bulk-category-done =
    { $count ->
        [one] { $count } výdaj · { $category }
        [few] { $count } výdaje · { $category }
        [many] { $count } výdaje · { $category }
       *[other] { $count } výdajů · { $category }
    }
