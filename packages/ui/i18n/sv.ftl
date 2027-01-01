# Svenska. Komplett förutom de juridiska texterna (legal-, terms-, privacy-), som bara finns på
# engelska och franska och faller tillbaka på en.ftl meddelande för meddelande.

### Common

loading = Laddar…
cancel = Avbryt
discard-title = Slänga ändringarna?
discard-message = Det du har skrivit försvinner.
discard = Släng
confirm = Bekräfta
retry = Försök igen
delete = Ta bort
back = Tillbaka
language = Språk
theme = Tema
theme-light = Ljust
theme-dark = Mörkt
theme-system = System
theme-hint-device = Sparas bara på den här enheten.
theme-hint-system = Följer enhetens utseende.

### Navigation

nav-main = Huvudnavigering
nav-projects = Projekt
nav-charts = Statistik
nav-settings = Inställningar
nav-personal = Personligt
nav-friends-requests = { $count ->
    [one] { $count } förfrågan
   *[other] { $count } förfrågningar
}
nav-friends-codes = { $count ->
    [one] { $count } kod att kontrollera
   *[other] { $count } koder att kontrollera
}
settings-waiting = att slutföra
dock-notice-title = Fältet längst ner ändras
dock-notice-personal = Fliken Personligt
dock-notice-friends = Fliken Vänner
dock-notice-charts = Överst i Projekt och i varje projekt
dock-notice-settings = Längst upp till höger i Projekt

### Connectivity

offline-banner = Offline
offline-pending =
    { $count ->
        [one] { $count } väntar
       *[other] { $count } väntar
    }

sync-conflict-edit = Konflikt: redigeringen av ”{ $name }” misslyckades (objektet borttaget). Hoppades över.
sync-conflict-other = Konflikt: åtgärden på ”{ $name }” misslyckades (objektet borttaget). Hoppades över.
sync-error = Synkfel: { $reason }
sync-held = Ändringen av ”{ $name }” kunde inte skickas. Den finns kvar på den här enheten.
sync-held-unnamed = En ändring kunde inte skickas. Den finns kvar på den här enheten.
sync-storage-full = Lagringsutrymmet på den här enheten är fullt: synkroniseringen stoppades. Dina ändringar finns kvar här och skickas senare.
queue-not-saved = Ändringen kunde inte sparas på den här enheten. Inget ändrades.
unsent-title = Ej skickade ändringar
unsent-row-hint = De här ändringarna kan inte skickas från den här enheten just nu. De finns kvar här tills de kan skickas eller tills du slänger dem.
unsent-body = Tryck på en ändring för att slänga den.
unsent-body-choice = Tryck på en ändring för att se eller slänga den.
unsent-unnamed = Ändring utan namn
unsent-discard-title = Slänga den här ändringen?
unsent-discard-message = Den raderas från den här enheten och skickas aldrig.
unsent-discard-failed = Ändringen kunde inte slängas: lagringsutrymmet på den här enheten är fullt.
choice-toast = Din ändring av ”{ $name }” kunde inte skickas: den väntar på ditt val.
choice-toast-unnamed = En ändring kunde inte skickas: den väntar på ditt val.
choice-badge = Du behöver välja
choice-unsent-waiting = Väntar på ditt val
choice-unsent-discard-only = Kan bara slängas
choice-kind-edit = Ändring av en utgift
choice-kind-delete = Borttagning av en utgift
choice-kind-add = Ny utgift
choice-kind-project = Ändring av projektet
choice-conflict-title = Vad vill du behålla?
choice-conflict-body = Samma sak ändrades i projektet innan din ändring kunde skickas. Välj för varje del vad du behåller. Fram till dess finns din ändring kvar på den här enheten.
choice-part-money = Belopp och fördelning
choice-part-project = Namn och beskrivning
choice-part-newer = Den här delen kan inte visas här. Uppdatera appen för att välja.
choice-theirs = Nu i projektet
choice-theirs-by = Ändrat av { $name }
choice-mine = Din ändring
choice-keep-mine = Behåll min
choice-keep-theirs = Behåll det i projektet
choice-keep-theirs-hint = Din ändring av den här delen slängs.
choice-pick-each = Välj för varje del vad du behåller.
choice-apply = Använd mina val
choice-discard-mine = Släng min ändring
choice-changed-again = Den här utgiften har ändrats igen i projektet sedan du valde. Välj igen.
choice-gone-title = Den här utgiften har tagits bort
choice-gone-body = Den togs bort innan din ändring kunde skickas, och den förblir borttagen. Om du fortfarande behöver den kan du kopiera det du skrev in eller lägga till en ny utgift.
choice-gone-new-title = Den här utgiften kunde inte läggas till
choice-gone-new-body = Projektet har tagits bort, eller så är du inte längre med i det. Om du fortfarande behöver utgiften kan du kopiera det du skrev in.
choice-gone-project-title = Det här projektet har tagits bort
choice-gone-project-body = Det togs bort innan din ändring kunde skickas, och det förblir borttaget. Här är projektet som den här enheten såg det, med din ändring.
choice-entered = Det du skrev in
choice-copy-all = Kopiera allt
choice-copy-value = Kopiera det här värdet
choice-discard = Släng den här ändringen
choice-remove-title = Den här utgiften har ändrats
choice-remove-body = Den ändrades i projektet innan din borttagning kunde skickas. Här är utgiften som den ser ut nu.
choice-remove-keep = Behåll utgiften
choice-remove-anyway = Ta bort ändå
choice-remove-confirm-title = Ta bort den här utgiften?
choice-remove-confirm-body = Den här borttagningen väntar på din bekräftelse. Här är utgiften som den ser ut nu.
choice-move-body = Den ändrades i projektet innan din flytt kunde skickas. Inget har flyttats. Här är utgiften som den ser ut nu. Om du flyttar den ändå går den ändringen förlorad.
choice-move-cancel = Avbryt flytten
choice-move-anyway = Flytta ändå
choice-moved-body = Den kopierades till ”{ $project }” och ändrades sedan här innan den kunde tas bort från det här projektet. Just nu finns den i båda projekten. Här är den i det här projektet som den ser ut nu. Om du flyttar den ändå går den ändringen förlorad.
choice-part-status = Status
choice-on-device = På den här enheten
choice-on-device-body = Den här ändringen väntar på din bekräftelse. Välj för varje del vad du behåller. Fram till dess finns din ändring kvar på den här enheten.
choice-unreadable-expense = Den här utgiften kan inte kontrolleras just nu. Försök igen när du är online.
choice-unreadable-project = Det här projektet kan inte kontrolleras just nu. Försök igen när du är online.
choice-nothing-left = Det fanns inget kvar att slänga: ändringen var redan skickad eller slängd.

### Errors

error-network = Det går inte att nå servern. Kontrollera din internetanslutning.
error-rate-limited = Servern är upptagen. Försök igen om en stund.
error-generic = Något gick fel. Försök igen.

error-invalid-email = Den e-postadressen är inte giltig.
error-invalid-password = Det lösenordet är inte giltigt.
error-password-too-short = Lösenordet måste vara minst 12 tecken.
error-client-outdated = Den här versionen av appen är föråldrad. Uppdatera den för att logga in.
error-invalid-link = Den här länken är inte giltig.
error-batch-too-large = För många objekt på en gång.
error-payers-required = Välj minst en betalare.
error-debtors-required = Välj minst en person som är skyldig.
error-duplicate-participant = En deltagare förekommer två gånger på samma sida.
error-participant-not-in-project = Den deltagaren är inte med i projektet.
error-too-many-participants = För många deltagare för en utgift.
error-invalid-credentials = Fel e-post eller lösenord.
error-unauthenticated = Logga in för att göra det.
error-email-not-verified = Din e-postadress är inte verifierad ännu.
error-project-not-found = Det här projektet finns inte längre.
error-expense-not-found = Den här utgiften finns inte längre.
error-storage-full = Lagringsutrymmet är fullt: nyckeln till det här projektet kunde inte sparas på den här enheten. Spara delningslänken.
error-user-not-found = Den här deltagaren finns inte längre.
error-tricount-not-found = Tricount hittades inte, eller så gav dess API ett fel.
error-too-many-members = Projektet har nått sin gräns för medlemmar.
error-identity-taken = Ett annat konto har redan gjort anspråk på den här deltagaren.
error-claim-proof-invalid = Den här enheten har inte projektnyckeln och kan därför inte göra anspråk på en deltagare. Öppna delningslänken igen.
error-user-has-payments = Den här deltagaren har utgifter i projektet och kan inte tas bort.
error-resend-cooldown = Vänta 60 sekunder innan du begär ett nytt mejl.
error-self-friend-request = Du kan inte lägga till dig själv som vän.
error-not-a-friend = Du kan bara bjuda in personer från din vänlista.
error-friend-has-no-key = Den här vännen har inte öppnat den senaste versionen av appen ännu. Be hen logga in en gång och försök sedan igen.
error-friend-request-not-found = Den här vänförfrågan finns inte längre.
error-invitation-not-found = Den här inbjudan finns inte längre.
error-too-many-friend-requests = För många vänförfrågningar just nu. Försök igen imorgon.
error-too-many-invitations = För många väntande inbjudningar.
error-invalid-kdf-salt = Krypteringsinställningarna är ogiltiga. Uppdatera appen och försök igen.
error-mixed-project-batch = De här deltagarna tillhör inte samma projekt.
error-invalid-payload = Den här versionen av appen skickade data som servern inte accepterar. Uppdatera den och försök igen.
error-invalid-public-key = Din krypteringsnyckel är ogiltig. Uppdatera appen och försök igen.
error-display-name-stale = Ditt namn ändrades på en annan enhet. Försök igen.
error-payment-methods-stale = Dina betaluppgifter ändrades på en annan enhet. Ladda om och försök igen.

### Auth

field-email = E-post
field-email-placeholder = du@exempel.se
field-password = Lösenord
field-name = Namn
field-name-placeholder = Anna Andersson

login-title = Logga in
login-submit = Logga in
login-submitting = Loggar in…
login-password-placeholder = Ditt lösenord
login-no-account = Har du inget konto än?
login-unverified = Din e-postadress är inte verifierad ännu. Kolla din inkorg, eller skicka länken igen.
login-maybe-unverified = Har du precis registrerat dig? Verifiera först din adress med länken vi skickade, eller skicka den igen.
login-resend = Skicka verifieringslänken igen
login-resending = Skickar…
login-resend-sent = Mejl skickat - kolla din inkorg.

register-submit = Skapa ett konto
register-submitting = Skapar…
register-have-account = Har du redan ett konto?
register-password-placeholder = Minst 12 tecken
register-password-warning = Skriv ner ditt lösenord: vi ser det aldrig och kan inte ge dig det igen.
register-check-email-title = Kolla din e-post
register-email-sent = Mejl skickat
register-email-sent-hint = Klicka på länken i din inkorg för att aktivera ditt konto.
register-not-received-prefix = Fick du inget? Kolla skräpposten, eller
register-sign-in-link = logga in
register-not-received-suffix = för att skicka länken igen.
register-terms-prefix = Genom att skapa ett konto godkänner du våra
register-terms-link = användarvillkor
register-terms-and = och vår
register-privacy-link = integritetspolicy
register-invited-title = En delningsförfrågan väntar på dig
register-invited-body = Skapa ditt konto med adressen som fick inbjudan: förfrågan dyker upp där.
register-email-from-link = Ifyllt från länken: kolla att det är din adress.
register-perks-title = Med ett konto
register-perk-friends = Vänner lägger till dig med din adress
register-perk-payment = Dela dina betalningsuppgifter med ett tryck
register-continue-without = Fortsätt utan konto
register-continue-without-hint = Förfrågan väntar i 30 dagar: skapa ett konto med den här adressen när du vill.

settings-title = Inställningar
settings-preferences = Inställningar
settings-preferences-local = Sparade på den här enheten.
settings-preferences-synced = Synkade med ditt konto, krypterade.
settings-anonymous-title = Du är inte inloggad
settings-upsell-title = Dina projekt, på alla enheter
settings-upsell-free = Gratis

account-logout = Logga ut
account-logging-out = Loggar ut…
account-delete-title = Ta bort mitt konto
account-delete-confirm-title = Ta bort konto
account-delete-confirm-message = Ditt konto, dina sessioner och din projektlista tas bort permanent. Utan ditt lösenord blir den krypterade datan i ett delat projekt oläsbar för dig - det går inte att ångra.
erase-device-title = Rensa den här enheten?
erase-device-body = Projekten, deras nycklar och cachen på den här enheten raderas, sedan avslutas din session. Dina projekt finns kvar i ditt konto: logga in igen för att få tillbaka dem.
erase-device-checking = Kontrollerar att dina projekt finns i ditt konto…
erase-device-pending = Ändringar som väntar på att skickas: { $count }. Anslut till internet igen och försök sedan på nytt.
erase-device-pending-unsent = Ändringar som inte kan skickas: { $count }. Släng dem under ”Ej skickade ändringar” och försök sedan på nytt.
erase-device-unreachable = Kunde inte kontrollera att dina projekt finns i ditt konto. Kontrollera din anslutning och försök sedan på nytt.
erase-device-at-risk = De här projekten finns inte i ditt konto och går förlorade. Vill du behålla dem, avbryt och kopiera först deras länk:
erase-device-unconfirmed = Ett projekt som skapats på den här enheten har inte bekräftats av servern. Om det finns har bara den här enheten dess nyckel, och rensar du går det förlorat för gott.
erase-device-unconfirmed-other-account = Det skapades med ett annat konto: logga först in med det kontot för att behålla det.
erase-device-unfinished = Säkringen är inte klar: efter rensningen kan den här enheten inte längre slutföra den.
erase-device-confirm = Rensa och logga ut
erase-device-confirm-anyway = Rensa ändå
erase-device-erasing = Rensar…

settings-payment-methods = Betalningsuppgifter
payment-method-kind = Metod
payment-method-kind-other = Annat
payment-method-label = Namn
payment-method-label-placeholder = Huvudkonto
payment-method-value = Uppgifter
payment-method-value-placeholder = IBAN, telefonnummer, användarnamn…
payment-method-add = Lägg till
payment-method-deleted = Betalningsmetod borttagen.
payment-method-value-required = Fyll i uppgifterna för varje betalningsmetod, eller ta bort den.
payment-method-label-required = Ge din egen metod ett namn.
payment-method-too-long = Det är för långt - korta ner det.
payment-method-invalid-characters = Ta bort radbrytningar eller osynliga tecken.
payment-method-limit = Du kan spara upp till { $max } betalningsmetoder.
payment-methods-saved = Betalningsuppgifter sparade.
payment-methods-offline = Du måste vara online för att spara dina betalningsuppgifter.
payment-methods-stale = Dina betalningsuppgifter ändrades på en annan enhet. De har laddats om - försök igen.
payment-methods-key-missing = Logga in igen för att hantera dina betalningsuppgifter.
payment-method-copy = Kopiera { $name }
payment-method-copied = Kopierat.
payment-method-copy-failed = Det gick inte att kopiera - markera texten och kopiera den för hand.

verify-email-checking = Verifierar din e-postadress…
verify-email-welcome = E-post verifierad - välkommen till Counted!
verify-email-request-waiting = E-post verifierad. En delningsförfrågan väntar på dig.
verify-email-back-to-login = Tillbaka till inloggning
verify-email-intro = Ange ditt lösenord för att bekräfta att adressen är din.
verify-email-submit = Verifiera min adress
verify-email-link-damaged = Den här länken verkar ofullständig. Öppna den igen från mejlet, eller kopiera hela länken till din webbläsare.
verify-email-link-dead = Den här länken fungerar inte längre. Den kan ha gått ut (länkar gäller i 24 timmar) eller ersatts av en nyare registrering. Öppna det senaste mejlet, eller få en ny länk nedan.
verify-email-new-link = Få en ny länk

### Project status

project-archive = Arkivera
project-sheet-invite = Bjud in
project-sheet-recurring = Återkommande
project-sheet-edit = Redigera projekt
project-sheet-close = Stäng projekt
project-sheet-archive = Arkivera projekt
project-sheet-reopen = Öppna projekt igen
project-sheet-unarchive = Återställ projekt från arkiv
project-sheet-leave = Lämna projekt

### Dates

date-long = { $day } { $month } { $year }

month-1 = januari
month-2 = februari
month-3 = mars
month-4 = april
month-5 = maj
month-6 = juni
month-7 = juli
month-8 = augusti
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
month-short-8 = aug
month-short-9 = sep
month-short-10 = okt
month-short-11 = nov
month-short-12 = dec

### Actions

add = Lägg till
create = Skapa
creating = Skapar…
edit = Redigera
duplicate = Duplicera
leave = Lämna
close = Stäng
paste = Klistra in
join = Gå med
import = Importera
importing = Importerar…
field-description = Beskrivning
field-date = Datum
date-today = I dag
date-yesterday = I går
field-optional = Valfritt

### Projects

projects-filter-active = Aktiva
projects-filter-all = Alla
projects-count-label = Projekt
projects-empty = Inga projekt
projects-offline-banner = Offlinedata - anslut igen för att uppdatera.
demo-banner = Demoprojekt - skrivskyddat.
demo-start-own = Starta ett eget projekt
demo-badge = Demo
demo-bar = Dina ändringar försvinner när du stänger den här fliken.
demo-leave = Kom igång på riktigt
demo-preparing = Förbereder din demo…
demo-failed = Demon kunde inte förberedas.
demo-sign-in-blocked = Inloggning är avstängd i demon. Lämna den för att logga in eller skapa ett konto; dina egna projekt är orörda.
projects-no-local-data = Ingen lokal data
projects-no-local-data-hint = Logga in för att ladda dina projekt för första gången.
projects-add = Lägg till ett projekt
projects-create = Skapa ett projekt
projects-personal-expense = Personlig utgift
personal-expense-banner = Tillagd i Mina utgifter
personal-create-signup = Skapa ett konto
personal-default-name = Mina utgifter
personal-start-line = Krypterade på dina enheter.
personal-start-action = Skapa Mina utgifter
my-spending-prev-month = Föregående månad
my-spending-next-month = Nästa månad
my-spending-spent = Du har spenderat
my-spending-groups = Grupper
my-spending-income = Inkomster
my-spending-balance = Månadens saldo
my-spending-unconverted = Andelar i en annan valuta lämnas utanför tills en kurs är känd.
my-spending-empty = Inget den här månaden
my-spending-empty-hint = Lägg till en utgift med +. Dina andelar i grupper visas här automatiskt.
my-spending-share-of = av { $amount }
my-spending-uncounted = räknas inte
payer-you = dig
expense-received-by = mottagen av
counted-switch = Räkna med i Mina utgifter
counted-switch-on = På: din andel läggs till Mina utgifter
counted-switch-off = Av: din andel visas inte i Mina utgifter
counted-groups = Grupper som räknas
counted-groups-intro = Din andel i dessa grupper läggs till Mina utgifter och budgetarna.
counted-groups-converted = { $from }, omräknat till { $to }
counted-groups-encrypted = Valet är krypterat med ditt konto och följer dina enheter.
counted-groups-empty = Inga grupper på den här enheten ännu.
counted-save-failed = Valet kunde inte sparas. Försök igen.
budget-left = { $amount } kvar
budget-over = Överskriden med { $amount }
budget-empty = Ingen budget
budget-define = Sätt en budget
budget-sheet-title = Budget
budget-average = Snitt senaste 3 månaderna: { $amount }
budget-month = Månadsbudget
budget-per-day = cirka { $amount } per dag
budget-month-start = Månaden börjar den
off-budget = Utanför budget
off-budget-undo = Tillbaka i budgeten
budget-rollover = För över resten till nästa månad
carry-spent = { $amount } räknat
month-day = { $day } { $month }
budget-upcoming = Kommande
budget-by-category = Per kategori
budget-ceilings =
    { $count ->
        [0] Inget tak
        [one] { $count } tak
       *[other] { $count } tak
    }
my-spending-groups-read = { $read } av { $total } grupper medräknade
budget-for = Budget { $category }
budget-alert = Varna mig vid 80 %
budget-alert-hint = Beräknas på den här enheten
budget-invalid = Ogiltigt belopp för { $category }.
budget-offline = Budgetar kan bara sparas online. Anslut igen och försök på nytt.
budget-alert-near = { $category }: { $percent } % av månadens budget
budget-alert-over = { $category }: månadens budget är överskriden
budget-total-near = { $percent } % av månadens budget
budget-total-over = Månadens budget är överskriden
my-spending-search-summary =
    { $count ->
        [one] { $count } resultat
       *[other] { $count } resultat
    } · { $total } · personliga och grupper, alla månader
projects-join = Gå med i ett projekt
projects-import-tricount = Importera från Tricount
project-actions = Projektåtgärder

status-ongoing = Pågående
status-closed = Avslutat
status-archived = Arkiverat

nav-help = Hjälp
nav-privacy = Integritetspolicy
nav-terms = Användarvillkor
nav-legal = Juridisk information

leave-project-title = Lämna projektet?
leave-project-message = Du förlorar åtkomsten från den här enheten. Om ingen medlem finns kvar tas projektet och alla dess utgifter bort permanent.
leave-project-unsent = Ändringar som väntar på att skickas: { $count }. Att lämna projektet raderar dem från den här enheten.

add-project-title = Nytt projekt
add-project-name-label = Projektnamn
add-project-name-placeholder = Min resa, Kollektivet 2024…
add-project-participants = Deltagare
add-project-offline = Du kan inte skapa ett projekt offline. Anslut igen och försök på nytt.
add-project-name-required = Projektet behöver ett namn.
add-project-recovered = Ett projekt du skapade tidigare, ”{ $name }”, har just återställts. Kolla det innan du skapar ett nytt.
project-still-confirming = Ett projekt du just skapade bekräftas fortfarande. Försök igen om två minuter.

join-link-label = Delningslänk
join-link-hint = Länken innehåller dekrypteringsnyckeln - kopiera hela.
join-invalid-link = Den länken är inte giltig. Klistra in hela delningslänken, inklusive delen efter #.
join-wrong-project = Den länken gäller ett annat projekt.

import-tricount-link-label = Tricount-länk eller -nyckel
import-tricount-key-required = Ange en Tricount-länk eller -nyckel.
import-tricount-unimportable = Inget importerades: den här Tricounten har medlemmar med Tricount-konto eller belopp som inte går ihop (berörda poster: { $count }).
projects-import = Importera ett projekt
import-from-tricount = Från Tricount
import-from-file = Från en .json-fil
import-paste = Klistra in från urklipp
import-privacy = Läses på den här enheten. Varje utgift krypteras innan den skickas: servern kan inte läsa den.
import-no-file = Ingen fil än?
import-copy-prompt = Kopiera prompten till en AI-assistent
import-guide = Formatguide (på engelska)
import-assistant-hint = Klistra in prompten i konversationen och sedan dina utgifter. Assistenten läser allt: byt ut namn mot initialer om du vill.
import-prompt-copied = Prompten kopierad
import-check-title = Kontrollera importen
import-new-project = { $currency } · nytt projekt
import-export-copy = { $currency } · kopia av en Counted-export
import-participants = { $count ->
    [one] 1 deltagare
   *[other] { $count } deltagare
}
import-balances = Saldon efter importen · { $count ->
    [one] 1 deltagare
   *[other] { $count } deltagare
}
import-see-all = Visa de { $count } andra
import-count-expense = { $count ->
    [one] 1 utgift
   *[other] { $count } utgifter
}
import-count-transfer = { $count ->
    [one] 1 överföring
   *[other] { $count } överföringar
}
import-count-gain = { $count ->
    [one] 1 inkomst
   *[other] { $count } inkomster
}
import-no-entries = Inga utgifter
import-period = { $from } till { $to }
import-converted = Omräknat från { $currencies }
import-inferred-categories = { $count ->
    [one] 1 utgift får en kategori utifrån sitt namn.
   *[other] { $count } utgifter får en kategori utifrån sina namn.
}
import-cents-adjusted = { $count ->
    [one] 1 fördelning justerades med ett öre.
   *[other] { $count } fördelningar justerades med ett öre.
}
import-legacy-negatives = { $count ->
    [one] 1 post behåller ett negativt belopp, så som en äldre version av Counted skrev det.
   *[other] { $count } poster behåller ett negativt belopp, så som en äldre version av Counted skrev dem.
}
import-export-lost = Inte överfört: återkommande utgifter (de som redan skapats behålls), egna eller omdöpta kategorier, emojin och budgetarna, vem som gjort anspråk på vilken deltagare, vem som lade till varje utgift. Servern kan inte läsa kopian, bara gissa att den upprepar ett befintligt projekt.
import-removed-unknown = Den här exporten kommer från en äldre version: borttagna deltagare kommer tillbaka som deltagare.
import-compare = Jämför med din egen bokföring. Counted kontrollerar att varje utgift går ihop, men kan inte veta om ett belopp har lästs fel.
import-clear-clipboard = Rensa urklipp efter importen
import-clear-clipboard-hint = Bara det kopierade objektet rensas, inte tangentbordets historik.
import-clipboard-not-cleared = Urklipp kunde inte rensas.
import-confirm = Importera projektet
import-confirm-empty = Skapa projektet
import-sending-title = Importerar
import-sent-count = Skickade poster: { $sent } / { $total }
import-sending-hint = Utgifterna krypteras på den här enheten innan de skickas. Håll Counted öppet tills det är klart.
import-failed-title = Importen misslyckades
import-failed-count = { $count ->
    [one] 1 problem.
   *[other] { $count } problem.
} Inget skapades. Rätta till det och försök igen.
import-entry = Post { $number }
import-entry-named = Post { $number } ”{ $name }”
import-field-line = { $field }: { $message }
import-more-problems = och { $count } till
import-copy-problems = Kopiera problemen
import-copy-problems-hint = Om en AI-assistent skrev filen, klistra in dem i samma konversation: den vet hur den ska rättas. Annars skickar du dem till den som gav dig filen.
import-problems-copied = Problemen kopierade
import-pick-again = Välj en annan fil
import-paste-again = Klistra in igen
import-pick-file = Välj en fil
import-field-project = Projekt
import-field-participants = Deltagare
import-field-name = Namn
import-field-date = Datum
import-field-amount = Belopp
import-field-paid-by = Betald av
import-field-split = För vem
import-field-type = Typ
import-field-currency = Valuta
import-field-rate = Kurs
import-field-category = Kategori
import-field-description = Anteckning
import-problem-unknown-field = okänt fält ”{ $key }”
import-problem-unknown-field-unnamed = ett fältnamn ingår inte i formatet
import-problem-missing-field = fältet ”{ $key }” saknas
import-problem-null-field = ”{ $key }” är null
import-problem-duplicate-key = ”{ $key }” står två gånger i samma objekt
import-problem-wrong-shape = värdet har fel typ
import-problem-shape-paid-by = måste vara ett namn eller ett objekt med namn och belopp
import-problem-shape-split = måste vara en lista med namn, {"{"}"amounts": ...{"}"} eller {"{"}"parts": ...{"}"}
import-problem-not-a-participant = ”{ $name }” är inte deltagare
import-problem-appears-twice = ”{ $name }” förekommer två gånger
import-problem-twins = ”{ $first }” och ”{ $second }” kan förväxlas med varandra
import-problem-hidden = innehåller ett osynligt tecken ({ $char })
import-problem-too-many-marks = för många accenter på en bokstav
import-problem-empty = är tomt
import-problem-too-long = längre än { $max } tecken
import-problem-not-positive = måste vara ett positivt tal
import-problem-amount-out-of-range = beloppet ligger utanför tillåtet intervall
import-problem-too-many-decimals = fler än två decimaler
import-problem-bad-date = ”{ $value }” måste skrivas ÅÅÅÅ-MM-DD
import-problem-date-out-of-range = { $value } ligger utanför tillåtet intervall
import-problem-sum-mismatch = summan ({ $total }) stämmer inte med beloppet ({ $expected })
import-problem-bad-parts = andelarna måste vara positiva tal
import-problem-transfer-needs-split = en överföring behöver ett ”split”
import-problem-sends-and-receives = ”{ $name }” både skickar och tar emot den här överföringen
import-problem-currency-needs-rate = ”currency” behöver ett ”rate”
import-problem-same-currency = ”{ $code }” är projektets valuta
import-problem-unknown-currency = okänd valuta ”{ $code }”
import-problem-bad-rate = kursen måste vara ett positivt tal
import-problem-converted-out-of-range = det omräknade beloppet ligger utanför tillåtet intervall
import-problem-conversion-mismatch = beloppet stämmer inte med ursprungsbeloppet gånger kursen
import-problem-unknown-category = okänd kategori ”{ $id }”
import-problem-unknown-type = okänd typ ”{ $value }”
import-problem-too-many-entries = för många poster: { $count }, högst 5000
import-problem-too-many-people = { $count } personer, högst 100
import-problem-no-people = inga deltagare
import-problem-file-total = posterna blir sammanlagt mer än 10 000 000 000 000
import-problem-row-unreadable = kunde inte läsas i exporten: exportera projektet igen från en enhet där det går att öppna
import-refused-too-large = Filen eller den kopierade texten är större än 5 MB. Dela upp den i två projekt.
import-refused-not-text = Det här är inte text. Spara det igen som en .json-fil.
import-refused-no-code = Urklipp innehåller ingen importkod. Kopiera hela svaret från assistenten och tryck sedan på ”Klistra in igen”.
import-refused-prompt = Urklipp innehåller prompten, inte assistentens svar. Klistra in prompten i konversationen med din assistent, lägg till dina utgifter, kopiera sedan hela svaret och tryck på ”Klistra in igen”.
import-refused-problem-list = Urklipp innehåller listan över problem. Klistra in den i konversationen med assistenten och kopiera sedan det rättade svaret.
import-refused-tricount = Urklipp innehåller en Tricount-länk. Använd ”Från Tricount” i stället.
import-refused-cut-off = Svaret verkar avbrutet. Be assistenten om en .json-fil i stället för text.
import-refused-malformed = Texten är felformaterad på rad { $line }, kolumn { $column }. Ofta saknas ett kommatecken eller citattecken. Be assistenten om filen igen.
import-refused-too-complex = Texten är för djupt nästlad eller för lång på rad { $line }, kolumn { $column }.
import-refused-not-counted = Inte en importfil från Counted.
import-refused-newer-version = Den här filen kommer från en nyare version: uppdatera Counted.
import-refused-unreadable = Filen kunde inte läsas. Spara den igen som en .json-fil.
import-clipboard-empty = Urklipp innehåller ingen text. Kopiera svaret igen. Ett lösenord som kopierats från en lösenordshanterare läses aldrig.
import-clipboard-denied = Counted kunde inte läsa urklipp. Tillåt inklistring när du tillfrågas, eller välj en fil.
import-clipboard-denied-ios = Counted kunde inte läsa urklipp. Tillåt det under Inställningar > Counted > Klistra in från andra appar, eller välj en fil.
import-clipboard-blocked-web = Counted kunde inte läsa urklipp. Tillåt urklipp i webbplatsens inställningar, eller välj en fil.
import-unfinished = Importen är inte klar. Saldona är ofullständiga tills den är klar.
import-resume = Återuppta
import-resume-wrong-file = Det här är inte filen som importen började med. Välj samma fil igen eller kopiera samma text.
import-resume-tricount-changed = Den här Tricount har ändrats sedan importen startade. Lämna projektet och importera den igen.
import-elsewhere = Import pågår på en annan enhet. Saldona är ofullständiga tills den är klar. Öppna projektet igen senare.
import-finish-anyway = Slutför ändå
import-finish-anyway-warning = Vissa poster kan saknas. Projektet visar saldona för det som importerades.

### Expenses

save = Spara
saving = Sparar…
adding = Lägger till…
link-copied = Länk kopierad
missing-encryption-key = Krypteringsnyckel saknas.
missing-encryption-key-title = Krypteringsnyckel saknas
missing-encryption-key-hint = Länken du använde innehåller inte nyckeln som behövs för att dekryptera projektet. Använd hela länken som den som skapade det delade.
project-locked-hint = Den här enheten har inte projektets nyckel. Öppna dess delningslänk för att låsa upp det.
expenses-unreadable = Vissa poster kan inte läsas på den här enheten och räknas inte med i summorna. Uppdatera appen för att se dem.
project-unlock = Lås upp
project-no-local-data-hint = Logga in för att ladda projektets data för första gången.
project-gone-title = Det här projektet finns inte längre
project-gone-hint = Det togs bort när den sista medlemmen lämnade. Delningslänken fungerar inte längre, även om du öppnar den igen.

expense-add = Lägg till en utgift
transfer-add = Lägg till en överföring
expense-edit-title = Redigera utgiften
expense-category = Kategori
expense-category-auto = Auto · { $emoji }
emoji-picker-label = Emoji
emoji-none = Ingen emoji
expense-currency = Beloppets valuta
amount-op-add = Plus
amount-op-subtract = Minus
amount-op-multiply = Gånger
amount-op-divide = Delat med
amount-op-equals = Lika med
amount-op-done = Klar
expense-rate = Växelkurs (valfritt)
expense-rate-hint = Lämna tomt för att använda Europeiska kommissionens (InforEuro) kurs för { $month }: 1 { $from } = { $rate } { $to }.
expense-rate-invalid = Ange en växelkurs större än 0.
expense-rate-unavailable = Ingen automatisk kurs tillgänglig - ange en för hand.
expense-delete-title = Ta bort utgiften
expense-delete-message = ”{ $name }” tas bort permanent. Det går inte att ångra.
expense-inconsistent-amounts = Beloppen stämmer inte
expenses-empty = Inga utgifter
expenses-show-more = Visa fler ({ $count } kvar)

expense-type-expense = Utgift
expense-type-transfer = Överföring
expense-type-gain = Inkomst
expense-type-group = Typ
expense-paid-by = betald av
expense-sent-by = skickad av

expense-name-required = Ett namn krävs.
expense-amount-not-positive = Beloppet måste vara större än 0.
expense-amount-unclear = Otydligt belopp. Kontrollera det röda.
expense-no-payer = Välj minst en betalare.
expense-no-debtor = Välj minst en person som är skyldig.
expense-invalid-date = Det datumet är inte giltigt.
expense-payers-mismatch = Betalarna summerar till { $sum }, vilket inte stämmer med utgiftens belopp ({ $total }).
expense-debtors-mismatch = De skyldiga summerar till { $sum }, vilket inte stämmer med utgiftens belopp ({ $total }).

participants-none = Ingen
participants-everyone = Alla ({ $count })
participants-some = { $count } av { $total }
participants-select-all = Markera alla
participants-by-shares = Efter andelar
split-amounts = Belopp
participants-remaining = { $amount } kvar
participants-over-by = { $amount } för mycket
participants-who-paid = Vem betalade?
participants-who-received = Vem tog emot?
participants-who-transfers = Vem för över?
participants-who-receives = Vem tar emot?
participants-for-whom = För vem?

stats-total-expenses = Totala utgifter
stats-my-expenses = Mina utgifter

tab-expenses = Utgifter
tab-balance = Saldo
tab-reimbursements = Gör upp
balance-gets-back = Får tillbaka
balance-owes = Är skyldig
balance-settled = Kvitt
reimbursements-empty-title = Allt är uppgjort!
reimbursements-empty-hint = Förslag på uppgörelser visas här när räkenskaperna inte går ihop
reimbursement-owes = { $debtor } är skyldig { $creditor }
reimbursement-record = Gör upp
settlement-recorded = Uppgörelse registrerad.
reimbursement-pay-with = Betala
reimbursement-pay-shared-by-title = Delat av { $name }
reimbursement-pay-check-recipient = Kontrollera mottagarnamnet som din app visar innan du skickar.
reimbursement-pay-title = Betala { $name }
reimbursements-mine-title = Du är skyldig
reimbursements-others-title = Andra återbetalningar
copy = Kopiera

user-selection-title = Vilken deltagare är du?
user-selection-hint = Välj ditt namn i listan.
user-selection-required = Välj en deltagare.
identity-claimed = Kopplad till ett konto
identity-claimed-by = { $name }s konto
identity-taken-repick = Ett annat konto har gjort anspråk på deltagaren du använde. Välj en annan.
participant-gone-repick = Deltagaren du använde har tagits bort från projektet. Välj en annan.

edit-project-title = Redigera projektet
edit-project-new-badge = ny
edit-project-deferred-new-members = tillägg av nya medlemmar
edit-project-deferred-removals = borttagning av medlemmar
edit-project-offline-deferred = Offline: { $items } tillämpas när du ansluter igen.

export-failed = Exporten misslyckades: { $reason }

history-expense-added = Utgift tillagd: { $name }
history-expense-edited = Utgift redigerad: { $name }
history-expense-deleted = Utgift borttagen: { $name }
move-expense = Flytta till ett projekt
move-expense-title = Flytta till…
move-current = Nuvarande
move-converted = { $currency }, omräknat till månadens kurs
move-note-personal = Du väljer vem som betalade och för vem i nästa steg. Utgiften lämnar Mina utgifter.
move-note-group = Utgiften lämnar { $project } för alla medlemmar, och gruppens saldo räknas om. Du väljer vem som betalade och för vem i nästa steg.
move-banner = Från { $from } till { $to }
move-submit = Flytta
move-done = Utgift flyttad till { $project }
history-expense-moved = Utgift flyttad till ett annat projekt: { $name }
personal-badge = Personlig
move-members =
    { $count ->
        [one] { $count } medlem
       *[other] { $count } medlemmar
    }
history-project-edited = Projekt redigerat: { $name }
history-name-changed = Namn: ”{ $from }” → ”{ $to }”
history-description-added = Beskrivning tillagd: ”{ $value }”
history-description-removed = Beskrivning borttagen: ”{ $value }”
history-description-changed = Beskrivning: ”{ $from }” → ”{ $to }”

### Sweep

field-amount = Belopp
expense-name-placeholder = Restaurang, matvaror…
name-suggestions = Förslag
expense-actions = Utgiftsåtgärder
expense-your-share = Din andel
expense-your-share-value = Din andel: { $amount } { $currency }
expense-share-percent = { $percent } %
expense-added-by = Tillagd av { $name } den { $date }
expense-inconsistent-detail = Beloppen stämmer inte: { $paid } betalt, { $owed } skyldigt, för en utgift på { $total }. Redigera utgiften för att rätta till det.
missing-access-key = Åtkomstnyckel saknas. Öppna projektet via dess delningslänk.
filter-all = Alla
filter-my-payments = Mina betalningar
filter-my-debts = Vad jag är skyldig
expense-filter-group = Filter
expenses-search = Sök utgifter
expenses-no-match = Inga utgifter matchar.
expenses-search-open = Sök
expenses-search-clear = Rensa sökning
expenses-search-summary =
    { $count ->
        [one] { $count } resultat
       *[other] { $count } resultat
    } · { $total } · alla månader
participants-shares-for = Andelar för { $name }
participants-amount-for = Belopp för { $name }
participants-unfix = Lås upp beloppet för { $name }
reimbursement-add = Lägg till en uppgörelse
project-forget = Ta bort från min lista
project-history-title = Historik
history-kind-add = Tillagd
history-kind-delete = Borttagen
history-kind-edit = Redigerad
export = Exportera
export-json = Exportera JSON
export-csv = Exportera CSV
share-link = Dela
copy-link = Kopiera länk
in-app-browser = Fortsätt i din webbläsare: den här appen kan tappa bort projektet.
copy-link-failed = Det gick inte att kopiera länken
open-in-app = Öppna i appen
not-found-title = Sidan hittades inte
not-found-back = Tillbaka till projekten

### Charts

charts-period = Period
period-all = Allt
period-month = Månad
period-3months = 3 mån
period-year = År
period-custom = Anpassad
charts-tab-categories = Kategorier
charts-tab-trends = Trender
charts-total-spent = Totalt spenderat
charts-avg-per-person = Snitt per person
charts-expense-count =
    { $count ->
        [one] { $count } utgift
       *[other] { $count } utgifter
    }
charts-nothing-to-show = Inget att visa
charts-my-share-skipped =
    { $count ->
        [one] 1 projekt räknas inte med - ingen deltagare vald, eller så laddades inte dess data.
       *[other] { $count } projekt räknas inte med - ingen deltagare vald, eller så laddades inte deras data.
    }

### Categories

category-food = Mat
category-transport = Transport
category-accommodation = Boende
category-leisure = Fritid
category-shopping = Shopping
category-services = Tjänster
category-parties-gifts = Fester & presenter
category-other = Annat
categories-manage = Hantera kategorier
categories-title = Kategorier
categories-yours = Dina kategorier
categories-builtin = Standard
categories-add = Lägg till en kategori
categories-in-parent = i { $parent }
categories-renamed-from = omdöpt · ursprungligen { $name }
categories-hidden-hint = dold · utgifterna hamnar i { $other }
categories-always-shown = visas alltid
categories-hidden = Dold
categories-new = Ny kategori
categories-edit = Redigera kategori
categories-parent = Räknas i
categories-parent-hint = I statistiken för alla dina projekt räknas { $name } i { $parent }.
categories-create = Skapa
categories-hide = Dölj den här kategorin
categories-hide-hint = Dess utgifter visas i { $other } för alla medlemmar.
categories-delete-title = Ta bort ”{ $name }”?
categories-delete-body = De berörda utgifterna ({ $count }) går tillbaka till { $parent }. Ingen utgift tas bort.
categories-delete-body-unknown = Dess utgifter går tillbaka till { $parent }. Ingen utgift tas bort.
categories-delete-warning = Kategorin försvinner för alla medlemmar i projektet.
categories-summary-created = Skapade: { $count }
categories-summary-renamed = Omdöpta: { $count }
categories-summary-hidden = Dolda: { $count }
categories-summary-default = Inga egna kategorier
categories-offline = Kategorier kan bara hanteras online. Anslut igen och försök på nytt.
categories-error-too-many = Ett projekt har högst 20 egna kategorier.
categories-error-full = Projektet har nått sin gräns för kategorier.
categories-error-name = Ge kategorin ett namn.
categories-error-missing = Kategorin har ändrats under tiden. Stäng och försök igen.
history-category-created = Kategori skapad: { $name }
history-category-edited = Kategori redigerad: { $name }
history-category-deleted = Kategori borttagen: { $name }
default-shares-title = Standardfördelning
default-shares-caption = Standardandelar när du lägger till en utgift
default-shares-less = En andel mindre för { $name }
default-shares-more = En andel till för { $name }
default-shares-count =
    { $count ->
        [one] { $count } andel
       *[other] { $count } andelar
    }
charts-project = Projekt
charts-all-projects = Alla projekt
charts-date-from = Från
charts-date-to = Till
charts-total = Totalt
charts-tab-people = Personer
charts-tab-projects = Projekt
charts-scope = Vems utgifter
charts-scope-group = Grupp
charts-scope-me = Jag
charts-currency = Valuta
charts-my-share = Min andel
charts-share-of-total = { $pct } % av { $total }
charts-i-paid = Jag betalade
charts-paid-more = { $amount } mer än min andel
charts-paid-less = { $amount } mindre än min andel
charts-paid-even = Exakt min andel
charts-part-title = Din del av varje kategori
charts-part-desc = Grått är vad gruppen spenderade, färg är vad du konsumerade.
charts-breakdown-title = Fördelning per kategori
charts-breakdown-desc = Tryck på en sektor eller rad för att se utgifterna.
charts-of-total = { $amount } av { $total }
charts-show-all = Visa alla ({ $count })
charts-show-less = Visa färre
charts-spend-title = Utgifter över tid
charts-group-by = Gruppera per
bucket-day = Dag
bucket-week = Vecka
bucket-month = Månad
charts-avg = snitt
charts-cat-title-day = { $category }, dag för dag
charts-cat-title-week = { $category }, vecka för vecka
charts-cat-title-month = { $category }, månad för månad
charts-cat-desc = Välj en kategori för att följa den över tid.
charts-running-title = Löpande summa
charts-running-desc = Sedan { $date }.
charts-avg-per-day = { $amount } / dag i snitt
charts-avg-per-week = { $amount } / vecka i snitt
charts-avg-per-month = { $amount } / månad i snitt
charts-people-title = Vem bar gruppen
charts-people-desc = Vad varje person betalade, bredvid vad de konsumerade.
charts-paid = Betalt
charts-fair-share = Rättvis andel
charts-you = (du)
charts-net-more = betalade mer
charts-net-less = betalade mindre
charts-balance-title = Ditt saldo över tid
charts-balance-desc = Ovanför linjen är gruppen skyldig dig. Under den är du skyldig gruppen.
charts-owed = Du ska få
charts-owe = Du är skyldig
charts-projects-title = Din andel per projekt
charts-projects-desc = Summor hålls per valuta.
history-empty = Inga händelser
history-by = Av { $name }
not-found-hint = Den här sidan finns inte, eller har flyttats.
payers-title-paid-by = Betald av
payers-title-sender = Avsändare
payers-title-received-by = Mottagen av
gain-rule-notice = Från och med nu är den som tar emot en inkomst skyldig de andra deras del. Saldona i den här gruppen har ändrats, och en avräknad grupp kan visa skulder igen: reglera dem med en överföring.
gain-rule-notice-dismiss = Uppfattat
debtors-title-debtors = Skyldiga
debtors-title-recipients = Mottagare
debtors-title-beneficiaries = Förmånstagare
debtors-title-for = För
debtors-title-recipient = Mottagare
expense-split-between = delat mellan { $count }
expense-people =
    { $count ->
        [one] { $count } person
       *[other] { $count } personer
    }

### Welcome

welcome-title = Din bokföring angår ingen annan.
welcome-subtitle = Dela utgifter med vänner.
welcome-note = Gratis. Inget konto behövs. Inga annonser.
welcome-link-title = En länk, och alla är med.
welcome-link-body = Ingen behöver skapa ett konto.
welcome-link-account = Ett konto? Aldrig ett krav. Det används för att hitta dina projekt på en annan enhet, bjuda in vänner från appen och dela dina betalningsuppgifter.
welcome-demo-project = Helg i Lyon
welcome-private-title = Ingen kan läsa dina räkenskaper. Inte ens vi.
welcome-private-body = Namn, belopp, projekt: allt krypteras på din enhet. Bara du har nyckeln.
welcome-private-names = Namn
welcome-private-amounts = Belopp
welcome-private-projects = Projekt
welcome-scan-title = Fota kvittot.
welcome-scan-body = Belopp, datum och kategori fylls i av sig själva. Allt sker i din telefon. Fotot sparas inte.
welcome-eu-title = 100 % europeiskt
welcome-no-ads = Inga annonser
welcome-no-trackers = Inga spårare
welcome-step = Steg { $current } av { $total }
welcome-next = Nästa
welcome-skip = Hoppa över
welcome-start = Kom igång
welcome-how-it-works = Hur fungerar det, egentligen?

### Help

help-intro = En vanlig fråga? Tryck för att fälla ut svaret.
help-create-project-q = Hur skapar jag ett projekt?
help-create-project-a = Från startskärmen, tryck på +-knappen längst ner. Ge projektet ett namn, välj valuta, så är du klar.
help-add-participants-q = Hur lägger jag till deltagare?
help-add-participants-a = Öppna projektet och lägg till deltagare från medlemslistan. Varje deltagare kan betala för eller vara skyldig för en utgift.
help-share-project-q = Hur delar jag ett projekt?
help-share-project-a = Dela projektets URL (den i adressfältet). Alla med länken kan se och redigera projektet.
help-add-expense-q = Hur lägger jag till en utgift?
help-add-expense-a = I ett projekt, tryck på +, ange beloppet, vem som betalade och vilka det ska delas mellan. Du kan också välja ett annat datum än idag.
help-types-q = Vad är skillnaden mellan utgift, överföring och inkomst?
help-types-expense = - ett köp gjort av en person och delat mellan flera.
help-types-transfer = - en återbetalning från en person till en annan, utan delning.
help-types-gain = - pengar som tagits emot (en återbäring, en gåva) och som tillhör flera personer: den som tog emot dem är skyldig de andra deras del.
help-gain-filter-q = Var hittar jag en inkomst i filtren?
help-gain-filter-a = En inkomst som du tagit emot finns under ”Vad jag är skyldig”: du är skyldig de andra deras del. En inkomst som du har en del i finns under ”Mina betalningar”.
help-past-date-q = Kan jag datera en utgift bakåt i tiden?
help-past-date-a = Ja, datumfältet är fritt. Postens skapelsetid sparas separat.
help-who-owes-q = Hur räknar Counted ut vem som är skyldig vad?
help-who-owes-a = Counted beräknar varje deltagares nettosaldo (vad hen lagt ut minus vad hen är skyldig) och föreslår sedan den kortaste serien överföringar som gör upp för alla.
help-minimal-transfers-q = Varför är antalet föreslagna överföringar minimalt?
help-minimal-transfers-a = Algoritmen parar först ihop saldon som tar ut varandra exakt, och går sedan igenom resten från största fordringsägare till största gäldenär. Resultatet: färre överföringar för att göra upp allt.
help-import-tricount-q = Hur importerar jag ett projekt från Tricount?
help-import-tricount-a = Från startskärmen, tryck på ”+”-knappen längst ner, sedan
help-import-tricount-b = Klistra in delningslänken för det Tricount du vill importera.
help-import-json-q = Hur importerar jag utgifter från en annan app eller ett kalkylark?
help-import-json-a = Counted läser en JSON-fil i sitt importformat, och en AI-assistent kan skriva en utifrån nästan vad som helst. Tryck på ”+”, sedan ”Importera ett projekt” och ”Kopiera prompten till en AI-assistent”, eller välj en fil du redan har.
help-encryption-q = Är min data krypterad?
help-encryption-a = Ja. Counted kombinerar två garantier:
help-encryption-e2ee-term = Totalsträckskryptering
help-encryption-e2ee-def = - allt mellan dig och servern skickas krypterat.
help-encryption-zero-term = Noll åtkomst
help-encryption-zero-def = - du krypterar datan innan den skickas, och servern lagrar bara chiffertext. Vi har inget sätt att läsa den.
help-encryption-see = För detaljer, se
help-forgot-password-q = Vad händer om jag glömmer mitt lösenord?
help-forgot-password-warning = Ingen kan ta fram det åt dig.
help-forgot-password-a = Ditt lösenord skyddar dina krypteringsnycklar och skickas aldrig till oss: ingen - inte ens vi - kan dekryptera dina projekt åt dig. Förvara det säkert, helst i en lösenordshanterare.
help-forgot-password-recovery = Med din återställningsnyckel från Inställningar väljer du ett nytt lösenord och får tillbaka allt. Utan återställningsnyckel raderar ett glömt lösenord dina inställningar, betalningsuppgifter och vänners koder.
help-archive-delete-q = Hur arkiverar eller tar jag bort ett projekt?
help-archive-delete-a = Från projektskärmen, öppna menyn och välj
help-archive-delete-b = för att dölja det men behålla det. Ett projekt tas bort för gott när dess sista medlem lämnar det.
help-delete-account-q = Hur tar jag bort mitt konto?
help-delete-account-a = Öppna Inställningar och använd ”Ta bort mitt konto”. Det sker omedelbart och kan inte ångras.
help-contact = En annan fråga? Skriv till oss på

# Receipt scanning (mobile only)
expense-scan = Skanna ett kvitto
scan-in-progress = Läser kvittot…
scan-error-capture = Det gick inte att ta bilden. Försök igen, eller ange utgiften för hand.
scan-error-unreadable = Inget läsbart på det kvittot. Ange utgiften för hand.
scan-check-amount = Kontrollera totalen - den var inte tydligt tryckt.
scan-take-photo = Ta en bild
scan-choose-photo = Välj en bild
expense-converted-from = Betalt { $amount } { $from } · 1 { $from } = { $rate } { $to }
project-currency = Valuta
project-currency-locked = Valutan låses när projektet skapas.
currency-search = Sök valuta

update-required-title = Uppdatering krävs
update-required-body = Den här versionen av Counted är för gammal för att prata med servern. Uppdatera den för att fortsätta använda appen.
update-required-button = Uppdatera

notifications-label = Aviseringar
notifications-title = Aviseringar
notifications-empty = Inget nytt
notifications-reminder = Du är skyldig { $amount } i { $project }

friends-title = Vänner
friends-signedout-title = Bjud in dina vänner utan länk
friends-add-title = Lägg till en vän
friends-add-from-project = Lägg till som vän
friends-status-friend = Vänner
friends-status-sent = Skickad
friends-request-sent = Förfrågan skickad
friends-no-account-key = Logga in igen för att hantera dina vänner på den här enheten.
friends-incoming-title = Förfrågningar
friends-accept = Acceptera
friends-decline = Avböj
friends-list-title = Mina vänner
friends-remove = Ta bort
friends-remove-confirm-title = Ta bort vän
friends-remove-confirm-message = { $email } finns inte längre bland dina vänner, och du inte bland deras. Vem som helst av er kan skicka en ny förfrågan senare.
friends-no-key = Inte redo ännu
friends-key-mismatch = Servern skickade en offentlig nyckel för ditt konto som inte passar din privata nyckel. Din säkerhetskod är dold och inbjudningar är avstängda på den här enheten: någon kanske manipulerar servern.
keypair-mismatch = Nycklarna som servern skickade för ditt konto stämmer inte med dem på den här enheten. Inbjudningar och nyckelbyten är avstängda här tills de stämmer: någon kanske manipulerar servern.
friends-outgoing-title = Skickade
friends-notify = Säg till med ett meddelande
friends-notify-message = Jag börjar använda Counted för våra gemensamma utgifter. Gratis registrering på https://counted.fr med adressen { $email }: min vänförfrågan väntar där.
friends-notify-copied = Meddelandet kopierat
friends-notify-copy-failed = Det gick inte att kopiera meddelandet
guests-hint-later = Senare
invite-friends-title = Bjud in vänner
invite-friends-hint = Projektnyckeln krypteras för varje vän på den här enheten. Servern ser den aldrig.
invite-friends-empty = Inga vänner att bjuda in ännu.
invite-friends-button = Bjud in
invite-sent = { $count ->
    [one] Inbjudan skickad
   *[other] { $count } inbjudningar skickade
}
invitation-badge = Inbjudan
invitation-to = Gå med i ”{ $name }”
invitation-to-unnamed = Gå med i ett projekt
invitation-unreadable = Den här inbjudan kan inte öppnas på den här enheten
invitation-from = Från { $email }
invitation-accept = Gå med
invitation-decline = Avböj

# Participants in the create and edit modals, and the "who are you?" picker - see
# docs/plans/friends.md §11.
participants-you-badge = Du
participants-others = Andra deltagare
participants-removed = Borttagna
participant-restore = Återställ
participants-duplicate = ”{ $name }” finns redan i listan.
participants-input-label = Lägg till en vän eller skriv ett namn
participants-input-placeholder = Vän eller valfritt namn
participants-suggest-friend = Vän · går med som ”{ $name }”, får en inbjudan
participants-suggest-not-ready = Vän · inte redo än
participants-suggest-guest = Lägg till ”{ $text }”
participants-suggest-guest-sub = Gäst
participants-friends = Dina vänner
participants-all-friends = Alla vänner
participants-invite-badge = Bjud in
participants-guest-badge = Gäst
participants-rename = Byt namn på { $name }
participants-remove = Ta bort { $name }
participants-rename-label = Nytt namn
participants-rename-save = Spara namnet
participants-rename-hint = Namnet som alla ser i det här projektet. Inbjudan går fortfarande till { $email }.
participants-invited-badge = Inbjuden
participants-invited-sub = { $email } · inte accepterad än
participants-invited-pending = Inbjudan inte accepterad än
participants-unlinked = Inte kopplad till något konto
add-project-create-invite = Skapa och bjud in { $count }
edit-project-save-invite = Spara och bjud in { $count }
edit-project-you-are = I det här projektet är du { $name }
edit-project-no-identity = Du har inte valt vem du är än
edit-project-switch = Byt
edit-project-choose = Välj
invite-failed = De här inbjudningarna kunde inte skickas: { $emails }
invite-waiting = De här vännerna måste öppna Counted en gång innan de kan bjudas in: { $emails }
key-offer-title = Öppna { $name }?
key-offer-body = Du har fått en ny åtkomst till det här projektet. Godkänn den om den kommer från någon du känner.
key-offer-use = Öppna
invite-again = Bjud in igen
friend-picker-title = Lägg till vänner
user-selection-invited-hint = { $email } har bjudit in dig till ”{ $project }”.
user-selection-suggested = Föreslagen
user-selection-suggested-sub = { $email } lade till dig med det här namnet
user-selection-confirm-as = Jag är { $name }
user-selection-missing = Finns inte ditt namn? Be en deltagare lägga till dig i projektets inställningar.

## Återkommande utgifter

repeat-label = Upprepa
repeat-none = Upprepas inte
repeat-weekly = Varje vecka
repeat-biweekly = Varannan vecka
repeat-monthly = Varje månad
repeat-quarterly = Var tredje månad
repeat-yearly = Varje år
repeat-every-weeks = Var { $count }:e vecka
repeat-every-months = Var { $count }:e månad
repeat-every-years = Vart { $count }:e år
repeat-custom = Anpassad…
repeat-every = Var
repeat-unit-weeks = veckor
repeat-unit-months = månader
repeat-unit-years = år
repeat-on-weekday = på { $weekday }
repeat-on-day = den { $day }:e
repeat-on-day-month = den { $day } { $month }
repeat-month-end = I kortare månader hamnar den på sista dagen.
repeat-ends = Slutar
repeat-ends-never = Aldrig
repeat-ends-on = Ett datum
repeat-ends-after = Efter
repeat-fewer = Färre
repeat-more = Fler
repeat-last-on = sista den { $date }
repeat-variable = Beloppet ändras varje gång
repeat-variable-hint = Var och en läggs till med det senaste beloppet och markeras ”att bekräfta”.
repeat-done = Klar
repeat-no-end = Inget slut
repeat-until = Till { $date }
repeat-occurrences = Antal gånger: { $count }
repeat-offline = Kräver en anslutning. Själva utgiften kan ändå läggas till.
repeat-foreign = Upprepas som { $amount } { $currency }, omräknat en gång till dagens kurs. Du varnas om kursen ändras mer än 5 %.
repeat-backfill = Börjar i det förflutna. Utgifter som läggs till nu: { $count }.
add-and-repeat = Lägg till och upprepa
weekday-1 = måndag
weekday-2 = tisdag
weekday-3 = onsdag
weekday-4 = torsdag
weekday-5 = fredag
weekday-6 = lördag
weekday-7 = söndag
recurring-title = Återkommande utgifter
recurring-strip = Återkommande utgifter: { $count }
recurring-next = Nästa: { $name }, { $date }
recurring-to-confirm = Att bekräfta: { $count }
recurring-per-month = Per månad, ungefär
recurring-your-share = Din andel
recurring-active = Aktiva
recurring-paused = Pausade
recurring-finished = Avslutade
recurring-paid-by = betald av { $name }
recurring-next-on = Nästa den { $date }
recurring-progress = { $done } av { $total }
recurring-rate-badge = Kursen ändrad { $percent } %
recurring-empty = Inget upprepas ännu. Välj ”Upprepa” när du lägger till en utgift: hyra, abonnemang, räkningar.
recurring-next-ones = Kommande
recurring-added-so-far = Tillagda hittills
recurring-set-up-by = Skapad av
recurring-pause = Pausa
recurring-resume = Återuppta
recurring-stop = Sluta upprepa
recurring-stop-title = Sluta upprepa ”{ $name }”?
recurring-stop-message = Den upprepas inte längre. Redan tillagda utgifter finns kvar.
recurring-resume-title = Återuppta ”{ $name }”?
recurring-resume-message = Nästa den { $date }. Datum som missades under pausen läggs inte till.
recurring-edit-title = Redigera återkommande utgift
recurring-edit-banner = Ändringarna gäller från { $date }. Redan tillagda utgifter förblir som de är.
recurring-next-on-label = Nästa den
recurring-next-too-early = Nästa datum måste ligga efter den senast tillagda utgiften.
recurring-use-stop = Använd ”Sluta upprepa” på den återkommande utgiften för att avsluta den.
recurring-drift = Kursen för { $currency } har ändrats { $percent } % sedan den skapades. Var och en läggs fortfarande till som { $amount } { $project_currency } (1 { $currency } = { $rate }). Till dagens kurs skulle det bli { $today_amount } { $project_currency }.
recurring-use-rate = Använd dagens kurs
recurring-keep = Behåll { $amount } { $currency }
recurring-added = Återkommande utgifter tillagda: { $count }
recurring-blocks-removal = { $name } kan inte tas bort än: ingår i { $rules }. Ta bort { $name } därifrån eller avsluta dem, och spara igen.
history-recurring-added = Tillagd automatiskt: { $name } ({ $date })
history-recurring-created = Återkommande utgift skapad: { $name }
history-recurring-edited = Återkommande utgift redigerad: { $name }
history-recurring-paused = Återkommande utgift pausad: { $name }
history-recurring-resumed = Återkommande utgift återupptagen: { $name }
history-recurring-stopped = Återkommande utgift stoppad: { $name }
occurrence-recurring = Återkommande utgift
occurrence-auto = Tillagd automatiskt av en återkommande utgift.
occurrence-auto-next = Tillagd automatiskt av en återkommande utgift. Nästa den { $date }.
occurrence-auto-stopped = Tillagd automatiskt av en återkommande utgift som sedan har avslutats.
occurrence-manage = Hantera
estimate-badge = Att bekräfta
planned-badge = Planerad
catch-up-add = Lägg till { $day }
evening-reminder-offer = En påminnelse kl. { $time }?
evening-reminder-no = Nej tack
evening-reminder-yes = Ja
evening-reminder-title = Kvällspåminnelse
evening-reminder-time = Tid för påminnelsen
evening-reminder-text = Någon utgift idag?
category-parts-title = Flera kategorier
category-parts-single = Bara en
category-parts-add = Kategori
category-parts-too-much = Kategorierna uppgår tillsammans till hela beloppet eller mer.
category-parts-row = { $category } · { $count } kategorier
wallets-title = Kort och konton
wallets-unspecified = Inte angivet
wallets-groups = Grupper
wallets-error-too-many = Högst åtta: arkivera ett först.
wallet-sheet-title = Kort eller konto
wallet-deferred = Uppskjuten dragning
wallet-debit-day = Dras den
wallet-debit-on = Dras den { $day } { $month }
wallet-paid-with = Betalt med
wallet-archive = Arkivera
wallets-offline = Kort och konton kan bara hanteras online. Anslut igen och försök på nytt.
wallets-error-name = Ge det ett namn.
wallets-error-missing = Det har ändrats under tiden. Stäng och försök igen.
history-wallet-added = Kort eller konto tillagt: { $name }
history-wallet-edited = Kort eller konto ändrat: { $name }
history-wallet-archived = Kort eller konto arkiverat: { $name }
expense-pending = Väntar
estimate-title = Belopp att bekräfta.
estimate-body = Tillagd med det förra beloppet. Ange det riktiga när det kommer.
estimate-confirm = Bekräfta belopp
apply-to = Gäller
apply-this-only = Bara den här utgiften
apply-and-next = Den här och de kommande
apply-and-next-hint = Den återkommande utgiften ändras från { $date }
apply-rule-failed = Utgiften sparades, men den återkommande utgiften ändrades inte.
occurrence-delete-message = ”{ $name }” från { $date } raderas permanent. Den fortsätter att upprepas och det här datumet kommer inte tillbaka.
occurrence-delete-one = Radera bara den här
occurrence-delete-stop = Radera och sluta upprepa
error-recurring-clock = Enhetens klocka går före. Kontrollera datum och tid.
error-recurring-not-found = Den återkommande utgiften finns inte längre.
error-recurring-stale = Någon har ändrat den återkommande utgiften under tiden. Den har laddats om: kontrollera den och spara igen.
error-too-many-recurring = Projektet har redan 50 återkommande utgifter. Avsluta en du inte längre behöver för att lägga till en ny.
error-user-in-recurring = Deltagaren ingår i en återkommande utgift. Ta bort deltagaren därifrån eller avsluta utgiften först.

home-owed-to-you = Du har att få
home-you-owe = Du är skyldig
home-details-show = Visa detaljer
home-details-hide = Dölj detaljer
home-all-settled = Allt är reglerat
home-pay = Betala
home-remind = Påminn
home-remind-message = Liten påminnelse: det finns fortfarande återbetalningar kvar i { $project }.
home-remind-sent = Påminnelse skickad
home-row-owed = du har att få
home-row-owe = du är skyldig
home-row-settled = Reglerat
home-row-quits = Du är kvitt
home-row-pending =
    { $count ->
        [one] { $count } återbetalning väntar
       *[other] { $count } återbetalningar väntar
    }
home-totals-partial = Utan projekt utan växelkurs
error-account-key-changed = Nyckeln till ditt konto ändrades på en annan enhet. Logga in igen för att fortsätta.
settings-security = Säkerhet
settings-change-password-hint = Dina projekt och data förblir som de är. Dina andra enheter loggas ut.
change-password-title = Byt ditt lösenord
change-password-current = Nuvarande lösenord
change-password-new = Nytt lösenord
change-password-confirm = Bekräfta det nya lösenordet
change-password-mismatch = De två nya lösenorden stämmer inte överens.
change-password-submit = Byt lösenord
change-password-submitting = Byter…
change-password-done = Lösenordet är bytt. Dina andra enheter har loggats ut.
error-rotation-incomplete = Ditt konto ändrades under tiden. Försök igen.
error-key-lifecycle-unavailable = Inte tillgängligt än: först behöver alla den senaste versionen av appen.
compromised-title = Byt lösenord och nycklar
compromised-body = Ditt lösenord och ditt kontos nycklar byts ut, och alla andra enheter loggas ut. Dina vänner ser att din säkerhetskod ändras: jämför den med dem igen.
compromised-switch = Mitt lösenord kan vara komprometterat
compromised-switch-hint = Byter också ditt kontos nycklar.
compromised-recovery-note = Du får en ny återställningsnyckel.
compromised-submit = Byt lösenord och nycklar
compromised-done = Lösenord och kontots nycklar har bytts ut. Be dina vänner jämföra din nya säkerhetskod.
friends-code-matches = Koden stämmer
friends-code-trusted = Koden är bekräftad.
settings-recovery-key = Återställningsnyckel
settings-recovery-key-pending = En ny nyckel ersätter den { $when }. Var det inte du? Avbryt med din nuvarande nyckel.
settings-recovery-key-pending-new = Din nya nyckel gäller från { $when }.
recovery-key-cancel-replacement = Avbryt den nya nyckeln
recovery-key-title = Din återställningsnyckel
recovery-key-body = Skriv ner den eller spara den där bara du kommer åt den. Counted kan inte visa den igen eller ta fram den åt dig.
recovery-key-copy = Kopiera
recovery-key-copied = Kopierad
recovery-key-save = Spara som fil
recovery-key-print = Skriv ut
recovery-key-next = Fortsätt
recovery-key-confirm-last = Skriv nyckelns sista 4 tecken för att kontrollera att du har kopierat den rätt.
recovery-key-confirm-mismatch = Tecknen stämmer inte. Kontrollera dem och försök igen.
recovery-key-password-body = Ange ditt lösenord för att spara nyckeln på ditt konto.
recovery-key-submit = Spara nyckeln
recovery-key-done = Återställningsnyckeln är sparad.
recovery-key-replacement-done = Ny nyckel sparad. Den ersätter den nuvarande om 72 timmar; tills dess fungerar den nuvarande.
recovery-key-field = Återställningsnyckel
recovery-key-file-intro = Återställningsnyckel för Counted
recovery-key-cancel-done = Den nya nyckeln är avbruten.
recovery-check-body = Skriv eller klistra in din återställningsnyckel en gång.
recovery-check-open-file = Öppna fil
recovery-check-done = Klart
compromised-new-key = Spara din nya återställningsnyckel nu: den ersätter den gamla.
pending-reset-title = Återställning begärd
pending-reset-body = Den träder i kraft { $when }. Var det inte du? Avbryt med ditt lösenord.
pending-reset-cancel = Avbryt återställningen
pending-reset-cancelled = Återställningen är avbruten.
undelivered-notice-title = Säkerhetsmejlet skickades inte
undelivered-password-changed = Ditt lösenord har ändrats
undelivered-recovery-key-set = Återställningsnyckel skapad
undelivered-recovery-key-replacement = Ny återställningsnyckel begärd
undelivered-reset-requested = Återställning av kontot begärd
undelivered-reset-cancelled = Återställningen avbruten
undelivered-account-recovered = Kontot återställt med nyckeln
undelivered-reset-undone = Återställningen ångrad
undelivered-account-disabled = Kontot inaktiverat
login-forgot = Glömt lösenordet?
forgot-title = Glömt lösenordet
forgot-body = Ange din e-post. Om den har ett konto skickar vi en länk för att välja ett nytt lösenord.
forgot-submit = Skicka länken
forgot-sent = Om adressen har ett konto är en länk på väg. Den går ut om 24 timmar.
reset-title = Få tillbaka ditt konto
reset-with-key-body = Ange din återställningsnyckel och ett nytt lösenord: allt kommer tillbaka som det var.
reset-submit-key = Återställ mitt konto
reset-no-key = Jag har inte min återställningsnyckel
reset-without-key-title = Återställ utan återställningsnyckeln
reset-without-key-body = Ditt konto börjar om med ett nytt lösenord om 72 timmar. Dina projekt kommer tillbaka från dina enheter och delningslänkar; dina inställningar, betalningsuppgifter och vänners koder gör det inte. Tills dess fungerar ditt nuvarande lösenord och kan avbryta återställningen.
reset-name = Ditt namn
reset-submit-request = Återställ mitt konto
reset-requested = Klart. Ditt nya lösenord fungerar från { $when }. Tills dess fungerar ditt nuvarande lösenord och kan avbryta det.
reset-pending-already = En återställning väntar redan till { $when }. En ny begäran startar om de 72 timmarna.
recovered-done = Ditt konto är tillbaka. Dina andra enheter har loggats ut.
session-ended = Du är utloggad. Logga in igen: dina projekt finns kvar här.
login-reset-undoable = Det här lösenordet ersattes av en återställning de senaste 30 dagarna. Bad du inte om det, ångra det: ditt konto kommer tillbaka som det var.
login-undo-reset = Ångra återställningen
reset-undone = Återställningen är ångrad. Ditt konto är som förut.
error-reset-pending = Det nya lösenordet fungerar när återställningen träder i kraft, 72 timmar efter begäran.
error-reset-blocks-key-change = En återställning av det här kontot väntar. Den här ändringen fungerar igen när återställningen träder i kraft eller avbryts.
error-account-disabled = Kontot raderades strax efter en återställning och väntar på att tas bort. Det tidigare lösenordet kan fortfarande ångra återställningen.
error-deletion-held = En återställning eller ett nyckelbyte väntar. För att radera nu, ange den återställningsnyckel du hade innan.
error-recovery-key-invalid = Den här återställningsnyckeln öppnar inte kontot.
error-recovery-key-held = Den nya nyckeln är inte aktiv än.
error-project-key-required = Projektet behöver sin nyckel. Öppna det igen från dess delningslänk.
names-or = { $first } eller { $last }
participants-admin-badge = Admin
edit-project-succession = Lämnar den sista adminen projektet blir den medlem med konto som varit med längst admin.
member-sheet-account = Medlem med konto
member-actions = Åtgärder för { $name }
member-make-admin = Gör till admin
member-make-admin-hint = Kan då byta projektets nyckel och ta bort någon.
member-made-admin = { $name } är nu admin.
group-security = Projektsäkerhet
group-security-admin = Projektsäkerhet · du är admin
group-rotate = Byt projektets nyckel
group-rotate-hint = Om projektets länk har läckt: de som har den gamla länken förlorar åtkomsten till projektet.
group-remove = Ta bort någon från projektet
group-remove-hint = Tar bort åtkomsten och byter nyckeln samtidigt.
group-admins-only = Bara för admins.
group-admins-only-account = Bara för admins, som har ett konto.
group-ask-admin = Fråga { $names }, projektets admin.
group-ask-admins = Fråga { $names }, projektets admins.
group-ask-an-admin = Fråga någon av projektets admins.
group-with-account = Med konto
group-free = Gratis
group-sign-in-hint = En admin i projektet, { $names }, kan sedan ge dig rollen.
group-sign-in-hint-any = En admin i projektet kan sedan ge dig rollen.
group-no-admin = Projektet har ingen admin, så dess nyckel kan inte bytas.
group-hide = Dölj någon
group-hide-hint = Döljer personen i listorna utan att ta bort åtkomsten: länken och nyckeln fungerar fortfarande.
group-recreate-hint = Projektet har ingen admin. Skapa ett nytt projekt för att ta bort någon.
group-recreate = Skapa ett nytt projekt
group-no-admin-yet = Projektet har ingen admin än.
group-creator-hint = Bara du kan bli admin för det här projektet, genom att skapa ett konto.
group-creator-elsewhere-hint = Bara personen som skapade projektet kan bli dess admin, genom att skapa ett konto. Annars kan du skapa ett nytt projekt för att ta bort någon.
member-revoke-admin = Ta bort admin-rollen
member-revoke-admin-hint = Kan inte längre byta projektets nyckel eller ta bort någon.
member-revoked-admin = { $name } är inte längre admin.
member-step-down = Sluta vara admin
member-step-down-hint = Du kan inte längre byta projektets nyckel eller ta bort någon.
member-stepped-down = Du är inte längre admin.
member-remove = Ta bort från projektet
member-remove-hint = Byter projektets nyckel: { $name } kan inte längre läsa något nytt.
member-hide = Dölj i listorna
error-user-not-admin = Medlemmen är inte admin.
error-creator-proof-invalid = Den här enheten skapade inte projektet.
error-project-has-admin = Projektet har redan en admin.
error-stale-rev = Det här ändrades på en annan enhet under tiden. Försök igen.
error-rev-required = Du behöver en nyare version av appen för att spara ändringen. Uppdatera appen.
participants-reloaded = Någon har ändrat deltagarna under tiden. De har laddats om: kontrollera dem och spara igen.
participants-reload-unreadable = Vissa deltagare kan inte läsas på den här enheten, så ändringarna av deltagarna sparades inte. Öppna projektet igen.
error-not-project-admin = Bara projektets admins kan göra det.
error-user-not-claimed = Den här deltagaren har inget konto och kan därför inte vara admin.
error-project-key-rotated = Projektets nyckel har bytts. Be en medlem om den nya länken.
error-project-rotating = Projektets nyckel byts just nu. Försök igen om en stund.
error-rotation-expired = Nyckelbytet tog för lång tid och avbröts. Börja om.
error-rotation-rows-changed = Projektet ändrades under nyckelbytet. Börja om.
project-rotated-title = Du har inte längre åtkomst till det här projektet
project-rotated-body = Nyckeln till det här projektet har bytts av en admin. Be hen om den nya länken.
store-locked-title = Dina sparade data är låsta
store-locked-body = Counted kunde inte öppna data som sparats på den här telefonen. Lås upp telefonen och försök igen.
store-lost-title = Den här telefonen har tappat nyckeln till sina data
store-lost-body = Counted kan inte längre öppna data som sparats på den här telefonen. Återställ den för att börja om: projekt som sparats på ditt konto kommer tillbaka när du loggar in.
store-retry = Försök igen
store-reset = Återställ den här telefonen
store-reset-warning = Projekt som inte sparats på ett konto försvinner för gott.
store-reset-confirm = Återställ och förlora dem
store-memory-title = Den här telefonen kan inte skydda dina data
store-memory-body = Counted sparar inget på den. Logga in varje gång du öppnar appen, så finns dina projekt där.
set-aside-title = Saknade projekt hittade: { $count }
set-aside-delete-title = Vill du ta bort de här projekten?
set-aside-delete-message = Den här enheten förlorar dem för gott.
project-rotated-open-link = Öppna en länk
rotation-remove-title = Ta bort { $name } från projektet?
rotation-rotate-title = Byta projektets nyckel?
rotation-remove-body = Att ta bort en medlem innebär att en ny nyckel skapas. Den nya länken måste delas med dem som inte har något konto.
rotation-rotate-body = De som har den gamla länken förlorar åtkomsten till projektet. Den nya länken måste delas med dem som inte har något konto.
rotation-boxed =
    { $count ->
        [0] Ingen annan medlem får nyckeln automatiskt
        [one] { $count } medlem får nyckeln automatiskt
       *[other] { $count } medlemmar får nyckeln automatiskt
    }
rotation-by-link-title = Personer du behöver skicka den nya länken till
rotation-by-link-hint = De här personerna har inget konto. Du skickar länken till dem direkt efteråt.
rotation-names-and = { $first } och { $last }
rotation-names-and-others = { $names } och { $count } till
rotation-confirm-remove = Ta bort och byt nyckel
rotation-confirm-rotate = Byt nyckel
claims-reset = Återställ vem är vem
claims-reset-title = Återställa vem är vem?
claims-reset-body = Varje medlem bekräftar sin deltagare igen.
claims-reset-first = Återställ vem är vem först
claims-unsynced = Väntar på en synkronisering
claims-readable = Vem är vem går att läsa igen
rotation-sealed =
    { $count ->
        [one] { $shown } post krypterad på nytt
       *[other] { $shown } poster krypterade på nytt
    }
rotation-done-title = Ny nyckel på plats
rotation-done-removed = { $name } är inte längre med i projektet.
rotation-done-rotated = Projektets nyckel har bytts.
rotation-done-boxed =
    { $count ->
        [0] Ingen annan medlem fick nyckeln automatiskt.
        [one] { $count } medlem fick nyckeln automatiskt.
       *[other] { $count } medlemmar fick nyckeln automatiskt.
    }
rotation-new-link =
    { $count ->
        [0] Ny länk till projektet
        [one] Ny länk att skicka · { $count } person utan konto
       *[other] Ny länk att skicka · { $count } personer utan konto
    }
rotation-link-renewed = Länken har förnyats.
security-securing = Säkrar…
login-securing-finish = Slutför på enheten du använde.
login-securing-recovery = Använd återställningsnyckel
login-securing-reset = Återställ lösenord
security-recovery-check = Att kontrollera
fault-title = Serverproblem
fault-waiting = Väntar
fault-ask-link = Be om länk
fault-replace-keys = Byt nycklar
fault-ask-message = Kan du skicka länken till ”{ $name }” igen?
fault-to-redo = Att göra om
fault-redo-remove = Ta bort { $name }
manifest-key-change = Nyckeln byts
manifest-member-check = Väntar på en medlem
history-key-changed = Projektets nyckel bytt
history-member-removed = { $name } är inte längre med i projektet
history-claim-converted = Kontokoppling uppdaterad: { $name }
project-rotated-row-hint = Nyckeln har bytts. Be om den nya länken.

## Settings and Friends redesign (docs/plans/friends-settings-redesign.md)
settings-group-sharing = Delning
settings-group-help = Hjälp och information
settings-recovery-key-created = Skapad
settings-recovery-key-missing = Att skapa
settings-recovery-key-replacing = Byte väntar
settings-password = Lösenord
settings-recovery-key-footnote = Utan återställningsnyckel raderar ett glömt lösenord dina inställningar, betalningsuppgifter och vänners koder.
erase-device-row = Rensa den här enheten
erase-device-row-hint = Loggar ut dig och raderar data som sparats på den här enheten.
account-delete-hint = Omedelbart och permanent.
settings-open-source = Öppen källkod, AGPL-3.0
settings-upsell-short = Utan konto stannar dina projekt på den här enheten. Med ett konto följer de med dig överallt, krypterade.
settings-locked-group = Med ett konto
settings-locked-payment-short = Syns för dem som är skyldiga dig
payment-methods-title = Betalningsmetoder
payment-methods-row-hint = Delas med dina vänner
payment-methods-intro = Delas med dina vänner. Krypterade med ditt konto.
payment-methods-footnote = En betalningsmetod delas (max 20) med medlemmarna i dina projekt under fliken Gör upp.
payment-method-shared-pill = Delad
payment-method-share-groups = Dela i dina grupper
payment-method-label-optional = Namn (valfritt)
payment-method-delete-confirm-title = Ta bort den här betalningsmetoden?
payment-method-delete-confirm-message = { $name } visas inte längre i dina projekt.
payment-methods-empty-title = Ingen betalningsmetod
payment-methods-empty-body = Lägg till ditt IBAN eller din betalapp: de som är skyldiga dig ser det.
payment-method-masked = { $kind } som slutar på { $last }
friends-to-check = Att kontrollera
friends-code-changed-row = Vännens kod har ändrats
friends-own-code = Din säkerhetskod
friends-own-code-hint = Dina vänner ser den här koden när de öppnar din sida. Om den är likadan hos dem är det verkligen du som bjuds in av dem.
friends-received = Mottagna
friends-received-on = Mottagen { $date }
friends-pending = Väntar
friends-from-project = Från ett projekt
friends-accept-label = Godkänn förfrågan från { $email }
friends-decline-label = Avböj förfrågan från { $email }
friends-send = Skicka
friends-sent-hint = Inget konto än? Säg till: meddelandet bjuder in hen att registrera sig med den här adressen.
friends-add-shares = Den här personen får se ditt namn och din adress: { $name }, { $email }
friends-shared-projects = Gemensamma projekt
friends-shared-count = { $count ->
    [one] { $count } gemensamt projekt
   *[other] { $count } gemensamma projekt
}
friends-shared-all = Visa alla
friends-name-pending = Inget namn än
settings-name-title = Ditt namn
name-shared-hint = Dina vänner ser det här namnet
name-not-shown = Det här namnet kan inte visas. Ändra det.
friends-mail-checkbox = Skicka också en inbjudan via e-post
friends-mail-helper = E-posten är inte end-to-end-krypterad och hanteras av vår leverantör. Din adress syns i det skickade mejlet.
friends-mail-learn-more = Läs mer
friends-sent-mail-hint = Counted skickar ett mejl till den här adressen, om den inte nyligen har fått en inbjudan eller har avregistrerat sig.
friends-sent-private-hint = Inget lämnade krypteringen.
friends-add-another = Lägg till en till
unsubscribe-title = Inbjudningsmejl
unsubscribe-body = Stoppa alla inbjudningsmejl från Counted till den här adressen? Dina vänner kan fortfarande bjuda in dig i appen.
unsubscribe-kept = För att valet ska gälla sparar Counted ett fingeravtryck av adressen, aldrig själva adressen.
unsubscribe-confirm = Mejla mig aldrig inbjudningar
unsubscribe-done = Klart. Counted skickar inga fler inbjudningsmejl till den här adressen.
friends-their-code = Vännens säkerhetskod
friends-code-compare-hint = Läs den tillsammans. Vännen ska se samma kod överst på sin Vänner-sida.
friends-no-key-hint = Inte redo än: vännens nyckel skapas nästa gång hen öppnar Counted. Till dess kan du inte bjuda in hen.
friends-remove-row = Ta bort från mina vänner
friends-new-code = Ny kod
friends-key-changed-hint-short = Kontrollera den här koden tillsammans, utanför den här appen. Till dess är inbjudningar med vännen blockerade.
friends-kem-changed-title = Vännens nyckel har bytts ut
friends-kem-changed-body = Postkvantdelen av vännens nyckel har ändrats, men inte koden. Att säkra ett konto ändrar båda, så någon kan ha bytt ut nyckeln. Inbjudningar med vännen förblir blockerade.
friends-kem-changed-hint = Du kan ta bort vännen och sedan skicka en ny förfrågan: nyckeln fästs på nytt.
friends-key-unsigned-body = Vännens nycklar stämmer inte med koden. Inbjudningar med vännen förblir blockerade.
friends-compare-again = Jämför igen
friends-verified = Verifierad
friends-verified-hint = Varje nyckelbyte ber dig jämföra igen.
friends-qr = QR-kod
friends-qr-scan = Skanna deras QR
friends-qr-match = Koderna matchar
friends-qr-mark = Markera som verifierad
friends-qr-mismatch = Koderna skiljer sig
friends-qr-none = Ingen kod hittades
friends-pending-sheet = Förfrågan skickad, väntar.
friends-withdraw-row = Avbryt förfrågan
friends-empty-title = Inga vänner än
friends-empty-body = Lägg till någon via e-post och bjud sedan in hen till ett projekt utan att dela en länk.
friends-requests-empty-title = Inga förfrågningar
friends-requests-empty-body = Förfrågningar du tar emot och skickar visas här.
friends-code-hidden = Din kod är dold.
friends-code-hidden-body = En nyckel som levererats för ditt konto stämmer inte med den här enheten. Inbjudningar är avstängda här.

### Link preview

share-preview-title = Våra utgifter på Counted
share-preview-description = Öppna länken för att se utgifterna och vem som är skyldig vad. Inget konto, krypterat på din enhet.

### Currency names

currency-EUR = Euro
currency-AED = Emiratisk dirham
currency-AFN = Afghansk afghani
currency-ALL = Albansk lek
currency-AMD = Armenisk dram
currency-AOA = Angolansk kwanza
currency-ARS = Argentinsk peso
currency-AUD = Australisk dollar
currency-AWG = Arubansk florin
currency-AZN = Azerbajdzjansk manat
currency-BAM = Bosnisk-hercegovinsk mark (konvertibel)
currency-BBD = Barbadisk dollar
currency-BDT = Bangladeshisk taka
currency-BHD = Bahrainsk dinar
currency-BIF = Burundisk franc
currency-BMD = Bermudisk dollar
currency-BND = Bruneisk dollar
currency-BOB = Boliviansk boliviano
currency-BRL = Brasiliansk real
currency-BSD = Bahamansk dollar
currency-BTN = Bhutanesisk ngultrum
currency-BWP = Botswansk pula
currency-BYN = Belarusisk rubel
currency-BZD = Belizisk dollar
currency-CAD = Kanadensisk dollar
currency-CDF = Kongolesisk franc
currency-CHF = Schweizisk franc
currency-CLP = Chilensk peso
currency-CNY = Kinesisk yuan
currency-COP = Colombiansk peso
currency-CRC = Costarikansk colón
currency-CUP = Kubansk peso
currency-CVE = Kapverdisk escudo
currency-CZK = Tjeckisk koruna
currency-DJF = Djiboutisk franc
currency-DKK = Dansk krona
currency-DOP = Dominikansk peso
currency-DZD = Algerisk dinar
currency-EGP = Egyptiskt pund
currency-ERN = Eritreansk nakfa
currency-ETB = Etiopisk birr
currency-FJD = Fijidollar
currency-FKP = Falklandspund
currency-GBP = Brittiskt pund
currency-GEL = Georgisk lari
currency-GHS = Ghanansk cedi
currency-GIP = Gibraltiskt pund
currency-GMD = Gambisk dalasi
currency-GNF = Guineansk franc
currency-GTQ = Guatemalansk quetzal
currency-GYD = Guyanadollar
currency-HKD = Hongkongdollar
currency-HNL = Honduransk lempira
currency-HTG = Haitisk gourde
currency-HUF = Ungersk forint
currency-IDR = Indonesisk rupie
currency-ILS = Israelisk ny shekel
currency-INR = Indisk rupie
currency-IQD = Irakisk dinar
currency-IRR = Iransk rial
currency-ISK = Isländsk krona
currency-JMD = Jamaicansk dollar
currency-JOD = Jordansk dinar
currency-JPY = Japansk yen
currency-KES = Kenyansk shilling
currency-KGS = Kirgizisk som
currency-KHR = Kambodjansk riel
currency-KMF = Komorisk franc
currency-KPW = Nordkoreansk won
currency-KRW = Sydkoreansk won
currency-KWD = Kuwaitisk dinar
currency-KYD = Caymansk dollar
currency-KZT = Kazakisk tenge
currency-LAK = Laotisk kip
currency-LBP = Libanesiskt pund
currency-LKR = Srilankesisk rupie
currency-LRD = Liberiansk dollar
currency-LSL = Lesothisk loti
currency-LYD = Libysk dinar
currency-MAD = Marockansk dirham
currency-MDL = Moldavisk leu
currency-MGA = Madagaskisk ariary
currency-MKD = Makedonisk denar
currency-MMK = Myanmarisk kyat
currency-MNT = Mongolisk tögrög
currency-MOP = Makanesisk pataca
currency-MRU = Mauretansk ouguiya
currency-MUR = Mauritisk rupie
currency-MVR = Maldivisk rufiyaa
currency-MWK = Malawisk kwacha
currency-MXN = Mexikansk peso
currency-MYR = Malaysisk ringgit
currency-MZN = Moçambikisk metical
currency-NAD = Namibisk dollar
currency-NGN = Nigeriansk naira
currency-NIO = Nicaraguansk córdoba
currency-NOK = Norsk krona
currency-NPR = Nepalesisk rupie
currency-NZD = Nyzeeländsk dollar
currency-OMR = Omansk rial
currency-PAB = Panamansk balboa
currency-PEN = Peruansk sol
currency-PGK = Papuansk kina
currency-PHP = Filippinsk peso
currency-PKR = Pakistansk rupie
currency-PLN = Polsk zloty
currency-PYG = Paraguayansk guarani
currency-QAR = Qatarisk rial
currency-RON = Rumänsk leu
currency-RSD = Serbisk dinar
currency-RUB = Rysk rubel
currency-RWF = Rwandisk franc
currency-SAR = Saudisk riyal
currency-SBD = Salomondollar
currency-SCR = Seychellisk rupie
currency-SDG = Sudanesiskt pund
currency-SEK = Svensk krona
currency-SGD = Singaporiansk dollar
currency-SHP = Sankthelenskt pund
currency-SLE = Sierraleonsk leone
currency-SOS = Somalisk shilling
currency-SRD = Surinamesisk dollar
currency-SSP = Sydsudanesiskt pund
currency-STN = Saotomeansk dobra
currency-SVC = Salvadoransk colón
currency-SYP = Syriskt pund
currency-SZL = Swaziländsk lilangeni
currency-THB = Thailändsk baht
currency-TJS = Tadzjikisk somoni
currency-TMT = Turkmenistansk manat
currency-TND = Tunisisk dinar
currency-TOP = Tongansk paʻanga
currency-TRY = Turkisk lira
currency-TTD = Trinidaddollar
currency-TWD = Taiwanesisk dollar
currency-TZS = Tanzanisk shilling
currency-UAH = Ukrainsk hryvnia
currency-UGX = Ugandisk shilling
currency-USD = Amerikansk dollar
currency-UYU = Uruguayansk peso
currency-UZS = Uzbekisk sum
currency-VES = Venezuelansk bolívar
currency-VND = Vietnamesisk dong
currency-VUV = Vanuatisk vatu
currency-WST = Västsamoansk tala
currency-XAF = Centralafrikansk franc
currency-XCD = Östkaribisk dollar
currency-XCG = Caribbean Guilder
currency-XOF = Västafrikansk franc
currency-XPF = CFP-franc
currency-YER = Jemenitisk rial
currency-ZAR = Sydafrikansk rand
currency-ZMW = Zambisk kwacha
currency-ZWG = Zimbabwe Gold
badges-title = Mina märken
badges-row-count = { $earned } av { $total }
badges-collection = Min samling
badges-family-discovery = Upptäck
badges-family-security = Säkerhet
badges-family-together = Tillsammans
badges-family-personal = Mina utgifter
badges-show = Visa märken
badges-show-hint = Samlingen och meddelandena ”Märke uppnått”
badges-private = Ingen annan ser de här märkena. De räknas fram på din enhet och låser inte upp något.
badges-earned-toast = Märke uppnått: { $name }.
badges-earned-on = Uppnått { $date }
badges-locked = Inte uppnått än
badge-premier-ticket = Första kvittot
badge-premier-ticket-how = Skanna ett kvitto för att fylla i en utgift.
badge-touriste = Turist
badge-touriste-how = Lägg till en utgift i en annan valuta än projektets, till exempel i Mina utgifter.
badge-recurrent = Återkommande
badge-recurrent-how = Skapa en återkommande utgift.
badge-demenagement = Flytt
badge-demenagement-how = Importera ett projekt från Tricount.
badge-archiviste = Arkiv
badge-archiviste-how = Exportera ett projekt som CSV eller JSON.
badge-hors-ligne = Offline
badge-hors-ligne-how = Ändra ett projekt utan anslutning: ändringen skickas så fort du är online igen.
badge-sur-mesure = Skräddarsytt
badge-sur-mesure-how = Skapa en egen kategori.
badge-cle-de-secours = Reservnyckel
badge-cle-de-secours-how = Spara din återställningsnyckel: den ger dig tillbaka dina projekt om du glömmer lösenordet.
badge-code-verifie = Kod kontrollerad
badge-code-verifie-how = Bekräfta en väns säkerhetskod efter ett nyckelbyte.
badge-cle-changee = Nyckel bytt
badge-cle-changee-how = Byt ett projekts första nyckel.
badge-a-plusieurs = I sällskap
badge-a-plusieurs-how = Någon går med i ett av dina projekt med ett eget konto.
badge-premier-ami = Första vänskapen
badge-premier-ami-how = Lägg till någon som vän.
badge-coordonnees-partagees = Uppgifter delade
badge-coordonnees-partagees-how = Dela en betalningsmetod med dina vänner.
badge-premier-budget = Första budgeten
badge-premier-budget-how = Sätt en budget i Mina utgifter.
badge-budget-tenu = Budgeten hölls
badge-budget-tenu-how = Håll dig under alla dina budgetar en hel månad i Mina utgifter.
badges-shown = Visat märke
badges-shown-none = Inget
badges-shown-hint = Syns för de andra medlemmarna i dina delade projekt. Inget som standard.
badge-premiere-heure = Från början
badge-premiere-heure-how = Konto skapat före den 1 januari 2027.
badge-anniversaire = Jubileum
badge-anniversaire-how = År på Counted: { $years }
badge-shown-note = Det säger inget om hur pålitlig någon är och ger inga rättigheter i projektet.
members-title = Medlemmar
members-hint = Tryck på ett märke för att se detaljerna.
members-add = Lägg till
members-share-link = Dela länk
members-add-confirm = Lägg till { $count }
members-added = { $count ->
    [one] Medlem tillagd
   *[other] { $count } medlemmar tillagda
}
members-add-friend = Vän

# First project (docs/plans/onboarding-ux.md)
onboarding-question = Var vill du börja?
onboarding-share = Dela med vänner
onboarding-track = Följ mina utgifter
personal-signedout-title = Dina utgifter, bara för dig
personal-signedout-line = I ett gratis, krypterat konto.
personal-signedout-login = Jag har redan ett konto
me-sign-in-title = Logga in igen
me-sign-in-line = För att öppna dina utgifter på den här enheten.
me-restart = Börja om
add-project-currency-fixed = Låses när det skapas.
add-project-next = Nästa
add-project-people-title = Deltagare
add-project-me-placeholder = Ditt förnamn
participants-with = Med
participants-guest-name = Förnamn
participants-from-friends = Från mina vänner
project-invite-title = Bjud in deltagarna

santa-title-tag = Gratis Secret Santa-lottning, utan e-post · Counted
santa-meta-description = Ordna ert Secret Santa-julklappslotteri på 2 minuter: gratis lottning utan konto eller e-post, par att undvika och en länk per person.
santa-h1 = Ordna Secret Santa
santa-subtitle = Gratis namndragning på 2 minuter.
santa-chip-no-email = Ingen e-post
santa-chip-no-account = Inget konto
santa-chip-nothing-stored = Inget sparas
santa-app-link = Appen
santa-step-event = 1 · Evenemanget
santa-step-people = 2 · Deltagarna
santa-step-draw = 3 · Lottningen
santa-event-name = Namn
santa-event-name-placeholder = Familjens jul
santa-event-date = Datum
santa-event-budget = Budget
santa-event-budget-placeholder = 300 kr
santa-rules = Riktlinjer för alla
santa-optional = (valfritt)
santa-rule-main = Handgjort
santa-rule-occasion = Begagnat går bra
santa-rule-devine = Gissa vem som gav vad
santa-rule-emballage = Återanvändbar inslagning
santa-rule-mot = Skriv en liten hälsning
santa-rule-other = Något mer? (t.ex. tema: retro)
santa-next = Nästa
santa-back = Tillbaka
santa-local-note = Inget lämnar din webbläsare: lottningen sker på din enhet.
santa-organiser-in = Jag är också med
santa-organiser-name = Ditt förnamn
santa-me = (jag)
santa-add-person = Lägg till ett förnamn
santa-add = Lägg till
santa-remove = Ta bort { $name }
santa-pairs = Par att undvika
santa-pairs-hint = De här två drar inte varandra.
santa-pair = { $a } och { $b }
santa-pair-add = Lägg till
santa-pair-remove = Ta bort paret
santa-min-people = Minst { $count } personer.
santa-problem-event = Ge evenemanget ett namn.
santa-problem-name = Ett förnamn saknas.
santa-problem-few = Ni behöver minst 4 personer.
santa-problem-many = Högst 50 personer.
santa-problem-same = Två personer har samma namn.
santa-problem-no-draw = Ingen lottning är möjlig: ta bort ett par att undvika.
santa-kind = Vilken sorts lottning?
santa-kind-secret = Hemlig
santa-kind-revealed = Allt avslöjat
santa-per-person = Alla ger en present till
santa-one-person = 1 person
santa-two-people = 2 personer
santa-summary = { $count } personer
santa-draw = Dra namn
santa-drawn = Namn dragna
santa-drawn-text = Lottningen är klar, nu kan du skicka varje person sin länk.
santa-see-mine = Visa min
santa-share = Dela
santa-copy = Kopiera länken till { $name }
santa-sent = Skickad
santa-copied = Länken kopierad.
santa-links-note = Länkarna stannar i den här webbläsaren. Kom tillbaka hit för att skicka dem igen.
santa-redraw = Dra igen
santa-redraw-warning = Länkar som redan skickats visar den gamla lottningen. Tryck igen för att bekräfta.
santa-new = Ny lottning
santa-share-message = { $name }, här är din länk till Secret Santa ”{ $event }”. Om den inte öppnas, öppna den i din webbläsare.
santa-you-give = { $name }, du ger en present till
santa-and = { $a } och { $b }
santa-keep-secret = Håll det hemligt! Länken är din, skicka inte vidare den.
santa-all-pairs = Vem ger till vem
santa-cta-title = Dela notan för middagen?
santa-cta-text = Counted håller koll på notan.
santa-cta = Upptäck
santa-organise-mine = Ordna min egen lottning
santa-bad-link = Länken är ofullständig. Be arrangören om den igen.
santa-how = Så funkar det
santa-how-1-title = Lägg till namnen
santa-how-1 = Och par att undvika vid behov. Minst 4 personer.
santa-how-2-title = Dra
santa-how-2 = Hemlig eller allt avslöjat. Alla ger till 1 eller 2 personer.
santa-how-3-title = Skicka länkarna
santa-how-3 = Via WhatsApp, sms eller vad du vill. Alla ser bara sin egen.
santa-faq = Frågor
santa-faq-email-q = Behöver jag en e-postadress?
santa-faq-email-a = Nej. Du skickar länkarna själv, med valfri chattapp.
santa-faq-organiser-q = Kan arrangören vara med?
santa-faq-organiser-a = Ja. Arrangörens skärm visar bara det egna resultatet.
santa-faq-seen-q = Vad ser ni av vår lottning?
santa-faq-seen-a = Ingenting. Lottningen sker i din webbläsare och varje resultat följer med i länken, som vår server aldrig tar emot.
santa-faq-lost-q = Vad händer om jag tappar bort länkarna?
santa-faq-lost-a = De sparas i 30 dagar i webbläsaren som gjorde lottningen. Annars får du dra igen.
santa-pair-start = Ett par att undvika
santa-you = (du)
santa-intro = Lotta namn till ert julklappsbyte på 2 minuter. Alla får sin egen länk och ser vem de ska ge en present till.
santa-tick-free = Gratis, inget konto, ingen e-postadress
santa-tick-pairs = Par att undvika: ett par drar aldrig varandra
santa-tick-private = Lottningen sker i din webbläsare: vi ser ingenting
santa-banner-title = Delar ni på julmiddagen?
santa-banner-text = Counted delar upp notorna mellan vänner. Krypterat, gratis.
santa-banner-cta = Upptäck Counted
santa-nav-features = Funktioner
santa-nav-guides = Guider
santa-nav-help = Hjälp
santa-open-app = Öppna appen
santa-copied-mark = Kopierad
santa-copy-short = Kopiera
widget-pick = Välj ett projekt
widget-pick-action = Välj
widget-gone = Projektet saknas
widget-new-month = Ny månad
widget-open = Öppna
widget-sheet-title = Widget
widget-hide-amounts = Dölj belopp
widget-amounts-hidden = Belopp dolda
widget-you = Du
widget-pays-next = betalar
widget-more =
    { $count ->
        [one] +{ $count } till
       *[other] +{ $count } till
    }
widget-owes-you = { $name } är skyldig dig
widget-you-owe = Du är skyldig { $name }
widget-list-empty = Inga projekt
widget-label-balance = Projektsaldo
widget-label-list = Mina projekt
app-fault-title = Counted svarar inte längre
app-fault-reload = Ladda om
boot-old-title = Den här webbläsaren är för gammal för Counted
boot-old-continue = Fortsätt ändå
engine-old-title = Uppdatera Android System WebView för att använda Counted
error-certificate = Det går inte att ansluta säkert. Kontrollera telefonens datum och tid eller prova ett annat nätverk.
undo = Ångra
category-group-with = Gruppera med…
category-group-title = Gruppera ”{ $name }”
category-group-confirm = Gruppera
category-group-joined = ”{ $name }” räknas med ”{ $parent }”
category-group-count =
    { $count ->
        [one] { $count } kategori
       *[other] { $count } kategorier
    }
category-group-head = huvud
category-group-about = Om gruppering
category-group-about-body = Kategorier grupperas bara i statistiken. Projekten behåller sina namn.
category-group-separate = Separera
category-group-separate-name = Separera ”{ $name }”
category-group-separate-all = Separera alla
category-group-separated = ”{ $name }” separerad
category-group-separated-all =
    { $count ->
        [one] { $count } kategori separerad
       *[other] { $count } kategorier separerade
    }
category-group-counted = räknas med ”{ $name }”
category-group-counted-title = I Alla projekt, räknas med
category-group-only-you = Bara du ser detta
charts-own-projects =
    { $count ->
        [one] { $count } projekt
       *[other] { $count } projekt
    }
bulk-select = Markera
bulk-selected =
    { $count ->
        [one] { $count } markerad
       *[other] { $count } markerade
    }
bulk-all = Alla
bulk-none = Inga
bulk-category-title = Kategori · { $count }
bulk-category-done =
    { $count ->
        [one] { $count } utgift · { $category }
       *[other] { $count } utgifter · { $category }
    }
