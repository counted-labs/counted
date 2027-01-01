# Dansk. Komplet bortset fra de juridiske tekster (legal-, terms-, privacy-), som kun findes på
# engelsk og fransk og falder tilbage på en.ftl besked for besked.

### Common

loading = Indlæser…
cancel = Annuller
discard-title = Kassér ændringerne?
discard-message = Det, du har skrevet, går tabt.
discard = Kassér
confirm = Bekræft
retry = Prøv igen
delete = Slet
back = Tilbage
language = Sprog
theme = Tema
theme-light = Lyst
theme-dark = Mørkt
theme-system = System
theme-hint-device = Gemt kun på denne enhed.
theme-hint-system = Følger enhedens udseende.

### Navigation

nav-main = Hovednavigation
nav-projects = Projekter
nav-charts = Statistik
nav-settings = Indstillinger
nav-personal = Personligt
nav-friends-requests = { $count ->
    [one] { $count } anmodning
   *[other] { $count } anmodninger
}
nav-friends-codes = { $count ->
    [one] { $count } kode skal tjekkes
   *[other] { $count } koder skal tjekkes
}
settings-waiting = skal gøres færdig
dock-notice-title = Bjælken nederst ændrer sig
dock-notice-personal = Fanen Personligt
dock-notice-friends = Fanen Venner
dock-notice-charts = Øverst i Projekter og i hvert projekt
dock-notice-settings = Øverst til højre i Projekter

### Connectivity

offline-banner = Offline
offline-pending =
    { $count ->
        [one] { $count } afventer
       *[other] { $count } afventer
    }

sync-conflict-edit = Konflikt: redigering af ”{ $name }” mislykkedes (elementet er slettet). Sprunget over.
sync-conflict-other = Konflikt: handlingen på ”{ $name }” mislykkedes (elementet er slettet). Sprunget over.
sync-error = Synkroniseringsfejl: { $reason }
sync-held = Ændringen af ”{ $name }” kunne ikke sendes. Den bliver på denne enhed.
sync-held-unnamed = En ændring kunne ikke sendes. Den bliver på denne enhed.
sync-storage-full = Lageret på denne enhed er fuldt: synkroniseringen er stoppet. Dine ændringer bliver her og sendes senere.
queue-not-saved = Ændringen kunne ikke gemmes på denne enhed. Intet er ændret.
unsent-title = Ikke-sendte ændringer
unsent-row-hint = Disse ændringer kan ikke sendes fra denne enhed lige nu. De bliver her, indtil de kan sendes, eller indtil du kasserer dem.
unsent-body = Tryk på en ændring for at kassere den.
unsent-body-choice = Tryk på en ændring for at se eller kassere den.
unsent-unnamed = Ændring uden navn
unsent-discard-title = Kassér denne ændring?
unsent-discard-message = Den slettes fra denne enhed og sendes aldrig.
unsent-discard-failed = Ændringen kunne ikke kasseres: lageret på denne enhed er fuldt.
choice-toast = Din ændring af ”{ $name }” kunne ikke sendes: den venter på dit valg.
choice-toast-unnamed = En ændring kunne ikke sendes: den venter på dit valg.
choice-badge = Kræver dit valg
choice-unsent-waiting = Venter på dit valg
choice-unsent-discard-only = Kan kun kasseres
choice-kind-edit = Ændring af en udgift
choice-kind-delete = Sletning af en udgift
choice-kind-add = Ny udgift
choice-kind-project = Ændring af projektet
choice-conflict-title = Hvad vil du beholde?
choice-conflict-body = Det samme blev ændret i projektet, før din ændring kunne sendes. Vælg for hver del, hvad du beholder. Indtil da bliver din ændring på denne enhed.
choice-part-money = Beløb og fordeling
choice-part-project = Navn og beskrivelse
choice-part-newer = Denne del kan ikke vises her. Opdater appen for at vælge.
choice-theirs = Nu i projektet
choice-theirs-by = Ændret af { $name }
choice-mine = Din ændring
choice-keep-mine = Behold min
choice-keep-theirs = Behold det i projektet
choice-keep-theirs-hint = Din ændring af denne del bliver kasseret.
choice-pick-each = Vælg for hver del, hvad du beholder.
choice-apply = Anvend mine valg
choice-discard-mine = Kassér min ændring
choice-changed-again = Denne udgift er blevet ændret igen i projektet siden dit valg. Vælg igen.
choice-gone-title = Denne udgift er slettet
choice-gone-body = Den blev slettet, før din ændring kunne sendes, og den forbliver slettet. Hvis du stadig har brug for den, så kopiér det, du indtastede, eller tilføj en ny udgift.
choice-gone-new-title = Denne udgift kunne ikke tilføjes
choice-gone-new-body = Projektet er slettet, eller du er ikke længere med i det. Hvis du stadig har brug for udgiften, så kopiér det, du indtastede.
choice-gone-project-title = Dette projekt er slettet
choice-gone-project-body = Det blev slettet, før din ændring kunne sendes, og det forbliver slettet. Her er projektet, som denne enhed så det, med din ændring.
choice-entered = Det, du indtastede
choice-copy-all = Kopiér alt
choice-copy-value = Kopiér denne værdi
choice-discard = Kassér denne ændring
choice-remove-title = Denne udgift er blevet ændret
choice-remove-body = Den blev ændret i projektet, før din sletning kunne sendes. Her er udgiften, som den ser ud nu.
choice-remove-keep = Behold udgiften
choice-remove-anyway = Slet alligevel
choice-remove-confirm-title = Slet denne udgift?
choice-remove-confirm-body = Denne sletning venter på din bekræftelse. Her er udgiften, som den ser ud nu.
choice-move-body = Den blev ændret i projektet, før din flytning kunne sendes. Intet er blevet flyttet. Her er udgiften, som den ser ud nu. Hvis du flytter den alligevel, går den ændring tabt.
choice-move-cancel = Annuller flytningen
choice-move-anyway = Flyt alligevel
choice-moved-body = Den blev kopieret til ”{ $project }” og derefter ændret her, før den kunne fjernes fra dette projekt. Lige nu ligger den i begge projekter. Her er den fra dette projekt, som den ser ud nu. Hvis du flytter den alligevel, går den ændring tabt.
choice-part-status = Status
choice-on-device = På denne enhed
choice-on-device-body = Denne ændring venter på din bekræftelse. Vælg for hver del, hvad du beholder. Indtil da bliver din ændring på denne enhed.
choice-unreadable-expense = Denne udgift kan ikke tjekkes lige nu. Prøv igen, når du er online.
choice-unreadable-project = Dette projekt kan ikke tjekkes lige nu. Prøv igen, når du er online.
choice-nothing-left = Der var intet tilbage at kassere: ændringen var allerede sendt eller kasseret.

### Errors

error-network = Kan ikke nå serveren. Tjek din internetforbindelse.
error-rate-limited = Serveren har travlt. Prøv igen om lidt.
error-generic = Noget gik galt. Prøv igen.

error-invalid-email = Den e-mailadresse er ikke gyldig.
error-invalid-password = Den adgangskode er ikke gyldig.
error-password-too-short = Adgangskoden skal være mindst 12 tegn.
error-client-outdated = Denne version af appen er forældet. Opdater den for at logge ind.
error-invalid-link = Dette link er ikke gyldigt.
error-batch-too-large = For mange elementer på én gang.
error-payers-required = Vælg mindst én betaler.
error-debtors-required = Vælg mindst én person, der skylder.
error-duplicate-participant = En deltager optræder to gange på samme side.
error-participant-not-in-project = Den deltager er ikke med i projektet.
error-too-many-participants = For mange deltagere til én udgift.
error-invalid-credentials = Forkert e-mail eller adgangskode.
error-unauthenticated = Log ind for at gøre det.
error-email-not-verified = Din e-mailadresse er ikke bekræftet endnu.
error-project-not-found = Dette projekt findes ikke længere.
error-expense-not-found = Denne udgift findes ikke længere.
error-storage-full = Lageret er fuldt: nøglen til dette projekt kunne ikke gemmes på denne enhed. Gem delingslinket.
error-user-not-found = Denne deltager findes ikke længere.
error-tricount-not-found = Tricount blev ikke fundet, eller dets API returnerede en fejl.
error-too-many-members = Projektet har nået sin grænse for medlemmer.
error-identity-taken = En anden konto har allerede gjort krav på denne deltager.
error-claim-proof-invalid = Denne enhed har ikke projektnøglen og kan derfor ikke gøre krav på en deltager. Åbn delelinket igen.
error-user-has-payments = Denne deltager har udgifter i projektet og kan ikke fjernes.
error-resend-cooldown = Vent 60 sekunder, før du beder om en ny e-mail.
error-self-friend-request = Du kan ikke tilføje dig selv som ven.
error-not-a-friend = Du kan kun invitere personer fra din venneliste.
error-friend-has-no-key = Denne ven har ikke åbnet den nyeste version af appen endnu. Bed vedkommende logge ind én gang, og prøv så igen.
error-friend-request-not-found = Denne venneanmodning findes ikke længere.
error-invitation-not-found = Denne invitation findes ikke længere.
error-too-many-friend-requests = For mange venneanmodninger lige nu. Prøv igen i morgen.
error-too-many-invitations = For mange afventende invitationer.
error-invalid-kdf-salt = Krypteringsindstillingerne er ikke gyldige. Opdater appen, og prøv igen.
error-mixed-project-batch = Deltagerne er ikke alle i samme projekt.
error-invalid-payload = Denne version af appen sendte data, som serveren ikke accepterer. Opdater den, og prøv igen.
error-invalid-public-key = Din krypteringsnøgle er ikke gyldig. Opdater appen, og prøv igen.
error-display-name-stale = Dit navn blev ændret på en anden enhed. Prøv igen.
error-payment-methods-stale = Dine betalingsoplysninger blev ændret på en anden enhed. Genindlæs, og prøv igen.

### Auth

field-email = E-mail
field-email-placeholder = dig@eksempel.dk
field-password = Adgangskode
field-name = Navn
field-name-placeholder = Anna Jensen

login-title = Log ind
login-submit = Log ind
login-submitting = Logger ind…
login-password-placeholder = Din adgangskode
login-no-account = Har du ikke en konto endnu?
login-unverified = Din e-mailadresse er ikke bekræftet endnu. Tjek din indbakke, eller send linket igen.
login-maybe-unverified = Har du lige oprettet en konto? Bekræft først din adresse med linket, vi sendte dig, eller send det igen.
login-resend = Send bekræftelseslinket igen
login-resending = Sender…
login-resend-sent = E-mail sendt - tjek din indbakke.

register-submit = Opret en konto
register-submitting = Opretter…
register-have-account = Har du allerede en konto?
register-password-placeholder = Mindst 12 tegn
register-password-warning = Skriv din adgangskode ned: vi ser den aldrig og kan ikke give dig den tilbage.
register-check-email-title = Tjek din e-mail
register-email-sent = E-mail sendt
register-email-sent-hint = Klik på linket i din indbakke for at aktivere din konto.
register-not-received-prefix = Fik du den ikke? Tjek din spam-mappe, eller
register-sign-in-link = log ind
register-not-received-suffix = for at sende linket igen.
register-terms-prefix = Ved at oprette en konto accepterer du vores
register-terms-link = brugsvilkår
register-terms-and = og vores
register-privacy-link = privatlivspolitik
register-invited-title = En anmodning om deling venter på dig
register-invited-body = Opret din konto med den adresse, der fik invitationen: anmodningen dukker op der.
register-email-from-link = Udfyldt fra linket: tjek, at det er din adresse.
register-perks-title = Med en konto
register-perk-friends = Venner tilføjer dig med din adresse
register-perk-payment = Del dine betalingsoplysninger med ét tryk
register-continue-without = Fortsæt uden konto
register-continue-without-hint = Anmodningen venter i 30 dage: opret en konto med denne adresse, når du vil.

settings-title = Indstillinger
settings-preferences = Præferencer
settings-preferences-local = Gemt på denne enhed.
settings-preferences-synced = Synkroniseret med din konto, krypteret.
settings-anonymous-title = Du er ikke logget ind
settings-upsell-title = Dine projekter, på alle enheder
settings-upsell-free = Gratis

account-logout = Log ud
account-logging-out = Logger ud…
account-delete-title = Slet min konto
account-delete-confirm-title = Slet konto
account-delete-confirm-message = Din konto, dine sessioner og din projektliste slettes permanent. Uden din adgangskode bliver de krypterede data i et delt projekt ulæselige for dig - det kan ikke fortrydes.
erase-device-title = Slet denne enhed?
erase-device-body = Projekterne, deres nøgler og cachen på denne enhed bliver slettet, og derefter slutter din session. Dine projekter forbliver på din konto: log ind igen for at få dem tilbage.
erase-device-checking = Tjekker, at dine projekter er på din konto…
erase-device-pending = Ændringer, der venter på at blive sendt: { $count }. Gå online igen, og prøv så igen.
erase-device-pending-unsent = Ændringer, der ikke kan sendes: { $count }. Kassér dem under "Ikke-sendte ændringer", og prøv så igen.
erase-device-unreachable = Kunne ikke tjekke, at dine projekter er på din konto. Tjek din forbindelse, og prøv så igen.
erase-device-at-risk = Disse projekter er ikke på din konto og går tabt. Vil du beholde dem, så annuller og kopiér først deres link:
erase-device-unconfirmed = Et projekt oprettet på denne enhed er ikke bekræftet af serveren. Hvis det findes, er det kun denne enhed, der har nøglen, og sletter du, er det tabt for altid.
erase-device-unconfirmed-other-account = Det blev oprettet med en anden konto: Log først ind med den konto for at beholde det.
erase-device-unfinished = Sikringen er ikke færdig: når den er slettet, kan denne enhed ikke længere gøre den færdig.
erase-device-confirm = Slet og log ud
erase-device-confirm-anyway = Slet alligevel
erase-device-erasing = Sletter…

settings-payment-methods = Betalingsoplysninger
payment-method-kind = Metode
payment-method-kind-other = Andet
payment-method-label = Navn
payment-method-label-placeholder = Hovedkonto
payment-method-value = Oplysninger
payment-method-value-placeholder = IBAN, telefonnummer, brugernavn…
payment-method-add = Tilføj
payment-method-deleted = Betalingsmetode slettet.
payment-method-value-required = Udfyld oplysningerne for hver betalingsmetode, eller fjern den.
payment-method-label-required = Giv din egen metode et navn.
payment-method-too-long = Det er for langt - gør det kortere.
payment-method-invalid-characters = Fjern linjeskift eller usynlige tegn.
payment-method-limit = Du kan gemme op til { $max } betalingsmetoder.
payment-methods-saved = Betalingsoplysninger gemt.
payment-methods-offline = Du skal være online for at gemme dine betalingsoplysninger.
payment-methods-stale = Dine betalingsoplysninger blev ændret på en anden enhed. De er genindlæst - prøv igen.
payment-methods-key-missing = Log ind igen for at administrere dine betalingsoplysninger.
payment-method-copy = Kopiér { $name }
payment-method-copied = Kopieret.
payment-method-copy-failed = Kunne ikke kopiere - markér teksten, og kopiér den manuelt.

verify-email-checking = Bekræfter din e-mailadresse…
verify-email-welcome = E-mail bekræftet - velkommen til Counted!
verify-email-request-waiting = E-mail bekræftet. En anmodning om deling venter på dig.
verify-email-back-to-login = Tilbage til login
verify-email-intro = Indtast din adgangskode for at bekræfte, at adressen er din.
verify-email-submit = Bekræft min adresse
verify-email-link-damaged = Dette link ser ufuldstændigt ud. Åbn det igen fra e-mailen, eller kopiér det helt ind i din browser.
verify-email-link-dead = Dette link virker ikke længere. Det er måske udløbet (links gælder i 24 timer) eller erstattet af en nyere tilmelding. Åbn den nyeste e-mail, eller få et nyt link herunder.
verify-email-new-link = Få et nyt link

### Project status

project-archive = Arkivér
project-sheet-invite = Inviter
project-sheet-recurring = Tilbagevendende
project-sheet-edit = Rediger projekt
project-sheet-close = Luk projekt
project-sheet-archive = Arkivér projekt
project-sheet-reopen = Genåbn projekt
project-sheet-unarchive = Gendan projekt fra arkiv
project-sheet-leave = Forlad projekt

### Dates

date-long = { $day }. { $month } { $year }

month-1 = januar
month-2 = februar
month-3 = marts
month-4 = april
month-5 = maj
month-6 = juni
month-7 = juli
month-8 = august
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

add = Tilføj
create = Opret
creating = Opretter…
edit = Rediger
duplicate = Duplikér
leave = Forlad
close = Luk
paste = Indsæt
join = Deltag
import = Importér
importing = Importerer…
field-description = Beskrivelse
field-date = Dato
date-today = I dag
date-yesterday = I går
field-optional = Valgfrit

### Projects

projects-filter-active = Aktive
projects-filter-all = Alle
projects-count-label = Projekter
projects-empty = Ingen projekter
projects-offline-banner = Offlinedata - opret forbindelse igen for at opdatere.
demo-banner = Demoprojekt - skrivebeskyttet.
demo-start-own = Opret dit eget projekt
demo-badge = Demo
demo-bar = Dine ændringer forsvinder, når du lukker denne fane.
demo-leave = Kom rigtigt i gang
demo-preparing = Din demo forberedes…
demo-failed = Demoen kunne ikke forberedes.
demo-sign-in-blocked = Login er slået fra i demoen. Forlad den for at logge ind eller oprette en konto; dine egne projekter er urørte.
projects-no-local-data = Ingen lokale data
projects-no-local-data-hint = Log ind for at indlæse dine projekter for første gang.
projects-add = Tilføj et projekt
projects-create = Opret et projekt
projects-personal-expense = Personlig udgift
personal-expense-banner = Tilføjet til Mine udgifter
personal-create-signup = Opret en konto
personal-default-name = Mine udgifter
personal-start-line = Krypteret på dine enheder.
personal-start-action = Opret Mine udgifter
my-spending-prev-month = Forrige måned
my-spending-next-month = Næste måned
my-spending-spent = Du har brugt
my-spending-groups = Grupper
my-spending-income = Indtægter
my-spending-balance = Månedens saldo
my-spending-unconverted = Andele i en anden valuta holdes udenfor, indtil en kurs er kendt.
my-spending-empty = Intet denne måned
my-spending-empty-hint = Tilføj en udgift med +. Dine andele i grupper vises her automatisk.
my-spending-share-of = af { $amount }
my-spending-uncounted = ikke talt med
payer-you = dig
expense-received-by = modtaget af
counted-switch = Tæl med i Mine udgifter
counted-switch-on = Til: din andel lægges til Mine udgifter
counted-switch-off = Fra: din andel vises ikke i Mine udgifter
counted-groups = Grupper der tælles med
counted-groups-intro = Din andel i disse grupper lægges til Mine udgifter og budgetterne.
counted-groups-converted = { $from }, omregnet til { $to }
counted-groups-encrypted = Dette valg er krypteret med din konto og følger dine enheder.
counted-groups-empty = Ingen grupper på denne enhed endnu.
counted-save-failed = Valget kunne ikke gemmes. Prøv igen.
budget-left = { $amount } tilbage
budget-over = Overskredet med { $amount }
budget-empty = Intet budget
budget-define = Sæt et budget
budget-sheet-title = Budget
budget-average = Gns. sidste 3 måneder: { $amount }
budget-month = Månedligt budget
budget-per-day = ca. { $amount } om dagen
budget-month-start = Måneden starter den
off-budget = Uden for budget
off-budget-undo = Tilbage i budgettet
budget-rollover = Overfør resten til næste måned
carry-spent = { $amount } medregnet
month-day = { $day }. { $month }
budget-upcoming = Kommende
budget-by-category = Pr. kategori
budget-ceilings =
    { $count ->
        [0] Intet loft
        [one] { $count } loft
       *[other] { $count } lofter
    }
my-spending-groups-read = { $read } af { $total } grupper medregnet
budget-for = Budget { $category }
budget-alert = Advar mig ved 80 %
budget-alert-hint = Beregnet på denne enhed
budget-invalid = Ugyldigt beløb for { $category }.
budget-offline = Budgetter kan kun gemmes online. Opret forbindelse igen, og prøv igen.
budget-alert-near = { $category }: { $percent } % af månedens budget
budget-alert-over = { $category }: månedens budget er overskredet
budget-total-near = { $percent } % af månedens budget
budget-total-over = Månedens budget er overskredet
my-spending-search-summary =
    { $count ->
        [one] { $count } resultat
       *[other] { $count } resultater
    } · { $total } · personlige og grupper, alle måneder
projects-join = Deltag i et projekt
projects-import-tricount = Importér fra Tricount
project-actions = Projekthandlinger

status-ongoing = Igangværende
status-closed = Lukket
status-archived = Arkiveret

nav-help = Hjælp
nav-privacy = Privatlivspolitik
nav-terms = Brugsvilkår
nav-legal = Juridisk information

leave-project-title = Forlad projektet?
leave-project-message = Du mister adgangen fra denne enhed. Er der ingen medlemmer tilbage, slettes projektet og alle dets udgifter permanent.
leave-project-unsent = Ændringer, der venter på at blive sendt: { $count }. Forlades projektet, slettes de fra denne enhed.

add-project-title = Nyt projekt
add-project-name-label = Projektnavn
add-project-name-placeholder = Min rejse, Bofællesskabet 2024…
add-project-participants = Deltagere
add-project-offline = Du kan ikke oprette et projekt offline. Opret forbindelse igen, og prøv igen.
add-project-name-required = Projektet skal have et navn.
add-project-recovered = Et projekt, du oprettede tidligere, ”{ $name }”, er lige blevet gendannet. Tjek det, før du opretter et nyt.
project-still-confirming = Et projekt, du lige har oprettet, er stadig ved at blive bekræftet. Prøv igen om to minutter.

join-link-label = Delelink
join-link-hint = Linket indeholder dekrypteringsnøglen - kopiér det hele.
join-invalid-link = Det link er ikke gyldigt. Indsæt hele delelinket, inklusive delen efter #.
join-wrong-project = Det link er til et andet projekt.

import-tricount-link-label = Tricount-link eller -nøgle
import-tricount-key-required = Indtast et Tricount-link eller en nøgle.
import-tricount-unimportable = Intet blev importeret: denne Tricount har medlemmer med en Tricount-konto eller beløb, der ikke går op (berørte poster: { $count }).
projects-import = Importér et projekt
import-from-tricount = Fra Tricount
import-from-file = Fra en .json-fil
import-paste = Indsæt fra udklipsholderen
import-privacy = Læses på denne enhed. Hver udgift krypteres, før den sendes: serveren kan ikke læse den.
import-no-file = Ingen fil endnu?
import-copy-prompt = Kopiér prompten til en AI-assistent
import-guide = Formatguide (på engelsk)
import-assistant-hint = Indsæt prompten i samtalen og derefter dine udgifter. Assistenten læser det hele: erstat navne med initialer, hvis du foretrækker det.
import-prompt-copied = Prompt kopieret
import-check-title = Tjek importen
import-new-project = { $currency } · nyt projekt
import-export-copy = { $currency } · kopi af en Counted-eksport
import-participants = { $count ->
    [one] 1 deltager
   *[other] { $count } deltagere
}
import-balances = Saldi efter importen · { $count ->
    [one] 1 deltager
   *[other] { $count } deltagere
}
import-see-all = Se de { $count } andre
import-count-expense = { $count ->
    [one] 1 udgift
   *[other] { $count } udgifter
}
import-count-transfer = { $count ->
    [one] 1 overførsel
   *[other] { $count } overførsler
}
import-count-gain = { $count ->
    [one] 1 indtægt
   *[other] { $count } indtægter
}
import-no-entries = Ingen udgifter
import-period = { $from } til { $to }
import-converted = Omregnet fra { $currencies }
import-inferred-categories = { $count ->
    [one] 1 udgift får en kategori ud fra sit navn.
   *[other] { $count } udgifter får en kategori ud fra deres navn.
}
import-cents-adjusted = { $count ->
    [one] 1 fordeling blev justeret med en øre.
   *[other] { $count } fordelinger blev justeret med en øre.
}
import-legacy-negatives = { $count ->
    [one] 1 post beholder et negativt beløb, som en ældre version af Counted skrev det.
   *[other] { $count } poster beholder et negativt beløb, som en ældre version af Counted skrev dem.
}
import-export-lost = Ikke overført: tilbagevendende udgifter (dem, der allerede er oprettet, beholdes), egne eller omdøbte kategorier, emojien og budgetterne, hvem der har gjort krav på hvilken deltager, hvem der tilføjede hver udgift. Serveren kan ikke læse kopien, kun gætte, at den gentager et eksisterende projekt.
import-removed-unknown = Denne eksport kommer fra en ældre version: fjernede deltagere kommer tilbage som deltagere.
import-compare = Sammenlign med dit eget regnskab. Counted tjekker, at hver udgift går op, men kan ikke vide, om et beløb er læst forkert.
import-clear-clipboard = Ryd udklipsholderen efter importen
import-clear-clipboard-hint = Kun det kopierede element ryddes, ikke tastaturets historik.
import-clipboard-not-cleared = Udklipsholderen kunne ikke ryddes.
import-confirm = Importér projektet
import-confirm-empty = Opret projektet
import-sending-title = Importerer
import-sent-count = Sendte poster: { $sent } / { $total }
import-sending-hint = Udgifterne krypteres på denne enhed, før de sendes. Hold Counted åben, til det er færdigt.
import-failed-title = Importen mislykkedes
import-failed-count = { $count ->
    [one] 1 problem.
   *[other] { $count } problemer.
} Intet blev oprettet. Ret det, og prøv igen.
import-entry = Post { $number }
import-entry-named = Post { $number } ”{ $name }”
import-field-line = { $field }: { $message }
import-more-problems = og { $count } til
import-copy-problems = Kopiér problemerne
import-copy-problems-hint = Hvis en AI-assistent har skrevet filen, så indsæt dem i den samme samtale: den ved, hvordan den skal rettes. Ellers send dem til den, der gav dig filen.
import-problems-copied = Problemer kopieret
import-pick-again = Vælg en anden fil
import-paste-again = Indsæt igen
import-pick-file = Vælg en fil
import-field-project = Projekt
import-field-participants = Deltagere
import-field-name = Navn
import-field-date = Dato
import-field-amount = Beløb
import-field-paid-by = Betalt af
import-field-split = Til hvem
import-field-type = Type
import-field-currency = Valuta
import-field-rate = Kurs
import-field-category = Kategori
import-field-description = Note
import-problem-unknown-field = ukendt felt ”{ $key }”
import-problem-unknown-field-unnamed = et feltnavn er ikke en del af formatet
import-problem-missing-field = feltet ”{ $key }” mangler
import-problem-null-field = ”{ $key }” er null
import-problem-duplicate-key = ”{ $key }” står to gange i samme objekt
import-problem-wrong-shape = denne værdi har den forkerte type
import-problem-shape-paid-by = skal være et navn eller et objekt med navne og beløb
import-problem-shape-split = skal være en liste med navne, {"{"}"amounts": ...{"}"} eller {"{"}"parts": ...{"}"}
import-problem-not-a-participant = ”{ $name }” er ikke deltager
import-problem-appears-twice = ”{ $name }” optræder to gange
import-problem-twins = ”{ $first }” og ”{ $second }” kan forveksles med hinanden
import-problem-hidden = indeholder et usynligt tegn ({ $char })
import-problem-too-many-marks = for mange accenter på ét bogstav
import-problem-empty = er tom
import-problem-too-long = længere end { $max } tegn
import-problem-not-positive = skal være et positivt tal
import-problem-amount-out-of-range = beløbet er uden for det tilladte område
import-problem-too-many-decimals = mere end to decimaler
import-problem-bad-date = ”{ $value }” skal skrives ÅÅÅÅ-MM-DD
import-problem-date-out-of-range = { $value } er uden for det tilladte område
import-problem-sum-mismatch = totalen ({ $total }) svarer ikke til beløbet ({ $expected })
import-problem-bad-parts = andele skal være positive tal
import-problem-transfer-needs-split = en overførsel skal have et ”split”
import-problem-sends-and-receives = ”{ $name }” både sender og modtager denne overførsel
import-problem-currency-needs-rate = ”currency” skal have et ”rate”
import-problem-same-currency = ”{ $code }” er projektets valuta
import-problem-unknown-currency = ukendt valuta ”{ $code }”
import-problem-bad-rate = kursen skal være et positivt tal
import-problem-converted-out-of-range = det omregnede beløb er uden for det tilladte område
import-problem-conversion-mismatch = beløbet svarer ikke til det oprindelige beløb gange kursen
import-problem-unknown-category = ukendt kategori ”{ $id }”
import-problem-unknown-type = ukendt type ”{ $value }”
import-problem-too-many-entries = for mange poster: { $count }, højst 5000
import-problem-too-many-people = { $count } personer, højst 100
import-problem-no-people = ingen deltagere
import-problem-file-total = posterne giver i alt mere end 10.000.000.000.000
import-problem-row-unreadable = kunne ikke læses i eksporten: eksportér projektet igen fra en enhed, hvor det kan åbnes
import-refused-too-large = Filen eller den kopierede tekst er større end 5 MB. Del den op i to projekter.
import-refused-not-text = Det er ikke tekst. Gem det igen som en .json-fil.
import-refused-no-code = Udklipsholderen indeholder ingen importkode. Kopiér hele assistentens svar, og tryk derefter på ”Indsæt igen”.
import-refused-prompt = Udklipsholderen indeholder prompten, ikke assistentens svar. Indsæt prompten i samtalen med din assistent, tilføj dine udgifter, kopiér så hele svaret, og tryk på ”Indsæt igen”.
import-refused-problem-list = Udklipsholderen indeholder listen over problemer. Indsæt den i samtalen med assistenten, og kopiér derefter det rettede svar.
import-refused-tricount = Udklipsholderen indeholder et Tricount-link. Brug ”Fra Tricount” i stedet.
import-refused-cut-off = Svaret ser ud til at være afkortet. Bed assistenten om en .json-fil i stedet for tekst.
import-refused-malformed = Teksten er fejlformateret i linje { $line }, kolonne { $column }. Ofte mangler et komma eller et anførselstegn. Bed assistenten om filen igen.
import-refused-too-complex = Teksten er for dybt indlejret eller for lang i linje { $line }, kolonne { $column }.
import-refused-not-counted = Ikke en importfil fra Counted.
import-refused-newer-version = Denne fil kommer fra en nyere version: opdater Counted.
import-refused-unreadable = Filen kunne ikke læses. Gem den igen som en .json-fil.
import-clipboard-empty = Udklipsholderen indeholder ingen tekst. Kopiér svaret igen. En adgangskode, der er kopieret fra en adgangskodeadministrator, læses aldrig.
import-clipboard-denied = Counted kunne ikke læse udklipsholderen. Tillad indsættelse, når du bliver spurgt, eller vælg en fil.
import-clipboard-denied-ios = Counted kunne ikke læse udklipsholderen. Tillad det under Indstillinger > Counted > Indsæt fra andre apps, eller vælg en fil.
import-clipboard-blocked-web = Counted kunne ikke læse udklipsholderen. Tillad udklipsholderen i dette websteds indstillinger, eller vælg en fil.
import-unfinished = Importen er ikke færdig. Saldiene er ufuldstændige, indtil den er færdig.
import-resume = Genoptag
import-resume-wrong-file = Det er ikke den fil, importen startede fra. Vælg den samme fil igen, eller kopiér den samme tekst.
import-resume-tricount-changed = Denne Tricount er ændret, siden importen startede. Forlad projektet, og importér den igen.
import-elsewhere = Import i gang på en anden enhed. Saldiene er ufuldstændige, indtil den er færdig. Åbn projektet igen senere.
import-finish-anyway = Afslut alligevel
import-finish-anyway-warning = Nogle poster kan mangle. Projektet viser saldiene for det, der blev importeret.

### Expenses

save = Gem
saving = Gemmer…
adding = Tilføjer…
link-copied = Link kopieret
missing-encryption-key = Krypteringsnøgle mangler.
missing-encryption-key-title = Krypteringsnøgle mangler
missing-encryption-key-hint = Det link, du brugte, indeholder ikke den nøgle, der skal til for at dekryptere projektet. Brug hele linket, som den, der oprettede det, delte.
project-locked-hint = Denne enhed har ikke projektets nøgle. Åbn dets delelink for at låse det op.
expenses-unreadable = Nogle poster kan ikke læses på denne enhed og tæller ikke med i summerne. Opdater appen for at se dem.
project-unlock = Lås op
project-no-local-data-hint = Log ind for at indlæse projektets data for første gang.
project-gone-title = Dette projekt findes ikke længere
project-gone-hint = Det blev slettet, da det sidste medlem forlod det. Delelinket virker ikke længere, selv hvis du åbner det igen.

expense-add = Tilføj en udgift
transfer-add = Tilføj en overførsel
expense-edit-title = Rediger udgiften
expense-category = Kategori
expense-category-auto = Auto · { $emoji }
emoji-picker-label = Emoji
emoji-none = Ingen emoji
expense-currency = Beløbets valuta
amount-op-add = Plus
amount-op-subtract = Minus
amount-op-multiply = Gange
amount-op-divide = Divideret med
amount-op-equals = Lig med
amount-op-done = Færdig
expense-rate = Vekselkurs (valgfrit)
expense-rate-hint = Lad feltet stå tomt for at bruge Europa-Kommissionens (InforEuro) kurs for { $month }: 1 { $from } = { $rate } { $to }.
expense-rate-invalid = Indtast en vekselkurs større end 0.
expense-rate-unavailable = Ingen automatisk kurs tilgængelig - indtast en manuelt.
expense-delete-title = Slet udgiften
expense-delete-message = ”{ $name }” slettes permanent. Det kan ikke fortrydes.
expense-inconsistent-amounts = Beløbene stemmer ikke
expenses-empty = Ingen udgifter
expenses-show-more = Vis flere ({ $count } tilbage)

expense-type-expense = Udgift
expense-type-transfer = Overførsel
expense-type-gain = Indtægt
expense-type-group = Type
expense-paid-by = betalt af
expense-sent-by = sendt af

expense-name-required = Et navn er påkrævet.
expense-amount-not-positive = Beløbet skal være større end 0.
expense-amount-unclear = Uklart beløb. Tjek det røde.
expense-no-payer = Vælg mindst én betaler.
expense-no-debtor = Vælg mindst én person, der skylder.
expense-invalid-date = Den dato er ikke gyldig.
expense-payers-mismatch = Betalerne giver tilsammen { $sum }, hvilket ikke matcher udgiftens beløb ({ $total }).
expense-debtors-mismatch = Skyldnerne giver tilsammen { $sum }, hvilket ikke matcher udgiftens beløb ({ $total }).

participants-none = Ingen
participants-everyone = Alle ({ $count })
participants-some = { $count } af { $total }
participants-select-all = Vælg alle
participants-by-shares = Efter andele
split-amounts = Beløb
participants-remaining = { $amount } tilbage
participants-over-by = { $amount } for meget
participants-who-paid = Hvem betalte?
participants-who-received = Hvem modtog?
participants-who-transfers = Hvem overfører?
participants-who-receives = Hvem modtager?
participants-for-whom = Til hvem?

stats-total-expenses = Samlede udgifter
stats-my-expenses = Mine udgifter

tab-expenses = Udgifter
tab-balance = Saldo
tab-reimbursements = Afregn
balance-gets-back = Får tilbage
balance-owes = Skylder
balance-settled = Udlignet
reimbursements-empty-title = Alt er afregnet!
reimbursements-empty-hint = Forslag til afregning vises her, når regnskabet ikke går op
reimbursement-owes = { $debtor } skylder { $creditor }
reimbursement-record = Afregn
settlement-recorded = Afregning registreret.
reimbursement-pay-with = Betal
reimbursement-pay-shared-by-title = Delt af { $name }
reimbursement-pay-check-recipient = Tjek modtagernavnet, som din app viser, før du sender.
reimbursement-pay-title = Betal { $name }
reimbursements-mine-title = Du skylder
reimbursements-others-title = Andre tilbagebetalinger
copy = Kopiér

user-selection-title = Hvilken deltager er du?
user-selection-hint = Vælg dit navn på listen.
user-selection-required = Vælg venligst en deltager.
identity-claimed = Knyttet til en konto
identity-claimed-by = { $name }s konto
identity-taken-repick = En anden konto har gjort krav på den deltager, du brugte. Vælg venligst en anden.
participant-gone-repick = Den deltager, du brugte, er fjernet fra projektet. Vælg venligst en anden.

edit-project-title = Rediger projektet
edit-project-new-badge = ny
edit-project-deferred-new-members = tilføjelse af nye medlemmer
edit-project-deferred-removals = fjernelse af medlemmer
edit-project-offline-deferred = Offline: { $items } anvendes, når du opretter forbindelse igen.

export-failed = Eksport mislykkedes: { $reason }

history-expense-added = Udgift tilføjet: { $name }
history-expense-edited = Udgift redigeret: { $name }
history-expense-deleted = Udgift slettet: { $name }
move-expense = Flyt til et projekt
move-expense-title = Flyt til…
move-current = Nuværende
move-converted = { $currency }, omregnet til månedens kurs
move-note-personal = Du vælger, hvem der betalte og for hvem, i næste trin. Udgiften forlader Mine udgifter.
move-note-group = Udgiften forlader { $project } for alle medlemmer, og gruppens saldo bliver genberegnet. Du vælger, hvem der betalte og for hvem, i næste trin.
move-banner = Fra { $from } til { $to }
move-submit = Flyt
move-done = Udgift flyttet til { $project }
history-expense-moved = Udgift flyttet til et andet projekt: { $name }
personal-badge = Personlig
move-members =
    { $count ->
        [one] { $count } medlem
       *[other] { $count } medlemmer
    }
history-project-edited = Projekt redigeret: { $name }
history-name-changed = Navn: ”{ $from }” → ”{ $to }”
history-description-added = Beskrivelse tilføjet: ”{ $value }”
history-description-removed = Beskrivelse fjernet: ”{ $value }”
history-description-changed = Beskrivelse: ”{ $from }” → ”{ $to }”

### Sweep

field-amount = Beløb
expense-name-placeholder = Restaurant, dagligvarer…
name-suggestions = Forslag
expense-actions = Udgiftshandlinger
expense-your-share = Din andel
expense-your-share-value = Din andel: { $amount } { $currency }
expense-share-percent = { $percent } %
expense-added-by = Tilføjet af { $name } den { $date }
expense-inconsistent-detail = Beløbene stemmer ikke: { $paid } betalt, { $owed } skyldigt, for en udgift på { $total }. Rediger udgiften for at rette det.
missing-access-key = Adgangsnøgle mangler. Åbn projektet via dets delelink.
filter-all = Alle
filter-my-payments = Mine betalinger
filter-my-debts = Hvad jeg skylder
expense-filter-group = Filter
expenses-search = Søg i udgifter
expenses-no-match = Ingen udgifter matcher.
expenses-search-open = Søg
expenses-search-clear = Ryd søgning
expenses-search-summary =
    { $count ->
        [one] { $count } resultat
       *[other] { $count } resultater
    } · { $total } · alle måneder
participants-shares-for = Andele for { $name }
participants-amount-for = Beløb for { $name }
participants-unfix = Lås beløbet op for { $name }
reimbursement-add = Tilføj en afregning
project-forget = Fjern fra min liste
project-history-title = Historik
history-kind-add = Tilføjet
history-kind-delete = Slettet
history-kind-edit = Redigeret
export = Eksportér
export-json = Eksportér JSON
export-csv = Eksportér CSV
share-link = Del
copy-link = Kopiér link
in-app-browser = Fortsæt i din browser: denne app kan miste projektet.
copy-link-failed = Kunne ikke kopiere linket
open-in-app = Åbn i appen
not-found-title = Siden blev ikke fundet
not-found-back = Tilbage til projekter

### Charts

charts-period = Periode
period-all = Alt
period-month = Måned
period-3months = 3 mdr.
period-year = År
period-custom = Tilpasset
charts-tab-categories = Kategorier
charts-tab-trends = Tendenser
charts-total-spent = Samlet forbrug
charts-avg-per-person = Gns. pr. person
charts-expense-count =
    { $count ->
        [one] { $count } udgift
       *[other] { $count } udgifter
    }
charts-nothing-to-show = Intet at vise
charts-my-share-skipped =
    { $count ->
        [one] 1 projekt tælles ikke med - ingen deltager valgt, eller dets data blev ikke indlæst.
       *[other] { $count } projekter tælles ikke med - ingen deltager valgt, eller deres data blev ikke indlæst.
    }

### Categories

category-food = Mad
category-transport = Transport
category-accommodation = Overnatning
category-leisure = Fritid
category-shopping = Shopping
category-services = Tjenester
category-parties-gifts = Fester & gaver
category-other = Andet
categories-manage = Administrer kategorier
categories-title = Kategorier
categories-yours = Dine kategorier
categories-builtin = Standard
categories-add = Tilføj en kategori
categories-in-parent = i { $parent }
categories-renamed-from = omdøbt · oprindeligt { $name }
categories-hidden-hint = skjult · udgifterne vises i { $other }
categories-always-shown = altid vist
categories-hidden = Skjult
categories-new = Ny kategori
categories-edit = Rediger kategori
categories-parent = Tæller i
categories-parent-hint = I statistikken for alle dine projekter tæller { $name } i { $parent }.
categories-create = Opret
categories-hide = Skjul denne kategori
categories-hide-hint = Dens udgifter vises i { $other } for alle medlemmer.
categories-delete-title = Slet “{ $name }”?
categories-delete-body = De berørte udgifter ({ $count }) går tilbage til { $parent }. Ingen udgifter slettes.
categories-delete-body-unknown = Dens udgifter går tilbage til { $parent }. Ingen udgifter slettes.
categories-delete-warning = Kategorien forsvinder for alle projektets medlemmer.
categories-summary-created = Oprettet: { $count }
categories-summary-renamed = Omdøbt: { $count }
categories-summary-hidden = Skjult: { $count }
categories-summary-default = Ingen egne kategorier
categories-offline = Kategorier kan kun administreres online. Opret forbindelse igen, og prøv igen.
categories-error-too-many = Et projekt har højst 20 egne kategorier.
categories-error-full = Projektet har nået sin grænse for kategorier.
categories-error-name = Giv kategorien et navn.
categories-error-missing = Kategorien er ændret i mellemtiden. Luk og prøv igen.
history-category-created = Kategori oprettet: { $name }
history-category-edited = Kategori redigeret: { $name }
history-category-deleted = Kategori slettet: { $name }
default-shares-title = Standardfordeling
default-shares-caption = Standardandele, når du tilføjer en udgift
default-shares-less = Én andel mindre til { $name }
default-shares-more = Én andel mere til { $name }
default-shares-count =
    { $count ->
        [one] { $count } andel
       *[other] { $count } andele
    }
charts-project = Projekt
charts-all-projects = Alle projekter
charts-date-from = Fra
charts-date-to = Til
charts-total = I alt
charts-tab-people = Personer
charts-tab-projects = Projekter
charts-scope = Hvis udgifter
charts-scope-group = Gruppe
charts-scope-me = Mig
charts-currency = Valuta
charts-my-share = Min andel
charts-share-of-total = { $pct } % af { $total }
charts-i-paid = Jeg betalte
charts-paid-more = { $amount } mere end min andel
charts-paid-less = { $amount } mindre end min andel
charts-paid-even = Præcis min andel
charts-part-title = Din del af hver kategori
charts-part-desc = Gråt er, hvad gruppen brugte, farve er, hvad du forbrugte.
charts-breakdown-title = Fordeling efter kategori
charts-breakdown-desc = Tryk på et stykke eller en række for at se udgifterne.
charts-of-total = { $amount } af { $total }
charts-show-all = Vis alle ({ $count })
charts-show-less = Vis færre
charts-spend-title = Forbrug over tid
charts-group-by = Gruppér efter
bucket-day = Dag
bucket-week = Uge
bucket-month = Måned
charts-avg = gns.
charts-cat-title-day = { $category }, dag for dag
charts-cat-title-week = { $category }, uge for uge
charts-cat-title-month = { $category }, måned for måned
charts-cat-desc = Vælg en kategori for at følge den over tid.
charts-running-title = Løbende total
charts-running-desc = Siden { $date }.
charts-avg-per-day = { $amount } / dag i snit
charts-avg-per-week = { $amount } / uge i snit
charts-avg-per-month = { $amount } / måned i snit
charts-people-title = Hvem bar gruppen
charts-people-desc = Hvad hver person betalte, ved siden af hvad de forbrugte.
charts-paid = Betalt
charts-fair-share = Rimelig andel
charts-you = (dig)
charts-net-more = betalte mere
charts-net-less = betalte mindre
charts-balance-title = Din saldo over tid
charts-balance-desc = Over linjen skylder gruppen dig. Under den skylder du gruppen.
charts-owed = Du har til gode
charts-owe = Du skylder
charts-projects-title = Din andel pr. projekt
charts-projects-desc = Totaler holdes pr. valuta.
history-empty = Ingen hændelser
history-by = Af { $name }
not-found-hint = Denne side findes ikke eller er flyttet.
payers-title-paid-by = Betalt af
payers-title-sender = Afsender
payers-title-received-by = Modtaget af
gain-rule-notice = Fremover skylder den, der modtager en indtægt, de andre deres del. Saldiene i denne gruppe er ændret, og en afregnet gruppe kan igen vise gæld: afregn den med en overførsel.
gain-rule-notice-dismiss = Forstået
debtors-title-debtors = Skylder
debtors-title-recipients = Modtagere
debtors-title-beneficiaries = Begunstigede
debtors-title-for = For
debtors-title-recipient = Modtager
expense-split-between = delt mellem { $count }
expense-people =
    { $count ->
        [one] { $count } person
       *[other] { $count } personer
    }

### Welcome

welcome-title = Dit regnskab kommer ikke andre ved.
welcome-subtitle = Del udgifter med venner.
welcome-note = Gratis. Ingen konto nødvendig. Ingen reklamer.
welcome-link-title = Ét link, og alle er med.
welcome-link-body = Ingen behøver at oprette en konto.
welcome-link-account = En konto? Aldrig påkrævet. Den bruges til at finde dine projekter på en anden enhed, invitere venner fra appen og dele dine betalingsoplysninger.
welcome-demo-project = Weekend i Lyon
welcome-private-title = Ingen kan læse dine regnskaber. Ikke engang os.
welcome-private-body = Navne, beløb, projekter: alt krypteres på din enhed. Kun du har nøglen.
welcome-private-names = Navne
welcome-private-amounts = Beløb
welcome-private-projects = Projekter
welcome-scan-title = Tag et billede af kvitteringen.
welcome-scan-body = Beløb, dato og kategori udfyldes af sig selv. Det hele sker på din telefon. Billedet gemmes ikke.
welcome-eu-title = 100 % europæisk
welcome-no-ads = Ingen reklamer
welcome-no-trackers = Ingen trackere
welcome-step = Trin { $current } af { $total }
welcome-next = Næste
welcome-skip = Spring over
welcome-start = Kom i gang
welcome-how-it-works = Hvordan virker det helt præcist?

### Help

help-intro = Et almindeligt spørgsmål? Tryk for at folde svaret ud.
help-create-project-q = Hvordan opretter jeg et projekt?
help-create-project-a = Fra startskærmen trykker du på +-knappen nederst. Giv projektet et navn, vælg valuta, og du er klar.
help-add-participants-q = Hvordan tilføjer jeg deltagere?
help-add-participants-a = Åbn projektet, og tilføj deltagere fra medlemslisten. Hver deltager kan betale for eller skylde for en udgift.
help-share-project-q = Hvordan deler jeg et projekt?
help-share-project-a = Del projektets URL (den i adresselinjen). Alle med linket kan se og redigere projektet.
help-add-expense-q = Hvordan tilføjer jeg en udgift?
help-add-expense-a = I et projekt trykker du på +, indtaster beløbet, angiver hvem der betalte, og hvem det skal deles mellem. Du kan også vælge en anden dato end i dag.
help-types-q = Hvad er forskellen på en udgift, en overførsel og en indtægt?
help-types-expense = - et køb foretaget af én person og delt mellem flere.
help-types-transfer = - en tilbagebetaling fra én person til en anden, uden deling.
help-types-gain = - modtagne penge (en refusion, en gave), der tilhører flere personer: den, der modtog dem, skylder de andre deres del.
help-gain-filter-q = Hvor finder jeg en indtægt i filtrene?
help-gain-filter-a = En indtægt, du har modtaget, ligger under »Hvad jeg skylder«: du skylder de andre deres del. En indtægt, du har en del i, ligger under »Mine betalinger«.
help-past-date-q = Kan jeg datere en udgift tilbage i tiden?
help-past-date-a = Ja, datofeltet er frit. Postens oprettelsestidspunkt gemmes separat.
help-who-owes-q = Hvordan regner Counted ud, hvem der skylder hvad?
help-who-owes-a = Counted beregner hver deltagers nettosaldo (hvad de har lagt ud minus hvad de skylder) og foreslår derefter den korteste række af overførsler, der afregner alle.
help-minimal-transfers-q = Hvorfor er antallet af foreslåede overførsler minimalt?
help-minimal-transfers-a = Algoritmen parrer først saldi, der udligner hinanden præcist, og gennemgår derefter resten fra største kreditor til største debitor. Resultatet: færre overførsler for at afregne alt.
help-import-tricount-q = Hvordan importerer jeg et projekt fra Tricount?
help-import-tricount-a = Fra startskærmen trykker du på ”+”-knappen nederst og derefter
help-import-tricount-b = Indsæt delelinket til det Tricount, du vil importere.
help-import-json-q = Hvordan importerer jeg udgifter fra en anden app eller et regneark?
help-import-json-a = Counted læser en JSON-fil i sit importformat, og en AI-assistent kan skrive en ud fra næsten hvad som helst. Tryk på ”+”, derefter ”Importér et projekt” og ”Kopiér prompten til en AI-assistent”, eller vælg en fil, du allerede har.
help-encryption-q = Er mine data krypteret?
help-encryption-a = Ja. Counted kombinerer to garantier:
help-encryption-e2ee-term = End-to-end-kryptering
help-encryption-e2ee-def = - alt mellem dig og serveren sendes krypteret.
help-encryption-zero-term = Nul adgang
help-encryption-zero-def = - du krypterer dataene, før de sendes, og serveren gemmer kun chiffertekst. Vi har ingen mulighed for at læse den.
help-encryption-see = For detaljer, se
help-forgot-password-q = Hvad sker der, hvis jeg glemmer min adgangskode?
help-forgot-password-warning = Ingen kan finde den frem for dig.
help-forgot-password-a = Din adgangskode beskytter dine krypteringsnøgler og sendes aldrig til os: ingen - heller ikke os - kan dekryptere dine projekter for dig. Opbevar den sikkert, helst i en adgangskodemanager.
help-forgot-password-recovery = Med din gendannelsesnøgle fra Indstillinger vælger du en ny adgangskode og får alt tilbage. Uden gendannelsesnøgle sletter en glemt adgangskode dine præferencer, betalingsoplysninger og venners koder.
help-archive-delete-q = Hvordan arkiverer eller sletter jeg et projekt?
help-archive-delete-a = Fra projektskærmen åbner du menuen og vælger
help-archive-delete-b = for at skjule det, men beholde det. Et projekt slettes for altid, når dets sidste medlem forlader det.
help-delete-account-q = Hvordan sletter jeg min konto?
help-delete-account-a = Åbn Indstillinger, og brug ”Slet min konto”. Det sker øjeblikkeligt og kan ikke fortrydes.
help-contact = Et andet spørgsmål? Skriv til os på

# Receipt scanning (mobile only)
expense-scan = Scan en kvittering
scan-in-progress = Læser kvitteringen…
scan-error-capture = Kunne ikke tage det billede. Prøv igen, eller indtast udgiften manuelt.
scan-error-unreadable = Intet læsbart på den kvittering. Indtast udgiften manuelt.
scan-check-amount = Tjek totalen - den var ikke tydeligt trykt.
scan-take-photo = Tag et billede
scan-choose-photo = Vælg et billede
expense-converted-from = Betalt { $amount } { $from } · 1 { $from } = { $rate } { $to }
project-currency = Valuta
project-currency-locked = Valutaen fastlægges, når projektet oprettes.
currency-search = Søg efter valuta

update-required-title = Opdatering påkrævet
update-required-body = Denne version af Counted er for gammel til at tale med serveren. Opdater den for at fortsætte med at bruge appen.
update-required-button = Opdater

notifications-label = Notifikationer
notifications-title = Notifikationer
notifications-empty = Intet nyt
notifications-reminder = Du skylder { $amount } i { $project }

friends-title = Venner
friends-signedout-title = Inviter dine venner uden link
friends-add-title = Tilføj en ven
friends-add-from-project = Tilføj som ven
friends-status-friend = Venner
friends-status-sent = Sendt
friends-request-sent = Anmodning sendt
friends-no-account-key = Log ind igen for at administrere dine venner på denne enhed.
friends-incoming-title = Anmodninger
friends-accept = Acceptér
friends-decline = Afvis
friends-list-title = Mine venner
friends-remove = Fjern
friends-remove-confirm-title = Fjern ven
friends-remove-confirm-message = { $email } vil ikke længere være blandt dine venner, og du ikke blandt deres. Hver af jer kan sende en ny anmodning senere.
friends-no-key = Ikke klar endnu
friends-key-mismatch = Serveren sendte en offentlig nøgle til din konto, der ikke passer til din private nøgle. Din sikkerhedskode er skjult, og invitationer er slået fra på denne enhed: nogen piller måske ved serveren.
keypair-mismatch = Nøglerne, som serveren sendte til din konto, passer ikke til dem på denne enhed. Invitationer og nøgleskift er slået fra her, indtil de passer: nogen manipulerer måske med serveren.
friends-outgoing-title = Sendt
friends-notify = Send en besked
friends-notify-message = Jeg skifter til Counted til vores fælles udgifter. Gratis tilmelding på https://counted.fr med adressen { $email }: min venneanmodning venter der.
friends-notify-copied = Besked kopieret
friends-notify-copy-failed = Beskeden kunne ikke kopieres
guests-hint-later = Senere
invite-friends-title = Inviter venner
invite-friends-hint = Projektnøglen krypteres for hver ven på denne enhed. Serveren ser den aldrig.
invite-friends-empty = Ingen venner at invitere endnu.
invite-friends-button = Inviter
invite-sent = { $count ->
    [one] Invitation sendt
   *[other] { $count } invitationer sendt
}
invitation-badge = Invitation
invitation-to = Deltag i ”{ $name }”
invitation-to-unnamed = Deltag i et projekt
invitation-unreadable = Denne invitation kan ikke åbnes på denne enhed
invitation-from = Fra { $email }
invitation-accept = Deltag
invitation-decline = Afvis

# Participants in the create and edit modals, and the "who are you?" picker - see
# docs/plans/friends.md §11.
participants-you-badge = Dig
participants-others = Andre deltagere
participants-removed = Fjernet
participant-restore = Gendan
participants-duplicate = ”{ $name }” er allerede på listen.
participants-input-label = Tilføj en ven, eller skriv et navn
participants-input-placeholder = Ven eller et navn
participants-suggest-friend = Ven · deltager som ”{ $name }”, får en invitation
participants-suggest-not-ready = Ven · ikke klar endnu
participants-suggest-guest = Tilføj ”{ $text }”
participants-suggest-guest-sub = Gæst
participants-friends = Dine venner
participants-all-friends = Alle venner
participants-invite-badge = Inviter
participants-guest-badge = Gæst
participants-rename = Omdøb { $name }
participants-remove = Fjern { $name }
participants-rename-label = Nyt navn
participants-rename-save = Gem navnet
participants-rename-hint = Navnet, alle ser i dette projekt. Invitationen går stadig til { $email }.
participants-invited-badge = Inviteret
participants-invited-sub = { $email } · ikke accepteret endnu
participants-invited-pending = Invitationen er ikke accepteret endnu
participants-unlinked = Ikke knyttet til en konto
add-project-create-invite = Opret og inviter { $count }
edit-project-save-invite = Gem og inviter { $count }
edit-project-you-are = I dette projekt er du { $name }
edit-project-no-identity = Du har ikke valgt, hvem du er, endnu
edit-project-switch = Skift
edit-project-choose = Vælg
invite-failed = Disse invitationer kunne ikke sendes: { $emails }
invite-waiting = Disse venner skal åbne Counted én gang, før de kan inviteres: { $emails }
key-offer-title = Åbn { $name }?
key-offer-body = Du har fået en ny adgang til dette projekt. Acceptér den, hvis den kommer fra en, du kender.
key-offer-use = Åbn
invite-again = Inviter igen
friend-picker-title = Tilføj venner
user-selection-invited-hint = { $email } har inviteret dig til ”{ $project }”.
user-selection-suggested = Foreslået
user-selection-suggested-sub = { $email } tilføjede dig under dette navn
user-selection-confirm-as = Jeg er { $name }
user-selection-missing = Er dit navn her ikke? Bed en deltager om at tilføje dig i projektets indstillinger.

## Tilbagevendende udgifter

repeat-label = Gentag
repeat-none = Gentages ikke
repeat-weekly = Hver uge
repeat-biweekly = Hver 2. uge
repeat-monthly = Hver måned
repeat-quarterly = Hver 3. måned
repeat-yearly = Hvert år
repeat-every-weeks = Hver { $count }. uge
repeat-every-months = Hver { $count }. måned
repeat-every-years = Hvert { $count }. år
repeat-custom = Tilpasset…
repeat-every = Hver
repeat-unit-weeks = uger
repeat-unit-months = måneder
repeat-unit-years = år
repeat-on-weekday = om { $weekday }en
repeat-on-day = den { $day }.
repeat-on-day-month = den { $day }. { $month }
repeat-month-end = I kortere måneder falder den på den sidste dag.
repeat-ends = Slutter
repeat-ends-never = Aldrig
repeat-ends-on = På en dato
repeat-ends-after = Efter
repeat-fewer = Færre
repeat-more = Flere
repeat-last-on = sidste den { $date }
repeat-variable = Beløbet ændrer sig hver gang
repeat-variable-hint = Hver tilføjes med det seneste beløb og markeres “skal bekræftes”.
repeat-done = Færdig
repeat-no-end = Ingen slutning
repeat-until = Indtil { $date }
repeat-occurrences = Antal gange: { $count }
repeat-offline = Kræver forbindelse. Selve udgiften kan stadig tilføjes.
repeat-foreign = Gentages som { $amount } { $currency }, omregnet én gang til dagens kurs. Du får besked, hvis kursen ændrer sig mere end 5 %.
repeat-backfill = Starter i fortiden. Udgifter tilføjet nu: { $count }.
add-and-repeat = Tilføj og gentag
weekday-1 = mandag
weekday-2 = tirsdag
weekday-3 = onsdag
weekday-4 = torsdag
weekday-5 = fredag
weekday-6 = lørdag
weekday-7 = søndag
recurring-title = Tilbagevendende udgifter
recurring-strip = Tilbagevendende udgifter: { $count }
recurring-next = Næste: { $name }, { $date }
recurring-to-confirm = Skal bekræftes: { $count }
recurring-per-month = Pr. måned, ca.
recurring-your-share = Din andel
recurring-active = Aktive
recurring-paused = På pause
recurring-finished = Afsluttede
recurring-paid-by = betalt af { $name }
recurring-next-on = Næste den { $date }
recurring-progress = { $done } af { $total }
recurring-rate-badge = Kurs ændret { $percent } %
recurring-empty = Intet gentages endnu. Vælg “Gentag”, når du tilføjer en udgift: husleje, abonnementer, regninger.
recurring-next-ones = Kommende
recurring-added-so-far = Tilføjet indtil nu
recurring-set-up-by = Oprettet af
recurring-pause = Sæt på pause
recurring-resume = Genoptag
recurring-stop = Stop gentagelse
recurring-stop-title = Stop “{ $name }”?
recurring-stop-message = Den gentages ikke længere. Allerede tilføjede udgifter bliver.
recurring-resume-title = Genoptag “{ $name }”?
recurring-resume-message = Næste den { $date }. Datoer, der blev sprunget over under pausen, tilføjes ikke.
recurring-edit-title = Rediger tilbagevendende udgift
recurring-edit-banner = Ændringerne gælder fra { $date }. Allerede tilføjede udgifter forbliver som de er.
recurring-next-on-label = Næste den
recurring-next-too-early = Næste dato skal ligge efter den senest tilføjede udgift.
recurring-use-stop = Brug “Stop gentagelse” på den tilbagevendende udgift for at afslutte den.
recurring-drift = Kursen på { $currency } har ændret sig { $percent } % siden oprettelsen. Hver tilføjes stadig som { $amount } { $project_currency } (1 { $currency } = { $rate }). Til dagens kurs ville det være { $today_amount } { $project_currency }.
recurring-use-rate = Brug dagens kurs
recurring-keep = Behold { $amount } { $currency }
recurring-added = Tilbagevendende udgifter tilføjet: { $count }
recurring-blocks-removal = { $name } kan ikke fjernes endnu: indgår i { $rules }. Tag { $name } ud af dem eller stop dem, og gem igen.
history-recurring-added = Tilføjet automatisk: { $name } ({ $date })
history-recurring-created = Tilbagevendende udgift oprettet: { $name }
history-recurring-edited = Tilbagevendende udgift redigeret: { $name }
history-recurring-paused = Tilbagevendende udgift sat på pause: { $name }
history-recurring-resumed = Tilbagevendende udgift genoptaget: { $name }
history-recurring-stopped = Tilbagevendende udgift stoppet: { $name }
occurrence-recurring = Tilbagevendende udgift
occurrence-auto = Tilføjet automatisk af en tilbagevendende udgift.
occurrence-auto-next = Tilføjet automatisk af en tilbagevendende udgift. Næste den { $date }.
occurrence-auto-stopped = Tilføjet automatisk af en tilbagevendende udgift, der siden er stoppet.
occurrence-manage = Administrer
estimate-badge = Skal bekræftes
planned-badge = Planlagt
catch-up-add = Tilføj { $day }
evening-reminder-offer = En påmindelse kl. { $time }?
evening-reminder-no = Nej tak
evening-reminder-yes = Ja
evening-reminder-title = Aftenpåmindelse
evening-reminder-time = Tidspunkt for påmindelse
evening-reminder-text = En udgift i dag?
category-parts-title = Flere kategorier
category-parts-single = Kun én
category-parts-add = Kategori
category-parts-too-much = Kategorierne når tilsammen hele beløbet eller mere.
category-parts-row = { $category } · { $count } kategorier
wallets-title = Kort og konti
wallets-unspecified = Ikke angivet
wallets-groups = Grupper
wallets-error-too-many = Højst otte: arkivér et først.
wallet-sheet-title = Kort eller konto
wallet-deferred = Udskudt betaling
wallet-debit-day = Trækkes den
wallet-debit-on = Trækkes den { $day }. { $month }
wallet-paid-with = Betalt med
wallet-archive = Arkivér
wallets-offline = Kort og konti kan kun administreres online. Opret forbindelse igen, og prøv igen.
wallets-error-name = Giv det et navn.
wallets-error-missing = Det er ændret i mellemtiden. Luk og prøv igen.
history-wallet-added = Kort eller konto tilføjet: { $name }
history-wallet-edited = Kort eller konto redigeret: { $name }
history-wallet-archived = Kort eller konto arkiveret: { $name }
expense-pending = Afventer
estimate-title = Beløb skal bekræftes.
estimate-body = Tilføjet med det forrige beløb. Indtast det rigtige, når det kommer.
estimate-confirm = Bekræft beløb
apply-to = Anvend på
apply-this-only = Kun denne udgift
apply-and-next = Denne og de næste
apply-and-next-hint = Den tilbagevendende udgift ændres fra { $date }
apply-rule-failed = Udgiften blev gemt, men den tilbagevendende udgift blev ikke ændret.
occurrence-delete-message = “{ $name }” fra { $date } slettes permanent. Den bliver ved med at gentages, og denne dato kommer ikke igen.
occurrence-delete-one = Slet kun denne
occurrence-delete-stop = Slet og stop gentagelse
error-recurring-clock = Enhedens ur går for hurtigt. Tjek dato og klokkeslæt.
error-recurring-not-found = Denne tilbagevendende udgift findes ikke længere.
error-recurring-stale = Nogen har ændret denne tilbagevendende udgift imens. Den er genindlæst: tjek den og gem igen.
error-too-many-recurring = Projektet har allerede 50 tilbagevendende udgifter. Stop en, du ikke længere har brug for, for at tilføje en ny.
error-user-in-recurring = Deltageren indgår i en tilbagevendende udgift. Fjern deltageren derfra eller stop udgiften først.

home-owed-to-you = Du har til gode
home-you-owe = Du skylder
home-details-show = Vis detaljer
home-details-hide = Skjul detaljer
home-all-settled = Alt er gjort op
home-pay = Betal
home-remind = Påmind
home-remind-message = Lille påmindelse: der mangler stadig tilbagebetalinger i { $project }.
home-remind-sent = Påmindelse sendt
home-row-owed = du har til gode
home-row-owe = du skylder
home-row-settled = Gjort op
home-row-quits = Du er kvit
home-row-pending =
    { $count ->
        [one] { $count } afventende tilbagebetaling
       *[other] { $count } afventende tilbagebetalinger
    }
home-totals-partial = Uden projekter uden valutakurs
error-account-key-changed = Nøglen til din konto blev ændret på en anden enhed. Log ind igen for at fortsætte.
settings-security = Sikkerhed
settings-change-password-hint = Dine projekter og data forbliver, som de er. Dine andre enheder bliver logget ud.
change-password-title = Skift din adgangskode
change-password-current = Nuværende adgangskode
change-password-new = Ny adgangskode
change-password-confirm = Bekræft den nye adgangskode
change-password-mismatch = De to nye adgangskoder er ikke ens.
change-password-submit = Skift adgangskode
change-password-submitting = Skifter…
change-password-done = Adgangskoden er skiftet. Dine andre enheder er logget ud.
error-rotation-incomplete = Din konto ændrede sig i mellemtiden. Prøv igen.
error-key-lifecycle-unavailable = Ikke tilgængelig endnu: først skal alle have den nyeste version af appen.
compromised-title = Skift adgangskode og nøgler
compromised-body = Din adgangskode og din kontos nøgler udskiftes, og alle andre enheder logges ud. Dine venner vil se din sikkerhedskode ændre sig: sammenlign den med dem igen.
compromised-switch = Min adgangskode kan være kompromitteret
compromised-switch-hint = Udskifter også din kontos nøgler.
compromised-recovery-note = Du får en ny gendannelsesnøgle.
compromised-submit = Udskift adgangskode og nøgler
compromised-done = Adgangskode og kontoens nøgler er udskiftet. Bed dine venner sammenligne din nye sikkerhedskode.
friends-code-matches = Koden passer
friends-code-trusted = Koden er bekræftet.
settings-recovery-key = Gendannelsesnøgle
settings-recovery-key-pending = En ny nøgle erstatter den { $when }. Var det ikke dig? Annullér med din nuværende nøgle.
settings-recovery-key-pending-new = Din nye nøgle gælder fra { $when }.
recovery-key-cancel-replacement = Annullér den nye nøgle
recovery-key-title = Din gendannelsesnøgle
recovery-key-body = Skriv den ned, eller gem den et sted, kun du har adgang til. Counted kan ikke vise den igen eller finde den for dig.
recovery-key-copy = Kopiér
recovery-key-copied = Kopieret
recovery-key-save = Gem som fil
recovery-key-print = Udskriv
recovery-key-next = Fortsæt
recovery-key-confirm-last = Skriv nøglens sidste 4 tegn for at tjekke, at du har kopieret den rigtigt.
recovery-key-confirm-mismatch = Tegnene passer ikke. Tjek dem, og prøv igen.
recovery-key-password-body = Indtast din adgangskode for at gemme nøglen på din konto.
recovery-key-submit = Gem nøglen
recovery-key-done = Gendannelsesnøglen er gemt.
recovery-key-replacement-done = Ny nøgle gemt. Den erstatter den nuværende om 72 timer; indtil da virker den nuværende stadig.
recovery-key-field = Gendannelsesnøgle
recovery-key-file-intro = Gendannelsesnøgle til Counted
recovery-key-cancel-done = Den nye nøgle er annulleret.
recovery-check-body = Skriv eller indsæt din gendannelsesnøgle én gang.
recovery-check-open-file = Åbn fil
recovery-check-done = Færdig
compromised-new-key = Gem din nye gendannelsesnøgle nu: Den erstatter den gamle.
pending-reset-title = Nulstilling anmodet
pending-reset-body = Det træder i kraft { $when }. Var det ikke dig? Annullér med din adgangskode.
pending-reset-cancel = Annullér nulstillingen
pending-reset-cancelled = Nulstillingen er annulleret.
undelivered-notice-title = Sikkerhedsmail ikke sendt
undelivered-password-changed = Din adgangskode er ændret
undelivered-recovery-key-set = Gendannelsesnøgle oprettet
undelivered-recovery-key-replacement = Anmodning om ny gendannelsesnøgle
undelivered-reset-requested = Anmodning om nulstilling af kontoen
undelivered-reset-cancelled = Nulstilling annulleret
undelivered-account-recovered = Konto gendannet
undelivered-reset-undone = Nulstilling fortrudt
undelivered-account-disabled = Konto deaktiveret
login-forgot = Glemt adgangskode?
forgot-title = Glemt adgangskode
forgot-body = Indtast din e-mail. Hvis den har en konto, sender vi et link til at vælge en ny adgangskode.
forgot-submit = Send linket
forgot-sent = Hvis adressen har en konto, er et link på vej. Det udløber om 24 timer.
reset-title = Få din konto tilbage
reset-with-key-body = Indtast din gendannelsesnøgle og en ny adgangskode: Alt kommer tilbage, som det var.
reset-submit-key = Gendan min konto
reset-no-key = Jeg har ikke min gendannelsesnøgle
reset-without-key-title = Nulstil uden gendannelsesnøglen
reset-without-key-body = Din konto starter forfra med en ny adgangskode om 72 timer. Dine projekter kommer tilbage fra dine enheder og delingslinks; dine præferencer, betalingsoplysninger og venners koder gør det ikke. Indtil da virker din nuværende adgangskode stadig og kan annullere nulstillingen.
reset-name = Dit navn
reset-submit-request = Nulstil min konto
reset-requested = Færdig. Din nye adgangskode virker fra { $when }. Indtil da virker den nuværende stadig og kan annullere det.
reset-pending-already = En nulstilling venter allerede til { $when }. En ny anmodning starter de 72 timer forfra.
recovered-done = Din konto er tilbage. Dine andre enheder er logget ud.
session-ended = Du er logget ud. Log ind igen: dine projekter er her stadig.
login-reset-undoable = Denne adgangskode blev erstattet af en nulstilling inden for de sidste 30 dage. Bad du ikke om det, så fortryd det: Din konto kommer tilbage, som den var.
login-undo-reset = Fortryd nulstillingen
reset-undone = Nulstillingen er fortrudt. Din konto er som før.
error-reset-pending = Den nye adgangskode virker, når nulstillingen træder i kraft, 72 timer efter anmodningen.
error-reset-blocks-key-change = En nulstilling af denne konto venter. Denne ændring virker igen, når nulstillingen træder i kraft eller annulleres.
error-account-disabled = Kontoen blev slettet kort efter en nulstilling og venter på at blive slettet helt. Den tidligere adgangskode kan stadig fortryde nulstillingen.
error-deletion-held = En nulstilling eller nøgleændring afventer. For at slette nu skal du indtaste den gendannelsesnøgle, du havde før.
error-recovery-key-invalid = Denne gendannelsesnøgle åbner ikke denne konto.
error-recovery-key-held = Den nye nøgle er ikke aktiv endnu.
error-project-key-required = Projektet kræver sin nøgle. Åbn det igen fra dets delingslink.
names-or = { $first } eller { $last }
participants-admin-badge = Admin
edit-project-succession = Hvis den sidste admin forlader projektet, bliver det medlem med konto, der har været med længst, admin.
member-sheet-account = Medlem med konto
member-actions = Handlinger for { $name }
member-make-admin = Gør til admin
member-make-admin-hint = Kan så skifte projektets nøgle og fjerne nogen.
member-made-admin = { $name } er nu admin.
group-security = Projektsikkerhed
group-security-admin = Projektsikkerhed · du er admin
group-rotate = Skift projektets nøgle
group-rotate-hint = Hvis projektets link er kompromitteret: dem, der har det gamle link, mister adgangen til projektet.
group-remove = Fjern nogen fra projektet
group-remove-hint = Fjerner adgangen og skifter nøglen på samme tid.
group-admins-only = Kun for admins.
group-admins-only-account = Kun for admins, som har en konto.
group-ask-admin = Spørg { $names }, projektets admin.
group-ask-admins = Spørg { $names }, projektets admins.
group-ask-an-admin = Spørg en af projektets admins.
group-with-account = Med konto
group-free = Gratis
group-sign-in-hint = En admin i projektet, { $names }, kan derefter give dig rollen.
group-sign-in-hint-any = En admin i projektet kan derefter give dig rollen.
group-no-admin = Projektet har ingen admin, så dets nøgle kan ikke skiftes.
group-hide = Skjul nogen
group-hide-hint = Skjuler personen i listerne uden at fjerne adgangen: linket og nøglen virker stadig.
group-recreate-hint = Projektet har ingen admin. Opret et nyt projekt for at fjerne nogen.
group-recreate = Opret et nyt projekt
group-no-admin-yet = Projektet har endnu ingen admin.
group-creator-hint = Kun du kan blive admin for dette projekt ved at oprette en konto.
group-creator-elsewhere-hint = Kun den person, der oprettede projektet, kan blive dets admin ved at oprette en konto. Ellers kan du oprette et nyt projekt for at fjerne nogen.
member-revoke-admin = Fjern admin-rollen
member-revoke-admin-hint = Kan ikke længere skifte projektets nøgle eller fjerne nogen.
member-revoked-admin = { $name } er ikke længere admin.
member-step-down = Stop med at være admin
member-step-down-hint = Du kan ikke længere skifte projektets nøgle eller fjerne nogen.
member-stepped-down = Du er ikke længere admin.
member-remove = Fjern fra projektet
member-remove-hint = Skifter projektets nøgle: { $name } kan ikke længere læse noget nyt.
member-hide = Skjul i listerne
error-user-not-admin = Medlemmet er ikke admin.
error-creator-proof-invalid = Denne enhed oprettede ikke projektet.
error-project-has-admin = Projektet har allerede en admin.
error-stale-rev = Det blev ændret på en anden enhed imens. Prøv igen.
error-rev-required = Der kræves en nyere version af appen for at gemme denne ændring. Opdater appen.
participants-reloaded = Nogen har ændret deltagerne imens. De er genindlæst: tjek dem og gem igen.
participants-reload-unreadable = Nogle deltagere kan ikke læses på denne enhed, så ændringerne af deltagerne blev ikke gemt. Åbn projektet igen.
error-not-project-admin = Kun projektets admins kan gøre det.
error-user-not-claimed = Denne deltager har ingen konto og kan derfor ikke være admin.
error-project-key-rotated = Projektets nøgle er skiftet. Bed et medlem om det nye link.
error-project-rotating = Projektets nøgle bliver skiftet lige nu. Prøv igen om et øjeblik.
error-rotation-expired = Nøgleskiftet tog for lang tid og blev annulleret. Start forfra.
error-rotation-rows-changed = Projektet ændrede sig under nøgleskiftet. Start forfra.
project-rotated-title = Du har ikke længere adgang til dette projekt
project-rotated-body = Nøglen til dette projekt er blevet skiftet af en admin. Bed vedkommende om det nye link.
store-locked-title = Dine gemte data er låst
store-locked-body = Counted kunne ikke åbne de data, der er gemt på denne telefon. Lås din telefon op, og prøv igen.
store-lost-title = Denne telefon har mistet nøglen til sine data
store-lost-body = Counted kan ikke længere åbne de data, der er gemt på denne telefon. Nulstil den for at starte forfra: projekter, der er gemt på din konto, kommer tilbage, når du logger ind.
store-retry = Prøv igen
store-reset = Nulstil denne telefon
store-reset-warning = Projekter, der ikke er gemt på en konto, går tabt for altid.
store-reset-confirm = Nulstil og mist dem
store-memory-title = Denne telefon kan ikke beskytte dine data
store-memory-body = Counted gemmer intet på den. Log ind, hver gang du åbner appen, så er dine projekter der.
set-aside-title = Manglende projekter fundet: { $count }
set-aside-delete-title = Vil du slette disse projekter?
set-aside-delete-message = Denne enhed mister dem for altid.
project-rotated-open-link = Åbn et link
rotation-remove-title = Fjern { $name } fra projektet?
rotation-rotate-title = Skift projektets nøgle?
rotation-remove-body = Når du fjerner et medlem, laves der en ny nøgle. Det nye link skal deles med dem, der ikke har en konto.
rotation-rotate-body = Dem, der har det gamle link, mister adgangen til projektet. Det nye link skal deles med dem, der ikke har en konto.
rotation-boxed =
    { $count ->
        [0] Ingen andre medlemmer får nøglen automatisk
        [one] { $count } medlem får nøglen automatisk
       *[other] { $count } medlemmer får nøglen automatisk
    }
rotation-by-link-title = Personer, du skal sende det nye link til
rotation-by-link-hint = Disse personer har ikke en konto. Du sender dem linket lige bagefter.
rotation-names-and = { $first } og { $last }
rotation-names-and-others =
    { $names } og { $count ->
        [one] { $count } anden
       *[other] { $count } andre
    }
rotation-confirm-remove = Fjern og skift nøglen
rotation-confirm-rotate = Skift nøglen
claims-reset = Nulstil hvem er hvem
claims-reset-title = Nulstil hvem er hvem?
claims-reset-body = Hvert medlem bekræfter sin deltager igen.
claims-reset-first = Nulstil hvem er hvem først
claims-unsynced = Venter på en synkronisering
claims-readable = Hvem er hvem kan læses igen
rotation-sealed =
    { $count ->
        [one] { $shown } element krypteret på ny
       *[other] { $shown } elementer krypteret på ny
    }
rotation-done-title = Ny nøgle på plads
rotation-done-removed = { $name } er ikke længere med i projektet.
rotation-done-rotated = Projektets nøgle er skiftet.
rotation-done-boxed =
    { $count ->
        [0] Ingen andre medlemmer fik nøglen automatisk.
        [one] { $count } medlem fik nøglen automatisk.
       *[other] { $count } medlemmer fik nøglen automatisk.
    }
rotation-new-link =
    { $count ->
        [0] Nyt link til projektet
        [one] Nyt link at sende · { $count } person uden konto
       *[other] Nyt link at sende · { $count } personer uden konto
    }
rotation-link-renewed = Linket er fornyet.
security-securing = Sikrer…
login-securing-finish = Gør det færdigt på den enhed, du brugte.
login-securing-recovery = Brug gendannelsesnøgle
login-securing-reset = Nulstil adgangskode
security-recovery-check = Skal tjekkes
fault-title = Serverproblem
fault-waiting = Venter
fault-ask-link = Bed om link
fault-replace-keys = Udskift nøgler
fault-ask-message = Kan du sende mig linket til ”{ $name }” igen?
fault-to-redo = Skal gøres igen
fault-redo-remove = Fjern { $name }
manifest-key-change = Nøglen skiftes
manifest-member-check = Venter på et medlem
history-key-changed = Projektets nøgle skiftet
history-member-removed = { $name } er ikke længere med i projektet
history-claim-converted = Kontotilknytning opdateret: { $name }
project-rotated-row-hint = Nøglen er skiftet. Bed om det nye link.

## Settings and Friends redesign (docs/plans/friends-settings-redesign.md)
settings-group-sharing = Deling
settings-group-help = Hjælp og information
settings-recovery-key-created = Oprettet
settings-recovery-key-missing = Skal oprettes
settings-recovery-key-replacing = Udskiftning afventer
settings-password = Adgangskode
settings-recovery-key-footnote = Uden gendannelsesnøgle sletter en glemt adgangskode dine præferencer, betalingsoplysninger og venners koder.
erase-device-row = Slet denne enhed
erase-device-row-hint = Logger dig ud og sletter dataene, der er gemt på denne enhed.
account-delete-hint = Øjeblikkeligt og permanent.
settings-open-source = Open source, AGPL-3.0
settings-upsell-short = Uden konto bliver dine projekter på denne enhed. Med en konto følger de dig overalt, krypteret.
settings-locked-group = Med en konto
settings-locked-payment-short = Ses af dem, der skylder dig
payment-methods-title = Betalingsmetoder
payment-methods-row-hint = Delt med dine venner
payment-methods-intro = Delt med dine venner. Krypteret med din konto.
payment-methods-footnote = En betalingsmetode deles (maks. 20) med medlemmerne af dine projekter under fanen Afregn.
payment-method-shared-pill = Delt
payment-method-share-groups = Del i dine grupper
payment-method-label-optional = Navn (valgfrit)
payment-method-delete-confirm-title = Slet denne betalingsmetode?
payment-method-delete-confirm-message = { $name } vises ikke længere i dine projekter.
payment-methods-empty-title = Ingen betalingsmetode
payment-methods-empty-body = Tilføj dit IBAN eller din betalingsapp: dem, der skylder dig, kan se det.
payment-method-masked = { $kind } der slutter på { $last }
friends-to-check = Skal tjekkes
friends-code-changed-row = Vennens kode er ændret
friends-own-code = Din sikkerhedskode
friends-own-code-hint = Dine venner ser denne kode, når de åbner din side. Hvis den er den samme hos dem, er det virkelig dig, de inviterer.
friends-received = Modtaget
friends-received-on = Modtaget { $date }
friends-pending = Afventer
friends-from-project = Fra et projekt
friends-accept-label = Accepter anmodningen fra { $email }
friends-decline-label = Afvis anmodningen fra { $email }
friends-send = Send
friends-sent-hint = Ingen konto endnu? Giv besked: beskeden inviterer vedkommende til at oprette sig med denne adresse.
friends-add-shares = Denne person vil se dit navn og din adresse: { $name }, { $email }
friends-shared-projects = Fælles projekter
friends-shared-count = { $count ->
    [one] { $count } fælles projekt
   *[other] { $count } fælles projekter
}
friends-shared-all = Vis alle
friends-name-pending = Intet navn endnu
settings-name-title = Dit navn
name-shared-hint = Dine venner ser dette navn
name-not-shown = Dette navn kan ikke vises. Skift det.
friends-mail-checkbox = Send også en invitation på e-mail
friends-mail-helper = E-mailen er ikke end-to-end-krypteret og håndteres af vores udbyder. Din adresse vil fremgå af den sendte e-mail.
friends-mail-learn-more = Læs mere
friends-sent-mail-hint = Counted sender en e-mail til denne adresse, medmindre den har fået en invitation for nylig eller har frameldt sig.
friends-sent-private-hint = Intet forlod krypteringen.
friends-add-another = Tilføj en til
unsubscribe-title = Invitationsmails
unsubscribe-body = Stop alle invitationsmails fra Counted til denne adresse? Dine venner kan stadig invitere dig i appen.
unsubscribe-kept = For at overholde dette valg gemmer Counted et fingeraftryk af adressen, aldrig selve adressen.
unsubscribe-confirm = Send mig aldrig invitationer på e-mail
unsubscribe-done = Færdig. Counted sender ikke flere invitationsmails til denne adresse.
friends-their-code = Vennens sikkerhedskode
friends-code-compare-hint = Læs den sammen. Vennen skal se den samme kode øverst på sin Venner-side.
friends-no-key-hint = Ikke klar endnu: vennens nøgle oprettes, næste gang vedkommende åbner Counted. Indtil da kan du ikke invitere vedkommende.
friends-remove-row = Fjern fra mine venner
friends-new-code = Ny kode
friends-key-changed-hint-short = Tjek denne kode sammen, uden for denne app. Indtil da er invitationer med vennen blokeret.
friends-kem-changed-title = Vennens nøgle er udskiftet
friends-kem-changed-body = Post-kvante-delen af vennens nøgle er ændret, men ikke koden. At sikre en konto ændrer begge, så nogen kan have byttet nøglen ud. Invitationer med vennen forbliver blokeret.
friends-kem-changed-hint = Du kan fjerne vennen og derefter sende en ny anmodning: nøglen bliver fastlåst igen.
friends-key-unsigned-body = Vennens nøgler passer ikke til koden. Invitationer med vennen forbliver blokeret.
friends-compare-again = Sammenlign igen
friends-verified = Bekræftet
friends-verified-hint = Enhver ændring af nøglen beder dig sammenligne igen.
friends-qr = QR-kode
friends-qr-scan = Scan deres QR
friends-qr-match = Koderne matcher
friends-qr-mark = Markér som bekræftet
friends-qr-mismatch = Koderne er forskellige
friends-qr-none = Ingen kode fundet
friends-pending-sheet = Anmodning sendt, afventer.
friends-withdraw-row = Annuller anmodningen
friends-empty-title = Ingen venner endnu
friends-empty-body = Tilføj nogen via e-mail, og inviter dem derefter til et projekt uden at dele et link.
friends-requests-empty-title = Ingen anmodninger
friends-requests-empty-body = Anmodninger, du modtager og sender, vises her.
friends-code-hidden = Din kode er skjult.
friends-code-hidden-body = En nøgle leveret til din konto passer ikke med denne enhed. Invitationer er slået fra her.

### Link preview

share-preview-title = Vores udgifter på Counted
share-preview-description = Åbn linket for at se udgifterne, og hvem der skylder hvad. Ingen konto, krypteret på din enhed.

### Currency names

currency-EUR = Euro
currency-AED = Dirham fra de Forenede Arabiske Emirater
currency-AFN = Afghansk afghani
currency-ALL = Albansk lek
currency-AMD = Armensk dram
currency-AOA = Angolansk kwanza
currency-ARS = Argentinsk peso
currency-AUD = Australsk dollar
currency-AWG = Arubansk florin
currency-AZN = Aserbajdsjansk manat
currency-BAM = Bosnien-hercegovinsk konvertibel mark
currency-BBD = Barbadisk dollar
currency-BDT = Bangladeshisk taka
currency-BHD = Bahrainsk dinar
currency-BIF = Burundisk franc
currency-BMD = Bermudansk dollar
currency-BND = Bruneisk dollar
currency-BOB = Boliviansk boliviano
currency-BRL = Brasiliansk real
currency-BSD = Bahamansk dollar
currency-BTN = Bhutansk ngultrum
currency-BWP = Botswansk pula
currency-BYN = Hviderussisk rubel
currency-BZD = Belizisk dollar
currency-CAD = Canadisk dollar
currency-CDF = Congolesisk franc
currency-CHF = Schweizerfranc
currency-CLP = Chilensk peso
currency-CNY = Kinesisk yuan
currency-COP = Colombiansk peso
currency-CRC = Costaricansk colón
currency-CUP = Cubansk peso
currency-CVE = Kapverdisk escudo
currency-CZK = Tjekkisk koruna
currency-DJF = Djiboutisk franc
currency-DKK = Dansk krone
currency-DOP = Dominikansk peso
currency-DZD = Algerisk dinar
currency-EGP = Egyptisk pund
currency-ERN = Eritreisk nakfa
currency-ETB = Etiopisk birr
currency-FJD = Fijiansk dollar
currency-FKP = Pund fra Falklandsøerne
currency-GBP = Britisk pund
currency-GEL = Georgisk lari
currency-GHS = Ghanesisk cedi
currency-GIP = Gibraltarisk pund
currency-GMD = Gambisk dalasi
currency-GNF = Guineansk franc
currency-GTQ = Guatemalansk quetzal
currency-GYD = Guyansk dollar
currency-HKD = Hongkongsk dollar
currency-HNL = Honduransk lempira
currency-HTG = Haitisk gourde
currency-HUF = Ungarsk forint
currency-IDR = Indonesisk rupiah
currency-ILS = Ny israelsk shekel
currency-INR = Indisk rupee
currency-IQD = Irakisk dinar
currency-IRR = Iransk rial
currency-ISK = Islandsk krone
currency-JMD = Jamaicansk dollar
currency-JOD = Jordansk dinar
currency-JPY = Japansk yen
currency-KES = Kenyansk shilling
currency-KGS = Kirgisisk som
currency-KHR = Cambodjansk riel
currency-KMF = Comorisk franc
currency-KPW = Nordkoreansk won
currency-KRW = Sydkoreansk won
currency-KWD = Kuwaitisk dinar
currency-KYD = Caymansk dollar
currency-KZT = Kasakhisk tenge
currency-LAK = Laotisk kip
currency-LBP = Libanesisk pund
currency-LKR = Srilankansk rupee
currency-LRD = Liberisk dollar
currency-LSL = Lesothisk loti
currency-LYD = Libysk dinar
currency-MAD = Marokkansk dirham
currency-MDL = Moldovisk leu
currency-MGA = Madagaskisk ariary
currency-MKD = Makedonsk denar
currency-MMK = Myanmarsk kyat
currency-MNT = Mongolsk tugrik
currency-MOP = Macaosk pataca
currency-MRU = Mauritansk ouguiya
currency-MUR = Mauritisk rupee
currency-MVR = Maldivisk rufiyaa
currency-MWK = Malawisk kwacha
currency-MXN = Mexicansk peso
currency-MYR = Malaysisk ringgit
currency-MZN = Mozambiquisk metical
currency-NAD = Namibisk dollar
currency-NGN = Nigeriansk naira
currency-NIO = Nicaraguansk cordoba
currency-NOK = Norsk krone
currency-NPR = Nepalesisk rupee
currency-NZD = Newzealandsk dollar
currency-OMR = Omansk rial
currency-PAB = Panamansk balboa
currency-PEN = Peruansk sol
currency-PGK = Papuansk kina
currency-PHP = Filippinsk peso
currency-PKR = Pakistansk rupee
currency-PLN = Polsk zloty
currency-PYG = Paraguaysk guarani
currency-QAR = Qatarsk rial
currency-RON = Rumænsk leu
currency-RSD = Serbisk dinar
currency-RUB = Russisk rubel
currency-RWF = Rwandisk franc
currency-SAR = Saudiarabisk riyal
currency-SBD = Salomonsk dollar
currency-SCR = Seychellisk rupee
currency-SDG = Sudansk pund
currency-SEK = Svensk krone
currency-SGD = Singaporeansk dollar
currency-SHP = Pund fra Saint Helena
currency-SLE = Sierraleonsk leone
currency-SOS = Somalisk shilling
currency-SRD = Surinamsk dollar
currency-SSP = Sydsudansk pund
currency-STN = Dobra fra Sao Tome og Principe
currency-SVC = Salvadoransk colon
currency-SYP = Syrisk pund
currency-SZL = Swazilandsk lilangeni
currency-THB = Thailandsk baht
currency-TJS = Tadsjikisk somoni
currency-TMT = Turkmensk manat
currency-TND = Tunesisk dinar
currency-TOP = Tongansk paʻanga
currency-TRY = Tyrkisk lira
currency-TTD = Trinidadisk dollar
currency-TWD = Ny taiwansk dollar
currency-TZS = Tanzanisk shilling
currency-UAH = Ukrainsk grynia
currency-UGX = Ugandisk shilling
currency-USD = Amerikansk dollar
currency-UYU = Uruguayansk peso
currency-UZS = Usbekisk sum
currency-VES = Venezuelansk bolivar
currency-VND = Vietnamesisk dong
currency-VUV = Vanuaisk vatu
currency-WST = Samoansk tala
currency-XAF = CFA-franc (BEAC)
currency-XCD = Østkaribisk dollar
currency-XCG = Caribbean Guilder
currency-XOF = CFA-franc BCEAO
currency-XPF = CFP-franc
currency-YER = Yemenitisk rial
currency-ZAR = Sydafrikansk rand
currency-ZMW = Zambisk kwacha
currency-ZWG = Zimbabwe Gold
badges-title = Mine badges
badges-row-count = { $earned } af { $total }
badges-collection = Min samling
badges-family-discovery = Opdagelse
badges-family-security = Sikkerhed
badges-family-together = Sammen
badges-family-personal = Mine udgifter
badges-show = Vis badges
badges-show-hint = Samlingen og beskederne »Badge opnået«
badges-private = Ingen andre ser disse badges. De beregnes på din enhed og låser ikke noget op.
badges-earned-toast = Badge opnået: { $name }.
badges-earned-on = Opnået { $date }
badges-locked = Ikke opnået endnu
badge-premier-ticket = Første kvittering
badge-premier-ticket-how = Scan en kvittering for at udfylde en udgift.
badge-touriste = Turist
badge-touriste-how = Tilføj en udgift i en anden valuta end projektets, for eksempel i Mine udgifter.
badge-recurrent = Tilbagevendende
badge-recurrent-how = Opret en tilbagevendende udgift.
badge-demenagement = Flytning
badge-demenagement-how = Importér et projekt fra Tricount.
badge-archiviste = Arkiv
badge-archiviste-how = Eksportér et projekt som CSV eller JSON.
badge-hors-ligne = Offline
badge-hors-ligne-how = Ret et projekt uden forbindelse: ændringen sendes, så snart du er online igen.
badge-sur-mesure = Skræddersyet
badge-sur-mesure-how = Opret en egen kategori.
badge-cle-de-secours = Reservenøgle
badge-cle-de-secours-how = Gem din gendannelsesnøgle: den giver dig dine projekter tilbage, hvis du glemmer din adgangskode.
badge-code-verifie = Kode tjekket
badge-code-verifie-how = Bekræft en vens sikkerhedskode efter et nøgleskift.
badge-cle-changee = Nøgle skiftet
badge-cle-changee-how = Skift et projekts første nøgle.
badge-a-plusieurs = I selskab
badge-a-plusieurs-how = Nogen slutter sig til et af dine projekter med sin egen konto.
badge-premier-ami = Første venskab
badge-premier-ami-how = Tilføj nogen som ven.
badge-coordonnees-partagees = Oplysninger delt
badge-coordonnees-partagees-how = Del en betalingsmetode med dine venner.
badge-premier-budget = Første budget
badge-premier-budget-how = Sæt et budget i Mine udgifter.
badge-budget-tenu = Budget holdt
badge-budget-tenu-how = Hold dig under alle dine budgetter en hel måned i Mine udgifter.
badges-shown = Vist badge
badges-shown-none = Ingen
badges-shown-hint = Synligt for de andre medlemmer af dine delte projekter. Ingen som standard.
badge-premiere-heure = Fra starten
badge-premiere-heure-how = Konto oprettet før 1. januar 2027.
badge-anniversaire = Jubilæum
badge-anniversaire-how = År på Counted: { $years }
badge-shown-note = Det siger intet om, hvor pålidelig nogen er, og giver ingen rettigheder i projektet.
members-title = Medlemmer
members-hint = Tryk på et badge for at se detaljerne.
members-add = Tilføj
members-share-link = Del link
members-add-confirm = Tilføj { $count }
members-added = { $count ->
    [one] Medlem tilføjet
   *[other] { $count } medlemmer tilføjet
}
members-add-friend = Ven

# First project (docs/plans/onboarding-ux.md)
onboarding-question = Hvor vil du starte?
onboarding-share = Del med venner
onboarding-track = Følg mine udgifter
personal-signedout-title = Dine udgifter, kun for dig
personal-signedout-line = I en gratis, krypteret konto.
personal-signedout-login = Jeg har allerede en konto
me-sign-in-title = Log ind igen
me-sign-in-line = For at åbne dine udgifter på denne enhed.
me-restart = Start forfra
add-project-currency-fixed = Fastlægges ved oprettelsen.
add-project-next = Næste
add-project-people-title = Deltagere
add-project-me-placeholder = Dit fornavn
participants-with = Med
participants-guest-name = Fornavn
participants-from-friends = Fra mine venner
project-invite-title = Inviter deltagerne

santa-title-tag = Secret Santa-generator gratis, uden e-mail · Counted
santa-meta-description = Arranger jeres Secret Santa på 2 minutter: gratis lodtrækning uden konto og e-mail, par der ikke må trække hinanden, og ét link pr. person.
santa-h1 = Secret Santa-lodtrækning
santa-subtitle = Gratis lodtrækning af navne, på 2 minutter.
santa-chip-no-email = Uden e-mail
santa-chip-no-account = Uden konto
santa-chip-nothing-stored = Intet gemmes
santa-app-link = Appen
santa-step-event = 1 · Begivenheden
santa-step-people = 2 · Deltagerne
santa-step-draw = 3 · Lodtrækningen
santa-event-name = Navn
santa-event-name-placeholder = Jul med familien
santa-event-date = Dato
santa-event-budget = Budget
santa-event-budget-placeholder = 200 kr.
santa-rules = Retningslinjer for alle
santa-optional = (valgfrit)
santa-rule-main = Hjemmelavet
santa-rule-occasion = Genbrug er fint
santa-rule-devine = Gæt, hvem der gav hvad
santa-rule-emballage = Genbrugelig indpakning
santa-rule-mot = Læg en lille hilsen ved
santa-rule-other = Andet? (fx tema: retro)
santa-next = Næste
santa-back = Tilbage
santa-local-note = Intet forlader din browser: lodtrækningen sker på din enhed.
santa-organiser-in = Jeg er også med
santa-organiser-name = Dit fornavn
santa-me = (mig)
santa-add-person = Tilføj et fornavn
santa-add = Tilføj
santa-remove = Fjern { $name }
santa-pairs = Par der skal undgås
santa-pairs-hint = De to trækker ikke hinanden.
santa-pair = { $a } og { $b }
santa-pair-add = Tilføj
santa-pair-remove = Fjern dette par
santa-min-people = Mindst { $count } personer.
santa-problem-event = Giv begivenheden et navn.
santa-problem-name = Der mangler et fornavn.
santa-problem-few = Du skal bruge mindst 4 personer.
santa-problem-many = Højst 50 personer.
santa-problem-same = To personer har samme navn.
santa-problem-no-draw = Ingen lodtrækning mulig: fjern et par, der skal undgås.
santa-kind = Hvilken slags lodtrækning?
santa-kind-secret = Hemmelig
santa-kind-revealed = Alt afsløret
santa-per-person = Alle giver en gave til
santa-one-person = 1 person
santa-two-people = 2 personer
santa-summary = { $count } personer
santa-draw = Træk lod
santa-drawn = Lod trukket
santa-drawn-text = Lodtrækningen er færdig, nu kan du sende hver person deres link.
santa-see-mine = Se min
santa-share = Del
santa-copy = Kopiér linket til { $name }
santa-sent = Sendt
santa-copied = Link kopieret.
santa-links-note = Linkene bliver i denne browser. Kom tilbage til denne side for at sende dem igen.
santa-redraw = Træk igen
santa-redraw-warning = Links, der allerede er sendt, viser den gamle lodtrækning. Tryk igen for at bekræfte.
santa-new = Ny lodtrækning
santa-share-message = { $name }, her er dit link til Secret Santa „{ $event }“. Hvis det ikke åbner, så åbn det i din browser.
santa-you-give = { $name }, du giver en gave til
santa-and = { $a } og { $b }
santa-keep-secret = Hold det hemmeligt! Linket er dit, så send det ikke videre.
santa-all-pairs = Hvem giver til hvem
santa-cta-title = Skal I dele regningen for middagen?
santa-cta-text = Counted holder styr på regnskabet.
santa-cta = Opdag
santa-organise-mine = Arranger min egen lodtrækning
santa-bad-link = Linket er ufuldstændigt. Bed arrangøren om det igen.
santa-how = Sådan virker det
santa-how-1-title = Tilføj navnene
santa-how-1 = Og de par, der skal undgås, hvis det er nødvendigt. Mindst 4 personer.
santa-how-2-title = Træk lod
santa-how-2 = Hemmelig eller alt afsløret. Alle forkæler 1 eller 2 personer.
santa-how-3-title = Send linkene
santa-how-3 = Via WhatsApp, sms eller hvad du vil. Alle ser kun deres eget.
santa-faq = Spørgsmål
santa-faq-email-q = Skal jeg bruge en e-mailadresse?
santa-faq-email-a = Nej. Du sender selv linkene med den beskedapp, du foretrækker.
santa-faq-organiser-q = Kan arrangøren være med?
santa-faq-organiser-a = Ja. Arrangørens skærm viser kun deres eget resultat.
santa-faq-seen-q = Hvad ser I af vores lodtrækning?
santa-faq-seen-a = Intet. Lodtrækningen sker i din browser, og hvert resultat rejser i linket, som vores server aldrig modtager.
santa-faq-lost-q = Hvad hvis jeg mister linkene?
santa-faq-lost-a = De bliver i 30 dage i den browser, der lavede lodtrækningen. Ellers skal du trække igen.
santa-pair-start = Et par der skal undgås
santa-you = (dig)
santa-intro = Træk navne til jeres gaveudveksling på 2 minutter. Alle får deres eget link og finder ud af, hvem de skal give en gave.
santa-tick-free = Gratis, uden konto, uden e-mailadresse
santa-tick-pairs = Par der skal undgås: et kærestepar trækker aldrig hinanden
santa-tick-private = Lodtrækningen sker i din browser: vi ser intet
santa-banner-title = Skal I dele julemiddagen?
santa-banner-text = Counted deler regningerne mellem venner. Krypteret, gratis.
santa-banner-cta = Opdag Counted
santa-nav-features = Funktioner
santa-nav-guides = Guides
santa-nav-help = Hjælp
santa-open-app = Åbn appen
santa-copied-mark = Kopieret
santa-copy-short = Kopiér
widget-pick = Vælg et projekt
widget-pick-action = Vælg
widget-gone = Projekt ikke tilgængeligt
widget-new-month = Ny måned
widget-open = Åbn
widget-sheet-title = Widget
widget-hide-amounts = Skjul beløb
widget-amounts-hidden = Beløb skjult
widget-you = Du
widget-pays-next = betaler
widget-more =
    { $count ->
        [one] +{ $count } til
       *[other] +{ $count } til
    }
widget-owes-you = { $name } skylder dig
widget-you-owe = Du skylder { $name }
widget-list-empty = Ingen projekter
widget-label-balance = Projektsaldo
widget-label-list = Mine projekter
app-fault-title = Counted svarer ikke længere
app-fault-reload = Genindlæs
boot-old-title = Denne browser er for gammel til Counted
boot-old-continue = Fortsæt alligevel
engine-old-title = Opdater Android System WebView for at bruge Counted
error-certificate = Kan ikke oprette en sikker forbindelse. Tjek telefonens dato og klokkeslæt, eller prøv et andet netværk.
undo = Fortryd
category-group-with = Gruppér med…
category-group-title = Gruppér ”{ $name }”
category-group-confirm = Gruppér
category-group-joined = ”{ $name }” tælles med under ”{ $parent }”
category-group-count =
    { $count ->
        [one] { $count } kategori
       *[other] { $count } kategorier
    }
category-group-head = primær
category-group-about = Om gruppering
category-group-about-body = Kategorier grupperes kun i statistikken. Projekterne beholder deres navne.
category-group-separate = Skil ud
category-group-separate-name = Skil ”{ $name }” ud
category-group-separate-all = Skil alle ud
category-group-separated = ”{ $name }” skilt ud
category-group-separated-all =
    { $count ->
        [one] { $count } kategori skilt ud
       *[other] { $count } kategorier skilt ud
    }
category-group-counted = tælles med under ”{ $name }”
category-group-counted-title = I Alle projekter tælles den med under
category-group-only-you = Kun du kan se det
charts-own-projects =
    { $count ->
        [one] { $count } projekt
       *[other] { $count } projekter
    }
bulk-select = Vælg
bulk-selected = { $count } valgt
bulk-all = Alle
bulk-none = Ingen
bulk-category-title = Kategori · { $count }
bulk-category-done =
    { $count ->
        [one] { $count } udgift · { $category }
       *[other] { $count } udgifter · { $category }
    }
