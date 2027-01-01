# Polski. Kompletny z wyjątkiem tekstów prawnych (legal-, terms-, privacy-), które istnieją tylko po
# angielsku i francusku i dla każdego komunikatu z osobna wracają do en.ftl.

### Common

loading = Ładowanie…
cancel = Anuluj
discard-title = Odrzucić zmiany?
discard-message = Wpisane dane zostaną utracone.
discard = Odrzuć
confirm = Potwierdź
retry = Spróbuj ponownie
delete = Usuń
back = Wstecz
language = Język
theme = Motyw
theme-light = Jasny
theme-dark = Ciemny
theme-system = Systemowy
theme-hint-device = Zapisany tylko na tym urządzeniu.
theme-hint-system = Dopasowuje się do wyglądu tego urządzenia.

### Navigation

nav-main = Nawigacja główna
nav-projects = Projekty
nav-charts = Statystyki
nav-settings = Ustawienia
nav-personal = Osobiste
nav-friends-requests = { $count ->
    [one] { $count } zaproszenie
    [few] { $count } zaproszenia
    [many] { $count } zaproszeń
   *[other] { $count } zaproszenia
}
nav-friends-codes = { $count ->
    [one] { $count } kod do sprawdzenia
    [few] { $count } kody do sprawdzenia
    [many] { $count } kodów do sprawdzenia
   *[other] { $count } kodu do sprawdzenia
}
settings-waiting = do dokończenia
dock-notice-title = Dolny pasek się zmienia
dock-notice-personal = Karta Osobiste
dock-notice-friends = Karta Znajomi
dock-notice-charts = Na górze strony Projekty i każdego projektu
dock-notice-settings = W prawym górnym rogu strony Projekty

### Connectivity

offline-banner = Offline
offline-pending =
    { $count ->
        [one] { $count } oczekująca
        [few] { $count } oczekujące
        [many] { $count } oczekujących
       *[other] { $count } oczekujących
    }

sync-conflict-edit = Konflikt: edycja „{ $name }” nie powiodła się (element usunięty). Pominięto.
sync-conflict-other = Konflikt: operacja na „{ $name }” nie powiodła się (element usunięty). Pominięto.
sync-error = Błąd synchronizacji: { $reason }
sync-held = Nie udało się wysłać zmiany „{ $name }”. Pozostaje na tym urządzeniu.
sync-held-unnamed = Nie udało się wysłać zmiany. Pozostaje na tym urządzeniu.
sync-storage-full = Pamięć tego urządzenia jest pełna: synchronizacja została wstrzymana. Twoje zmiany zostają tutaj i zostaną wysłane później.
queue-not-saved = Nie udało się zapisać tej zmiany na tym urządzeniu. Nic nie zostało zmienione.
unsent-title = Niewysłane zmiany
unsent-row-hint = Tych zmian nie można na razie wysłać z tego urządzenia. Zostają tutaj, dopóki nie będzie można ich wysłać albo dopóki ich nie odrzucisz.
unsent-body = Dotknij zmiany, aby ją odrzucić.
unsent-body-choice = Dotknij zmiany, aby ją zobaczyć lub odrzucić.
unsent-unnamed = Zmiana bez nazwy
unsent-discard-title = Odrzucić tę zmianę?
unsent-discard-message = Zostanie usunięta z tego urządzenia i nigdy nie zostanie wysłana.
unsent-discard-failed = Nie udało się odrzucić tej zmiany: pamięć tego urządzenia jest pełna.
choice-toast = Nie udało się wysłać twojej zmiany „{ $name }”: czeka na twój wybór.
choice-toast-unnamed = Nie udało się wysłać zmiany: czeka na twój wybór.
choice-badge = Czeka na wybór
choice-unsent-waiting = Czeka na twój wybór
choice-unsent-discard-only = Można tylko odrzucić
choice-kind-edit = Zmiana wydatku
choice-kind-delete = Usunięcie wydatku
choice-kind-add = Nowy wydatek
choice-kind-project = Zmiana projektu
choice-conflict-title = Co chcesz zachować?
choice-conflict-body = To samo zmieniono w projekcie, zanim udało się wysłać twoją zmianę. Dla każdej części wybierz, co zachowujesz. Do tego czasu twoja zmiana zostaje na tym urządzeniu.
choice-part-money = Kwota i podział
choice-part-project = Nazwa i opis
choice-part-newer = Tej części nie da się tu pokazać. Zaktualizuj aplikację, aby wybrać.
choice-theirs = Teraz w projekcie
choice-theirs-by = Zmienione przez { $name }
choice-mine = Twoja zmiana
choice-keep-mine = Zachowaj moją
choice-keep-theirs = Zachowaj to z projektu
choice-keep-theirs-hint = Twoja zmiana w tej części zostanie odrzucona.
choice-pick-each = Dla każdej części wybierz, co zachowujesz.
choice-apply = Zastosuj moje wybory
choice-discard-mine = Odrzuć moją zmianę
choice-changed-again = Ten wydatek znów zmieniono w projekcie po twoim wyborze. Wybierz ponownie.
choice-gone-title = Ten wydatek został usunięty
choice-gone-body = Został usunięty, zanim udało się wysłać twoją zmianę, i pozostanie usunięty. Jeśli nadal go potrzebujesz, skopiuj wpisane dane albo dodaj nowy wydatek.
choice-gone-new-title = Nie udało się dodać tego wydatku
choice-gone-new-body = Projekt został usunięty albo już do niego nie należysz. Jeśli nadal potrzebujesz tego wydatku, skopiuj wpisane dane.
choice-gone-project-title = Ten projekt został usunięty
choice-gone-project-body = Został usunięty, zanim udało się wysłać twoją zmianę, i pozostanie usunięty. Oto projekt taki, jakim widziało go to urządzenie, z twoją zmianą.
choice-entered = Wpisane dane
choice-copy-all = Kopiuj wszystko
choice-copy-value = Kopiuj tę wartość
choice-discard = Odrzuć tę zmianę
choice-remove-title = Ten wydatek został zmieniony
choice-remove-body = Zmieniono go w projekcie, zanim udało się wysłać twoje usunięcie. Oto wydatek w obecnej postaci.
choice-remove-keep = Zachowaj wydatek
choice-remove-anyway = Usuń mimo to
choice-remove-confirm-title = Usunąć ten wydatek?
choice-remove-confirm-body = To usunięcie czeka na twoje potwierdzenie. Oto wydatek w obecnej postaci.
choice-move-body = Zmieniono go w projekcie, zanim udało się wysłać twoje przeniesienie. Nic nie zostało przeniesione. Oto wydatek w obecnej postaci. Jeśli mimo to go przeniesiesz, ta zmiana przepadnie.
choice-move-cancel = Anuluj przeniesienie
choice-move-anyway = Przenieś mimo to
choice-moved-body = Skopiowano go do „{ $project }”, a potem zmieniono tutaj, zanim udało się usunąć go z tego projektu. Na razie jest w obu projektach. Oto ten z tego projektu w obecnej postaci. Jeśli mimo to go przeniesiesz, ta zmiana przepadnie.
choice-part-status = Status
choice-on-device = Na tym urządzeniu
choice-on-device-body = Ta zmiana czeka na twoje potwierdzenie. Dla każdej części wybierz, co zachowujesz. Do tego czasu twoja zmiana zostaje na tym urządzeniu.
choice-unreadable-expense = Tego wydatku nie można teraz sprawdzić. Spróbuj ponownie, gdy będziesz online.
choice-unreadable-project = Tego projektu nie można teraz sprawdzić. Spróbuj ponownie, gdy będziesz online.
choice-nothing-left = Nie było już czego odrzucić: ta zmiana została już wysłana lub odrzucona.

### Errors

error-network = Nie można połączyć się z serwerem. Sprawdź połączenie z internetem.
error-rate-limited = Serwer jest przeciążony. Spróbuj ponownie za chwilę.
error-generic = Coś poszło nie tak. Spróbuj ponownie.

error-invalid-email = Ten adres e-mail jest nieprawidłowy.
error-invalid-password = To hasło jest nieprawidłowe.
error-password-too-short = Hasło musi mieć co najmniej 12 znaków.
error-client-outdated = Ta wersja aplikacji jest nieaktualna. Zaktualizuj ją, aby się zalogować.
error-invalid-link = Ten link jest nieprawidłowy.
error-batch-too-large = Zbyt wiele elementów naraz.
error-payers-required = Wybierz co najmniej jedną osobę płacącą.
error-debtors-required = Wybierz co najmniej jedną osobę, która jest dłużna.
error-duplicate-participant = Uczestnik pojawia się dwa razy po tej samej stronie.
error-participant-not-in-project = Ten uczestnik nie należy do tego projektu.
error-too-many-participants = Zbyt wielu uczestników w jednym wydatku.
error-invalid-credentials = Nieprawidłowy e-mail lub hasło.
error-unauthenticated = Zaloguj się, aby to zrobić.
error-email-not-verified = Twój adres e-mail nie został jeszcze zweryfikowany.
error-project-not-found = Ten projekt już nie istnieje.
error-expense-not-found = Ten wydatek już nie istnieje.
error-storage-full = Pamięć jest pełna: nie udało się zapisać klucza tego projektu na tym urządzeniu. Zachowaj link do udostępniania.
error-user-not-found = Ten uczestnik już nie istnieje.
error-tricount-not-found = Nie znaleziono Tricounta lub jego API zwróciło błąd.
error-too-many-members = Ten projekt osiągnął limit członków.
error-identity-taken = Inne konto już przejęło tego uczestnika.
error-claim-proof-invalid = To urządzenie nie ma klucza projektu, więc nie może przejąć uczestnika. Otwórz ponownie link udostępniania.
error-user-has-payments = Ten uczestnik ma wydatki w projekcie i nie można go usunąć.
error-resend-cooldown = Odczekaj 60 sekund przed poproszeniem o kolejny e-mail.
error-self-friend-request = Nie możesz dodać siebie jako znajomego.
error-not-a-friend = Możesz zapraszać tylko osoby z listy znajomych.
error-friend-has-no-key = Ten znajomy nie otworzył jeszcze najnowszej wersji aplikacji. Poproś go, aby raz się zalogował, i spróbuj ponownie.
error-friend-request-not-found = To zaproszenie do znajomych już nie istnieje.
error-invitation-not-found = To zaproszenie już nie istnieje.
error-too-many-friend-requests = Na razie zbyt wiele zaproszeń do znajomych. Spróbuj jutro.
error-too-many-invitations = Zbyt wiele oczekujących zaproszeń.
error-invalid-kdf-salt = Ustawienia szyfrowania są nieprawidłowe. Zaktualizuj aplikację i spróbuj ponownie.
error-mixed-project-batch = Ci uczestnicy nie należą wszyscy do tego samego projektu.
error-invalid-payload = Ta wersja aplikacji wysłała dane, których serwer nie przyjmuje. Zaktualizuj ją i spróbuj ponownie.
error-invalid-public-key = Twój klucz szyfrowania jest nieprawidłowy. Zaktualizuj aplikację i spróbuj ponownie.
error-display-name-stale = Twoje imię zostało zmienione na innym urządzeniu. Spróbuj ponownie.
error-payment-methods-stale = Twoje dane płatności zostały zmienione na innym urządzeniu. Odśwież i spróbuj ponownie.

### Auth

field-email = E-mail
field-email-placeholder = ty@przyklad.pl
field-password = Hasło
field-name = Imię
field-name-placeholder = Anna Kowalska

login-title = Zaloguj się
login-submit = Zaloguj się
login-submitting = Logowanie…
login-password-placeholder = Twoje hasło
login-no-account = Nie masz jeszcze konta?
login-unverified = Twój adres e-mail nie został jeszcze zweryfikowany. Sprawdź skrzynkę lub wyślij link ponownie.
login-maybe-unverified = Dopiero się rejestrujesz? Najpierw potwierdź adres linkiem, który ci wysłaliśmy, albo wyślij go ponownie.
login-resend = Wyślij link weryfikacyjny ponownie
login-resending = Wysyłanie…
login-resend-sent = E-mail wysłany - sprawdź skrzynkę.

register-submit = Utwórz konto
register-submitting = Tworzenie…
register-have-account = Masz już konto?
register-password-placeholder = Co najmniej 12 znaków
register-password-warning = Zapisz swoje hasło: nigdy go nie widzimy i nie możemy ci go zwrócić.
register-check-email-title = Sprawdź pocztę
register-email-sent = E-mail wysłany
register-email-sent-hint = Kliknij link w wiadomości, aby aktywować konto.
register-not-received-prefix = Nie dotarł? Sprawdź folder spam lub
register-sign-in-link = zaloguj się
register-not-received-suffix = aby wysłać link ponownie.
register-terms-prefix = Tworząc konto, akceptujesz nasz
register-terms-link = regulamin
register-terms-and = i naszą
register-privacy-link = politykę prywatności
register-invited-title = Czeka na ciebie zaproszenie do dzielenia wydatków
register-invited-body = Utwórz konto z adresem, na który przyszło zaproszenie: tam się ono pojawi.
register-email-from-link = Uzupełnione z linku: sprawdź, czy to twój adres.
register-perks-title = Z kontem
register-perk-friends = Znajomi dodają cię po adresie
register-perk-payment = Udostępniaj dane do płatności jednym dotknięciem
register-continue-without = Kontynuuj bez konta
register-continue-without-hint = Zaproszenie czeka 30 dni: utwórz konto z tym adresem, kiedy zechcesz.

settings-title = Ustawienia
settings-preferences = Preferencje
settings-preferences-local = Zapisane na tym urządzeniu.
settings-preferences-synced = Zsynchronizowane z Twoim kontem, zaszyfrowane.
settings-anonymous-title = Nie jesteś zalogowany
settings-upsell-title = Twoje projekty na każdym urządzeniu
settings-upsell-free = Bezpłatnie

account-logout = Wyloguj się
account-logging-out = Wylogowywanie…
account-delete-title = Usuń moje konto
account-delete-confirm-title = Usuń konto
account-delete-confirm-message = Twoje konto, sesje i lista projektów zostaną trwale usunięte. Bez Twojego hasła zaszyfrowane dane wspólnego projektu staną się dla Ciebie nieczytelne - tego nie da się cofnąć.
erase-device-title = Wyczyścić to urządzenie?
erase-device-body = Projekty, ich klucze i pamięć podręczna na tym urządzeniu zostaną usunięte, a potem sesja zostanie zakończona. Twoje projekty zostają na Twoim koncie: zaloguj się ponownie, aby je odzyskać.
erase-device-checking = Sprawdzam, czy Twoje projekty są na Twoim koncie…
erase-device-pending = Zmiany czekające na wysłanie: { $count }. Połącz się z internetem i spróbuj ponownie.
erase-device-pending-unsent = Zmiany, których nie da się wysłać: { $count }. Odrzuć je w sekcji „Niewysłane zmiany” i spróbuj ponownie.
erase-device-unreachable = Nie udało się sprawdzić, czy Twoje projekty są na Twoim koncie. Sprawdź połączenie i spróbuj ponownie.
erase-device-at-risk = Tych projektów nie ma na Twoim koncie i zostaną utracone. Aby je zachować, anuluj i najpierw skopiuj ich link:
erase-device-unconfirmed = Projekt utworzony na tym urządzeniu nie został potwierdzony przez serwer. Jeśli istnieje, tylko to urządzenie ma jego klucz, a po wyczyszczeniu przepadnie na zawsze.
erase-device-unconfirmed-other-account = Utworzono go na innym koncie: aby go zachować, najpierw zaloguj się na to konto.
erase-device-unfinished = Zabezpieczanie nie zostało ukończone: po wyczyszczeniu to urządzenie nie będzie już mogło go dokończyć.
erase-device-confirm = Wyczyść i wyloguj
erase-device-confirm-anyway = Wyczyść mimo to
erase-device-erasing = Czyszczenie…

settings-payment-methods = Dane do płatności
payment-method-kind = Metoda
payment-method-kind-other = Inna
payment-method-label = Nazwa
payment-method-label-placeholder = Konto główne
payment-method-value = Dane
payment-method-value-placeholder = IBAN, numer telefonu, nazwa użytkownika…
payment-method-add = Dodaj
payment-method-deleted = Metoda płatności usunięta.
payment-method-value-required = Uzupełnij dane każdej metody płatności lub ją usuń.
payment-method-label-required = Nadaj nazwę swojej własnej metodzie.
payment-method-too-long = To za długie - skróć.
payment-method-invalid-characters = Usuń znaki nowej linii lub niewidoczne znaki.
payment-method-limit = Możesz zapisać maksymalnie { $max } metod płatności.
payment-methods-saved = Dane do płatności zapisane.
payment-methods-offline = Aby zapisać dane do płatności, musisz być online.
payment-methods-stale = Twoje dane do płatności zostały zmienione na innym urządzeniu. Zostały wczytane ponownie - spróbuj jeszcze raz.
payment-methods-key-missing = Zaloguj się ponownie, aby zarządzać danymi do płatności.
payment-method-copy = Kopiuj { $name }
payment-method-copied = Skopiowano.
payment-method-copy-failed = Nie udało się skopiować - zaznacz tekst i skopiuj go ręcznie.

verify-email-checking = Weryfikacja adresu e-mail…
verify-email-welcome = E-mail zweryfikowany - witaj w Counted!
verify-email-request-waiting = E-mail zweryfikowany. Czeka na ciebie zaproszenie do dzielenia wydatków.
verify-email-back-to-login = Wróć do logowania
verify-email-intro = Wpisz swoje hasło, aby potwierdzić, że ten adres należy do ciebie.
verify-email-submit = Potwierdź mój adres
verify-email-link-damaged = Ten link wygląda na niepełny. Otwórz go ponownie z wiadomości albo skopiuj go w całości do przeglądarki.
verify-email-link-dead = Ten link już nie działa. Mógł wygasnąć (linki są ważne 24 godziny) albo zastąpiła go nowsza rejestracja. Otwórz najnowszą wiadomość albo poproś niżej o nowy link.
verify-email-new-link = Wyślij nowy link

### Project status

project-archive = Archiwizuj
project-sheet-invite = Zaproś
project-sheet-recurring = Cykliczne
project-sheet-edit = Edytuj projekt
project-sheet-close = Zamknij projekt
project-sheet-archive = Archiwizuj projekt
project-sheet-reopen = Otwórz projekt ponownie
project-sheet-unarchive = Przywróć projekt z archiwum
project-sheet-leave = Opuść projekt

### Dates

date-long = { $day } { $month } { $year }

month-1 = stycznia
month-2 = lutego
month-3 = marca
month-4 = kwietnia
month-5 = maja
month-6 = czerwca
month-7 = lipca
month-8 = sierpnia
month-9 = września
month-10 = października
month-11 = listopada
month-12 = grudnia

month-short-1 = sty
month-short-2 = lut
month-short-3 = mar
month-short-4 = kwi
month-short-5 = maj
month-short-6 = cze
month-short-7 = lip
month-short-8 = sie
month-short-9 = wrz
month-short-10 = paź
month-short-11 = lis
month-short-12 = gru

### Actions

add = Dodaj
create = Utwórz
creating = Tworzenie…
edit = Edytuj
duplicate = Duplikuj
leave = Opuść
close = Zamknij
paste = Wklej
join = Dołącz
import = Importuj
importing = Importowanie…
field-description = Opis
field-date = Data
date-today = Dziś
date-yesterday = Wczoraj
field-optional = Opcjonalnie

### Projects

projects-filter-active = Aktywne
projects-filter-all = Wszystkie
projects-count-label = Projekty
projects-empty = Brak projektów
projects-offline-banner = Dane offline - połącz się ponownie, aby odświeżyć.
demo-banner = Projekt demonstracyjny - tylko do odczytu.
demo-start-own = Utwórz własny projekt
demo-badge = Demo
demo-bar = Twoje zmiany znikną po zamknięciu tej karty.
demo-leave = Zacznij naprawdę
demo-preparing = Przygotowujemy Twoje demo…
demo-failed = Nie udało się przygotować demo.
demo-sign-in-blocked = Logowanie jest wyłączone w demo. Opuść je, aby się zalogować lub założyć konto; Twoje własne projekty pozostają nietknięte.
projects-no-local-data = Brak danych lokalnych
projects-no-local-data-hint = Zaloguj się, aby po raz pierwszy wczytać swoje projekty.
projects-add = Dodaj projekt
projects-create = Utwórz projekt
projects-personal-expense = Wydatek osobisty
personal-expense-banner = Dodano do Moich wydatków
personal-create-signup = Załóż konto
personal-default-name = Moje wydatki
personal-start-line = Zaszyfrowane na twoich urządzeniach.
personal-start-action = Utwórz Moje wydatki
my-spending-prev-month = Poprzedni miesiąc
my-spending-next-month = Następny miesiąc
my-spending-spent = Wydałeś(-aś)
my-spending-groups = Grupy
my-spending-income = Przychody
my-spending-balance = Bilans miesiąca
my-spending-unconverted = Udziały w innej walucie są pomijane, dopóki kurs nie jest znany.
my-spending-empty = Nic w tym miesiącu
my-spending-empty-hint = Dodaj wydatek przyciskiem +. Twoje udziały w grupach pojawią się tu automatycznie.
my-spending-share-of = z { $amount }
my-spending-uncounted = nieliczone
payer-you = ty
expense-received-by = otrzymał(a)
counted-switch = Licz w Moje wydatki
counted-switch-on = Włączone: twój udział dolicza się do Moje wydatki
counted-switch-off = Wyłączone: twój udział nie pojawia się w Moje wydatki
counted-groups = Liczone grupy
counted-groups-intro = Twój udział w tych grupach dolicza się do Moje wydatki i do budżetów.
counted-groups-converted = { $from }, przeliczone na { $to }
counted-groups-encrypted = Ten wybór jest szyfrowany twoim kontem i podąża za tobą na twoich urządzeniach.
counted-groups-empty = Na tym urządzeniu nie ma jeszcze żadnej grupy.
counted-save-failed = Nie udało się zapisać tego wyboru. Spróbuj ponownie.
budget-left = Zostało { $amount }
budget-over = Przekroczono o { $amount }
budget-empty = Brak budżetu
budget-define = Ustaw budżet
budget-sheet-title = Budżet
budget-average = Śr. z ostatnich 3 miesięcy: { $amount }
budget-month = Budżet miesięczny
budget-per-day = ok. { $amount } dziennie
budget-month-start = Miesiąc zaczyna się dnia
off-budget = Poza budżetem
off-budget-undo = Przywróć do budżetu
budget-rollover = Przenieś resztę na następny miesiąc
carry-spent = { $amount } wliczone
month-day = { $day } { $month }
budget-upcoming = Nadchodzące
budget-by-category = Według kategorii
budget-ceilings =
    { $count ->
        [0] Brak limitów
        [one] { $count } limit
        [few] { $count } limity
        [many] { $count } limitów
       *[other] { $count } limitu
    }
my-spending-groups-read = Uwzględniono { $read } z { $total } grup
budget-for = Budżet { $category }
budget-alert = Ostrzeż mnie przy 80 %
budget-alert-hint = Liczone na tym urządzeniu
budget-invalid = Nieprawidłowa kwota dla { $category }.
budget-offline = Budżety można zapisać tylko online. Połącz się ponownie i spróbuj jeszcze raz.
budget-alert-near = { $category }: { $percent } % budżetu miesiąca
budget-alert-over = { $category }: budżet miesiąca przekroczony
budget-total-near = { $percent } % budżetu miesiąca
budget-total-over = Budżet miesiąca przekroczony
my-spending-search-summary =
    { $count ->
        [one] { $count } wynik
        [few] { $count } wyniki
        [many] { $count } wyników
       *[other] { $count } wyników
    } · { $total } · osobiste i grupy, wszystkie miesiące
projects-join = Dołącz do projektu
projects-import-tricount = Importuj z Tricount
project-actions = Akcje projektu

status-ongoing = W toku
status-closed = Zamknięty
status-archived = Zarchiwizowany

nav-help = Pomoc
nav-privacy = Polityka prywatności
nav-terms = Regulamin
nav-legal = Nota prawna

leave-project-title = Opuścić projekt?
leave-project-message = Stracisz dostęp z tego urządzenia. Jeśli nie zostanie żaden członek, projekt i wszystkie jego wydatki zostaną trwale usunięte.
leave-project-unsent = Zmiany czekające na wysłanie: { $count }. Opuszczenie projektu usuwa je z tego urządzenia.

add-project-title = Nowy projekt
add-project-name-label = Nazwa projektu
add-project-name-placeholder = Moja podróż, Mieszkanie 2024…
add-project-participants = Uczestnicy
add-project-offline = Nie można utworzyć projektu offline. Połącz się ponownie i spróbuj jeszcze raz.
add-project-name-required = Projekt potrzebuje nazwy.
add-project-recovered = Wcześniej utworzony projekt „{ $name }” został właśnie odzyskany. Sprawdź go, zanim utworzysz kolejny.
project-still-confirming = Właśnie utworzony projekt jest jeszcze potwierdzany. Spróbuj ponownie za dwie minuty.

join-link-label = Link udostępniania
join-link-hint = Link zawiera klucz deszyfrujący - skopiuj go w całości.
join-invalid-link = Ten link jest nieprawidłowy. Wklej cały link udostępniania, łącznie z częścią po #.
join-wrong-project = Ten link dotyczy innego projektu.

import-tricount-link-label = Link lub klucz Tricount
import-tricount-key-required = Wpisz link lub klucz Tricount.
import-tricount-unimportable = Nic nie zostało zaimportowane: ten Tricount ma członków z kontem Tricount lub kwoty, które się nie zgadzają (dotyczy wpisów: { $count }).
projects-import = Importuj projekt
import-from-tricount = Z Tricount
import-from-file = Z pliku .json
import-paste = Wklej ze schowka
import-privacy = Odczytywane na tym urządzeniu. Każdy wydatek jest szyfrowany przed wysłaniem: serwer nie może go odczytać.
import-no-file = Nie masz jeszcze pliku?
import-copy-prompt = Kopiuj polecenie dla asystenta AI
import-guide = Opis formatu (po angielsku)
import-assistant-hint = Wklej polecenie do rozmowy, a potem swoje wydatki. Asystent przeczyta wszystko: jeśli wolisz, zastąp imiona inicjałami.
import-prompt-copied = Skopiowano polecenie
import-check-title = Sprawdź import
import-new-project = { $currency } · nowy projekt
import-export-copy = { $currency } · kopia eksportu z Counted
import-participants = { $count ->
    [one] { $count } uczestnik
    [few] { $count } uczestnicy
    [many] { $count } uczestników
   *[other] { $count } uczestnika
}
import-balances = Bilans po imporcie · { $count ->
    [one] { $count } uczestnik
    [few] { $count } uczestnicy
    [many] { $count } uczestników
   *[other] { $count } uczestnika
}
import-see-all = Pokaż pozostałe ({ $count })
import-count-expense = { $count ->
    [one] { $count } wydatek
    [few] { $count } wydatki
    [many] { $count } wydatków
   *[other] { $count } wydatku
}
import-count-transfer = { $count ->
    [one] { $count } przelew
    [few] { $count } przelewy
    [many] { $count } przelewów
   *[other] { $count } przelewu
}
import-count-gain = { $count ->
    [one] { $count } wpływ
    [few] { $count } wpływy
    [many] { $count } wpływów
   *[other] { $count } wpływu
}
import-no-entries = Brak wydatków
import-period = Od { $from } do { $to }
import-converted = Przeliczono z { $currencies }
import-inferred-categories = { $count ->
    [one] { $count } wydatek dostanie kategorię na podstawie nazwy.
    [few] { $count } wydatki dostaną kategorię na podstawie nazwy.
    [many] { $count } wydatków dostanie kategorię na podstawie nazwy.
   *[other] { $count } wydatku dostanie kategorię na podstawie nazwy.
}
import-cents-adjusted = { $count ->
    [one] { $count } podział skorygowano o jeden cent.
    [few] { $count } podziały skorygowano o jeden cent.
    [many] { $count } podziałów skorygowano o jeden cent.
   *[other] { $count } podziału skorygowano o jeden cent.
}
import-legacy-negatives = { $count ->
    [one] { $count } wpis zachowuje ujemną kwotę, tak jak zapisała go starsza wersja Counted.
    [few] { $count } wpisy zachowują ujemną kwotę, tak jak zapisała je starsza wersja Counted.
    [many] { $count } wpisów zachowuje ujemną kwotę, tak jak zapisała je starsza wersja Counted.
   *[other] { $count } wpisu zachowuje ujemną kwotę, tak jak zapisała je starsza wersja Counted.
}
import-export-lost = Nie zostaną przeniesione: wydatki cykliczne (te już utworzone zostaną zachowane), własne lub przemianowane kategorie, emoji i budżety, kto przypisał sobie którego uczestnika, kto dodał każdy wydatek. Serwer nie może odczytać kopii, może jedynie zgadywać, że powiela ona istniejący projekt.
import-removed-unknown = Ten eksport pochodzi ze starszej wersji: usunięci uczestnicy wracają jako uczestnicy.
import-compare = Porównaj z własnymi rachunkami. Counted sprawdza, czy każdy wydatek się sumuje, ale nie może wiedzieć, czy jakaś kwota została źle odczytana.
import-clear-clipboard = Wyczyść schowek po imporcie
import-clear-clipboard-hint = Czyszczony jest tylko skopiowany element, nie historia klawiatury.
import-clipboard-not-cleared = Nie udało się wyczyścić schowka.
import-confirm = Importuj projekt
import-confirm-empty = Utwórz projekt
import-sending-title = Importowanie
import-sent-count = Wysłane wpisy: { $sent } / { $total }
import-sending-hint = Wydatki są szyfrowane na tym urządzeniu przed wysłaniem. Nie zamykaj Counted do końca.
import-failed-title = Import nie powiódł się
import-failed-count = { $count ->
    [one] { $count } problem.
    [few] { $count } problemy.
    [many] { $count } problemów.
   *[other] { $count } problemu.
} Nic nie zostało utworzone. Popraw to i spróbuj ponownie.
import-entry = Wpis { $number }
import-entry-named = Wpis { $number } „{ $name }”
import-field-line = { $field }: { $message }
import-more-problems = i jeszcze { $count }
import-copy-problems = Kopiuj problemy
import-copy-problems-hint = Jeśli plik napisał asystent AI, wklej je do tej samej rozmowy: będzie wiedział, jak go poprawić. W przeciwnym razie wyślij je osobie, która dała ci plik.
import-problems-copied = Skopiowano problemy
import-pick-again = Wybierz inny plik
import-paste-again = Wklej ponownie
import-pick-file = Wybierz plik
import-field-project = Projekt
import-field-participants = Uczestnicy
import-field-name = Nazwa
import-field-date = Data
import-field-amount = Kwota
import-field-paid-by = Zapłacił(a)
import-field-split = Dla kogo
import-field-type = Typ
import-field-currency = Waluta
import-field-rate = Kurs
import-field-category = Kategoria
import-field-description = Notatka
import-problem-unknown-field = nieznane pole „{ $key }”
import-problem-unknown-field-unnamed = nazwa pola nie należy do formatu
import-problem-missing-field = brak pola „{ $key }”
import-problem-null-field = „{ $key }” ma wartość null
import-problem-duplicate-key = „{ $key }” występuje dwa razy w tym samym obiekcie
import-problem-wrong-shape = ta wartość ma zły typ
import-problem-shape-paid-by = musi być nazwą lub obiektem z nazwami i kwotami
import-problem-shape-split = musi być listą nazw, {"{"}"amounts": ...{"}"} lub {"{"}"parts": ...{"}"}
import-problem-not-a-participant = „{ $name }” nie jest uczestnikiem
import-problem-appears-twice = „{ $name }” występuje dwa razy
import-problem-twins = „{ $first }” i „{ $second }” można ze sobą pomylić
import-problem-hidden = zawiera niewidoczny znak ({ $char })
import-problem-too-many-marks = za dużo znaków diakrytycznych na jednej literze
import-problem-empty = pole jest puste
import-problem-too-long = ponad { $max } znaków
import-problem-not-positive = musi być liczbą dodatnią
import-problem-amount-out-of-range = kwota jest poza zakresem
import-problem-too-many-decimals = więcej niż dwa miejsca po przecinku
import-problem-bad-date = „{ $value }” musi mieć format RRRR-MM-DD
import-problem-date-out-of-range = { $value } jest poza zakresem
import-problem-sum-mismatch = suma ({ $total }) nie zgadza się z kwotą ({ $expected })
import-problem-bad-parts = udziały muszą być liczbami dodatnimi
import-problem-transfer-needs-split = przelew wymaga pola „split”
import-problem-sends-and-receives = „{ $name }” jednocześnie wysyła i otrzymuje ten przelew
import-problem-currency-needs-rate = „currency” wymaga pola „rate”
import-problem-same-currency = „{ $code }” to waluta projektu
import-problem-unknown-currency = nieznana waluta „{ $code }”
import-problem-bad-rate = kurs musi być liczbą dodatnią
import-problem-converted-out-of-range = przeliczona kwota jest poza zakresem
import-problem-conversion-mismatch = kwota nie zgadza się z kwotą źródłową pomnożoną przez kurs
import-problem-unknown-category = nieznana kategoria „{ $id }”
import-problem-unknown-type = nieznany typ „{ $value }”
import-problem-too-many-entries = za dużo wpisów: { $count }, maksymalnie 5000
import-problem-too-many-people = liczba osób: { $count }, maksymalnie 100
import-problem-no-people = brak uczestników
import-problem-file-total = suma wpisów przekracza 10 000 000 000 000
import-problem-row-unreadable = nie udało się odczytać w eksporcie: wyeksportuj projekt ponownie z urządzenia, na którym się otwiera
import-refused-too-large = Plik lub skopiowany tekst jest większy niż 5 MB. Podziel go na dwa projekty.
import-refused-not-text = To nie jest tekst. Zapisz go ponownie jako plik .json.
import-refused-no-code = Schowek nie zawiera kodu importu. Skopiuj całą odpowiedź asystenta, a potem dotknij „Wklej ponownie”.
import-refused-prompt = Schowek zawiera polecenie, a nie odpowiedź asystenta. Wklej polecenie do rozmowy z asystentem, dodaj swoje wydatki, potem skopiuj całą jego odpowiedź i dotknij „Wklej ponownie”.
import-refused-problem-list = Schowek zawiera listę problemów. Wklej ją do rozmowy z asystentem, a potem skopiuj jego poprawioną odpowiedź.
import-refused-tricount = Schowek zawiera link Tricount. Użyj zamiast tego „Z Tricount”.
import-refused-cut-off = Odpowiedź wygląda na uciętą. Poproś asystenta o plik .json zamiast tekstu.
import-refused-malformed = Tekst jest niepoprawny w wierszu { $line }, w kolumnie { $column }. Często brakuje przecinka lub cudzysłowu. Poproś asystenta ponownie o plik.
import-refused-too-complex = Tekst jest zbyt głęboko zagnieżdżony lub zbyt długi w wierszu { $line }, w kolumnie { $column }.
import-refused-not-counted = To nie jest plik importu Counted.
import-refused-newer-version = Ten plik pochodzi z nowszej wersji: zaktualizuj Counted.
import-refused-unreadable = Nie udało się odczytać pliku. Zapisz go ponownie jako plik .json.
import-clipboard-empty = Schowek nie zawiera tekstu. Skopiuj odpowiedź ponownie. Hasło skopiowane z menedżera haseł nigdy nie jest odczytywane.
import-clipboard-denied = Counted nie może odczytać schowka. Zezwól na wklejanie, gdy pojawi się pytanie, albo wybierz plik.
import-clipboard-denied-ios = Counted nie może odczytać schowka. Zezwól na to w Ustawienia > Counted > Wklejanie z innych aplikacji albo wybierz plik.
import-clipboard-blocked-web = Counted nie może odczytać schowka. Zezwól na dostęp do schowka w ustawieniach tej strony albo wybierz plik.
import-unfinished = Import nie został ukończony. Bilans będzie niepełny, dopóki się nie zakończy.
import-resume = Wznów
import-resume-wrong-file = To nie jest plik, od którego zaczął się ten import. Wybierz ponownie ten sam plik albo skopiuj ten sam tekst.
import-resume-tricount-changed = Ten Tricount zmienił się od początku importu. Opuść projekt i zaimportuj go ponownie.
import-elsewhere = Import trwa na innym urządzeniu. Bilans będzie niepełny, dopóki się nie zakończy. Otwórz projekt ponownie później.
import-finish-anyway = Zakończ mimo to
import-finish-anyway-warning = Może brakować niektórych wpisów. Projekt pokaże bilans tego, co zostało zaimportowane.

### Expenses

save = Zapisz
saving = Zapisywanie…
adding = Dodawanie…
link-copied = Link skopiowany
missing-encryption-key = Brak klucza szyfrowania.
missing-encryption-key-title = Brak klucza szyfrowania
missing-encryption-key-hint = Użyty link nie zawiera klucza potrzebnego do odszyfrowania tego projektu. Użyj pełnego linku udostępnionego przez osobę, która go utworzyła.
project-locked-hint = To urządzenie nie ma klucza do tego projektu. Otwórz jego link udostępniania, aby go odblokować.
expenses-unreadable = Niektórych wpisów nie da się odczytać na tym urządzeniu i nie są wliczone do sum. Zaktualizuj aplikację, aby je zobaczyć.
project-unlock = Odblokuj
project-no-local-data-hint = Zaloguj się, aby po raz pierwszy wczytać dane tego projektu.
project-gone-title = Ten projekt już nie istnieje
project-gone-hint = Został usunięty, gdy opuścił go ostatni członek. Link udostępniania już nie działa, nawet jeśli otworzysz go ponownie.

expense-add = Dodaj wydatek
transfer-add = Dodaj przelew
expense-edit-title = Edytuj wydatek
expense-category = Kategoria
expense-category-auto = Auto · { $emoji }
emoji-picker-label = Emoji
emoji-none = Bez emoji
expense-currency = Waluta kwoty
amount-op-add = Plus
amount-op-subtract = Minus
amount-op-multiply = Razy
amount-op-divide = Podziel
amount-op-equals = Równa się
amount-op-done = Gotowe
expense-rate = Kurs wymiany (opcjonalnie)
expense-rate-hint = Zostaw puste, aby użyć kursu Komisji Europejskiej (InforEuro) za { $month }: 1 { $from } = { $rate } { $to }.
expense-rate-invalid = Wpisz kurs wymiany większy niż 0.
expense-rate-unavailable = Brak automatycznego kursu - wpisz go ręcznie.
expense-delete-title = Usuń wydatek
expense-delete-message = „{ $name }” zostanie trwale usunięty. Tego nie da się cofnąć.
expense-inconsistent-amounts = Kwoty się nie zgadzają
expenses-empty = Brak wydatków
expenses-show-more = Pokaż więcej (pozostało { $count })

expense-type-expense = Wydatek
expense-type-transfer = Przelew
expense-type-gain = Wpływ
expense-type-group = Typ
expense-paid-by = zapłacił(a)
expense-sent-by = wysłał(a)

expense-name-required = Nazwa jest wymagana.
expense-amount-not-positive = Kwota musi być większa niż 0.
expense-amount-unclear = Niejasna kwota. Sprawdź tę na czerwono.
expense-no-payer = Wybierz co najmniej jedną osobę płacącą.
expense-no-debtor = Wybierz co najmniej jedną osobę, która jest dłużna.
expense-invalid-date = Ta data jest nieprawidłowa.
expense-payers-mismatch = Suma płacących wynosi { $sum }, co nie zgadza się z kwotą wydatku ({ $total }).
expense-debtors-mismatch = Suma dłużników wynosi { $sum }, co nie zgadza się z kwotą wydatku ({ $total }).

participants-none = Nikt
participants-everyone = Wszyscy ({ $count })
participants-some = { $count } z { $total }
participants-select-all = Zaznacz wszystkich
participants-by-shares = Według udziałów
split-amounts = Kwoty
participants-remaining = Pozostało { $amount }
participants-over-by = O { $amount } za dużo
participants-who-paid = Kto zapłacił?
participants-who-received = Kto otrzymał?
participants-who-transfers = Kto przelewa?
participants-who-receives = Kto otrzymuje?
participants-for-whom = Dla kogo?

stats-total-expenses = Suma wydatków
stats-my-expenses = Moje wydatki

tab-expenses = Wydatki
tab-balance = Bilans
tab-reimbursements = Rozliczenie
balance-gets-back = Odzyskuje
balance-owes = Ma do oddania
balance-settled = Rozliczeni
reimbursements-empty-title = Wszystko rozliczone!
reimbursements-empty-hint = Propozycje rozliczeń pojawią się tutaj, gdy rachunki się nie zbilansują
reimbursement-owes = { $debtor } jest dłużny { $creditor }
reimbursement-record = Rozlicz
settlement-recorded = Rozliczenie zapisane.
reimbursement-pay-with = Zapłać
reimbursement-pay-shared-by-title = Udostępnione przez { $name }
reimbursement-pay-check-recipient = Przed wysłaniem sprawdź nazwę odbiorcy pokazywaną przez Twoją aplikację.
reimbursement-pay-title = Zapłać { $name }
reimbursements-mine-title = Jesteś dłużny
reimbursements-others-title = Pozostałe zwroty
copy = Kopiuj

user-selection-title = Którym uczestnikiem jesteś?
user-selection-hint = Wybierz swoje imię z listy.
user-selection-required = Wybierz uczestnika.
identity-claimed = Powiązany z kontem
identity-claimed-by = Konto { $name }
identity-taken-repick = Inne konto przejęło uczestnika, którego używałeś. Wybierz innego.
participant-gone-repick = Uczestnik, którego używałeś, został usunięty z tego projektu. Wybierz innego.

edit-project-title = Edytuj projekt
edit-project-new-badge = nowy
edit-project-deferred-new-members = dodanie nowych członków
edit-project-deferred-removals = usunięcie członków
edit-project-offline-deferred = Offline: { $items } zostanie zastosowane po ponownym połączeniu.

export-failed = Eksport nie powiódł się: { $reason }

history-expense-added = Dodano wydatek: { $name }
history-expense-edited = Edytowano wydatek: { $name }
history-expense-deleted = Usunięto wydatek: { $name }
move-expense = Przenieś do projektu
move-expense-title = Przenieś do…
move-current = Bieżący
move-converted = { $currency }, przeliczone po kursie miesiąca
move-note-personal = W następnym kroku wybierzesz, kto zapłacił i za kogo. Wydatek opuści Moje wydatki.
move-note-group = Wydatek opuści { $project } dla wszystkich członków, a bilans grupy zostanie przeliczony. W następnym kroku wybierzesz, kto zapłacił i za kogo.
move-banner = Z { $from } do { $to }
move-submit = Przenieś
move-done = Wydatek przeniesiono do { $project }
history-expense-moved = Wydatek przeniesiono do innego projektu: { $name }
personal-badge = Osobisty
move-members =
    { $count ->
        [one] { $count } członek
        [few] { $count } członków
        [many] { $count } członków
       *[other] { $count } członka
    }
history-project-edited = Edytowano projekt: { $name }
history-name-changed = Nazwa: „{ $from }” → „{ $to }”
history-description-added = Dodano opis: „{ $value }”
history-description-removed = Usunięto opis: „{ $value }”
history-description-changed = Opis: „{ $from }” → „{ $to }”

### Sweep

field-amount = Kwota
expense-name-placeholder = Restauracja, zakupy…
name-suggestions = Sugestie
expense-actions = Akcje wydatku
expense-your-share = Twój udział
expense-your-share-value = Twój udział: { $amount } { $currency }
expense-share-percent = { $percent }%
expense-added-by = Dodane przez { $name }, { $date }
expense-inconsistent-detail = Kwoty się nie zgadzają: zapłacono { $paid }, należne { $owed }, przy wydatku { $total }. Edytuj wydatek, aby to poprawić.
missing-access-key = Brak klucza dostępu. Otwórz ten projekt przez jego link udostępniania.
filter-all = Wszystkie
filter-my-payments = Moje płatności
filter-my-debts = Moje długi
expense-filter-group = Filtr
expenses-search = Szukaj wydatków
expenses-no-match = Brak pasujących wydatków.
expenses-search-open = Szukaj
expenses-search-clear = Wyczyść wyszukiwanie
expenses-search-summary =
    { $count ->
        [one] { $count } wynik
        [few] { $count } wyniki
        [many] { $count } wyników
       *[other] { $count } wyników
    } · { $total } · wszystkie miesiące
participants-shares-for = Udziały: { $name }
participants-amount-for = Kwota: { $name }
participants-unfix = Odblokuj kwotę dla { $name }
reimbursement-add = Dodaj rozliczenie
project-forget = Usuń z mojej listy
project-history-title = Historia
history-kind-add = Dodano
history-kind-delete = Usunięto
history-kind-edit = Edytowano
export = Eksportuj
export-json = Eksportuj JSON
export-csv = Eksportuj CSV
share-link = Udostępnij
copy-link = Kopiuj link
in-app-browser = Kontynuuj w swojej przeglądarce: ta aplikacja może utracić projekt.
copy-link-failed = Nie udało się skopiować linku
open-in-app = Otwórz w aplikacji
not-found-title = Nie znaleziono strony
not-found-back = Wróć do projektów

### Charts

charts-period = Okres
period-all = Wszystko
period-month = Miesiąc
period-3months = 3 mies.
period-year = Rok
period-custom = Własny
charts-tab-categories = Kategorie
charts-tab-trends = Trendy
charts-total-spent = Wydano łącznie
charts-avg-per-person = Śr. na osobę
charts-expense-count =
    { $count ->
        [one] { $count } wydatek
        [few] { $count } wydatki
        [many] { $count } wydatków
       *[other] { $count } wydatków
    }
charts-nothing-to-show = Nic do pokazania
charts-my-share-skipped =
    { $count ->
        [one] 1 projekt nie jest liczony - nie wybrano uczestnika lub nie udało się wczytać jego danych.
        [few] { $count } projekty nie są liczone - nie wybrano uczestnika lub nie udało się wczytać ich danych.
        [many] { $count } projektów nie jest liczonych - nie wybrano uczestnika lub nie udało się wczytać ich danych.
       *[other] { $count } projektów nie jest liczonych - nie wybrano uczestnika lub nie udało się wczytać ich danych.
    }

### Categories

category-food = Jedzenie
category-transport = Transport
category-accommodation = Nocleg
category-leisure = Rozrywka
category-shopping = Zakupy
category-services = Usługi
category-parties-gifts = Imprezy i prezenty
category-other = Inne
categories-manage = Zarządzaj kategoriami
categories-title = Kategorie
categories-yours = Twoje kategorie
categories-builtin = Domyślne
categories-add = Dodaj kategorię
categories-in-parent = w kategorii { $parent }
categories-renamed-from = zmieniona nazwa · pierwotnie { $name }
categories-hidden-hint = ukryta · jej wydatki trafiają do kategorii { $other }
categories-always-shown = zawsze widoczna
categories-hidden = Ukryta
categories-new = Nowa kategoria
categories-edit = Edytuj kategorię
categories-parent = Liczona w kategorii
categories-parent-hint = W statystykach wszystkich twoich projektów { $name } liczy się do kategorii { $parent }.
categories-create = Utwórz
categories-hide = Ukryj tę kategorię
categories-hide-hint = Jej wydatki pojawiają się w kategorii { $other } dla wszystkich członków.
categories-delete-title = Usunąć „{ $name }”?
categories-delete-body = Wydatki z tej kategorii ({ $count }) wracają do kategorii { $parent }. Żaden wydatek nie zostanie usunięty.
categories-delete-body-unknown = Jej wydatki wracają do kategorii { $parent }. Żaden wydatek nie zostanie usunięty.
categories-delete-warning = Kategoria zniknie dla wszystkich członków projektu.
categories-summary-created = Utworzone: { $count }
categories-summary-renamed = Ze zmienioną nazwą: { $count }
categories-summary-hidden = Ukryte: { $count }
categories-summary-default = Brak własnych kategorii
categories-offline = Kategoriami można zarządzać tylko online. Połącz się ponownie i spróbuj jeszcze raz.
categories-error-too-many = Projekt może mieć najwyżej 20 własnych kategorii.
categories-error-full = Ten projekt osiągnął limit kategorii.
categories-error-name = Nadaj kategorii nazwę.
categories-error-missing = Ta kategoria w międzyczasie się zmieniła. Zamknij i spróbuj ponownie.
history-category-created = Utworzono kategorię: { $name }
history-category-edited = Edytowano kategorię: { $name }
history-category-deleted = Usunięto kategorię: { $name }
default-shares-title = Domyślny podział
default-shares-caption = Domyślne udziały przy dodawaniu wydatku
default-shares-less = O jeden udział mniej dla: { $name }
default-shares-more = O jeden udział więcej dla: { $name }
default-shares-count =
    { $count ->
        [one] { $count } udział
        [few] { $count } udziały
        [many] { $count } udziałów
       *[other] { $count } udziałów
    }
charts-project = Projekt
charts-all-projects = Wszystkie projekty
charts-date-from = Od
charts-date-to = Do
charts-total = Razem
charts-tab-people = Osoby
charts-tab-projects = Projekty
charts-scope = Czyje wydatki
charts-scope-group = Grupa
charts-scope-me = Ja
charts-currency = Waluta
charts-my-share = Mój udział
charts-share-of-total = { $pct }% z { $total }
charts-i-paid = Zapłaciłem
charts-paid-more = { $amount } więcej niż mój udział
charts-paid-less = { $amount } mniej niż mój udział
charts-paid-even = Dokładnie mój udział
charts-part-title = Twoja część każdej kategorii
charts-part-desc = Szare to wydatki grupy, kolor to to, co zużyłeś.
charts-breakdown-title = Podział według kategorii
charts-breakdown-desc = Dotknij fragmentu lub wiersza, aby zobaczyć wydatki.
charts-of-total = { $amount } z { $total }
charts-show-all = Pokaż wszystko ({ $count })
charts-show-less = Pokaż mniej
charts-spend-title = Wydatki w czasie
charts-group-by = Grupuj według
bucket-day = Dzień
bucket-week = Tydzień
bucket-month = Miesiąc
charts-avg = śr.
charts-cat-title-day = { $category }, dzień po dniu
charts-cat-title-week = { $category }, tydzień po tygodniu
charts-cat-title-month = { $category }, miesiąc po miesiącu
charts-cat-desc = Wybierz kategorię, aby śledzić ją w czasie.
charts-running-title = Suma narastająco
charts-running-desc = Od { $date }.
charts-avg-per-day = { $amount } / dzień średnio
charts-avg-per-week = { $amount } / tydzień średnio
charts-avg-per-month = { $amount } / miesiąc średnio
charts-people-title = Kto dźwigał grupę
charts-people-desc = Ile każdy zapłacił, obok tego, ile zużył.
charts-paid = Zapłacone
charts-fair-share = Uczciwy udział
charts-you = (Ty)
charts-net-more = zapłacił więcej
charts-net-less = zapłacił mniej
charts-balance-title = Twoje saldo w czasie
charts-balance-desc = Nad linią grupa jest Ci winna. Pod nią Ty jesteś winien grupie.
charts-owed = Należy Ci się
charts-owe = Jesteś winien
charts-projects-title = Twój udział według projektu
charts-projects-desc = Sumy są liczone osobno dla każdej waluty.
history-empty = Brak zdarzeń
history-by = { $name }
not-found-hint = Ta strona nie istnieje lub została przeniesiona.
payers-title-paid-by = Zapłacił(a)
payers-title-sender = Nadawca
payers-title-received-by = Otrzymał(a)
gain-rule-notice = Od teraz osoba, która otrzymuje wpływ, jest winna pozostałym ich część. Salda w tej grupie się zmieniły, a rozliczona grupa może znów pokazywać długi: rozlicz je przelewem.
gain-rule-notice-dismiss = Rozumiem
debtors-title-debtors = Dłużni
debtors-title-recipients = Odbiorcy
debtors-title-beneficiaries = Beneficjenci
debtors-title-for = Dla
debtors-title-recipient = Odbiorca
expense-split-between = podzielone między { $count }
expense-people =
    { $count ->
        [one] { $count } osoba
        [few] { $count } osoby
        [many] { $count } osób
       *[other] { $count } osoby
    }

### Welcome

welcome-title = Twoje rachunki to nie czyjaś sprawa.
welcome-subtitle = Dziel wydatki ze znajomymi.
welcome-note = Za darmo. Bez zakładania konta. Bez reklam.
welcome-link-title = Jeden link i wszyscy są w grze.
welcome-link-body = Nikt nie musi zakładać konta.
welcome-link-account = Konto? Nigdy nie jest obowiązkowe. Służy do odnajdywania projektów na innym urządzeniu, zapraszania znajomych z aplikacji i udostępniania Twoich danych do płatności.
welcome-demo-project = Weekend w Lyonie
welcome-private-title = Nikt nie może odczytać Twoich rozliczeń. Nawet my.
welcome-private-body = Imiona, kwoty, projekty: wszystko jest szyfrowane na Twoim urządzeniu. Tylko Ty masz klucz.
welcome-private-names = Imiona
welcome-private-amounts = Kwoty
welcome-private-projects = Projekty
welcome-scan-title = Zrób zdjęcie paragonu.
welcome-scan-body = Kwota, data i kategoria uzupełniają się same. Wszystko dzieje się na Twoim telefonie. Zdjęcie nie jest przechowywane.
welcome-eu-title = 100% europejskie
welcome-no-ads = Bez reklam
welcome-no-trackers = Bez śledzenia
welcome-step = Krok { $current } z { $total }
welcome-next = Dalej
welcome-skip = Pomiń
welcome-start = Zaczynamy
welcome-how-it-works = Jak to właściwie działa?

### Help

help-intro = Częste pytanie? Dotknij, aby rozwinąć odpowiedź.
help-create-project-q = Jak utworzyć projekt?
help-create-project-a = Na ekranie głównym dotknij przycisku + na dole. Nadaj projektowi nazwę, wybierz walutę i gotowe.
help-add-participants-q = Jak dodać uczestników?
help-add-participants-a = Otwórz projekt i dodaj uczestników z listy członków. Każdy uczestnik może płacić za wydatek lub być za niego dłużny.
help-share-project-q = Jak udostępnić projekt?
help-share-project-a = Udostępnij adres URL projektu (ten z paska adresu). Każdy, kto ma link, może przeglądać i edytować projekt.
help-add-expense-q = Jak dodać wydatek?
help-add-expense-a = W projekcie dotknij +, wpisz kwotę, wskaż, kto zapłacił i między kogo podzielić. Możesz też wybrać datę inną niż dzisiejsza.
help-types-q = Czym różni się wydatek, przelew i wpływ?
help-types-expense = - zakup dokonany przez jedną osobę i podzielony między kilka.
help-types-transfer = - zwrot od jednej osoby do drugiej, bez podziału.
help-types-gain = - otrzymane pieniądze (zwrot, prezent), które należą do kilku osób: kto je otrzymał, jest winien pozostałym ich część.
help-gain-filter-q = Gdzie znajdę wpływ w filtrach?
help-gain-filter-a = Wpływ otrzymany przez ciebie jest w „Moje długi”: oddajesz pozostałym ich część. Wpływ, w którym masz udział, jest w „Moje płatności”.
help-past-date-q = Czy mogę datować wydatek wstecz?
help-past-date-a = Tak, pole daty jest dowolne. Czas utworzenia wpisu jest przechowywany osobno.
help-who-owes-q = Jak Counted ustala, kto ile jest dłużny?
help-who-owes-a = Counted oblicza saldo netto każdego uczestnika (ile wyłożył minus ile jest dłużny), a następnie proponuje najkrótszą serię przelewów, która rozlicza wszystkich.
help-minimal-transfers-q = Dlaczego liczba proponowanych przelewów jest minimalna?
help-minimal-transfers-a = Algorytm najpierw paruje salda, które dokładnie się znoszą, a potem przechodzi przez resztę od największego wierzyciela do największego dłużnika. Efekt: mniej przelewów, by wszystko rozliczyć.
help-import-tricount-q = Jak zaimportować projekt z Tricount?
help-import-tricount-a = Na ekranie głównym dotknij przycisku „+” na dole, a następnie
help-import-tricount-b = Wklej link udostępniania Tricounta, który chcesz zaimportować.
help-import-json-q = Jak zaimportować wydatki z innej aplikacji lub arkusza kalkulacyjnego?
help-import-json-a = Counted odczytuje plik JSON w swoim formacie importu, a asystent AI może go napisać na podstawie niemal wszystkiego. Dotknij „+”, potem „Importuj projekt” i „Kopiuj polecenie dla asystenta AI” albo wybierz plik, który już masz.
help-encryption-q = Czy moje dane są zaszyfrowane?
help-encryption-a = Tak. Counted łączy dwie gwarancje:
help-encryption-e2ee-term = Szyfrowanie end-to-end
help-encryption-e2ee-def = - wszystko między Tobą a serwerem podróżuje zaszyfrowane.
help-encryption-zero-term = Zero dostępu
help-encryption-zero-def = - szyfrujesz dane przed wysłaniem, a serwer przechowuje wyłącznie szyfrogram. Nie mamy jak go odczytać.
help-encryption-see = Szczegóły znajdziesz w
help-forgot-password-q = Co się stanie, jeśli zapomnę hasła?
help-forgot-password-warning = Nikt nie odzyska go za Ciebie.
help-forgot-password-a = Twoje hasło chroni Twoje klucze szyfrowania i nigdy nie jest do nas wysyłane: nikt - łącznie z nami - nie odszyfruje Twoich projektów za Ciebie. Przechowuj je bezpiecznie, najlepiej w menedżerze haseł.
help-forgot-password-recovery = Klucz odzyskiwania z Ustawień pozwala ci wybrać nowe hasło i odzyskać wszystko. Bez klucza odzyskiwania zapomniane hasło usuwa Twoje preferencje, dane do płatności i kody znajomych.
help-archive-delete-q = Jak zarchiwizować lub usunąć projekt?
help-archive-delete-a = Na ekranie projektu otwórz menu i wybierz
help-archive-delete-b = aby go ukryć, zachowując go. Projekt jest usuwany na dobre, gdy opuści go ostatni członek.
help-delete-account-q = Jak usunąć konto?
help-delete-account-a = Otwórz Ustawienia i użyj „Usuń moje konto”. Jest to natychmiastowe i nieodwracalne.
help-contact = Inne pytanie? Napisz do nas na

# Receipt scanning (mobile only)
expense-scan = Zeskanuj paragon
scan-in-progress = Odczytywanie paragonu…
scan-error-capture = Nie udało się zrobić zdjęcia. Spróbuj ponownie lub wpisz wydatek ręcznie.
scan-error-unreadable = Nic czytelnego na tym paragonie. Wpisz wydatek ręcznie.
scan-check-amount = Sprawdź sumę - nie była wyraźnie wydrukowana.
scan-take-photo = Zrób zdjęcie
scan-choose-photo = Wybierz zdjęcie
expense-converted-from = Zapłacono { $amount } { $from } · 1 { $from } = { $rate } { $to }
project-currency = Waluta
project-currency-locked = Waluta jest ustalana przy tworzeniu projektu.
currency-search = Szukaj waluty

update-required-title = Wymagana aktualizacja
update-required-body = Ta wersja Counted jest za stara, by komunikować się z serwerem. Zaktualizuj ją, aby dalej korzystać z aplikacji.
update-required-button = Aktualizuj

notifications-label = Powiadomienia
notifications-title = Powiadomienia
notifications-empty = Nic nowego
notifications-reminder = Masz do oddania { $amount } w { $project }

friends-title = Znajomi
friends-signedout-title = Zaproś znajomych bez linku
friends-add-title = Dodaj znajomego
friends-add-from-project = Dodaj do znajomych
friends-status-friend = Znajomi
friends-status-sent = Wysłane
friends-request-sent = Zaproszenie wysłane
friends-no-account-key = Zaloguj się ponownie, aby zarządzać znajomymi na tym urządzeniu.
friends-incoming-title = Zaproszenia
friends-accept = Przyjmij
friends-decline = Odrzuć
friends-list-title = Moi znajomi
friends-remove = Usuń
friends-remove-confirm-title = Usuń znajomego
friends-remove-confirm-message = { $email } nie będzie już wśród Twoich znajomych, a Ty wśród jego. Każde z was może później wysłać nowe zaproszenie.
friends-no-key = Jeszcze niegotowe
friends-key-mismatch = Serwer wysłał dla twojego konta klucz publiczny, który nie pasuje do twojego klucza prywatnego. Twój kod bezpieczeństwa jest ukryty, a zaproszenia są wyłączone na tym urządzeniu: ktoś może manipulować serwerem.
keypair-mismatch = Klucze, które serwer przysłał dla twojego konta, nie zgadzają się z tymi na tym urządzeniu. Zaproszenia i zmiany klucza są tu wyłączone, dopóki się nie zgodzą: ktoś może manipulować serwerem.
friends-outgoing-title = Wysłane
friends-notify = Daj znać wiadomością
friends-notify-message = Przechodzę na Counted dla naszych wspólnych wydatków. Darmowa rejestracja na https://counted.fr z adresem { $email }: czeka tam moje zaproszenie do znajomych.
friends-notify-copied = Skopiowano wiadomość
friends-notify-copy-failed = Nie udało się skopiować wiadomości
guests-hint-later = Później
invite-friends-title = Zaproś znajomych
invite-friends-hint = Klucz projektu jest szyfrowany dla każdego znajomego na tym urządzeniu. Serwer nigdy go nie widzi.
invite-friends-empty = Nie ma jeszcze znajomych do zaproszenia.
invite-friends-button = Zaproś
invite-sent = { $count ->
    [one] Zaproszenie wysłane
    [few] Wysłano { $count } zaproszenia
    [many] Wysłano { $count } zaproszeń
   *[other] Wysłano { $count } zaproszeń
}
invitation-badge = Zaproszenie
invitation-to = Dołącz do „{ $name }”
invitation-to-unnamed = Dołącz do projektu
invitation-unreadable = Tego zaproszenia nie można otworzyć na tym urządzeniu
invitation-from = Od { $email }
invitation-accept = Dołącz
invitation-decline = Odrzuć

# Participants in the create and edit modals, and the "who are you?" picker - see
# docs/plans/friends.md §11.
participants-you-badge = Ty
participants-others = Pozostali uczestnicy
participants-removed = Usunięci
participant-restore = Przywróć
participants-duplicate = „{ $name }” jest już na liście.
participants-input-label = Dodaj znajomego lub wpisz imię
participants-input-placeholder = Znajomy lub dowolne imię
participants-suggest-friend = Znajomy · dołączy jako „{ $name }”, dostanie zaproszenie
participants-suggest-not-ready = Znajomy · jeszcze niegotowy
participants-suggest-guest = Dodaj „{ $text }”
participants-suggest-guest-sub = Gość
participants-friends = Twoi znajomi
participants-all-friends = Wszyscy znajomi
participants-invite-badge = Zaproś
participants-guest-badge = Gość
participants-rename = Zmień nazwę: { $name }
participants-remove = Usuń: { $name }
participants-rename-label = Nowe imię
participants-rename-save = Zapisz imię
participants-rename-hint = Imię, które wszyscy widzą w tym projekcie. Zaproszenie nadal trafi na { $email }.
participants-invited-badge = Zaproszony
participants-invited-sub = { $email } · jeszcze nie przyjęte
participants-invited-pending = Zaproszenie jeszcze nie przyjęte
participants-unlinked = Niepowiązany z kontem
add-project-create-invite = Utwórz i zaproś: { $count }
edit-project-save-invite = Zapisz i zaproś: { $count }
edit-project-you-are = W tym projekcie jesteś { $name }
edit-project-no-identity = Nie wybrano jeszcze, kim jesteś
edit-project-switch = Zmień
edit-project-choose = Wybierz
invite-failed = Nie udało się wysłać tych zaproszeń: { $emails }
invite-waiting = Ci znajomi muszą raz otworzyć Counted, zanim będzie można ich zaprosić: { $emails }
key-offer-title = Otworzyć { $name }?
key-offer-body = Masz nowy dostęp do tego projektu. Przyjmij go, jeśli pochodzi od kogoś, kogo znasz.
key-offer-use = Otwórz
invite-again = Zaproś ponownie
friend-picker-title = Dodaj znajomych
user-selection-invited-hint = { $email } zaprasza Cię do „{ $project }”.
user-selection-suggested = Sugerowane
user-selection-suggested-sub = { $email } dodał(a) Cię pod tym imieniem
user-selection-confirm-as = To ja: { $name }
user-selection-missing = Nie ma tu Twojego imienia? Poproś uczestnika, by dodał Cię w ustawieniach projektu.

## Wydatki cykliczne

repeat-label = Powtarzaj
repeat-none = Nie powtarza się
repeat-weekly = Co tydzień
repeat-biweekly = Co 2 tygodnie
repeat-monthly = Co miesiąc
repeat-quarterly = Co 3 miesiące
repeat-yearly = Co rok
repeat-every-weeks = Co { $count } tyg.
repeat-every-months = Co { $count } mies.
repeat-every-years = Co { $count } lat(a)
repeat-custom = Niestandardowo…
repeat-every = Co
repeat-unit-weeks = tyg.
repeat-unit-months = mies.
repeat-unit-years = lat(a)
repeat-on-weekday = w dniu: { $weekday }
repeat-on-day = { $day }. dnia miesiąca
repeat-on-day-month = { $day } { $month }
repeat-month-end = W krótszych miesiącach wypada w ostatni dzień.
repeat-ends = Koniec
repeat-ends-never = Nigdy
repeat-ends-on = W dniu
repeat-ends-after = Po
repeat-fewer = Mniej
repeat-more = Więcej
repeat-last-on = ostatni: { $date }
repeat-variable = Kwota zmienia się za każdym razem
repeat-variable-hint = Każdy jest dodawany z ostatnią kwotą i oznaczany „do potwierdzenia”.
repeat-done = Gotowe
repeat-no-end = Bez końca
repeat-until = Do { $date }
repeat-occurrences = Liczba powtórzeń: { $count }
repeat-offline = Wymaga połączenia. Sam wydatek nadal można dodać.
repeat-foreign = Powtarza się jako { $amount } { $currency }, przeliczone raz po dzisiejszym kursie. Dostaniesz ostrzeżenie, jeśli kurs zmieni się o ponad 5%.
repeat-backfill = Zaczyna się w przeszłości. Wydatki dodane teraz: { $count }.
add-and-repeat = Dodaj i powtarzaj
weekday-1 = poniedziałek
weekday-2 = wtorek
weekday-3 = środa
weekday-4 = czwartek
weekday-5 = piątek
weekday-6 = sobota
weekday-7 = niedziela
recurring-title = Wydatki cykliczne
recurring-strip = Wydatki cykliczne: { $count }
recurring-next = Następny: { $name }, { $date }
recurring-to-confirm = Do potwierdzenia: { $count }
recurring-per-month = Miesięcznie, ok.
recurring-your-share = Twój udział
recurring-active = Aktywne
recurring-paused = Wstrzymane
recurring-finished = Zakończone
recurring-paid-by = płaci: { $name }
recurring-next-on = Następny: { $date }
recurring-progress = { $done } z { $total }
recurring-rate-badge = Kurs zmienił się o { $percent }%
recurring-empty = Nic się jeszcze nie powtarza. Wybierz „Powtarzaj” przy dodawaniu wydatku: czynsz, subskrypcje, rachunki.
recurring-next-ones = Kolejne
recurring-added-so-far = Dodane dotąd
recurring-set-up-by = Utworzył(a)
recurring-pause = Wstrzymaj
recurring-resume = Wznów
recurring-stop = Zakończ powtarzanie
recurring-stop-title = Zakończyć „{ $name }”?
recurring-stop-message = Przestanie się powtarzać. Już dodane wydatki zostają.
recurring-resume-title = Wznowić „{ $name }”?
recurring-resume-message = Następny: { $date }. Daty pominięte w czasie wstrzymania nie zostaną dodane.
recurring-edit-title = Edytuj wydatek cykliczny
recurring-edit-banner = Zmiany obowiązują od { $date }. Już dodane wydatki pozostają bez zmian.
recurring-next-on-label = Następny
recurring-next-too-early = Następna data musi być późniejsza niż ostatni dodany wydatek.
recurring-use-stop = Aby go zakończyć, użyj „Zakończ powtarzanie” w wydatku cyklicznym.
recurring-drift = Kurs { $currency } zmienił się o { $percent }% od utworzenia. Każdy jest nadal dodawany jako { $amount } { $project_currency } (1 { $currency } = { $rate }). Po dzisiejszym kursie byłoby to { $today_amount } { $project_currency }.
recurring-use-rate = Użyj dzisiejszego kursu
recurring-keep = Zachowaj { $amount } { $currency }
recurring-added = Dodane wydatki cykliczne: { $count }
recurring-blocks-removal = Nie można jeszcze usunąć: { $name }. Uczestnik należy do: { $rules }. Usuń { $name } z tych wydatków lub je zakończ, potem zapisz ponownie.
history-recurring-added = Dodano automatycznie: { $name } ({ $date })
history-recurring-created = Utworzono wydatek cykliczny: { $name }
history-recurring-edited = Edytowano wydatek cykliczny: { $name }
history-recurring-paused = Wstrzymano wydatek cykliczny: { $name }
history-recurring-resumed = Wznowiono wydatek cykliczny: { $name }
history-recurring-stopped = Zakończono wydatek cykliczny: { $name }
occurrence-recurring = Wydatek cykliczny
occurrence-auto = Dodany automatycznie przez wydatek cykliczny.
occurrence-auto-next = Dodany automatycznie przez wydatek cykliczny. Następny: { $date }.
occurrence-auto-stopped = Dodany automatycznie przez wydatek cykliczny, który został już zakończony.
occurrence-manage = Zarządzaj
estimate-badge = Do potwierdzenia
planned-badge = Planowane
catch-up-add = Dodaj: { $day }
evening-reminder-offer = Przypomnienie o { $time }?
evening-reminder-no = Nie, dzięki
evening-reminder-yes = Tak
evening-reminder-title = Wieczorne przypomnienie
evening-reminder-time = Godzina przypomnienia
evening-reminder-text = Jakiś wydatek dzisiaj?
category-parts-title = Kilka kategorii
category-parts-single = Tylko jedna
category-parts-add = Kategoria
category-parts-too-much = Kategorie razem osiągają lub przekraczają całą kwotę.
category-parts-row =
    { $category } · { $count } { $count ->
        [few] kategorie
       *[other] kategorii
    }
wallets-title = Karty i konta
wallets-unspecified = Nie podano
wallets-groups = Grupy
wallets-error-too-many = Najwyżej osiem: najpierw coś zarchiwizuj.
wallet-sheet-title = Karta lub konto
wallet-deferred = Karta obciążeniowa
wallet-debit-day = Pobierane dnia
wallet-debit-on = Do pobrania { $day } { $month }
wallet-paid-with = Zapłacono z
wallet-archive = Archiwizuj
wallets-offline = Kartami i kontami można zarządzać tylko online. Połącz się ponownie i spróbuj jeszcze raz.
wallets-error-name = Nadaj nazwę.
wallets-error-missing = To się w międzyczasie zmieniło. Zamknij i spróbuj ponownie.
history-wallet-added = Dodano kartę lub konto: { $name }
history-wallet-edited = Edytowano kartę lub konto: { $name }
history-wallet-archived = Zarchiwizowano kartę lub konto: { $name }
expense-pending = Oczekuje
estimate-title = Kwota do potwierdzenia.
estimate-body = Dodany z poprzednią kwotą. Wpisz prawdziwą, gdy ją poznasz.
estimate-confirm = Potwierdź kwotę
apply-to = Zastosuj do
apply-this-only = Tylko tego wydatku
apply-and-next = Tego i następnych
apply-and-next-hint = Wydatek cykliczny zmienia się od { $date }
apply-rule-failed = Wydatek został zapisany, ale wydatek cykliczny nie został zmieniony.
occurrence-delete-message = „{ $name }” z dnia { $date } zostanie trwale usunięty. Powtarzanie trwa dalej, a ta data nie wróci.
occurrence-delete-one = Usuń tylko ten
occurrence-delete-stop = Usuń i zakończ powtarzanie
error-recurring-clock = Zegar tego urządzenia się spieszy. Sprawdź datę i godzinę.
error-recurring-not-found = Ten wydatek cykliczny już nie istnieje.
error-recurring-stale = Ktoś w międzyczasie zmienił ten wydatek cykliczny. Został wczytany ponownie: sprawdź go i zapisz jeszcze raz.
error-too-many-recurring = Ten projekt ma już 50 wydatków cyklicznych. Zakończ niepotrzebny, aby dodać nowy.
error-user-in-recurring = Ten uczestnik należy do wydatku cyklicznego. Najpierw usuń go stamtąd lub zakończ wydatek.

home-owed-to-you = Należy ci się
home-you-owe = Jesteś winien
home-details-show = Pokaż szczegóły
home-details-hide = Ukryj szczegóły
home-all-settled = Wszystko rozliczone
home-pay = Zapłać
home-remind = Przypomnij
home-remind-message = Małe przypomnienie: w { $project } zostały jeszcze zwroty do rozliczenia.
home-remind-sent = Przypomnienie wysłane
home-row-owed = należy ci się
home-row-owe = jesteś winien
home-row-settled = Rozliczone
home-row-quits = U ciebie rozliczone
home-row-pending =
    { $count ->
        [one] { $count } oczekujący zwrot
        [few] { $count } oczekujące zwroty
        [many] { $count } oczekujących zwrotów
       *[other] { $count } oczekującego zwrotu
    }
home-totals-partial = Bez projektów bez kursu wymiany
error-account-key-changed = Klucz twojego konta zmienił się na innym urządzeniu. Zaloguj się ponownie, aby kontynuować.
settings-security = Bezpieczeństwo
settings-change-password-hint = Twoje projekty i dane pozostają bez zmian. Twoje inne urządzenia zostaną wylogowane.
change-password-title = Zmień swoje hasło
change-password-current = Obecne hasło
change-password-new = Nowe hasło
change-password-confirm = Potwierdź nowe hasło
change-password-mismatch = Dwa nowe hasła nie są takie same.
change-password-submit = Zmień hasło
change-password-submitting = Zmieniam…
change-password-done = Hasło zmienione. Twoje inne urządzenia zostały wylogowane.
error-rotation-incomplete = Twoje konto zmieniło się w międzyczasie. Spróbuj ponownie.
error-key-lifecycle-unavailable = Jeszcze niedostępne: najpierw wszyscy potrzebują najnowszej wersji aplikacji.
compromised-title = Zmień hasło i klucze
compromised-body = Twoje hasło i klucze konta zostaną zastąpione, a wszystkie inne urządzenia wylogowane. Twoi znajomi zobaczą zmianę twojego kodu bezpieczeństwa: porównajcie go ponownie.
compromised-switch = Moje hasło mogło wyciec
compromised-switch-hint = Zastępuje też klucze twojego konta.
compromised-recovery-note = Dostaniesz nowy klucz odzyskiwania.
compromised-submit = Zastąp hasło i klucze
compromised-done = Hasło i klucze konta zastąpione. Poproś znajomych o porównanie nowego kodu bezpieczeństwa.
friends-code-matches = Kod się zgadza
friends-code-trusted = Kod potwierdzony.
settings-recovery-key = Klucz odzyskiwania
settings-recovery-key-pending = Nowy klucz zastąpi go { $when }. To nie ty? Anuluj obecnym kluczem.
settings-recovery-key-pending-new = Twój nowy klucz obowiązuje od { $when }.
recovery-key-cancel-replacement = Anuluj nowy klucz
recovery-key-title = Twój klucz odzyskiwania
recovery-key-body = Zapisz go lub zachowaj tam, gdzie tylko ty masz dostęp. Counted nie może pokazać go ponownie ani odzyskać za ciebie.
recovery-key-copy = Kopiuj
recovery-key-copied = Skopiowano
recovery-key-save = Zapisz jako plik
recovery-key-print = Drukuj
recovery-key-next = Dalej
recovery-key-confirm-last = Aby sprawdzić, czy klucz został poprawnie skopiowany, wpisz jego 4 ostatnie znaki.
recovery-key-confirm-mismatch = Znaki się nie zgadzają. Sprawdź je i spróbuj ponownie.
recovery-key-password-body = Wpisz hasło, aby zapisać klucz na koncie.
recovery-key-submit = Zapisz klucz
recovery-key-done = Klucz odzyskiwania zapisany.
recovery-key-replacement-done = Nowy klucz zapisany. Zastąpi obecny za 72 godziny; do tego czasu obecny nadal działa.
recovery-key-field = Klucz odzyskiwania
recovery-key-file-intro = Klucz odzyskiwania Counted
recovery-key-cancel-done = Nowy klucz został anulowany.
recovery-check-body = Wpisz lub wklej swój klucz odzyskiwania jeden raz.
recovery-check-open-file = Otwórz plik
recovery-check-done = Gotowe
compromised-new-key = Zapisz teraz nowy klucz odzyskiwania: zastępuje stary.
pending-reset-title = Poproszono o reset
pending-reset-body = Wejdzie w życie { $when }. To nie ty? Anuluj swoim hasłem.
pending-reset-cancel = Anuluj reset
pending-reset-cancelled = Reset został anulowany.
undelivered-notice-title = E-mail bezpieczeństwa nie został wysłany
undelivered-password-changed = Twoje hasło zostało zmienione
undelivered-recovery-key-set = Utworzono klucz odzyskiwania
undelivered-recovery-key-replacement = Poproszono o nowy klucz odzyskiwania
undelivered-reset-requested = Poproszono o reset konta
undelivered-reset-cancelled = Reset anulowany
undelivered-account-recovered = Konto odzyskane
undelivered-reset-undone = Konto przywrócone
undelivered-account-disabled = Konto wyłączone
login-forgot = Nie pamiętasz hasła?
forgot-title = Nie pamiętasz hasła
forgot-body = Wpisz swój e-mail. Jeśli ma konto, wyślemy link do wyboru nowego hasła.
forgot-submit = Wyślij link
forgot-sent = Jeśli ten adres ma konto, link jest w drodze. Wygaśnie za 24 godziny.
reset-title = Odzyskaj swoje konto
reset-with-key-body = Wpisz klucz odzyskiwania i nowe hasło: wszystko wróci tak, jak było.
reset-submit-key = Odzyskaj moje konto
reset-no-key = Nie mam klucza odzyskiwania
reset-without-key-title = Zresetuj bez klucza odzyskiwania
reset-without-key-body = Twoje konto zacznie od nowa z nowym hasłem za 72 godziny. Projekty wrócą z twoich urządzeń i linków udostępniania; ustawienia, dane płatności i kody znajomych nie. Do tego czasu obecne hasło działa i może anulować reset.
reset-name = Twoje imię
reset-submit-request = Zresetuj moje konto
reset-requested = Gotowe. Nowe hasło zadziała od { $when }. Do tego czasu obecne hasło działa i może to anulować.
reset-pending-already = Reset już czeka do { $when }. Nowa prośba zaczyna 72 godziny od nowa.
recovered-done = Odzyskano konto. Inne urządzenia zostały wylogowane.
session-ended = Sesja wygasła. Zaloguj się ponownie: twoje projekty nadal tu są.
login-reset-undoable = To hasło zostało zastąpione resetem w ciągu ostatnich 30 dni. Jeśli o to nie prosiłeś, cofnij to: konto wróci takie, jakie było.
login-undo-reset = Cofnij reset
reset-undone = Reset został cofnięty. Konto jest takie jak wcześniej.
error-reset-pending = Nowe hasło zadziała, gdy reset wejdzie w życie, 72 godziny po prośbie.
error-reset-blocks-key-change = Reset tego konta oczekuje. Ta zmiana znowu zadziała, gdy reset wejdzie w życie lub zostanie anulowany.
error-account-disabled = To konto usunięto wkrótce po resecie i czeka na wymazanie. Poprzednie hasło nadal może cofnąć reset.
error-deletion-held = Resetowanie lub zmiana klucza oczekuje na realizację. Aby usunąć teraz, wpisz klucz odzyskiwania sprzed tej zmiany.
error-recovery-key-invalid = Ten klucz odzyskiwania nie otwiera tego konta.
error-recovery-key-held = Ten nowy klucz nie jest jeszcze aktywny.
error-project-key-required = Ten projekt wymaga swojego klucza. Otwórz go ponownie z linku udostępniania.
names-or = { $first } lub { $last }
participants-admin-badge = Admin
edit-project-succession = Jeśli projekt zostanie bez admina, rolę przejmuje osoba z kontem, która należy do niego najdłużej.
member-sheet-account = Członek z kontem
member-actions = Działania: { $name }
member-make-admin = Nadaj rolę admina
member-make-admin-hint = Zyska możliwość zmiany klucza projektu i usuwania osób.
member-made-admin = { $name } ma teraz rolę admina.
group-security = Bezpieczeństwo projektu
group-security-admin = Bezpieczeństwo projektu · masz rolę admina
group-rotate = Zmień klucz projektu
group-rotate-hint = Jeśli link do projektu wyciekł: osoby ze starym linkiem stracą dostęp do projektu.
group-remove = Usuń kogoś z projektu
group-remove-hint = Odbiera dostęp i jednocześnie zmienia klucz.
group-admins-only = Tylko dla adminów.
group-admins-only-account = Tylko dla adminów, którzy mają konto.
group-ask-admin = Poproś admina projektu: { $names }.
group-ask-admins = Poproś adminów projektu: { $names }.
group-ask-an-admin = Poproś jednego z adminów projektu.
group-with-account = Z kontem
group-free = Za darmo
group-sign-in-hint = Admin projektu ({ $names }) może potem nadać ci tę rolę.
group-sign-in-hint-any = Admin projektu może potem nadać ci tę rolę.
group-no-admin = Ten projekt nie ma admina, więc jego klucza nie można zmienić.
group-hide = Ukryj kogoś
group-hide-hint = Ukrywa tę osobę na listach bez odbierania dostępu: link i klucz nadal działają.
group-recreate-hint = Ten projekt nie ma admina. Aby kogoś usunąć, utwórz nowy projekt.
group-recreate = Utwórz nowy projekt
group-no-admin-yet = Ten projekt nie ma jeszcze admina.
group-creator-hint = Tylko ty możesz zostać adminem tego projektu, zakładając konto.
group-creator-elsewhere-hint = Adminem projektu może zostać tylko osoba, która go utworzyła, zakładając konto. W przeciwnym razie utwórz nowy projekt, aby kogoś usunąć.
member-revoke-admin = Odbierz rolę admina
member-revoke-admin-hint = Straci możliwość zmiany klucza projektu i usuwania osób.
member-revoked-admin = { $name } nie ma już roli admina.
member-step-down = Przestań być adminem
member-step-down-hint = Stracisz możliwość zmiany klucza projektu i usuwania osób.
member-stepped-down = Nie masz już roli admina.
member-remove = Usuń z projektu
member-remove-hint = Zmienia klucz projektu: { $name } nie przeczyta już niczego nowego.
member-hide = Ukryj na listach
error-user-not-admin = Ta osoba nie jest adminem.
error-creator-proof-invalid = To urządzenie nie utworzyło tego projektu.
error-project-has-admin = Ten projekt ma już admina.
error-stale-rev = W międzyczasie zmieniono to na innym urządzeniu. Spróbuj ponownie.
error-rev-required = Aby zapisać tę zmianę, potrzebujesz nowszej wersji aplikacji. Zaktualizuj aplikację.
participants-reloaded = Ktoś w międzyczasie zmienił uczestników. Zostali wczytani ponownie: sprawdź ich i zapisz jeszcze raz.
participants-reload-unreadable = Niektórych uczestników nie da się odczytać na tym urządzeniu, więc zmiany uczestników nie zostały zapisane. Otwórz projekt ponownie.
error-not-project-admin = Tylko admini projektu mogą to zrobić.
error-user-not-claimed = Ta osoba nie ma konta, więc nie może być adminem.
error-project-key-rotated = Klucz projektu się zmienił. Poproś członka o nowy link.
error-project-rotating = Klucz projektu jest właśnie zmieniany. Spróbuj ponownie za chwilę.
error-rotation-expired = Zmiana klucza trwała zbyt długo i została anulowana. Zacznij od nowa.
error-rotation-rows-changed = Projekt zmienił się podczas zmiany klucza. Zacznij od nowa.
project-rotated-title = Nie masz już dostępu do tego projektu
project-rotated-body = Klucz tego projektu został zmieniony przez admina. Poproś admina o nowy link.
store-locked-title = Twoje zapisane dane są zablokowane
store-locked-body = Counted nie mógł otworzyć danych zapisanych na tym telefonie. Odblokuj telefon i spróbuj ponownie.
store-lost-title = Ten telefon stracił klucz do swoich danych
store-lost-body = Counted nie może już otworzyć danych zapisanych na tym telefonie. Zresetuj go, aby zacząć od nowa: projekty zapisane na twoim koncie wrócą po zalogowaniu.
store-retry = Spróbuj ponownie
store-reset = Zresetuj ten telefon
store-reset-warning = Projekty, które nie są zapisane na koncie, przepadną na zawsze.
store-reset-confirm = Zresetuj i je strać
store-memory-title = Ten telefon nie może ochronić twoich danych
store-memory-body = Counted niczego na nim nie zapisuje. Loguj się przy każdym otwarciu aplikacji, a twoje projekty tu będą.
set-aside-title = Znalezione brakujące projekty: { $count }
set-aside-delete-title = Usunąć te projekty?
set-aside-delete-message = To urządzenie straci je na zawsze.
project-rotated-open-link = Otwórz link
rotation-remove-title = Usunąć { $name } z projektu?
rotation-rotate-title = Zmienić klucz projektu?
rotation-remove-body = Usunięcie członka oznacza wygenerowanie nowego klucza. Nowy link trzeba będzie udostępnić osobom bez konta.
rotation-rotate-body = Osoby ze starym linkiem stracą dostęp do projektu. Nowy link trzeba będzie udostępnić osobom bez konta.
rotation-boxed =
    { $count ->
        [0] Klucz nie zostanie automatycznie wysłany do nikogo innego
        [one] Klucz zostanie automatycznie wysłany do { $count } członka
        [few] Klucz zostanie automatycznie wysłany do { $count } członków
        [many] Klucz zostanie automatycznie wysłany do { $count } członków
       *[other] Klucz zostanie automatycznie wysłany do { $count } członka
    }
rotation-by-link-title = Osoby, którym musisz wysłać nowy link
rotation-by-link-hint = Te osoby nie mają konta. Wyślesz im link zaraz potem.
rotation-names-and = { $first } i { $last }
rotation-names-and-others =
    { $names } i { $count ->
        [one] { $count } inna osoba
        [few] { $count } inne osoby
        [many] { $count } innych osób
       *[other] { $count } innej osoby
    }
rotation-confirm-remove = Usuń i zmień klucz
rotation-confirm-rotate = Zmień klucz
claims-reset = Resetuj, kto jest kim
claims-reset-title = Zresetować, kto jest kim?
claims-reset-body = Każdy członek ponownie potwierdza swojego uczestnika.
claims-reset-first = Najpierw zresetuj, kto jest kim
claims-unsynced = Oczekiwanie na synchronizację
claims-readable = Kto jest kim znów jest czytelne
rotation-sealed =
    { $count ->
        [one] { $shown } element ponownie zaszyfrowany
        [few] { $shown } elementy ponownie zaszyfrowane
        [many] { $shown } elementów ponownie zaszyfrowanych
       *[other] { $shown } elementu ponownie zaszyfrowanego
    }
rotation-done-title = Nowy klucz działa
rotation-done-removed = { $name } nie należy już do projektu.
rotation-done-rotated = Klucz projektu został zmieniony.
rotation-done-boxed =
    { $count ->
        [0] Klucz nie został automatycznie wysłany do nikogo innego.
        [one] Klucz został automatycznie wysłany do { $count } członka.
        [few] Klucz został automatycznie wysłany do { $count } członków.
        [many] Klucz został automatycznie wysłany do { $count } członków.
       *[other] Klucz został automatycznie wysłany do { $count } członka.
    }
rotation-new-link =
    { $count ->
        [0] Nowy link do projektu
        [one] Nowy link do wysłania · { $count } osoba bez konta
        [few] Nowy link do wysłania · { $count } osoby bez konta
        [many] Nowy link do wysłania · { $count } osób bez konta
       *[other] Nowy link do wysłania · { $count } osoby bez konta
    }
rotation-link-renewed = Link został odnowiony.
security-securing = Zabezpieczanie…
login-securing-finish = Dokończ na użytym urządzeniu.
login-securing-recovery = Użyj klucza odzyskiwania
login-securing-reset = Zresetuj hasło
security-recovery-check = Do sprawdzenia
fault-title = Problem z serwerem
fault-waiting = Oczekiwanie
fault-ask-link = Poproś o link
fault-replace-keys = Zastąp klucze
fault-ask-message = Możesz mi jeszcze raz wysłać link do „{ $name }”?
fault-to-redo = Do powtórzenia
fault-redo-remove = Usuń: { $name }
manifest-key-change = Zmiana klucza
manifest-member-check = Czekamy na członka
history-key-changed = Zmieniono klucz projektu
history-member-removed = { $name } nie należy już do projektu
history-claim-converted = Zaktualizowano powiązanie z kontem: { $name }
project-rotated-row-hint = Klucz został zmieniony. Poproś o nowy link.

## Settings and Friends redesign (docs/plans/friends-settings-redesign.md)
settings-group-sharing = Udostępnianie
settings-group-help = Pomoc i informacje
settings-recovery-key-created = Utworzony
settings-recovery-key-missing = Do utworzenia
settings-recovery-key-replacing = Wymiana oczekuje
settings-password = Hasło
settings-recovery-key-footnote = Bez klucza odzyskiwania zapomniane hasło usuwa Twoje preferencje, dane do płatności i kody znajomych.
erase-device-row = Wyczyść to urządzenie
erase-device-row-hint = Wylogowuje Cię i usuwa dane zapisane na tym urządzeniu.
account-delete-hint = Natychmiastowe i nieodwracalne.
settings-open-source = Otwarty kod źródłowy, AGPL-3.0
settings-upsell-short = Bez konta Twoje projekty zostają na tym urządzeniu. Z kontem są z Tobą wszędzie, zaszyfrowane.
settings-locked-group = Z kontem
settings-locked-payment-short = Widoczne dla Twoich dłużników
payment-methods-title = Metody płatności
payment-methods-row-hint = Udostępnione znajomym
payment-methods-intro = Udostępnione znajomym. Zaszyfrowane Twoim kontem.
payment-methods-footnote = Metoda płatności jest udostępniana (maks. 20) członkom Twoich projektów w karcie Rozliczenie.
payment-method-shared-pill = Udostępniona
payment-method-share-groups = Udostępnij w swoich grupach
payment-method-label-optional = Nazwa (opcjonalnie)
payment-method-delete-confirm-title = Usunąć tę metodę płatności?
payment-method-delete-confirm-message = { $name } zniknie z Twoich projektów.
payment-methods-empty-title = Brak metody płatności
payment-methods-empty-body = Dodaj swój IBAN lub aplikację płatniczą: zobaczą je Twoi dłużnicy.
payment-method-masked = { $kind }, końcówka { $last }
friends-to-check = Do sprawdzenia
friends-code-changed-row = Kod znajomego się zmienił
friends-own-code = Twój kod bezpieczeństwa
friends-own-code-hint = Znajomi widzą ten kod, gdy otwierają Twoją stronę. Jeśli u nich jest taki sam, to naprawdę zapraszają Ciebie.
friends-received = Otrzymane
friends-received-on = Otrzymane { $date }
friends-pending = Oczekujące
friends-from-project = Z projektu
friends-accept-label = Przyjmij zaproszenie od { $email }
friends-decline-label = Odrzuć zaproszenie od { $email }
friends-send = Wyślij
friends-sent-hint = Nie ma jeszcze konta? Daj jej znać: wiadomość zaprasza ją do rejestracji na ten adres.
friends-add-shares = Ta osoba zobaczy Twoje imię i adres: { $name }, { $email }
friends-shared-projects = Wspólne projekty
friends-shared-count = { $count ->
    [one] { $count } wspólny projekt
    [few] { $count } wspólne projekty
    [many] { $count } wspólnych projektów
   *[other] { $count } wspólnych projektów
}
friends-shared-all = Pokaż wszystkie
friends-name-pending = Brak imienia
settings-name-title = Twoje imię
name-shared-hint = To imię widzą znajomi
name-not-shown = Nie można wyświetlić tego imienia. Zmień je.
friends-mail-checkbox = Wyślij też zaproszenie e-mailem
friends-mail-helper = E-mail nie jest szyfrowany end-to-end i zostanie przetworzony przez naszego dostawcę. Twój adres pojawi się w wysłanym e-mailu.
friends-mail-learn-more = Dowiedz się więcej
friends-sent-mail-hint = Counted wyśle e-mail na ten adres, chyba że niedawno dostał zaproszenie lub zrezygnował z zaproszeń.
friends-sent-private-hint = Nic nie opuściło szyfrowania.
friends-add-another = Dodaj kolejną osobę
unsubscribe-title = Zaproszenia e-mailem
unsubscribe-body = Wstrzymać wszystkie zaproszenia e-mailem od Counted na ten adres? Znajomi nadal mogą Cię zaprosić w aplikacji.
unsubscribe-kept = Aby ten wybór obowiązywał, Counted przechowuje odcisk adresu, nigdy sam adres.
unsubscribe-confirm = Nigdy nie wysyłaj mi zaproszeń e-mailem
unsubscribe-done = Gotowe. Counted nie wyśle już zaproszeń e-mailem na ten adres.
friends-their-code = Kod bezpieczeństwa znajomego
friends-code-compare-hint = Przeczytajcie go razem. Znajomy musi widzieć ten sam kod na górze swojej strony Znajomi.
friends-no-key-hint = Jeszcze niegotowe: klucz znajomego powstanie, gdy następnym razem otworzy Counted. Do tego czasu nie możesz go zaprosić.
friends-remove-row = Usuń z moich znajomych
friends-new-code = Nowy kod
friends-key-changed-hint-short = Sprawdźcie ten kod razem, poza tą aplikacją. Do tego czasu zaproszenia z nim są zablokowane.
friends-kem-changed-title = Klucz znajomego został zastąpiony
friends-kem-changed-body = Postkwantowa część jego klucza się zmieniła, ale nie jego kod. Zabezpieczenie konta zmienia oba, więc ktoś mógł podmienić ten klucz. Zaproszenia z nim pozostają zablokowane.
friends-kem-changed-hint = Możesz go usunąć, a potem wysłać nowe zaproszenie: jego klucz zostanie ponownie przypięty.
friends-key-unsigned-body = Jego klucze nie pasują do jego kodu. Zaproszenia z nim pozostają zablokowane.
friends-compare-again = Porównaj ponownie
friends-verified = Zweryfikowano
friends-verified-hint = Każda zmiana klucza poprosi cię o ponowne porównanie.
friends-qr = Kod QR
friends-qr-scan = Zeskanuj jego QR
friends-qr-match = Kody są zgodne
friends-qr-mark = Oznacz jako zweryfikowane
friends-qr-mismatch = Kody się różnią
friends-qr-none = Nie znaleziono kodu
friends-pending-sheet = Zaproszenie wysłane, oczekuje.
friends-withdraw-row = Anuluj zaproszenie
friends-empty-title = Nie masz jeszcze znajomych
friends-empty-body = Dodaj kogoś przez e-mail, a potem zaproś go do projektu bez udostępniania linku.
friends-requests-empty-title = Brak zaproszeń
friends-requests-empty-body = Tu pojawiają się zaproszenia otrzymane i wysłane.
friends-code-hidden = Twój kod jest ukryty.
friends-code-hidden-body = Klucz przesłany dla Twojego konta nie pasuje do tego urządzenia. Zaproszenia są tu wyłączone.

### Link preview

share-preview-title = Nasze wydatki w Counted
share-preview-description = Otwórz link, aby zobaczyć wydatki i kto ile jest winien. Bez konta, szyfrowane na twoim urządzeniu.

### Currency names

currency-EUR = Euro
currency-AED = Dirham ZEA
currency-AFN = Afgani afgańskie
currency-ALL = Lek albański
currency-AMD = Dram armeński
currency-AOA = Kwanza angolska
currency-ARS = Peso argentyńskie
currency-AUD = Dolar australijski
currency-AWG = Florin arubański
currency-AZN = Manat azerski
currency-BAM = Marka zamienna Bośni i Hercegowiny
currency-BBD = Dolar barbadoski
currency-BDT = Taka bengalska
currency-BHD = Dinar bahrański
currency-BIF = Frank burundyjski
currency-BMD = Dolar bermudzki
currency-BND = Dolar brunejski
currency-BOB = Boliviano boliwijskie
currency-BRL = Real brazylijski
currency-BSD = Dolar bahamski
currency-BTN = Ngultrum bhutański
currency-BWP = Pula botswańska
currency-BYN = Rubel białoruski
currency-BZD = Dolar belizeński
currency-CAD = Dolar kanadyjski
currency-CDF = Frank kongijski
currency-CHF = Frank szwajcarski
currency-CLP = Peso chilijskie
currency-CNY = Juan chiński
currency-COP = Peso kolumbijskie
currency-CRC = Colon kostarykański
currency-CUP = Peso kubańskie
currency-CVE = Escudo zielonoprzylądkowe
currency-CZK = Korona czeska
currency-DJF = Frank dżibutyjski
currency-DKK = Korona duńska
currency-DOP = Peso dominikańskie
currency-DZD = Dinar algierski
currency-EGP = Funt egipski
currency-ERN = Nakfa erytrejska
currency-ETB = Birr etiopski
currency-FJD = Dolar fidżyjski
currency-FKP = Funt falklandzki
currency-GBP = Funt szterling
currency-GEL = Lari gruzińskie
currency-GHS = Cedi ghańskie
currency-GIP = Funt gibraltarski
currency-GMD = Dalasi gambijskie
currency-GNF = Frank gwinejski
currency-GTQ = Quetzal gwatemalski
currency-GYD = Dolar gujański
currency-HKD = Dolar hongkoński
currency-HNL = Lempira honduraska
currency-HTG = Gourde haitański
currency-HUF = Forint węgierski
currency-IDR = Rupia indonezyjska
currency-ILS = Nowy szekel izraelski
currency-INR = Rupia indyjska
currency-IQD = Dinar iracki
currency-IRR = Rial irański
currency-ISK = Korona islandzka
currency-JMD = Dolar jamajski
currency-JOD = Dinar jordański
currency-JPY = Jen japoński
currency-KES = Szyling kenijski
currency-KGS = Som kirgiski
currency-KHR = Riel kambodżański
currency-KMF = Frank komoryjski
currency-KPW = Won północnokoreański
currency-KRW = Won południowokoreański
currency-KWD = Dinar kuwejcki
currency-KYD = Dolar kajmański
currency-KZT = Tenge kazachskie
currency-LAK = Kip laotański
currency-LBP = Funt libański
currency-LKR = Rupia lankijska
currency-LRD = Dolar liberyjski
currency-LSL = Loti sotyjskie
currency-LYD = Dinar libijski
currency-MAD = Dirham marokański
currency-MDL = Lej mołdawski
currency-MGA = Ariary malgaski
currency-MKD = Denar macedoński
currency-MMK = Kiat birmański
currency-MNT = Tugrik mongolski
currency-MOP = Pataca Makau
currency-MRU = Ugija mauretańska
currency-MUR = Rupia maurytyjska
currency-MVR = Rupia malediwska
currency-MWK = Kwacha malawijska
currency-MXN = Peso meksykańskie
currency-MYR = Ringgit malezyjski
currency-MZN = Metical mozambicki
currency-NAD = Dolar namibijski
currency-NGN = Naira nigeryjska
currency-NIO = Cordoba nikaraguańska
currency-NOK = Korona norweska
currency-NPR = Rupia nepalska
currency-NZD = Dolar nowozelandzki
currency-OMR = Rial omański
currency-PAB = Balboa panamski
currency-PEN = Sol peruwiański
currency-PGK = Kina papuańska
currency-PHP = Peso filipińskie
currency-PKR = Rupia pakistańska
currency-PLN = Złoty polski
currency-PYG = Guarani paragwajskie
currency-QAR = Rial katarski
currency-RON = Lej rumuński
currency-RSD = Dinar serbski
currency-RUB = Rubel rosyjski
currency-RWF = Frank ruandyjski
currency-SAR = Rial saudyjski
currency-SBD = Dolar Wysp Salomona
currency-SCR = Rupia seszelska
currency-SDG = Funt sudański
currency-SEK = Korona szwedzka
currency-SGD = Dolar singapurski
currency-SHP = Funt Świętej Heleny
currency-SLE = Leone sierraleoński
currency-SOS = Szyling somalijski
currency-SRD = Dolar surinamski
currency-SSP = Funt południowosudański
currency-STN = Dobra Wysp Świętego Tomasza i Książęcej
currency-SVC = Colon salwadorski
currency-SYP = Funt syryjski
currency-SZL = Lilangeni Suazi
currency-THB = Baht tajski
currency-TJS = Somoni tadżyckie
currency-TMT = Manat turkmeński
currency-TND = Dinar tunezyjski
currency-TOP = Pa’anga tongijska
currency-TRY = Lira turecka
currency-TTD = Dolar trynidadzki
currency-TWD = Nowy dolar tajwański
currency-TZS = Szyling tanzański
currency-UAH = Hrywna ukraińska
currency-UGX = Szyling ugandyjski
currency-USD = Dolar amerykański
currency-UYU = Peso urugwajskie
currency-UZS = Som uzbecki
currency-VES = Boliwar wenezuelski
currency-VND = Dong wietnamski
currency-VUV = Vatu wanuackie
currency-WST = Tala samoańskie
currency-XAF = Frank CFA BEAC
currency-XCD = Dolar wschodniokaraibski
currency-XCG = Caribbean Guilder
currency-XOF = Frank CFA
currency-XPF = Frank CFP
currency-YER = Rial jemeński
currency-ZAR = Rand południowoafrykański
currency-ZMW = Kwacha zambijska
currency-ZWG = Zimbabwe Gold
badges-title = Moje odznaki
badges-row-count = { $earned } z { $total }
badges-collection = Moja kolekcja
badges-family-discovery = Odkrywanie
badges-family-security = Bezpieczeństwo
badges-family-together = Razem
badges-family-personal = Moje wydatki
badges-show = Pokazuj odznaki
badges-show-hint = Kolekcja i komunikaty „Zdobyto odznakę”
badges-private = Nikt inny nie widzi tych odznak. Są wyliczane na twoim urządzeniu i niczego nie odblokowują.
badges-earned-toast = Zdobyto odznakę: { $name }.
badges-earned-on = Zdobyta { $date }
badges-locked = Jeszcze nie zdobyta
badge-premier-ticket = Pierwszy paragon
badge-premier-ticket-how = Zeskanuj paragon, aby wypełnić wydatek.
badge-touriste = Podróż
badge-touriste-how = Dodaj wydatek w innej walucie niż waluta projektu, na przykład w Moje wydatki.
badge-recurrent = Cykliczność
badge-recurrent-how = Utwórz wydatek cykliczny.
badge-demenagement = Przeprowadzka
badge-demenagement-how = Zaimportuj projekt z Tricount.
badge-archiviste = Archiwum
badge-archiviste-how = Wyeksportuj projekt jako CSV lub JSON.
badge-hors-ligne = Offline
badge-hors-ligne-how = Zmień projekt bez połączenia: zmiana zostanie wysłana, gdy tylko wrócisz do sieci.
badge-sur-mesure = Na miarę
badge-sur-mesure-how = Utwórz własną kategorię.
badge-cle-de-secours = Klucz zapasowy
badge-cle-de-secours-how = Zapisz swój klucz odzyskiwania: odzyskasz dzięki niemu projekty, jeśli zapomnisz hasła.
badge-code-verifie = Kod sprawdzony
badge-code-verifie-how = Potwierdź kod bezpieczeństwa znajomego po zmianie klucza.
badge-cle-changee = Klucz zmieniony
badge-cle-changee-how = Zmień pierwszy klucz projektu.
badge-a-plusieurs = W towarzystwie
badge-a-plusieurs-how = Ktoś dołącza do jednego z twoich projektów z własnego konta.
badge-premier-ami = Pierwsza znajomość
badge-premier-ami-how = Dodaj kogoś do znajomych.
badge-coordonnees-partagees = Dane udostępnione
badge-coordonnees-partagees-how = Udostępnij znajomym metodę płatności.
badge-premier-budget = Pierwszy budżet
badge-premier-budget-how = Ustaw budżet w Moje wydatki.
badge-budget-tenu = Budżet dotrzymany
badge-budget-tenu-how = Przez cały miesiąc mieść się we wszystkich budżetach w Moje wydatki.
badges-shown = Wyświetlana odznaka
badges-shown-none = Brak
badges-shown-hint = Widoczna dla pozostałych członków twoich wspólnych projektów. Domyślnie brak.
badge-premiere-heure = Od początku
badge-premiere-heure-how = Konto utworzone przed 1 stycznia 2027.
badge-anniversaire = Rocznica
badge-anniversaire-how = Lata w Counted: { $years }
badge-shown-note = Nie mówi nic o tym, czy ktoś jest godny zaufania, i nie daje żadnych praw w projekcie.
members-title = Członkowie
members-hint = Dotknij odznaki, aby zobaczyć szczegóły.
members-add = Dodaj
members-share-link = Udostępnij link
members-add-confirm = Dodaj { $count }
members-added = { $count ->
    [one] Dodano członka
    [few] Dodano { $count } członków
    [many] Dodano { $count } członków
   *[other] Dodano { $count } członka
}
members-add-friend = Znajomy

# First project (docs/plans/onboarding-ux.md)
onboarding-question = Od czego zacząć?
onboarding-share = Dziel się ze znajomymi
onboarding-track = Śledź swoje wydatki
personal-signedout-title = Twoje wydatki, tylko dla ciebie
personal-signedout-line = Na darmowym, szyfrowanym koncie.
personal-signedout-login = Mam już konto
me-sign-in-title = Zaloguj się ponownie
me-sign-in-line = Aby otworzyć swoje wydatki na tym urządzeniu.
me-restart = Zacznij od nowa
add-project-currency-fixed = Ustalana przy tworzeniu.
add-project-next = Dalej
add-project-people-title = Uczestnicy
add-project-me-placeholder = Twoje imię
participants-with = Z
participants-guest-name = Imię
participants-from-friends = Z moich znajomych
project-invite-title = Zaproś uczestników

santa-title-tag = Losowanie Mikołajek online, za darmo i bez e-maila · Counted
santa-meta-description = Zorganizuj Secret Santa w 2 minuty: darmowe losowanie Mikołajek bez konta i e-maila, z parami do wykluczenia i jednym linkiem na osobę.
santa-h1 = Losowanie Mikołajek
santa-subtitle = Darmowe losowanie w 2 minuty.
santa-chip-no-email = Bez e-maila
santa-chip-no-account = Bez konta
santa-chip-nothing-stored = Nic nie zapisujemy
santa-app-link = Aplikacja
santa-step-event = 1 · Wydarzenie
santa-step-people = 2 · Uczestnicy
santa-step-draw = 3 · Losowanie
santa-event-name = Nazwa
santa-event-name-placeholder = Święta z rodziną
santa-event-date = Data
santa-event-budget = Budżet
santa-event-budget-placeholder = 100 zł
santa-rules = Zasady dla wszystkich
santa-optional = (opcjonalnie)
santa-rule-main = Zrobione ręcznie
santa-rule-occasion = Używane też jest OK
santa-rule-devine = Zgadujemy, kto co dał
santa-rule-emballage = Opakowanie wielokrotnego użytku
santa-rule-mot = Z krótkim liścikiem
santa-rule-other = Coś jeszcze? (np. motyw: retro)
santa-next = Dalej
santa-back = Wstecz
santa-local-note = Nic nie opuszcza twojej przeglądarki: losowanie odbywa się na twoim urządzeniu.
santa-organiser-in = Też biorę udział
santa-organiser-name = Twoje imię
santa-me = (ja)
santa-add-person = Dodaj imię
santa-add = Dodaj
santa-remove = Usuń { $name }
santa-pairs = Pary do wykluczenia
santa-pairs-hint = Te dwie osoby nie wylosują siebie nawzajem.
santa-pair = { $a } i { $b }
santa-pair-add = Dodaj
santa-pair-remove = Usuń tę parę
santa-min-people = Minimalna liczba osób: { $count }.
santa-problem-event = Nadaj wydarzeniu nazwę.
santa-problem-name = Brakuje imienia.
santa-problem-few = Potrzebujesz co najmniej 4 osób.
santa-problem-many = Maksymalnie 50 osób.
santa-problem-same = Dwie osoby mają to samo imię.
santa-problem-no-draw = Losowanie jest niemożliwe: usuń jedną z wykluczonych par.
santa-kind = Jakie losowanie?
santa-kind-secret = Tajne
santa-kind-revealed = Wszystko jawne
santa-per-person = Każdy robi prezent
santa-one-person = 1 osobie
santa-two-people = 2 osobom
santa-summary = Uczestnicy: { $count }
santa-draw = Losuj
santa-drawn = Wylosowano
santa-drawn-text = Losowanie zakończone, możesz teraz wysłać każdemu jego link.
santa-see-mine = Zobacz mój
santa-share = Udostępnij
santa-copy = Kopiuj link ({ $name })
santa-sent = Wysłano
santa-copied = Skopiowano link.
santa-links-note = Linki zostają w tej przeglądarce. Wróć na tę stronę, aby wysłać je ponownie.
santa-redraw = Losuj ponownie
santa-redraw-warning = Wysłane już linki pokażą stare losowanie. Stuknij ponownie, aby potwierdzić.
santa-new = Nowe losowanie
santa-share-message = { $name }, oto twój link do losowania Mikołajek „{ $event }”. Jeśli się nie otwiera, otwórz go w przeglądarce.
santa-you-give = { $name }, wylosowano dla ciebie:
santa-and = { $a } i { $b }
santa-keep-secret = Zachowaj to w tajemnicy! Ten link jest twój, nie przesyłaj go dalej.
santa-all-pairs = Kto komu robi prezent
santa-cta-title = Dzielicie rachunek za kolację?
santa-cta-text = Counted wszystko policzy.
santa-cta = Sprawdź
santa-organise-mine = Zorganizuj własne losowanie
santa-bad-link = Ten link jest niepełny. Poproś organizatora o ponowne przesłanie.
santa-how = Jak to działa
santa-how-1-title = Dodaj imiona
santa-how-1 = I w razie potrzeby pary do wykluczenia. Minimum 4 osoby.
santa-how-2-title = Losuj
santa-how-2 = Tajnie albo jawnie. Każdy obdarowuje 1 lub 2 osoby.
santa-how-3-title = Wyślij linki
santa-how-3 = Przez WhatsApp, SMS-em albo jak chcesz. Każdy widzi tylko swój.
santa-faq = Pytania
santa-faq-email-q = Czy potrzebuję adresu e-mail?
santa-faq-email-a = Nie. Linki wysyłasz sam, przez wybrany komunikator.
santa-faq-organiser-q = Czy organizator może wziąć udział?
santa-faq-organiser-a = Tak. Na swoim ekranie widzi tylko własny wynik.
santa-faq-seen-q = Co widzicie z naszego losowania?
santa-faq-seen-a = Nic. Losowanie odbywa się w twojej przeglądarce, a każdy wynik jest zapisany w linku, którego nasz serwer nigdy nie otrzymuje.
santa-faq-lost-q = A jeśli zgubię linki?
santa-faq-lost-a = Zostają przez 30 dni w przeglądarce, w której odbyło się losowanie. W przeciwnym razie losuj ponownie.
santa-pair-start = Para do wykluczenia
santa-you = (ty)
santa-intro = Losowanie Mikołajek dla twojej wymiany prezentów w 2 minuty. Każdy dostaje własny link i sprawdza, komu robi prezent.
santa-tick-free = Za darmo, bez konta i adresu e-mail
santa-tick-pairs = Pary do wykluczenia: para nigdy nie wylosuje siebie nawzajem
santa-tick-private = Losowanie odbywa się w twojej przeglądarce: nic nie widzimy
santa-banner-title = Dzielicie koszty świątecznej kolacji?
santa-banner-text = Counted rozlicza wydatki między znajomymi. Szyfrowane, za darmo.
santa-banner-cta = Poznaj Counted
santa-nav-features = Funkcje
santa-nav-guides = Poradniki
santa-nav-help = Pomoc
santa-open-app = Otwórz aplikację
santa-copied-mark = Skopiowano
santa-copy-short = Kopiuj
widget-pick = Wybierz projekt
widget-pick-action = Wybierz
widget-gone = Projekt niedostępny
widget-new-month = Nowy miesiąc
widget-open = Otwórz
widget-sheet-title = Widżet
widget-hide-amounts = Ukryj kwoty
widget-amounts-hidden = Kwoty ukryte
widget-you = Ty
widget-pays-next = płaci
widget-more =
    { $count ->
        [one] +{ $count } osoba
        [few] +{ $count } osoby
        [many] +{ $count } osób
       *[other] +{ $count } osoby
    }
widget-owes-you = { $name } musi ci oddać
widget-you-owe = Musisz oddać: { $name }
widget-list-empty = Brak projektów
widget-label-balance = Saldo projektu
widget-label-list = Moje projekty
app-fault-title = Counted przestał odpowiadać
app-fault-reload = Odśwież
boot-old-title = Ta przeglądarka jest za stara dla Counted
boot-old-continue = Kontynuuj mimo to
engine-old-title = Zaktualizuj Android System WebView, aby korzystać z Counted
error-certificate = Nie można nawiązać bezpiecznego połączenia. Sprawdź datę i godzinę w telefonie lub spróbuj innej sieci.
undo = Cofnij
category-group-with = Grupuj z…
category-group-title = Grupuj „{ $name }”
category-group-confirm = Grupuj
category-group-joined = „{ $name }” liczona z „{ $parent }”
category-group-count =
    { $count ->
        [one] { $count } kategoria
        [few] { $count } kategorie
        [many] { $count } kategorii
       *[other] { $count } kategorii
    }
category-group-head = główna
category-group-about = O grupowaniu
category-group-about-body = Kategorie są grupowane tylko w statystykach. Projekty zachowują swoje nazwy.
category-group-separate = Odłącz
category-group-separate-name = Odłącz „{ $name }”
category-group-separate-all = Odłącz wszystkie
category-group-separated = Odłączono „{ $name }”
category-group-separated-all =
    { $count ->
        [one] Odłączono { $count } kategorię
        [few] Odłączono { $count } kategorie
        [many] Odłączono { $count } kategorii
       *[other] Odłączono { $count } kategorii
    }
category-group-counted = liczona z „{ $name }”
category-group-counted-title = We Wszystkich projektach liczona z
category-group-only-you = Widzisz to tylko ty
charts-own-projects =
    { $count ->
        [one] { $count } projekt
        [few] { $count } projekty
        [many] { $count } projektów
       *[other] { $count } projektów
    }
bulk-select = Zaznacz
bulk-selected = Zaznaczone: { $count }
bulk-all = Wszystkie
bulk-none = Żadne
bulk-category-title = Kategoria · { $count }
bulk-category-done =
    { $count ->
        [one] { $count } wydatek · { $category }
        [few] { $count } wydatki · { $category }
        [many] { $count } wydatków · { $category }
       *[other] { $count } wydatków · { $category }
    }
