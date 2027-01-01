# Nederlands. Volledig behalve de juridische teksten (legal-, terms-, privacy-), die alleen in het
# Engels en Frans bestaan en per bericht op en.ftl terugvallen.

### Common

loading = Laden…
cancel = Annuleren
discard-title = Wijzigingen weggooien?
discard-message = Wat je hebt ingevuld, gaat verloren.
discard = Weggooien
retry = Opnieuw proberen
delete = Verwijderen
back = Terug
language = Taal
theme = Thema
theme-light = Licht
theme-dark = Donker
theme-system = Systeem
theme-hint-device = Alleen op dit apparaat opgeslagen.
theme-hint-system = Volgt de weergave van dit apparaat.

### Navigation

nav-main = Hoofdnavigatie
nav-projects = Projecten
nav-charts = Statistieken
nav-settings = Instellingen
nav-personal = Privé
nav-friends-requests = { $count ->
    [one] { $count } verzoek
   *[other] { $count } verzoeken
}
nav-friends-codes = { $count ->
    [one] { $count } code te controleren
   *[other] { $count } codes te controleren
}
settings-waiting = nog af te ronden
dock-notice-title = De balk onderaan verandert
dock-notice-personal = Tabblad Privé
dock-notice-friends = Tabblad Vrienden
dock-notice-charts = Bovenaan Projecten en elk project
dock-notice-settings = Rechtsboven in Projecten

### Connectivity

offline-banner = Offline
offline-pending =
    { $count ->
        [one] { $count } in wachtrij
       *[other] { $count } in wachtrij
    }

sync-conflict-edit = Conflict: bewerken van ‘{ $name }’ mislukt (item verwijderd). Overgeslagen.
sync-conflict-other = Conflict: bewerking op ‘{ $name }’ mislukt (item verwijderd). Overgeslagen.
sync-error = Synchronisatiefout: { $reason }
sync-held = De wijziging aan ‘{ $name }’ kon niet worden verzonden. Ze blijft op dit apparaat.
sync-held-unnamed = Een wijziging kon niet worden verzonden. Ze blijft op dit apparaat.
sync-storage-full = De opslag van dit apparaat is vol: de synchronisatie is gestopt. Je wijzigingen blijven hier en worden later verzonden.
queue-not-saved = Deze wijziging kon niet op dit apparaat worden opgeslagen. Er is niets gewijzigd.
unsent-title = Niet verzonden wijzigingen
unsent-row-hint = Deze wijzigingen kunnen voorlopig niet vanaf dit apparaat worden verzonden. Ze blijven hier tot ze verzonden kunnen worden of tot je ze weggooit.
unsent-body = Tik op een wijziging om die weg te gooien.
unsent-body-choice = Tik op een wijziging om die te bekijken of weg te gooien.
unsent-unnamed = Wijziging zonder naam
unsent-discard-title = Deze wijziging weggooien?
unsent-discard-message = Ze wordt van dit apparaat verwijderd en nooit verzonden.
unsent-discard-failed = Deze wijziging kon niet worden weggegooid: de opslag van dit apparaat is vol.
choice-toast = Je wijziging aan ‘{ $name }’ kon niet worden verzonden: ze wacht op je keuze.
choice-toast-unnamed = Een wijziging kon niet worden verzonden: ze wacht op je keuze.
choice-badge = Jouw keuze nodig
choice-unsent-waiting = Wacht op je keuze
choice-unsent-discard-only = Kan alleen worden weggegooid
choice-kind-edit = Wijziging van een uitgave
choice-kind-delete = Verwijdering van een uitgave
choice-kind-add = Nieuwe uitgave
choice-kind-project = Wijziging van het project
choice-conflict-title = Wat wil je houden?
choice-conflict-body = Hetzelfde is in het project gewijzigd voordat je wijziging kon worden verzonden. Kies per onderdeel wat je houdt. Tot dan blijft je wijziging op dit apparaat.
choice-part-money = Bedrag en verdeling
choice-part-project = Naam en beschrijving
choice-part-newer = Dit onderdeel kan hier niet worden getoond. Werk de app bij om te kiezen.
choice-theirs = Nu in het project
choice-theirs-by = Gewijzigd door { $name }
choice-mine = Jouw wijziging
choice-keep-mine = Mijn wijziging houden
choice-keep-theirs = Houden wat in het project staat
choice-keep-theirs-hint = Je wijziging aan dit onderdeel wordt weggegooid.
choice-pick-each = Kies per onderdeel wat je houdt.
choice-apply = Mijn keuzes toepassen
choice-discard-mine = Mijn wijziging weggooien
choice-changed-again = Deze uitgave is sinds je keuze opnieuw gewijzigd in het project. Kies opnieuw.
choice-gone-title = Deze uitgave is verwijderd
choice-gone-body = Ze is verwijderd voordat je wijziging kon worden verzonden, en dat blijft zo. Heb je ze nog nodig? Kopieer wat je had ingevuld of voeg een nieuwe uitgave toe.
choice-gone-new-title = Deze uitgave kon niet worden toegevoegd
choice-gone-new-body = Het project is verwijderd, of je hoort er niet meer bij. Heb je de uitgave nog nodig? Kopieer wat je had ingevuld.
choice-gone-project-title = Dit project is verwijderd
choice-gone-project-body = Het is verwijderd voordat je wijziging kon worden verzonden, en dat blijft zo. Dit is het project zoals dit apparaat het zag, met je wijziging.
choice-entered = Wat je had ingevuld
choice-copy-all = Alles kopiëren
choice-copy-value = Deze waarde kopiëren
choice-discard = Deze wijziging weggooien
choice-remove-title = Deze uitgave is gewijzigd
choice-remove-body = Ze is in het project gewijzigd voordat je verwijdering kon worden verzonden. Dit is de uitgave zoals ze nu is.
choice-remove-keep = Uitgave houden
choice-remove-anyway = Toch verwijderen
choice-remove-confirm-title = Deze uitgave verwijderen?
choice-remove-confirm-body = Deze verwijdering wacht op je bevestiging. Dit is de uitgave zoals ze nu is.
choice-move-body = Ze is in het project gewijzigd voordat je verplaatsing kon worden verzonden. Er is niets verplaatst. Dit is de uitgave zoals ze nu is. Als je ze toch verplaatst, gaat die wijziging verloren.
choice-move-cancel = Verplaatsen annuleren
choice-move-anyway = Toch verplaatsen
choice-moved-body = Ze is naar ‘{ $project }’ gekopieerd en daarna hier gewijzigd voordat ze uit dit project kon worden verwijderd. Voorlopig staat ze in beide projecten. Dit is die van dit project zoals ze nu is. Als je ze toch verplaatst, gaat die wijziging verloren.
choice-part-status = Status
choice-on-device = Op dit apparaat
choice-on-device-body = Deze wijziging wacht op je bevestiging. Kies per onderdeel wat je houdt. Tot dan blijft je wijziging op dit apparaat.
choice-unreadable-expense = Deze uitgave kan nu niet worden gecontroleerd. Probeer het opnieuw zodra je online bent.
choice-unreadable-project = Dit project kan nu niet worden gecontroleerd. Probeer het opnieuw zodra je online bent.
choice-nothing-left = Er was niets meer om weg te gooien: deze wijziging was al verzonden of weggegooid.

### Errors

error-network = Kan de server niet bereiken. Controleer je internetverbinding.
error-rate-limited = De server heeft het druk. Probeer het zo opnieuw.
error-generic = Er is iets misgegaan. Probeer het opnieuw.

error-invalid-email = Dit e-mailadres is niet geldig.
error-invalid-password = Dit wachtwoord is niet geldig.
error-password-too-short = Het wachtwoord moet minstens 12 tekens bevatten.
error-client-outdated = Deze versie van de app is verouderd. Werk hem bij om in te loggen.
error-invalid-link = Deze link is niet geldig.
error-batch-too-large = Te veel items tegelijk.
error-payers-required = Selecteer minstens één betaler.
error-debtors-required = Selecteer minstens één persoon die iets verschuldigd is.
error-duplicate-participant = Een deelnemer staat twee keer aan dezelfde kant.
error-participant-not-in-project = Deze deelnemer hoort niet bij dit project.
error-too-many-participants = Te veel deelnemers voor één uitgave.
error-invalid-credentials = E-mailadres of wachtwoord klopt niet.
error-unauthenticated = Meld je aan om dat te doen.
error-email-not-verified = Je e-mailadres is nog niet geverifieerd.
error-claim-proof-invalid = Dit apparaat heeft de projectsleutel niet en kan dus geen deelnemer claimen. Open de deellink opnieuw.
error-project-not-found = Dit project bestaat niet meer.
error-expense-not-found = Deze uitgave bestaat niet meer.
error-storage-full = De opslag is vol: de sleutel van dit project kon niet op dit apparaat worden opgeslagen. Bewaar de deellink.
error-user-not-found = Deze deelnemer bestaat niet meer.
error-tricount-not-found = Tricount niet gevonden, of de API gaf een fout.
error-too-many-members = Dit project heeft de limiet aan deelnemers bereikt.
error-user-has-payments = Deze deelnemer heeft uitgaven in het project en kan niet worden verwijderd.
error-resend-cooldown = Wacht 60 seconden voordat je een nieuwe e-mail aanvraagt.

### Auth

field-email = E-mailadres
field-email-placeholder = jij@voorbeeld.nl
field-password = Wachtwoord
field-name = Naam
field-name-placeholder = Jan Jansen

login-title = Inloggen
login-submit = Inloggen
login-submitting = Bezig met inloggen…
login-password-placeholder = Je wachtwoord
login-no-account = Nog geen account?
login-unverified = Je e-mailadres is nog niet geverifieerd. Kijk in je inbox of laat de link opnieuw sturen.
login-maybe-unverified = Net geregistreerd? Bevestig eerst je adres met de link die we je mailden, of stuur hem opnieuw.
login-resend = Verificatielink opnieuw sturen
login-resending = Bezig met verzenden…
login-resend-sent = E-mail verzonden - kijk in je inbox.

register-submit = Account aanmaken
register-submitting = Bezig met aanmaken…
register-have-account = Heb je al een account?
register-password-placeholder = Minstens 12 tekens
register-password-warning = Schrijf je wachtwoord op: wij zien het nooit en kunnen het je niet teruggeven.
register-check-email-title = Kijk in je inbox
register-email-sent = E-mail verzonden
register-email-sent-hint = Klik op de link in je inbox om je account te activeren.
register-not-received-prefix = Niets ontvangen? Kijk in je spam, of
register-sign-in-link = log in
register-not-received-suffix = om de link opnieuw te sturen.
register-terms-prefix = Door een account aan te maken ga je akkoord met onze
register-terms-link = gebruiksvoorwaarden
register-terms-and = en ons
register-privacy-link = privacybeleid
register-invited-title = Er wacht een deelverzoek op je
register-invited-body = Maak je account aan met het adres dat de uitnodiging kreeg: het verzoek verschijnt daar.
register-email-from-link = Ingevuld vanuit de link: controleer of het je adres is.
register-perks-title = Met een account
register-perk-friends = Vrienden voegen je toe met je adres
register-perk-payment = Deel je betaalgegevens met één tik
register-continue-without = Doorgaan zonder account
register-continue-without-hint = Het verzoek wacht 30 dagen: maak een account aan met dit adres wanneer je wilt.

settings-title = Instellingen
settings-preferences = Voorkeuren
settings-preferences-local = Opgeslagen op dit apparaat.
settings-preferences-synced = Versleuteld gesynchroniseerd met je account.
settings-anonymous-title = Je bent niet ingelogd
settings-upsell-title = Je projecten, op al je apparaten
settings-upsell-free = Gratis

account-logout = Uitloggen
account-logging-out = Bezig met uitloggen…
account-delete-title = Mijn account verwijderen
account-delete-confirm-title = Account verwijderen
account-delete-confirm-message = Je account, je sessies en je projectenlijst worden definitief verwijderd. Zonder je wachtwoord worden de versleutelde gegevens van een gedeeld project onleesbaar voor je - dit kan niet ongedaan worden gemaakt.
erase-device-title = Dit apparaat wissen?
erase-device-body = De projecten, hun sleutels en de cache op dit apparaat worden gewist, daarna eindigt je sessie. Je projecten blijven in je account: log opnieuw in om ze terug te krijgen.
erase-device-checking = Controleren of je projecten in je account staan…
erase-device-pending = Wijzigingen die nog verstuurd moeten worden: { $count }. Ga weer online en probeer het dan opnieuw.
erase-device-pending-unsent = Wijzigingen die niet verstuurd kunnen worden: { $count }. Gooi ze weg onder ‘Niet verzonden wijzigingen’ en probeer het dan opnieuw.
erase-device-unreachable = Kon niet controleren of je projecten in je account staan. Controleer je verbinding en probeer het dan opnieuw.
erase-device-at-risk = Deze projecten staan niet in je account en gaan verloren. Wil je ze houden, annuleer dan en kopieer eerst hun link:
erase-device-unconfirmed = Een project dat op dit apparaat is gemaakt, is niet door de server bevestigd. Als het bestaat, heeft alleen dit apparaat de sleutel, en door te wissen ben je het voorgoed kwijt.
erase-device-unconfirmed-other-account = Het is met een ander account gemaakt: log eerst in met dat account om het te houden.
erase-device-unfinished = Het beveiligen is niet klaar: na het wissen kan dit apparaat het niet meer afmaken.
erase-device-confirm = Wissen en uitloggen
erase-device-confirm-anyway = Toch wissen
erase-device-erasing = Wissen…

settings-payment-methods = Betaalgegevens
payment-method-kind = Methode
payment-method-kind-other = Anders
payment-method-label = Naam
payment-method-label-placeholder = Hoofdrekening
payment-method-value = Gegevens
payment-method-value-placeholder = IBAN, telefoonnummer, gebruikersnaam…
payment-method-add = Toevoegen
payment-method-deleted = Betaalmethode verwijderd.
payment-method-value-required = Vul de gegevens van elke betaalmethode in, of verwijder ze.
payment-method-label-required = Geef je eigen methode een naam.
payment-method-too-long = Dat is te lang - maak het korter.
payment-method-invalid-characters = Verwijder regeleinden of onzichtbare tekens.
payment-method-limit = Je kunt maximaal { $max } betaalmethodes opslaan.
payment-methods-saved = Betaalgegevens opgeslagen.
payment-methods-offline = Je moet online zijn om je betaalgegevens op te slaan.
payment-methods-stale = Je betaalgegevens zijn op een ander apparaat gewijzigd. Ze zijn opnieuw geladen - probeer het opnieuw.
payment-methods-key-missing = Log opnieuw in om je betaalgegevens te beheren.

verify-email-checking = Je e-mailadres wordt geverifieerd…
verify-email-welcome = E-mailadres geverifieerd - welkom bij Counted!
verify-email-request-waiting = E-mailadres geverifieerd. Er wacht een deelverzoek op je.
verify-email-back-to-login = Terug naar inloggen
verify-email-intro = Voer je wachtwoord in om te bevestigen dat dit adres van jou is.
verify-email-submit = Mijn adres bevestigen
verify-email-link-damaged = Deze link lijkt onvolledig. Open hem opnieuw vanuit de e-mail, of kopieer hem in zijn geheel naar je browser.
verify-email-link-dead = Deze link werkt niet meer. Hij is misschien verlopen (links zijn 24 uur geldig) of vervangen door een nieuwere registratie. Open de meest recente e-mail, of vraag hieronder een nieuwe link aan.
verify-email-new-link = Nieuwe link ontvangen

### Project status

project-archive = Archiveren
project-sheet-invite = Uitnodigen
project-sheet-recurring = Terugkerend
project-sheet-edit = Project bewerken
project-sheet-close = Project afsluiten
project-sheet-archive = Project archiveren
project-sheet-reopen = Project heropenen
project-sheet-unarchive = Project uit archief halen
project-sheet-leave = Project verlaten

### Dates

date-long = { $day } { $month } { $year }

month-1 = januari
month-2 = februari
month-3 = maart
month-4 = april
month-5 = mei
month-6 = juni
month-7 = juli
month-8 = augustus
month-9 = september
month-10 = oktober
month-11 = november
month-12 = december

month-short-1 = jan
month-short-2 = feb
month-short-3 = mrt
month-short-4 = apr
month-short-5 = mei
month-short-6 = jun
month-short-7 = jul
month-short-8 = aug
month-short-9 = sep
month-short-10 = okt
month-short-11 = nov
month-short-12 = dec

### Actions

add = Toevoegen
create = Aanmaken
creating = Bezig met aanmaken…
edit = Bewerken
duplicate = Dupliceren
leave = Verlaten
close = Sluiten
paste = Plakken
join = Deelnemen
import = Importeren
importing = Bezig met importeren…
field-description = Omschrijving
field-optional = Optioneel

### Projects

projects-filter-active = Actief
projects-filter-all = Alle
projects-count-label = Projecten
projects-empty = Geen projecten
projects-offline-banner = Offlinegegevens - maak opnieuw verbinding om te vernieuwen.
demo-banner = Demoproject - alleen-lezen.
demo-start-own = Start je eigen project
demo-badge = Demo
demo-bar = Je wijzigingen verdwijnen als je dit tabblad sluit.
demo-leave = Echt beginnen
demo-preparing = Je demo wordt voorbereid…
demo-failed = De demo kon niet worden voorbereid.
demo-sign-in-blocked = Inloggen is uitgeschakeld in de demo. Verlaat de demo om in te loggen of een account aan te maken; je eigen projecten blijven onaangeroerd.
projects-no-local-data = Geen lokale gegevens
projects-no-local-data-hint = Log in om je projecten voor het eerst te laden.
projects-add = Project toevoegen
projects-create = Project aanmaken
projects-personal-expense = Eigen uitgave
personal-expense-banner = Toegevoegd aan Mijn uitgaven
personal-create-signup = Account maken
personal-default-name = Mijn uitgaven
personal-start-line = Versleuteld op je apparaten.
personal-start-action = Mijn uitgaven aanmaken
my-spending-prev-month = Vorige maand
my-spending-next-month = Volgende maand
my-spending-spent = Je hebt uitgegeven
my-spending-groups = Groepen
my-spending-income = Inkomsten
my-spending-balance = Maandsaldo
my-spending-unconverted = Aandelen in een andere valuta blijven buiten beschouwing tot er een koers bekend is.
my-spending-empty = Niets deze maand
my-spending-empty-hint = Voeg een uitgave toe met +. Je aandelen in groepen verschijnen hier automatisch.
my-spending-share-of = van { $amount }
my-spending-uncounted = niet meegeteld
payer-you = jou
expense-received-by = ontvangen door
counted-switch = Meetellen in Mijn uitgaven
counted-switch-on = Aan: je aandeel telt mee in Mijn uitgaven
counted-switch-off = Uit: je aandeel verschijnt niet in Mijn uitgaven
counted-groups = Meegetelde groepen
counted-groups-intro = Je aandeel in deze groepen telt mee in Mijn uitgaven en in de budgetten.
counted-groups-converted = { $from }, omgerekend naar { $to }
counted-groups-encrypted = Deze keuze is versleuteld met je account en volgt je apparaten.
counted-groups-empty = Nog geen groep op dit apparaat.
counted-save-failed = Deze keuze kon niet worden opgeslagen. Probeer het opnieuw.
budget-left = Nog { $amount }
budget-over = Overschreden met { $amount }
budget-empty = Geen budget
budget-define = Budget instellen
budget-sheet-title = Budget
budget-average = Gem. laatste 3 maanden: { $amount }
budget-month = Maandbudget
budget-per-day = ongeveer { $amount } per dag
budget-month-start = Maand begint op dag
off-budget = Buiten budget
off-budget-undo = Terug in het budget
budget-rollover = Rest meenemen naar volgende maand
carry-spent = { $amount } geteld
month-day = { $day } { $month }
budget-upcoming = Binnenkort
budget-by-category = Per categorie
budget-ceilings =
    { $count ->
        [0] Geen plafond
        [one] { $count } plafond
       *[other] { $count } plafonds
    }
my-spending-groups-read = { $read } van { $total } groepen meegeteld
budget-for = Budget { $category }
budget-alert = Waarschuw me bij 80 %
budget-alert-hint = Berekend op dit apparaat
budget-invalid = Geen geldig bedrag voor { $category }.
budget-offline = Budgetten worden alleen online opgeslagen. Maak verbinding en probeer het opnieuw.
budget-alert-near = { $category }: { $percent } % van het maandbudget
budget-alert-over = { $category }: maandbudget overschreden
budget-total-near = { $percent } % van het maandbudget
budget-total-over = Maandbudget overschreden
my-spending-search-summary =
    { $count ->
        [one] { $count } resultaat
       *[other] { $count } resultaten
    } · { $total } · eigen en groepen, alle maanden
projects-join = Deelnemen aan een project
projects-import-tricount = Importeren uit Tricount
project-actions = Projectacties

status-ongoing = Loopt
status-closed = Afgesloten
status-archived = Gearchiveerd

nav-help = Help
nav-privacy = Privacybeleid
nav-terms = Gebruiksvoorwaarden
nav-legal = Colofon

leave-project-title = Project verlaten?
leave-project-message = Je verliest de toegang vanaf dit apparaat. Blijft er niemand over, dan worden het project en al zijn uitgaven definitief verwijderd.
leave-project-unsent = Wijzigingen die nog verstuurd moeten worden: { $count }. Het project verlaten verwijdert ze van dit apparaat.

add-project-title = Nieuw project
add-project-name-label = Projectnaam
add-project-name-placeholder = Mijn reis, Huis 2024…
add-project-participants = Deelnemers
add-project-offline = Offline kun je geen project aanmaken. Maak opnieuw verbinding en probeer het nog eens.
add-project-name-required = Het project heeft een naam nodig.
add-project-recovered = Een project dat je eerder hebt gemaakt, ‘{ $name }’, is net hersteld. Bekijk het voordat je een nieuw project maakt.
project-still-confirming = Een project dat je net hebt gemaakt, wordt nog bevestigd. Probeer het over twee minuten opnieuw.

join-link-label = Deellink
join-link-hint = De link bevat de ontsleutelsleutel - kopieer hem volledig.
join-invalid-link = Deze link is niet geldig. Plak de volledige deellink, inclusief het deel na de #.
join-wrong-project = Deze link hoort bij een ander project.

import-tricount-link-label = Tricount-link of -sleutel
import-tricount-key-required = Voer een Tricount-link of -sleutel in.
import-tricount-unimportable = Er is niets geïmporteerd: deze Tricount heeft leden met een Tricount-account of bedragen die niet kloppen (betrokken posten: { $count }).
projects-import = Project importeren
import-from-tricount = Uit Tricount
import-from-file = Uit een .json-bestand
import-paste = Plakken van het klembord
import-privacy = Gelezen op dit apparaat. Elke uitgave wordt versleuteld voordat ze wordt verzonden: de server kan haar niet lezen.
import-no-file = Nog geen bestand?
import-copy-prompt = Prompt voor een AI-assistent kopiëren
import-guide = Formaatgids (in het Engels)
import-assistant-hint = Plak de prompt in het gesprek, daarna je uitgaven. De assistent leest alles: vervang namen door initialen als je dat liever hebt.
import-prompt-copied = Prompt gekopieerd
import-check-title = Import controleren
import-new-project = { $currency } · nieuw project
import-export-copy = { $currency } · kopie van een Counted-export
import-participants = { $count ->
    [one] 1 deelnemer
   *[other] { $count } deelnemers
}
import-balances = Saldi na de import · { $count ->
    [one] 1 deelnemer
   *[other] { $count } deelnemers
}
import-see-all = De { $count } anderen bekijken
import-count-expense = { $count ->
    [one] 1 uitgave
   *[other] { $count } uitgaven
}
import-count-transfer = { $count ->
    [one] 1 overboeking
   *[other] { $count } overboekingen
}
import-count-gain = { $count ->
    [one] 1 inkomst
   *[other] { $count } inkomsten
}
import-no-entries = Geen uitgaven
import-period = { $from } tot { $to }
import-converted = Omgerekend uit { $currencies }
import-inferred-categories = { $count ->
    [one] 1 uitgave krijgt een categorie op basis van haar naam.
   *[other] { $count } uitgaven krijgen een categorie op basis van hun naam.
}
import-cents-adjusted = { $count ->
    [one] 1 verdeling is met een cent aangepast.
   *[other] { $count } verdelingen zijn met een cent aangepast.
}
import-legacy-negatives = { $count ->
    [one] 1 post houdt een negatief bedrag, zoals een oudere versie van Counted het schreef.
   *[other] { $count } posten houden een negatief bedrag, zoals een oudere versie van Counted ze schreef.
}
import-export-lost = Niet overgenomen: terugkerende uitgaven (de al aangemaakte blijven bewaard), eigen of hernoemde categorieën, de emoji en budgetten, wie welke deelnemer heeft geclaimd, wie elke uitgave heeft toegevoegd. De server kan de kopie niet lezen, alleen raden dat ze een bestaand project herhaalt.
import-removed-unknown = Deze export komt uit een oudere versie: verwijderde deelnemers komen terug als deelnemers.
import-compare = Vergelijk met je eigen administratie. Counted controleert of elke uitgave klopt, maar kan niet weten of een bedrag verkeerd is gelezen.
import-clear-clipboard = Klembord wissen na de import
import-clear-clipboard-hint = Alleen het gekopieerde item wordt gewist, niet de geschiedenis van het toetsenbord.
import-clipboard-not-cleared = Het klembord kon niet worden gewist.
import-confirm = Project importeren
import-confirm-empty = Project aanmaken
import-sending-title = Bezig met importeren
import-sent-count = Verzonden posten: { $sent } / { $total }
import-sending-hint = De uitgaven worden op dit apparaat versleuteld voordat ze worden verzonden. Houd Counted open tot het einde.
import-failed-title = De import is mislukt
import-failed-count = { $count ->
    [one] 1 probleem.
   *[other] { $count } problemen.
} Er is niets aangemaakt. Los het op en probeer het opnieuw.
import-entry = Post { $number }
import-entry-named = Post { $number } ‘{ $name }’
import-field-line = { $field }: { $message }
import-more-problems = en nog { $count }
import-copy-problems = Problemen kopiëren
import-copy-problems-hint = Als een AI-assistent het bestand heeft geschreven, plak ze dan in hetzelfde gesprek: hij weet hoe hij het moet verbeteren. Stuur ze anders naar degene die je het bestand heeft gegeven.
import-problems-copied = Problemen gekopieerd
import-pick-again = Ander bestand kiezen
import-paste-again = Opnieuw plakken
import-pick-file = Bestand kiezen
import-field-project = Project
import-field-participants = Deelnemers
import-field-name = Naam
import-field-date = Datum
import-field-amount = Bedrag
import-field-paid-by = Betaald door
import-field-split = Voor wie
import-field-type = Type
import-field-currency = Valuta
import-field-rate = Koers
import-field-category = Categorie
import-field-description = Notitie
import-problem-unknown-field = onbekend veld ‘{ $key }’
import-problem-unknown-field-unnamed = een veldnaam hoort niet bij het formaat
import-problem-missing-field = veld ‘{ $key }’ ontbreekt
import-problem-null-field = ‘{ $key }’ is null
import-problem-duplicate-key = ‘{ $key }’ staat twee keer in hetzelfde object
import-problem-wrong-shape = deze waarde heeft het verkeerde type
import-problem-shape-paid-by = moet een naam zijn of een object met namen en bedragen
import-problem-shape-split = moet een lijst met namen, {"{"}"amounts": ...{"}"} of {"{"}"parts": ...{"}"} zijn
import-problem-not-a-participant = ‘{ $name }’ is geen deelnemer
import-problem-appears-twice = ‘{ $name }’ komt twee keer voor
import-problem-twins = ‘{ $first }’ en ‘{ $second }’ kunnen met elkaar worden verward
import-problem-hidden = bevat een onzichtbaar teken ({ $char })
import-problem-too-many-marks = te veel accenten op één letter
import-problem-empty = is leeg
import-problem-too-long = langer dan { $max } tekens
import-problem-not-positive = moet een positief getal zijn
import-problem-amount-out-of-range = het bedrag valt buiten het bereik
import-problem-too-many-decimals = meer dan twee decimalen
import-problem-bad-date = ‘{ $value }’ moet als JJJJ-MM-DD worden geschreven
import-problem-date-out-of-range = { $value } valt buiten het bereik
import-problem-sum-mismatch = het totaal ({ $total }) komt niet overeen met het bedrag ({ $expected })
import-problem-bad-parts = delen moeten positieve getallen zijn
import-problem-transfer-needs-split = een overboeking heeft een ‘split’ nodig
import-problem-sends-and-receives = ‘{ $name }’ verstuurt en ontvangt deze overboeking allebei
import-problem-currency-needs-rate = ‘currency’ heeft een ‘rate’ nodig
import-problem-same-currency = ‘{ $code }’ is de valuta van het project
import-problem-unknown-currency = onbekende valuta ‘{ $code }’
import-problem-bad-rate = de koers moet een positief getal zijn
import-problem-converted-out-of-range = het omgerekende bedrag valt buiten het bereik
import-problem-conversion-mismatch = het bedrag komt niet overeen met het oorspronkelijke bedrag maal de koers
import-problem-unknown-category = onbekende categorie ‘{ $id }’
import-problem-unknown-type = onbekend type ‘{ $value }’
import-problem-too-many-entries = te veel posten: { $count }, maximaal 5000
import-problem-too-many-people = { $count } personen, maximaal 100
import-problem-no-people = geen deelnemers
import-problem-file-total = de posten tellen op tot meer dan 10.000.000.000.000
import-problem-row-unreadable = kon niet worden gelezen in de export: exporteer het project opnieuw vanaf een apparaat waarop het opent
import-refused-too-large = Het bestand of de gekopieerde tekst is groter dan 5 MB. Splits het op in twee projecten.
import-refused-not-text = Dit is geen tekst. Sla het opnieuw op als .json-bestand.
import-refused-no-code = Het klembord bevat geen importcode. Kopieer het hele antwoord van de assistent en tik daarna op ‘Opnieuw plakken’.
import-refused-prompt = Het klembord bevat de prompt, niet het antwoord van de assistent. Plak de prompt in het gesprek met je assistent, voeg je uitgaven toe, kopieer daarna het hele antwoord en tik op ‘Opnieuw plakken’.
import-refused-problem-list = Het klembord bevat de lijst met problemen. Plak die in het gesprek met de assistent en kopieer daarna het verbeterde antwoord.
import-refused-tricount = Het klembord bevat een Tricount-link. Gebruik in plaats daarvan ‘Uit Tricount’.
import-refused-cut-off = Het antwoord lijkt afgebroken. Vraag de assistent om een .json-bestand in plaats van tekst.
import-refused-malformed = De tekst is ongeldig op regel { $line }, kolom { $column }. Vaak ontbreekt er een komma of aanhalingsteken. Vraag de assistent opnieuw om het bestand.
import-refused-too-complex = De tekst is te diep genest of te lang op regel { $line }, kolom { $column }.
import-refused-not-counted = Geen importbestand van Counted.
import-refused-newer-version = Dit bestand komt uit een nieuwere versie: werk Counted bij.
import-refused-unreadable = Het bestand kon niet worden gelezen. Sla het opnieuw op als .json-bestand.
import-clipboard-empty = Het klembord bevat geen tekst. Kopieer het antwoord opnieuw. Een wachtwoord dat uit een wachtwoordmanager is gekopieerd, wordt nooit gelezen.
import-clipboard-denied = Counted kon het klembord niet lezen. Sta plakken toe als daarom wordt gevraagd, of kies een bestand.
import-clipboard-denied-ios = Counted kon het klembord niet lezen. Sta het toe in Instellingen > Counted > Plak vanuit andere apps, of kies een bestand.
import-clipboard-blocked-web = Counted kon het klembord niet lezen. Sta het klembord toe in de instellingen van deze site, of kies een bestand.
import-unfinished = Import niet voltooid. De saldi blijven onvolledig tot hij klaar is.
import-resume = Hervatten
import-resume-wrong-file = Dit is niet het bestand waarmee deze import begon. Kies hetzelfde bestand opnieuw of kopieer dezelfde tekst.
import-resume-tricount-changed = Deze Tricount is veranderd sinds de import begon. Verlaat het project en importeer hem opnieuw.
import-elsewhere = Import bezig op een ander apparaat. De saldi blijven onvolledig tot hij klaar is. Open het project later opnieuw.
import-finish-anyway = Toch afronden
import-finish-anyway-warning = Er kunnen posten ontbreken. Het project toont de saldi van wat is geïmporteerd.

### Expenses

save = Opslaan
saving = Bezig met opslaan…
adding = Bezig met toevoegen…
link-copied = Link gekopieerd
missing-encryption-key = Versleutelsleutel ontbreekt.
missing-encryption-key-title = Versleutelsleutel ontbreekt
missing-encryption-key-hint = De link die je gebruikte bevat niet de sleutel om dit project te ontsleutelen. Gebruik de volledige link van degene die het heeft aangemaakt.
project-locked-hint = Dit apparaat heeft de sleutel van dit project niet. Open de deellink om het te ontgrendelen.
expenses-unreadable = Sommige items kunnen op dit apparaat niet worden gelezen en tellen niet mee in de totalen. Werk de app bij om ze te zien.
project-unlock = Ontgrendelen
project-no-local-data-hint = Log in om de gegevens van dit project voor het eerst te laden.
project-gone-hint = Het is verwijderd toen de laatste deelnemer het verliet. De deellink werkt niet meer, ook niet als je hem opnieuw opent.

expense-add = Uitgave toevoegen
transfer-add = Overboeking toevoegen
expense-edit-title = Uitgave bewerken
expense-category = Categorie
expense-delete-title = Uitgave verwijderen
expense-delete-message = ‘{ $name }’ wordt definitief verwijderd. Dit kan niet ongedaan worden gemaakt.
expense-inconsistent-amounts = Bedragen kloppen niet
expenses-empty = Geen uitgaven

expense-type-expense = Uitgave
expense-type-transfer = Overboeking
expense-type-gain = Inkomsten
expense-type-group = Type
expense-paid-by = betaald door
expense-sent-by = verstuurd door

expense-name-required = Een naam is verplicht.
expense-amount-not-positive = Het bedrag moet groter zijn dan 0.
expense-amount-unclear = Onduidelijk bedrag. Controleer het rode.
expense-no-payer = Selecteer minstens één betaler.
expense-no-debtor = Selecteer minstens één persoon die iets verschuldigd is.
expense-invalid-date = Deze datum is niet geldig.
expense-payers-mismatch = De betalers komen uit op { $sum }, dat komt niet overeen met het bedrag van de uitgave ({ $total }).
expense-debtors-mismatch = De schuldenaren komen uit op { $sum }, dat komt niet overeen met het bedrag van de uitgave ({ $total }).

participants-none = Niemand
participants-everyone = Iedereen ({ $count })
participants-some = { $count } van { $total }
participants-select-all = Alles selecteren
participants-remaining = { $amount } te weinig
participants-over-by = { $amount } te veel
participants-who-paid = Wie heeft betaald?
participants-who-received = Wie heeft ontvangen?
participants-who-transfers = Wie boekt over?
participants-who-receives = Wie ontvangt?
participants-for-whom = Voor wie?

stats-total-expenses = Totaal uitgaven
stats-my-expenses = Mijn uitgaven

tab-expenses = Uitgaven
tab-balance = Balans
tab-reimbursements = Afrekenen
balance-gets-back = Krijgt terug
balance-owes = Is schuldig
balance-settled = Verrekend
reimbursements-empty-hint = Hier verschijnen afrekenvoorstellen zodra de rekeningen niet kloppen
reimbursement-owes = { $debtor } is { $creditor } verschuldigd

user-selection-title = Welke deelnemer ben jij?
user-selection-hint = Kies je naam uit de lijst.
user-selection-required = Selecteer een deelnemer.

edit-project-deferred-new-members = het toevoegen van nieuwe deelnemers
edit-project-deferred-removals = het verwijderen van deelnemers
edit-project-offline-deferred = Offline: { $items } wordt toegepast zodra je weer verbinding hebt.

export-failed = Exporteren mislukt: { $reason }

history-expense-added = Uitgave toegevoegd: { $name }
history-expense-edited = Uitgave bewerkt: { $name }
history-expense-deleted = Uitgave verwijderd: { $name }
move-expense = Naar een project verplaatsen
move-expense-title = Verplaatsen naar…
move-current = Huidig
move-converted = { $currency }, omgerekend tegen de maandkoers
move-note-personal = Je kiest in de volgende stap wie betaalde en voor wie. De uitgave verlaat Mijn uitgaven.
move-note-group = De uitgave verlaat { $project } voor alle leden, en het saldo van de groep wordt opnieuw berekend. Je kiest in de volgende stap wie betaalde en voor wie.
move-banner = Van { $from } naar { $to }
move-submit = Verplaatsen
move-done = Uitgave verplaatst naar { $project }
history-expense-moved = Uitgave verplaatst naar een ander project: { $name }
personal-badge = Eigen
move-members =
    { $count ->
        [one] { $count } lid
       *[other] { $count } leden
    }
history-project-edited = Project bewerkt: { $name }
history-name-changed = Naam: ‘{ $from }’ → ‘{ $to }’
history-description-added = Omschrijving toegevoegd: ‘{ $value }’
history-description-removed = Omschrijving verwijderd: ‘{ $value }’
history-description-changed = Omschrijving: ‘{ $from }’ → ‘{ $to }’

### Sweep

field-amount = Bedrag
expense-name-placeholder = Restaurant, boodschappen…
name-suggestions = Suggesties
expense-actions = Acties voor de uitgave
expense-your-share = Jouw deel
expense-your-share-value = Jouw deel: { $amount } { $currency }
expense-share-percent = { $percent }%
expense-added-by = Toegevoegd door { $name } op { $date }
expense-inconsistent-detail = Bedragen kloppen niet: { $paid } betaald, { $owed } verschuldigd, voor een uitgave van { $total }. Bewerk de uitgave om dit te corrigeren.
missing-access-key = Toegangssleutel ontbreekt. Open dit project via de deellink.
filter-all = Alles
filter-my-payments = Mijn betalingen
filter-my-debts = Wat ik verschuldigd ben
expense-filter-group = Filter
expenses-search = Uitgaven zoeken
expenses-no-match = Geen uitgave gevonden.
expenses-search-open = Zoeken
expenses-search-clear = Zoekopdracht wissen
expenses-search-summary =
    { $count ->
        [one] { $count } resultaat
       *[other] { $count } resultaten
    } · { $total } · alle maanden
participants-shares-for = Delen van { $name }
participants-amount-for = Bedrag voor { $name }
participants-unfix = Ontgrendel het bedrag voor { $name }
reimbursement-add = Afrekening toevoegen
project-forget = Uit mijn lijst verwijderen
project-history-title = Geschiedenis
history-kind-add = Toegevoegd
history-kind-delete = Verwijderd
history-kind-edit = Bewerkt
export = Exporteren
export-json = JSON exporteren
export-csv = CSV exporteren
share-link = Delen
copy-link = Link kopiëren
in-app-browser = Ga verder in je browser: deze app kan het project kwijtraken.
copy-link-failed = De link kon niet worden gekopieerd
open-in-app = Openen in de app
not-found-title = Pagina niet gevonden
not-found-back = Terug naar projecten

### Charts

charts-period = Periode
period-all = Alles
period-month = Maand
period-3months = 3 mnd
period-year = Jaar
period-custom = Eigen
charts-tab-categories = Categorieën
charts-tab-trends = Trends
charts-total-spent = Totaal uitgegeven
charts-avg-per-person = Gem. per persoon
charts-expense-count =
    { $count ->
        [one] { $count } uitgave
       *[other] { $count } uitgaven
    }
charts-nothing-to-show = Niets te tonen
charts-my-share-skipped =
    { $count ->
        [one] 1 project telt niet mee - geen deelnemer gekozen, of de gegevens zijn niet geladen.
       *[other] { $count } projecten tellen niet mee - geen deelnemer gekozen, of de gegevens zijn niet geladen.
    }

### Categories

category-food = Eten
category-transport = Vervoer
category-accommodation = Verblijf
category-leisure = Vrije tijd
category-shopping = Shoppen
category-services = Diensten
category-parties-gifts = Feesten & cadeaus
category-other = Overig
categories-manage = Categorieën beheren
categories-title = Categorieën
categories-yours = Jouw categorieën
categories-builtin = Standaard
categories-add = Categorie toevoegen
categories-in-parent = in { $parent }
categories-renamed-from = hernoemd · oorspronkelijk { $name }
categories-hidden-hint = verborgen · uitgaven gaan naar { $other }
categories-always-shown = altijd zichtbaar
categories-hidden = Verborgen
categories-new = Nieuwe categorie
categories-edit = Categorie bewerken
categories-parent = Telt mee in
categories-parent-hint = In de statistieken van al je projecten telt { $name } mee in { $parent }.
categories-create = Aanmaken
categories-hide = Deze categorie verbergen
categories-hide-hint = De uitgaven staan voor alle leden in { $other }.
categories-delete-title = “{ $name }” verwijderen?
categories-delete-body = De betrokken uitgaven ({ $count }) gaan terug naar { $parent }. Er wordt geen uitgave verwijderd.
categories-delete-body-unknown = De uitgaven gaan terug naar { $parent }. Er wordt geen uitgave verwijderd.
categories-delete-warning = De categorie verdwijnt voor alle leden van het project.
categories-summary-created = Aangemaakt: { $count }
categories-summary-renamed = Hernoemd: { $count }
categories-summary-hidden = Verborgen: { $count }
categories-summary-default = Geen eigen categorieën
categories-offline = Categorieën beheren kan alleen online. Maak verbinding en probeer het opnieuw.
categories-error-too-many = Een project heeft hoogstens 20 eigen categorieën.
categories-error-full = Dit project heeft de limiet voor categorieën bereikt.
categories-error-name = Geef de categorie een naam.
categories-error-missing = Deze categorie is intussen gewijzigd. Sluit en probeer het opnieuw.
history-category-created = Categorie aangemaakt: { $name }
history-category-edited = Categorie bewerkt: { $name }
history-category-deleted = Categorie verwijderd: { $name }
default-shares-title = Standaardverdeling
default-shares-caption = Standaarddelen bij het toevoegen van een uitgave
default-shares-less = Eén deel minder voor { $name }
default-shares-more = Eén deel meer voor { $name }
default-shares-count =
    { $count ->
        [one] { $count } deel
       *[other] { $count } delen
    }
history-empty = Geen gebeurtenissen
not-found-hint = Deze pagina bestaat niet of is verplaatst.
payers-title-paid-by = Betaald door
payers-title-sender = Afzender
payers-title-received-by = Ontvangen door
gain-rule-notice = Voortaan is wie inkomsten ontvangt de anderen hun deel verschuldigd. De saldi in deze groep zijn veranderd en een verrekende groep kan weer schulden tonen: verreken ze met een overboeking.
gain-rule-notice-dismiss = Begrepen
debtors-title-debtors = Verschuldigd
debtors-title-recipients = Ontvangers
debtors-title-beneficiaries = Begunstigden
debtors-title-for = Voor
debtors-title-recipient = Ontvanger
expense-split-between = verdeeld over { $count }
expense-people =
    { $count ->
        [one] { $count } persoon
       *[other] { $count } personen
    }

### Welcome

welcome-title = Jouw afrekening gaat niemand anders aan.
welcome-subtitle = Deel uitgaven met vrienden.
welcome-note = Gratis. Geen account nodig. Geen advertenties.
welcome-link-title = Eén link, en iedereen doet mee.
welcome-link-body = Niemand hoeft een account aan te maken.
welcome-link-account = Een account? Nooit verplicht. Het dient om je projecten op een ander apparaat terug te vinden, vrienden vanuit de app uit te nodigen en je betaalgegevens te delen.
welcome-demo-project = Weekendje Lyon
welcome-private-title = Niemand kan je rekeningen lezen. Zelfs wij niet.
welcome-private-body = Namen, bedragen, projecten: alles wordt op je apparaat versleuteld. Alleen jij hebt de sleutel.
welcome-private-names = Namen
welcome-private-amounts = Bedragen
welcome-private-projects = Projecten
welcome-scan-title = Maak een foto van de bon.
welcome-scan-body = Bedrag, datum en categorie vullen zich vanzelf in. Alles gebeurt op je telefoon. De foto wordt niet bewaard.
welcome-eu-title = 100 % Europees
welcome-no-ads = Geen advertenties
welcome-no-trackers = Geen trackers
welcome-step = Stap { $current } van { $total }
welcome-next = Volgende
welcome-skip = Overslaan
welcome-start = Aan de slag
welcome-how-it-works = Hoe werkt het precies?

### Help

help-intro = Een veelgestelde vraag? Tik om het antwoord uit te klappen.
help-create-project-q = Hoe maak ik een project aan?
help-create-project-a = Tik op het startscherm onderaan op +. Geef het project een naam, kies de valuta en je kunt beginnen.
help-add-participants-q = Hoe voeg ik deelnemers toe?
help-add-participants-a = Open het project en voeg deelnemers toe via de ledenlijst. Elke deelnemer kan bij een uitgave betalen of iets verschuldigd zijn.
help-share-project-q = Hoe deel ik een project?
help-share-project-a = Deel de URL van het project (die uit je adresbalk). Iedereen met de link kan het project bekijken en bewerken.
help-add-expense-q = Hoe voeg ik een uitgave toe?
help-add-expense-a = Tik binnen een project op +, vul het bedrag in en geef aan wie betaald heeft en tussen wie het wordt verdeeld. Je kunt ook een andere datum dan vandaag kiezen.
help-types-q = Wat is het verschil tussen uitgave, overboeking en inkomsten?
help-types-expense = - een aankoop door één persoon, verdeeld over meerdere.
help-types-transfer = - een terugbetaling van de ene persoon aan de andere, zonder verdeling.
help-types-gain = - ontvangen geld (een terugbetaling, een cadeau) dat van meerdere personen is: wie het ontving, is de anderen hun deel verschuldigd.
help-gain-filter-q = Waar vind ik inkomsten in de filters?
help-gain-filter-a = Inkomsten die jij ontving staan onder ‘Wat ik verschuldigd ben’: je bent de anderen hun deel verschuldigd. Inkomsten waarin je een deel hebt staan onder ‘Mijn betalingen’.
help-past-date-q = Kan ik een uitgave in het verleden dateren?
help-past-date-a = Ja, het datumveld is vrij. Het aanmaakmoment van het item wordt apart bewaard.
help-who-owes-q = Hoe berekent Counted wie wat verschuldigd is?
help-who-owes-a = Counted berekent het nettosaldo van elke deelnemer (wat je voorgeschoten hebt min wat je verschuldigd bent) en stelt dan de kortste reeks overboekingen voor om alles te vereffenen.
help-minimal-transfers-q = Waarom is het aantal voorgestelde overboekingen minimaal?
help-minimal-transfers-a = Het algoritme koppelt eerst saldi die elkaar precies opheffen en werkt de rest daarna af van de grootste schuldeiser naar de grootste schuldenaar. Resultaat: minder overboekingen om alles te vereffenen.
help-import-tricount-q = Hoe importeer ik een project uit Tricount?
help-import-tricount-a = Tik op het startscherm onderaan op ‘+’ en daarna op
help-import-tricount-b = Plak de deellink van de Tricount die je wilt importeren.
help-import-json-q = Hoe importeer ik uitgaven uit een andere app of een spreadsheet?
help-import-json-a = Counted leest een JSON-bestand in zijn importformaat, en een AI-assistent kan er een schrijven op basis van bijna alles. Tik op ‘+’, dan op ‘Project importeren’ en ‘Prompt voor een AI-assistent kopiëren’, of kies een bestand dat je al hebt.
help-encryption-q = Zijn mijn gegevens versleuteld?
help-encryption-a = Ja. Counted combineert twee garanties:
help-encryption-e2ee-term = End-to-end-versleuteling
help-encryption-e2ee-def = - alles tussen jou en de server gaat versleuteld over de lijn.
help-encryption-zero-term = Geen toegang
help-encryption-zero-def = - jij versleutelt de gegevens voordat je ze verstuurt, en de server bewaart alleen versleutelde tekst. Wij kunnen die niet lezen.
help-encryption-see = Zie voor de details het
help-forgot-password-q = Wat gebeurt er als ik mijn wachtwoord vergeet?
help-forgot-password-warning = Niemand kan het voor je terughalen.
help-forgot-password-a = Je wachtwoord beschermt je sleutels en wordt nooit naar ons gestuurd: niemand - wij ook niet - kan je projecten in jouw plaats ontsleutelen. Bewaar het goed, het liefst in een wachtwoordmanager.
help-forgot-password-recovery = Met je herstelsleutel uit Instellingen kies je een nieuw wachtwoord en krijg je alles terug. Zonder herstelsleutel wist een vergeten wachtwoord je voorkeuren, betaalgegevens en vriendcodes.
help-archive-delete-q = Hoe archiveer of verwijder ik een project?
help-archive-delete-a = Open in het project het menu en kies
help-archive-delete-b = om het te verbergen maar te bewaren. Een project wordt pas definitief verwijderd als de laatste deelnemer het verlaat.
help-delete-account-q = Hoe verwijder ik mijn account?
help-delete-account-a = Open de Instellingen en gebruik ‘Mijn account verwijderen’. Dat gebeurt direct en kan niet ongedaan worden gemaakt.
help-contact = Nog een vraag? Schrijf ons op

# Receipt scanning (mobile only)
expense-scan = Bon scannen
scan-in-progress = Bon wordt gelezen…
scan-error-capture = Die foto kon niet worden gemaakt. Probeer het opnieuw, of voer de uitgave handmatig in.
scan-error-unreadable = Niets leesbaars op deze bon. Voer de uitgave handmatig in.
scan-check-amount = Controleer het totaal - het was niet duidelijk afgedrukt.
scan-take-photo = Foto maken
scan-choose-photo = Foto kiezen

update-required-title = Update vereist
update-required-body = Deze versie van Counted is te oud om met de server te communiceren. Werk hem bij om de app te blijven gebruiken.
update-required-button = Bijwerken

### Common (aanvullingen)

confirm = Bevestigen
copy = Kopiëren
field-date = Datum
date-today = Vandaag
date-yesterday = Gisteren

### Errors (vrienden)

error-identity-taken = Een ander account heeft deze deelnemer al geclaimd.
error-self-friend-request = Je kunt jezelf niet als vriend toevoegen.
error-not-a-friend = Je kunt alleen mensen uit je vriendenlijst uitnodigen.
error-friend-has-no-key = Deze vriend heeft de nieuwste versie van de app nog niet geopend. Vraag hem of haar om één keer in te loggen en probeer het dan opnieuw.
error-friend-request-not-found = Dit vriendschapsverzoek bestaat niet meer.
error-invitation-not-found = Deze uitnodiging bestaat niet meer.
error-too-many-friend-requests = Te veel vriendschapsverzoeken voor nu. Probeer het morgen opnieuw.
error-too-many-invitations = Te veel openstaande uitnodigingen.
error-invalid-kdf-salt = De versleutelingsinstellingen zijn niet geldig. Werk de app bij en probeer het opnieuw.
error-mixed-project-batch = Deze deelnemers zitten niet allemaal in hetzelfde project.
error-invalid-payload = Deze versie van de app stuurde gegevens die de server niet accepteert. Werk hem bij en probeer het opnieuw.
error-invalid-public-key = Je versleutelingssleutel is niet geldig. Werk de app bij en probeer het opnieuw.
error-display-name-stale = Je naam is op een ander apparaat gewijzigd. Probeer het opnieuw.
error-payment-methods-stale = Je betaalgegevens zijn op een ander apparaat gewijzigd. Laad opnieuw en probeer het opnieuw.

### Payment methods (delen)

payment-method-copy = { $name } kopiëren
payment-method-copied = Gekopieerd.
payment-method-copy-failed = Kopiëren mislukt - selecteer de tekst en kopieer hem met de hand.

### Expenses (valuta, bedrag)

expense-category-auto = Auto · { $emoji }
emoji-picker-label = Emoji
emoji-none = Geen emoji
expense-currency = Valuta van het bedrag
amount-op-add = Plus
amount-op-subtract = Min
amount-op-multiply = Keer
amount-op-divide = Gedeeld door
amount-op-equals = Is gelijk aan
amount-op-done = Klaar
expense-rate = Wisselkoers (optioneel)
expense-rate-hint = Laat leeg om de koers van de Europese Commissie (InforEuro) voor { $month } te gebruiken: 1 { $from } = { $rate } { $to }.
expense-rate-invalid = Voer een wisselkoers groter dan 0 in.
expense-rate-unavailable = Geen automatische koers beschikbaar - voer er zelf een in.
expenses-show-more = Meer tonen ({ $count } resterend)
expense-converted-from = { $amount } { $from } betaald · 1 { $from } = { $rate } { $to }
project-currency = Valuta
project-currency-locked = De valuta wordt vastgelegd bij het aanmaken van het project.
currency-search = Valuta zoeken
project-gone-title = Dit project bestaat niet meer
participants-by-shares = Op aandelen
split-amounts = Bedragen

### Reimbursements

reimbursements-empty-title = Alles is vereffend!
reimbursement-record = Vereffenen
settlement-recorded = Vereffening opgeslagen.
reimbursement-pay-with = Betalen
reimbursement-pay-shared-by-title = Gedeeld door { $name }
reimbursement-pay-check-recipient = Controleer de naam van de ontvanger die je app toont voordat je verstuurt.
reimbursement-pay-title = { $name } betalen
reimbursements-mine-title = Jij bent schuldig
reimbursements-others-title = Andere terugbetalingen

### Identity

identity-claimed = Gekoppeld aan een account
identity-claimed-by = Account van { $name }
identity-taken-repick = Een ander account heeft de deelnemer geclaimd die jij gebruikte. Kies een andere.
participant-gone-repick = De deelnemer die jij gebruikte is uit dit project verwijderd. Kies een andere.

### Edit project

edit-project-title = Project bewerken
edit-project-new-badge = nieuw

### Charts (aanvullingen)

charts-project = Project
charts-all-projects = Alle projecten
charts-date-from = Van
charts-date-to = Tot
charts-total = Totaal
charts-tab-people = Personen
charts-tab-projects = Projecten
charts-scope = Wiens uitgaven
charts-scope-group = Groep
charts-scope-me = Ik
charts-currency = Valuta
charts-my-share = Mijn deel
charts-share-of-total = { $pct }% van { $total }
charts-i-paid = Ik betaalde
charts-paid-more = { $amount } meer dan mijn deel
charts-paid-less = { $amount } minder dan mijn deel
charts-paid-even = Precies mijn deel
charts-part-title = Jouw deel per categorie
charts-part-desc = Grijs is wat de groep uitgaf, kleur is wat jij verbruikte.
charts-breakdown-title = Verdeling per categorie
charts-breakdown-desc = Tik op een segment of rij om de uitgaven te zien.
charts-of-total = { $amount } van { $total }
charts-show-all = Alles tonen ({ $count })
charts-show-less = Minder tonen
charts-spend-title = Uitgaven door de tijd
charts-group-by = Groeperen per
bucket-day = Dag
bucket-week = Week
bucket-month = Maand
charts-avg = gem.
charts-cat-title-day = { $category }, dag per dag
charts-cat-title-week = { $category }, week per week
charts-cat-title-month = { $category }, maand per maand
charts-cat-desc = Kies een categorie om die door de tijd te volgen.
charts-running-title = Lopend totaal
charts-running-desc = Sinds { $date }.
charts-avg-per-day = { $amount } / dag gemiddeld
charts-avg-per-week = { $amount } / week gemiddeld
charts-avg-per-month = { $amount } / maand gemiddeld
charts-people-title = Wie de groep droeg
charts-people-desc = Wat ieder betaalde, naast wat hij of zij verbruikte.
charts-paid = Betaald
charts-fair-share = Eerlijk deel
charts-you = (jij)
charts-net-more = betaalde meer
charts-net-less = betaalde minder
charts-balance-title = Jouw saldo door de tijd
charts-balance-desc = Boven de lijn is de groep jou iets schuldig. Eronder ben jij de groep iets schuldig.
charts-owed = Jij krijgt
charts-owe = Jij bent schuldig
charts-projects-title = Jouw deel, per project
charts-projects-desc = Totalen blijven per valuta.
history-by = Door { $name }

### Notifications

notifications-label = Meldingen
notifications-title = Meldingen
notifications-empty = Niets nieuws
notifications-reminder = Je bent { $amount } verschuldigd in { $project }

### Friends

friends-title = Vrienden
friends-signedout-title = Nodig je vrienden uit zonder link
friends-add-title = Een vriend toevoegen
friends-add-from-project = Als vriend toevoegen
friends-status-friend = Vrienden
friends-status-sent = Verstuurd
friends-request-sent = Verzoek verstuurd
friends-no-account-key = Log opnieuw in om je vrienden op dit apparaat te beheren.
friends-incoming-title = Verzoeken
friends-accept = Accepteren
friends-decline = Weigeren
friends-list-title = Mijn vrienden
friends-remove = Verwijderen
friends-remove-confirm-title = Vriend verwijderen
friends-remove-confirm-message = { $email } staat dan niet meer in je vrienden, en jij niet meer in die van hen. Elk van jullie kan later een nieuw verzoek sturen.
friends-no-key = Nog niet klaar
friends-key-mismatch = De server stuurde voor je account een publieke sleutel die niet bij je privésleutel past. Je veiligheidscode is verborgen en uitnodigingen staan uit op dit apparaat: misschien knoeit iemand met de server.
keypair-mismatch = De sleutels die de server voor je account stuurde, komen niet overeen met die op dit apparaat. Uitnodigingen en sleutelwissels staan hier uit tot ze overeenkomen: misschien knoeit iemand met de server.
friends-outgoing-title = Verstuurd
friends-notify = Laten weten via een bericht
friends-notify-message = Ik stap over op Counted voor onze gedeelde uitgaven. Gratis aanmelden op https://counted.fr met het adres { $email }: mijn vriendschapsverzoek staat daar klaar.
friends-notify-copied = Bericht gekopieerd
friends-notify-copy-failed = Kan het bericht niet kopiëren
guests-hint-later = Later
invite-friends-title = Vrienden uitnodigen
invite-friends-hint = De projectsleutel wordt op dit apparaat voor elke vriend versleuteld. De server ziet hem nooit.
invite-friends-empty = Nog geen vrienden om uit te nodigen.
invite-friends-button = Uitnodigen
invite-sent = { $count ->
    [one] Uitnodiging verstuurd
   *[other] { $count } uitnodigingen verstuurd
}
invitation-badge = Uitnodiging
invitation-to = Deelnemen aan “{ $name }”
invitation-to-unnamed = Deelnemen aan een project
invitation-unreadable = Deze uitnodiging kan niet op dit apparaat worden geopend
invitation-from = Van { $email }
invitation-accept = Deelnemen
invitation-decline = Weigeren

# Participants in the create and edit modals, and the "who are you?" picker - see
# docs/plans/friends.md §11.
participants-you-badge = Jij
participants-others = Andere deelnemers
participants-removed = Verwijderd
participant-restore = Herstellen
participants-duplicate = “{ $name }” staat al in de lijst.
participants-input-label = Een vriend toevoegen of een naam typen
participants-input-placeholder = Vriend of een naam
participants-suggest-friend = Vriend · doet mee als “{ $name }”, krijgt een uitnodiging
participants-suggest-not-ready = Vriend · nog niet klaar
participants-suggest-guest = “{ $text }” toevoegen
participants-suggest-guest-sub = Gast
participants-friends = Je vrienden
participants-all-friends = Alle vrienden
participants-invite-badge = Uitnodigen
participants-guest-badge = Gast
participants-rename = { $name } hernoemen
participants-remove = { $name } verwijderen
participants-rename-label = Nieuwe naam
participants-rename-save = Naam opslaan
participants-rename-hint = De naam die iedereen in dit project ziet. De uitnodiging gaat nog steeds naar { $email }.
participants-invited-badge = Uitgenodigd
participants-invited-sub = { $email } · nog niet geaccepteerd
participants-invited-pending = Uitnodiging nog niet geaccepteerd
participants-unlinked = Niet gekoppeld aan een account
add-project-create-invite = Aanmaken en { $count } uitnodigen
edit-project-save-invite = Opslaan en { $count } uitnodigen
edit-project-you-are = In dit project ben je { $name }
edit-project-no-identity = Je hebt nog niet gekozen wie je bent
edit-project-switch = Wisselen
edit-project-choose = Kiezen
invite-failed = Deze uitnodigingen konden niet worden verstuurd: { $emails }
invite-waiting = Deze vrienden moeten Counted één keer openen voordat ze kunnen worden uitgenodigd: { $emails }
key-offer-title = { $name } openen?
key-offer-body = Je hebt een nieuwe toegang tot dit project ontvangen. Accepteer die als hij van iemand komt die je kent.
key-offer-use = Openen
invite-again = Opnieuw uitnodigen
friend-picker-title = Vrienden toevoegen
user-selection-invited-hint = { $email } heeft je uitgenodigd voor “{ $project }”.
user-selection-suggested = Voorgesteld
user-selection-suggested-sub = { $email } heeft je onder deze naam toegevoegd
user-selection-confirm-as = Ik ben { $name }
user-selection-missing = Staat je naam er niet bij? Vraag een deelnemer om je toe te voegen in de projectinstellingen.

## Terugkerende uitgaven

repeat-label = Herhalen
repeat-none = Herhaalt niet
repeat-weekly = Elke week
repeat-biweekly = Elke 2 weken
repeat-monthly = Elke maand
repeat-quarterly = Elke 3 maanden
repeat-yearly = Elk jaar
repeat-every-weeks = Elke { $count } weken
repeat-every-months = Elke { $count } maanden
repeat-every-years = Elke { $count } jaar
repeat-custom = Aangepast…
repeat-every = Elke
repeat-unit-weeks = weken
repeat-unit-months = maanden
repeat-unit-years = jaar
repeat-on-weekday = op { $weekday }
repeat-on-day = op dag { $day }
repeat-on-day-month = op { $day } { $month }
repeat-month-end = In kortere maanden valt hij op de laatste dag.
repeat-ends = Eindigt
repeat-ends-never = Nooit
repeat-ends-on = Op een datum
repeat-ends-after = Na
repeat-fewer = Minder
repeat-more = Meer
repeat-last-on = laatste op { $date }
repeat-variable = Bedrag verandert elke keer
repeat-variable-hint = Elke wordt toegevoegd met het laatste bedrag en gemarkeerd als ‘te bevestigen’.
repeat-done = Klaar
repeat-no-end = Geen einde
repeat-until = Tot { $date }
repeat-occurrences = Aantal keer: { $count }
repeat-offline = Vereist een verbinding. De uitgave zelf kan wel worden toegevoegd.
repeat-foreign = Herhaalt als { $amount } { $currency }, eenmalig omgerekend tegen de koers van vandaag. Je krijgt een waarschuwing als de koers meer dan 5% verandert.
repeat-backfill = Begint in het verleden. Nu toegevoegde uitgaven: { $count }.
add-and-repeat = Toevoegen en herhalen
weekday-1 = maandag
weekday-2 = dinsdag
weekday-3 = woensdag
weekday-4 = donderdag
weekday-5 = vrijdag
weekday-6 = zaterdag
weekday-7 = zondag
recurring-title = Terugkerende uitgaven
recurring-strip = Terugkerende uitgaven: { $count }
recurring-next = Volgende: { $name }, { $date }
recurring-to-confirm = Te bevestigen: { $count }
recurring-per-month = Per maand, ong.
recurring-your-share = Jouw deel
recurring-active = Actief
recurring-paused = Gepauzeerd
recurring-finished = Afgelopen
recurring-paid-by = betaald door { $name }
recurring-next-on = Volgende op { $date }
recurring-progress = { $done } van { $total }
recurring-rate-badge = Koers { $percent }% veranderd
recurring-empty = Er herhaalt nog niets. Kies ‘Herhalen’ bij het toevoegen van een uitgave: huur, abonnementen, rekeningen.
recurring-next-ones = Volgende
recurring-added-so-far = Tot nu toe toegevoegd
recurring-set-up-by = Ingesteld door
recurring-pause = Pauzeren
recurring-resume = Hervatten
recurring-stop = Stoppen met herhalen
recurring-stop-title = ‘{ $name }’ stoppen?
recurring-stop-message = Hij herhaalt niet meer. Al toegevoegde uitgaven blijven.
recurring-resume-title = ‘{ $name }’ hervatten?
recurring-resume-message = Volgende op { $date }. Data die tijdens de pauze zijn gemist, worden niet toegevoegd.
recurring-edit-title = Terugkerende uitgave bewerken
recurring-edit-banner = Wijzigingen gelden vanaf { $date }. Al toegevoegde uitgaven blijven zoals ze zijn.
recurring-next-on-label = Volgende op
recurring-next-too-early = De volgende datum moet na de laatst toegevoegde uitgave liggen.
recurring-use-stop = Gebruik ‘Stoppen met herhalen’ op de terugkerende uitgave om hem te beëindigen.
recurring-drift = De koers van { $currency } is sinds het instellen { $percent }% veranderd. Elke wordt nog toegevoegd als { $amount } { $project_currency } (1 { $currency } = { $rate }). Tegen de koers van vandaag zou het { $today_amount } { $project_currency } zijn.
recurring-use-rate = Koers van vandaag gebruiken
recurring-keep = { $amount } { $currency } behouden
recurring-added = Terugkerende uitgaven toegevoegd: { $count }
recurring-blocks-removal = { $name } kan nog niet worden verwijderd: onderdeel van { $rules }. Haal { $name } daar uit of stop ze, en sla dan opnieuw op.
history-recurring-added = Automatisch toegevoegd: { $name } ({ $date })
history-recurring-created = Terugkerende uitgave ingesteld: { $name }
history-recurring-edited = Terugkerende uitgave bewerkt: { $name }
history-recurring-paused = Terugkerende uitgave gepauzeerd: { $name }
history-recurring-resumed = Terugkerende uitgave hervat: { $name }
history-recurring-stopped = Terugkerende uitgave gestopt: { $name }
occurrence-recurring = Terugkerende uitgave
occurrence-auto = Automatisch toegevoegd door een terugkerende uitgave.
occurrence-auto-next = Automatisch toegevoegd door een terugkerende uitgave. Volgende op { $date }.
occurrence-auto-stopped = Automatisch toegevoegd door een terugkerende uitgave die inmiddels gestopt is.
occurrence-manage = Beheren
estimate-badge = Te bevestigen
planned-badge = Gepland
catch-up-add = Vul { $day } aan
evening-reminder-offer = Een herinnering om { $time }?
evening-reminder-no = Nee, bedankt
evening-reminder-yes = Ja
evening-reminder-title = Avondherinnering
evening-reminder-time = Tijd van herinnering
evening-reminder-text = Iets uitgegeven vandaag?
category-parts-title = Meerdere categorieën
category-parts-single = Slechts één
category-parts-add = Categorie
category-parts-too-much = De categorieën zijn samen gelijk aan of hoger dan het hele bedrag.
category-parts-row = { $category } · { $count } categorieën
wallets-title = Kaarten en rekeningen
wallets-unspecified = Niet opgegeven
wallets-groups = Groepen
wallets-error-too-many = Hoogstens acht: archiveer er eerst een.
wallet-sheet-title = Kaart of rekening
wallet-deferred = Uitgestelde afschrijving
wallet-debit-day = Afschrijving op
wallet-debit-on = Afschrijving op { $day } { $month }
wallet-paid-with = Betaald met
wallet-archive = Archiveren
wallets-offline = Kaarten en rekeningen beheren kan alleen online. Maak verbinding en probeer het opnieuw.
wallets-error-name = Geef het een naam.
wallets-error-missing = Dit is intussen gewijzigd. Sluit en probeer het opnieuw.
history-wallet-added = Kaart of rekening toegevoegd: { $name }
history-wallet-edited = Kaart of rekening bewerkt: { $name }
history-wallet-archived = Kaart of rekening gearchiveerd: { $name }
expense-pending = In afwachting
estimate-title = Bedrag te bevestigen.
estimate-body = Toegevoegd met het vorige bedrag. Vul het echte bedrag in zodra je het weet.
estimate-confirm = Bedrag bevestigen
apply-to = Toepassen op
apply-this-only = Alleen deze uitgave
apply-and-next = Deze en de volgende
apply-and-next-hint = De terugkerende uitgave verandert vanaf { $date }
apply-rule-failed = De uitgave is opgeslagen, maar de terugkerende uitgave is niet gewijzigd.
occurrence-delete-message = ‘{ $name }’ van { $date } wordt definitief verwijderd. Hij blijft herhalen en deze datum komt niet terug.
occurrence-delete-one = Alleen deze verwijderen
occurrence-delete-stop = Verwijderen en stoppen met herhalen
error-recurring-clock = De klok van dit apparaat loopt voor. Controleer datum en tijd.
error-recurring-not-found = Deze terugkerende uitgave bestaat niet meer.
error-recurring-stale = Iemand heeft deze terugkerende uitgave intussen gewijzigd. Hij is opnieuw geladen: controleer hem en sla opnieuw op.
error-too-many-recurring = Dit project heeft al 50 terugkerende uitgaven. Stop er een die je niet meer nodig hebt om een nieuwe toe te voegen.
error-user-in-recurring = Deze deelnemer maakt deel uit van een terugkerende uitgave. Haal de deelnemer daar eerst uit of stop de uitgave.

home-owed-to-you = Jij krijgt nog
home-you-owe = Jij moet nog
home-details-show = Details tonen
home-details-hide = Details verbergen
home-all-settled = Alles verrekend
home-pay = Betalen
home-remind = Herinneren
home-remind-message = Kleine herinnering: er staan nog terugbetalingen open in { $project }.
home-remind-sent = Herinnering verzonden
home-row-owed = jij krijgt nog
home-row-owe = jij moet nog
home-row-settled = Verrekend
home-row-quits = Jij staat quitte
home-row-pending =
    { $count ->
        [one] { $count } terugbetaling open
       *[other] { $count } terugbetalingen open
    }
home-totals-partial = Zonder projecten zonder wisselkoers
error-account-key-changed = De sleutel van je account is op een ander apparaat gewijzigd. Log opnieuw in om verder te gaan.
settings-security = Beveiliging
settings-change-password-hint = Je projecten en gegevens blijven zoals ze zijn. Je andere apparaten worden uitgelogd.
change-password-title = Wijzig je wachtwoord
change-password-current = Huidig wachtwoord
change-password-new = Nieuw wachtwoord
change-password-confirm = Bevestig het nieuwe wachtwoord
change-password-mismatch = De twee nieuwe wachtwoorden komen niet overeen.
change-password-submit = Wachtwoord wijzigen
change-password-submitting = Bezig met wijzigen…
change-password-done = Wachtwoord gewijzigd. Je andere apparaten zijn uitgelogd.
error-rotation-incomplete = Je account is intussen gewijzigd. Probeer het opnieuw.
error-key-lifecycle-unavailable = Nog niet beschikbaar: eerst heeft iedereen de nieuwste versie van de app nodig.
compromised-title = Wachtwoord en sleutels wijzigen
compromised-body = Je wachtwoord en de sleutels van je account worden vervangen, en alle andere apparaten worden uitgelogd. Je vrienden zien je veiligheidscode veranderen: vergelijk hem opnieuw met hen.
compromised-switch = Mijn wachtwoord is mogelijk gecompromitteerd
compromised-switch-hint = Vervangt ook de sleutels van je account.
compromised-recovery-note = Je krijgt een nieuwe herstelsleutel.
compromised-submit = Wachtwoord en sleutels vervangen
compromised-done = Wachtwoord en accountsleutels vervangen. Vraag je vrienden je nieuwe veiligheidscode te vergelijken.
friends-code-matches = De code klopt
friends-code-trusted = Code bevestigd.
settings-recovery-key = Herstelsleutel
settings-recovery-key-pending = Een nieuwe sleutel vervangt hem op { $when }. Was jij dit niet? Annuleer met je huidige sleutel.
settings-recovery-key-pending-new = Je nieuwe sleutel geldt vanaf { $when }.
recovery-key-cancel-replacement = Nieuwe sleutel annuleren
recovery-key-title = Je herstelsleutel
recovery-key-body = Schrijf hem op of bewaar hem waar alleen jij bij kunt. Counted kan hem niet opnieuw tonen of voor je terughalen.
recovery-key-copy = Kopiëren
recovery-key-copied = Gekopieerd
recovery-key-save = Opslaan als bestand
recovery-key-print = Afdrukken
recovery-key-next = Doorgaan
recovery-key-confirm-last = Typ de laatste 4 tekens van de sleutel om te controleren of je hem goed hebt gekopieerd.
recovery-key-confirm-mismatch = De tekens kloppen niet. Controleer ze en probeer het opnieuw.
recovery-key-password-body = Voer je wachtwoord in om de sleutel aan je account toe te voegen.
recovery-key-submit = Sleutel opslaan
recovery-key-done = Herstelsleutel opgeslagen.
recovery-key-replacement-done = Nieuwe sleutel opgeslagen. Hij vervangt de huidige over 72 uur; tot dan werkt de huidige nog.
recovery-key-field = Herstelsleutel
recovery-key-file-intro = Counted-herstelsleutel
recovery-key-cancel-done = De nieuwe sleutel is geannuleerd.
recovery-check-body = Typ of plak je herstelsleutel één keer.
recovery-check-open-file = Bestand openen
recovery-check-done = Klaar
compromised-new-key = Bewaar nu je nieuwe herstelsleutel: hij vervangt de oude.
pending-reset-title = Opnieuw instellen aangevraagd
pending-reset-body = Dit gaat in op { $when }. Was jij dit niet? Annuleer met je wachtwoord.
pending-reset-cancel = Opnieuw instellen annuleren
pending-reset-cancelled = Het opnieuw instellen is geannuleerd.
undelivered-notice-title = Beveiligingsmail niet verzonden
undelivered-password-changed = Je wachtwoord is gewijzigd
undelivered-recovery-key-set = Herstelsleutel aangemaakt
undelivered-recovery-key-replacement = Nieuwe herstelsleutel aangevraagd
undelivered-reset-requested = Herinstelling van je account aangevraagd
undelivered-reset-cancelled = Herinstelling geannuleerd
undelivered-account-recovered = Account hersteld
undelivered-reset-undone = Herinstelling ongedaan gemaakt
undelivered-account-disabled = Account uitgeschakeld
login-forgot = Wachtwoord vergeten?
forgot-title = Wachtwoord vergeten
forgot-body = Voer je e-mailadres in. Als er een account bij hoort, sturen we een link om een nieuw wachtwoord te kiezen.
forgot-submit = Link versturen
forgot-sent = Als dit adres een account heeft, is er een link onderweg. Die verloopt over 24 uur.
reset-title = Je account terugkrijgen
reset-with-key-body = Voer je herstelsleutel en een nieuw wachtwoord in: alles komt terug zoals het was.
reset-submit-key = Mijn account herstellen
reset-no-key = Ik heb mijn herstelsleutel niet
reset-without-key-title = Opnieuw instellen zonder herstelsleutel
reset-without-key-body = Je account begint over 72 uur opnieuw met een nieuw wachtwoord. Je projecten komen terug van je apparaten en deellinks; je voorkeuren, betaalgegevens en vriendcodes niet. Tot dan werkt je huidige wachtwoord nog en kun je er de reset mee annuleren.
reset-name = Je naam
reset-submit-request = Mijn account opnieuw instellen
reset-requested = Klaar. Je nieuwe wachtwoord werkt vanaf { $when }. Tot dan werkt je huidige wachtwoord nog en kan het dit annuleren.
reset-pending-already = Er staat al een herinstelling klaar tot { $when }. Een nieuw verzoek start de 72 uur opnieuw.
recovered-done = Je account is terug. Je andere apparaten zijn uitgelogd.
session-ended = Je bent uitgelogd. Log opnieuw in: je projecten staan er nog.
login-reset-undoable = Dit wachtwoord is de afgelopen 30 dagen vervangen door een herinstelling. Heb je daar niet om gevraagd, maak het dan ongedaan: je account komt terug zoals het was.
login-undo-reset = Herinstelling ongedaan maken
reset-undone = De herinstelling is ongedaan gemaakt. Je account is weer zoals het was.
error-reset-pending = Dit nieuwe wachtwoord werkt zodra de herinstelling ingaat, 72 uur na het verzoek.
error-reset-blocks-key-change = Het opnieuw instellen van dit account staat klaar. Deze wijziging werkt weer zodra het ingaat of geannuleerd is.
error-account-disabled = Dit account is kort na een herinstelling verwijderd en wacht op wissing. Het vorige wachtwoord kan de herinstelling nog ongedaan maken.
error-deletion-held = Een reset of sleutelwijziging staat in de wacht. Om nu te verwijderen, voer je de herstelsleutel in die je eerder had.
error-recovery-key-invalid = Deze herstelsleutel opent dit account niet.
error-recovery-key-held = Deze nieuwe sleutel is nog niet actief.
error-project-key-required = Dit project heeft zijn sleutel nodig. Open het opnieuw via de deellink.
names-or = { $first } of { $last }
participants-admin-badge = Beheerder
edit-project-succession = Als de laatste beheerder het project verlaat, wordt het lid met een account dat het langst in het project zit beheerder.
member-sheet-account = Lid met een account
member-actions = Acties voor { $name }
member-make-admin = Beheerder maken
member-make-admin-hint = Kan dan de projectsleutel wijzigen en iemand verwijderen.
member-made-admin = { $name } is nu beheerder.
group-security = Projectbeveiliging
group-security-admin = Projectbeveiliging · je bent beheerder
group-rotate = Projectsleutel wijzigen
group-rotate-hint = Als de projectlink is uitgelekt: wie de oude link heeft, verliest de toegang tot het project.
group-remove = Iemand uit het project verwijderen
group-remove-hint = Neemt de toegang af en wijzigt tegelijk de sleutel.
group-admins-only = Alleen voor beheerders.
group-admins-only-account = Alleen voor beheerders, die een account hebben.
group-ask-admin = Vraag het { $names }, beheerder van het project.
group-ask-admins = Vraag het { $names }, de beheerders van het project.
group-ask-an-admin = Vraag het een beheerder van het project.
group-with-account = Met een account
group-free = Gratis
group-sign-in-hint = Een beheerder van het project, { $names }, kan je daarna de rol geven.
group-sign-in-hint-any = Een beheerder van het project kan je daarna de rol geven.
group-no-admin = Dit project heeft geen beheerder, dus de sleutel kan niet veranderen.
group-hide = Iemand verbergen
group-hide-hint = Verbergt diegene in de lijsten zonder de toegang af te nemen: de link en de sleutel blijven geldig.
group-recreate-hint = Dit project heeft geen beheerder. Maak een nieuw project om iemand te verwijderen.
group-recreate = Nieuw project maken
group-no-admin-yet = Dit project heeft nog geen beheerder.
group-creator-hint = Alleen jij kunt beheerder van dit project worden, door een account aan te maken.
group-creator-elsewhere-hint = Alleen de persoon die het project heeft gemaakt, kan de beheerder worden, door een account aan te maken. Maak anders een nieuw project om iemand te verwijderen.
member-revoke-admin = Beheerdersrol afnemen
member-revoke-admin-hint = Kan de projectsleutel dan niet meer wijzigen en niemand meer verwijderen.
member-revoked-admin = { $name } is geen beheerder meer.
member-step-down = Geen beheerder meer zijn
member-step-down-hint = Je kunt de projectsleutel dan niet meer wijzigen en niemand meer verwijderen.
member-stepped-down = Je bent geen beheerder meer.
member-remove = Uit het project verwijderen
member-remove-hint = Wijzigt de projectsleutel: { $name } kan niets nieuws meer lezen.
member-hide = Verbergen in de lijsten
error-user-not-admin = Dit lid is geen beheerder.
error-creator-proof-invalid = Dit apparaat heeft dit project niet gemaakt.
error-project-has-admin = Dit project heeft al een beheerder.
error-stale-rev = Dit is intussen op een ander apparaat gewijzigd. Probeer het opnieuw.
error-rev-required = Om deze wijziging op te slaan heb je een nieuwere versie van de app nodig. Werk de app bij.
participants-reloaded = Iemand heeft de deelnemers intussen gewijzigd. Ze zijn opnieuw geladen: controleer ze en sla opnieuw op.
participants-reload-unreadable = Sommige deelnemers kunnen op dit apparaat niet worden gelezen, dus de wijzigingen aan de deelnemers zijn niet opgeslagen. Open het project opnieuw.
error-not-project-admin = Alleen de beheerders van het project kunnen dit.
error-user-not-claimed = Deze deelnemer heeft geen account en kan dus geen beheerder zijn.
error-project-key-rotated = De projectsleutel is gewijzigd. Vraag een lid om de nieuwe link.
error-project-rotating = De projectsleutel wordt gewijzigd. Probeer het zo opnieuw.
error-rotation-expired = Deze sleutelwijziging duurde te lang en is geannuleerd. Begin opnieuw.
error-rotation-rows-changed = Het project is tijdens de sleutelwijziging veranderd. Begin opnieuw.
project-rotated-title = Je hebt geen toegang meer tot dit project
project-rotated-body = De sleutel van dit project is door de beheerder gewijzigd. Vraag de beheerder om de nieuwe link.
store-locked-title = Je opgeslagen gegevens zijn vergrendeld
store-locked-body = Counted kon de gegevens op deze telefoon niet openen. Ontgrendel je telefoon en probeer het opnieuw.
store-lost-title = Deze telefoon is de sleutel van zijn gegevens kwijt
store-lost-body = Counted kan de gegevens op deze telefoon niet meer openen. Zet hem terug om opnieuw te beginnen: projecten die in je account staan, komen terug als je inlogt.
store-retry = Opnieuw proberen
store-reset = Deze telefoon terugzetten
store-reset-warning = Projecten die niet in een account staan, ben je voorgoed kwijt.
store-reset-confirm = Terugzetten en ze kwijtraken
store-memory-title = Deze telefoon kan je gegevens niet beschermen
store-memory-body = Counted bewaart er niets op. Log in telkens als je de app opent, dan staan je projecten er.
set-aside-title = Ontbrekende projecten gevonden: { $count }
set-aside-delete-title = Deze projecten verwijderen?
set-aside-delete-message = Dit apparaat raakt ze voorgoed kwijt.
project-rotated-open-link = Een link openen
rotation-remove-title = { $name } uit het project verwijderen?
rotation-rotate-title = Projectsleutel wijzigen?
rotation-remove-body = Een lid verwijderen betekent een nieuwe sleutel maken. De nieuwe link moet je delen met de mensen zonder account.
rotation-rotate-body = Wie de oude link heeft, verliest de toegang tot het project. De nieuwe link moet je delen met de mensen zonder account.
rotation-boxed =
    { $count ->
        [0] Geen ander lid krijgt de sleutel automatisch
        [one] { $count } lid krijgt de sleutel automatisch
       *[other] { $count } leden krijgen de sleutel automatisch
    }
rotation-by-link-title = Mensen naar wie je de nieuwe link moet sturen
rotation-by-link-hint = Deze mensen hebben geen account. Je stuurt ze de link meteen daarna.
rotation-names-and = { $first } en { $last }
rotation-names-and-others =
    { $names } en { $count ->
        [one] { $count } ander
       *[other] { $count } anderen
    }
rotation-confirm-remove = Verwijderen en sleutel wijzigen
rotation-confirm-rotate = Sleutel wijzigen
claims-reset = Wie-is-wie resetten
claims-reset-title = Wie-is-wie resetten?
claims-reset-body = Elk lid bevestigt opnieuw zijn deelnemer.
claims-reset-first = Reset eerst wie-is-wie
claims-unsynced = Wachten op een synchronisatie
claims-readable = Wie-is-wie is weer leesbaar
rotation-sealed =
    { $count ->
        [one] { $shown } item opnieuw versleuteld
       *[other] { $shown } items opnieuw versleuteld
    }
rotation-done-title = Nieuwe sleutel actief
rotation-done-removed = { $name } hoort niet meer bij het project.
rotation-done-rotated = De projectsleutel is gewijzigd.
rotation-done-boxed =
    { $count ->
        [0] Geen ander lid heeft de sleutel automatisch gekregen.
        [one] { $count } lid heeft de sleutel automatisch gekregen.
       *[other] { $count } leden hebben de sleutel automatisch gekregen.
    }
rotation-new-link =
    { $count ->
        [0] Nieuwe projectlink
        [one] Nieuwe link om te sturen · { $count } persoon zonder account
       *[other] Nieuwe link om te sturen · { $count } mensen zonder account
    }
rotation-link-renewed = De link is vernieuwd.
security-securing = Beveiligen…
login-securing-finish = Maak het af op het apparaat dat je gebruikte.
login-securing-recovery = Herstelsleutel gebruiken
login-securing-reset = Wachtwoord resetten
security-recovery-check = Te controleren
fault-title = Serverprobleem
fault-waiting = Wachten
fault-ask-link = Link vragen
fault-replace-keys = Sleutels vervangen
fault-ask-message = Kun je me de link naar ‘{ $name }’ nog eens sturen?
fault-to-redo = Opnieuw doen
fault-redo-remove = { $name } verwijderen
manifest-key-change = Sleutel wordt gewijzigd
manifest-member-check = Wachten op een lid
history-key-changed = Projectsleutel gewijzigd
history-member-removed = { $name } hoort niet meer bij het project
history-claim-converted = Accountkoppeling bijgewerkt: { $name }
project-rotated-row-hint = De sleutel is gewijzigd. Vraag om de nieuwe link.

## Settings and Friends redesign (docs/plans/friends-settings-redesign.md)
settings-group-sharing = Delen
settings-group-help = Hulp en informatie
settings-recovery-key-created = Aangemaakt
settings-recovery-key-missing = Nog aanmaken
settings-recovery-key-replacing = Vervanging gepland
settings-password = Wachtwoord
settings-recovery-key-footnote = Zonder herstelsleutel wist een vergeten wachtwoord je voorkeuren, betaalgegevens en vriendcodes.
erase-device-row = Dit apparaat wissen
erase-device-row-hint = Meldt je af en verwijdert de gegevens die op dit apparaat zijn opgeslagen.
account-delete-hint = Direct en definitief.
settings-open-source = Open source, AGPL-3.0
settings-upsell-short = Zonder account blijven je projecten op dit apparaat. Met een account volgen ze je overal, versleuteld.
settings-locked-group = Met een account
settings-locked-payment-short = Zichtbaar voor wie je geld schuldig is
payment-methods-title = Betaalmethoden
payment-methods-row-hint = Gedeeld met je vrienden
payment-methods-intro = Gedeeld met je vrienden. Versleuteld met je account.
payment-methods-footnote = Een betaalmethode wordt (max. 20) gedeeld met de leden van je projecten in het tabblad Afrekenen.
payment-method-shared-pill = Gedeeld
payment-method-share-groups = Delen in je groepen
payment-method-label-optional = Naam (optioneel)
payment-method-delete-confirm-title = Deze betaalmethode verwijderen?
payment-method-delete-confirm-message = { $name } wordt niet meer getoond in je projecten.
payment-methods-empty-title = Geen betaalmethode
payment-methods-empty-body = Voeg je IBAN of betaalapp toe: wie je geld schuldig is, ziet het.
payment-method-masked = { $kind } eindigend op { $last }
friends-to-check = Te controleren
friends-code-changed-row = Zijn code is gewijzigd
friends-own-code = Jouw veiligheidscode
friends-own-code-hint = Je vrienden zien deze code als ze jouw pagina openen. Is die bij hen dezelfde, dan nodigen ze echt jou uit.
friends-received = Ontvangen
friends-received-on = Ontvangen op { $date }
friends-pending = In afwachting
friends-from-project = Uit een project
friends-accept-label = Verzoek van { $email } accepteren
friends-decline-label = Verzoek van { $email } weigeren
friends-send = Versturen
friends-sent-hint = Nog geen account? Laat het weten: het bericht nodigt die persoon uit zich met dit adres aan te melden.
friends-add-shares = Deze persoon ziet je naam en adres: { $name }, { $email }
friends-shared-projects = Gedeelde projecten
friends-shared-count = { $count ->
    [one] { $count } gedeeld project
   *[other] { $count } gedeelde projecten
}
friends-shared-all = Alles tonen
friends-name-pending = Nog geen naam
settings-name-title = Je naam
name-shared-hint = Je vrienden zien deze naam
name-not-shown = Deze naam kan niet worden getoond. Wijzig hem.
friends-mail-checkbox = Stuur ook een uitnodiging per e-mail
friends-mail-helper = De e-mail is niet end-to-end versleuteld en wordt verwerkt door onze provider. Je adres staat in de verzonden e-mail.
friends-mail-learn-more = Meer weten
friends-sent-mail-hint = Counted stuurt dit adres een e-mail, tenzij het onlangs een uitnodiging kreeg of zich heeft afgemeld.
friends-sent-private-hint = Niets heeft de versleuteling verlaten.
friends-add-another = Nog iemand toevoegen
unsubscribe-title = Uitnodigingsmails
unsubscribe-body = Alle uitnodigingsmails van Counted naar dit adres stoppen? Je vrienden kunnen je nog steeds in de app uitnodigen.
unsubscribe-kept = Om deze keuze te respecteren bewaart Counted een vingerafdruk van het adres, nooit het adres zelf.
unsubscribe-confirm = Stuur me nooit uitnodigingen per e-mail
unsubscribe-done = Klaar. Counted stuurt geen uitnodigingsmails meer naar dit adres.
friends-their-code = Zijn veiligheidscode
friends-code-compare-hint = Lees hem samen. Die vriend moet dezelfde code bovenaan zijn Vrienden-pagina zien.
friends-no-key-hint = Nog niet klaar: de sleutel wordt aangemaakt als die Counted weer opent. Tot dan kun je die vriend niet uitnodigen.
friends-remove-row = Uit mijn vrienden verwijderen
friends-new-code = Nieuwe code
friends-key-changed-hint-short = Controleer deze code samen, buiten deze app. Tot dan zijn uitnodigingen met die vriend geblokkeerd.
friends-kem-changed-title = Zijn sleutel is vervangen
friends-kem-changed-body = Het post-kwantumdeel van zijn sleutel is veranderd, maar zijn code niet. Een account beveiligen verandert beide, dus misschien heeft iemand deze sleutel vervangen. Uitnodigingen met die vriend blijven geblokkeerd.
friends-kem-changed-hint = Je kunt die vriend verwijderen en dan een nieuw verzoek sturen: de sleutel wordt opnieuw vastgelegd.
friends-key-unsigned-body = Zijn sleutels passen niet bij zijn code. Uitnodigingen met die vriend blijven geblokkeerd.
friends-compare-again = Vergelijk opnieuw
friends-verified = Geverifieerd
friends-verified-hint = Bij elke sleutelwijziging vraagt de app je opnieuw te vergelijken.
friends-qr = QR-code
friends-qr-scan = Scan hun QR
friends-qr-match = Codes komen overeen
friends-qr-mark = Markeer als geverifieerd
friends-qr-mismatch = Codes verschillen
friends-qr-none = Geen code gevonden
friends-pending-sheet = Verzoek verstuurd, in afwachting.
friends-withdraw-row = Verzoek annuleren
friends-empty-title = Nog geen vrienden
friends-empty-body = Voeg iemand toe via e-mail en nodig die dan zonder link uit in een project.
friends-requests-empty-title = Geen verzoeken
friends-requests-empty-body = Verzoeken die je ontvangt en verstuurt, verschijnen hier.
friends-code-hidden = Je code is verborgen.
friends-code-hidden-body = Een sleutel die voor je account is geleverd, past niet bij dit apparaat. Uitnodigingen staan hier uit.

### Link preview

share-preview-title = Onze uitgaven op Counted
share-preview-description = Open de link om de uitgaven te zien en wie wat verschuldigd is. Zonder account, versleuteld op je apparaat.

### Currency names

currency-EUR = Euro
currency-AED = Verenigde Arabische Emiraten-dirham
currency-AFN = Afghaanse afghani
currency-ALL = Albanese lek
currency-AMD = Armeense dram
currency-AOA = Angolese kwanza
currency-ARS = Argentijnse peso
currency-AUD = Australische dollar
currency-AWG = Arubaanse gulden
currency-AZN = Azerbeidzjaanse manat
currency-BAM = Bosnische convertibele mark
currency-BBD = Barbadaanse dollar
currency-BDT = Bengalese taka
currency-BHD = Bahreinse dinar
currency-BIF = Burundese frank
currency-BMD = Bermuda-dollar
currency-BND = Bruneise dollar
currency-BOB = Boliviaanse boliviano
currency-BRL = Braziliaanse real
currency-BSD = Bahamaanse dollar
currency-BTN = Bhutaanse ngultrum
currency-BWP = Botswaanse pula
currency-BYN = Belarussische roebel
currency-BZD = Belizaanse dollar
currency-CAD = Canadese dollar
currency-CDF = Congolese frank
currency-CHF = Zwitserse frank
currency-CLP = Chileense peso
currency-CNY = Chinese yuan
currency-COP = Colombiaanse peso
currency-CRC = Costa Ricaanse colon
currency-CUP = Cubaanse peso
currency-CVE = Kaapverdische escudo
currency-CZK = Tsjechische kroon
currency-DJF = Djiboutiaanse frank
currency-DKK = Deense kroon
currency-DOP = Dominicaanse peso
currency-DZD = Algerijnse dinar
currency-EGP = Egyptisch pond
currency-ERN = Eritrese nakfa
currency-ETB = Ethiopische birr
currency-FJD = Fiji-dollar
currency-FKP = Falklandeilands pond
currency-GBP = Britse pond
currency-GEL = Georgische lari
currency-GHS = Ghanese cedi
currency-GIP = Gibraltarees pond
currency-GMD = Gambiaanse dalasi
currency-GNF = Guinese frank
currency-GTQ = Guatemalteekse quetzal
currency-GYD = Guyaanse dollar
currency-HKD = Hongkongse dollar
currency-HNL = Hondurese lempira
currency-HTG = Haïtiaanse gourde
currency-HUF = Hongaarse forint
currency-IDR = Indonesische roepia
currency-ILS = Israëlische nieuwe shekel
currency-INR = Indiase roepie
currency-IQD = Iraakse dinar
currency-IRR = Iraanse rial
currency-ISK = IJslandse kroon
currency-JMD = Jamaicaanse dollar
currency-JOD = Jordaanse dinar
currency-JPY = Japanse yen
currency-KES = Keniaanse shilling
currency-KGS = Kirgizische som
currency-KHR = Cambodjaanse riel
currency-KMF = Comorese frank
currency-KPW = Noord-Koreaanse won
currency-KRW = Zuid-Koreaanse won
currency-KWD = Koeweitse dinar
currency-KYD = Kaaimaneilandse dollar
currency-KZT = Kazachse tenge
currency-LAK = Laotiaanse kip
currency-LBP = Libanees pond
currency-LKR = Sri Lankaanse roepie
currency-LRD = Liberiaanse dollar
currency-LSL = Lesothaanse loti
currency-LYD = Libische dinar
currency-MAD = Marokkaanse dirham
currency-MDL = Moldavische leu
currency-MGA = Malagassische ariary
currency-MKD = Macedonische denar
currency-MMK = Myanmarese kyat
currency-MNT = Mongoolse tugrik
currency-MOP = Macause pataca
currency-MRU = Mauritaanse ouguiya
currency-MUR = Mauritiaanse roepie
currency-MVR = Maldivische rufiyaa
currency-MWK = Malawische kwacha
currency-MXN = Mexicaanse peso
currency-MYR = Maleisische ringgit
currency-MZN = Mozambikaanse metical
currency-NAD = Namibische dollar
currency-NGN = Nigeriaanse naira
currency-NIO = Nicaraguaanse córdoba
currency-NOK = Noorse kroon
currency-NPR = Nepalese roepie
currency-NZD = Nieuw-Zeelandse dollar
currency-OMR = Omaanse rial
currency-PAB = Panamese balboa
currency-PEN = Peruaanse sol
currency-PGK = Papoea-Nieuw-Guinese kina
currency-PHP = Filipijnse peso
currency-PKR = Pakistaanse roepie
currency-PLN = Poolse zloty
currency-PYG = Paraguayaanse guarani
currency-QAR = Qatarese rial
currency-RON = Roemeense leu
currency-RSD = Servische dinar
currency-RUB = Russische roebel
currency-RWF = Rwandese frank
currency-SAR = Saoedi-Arabische riyal
currency-SBD = Salomon-dollar
currency-SCR = Seychelse roepie
currency-SDG = Soedanees pond
currency-SEK = Zweedse kroon
currency-SGD = Singaporese dollar
currency-SHP = Sint-Heleens pond
currency-SLE = Sierra Leoonse leone
currency-SOS = Somalische shilling
currency-SRD = Surinaamse dollar
currency-SSP = Zuid-Soedanees pond
currency-STN = Santomese dobra
currency-SVC = Salvadoraanse colón
currency-SYP = Syrisch pond
currency-SZL = Swazische lilangeni
currency-THB = Thaise baht
currency-TJS = Tadzjiekse somoni
currency-TMT = Turkmeense manat
currency-TND = Tunesische dinar
currency-TOP = Tongaanse paʻanga
currency-TRY = Turkse lira
currency-TTD = Trinidad en Tobago-dollar
currency-TWD = Nieuwe Taiwanese dollar
currency-TZS = Tanzaniaanse shilling
currency-UAH = Oekraïense hryvnia
currency-UGX = Oegandese shilling
currency-USD = Amerikaanse dollar
currency-UYU = Uruguayaanse peso
currency-UZS = Oezbeekse sum
currency-VES = Venezolaanse bolivar
currency-VND = Vietnamese dong
currency-VUV = Vanuatuaanse vatu
currency-WST = Samoaanse tala
currency-XAF = CFA-frank
currency-XCD = Oost-Caribische dollar
currency-XCG = Caribische gulden
currency-XOF = CFA-franc BCEAO
currency-XPF = CFP-frank
currency-YER = Jemenitische rial
currency-ZAR = Zuid-Afrikaanse rand
currency-ZMW = Zambiaanse kwacha
currency-ZWG = Zimbabwe Gold
badges-title = Mijn badges
badges-row-count = { $earned } van { $total }
badges-collection = Mijn verzameling
badges-family-discovery = Ontdekken
badges-family-security = Veiligheid
badges-family-together = Samen
badges-family-personal = Mijn uitgaven
badges-show = Badges tonen
badges-show-hint = De verzameling en de meldingen ‘Badge behaald’
badges-private = Niemand anders ziet deze badges. Ze worden op je apparaat berekend en ontgrendelen niets.
badges-earned-toast = Badge behaald: { $name }.
badges-earned-on = Behaald op { $date }
badges-locked = Nog niet behaald
badge-premier-ticket = Eerste bon
badge-premier-ticket-how = Scan een bon om een uitgave in te vullen.
badge-touriste = Toerist
badge-touriste-how = Voeg een uitgave toe in een andere valuta dan die van het project, bijvoorbeeld in Mijn uitgaven.
badge-recurrent = Terugkerend
badge-recurrent-how = Maak een terugkerende uitgave.
badge-demenagement = Verhuizing
badge-demenagement-how = Importeer een project uit Tricount.
badge-archiviste = Archief
badge-archiviste-how = Exporteer een project als CSV of JSON.
badge-hors-ligne = Offline
badge-hors-ligne-how = Wijzig een project zonder verbinding: de wijziging wordt verstuurd zodra je weer online bent.
badge-sur-mesure = Op maat
badge-sur-mesure-how = Maak een eigen categorie.
badge-cle-de-secours = Reservesleutel
badge-cle-de-secours-how = Bewaar je herstelsleutel: daarmee krijg je je projecten terug als je je wachtwoord vergeet.
badge-code-verifie = Code gecontroleerd
badge-code-verifie-how = Bevestig de beveiligingscode van een vriend na een sleutelwissel.
badge-cle-changee = Sleutel vervangen
badge-cle-changee-how = Vervang de eerste sleutel van een project.
badge-a-plusieurs = In gezelschap
badge-a-plusieurs-how = Iemand sluit zich met een eigen account aan bij een van je projecten.
badge-premier-ami = Eerste vriendschap
badge-premier-ami-how = Voeg iemand toe als vriend.
badge-coordonnees-partagees = Gegevens gedeeld
badge-coordonnees-partagees-how = Deel een betaalmethode met je vrienden.
badge-premier-budget = Eerste budget
badge-premier-budget-how = Stel een budget in in Mijn uitgaven.
badge-budget-tenu = Budget gehaald
badge-budget-tenu-how = Blijf een volledige maand in Mijn uitgaven onder al je budgetten.
badges-shown = Getoonde badge
badges-shown-none = Geen
badges-shown-hint = Zichtbaar voor de andere leden van je gedeelde projecten. Standaard geen.
badge-premiere-heure = Van het eerste uur
badge-premiere-heure-how = Account aangemaakt vóór 1 januari 2027.
badge-anniversaire = Jubileum
badge-anniversaire-how = Jaren op Counted: { $years }
badge-shown-note = Het zegt niets over hoe betrouwbaar iemand is en geeft geen rechten in het project.
members-title = Leden
members-hint = Tik op een badge om de details te zien.
members-add = Toevoegen
members-share-link = Link delen
members-add-confirm = { $count } toevoegen
members-added = { $count ->
    [one] Lid toegevoegd
   *[other] { $count } leden toegevoegd
}
members-add-friend = Vriend

# First project (docs/plans/onboarding-ux.md)
onboarding-question = Waar begin je?
onboarding-share = Delen met vrienden
onboarding-track = Mijn uitgaven bijhouden
personal-signedout-title = Jouw uitgaven, alleen voor jou
personal-signedout-line = In een gratis, versleuteld account.
personal-signedout-login = Ik heb al een account
me-sign-in-title = Log opnieuw in
me-sign-in-line = Om je uitgaven op dit apparaat te openen.
me-restart = Opnieuw beginnen
add-project-currency-fixed = Ligt vast bij het aanmaken.
add-project-next = Volgende
add-project-people-title = Deelnemers
add-project-me-placeholder = Je voornaam
participants-with = Met
participants-guest-name = Voornaam
participants-from-friends = Uit mijn vriendenlijst
project-invite-title = Nodig de deelnemers uit

santa-title-tag = Lootjes trekken online, gratis en zonder e-mail · Counted
santa-meta-description = Lootjes trekken in 2 minuten: gratis online, zonder account of e-mail, met duo's die elkaar niet trekken en één link per persoon.
santa-h1 = Lootjes trekken
santa-subtitle = Gratis, in 2 minuten.
santa-chip-no-email = Geen e-mail
santa-chip-no-account = Geen account
santa-chip-nothing-stored = Niets opgeslagen
santa-app-link = De app
santa-step-event = 1 · Het evenement
santa-step-people = 2 · De deelnemers
santa-step-draw = 3 · De trekking
santa-event-name = Naam
santa-event-name-placeholder = Kerst met de familie
santa-event-date = Datum
santa-event-budget = Budget
santa-event-budget-placeholder = € 25
santa-rules = Afspraken voor iedereen
santa-optional = (optioneel)
santa-rule-main = Zelfgemaakt
santa-rule-occasion = Tweedehands mag
santa-rule-devine = Raad wie wat gaf
santa-rule-emballage = Herbruikbare verpakking
santa-rule-mot = Met een klein briefje
santa-rule-other = Nog iets? (bijv. thema: retro)
santa-next = Volgende
santa-back = Terug
santa-local-note = Niets verlaat je browser: de trekking gebeurt op je apparaat.
santa-organiser-in = Ik doe ook mee
santa-organiser-name = Je voornaam
santa-me = (ik)
santa-add-person = Voornaam toevoegen
santa-add = Toevoegen
santa-remove = { $name } verwijderen
santa-pairs = Duo's die elkaar niet trekken
santa-pairs-hint = Deze twee trekken elkaar niet.
santa-pair = { $a } en { $b }
santa-pair-add = Toevoegen
santa-pair-remove = Dit duo verwijderen
santa-min-people = Minimaal { $count } personen.
santa-problem-event = Geef het evenement een naam.
santa-problem-name = Er ontbreekt een voornaam.
santa-problem-few = Je hebt minstens 4 personen nodig.
santa-problem-many = Maximaal 50 personen.
santa-problem-same = Twee personen hebben dezelfde naam.
santa-problem-no-draw = Trekken is niet mogelijk: verwijder een duo.
santa-kind = Wat voor trekking?
santa-kind-secret = Geheim
santa-kind-revealed = Alles zichtbaar
santa-per-person = Iedereen koopt een cadeau voor
santa-one-person = 1 persoon
santa-two-people = 2 personen
santa-summary = { $count } personen
santa-draw = Lootjes trekken
santa-drawn = Lootjes getrokken
santa-drawn-text = De lootjes zijn getrokken, je kunt nu iedereen een eigen link sturen.
santa-see-mine = Bekijk de mijne
santa-share = Delen
santa-copy = Link van { $name } kopiëren
santa-sent = Verstuurd
santa-copied = Link gekopieerd.
santa-links-note = De links blijven in deze browser. Kom terug naar deze pagina om ze opnieuw te sturen.
santa-redraw = Opnieuw trekken
santa-redraw-warning = Al verstuurde links tonen de oude trekking. Tik nog eens om te bevestigen.
santa-new = Nieuwe trekking
santa-share-message = { $name }, hier is je link voor het lootjes trekken “{ $event }”. Gaat hij niet open? Open hem dan in je browser.
santa-you-give = { $name }, jij koopt een cadeau voor
santa-and = { $a } en { $b }
santa-keep-secret = Geheimhouden! Deze link is van jou, stuur hem niet door.
santa-all-pairs = Wie geeft aan wie
santa-cta-title = De rekening van het diner delen?
santa-cta-text = Counted houdt het bij.
santa-cta = Ontdekken
santa-organise-mine = Zelf lootjes trekken
santa-bad-link = Deze link is onvolledig. Vraag de organisator om hem opnieuw te sturen.
santa-how = Zo werkt het
santa-how-1-title = Voeg de namen toe
santa-how-1 = En de duo's die elkaar niet trekken, als dat nodig is. Minimaal 4 personen.
santa-how-2-title = Trek de lootjes
santa-how-2 = Geheim of alles zichtbaar. Iedereen verrast 1 of 2 personen.
santa-how-3-title = Stuur de links
santa-how-3 = Via WhatsApp, sms of hoe je maar wilt. Iedereen ziet alleen zijn eigen lootje.
santa-faq = Vragen
santa-faq-email-q = Heb ik een e-mailadres nodig?
santa-faq-email-a = Nee. Je stuurt de links zelf, via de berichtenapp die je wilt.
santa-faq-organiser-q = Kan de organisator meedoen?
santa-faq-organiser-a = Ja. Op het eigen scherm ziet de organisator alleen het eigen lootje.
santa-faq-seen-q = Wat zien jullie van onze trekking?
santa-faq-seen-a = Niets. De trekking gebeurt in je browser en elk resultaat reist mee in de link, die onze server nooit ontvangt.
santa-faq-lost-q = En als ik de links kwijt ben?
santa-faq-lost-a = Ze blijven 30 dagen in de browser waarin je hebt getrokken. Anders trek je opnieuw.
santa-pair-start = Een duo dat elkaar niet trekt
santa-you = (jij)
santa-intro = Lootjes trekken voor je cadeauruil in 2 minuten. Iedereen krijgt een eigen link en ziet voor wie hij een cadeau koopt.
santa-tick-free = Gratis, geen account, geen e-mailadres
santa-tick-pairs = Duo's die elkaar niet trekken: een stel trekt elkaar nooit
santa-tick-private = De trekking gebeurt in je browser: wij zien niets
santa-banner-title = Samen het kerstdiner betalen?
santa-banner-text = Counted verdeelt de rekeningen tussen vrienden. Versleuteld, gratis.
santa-banner-cta = Ontdek Counted
santa-nav-features = Functies
santa-nav-guides = Gidsen
santa-nav-help = Help
santa-open-app = Open de app
santa-copied-mark = Gekopieerd
santa-copy-short = Kopiëren
widget-pick = Kies een project
widget-pick-action = Kiezen
widget-gone = Project niet beschikbaar
widget-new-month = Nieuwe maand
widget-open = Openen
widget-sheet-title = Widget
widget-hide-amounts = Bedragen verbergen
widget-amounts-hidden = Bedragen verborgen
widget-you = Jij
widget-pays-next = betaalt
widget-more =
    { $count ->
        [one] +{ $count } ander
       *[other] +{ $count } anderen
    }
widget-owes-you = { $name } moet je nog betalen
widget-you-owe = Je moet { $name } nog betalen
widget-list-empty = Geen projecten
widget-label-balance = Saldo van een project
widget-label-list = Mijn projecten
app-fault-title = Counted reageert niet meer
app-fault-reload = Opnieuw laden
boot-old-title = Deze browser is te oud voor Counted
boot-old-continue = Toch doorgaan
engine-old-title = Werk Android System WebView bij om Counted te gebruiken
error-certificate = Geen veilige verbinding mogelijk. Controleer de datum en tijd van je telefoon of probeer een ander netwerk.
undo = Ongedaan maken
category-group-with = Groeperen met…
category-group-title = ‘{ $name }’ groeperen
category-group-confirm = Groeperen
category-group-joined = ‘{ $name }’ telt mee in ‘{ $parent }’
category-group-count =
    { $count ->
        [one] { $count } categorie
       *[other] { $count } categorieën
    }
category-group-head = hoofd
category-group-about = Over groeperen
category-group-about-body = Categorieën worden alleen in de statistieken gegroepeerd. Projecten houden hun namen.
category-group-separate = Losmaken
category-group-separate-name = ‘{ $name }’ losmaken
category-group-separate-all = Alles losmaken
category-group-separated = ‘{ $name }’ losgemaakt
category-group-separated-all =
    { $count ->
        [one] { $count } categorie losgemaakt
       *[other] { $count } categorieën losgemaakt
    }
category-group-counted = telt mee in ‘{ $name }’
category-group-counted-title = In Alle projecten telt mee in
category-group-only-you = Alleen jij ziet dit
charts-own-projects =
    { $count ->
        [one] { $count } project
       *[other] { $count } projecten
    }
bulk-select = Selecteren
bulk-selected = { $count } geselecteerd
bulk-all = Alles
bulk-none = Geen
bulk-category-title = Categorie · { $count }
bulk-category-done =
    { $count ->
        [one] { $count } uitgave · { $category }
       *[other] { $count } uitgaven · { $category }
    }
