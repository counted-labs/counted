# Suomi. Täydellinen lukuun ottamatta juridisia tekstejä (legal-, terms-, privacy-), jotka ovat vain
# englanniksi ja ranskaksi ja palautuvat viesteittäin en.ftl-tiedostoon.

### Common

loading = Ladataan…
cancel = Peruuta
discard-title = Hylätäänkö muutokset?
discard-message = Syöttämäsi tiedot menetetään.
discard = Hylkää
confirm = Vahvista
retry = Yritä uudelleen
delete = Poista
back = Takaisin
language = Kieli
theme = Teema
theme-light = Vaalea
theme-dark = Tumma
theme-system = Järjestelmä
theme-hint-device = Tallennettu vain tälle laitteelle.
theme-hint-system = Seuraa tämän laitteen ulkoasua.

### Navigation

nav-main = Päänavigointi
nav-projects = Projektit
nav-charts = Tilastot
nav-settings = Asetukset
nav-personal = Omat
nav-friends-requests = { $count ->
    [one] { $count } pyyntö
   *[other] { $count } pyyntöä
}
nav-friends-codes = { $count ->
    [one] { $count } tarkistettava koodi
   *[other] { $count } tarkistettavaa koodia
}
settings-waiting = viimeisteltävää
dock-notice-title = Alapalkki muuttuu
dock-notice-personal = Omat-välilehti
dock-notice-friends = Kaverit-välilehti
dock-notice-charts = Projektit-sivun ja jokaisen projektin yläosassa
dock-notice-settings = Projektit-sivun oikeassa yläkulmassa

### Connectivity

offline-banner = Offline-tila
offline-pending =
    { $count ->
        [one] { $count } odottaa
       *[other] { $count } odottaa
    }

sync-conflict-edit = Ristiriita: kohteen ”{ $name }” muokkaus epäonnistui (kohde poistettu). Ohitettu.
sync-conflict-other = Ristiriita: toiminto kohteelle ”{ $name }” epäonnistui (kohde poistettu). Ohitettu.
sync-error = Synkronointivirhe: { $reason }
sync-held = Muutosta kohteeseen ”{ $name }” ei voitu lähettää. Se pysyy tällä laitteella.
sync-held-unnamed = Muutosta ei voitu lähettää. Se pysyy tällä laitteella.
sync-storage-full = Tämän laitteen tallennustila on täynnä: synkronointi pysähtyi. Muutoksesi pysyvät täällä ja lähetetään myöhemmin.
queue-not-saved = Tätä muutosta ei voitu tallentaa tälle laitteelle. Mitään ei muutettu.
unsent-title = Lähettämättömät muutokset
unsent-row-hint = Näitä muutoksia ei voi lähettää tältä laitteelta juuri nyt. Ne pysyvät täällä, kunnes ne voidaan lähettää tai kunnes hylkäät ne.
unsent-body = Napauta muutosta hylätäksesi sen.
unsent-body-choice = Napauta muutosta nähdäksesi tai hylätäksesi sen.
unsent-unnamed = Nimetön muutos
unsent-discard-title = Hylätäänkö tämä muutos?
unsent-discard-message = Se poistetaan tältä laitteelta eikä sitä lähetetä koskaan.
unsent-discard-failed = Muutosta ei voitu hylätä: tämän laitteen tallennustila on täynnä.
choice-toast = Muutostasi kohteeseen ”{ $name }” ei voitu lähettää: se odottaa valintaasi.
choice-toast-unnamed = Muutosta ei voitu lähettää: se odottaa valintaasi.
choice-badge = Valintasi tarvitaan
choice-unsent-waiting = Odottaa valintaasi
choice-unsent-discard-only = Voidaan vain hylätä
choice-kind-edit = Kulun muutos
choice-kind-delete = Kulun poisto
choice-kind-add = Uusi kulu
choice-kind-project = Projektin muutos
choice-conflict-title = Mitä haluat säilyttää?
choice-conflict-body = Samaa kohtaa muutettiin projektissa ennen kuin muutoksesi ehdittiin lähettää. Valitse jokaisesta osasta, mitä säilytät. Siihen asti muutoksesi pysyy tällä laitteella.
choice-part-money = Summa ja jako
choice-part-project = Nimi ja kuvaus
choice-part-newer = Tätä osaa ei voi näyttää täällä. Päivitä sovellus, jotta voit valita.
choice-theirs = Nyt projektissa
choice-theirs-by = Muuttanut: { $name }
choice-mine = Sinun muutoksesi
choice-keep-mine = Säilytä omani
choice-keep-theirs = Säilytä projektissa oleva
choice-keep-theirs-hint = Tähän osaan tekemäsi muutos hylätään.
choice-pick-each = Valitse jokaisesta osasta, mitä säilytät.
choice-apply = Käytä valintojani
choice-discard-mine = Hylkää muutokseni
choice-changed-again = Tätä kulua muutettiin projektissa uudelleen valintasi jälkeen. Valitse uudelleen.
choice-gone-title = Tämä kulu on poistettu
choice-gone-body = Se poistettiin ennen kuin muutoksesi ehdittiin lähettää, ja se pysyy poistettuna. Jos tarvitset sitä vielä, kopioi syöttämäsi tiedot tai lisää uusi kulu.
choice-gone-new-title = Tätä kulua ei voitu lisätä
choice-gone-new-body = Projekti on poistettu, tai et ole enää mukana siinä. Jos tarvitset kulua vielä, kopioi syöttämäsi tiedot.
choice-gone-project-title = Tämä projekti on poistettu
choice-gone-project-body = Se poistettiin ennen kuin muutoksesi ehdittiin lähettää, ja se pysyy poistettuna. Tässä on projekti sellaisena kuin tämä laite sen näki, muutoksesi kanssa.
choice-entered = Syöttämäsi tiedot
choice-copy-all = Kopioi kaikki
choice-copy-value = Kopioi tämä arvo
choice-discard = Hylkää tämä muutos
choice-remove-title = Tätä kulua on muutettu
choice-remove-body = Sitä muutettiin projektissa ennen kuin poistosi ehdittiin lähettää. Tässä on kulu sellaisena kuin se on nyt.
choice-remove-keep = Säilytä kulu
choice-remove-anyway = Poista silti
choice-remove-confirm-title = Poistetaanko tämä kulu?
choice-remove-confirm-body = Tämä poisto odottaa vahvistustasi. Tässä on kulu sellaisena kuin se on nyt.
choice-move-body = Sitä muutettiin projektissa ennen kuin siirtosi ehdittiin lähettää. Mitään ei siirretty. Tässä on kulu sellaisena kuin se on nyt. Jos siirrät sen silti, tuo muutos menetetään.
choice-move-cancel = Peru siirto
choice-move-anyway = Siirrä silti
choice-moved-body = Se kopioitiin projektiin ”{ $project }”, ja sitä muutettiin täällä ennen kuin se ehdittiin poistaa tästä projektista. Nyt se on molemmissa projekteissa. Tässä on tämän projektin kulu sellaisena kuin se on nyt. Jos siirrät sen silti, tuo muutos menetetään.
choice-part-status = Tila
choice-on-device = Tällä laitteella
choice-on-device-body = Tämä muutos odottaa vahvistustasi. Valitse jokaisesta osasta, mitä säilytät. Siihen asti muutoksesi pysyy tällä laitteella.
choice-unreadable-expense = Tätä kulua ei voi tarkistaa juuri nyt. Yritä uudelleen, kun olet verkossa.
choice-unreadable-project = Tätä projektia ei voi tarkistaa juuri nyt. Yritä uudelleen, kun olet verkossa.
choice-nothing-left = Hylättävää ei ollut enää: muutos oli jo lähetetty tai hylätty.

### Errors

error-network = Palvelimeen ei saada yhteyttä. Tarkista internetyhteytesi.
error-rate-limited = Palvelin on kiireinen. Yritä hetken päästä uudelleen.
error-generic = Jokin meni pieleen. Yritä uudelleen.

error-invalid-email = Sähköpostiosoite ei kelpaa.
error-invalid-password = Salasana ei kelpaa.
error-password-too-short = Salasanassa on oltava vähintään 12 merkkiä.
error-client-outdated = Tämä sovellusversio on vanhentunut. Päivitä se kirjautuaksesi.
error-invalid-link = Linkki ei kelpaa.
error-batch-too-large = Liian monta kohdetta kerralla.
error-payers-required = Valitse vähintään yksi maksaja.
error-debtors-required = Valitse vähintään yksi velallinen.
error-duplicate-participant = Osallistuja esiintyy kahdesti samalla puolella.
error-participant-not-in-project = Osallistuja ei kuulu tähän projektiin.
error-too-many-participants = Liian monta osallistujaa yhdelle kululle.
error-invalid-credentials = Väärä sähköposti tai salasana.
error-unauthenticated = Kirjaudu sisään tehdäksesi tämän.
error-email-not-verified = Sähköpostiosoitettasi ei ole vielä vahvistettu.
error-project-not-found = Projektia ei enää ole.
error-expense-not-found = Kulua ei enää ole.
error-storage-full = Tallennustila on täynnä: tämän projektin avainta ei voitu tallentaa tälle laitteelle. Säilytä jakolinkki.
error-user-not-found = Osallistujaa ei enää ole.
error-tricount-not-found = Tricountia ei löytynyt, tai sen API palautti virheen.
error-too-many-members = Projektin jäsenraja on täynnä.
error-identity-taken = Toinen tili on jo lunastanut tämän osallistujan.
error-claim-proof-invalid = Tällä laitteella ei ole projektin avainta, joten se ei voi lunastaa osallistujaa. Avaa jakolinkki uudelleen.
error-user-has-payments = Osallistujalla on kuluja projektissa, eikä häntä voi poistaa.
error-resend-cooldown = Odota 60 sekuntia ennen uuden sähköpostin pyytämistä.
error-self-friend-request = Et voi lisätä itseäsi kaveriksi.
error-not-a-friend = Voit kutsua vain kaverilistasi henkilöitä.
error-friend-has-no-key = Kaverisi ei ole vielä avannut sovelluksen uusinta versiota. Pyydä häntä kirjautumaan kerran ja yritä sitten uudelleen.
error-friend-request-not-found = Kaveripyyntöä ei enää ole.
error-invitation-not-found = Kutsua ei enää ole.
error-too-many-friend-requests = Liian monta kaveripyyntöä toistaiseksi. Yritä huomenna.
error-too-many-invitations = Liian monta avointa kutsua.
error-invalid-kdf-salt = Salausasetukset eivät kelpaa. Päivitä sovellus ja yritä uudelleen.
error-mixed-project-batch = Nämä osallistujat eivät ole kaikki samassa projektissa.
error-invalid-payload = Tämä sovellusversio lähetti tietoja, joita palvelin ei hyväksy. Päivitä se ja yritä uudelleen.
error-invalid-public-key = Salausavaimesi ei kelpaa. Päivitä sovellus ja yritä uudelleen.
error-display-name-stale = Nimesi muutettiin toisella laitteella. Yritä uudelleen.
error-payment-methods-stale = Maksutietojasi muutettiin toisella laitteella. Lataa uudelleen ja yritä uudelleen.

### Auth

field-email = Sähköposti
field-email-placeholder = sina@esimerkki.fi
field-password = Salasana
field-name = Nimi
field-name-placeholder = Maija Meikäläinen

login-title = Kirjaudu sisään
login-submit = Kirjaudu sisään
login-submitting = Kirjaudutaan…
login-password-placeholder = Salasanasi
login-no-account = Eikö sinulla ole vielä tiliä?
login-unverified = Sähköpostiosoitettasi ei ole vielä vahvistettu. Tarkista postilaatikkosi tai lähetä linkki uudelleen.
login-maybe-unverified = Rekisteröidyitkö juuri? Vahvista ensin osoitteesi lähettämällämme linkillä tai lähetä se uudelleen.
login-resend = Lähetä vahvistuslinkki uudelleen
login-resending = Lähetetään…
login-resend-sent = Sähköposti lähetetty - tarkista postilaatikkosi.

register-submit = Luo tili
register-submitting = Luodaan…
register-have-account = Onko sinulla jo tili?
register-password-placeholder = Vähintään 12 merkkiä
register-password-warning = Kirjoita salasanasi muistiin: emme näe sitä koskaan emmekä voi antaa sitä sinulle takaisin.
register-check-email-title = Tarkista sähköpostisi
register-email-sent = Sähköposti lähetetty
register-email-sent-hint = Napsauta postilaatikossasi olevaa linkkiä aktivoidaksesi tilisi.
register-not-received-prefix = Eikö tullut? Tarkista roskaposti tai
register-sign-in-link = kirjaudu sisään
register-not-received-suffix = lähettääksesi linkin uudelleen.
register-terms-prefix = Luomalla tilin hyväksyt
register-terms-link = käyttöehtomme
register-terms-and = ja
register-privacy-link = tietosuojakäytäntömme
register-invited-title = Jakopyyntö odottaa sinua
register-invited-body = Luo tili osoitteella, johon kutsu tuli: pyyntö näkyy siellä.
register-email-from-link = Täytetty linkistä: tarkista, että se on sinun osoitteesi.
register-perks-title = Tilin kanssa
register-perk-friends = Kaverit lisäävät sinut osoitteesi avulla
register-perk-payment = Jaa maksutietosi yhdellä napautuksella
register-continue-without = Jatka ilman tiliä
register-continue-without-hint = Pyyntö odottaa 30 päivää: luo tili tällä osoitteella milloin haluat.

settings-title = Asetukset
settings-preferences = Asetukset
settings-preferences-local = Tallennettu tälle laitteelle.
settings-preferences-synced = Synkronoitu tilillesi, salattuna.
settings-anonymous-title = Et ole kirjautunut sisään
settings-upsell-title = Projektisi kaikilla laitteilla
settings-upsell-free = Ilmainen

account-logout = Kirjaudu ulos
account-logging-out = Kirjaudutaan ulos…
account-delete-title = Poista tilini
account-delete-confirm-title = Poista tili
account-delete-confirm-message = Tilisi, istuntosi ja projektilistasi poistetaan pysyvästi. Ilman salasanaasi jaetun projektin salatut tiedot muuttuvat sinulle lukukelvottomiksi - tätä ei voi perua.
erase-device-title = Tyhjennetäänkö tämä laite?
erase-device-body = Tämän laitteen projektit, niiden avaimet ja välimuisti poistetaan, minkä jälkeen istuntosi päättyy. Projektisi pysyvät tililläsi: kirjaudu uudelleen sisään saadaksesi ne takaisin.
erase-device-checking = Tarkistetaan, että projektisi ovat tililläsi…
erase-device-pending = Lähettämättömiä muutoksia: { $count }. Palaa verkkoon ja yritä sitten uudelleen.
erase-device-pending-unsent = Muutoksia, joita ei voi lähettää: { $count }. Hylkää ne kohdassa ”Lähettämättömät muutokset” ja yritä sitten uudelleen.
erase-device-unreachable = Ei voitu tarkistaa, että projektisi ovat tililläsi. Tarkista yhteys ja yritä sitten uudelleen.
erase-device-at-risk = Nämä projektit eivät ole tililläsi, ja ne menetetään. Jos haluat säilyttää ne, peruuta ja kopioi ensin niiden linkki:
erase-device-unconfirmed = Tällä laitteella luotua projektia ei ole vahvistettu palvelimella. Jos se on olemassa, sen avain on vain tällä laitteella, ja tyhjentäminen hävittää sen lopullisesti.
erase-device-unconfirmed-other-account = Se luotiin toisella tilillä: jotta se säilyy, kirjaudu ensin sillä tilillä.
erase-device-unfinished = Suojaus ei ole valmis: tyhjennyksen jälkeen tämä laite ei voi enää viimeistellä sitä.
erase-device-confirm = Tyhjennä ja kirjaudu ulos
erase-device-confirm-anyway = Tyhjennä silti
erase-device-erasing = Tyhjennetään…

settings-payment-methods = Maksutiedot
payment-method-kind = Tapa
payment-method-kind-other = Muu
payment-method-label = Nimi
payment-method-label-placeholder = Päätili
payment-method-value = Tiedot
payment-method-value-placeholder = IBAN, puhelinnumero, käyttäjätunnus…
payment-method-add = Lisää
payment-method-deleted = Maksutapa poistettu.
payment-method-value-required = Täytä jokaisen maksutavan tiedot tai poista se.
payment-method-label-required = Anna omalle maksutavallesi nimi.
payment-method-too-long = Liian pitkä - lyhennä.
payment-method-invalid-characters = Poista rivinvaihdot tai näkymättömät merkit.
payment-method-limit = Voit tallentaa enintään { $max } maksutapaa.
payment-methods-saved = Maksutiedot tallennettu.
payment-methods-offline = Maksutietojen tallentaminen vaatii verkkoyhteyden.
payment-methods-stale = Maksutietojasi muutettiin toisella laitteella. Ne ladattiin uudelleen - yritä uudelleen.
payment-methods-key-missing = Kirjaudu uudelleen hallitaksesi maksutietojasi.
payment-method-copy = Kopioi { $name }
payment-method-copied = Kopioitu.
payment-method-copy-failed = Kopiointi ei onnistunut - valitse teksti ja kopioi se käsin.

verify-email-checking = Vahvistetaan sähköpostiosoitettasi…
verify-email-welcome = Sähköposti vahvistettu - tervetuloa Countediin!
verify-email-request-waiting = Sähköposti vahvistettu. Jakopyyntö odottaa sinua.
verify-email-back-to-login = Takaisin kirjautumiseen
verify-email-intro = Anna salasanasi vahvistaaksesi, että tämä osoite on sinun.
verify-email-submit = Vahvista osoitteeni
verify-email-link-damaged = Tämä linkki näyttää vajaalta. Avaa se uudelleen sähköpostista tai kopioi se kokonaan selaimeesi.
verify-email-link-dead = Tämä linkki ei enää toimi. Se on ehkä vanhentunut (linkit ovat voimassa 24 tuntia) tai korvattu uudemmalla rekisteröitymisellä. Avaa uusin sähköposti tai pyydä uusi linkki alta.
verify-email-new-link = Hae uusi linkki

### Project status

project-archive = Arkistoi
project-sheet-invite = Kutsu
project-sheet-recurring = Toistuvat
project-sheet-edit = Muokkaa projektia
project-sheet-close = Sulje projekti
project-sheet-archive = Arkistoi projekti
project-sheet-reopen = Avaa projekti uudelleen
project-sheet-unarchive = Palauta projekti arkistosta
project-sheet-leave = Poistu projektista

### Dates

date-long = { $day }. { $month } { $year }

month-1 = tammikuuta
month-2 = helmikuuta
month-3 = maaliskuuta
month-4 = huhtikuuta
month-5 = toukokuuta
month-6 = kesäkuuta
month-7 = heinäkuuta
month-8 = elokuuta
month-9 = syyskuuta
month-10 = lokakuuta
month-11 = marraskuuta
month-12 = joulukuuta

month-short-1 = tammi
month-short-2 = helmi
month-short-3 = maalis
month-short-4 = huhti
month-short-5 = touko
month-short-6 = kesä
month-short-7 = heinä
month-short-8 = elo
month-short-9 = syys
month-short-10 = loka
month-short-11 = marras
month-short-12 = joulu

### Actions

add = Lisää
create = Luo
creating = Luodaan…
edit = Muokkaa
duplicate = Monista
leave = Poistu
close = Sulje
paste = Liitä
join = Liity
import = Tuo
importing = Tuodaan…
field-description = Kuvaus
field-date = Päivämäärä
date-today = Tänään
date-yesterday = Eilen
field-optional = Valinnainen

### Projects

projects-filter-active = Aktiiviset
projects-filter-all = Kaikki
projects-count-label = Projektit
projects-empty = Ei projekteja
projects-offline-banner = Offline-tiedot - yhdistä uudelleen päivittääksesi.
demo-banner = Esittelyprojekti - vain luku.
demo-start-own = Aloita oma projekti
demo-badge = Demo
demo-bar = Muutoksesi katoavat, kun suljet tämän välilehden.
demo-leave = Aloita tosissaan
demo-preparing = Demoa valmistellaan…
demo-failed = Demoa ei voitu valmistella.
demo-sign-in-blocked = Kirjautuminen on poissa käytöstä demossa. Poistu demosta kirjautuaksesi tai luodaksesi tilin; omat projektisi pysyvät koskemattomina.
projects-no-local-data = Ei paikallisia tietoja
projects-no-local-data-hint = Kirjaudu sisään ladataksesi projektisi ensimmäistä kertaa.
projects-add = Lisää projekti
projects-create = Luo projekti
projects-personal-expense = Oma kulu
personal-expense-banner = Lisätty kohtaan Omat kulut
personal-create-signup = Luo tili
personal-default-name = Omat kulut
personal-start-line = Salattu laitteillasi.
personal-start-action = Luo Omat kulut
my-spending-prev-month = Edellinen kuukausi
my-spending-next-month = Seuraava kuukausi
my-spending-spent = Kulutit
my-spending-groups = Ryhmät
my-spending-income = Tulot
my-spending-balance = Kuukauden saldo
my-spending-unconverted = Muun valuutan osuudet jätetään pois, kunnes kurssi tiedetään.
my-spending-empty = Ei mitään tässä kuussa
my-spending-empty-hint = Lisää kulu +-painikkeella. Osuutesi ryhmissä näkyvät täällä automaattisesti.
my-spending-share-of = / { $amount }
my-spending-uncounted = ei laskettu
payer-you = sinä
expense-received-by = vastaanotti
counted-switch = Laske mukaan: Omat kulut
counted-switch-on = Päällä: osuutesi lasketaan mukaan kohteeseen Omat kulut
counted-switch-off = Pois: osuutesi ei näy kohteessa Omat kulut
counted-groups = Lasketut ryhmät
counted-groups-intro = Osuutesi näissä ryhmissä lasketaan mukaan kohteeseen Omat kulut ja budjetteihin.
counted-groups-converted = { $from }, muunnettu valuuttaan { $to }
counted-groups-encrypted = Tämä valinta on salattu tililläsi ja seuraa sinua laitteillasi.
counted-groups-empty = Tällä laitteella ei ole vielä ryhmiä.
counted-save-failed = Valintaa ei voitu tallentaa. Yritä uudelleen.
budget-left = { $amount } jäljellä
budget-over = Ylitetty { $amount }
budget-empty = Ei budjettia
budget-define = Aseta budjetti
budget-sheet-title = Budjetti
budget-average = Keskiarvo 3 edellistä kk: { $amount }
budget-month = Kuukauden budjetti
budget-per-day = noin { $amount } päivässä
budget-month-start = Kuukausi alkaa päivänä
off-budget = Budjetin ulkopuolella
off-budget-undo = Takaisin budjettiin
budget-rollover = Siirrä jäljelle jäävä seuraavaan kuuhun
carry-spent = { $amount } laskettu
month-day = { $day }. { $month }
budget-upcoming = Tulossa
budget-by-category = Luokittain
budget-ceilings =
    { $count ->
        [0] Ei kattoa
        [one] { $count } katto
       *[other] { $count } kattoa
    }
my-spending-groups-read = { $read }/{ $total } ryhmää mukana
budget-for = Budjetti { $category }
budget-alert = Varoita 80 %:ssa
budget-alert-hint = Lasketaan tällä laitteella
budget-invalid = Virheellinen summa: { $category }.
budget-offline = Budjetit voi tallentaa vain verkossa. Yhdistä uudelleen ja yritä uudestaan.
budget-alert-near = { $category }: { $percent } % kuukauden budjetista
budget-alert-over = { $category }: kuukauden budjetti ylitetty
budget-total-near = { $percent } % kuukauden budjetista
budget-total-over = Kuukauden budjetti ylitetty
my-spending-search-summary =
    { $count ->
        [one] { $count } tulos
       *[other] { $count } tulosta
    } · { $total } · omat ja ryhmät, kaikki kuukaudet
projects-join = Liity projektiin
projects-import-tricount = Tuo Tricountista
project-actions = Projektin toiminnot

status-ongoing = Käynnissä
status-closed = Suljettu
status-archived = Arkistoitu

nav-help = Ohje
nav-privacy = Tietosuojakäytäntö
nav-terms = Käyttöehdot
nav-legal = Oikeudelliset tiedot

leave-project-title = Poistutaanko projektista?
leave-project-message = Menetät pääsyn tältä laitteelta. Jos jäseniä ei jää, projekti ja kaikki sen kulut poistetaan pysyvästi.
leave-project-unsent = Lähettämättömiä muutoksia: { $count }. Projektista poistuminen poistaa ne tältä laitteelta.

add-project-title = Uusi projekti
add-project-name-label = Projektin nimi
add-project-name-placeholder = Matkani, Kimppakämppä 2024…
add-project-participants = Osallistujat
add-project-offline = Projektia ei voi luoda offline-tilassa. Yhdistä uudelleen ja yritä uudelleen.
add-project-name-required = Projekti tarvitsee nimen.
add-project-recovered = Aiemmin luomasi projekti ”{ $name }” palautettiin juuri. Tarkista se ennen kuin luot uuden.
project-still-confirming = Juuri luomaasi projektia vahvistetaan vielä. Yritä uudelleen kahden minuutin päästä.

join-link-label = Jakolinkki
join-link-hint = Linkki sisältää salauksen purkuavaimen - kopioi se kokonaan.
join-invalid-link = Linkki ei kelpaa. Liitä koko jakolinkki, myös #-merkin jälkeinen osa.
join-wrong-project = Linkki kuuluu toiseen projektiin.

import-tricount-link-label = Tricount-linkki tai -avain
import-tricount-key-required = Anna Tricount-linkki tai -avain.
import-tricount-unimportable = Mitään ei tuotu: tässä Tricountissa on jäseniä, joilla on Tricount-tili, tai summia, jotka eivät täsmää (koskee merkintöjä: { $count }).
projects-import = Tuo projekti
import-from-tricount = Tricountista
import-from-file = .json-tiedostosta
import-paste = Liitä leikepöydältä
import-privacy = Luetaan tällä laitteella. Jokainen kulu salataan ennen lähettämistä: palvelin ei voi lukea sitä.
import-no-file = Eikö sinulla ole vielä tiedostoa?
import-copy-prompt = Kopioi kehote tekoälyavustajalle
import-guide = Muoto-opas (englanniksi)
import-assistant-hint = Liitä kehote keskusteluun ja sen jälkeen kulusi. Avustaja lukee kaiken: korvaa nimet nimikirjaimilla, jos haluat.
import-prompt-copied = Kehote kopioitu
import-check-title = Tarkista tuonti
import-new-project = { $currency } · uusi projekti
import-export-copy = { $currency } · kopio Counted-viennistä
import-participants = { $count ->
    [one] 1 osallistuja
   *[other] { $count } osallistujaa
}
import-balances = Saldot tuonnin jälkeen · { $count ->
    [one] 1 osallistuja
   *[other] { $count } osallistujaa
}
import-see-all = Näytä muut { $count }
import-count-expense = { $count ->
    [one] 1 kulu
   *[other] { $count } kulua
}
import-count-transfer = { $count ->
    [one] 1 siirto
   *[other] { $count } siirtoa
}
import-count-gain = { $count ->
    [one] 1 tulo
   *[other] { $count } tuloa
}
import-no-entries = Ei kuluja
import-period = { $from } - { $to }
import-converted = Muunnettu valuutoista { $currencies }
import-inferred-categories = { $count ->
    [one] 1 kulu saa luokan nimensä perusteella.
   *[other] { $count } kulua saa luokan nimensä perusteella.
}
import-cents-adjusted = { $count ->
    [one] 1 jako korjattiin sentillä.
   *[other] { $count } jakoa korjattiin sentillä.
}
import-legacy-negatives = { $count ->
    [one] 1 merkintä säilyttää negatiivisen summan, kuten Countedin vanhempi versio sen kirjoitti.
   *[other] { $count } merkintää säilyttää negatiivisen summan, kuten Countedin vanhempi versio ne kirjoitti.
}
import-export-lost = Ei siirry: toistuvat kulut (jo luodut säilyvät), omat tai uudelleen nimetyt luokat, emoji ja budjetit, kuka lunasti minkäkin osallistujan, kuka lisäsi minkäkin kulun. Palvelin ei voi lukea kopiota, vain arvata, että se toistaa olemassa olevan projektin.
import-removed-unknown = Tämä vienti on vanhemmasta versiosta: poistetut osallistujat palaavat osallistujiksi.
import-compare = Vertaa omaan kirjanpitoosi. Counted tarkistaa, että jokainen kulu täsmää, mutta ei voi tietää, onko jokin summa luettu väärin.
import-clear-clipboard = Tyhjennä leikepöytä tuonnin jälkeen
import-clear-clipboard-hint = Vain kopioitu kohde tyhjennetään, ei näppäimistön historiaa.
import-clipboard-not-cleared = Leikepöytää ei voitu tyhjentää.
import-confirm = Tuo projekti
import-confirm-empty = Luo projekti
import-sending-title = Tuodaan
import-sent-count = Lähetetyt merkinnät: { $sent } / { $total }
import-sending-hint = Kulut salataan tällä laitteella ennen lähettämistä. Pidä Counted auki loppuun asti.
import-failed-title = Tuonti epäonnistui
import-failed-count = { $count ->
    [one] 1 ongelma.
   *[other] { $count } ongelmaa.
} Mitään ei luotu. Korjaa ja yritä uudelleen.
import-entry = Merkintä { $number }
import-entry-named = Merkintä { $number } ”{ $name }”
import-field-line = { $field }: { $message }
import-more-problems = ja { $count } muuta
import-copy-problems = Kopioi ongelmat
import-copy-problems-hint = Jos tekoälyavustaja kirjoitti tiedoston, liitä ne samaan keskusteluun: se osaa korjata sen. Muuten lähetä ne sille, joka antoi sinulle tiedoston.
import-problems-copied = Ongelmat kopioitu
import-pick-again = Valitse toinen tiedosto
import-paste-again = Liitä uudelleen
import-pick-file = Valitse tiedosto
import-field-project = Projekti
import-field-participants = Osallistujat
import-field-name = Nimi
import-field-date = Päivämäärä
import-field-amount = Summa
import-field-paid-by = Maksaja
import-field-split = Kenelle
import-field-type = Tyyppi
import-field-currency = Valuutta
import-field-rate = Kurssi
import-field-category = Luokka
import-field-description = Muistiinpano
import-problem-unknown-field = tuntematon kenttä ”{ $key }”
import-problem-unknown-field-unnamed = kentän nimi ei kuulu muotoon
import-problem-missing-field = kenttä ”{ $key }” puuttuu
import-problem-null-field = ”{ $key }” on null
import-problem-duplicate-key = ”{ $key }” on kirjoitettu kahdesti samaan objektiin
import-problem-wrong-shape = tämän arvon tyyppi on väärä
import-problem-shape-paid-by = pitää olla nimi tai objekti, jossa on nimiä ja summia
import-problem-shape-split = pitää olla luettelo nimiä, {"{"}"amounts": ...{"}"} tai {"{"}"parts": ...{"}"}
import-problem-not-a-participant = ”{ $name }” ei ole osallistuja
import-problem-appears-twice = ”{ $name }” esiintyy kahdesti
import-problem-twins = ”{ $first }” ja ”{ $second }” voi sekoittaa toisiinsa
import-problem-hidden = sisältää näkymättömän merkin ({ $char })
import-problem-too-many-marks = liikaa tarkkeita yhdessä kirjaimessa
import-problem-empty = on tyhjä
import-problem-too-long = yli { $max } merkkiä
import-problem-not-positive = pitää olla positiivinen luku
import-problem-amount-out-of-range = summa on sallitun alueen ulkopuolella
import-problem-too-many-decimals = yli kaksi desimaalia
import-problem-bad-date = ”{ $value }” pitää kirjoittaa muodossa VVVV-KK-PP
import-problem-date-out-of-range = { $value } on sallitun alueen ulkopuolella
import-problem-sum-mismatch = yhteissumma ({ $total }) ei vastaa summaa ({ $expected })
import-problem-bad-parts = osuuksien pitää olla positiivisia lukuja
import-problem-transfer-needs-split = siirto tarvitsee kentän ”split”
import-problem-sends-and-receives = ”{ $name }” sekä lähettää että vastaanottaa tämän siirron
import-problem-currency-needs-rate = ”currency” tarvitsee kentän ”rate”
import-problem-same-currency = ”{ $code }” on projektin valuutta
import-problem-unknown-currency = tuntematon valuutta ”{ $code }”
import-problem-bad-rate = kurssin pitää olla positiivinen luku
import-problem-converted-out-of-range = muunnettu summa on sallitun alueen ulkopuolella
import-problem-conversion-mismatch = summa ei vastaa alkuperäistä summaa kerrottuna kurssilla
import-problem-unknown-category = tuntematon luokka ”{ $id }”
import-problem-unknown-type = tuntematon tyyppi ”{ $value }”
import-problem-too-many-entries = liikaa merkintöjä: { $count }, enintään 5000
import-problem-too-many-people = { $count } henkilöä, enintään 100
import-problem-no-people = ei osallistujia
import-problem-file-total = merkintöjen yhteissumma ylittää 10 000 000 000 000
import-problem-row-unreadable = ei voitu lukea viennistä: vie projekti uudelleen laitteelta, jolla se aukeaa
import-refused-too-large = Tiedosto tai kopioitu teksti on yli 5 Mt. Jaa se kahdeksi projektiksi.
import-refused-not-text = Tämä ei ole tekstiä. Tallenna se uudelleen .json-tiedostona.
import-refused-no-code = Leikepöydällä ei ole tuontikoodia. Kopioi avustajan koko vastaus ja napauta sitten ”Liitä uudelleen”.
import-refused-prompt = Leikepöydällä on kehote, ei avustajan vastausta. Liitä kehote keskusteluun avustajasi kanssa, lisää kulusi, kopioi sitten sen koko vastaus ja napauta ”Liitä uudelleen”.
import-refused-problem-list = Leikepöydällä on ongelmaluettelo. Liitä se keskusteluun avustajan kanssa ja kopioi sitten sen korjattu vastaus.
import-refused-tricount = Leikepöydällä on Tricount-linkki. Käytä sen sijaan kohtaa ”Tricountista”.
import-refused-cut-off = Vastaus näyttää katkenneen. Pyydä avustajalta .json-tiedosto tekstin sijaan.
import-refused-malformed = Teksti on virheellinen rivillä { $line }, sarakkeessa { $column }. Usein puuttuu pilkku tai lainausmerkki. Pyydä avustajalta tiedosto uudelleen.
import-refused-too-complex = Teksti on liian syvälle sisäkkäistetty tai liian pitkä rivillä { $line }, sarakkeessa { $column }.
import-refused-not-counted = Tämä ei ole Countedin tuontitiedosto.
import-refused-newer-version = Tämä tiedosto on uudemmasta versiosta: päivitä Counted.
import-refused-unreadable = Tiedostoa ei voitu lukea. Tallenna se uudelleen .json-tiedostona.
import-clipboard-empty = Leikepöydällä ei ole tekstiä. Kopioi vastaus uudelleen. Salasanojen hallinnasta kopioitua salasanaa ei koskaan lueta.
import-clipboard-denied = Counted ei voinut lukea leikepöytää. Salli liittäminen, kun sitä kysytään, tai valitse tiedosto.
import-clipboard-denied-ios = Counted ei voinut lukea leikepöytää. Salli se kohdassa Asetukset > Counted > Sijoita muista apeista tai valitse tiedosto.
import-clipboard-blocked-web = Counted ei voinut lukea leikepöytää. Salli leikepöytä tämän sivuston asetuksissa tai valitse tiedosto.
import-unfinished = Tuonti on kesken. Saldot ovat vajaat, kunnes se päättyy.
import-resume = Jatka
import-resume-wrong-file = Tämä ei ole tiedosto, josta tuonti alkoi. Valitse sama tiedosto uudelleen tai kopioi sama teksti.
import-resume-tricount-changed = Tämä Tricount on muuttunut tuonnin alun jälkeen. Poistu projektista ja tuo se uudelleen.
import-elsewhere = Tuonti on käynnissä toisella laitteella. Saldot ovat vajaat, kunnes se päättyy. Avaa projekti myöhemmin uudelleen.
import-finish-anyway = Päätä silti
import-finish-anyway-warning = Joitakin merkintöjä voi puuttua. Projekti näyttää tuodun osan saldot.

### Expenses

save = Tallenna
saving = Tallennetaan…
adding = Lisätään…
link-copied = Linkki kopioitu
missing-encryption-key = Salausavain puuttuu.
missing-encryption-key-title = Salausavain puuttuu
missing-encryption-key-hint = Käyttämäsi linkki ei sisällä tämän projektin purkamiseen tarvittavaa avainta. Käytä projektin luojan jakamaa täydellistä linkkiä.
project-locked-hint = Tällä laitteella ei ole tämän projektin avainta. Avaa sen jakolinkki avataksesi lukituksen.
expenses-unreadable = Joitakin merkintöjä ei voi lukea tällä laitteella, eikä niitä lasketa summiin. Päivitä sovellus nähdäksesi ne.
project-unlock = Avaa lukitus
project-no-local-data-hint = Kirjaudu sisään ladataksesi tämän projektin tiedot ensimmäistä kertaa.
project-gone-title = Projektia ei enää ole
project-gone-hint = Se poistettiin, kun viimeinen jäsen poistui. Jakolinkki ei enää toimi, vaikka avaisit sen uudelleen.

expense-add = Lisää kulu
transfer-add = Lisää siirto
expense-edit-title = Muokkaa kulua
expense-category = Luokka
expense-category-auto = Auto · { $emoji }
emoji-picker-label = Emoji
emoji-none = Ei emojia
expense-currency = Summan valuutta
amount-op-add = Plus
amount-op-subtract = Miinus
amount-op-multiply = Kerro
amount-op-divide = Jaa
amount-op-equals = Yhtä kuin
amount-op-done = Valmis
expense-rate = Valuuttakurssi (valinnainen)
expense-rate-hint = Jätä tyhjäksi käyttääksesi Euroopan komission (InforEuro) kurssia kuukaudelle { $month }: 1 { $from } = { $rate } { $to }.
expense-rate-invalid = Anna valuuttakurssi, joka on suurempi kuin 0.
expense-rate-unavailable = Automaattista kurssia ei saatavilla - anna se käsin.
expense-delete-title = Poista kulu
expense-delete-message = ”{ $name }” poistetaan pysyvästi. Tätä ei voi perua.
expense-inconsistent-amounts = Summat eivät täsmää
expenses-empty = Ei kuluja
expenses-show-more = Näytä lisää ({ $count } jäljellä)

expense-type-expense = Kulu
expense-type-transfer = Siirto
expense-type-gain = Tulo
expense-type-group = Tyyppi
expense-paid-by = maksoi
expense-sent-by = lähetti

expense-name-required = Nimi vaaditaan.
expense-amount-not-positive = Summan on oltava suurempi kuin 0.
expense-amount-unclear = Epäselvä summa. Tarkista punainen.
expense-no-payer = Valitse vähintään yksi maksaja.
expense-no-debtor = Valitse vähintään yksi velallinen.
expense-invalid-date = Päivämäärä ei kelpaa.
expense-payers-mismatch = Maksajien summa on { $sum }, mikä ei täsmää kulun summaan ({ $total }).
expense-debtors-mismatch = Velallisten summa on { $sum }, mikä ei täsmää kulun summaan ({ $total }).

participants-none = Ei kukaan
participants-everyone = Kaikki ({ $count })
participants-some = { $count } / { $total }
participants-select-all = Valitse kaikki
participants-by-shares = Osuuksittain
split-amounts = Summat
participants-remaining = { $amount } jäljellä
participants-over-by = { $amount } yli
participants-who-paid = Kuka maksoi?
participants-who-received = Kuka sai?
participants-who-transfers = Kuka siirtää?
participants-who-receives = Kuka vastaanottaa?
participants-for-whom = Kenelle?

stats-total-expenses = Kulut yhteensä
stats-my-expenses = Omat kuluni

tab-expenses = Kulut
tab-balance = Saldo
tab-reimbursements = Tasaus
balance-gets-back = Saa takaisin
balance-owes = Velkaa
balance-settled = Tasoissa
reimbursements-empty-title = Kaikki tasattu!
reimbursements-empty-hint = Tasausehdotukset näkyvät tässä, kun tilit eivät täsmää
reimbursement-owes = { $debtor } on velkaa { $creditor }
reimbursement-record = Tasaa
settlement-recorded = Tasaus kirjattu.
reimbursement-pay-with = Maksa
reimbursement-pay-shared-by-title = Jakanut { $name }
reimbursement-pay-check-recipient = Tarkista sovelluksesi näyttämä vastaanottajan nimi ennen lähettämistä.
reimbursement-pay-title = Maksa { $name }
reimbursements-mine-title = Olet velkaa
reimbursements-others-title = Muut takaisinmaksut
copy = Kopioi

user-selection-title = Kuka osallistujista olet?
user-selection-hint = Valitse nimesi listasta.
user-selection-required = Valitse osallistuja.
identity-claimed = Yhdistetty tiliin
identity-claimed-by = { $name } - tili
identity-taken-repick = Toinen tili on lunastanut käyttämäsi osallistujan. Valitse toinen.
participant-gone-repick = Käyttämäsi osallistuja on poistettu projektista. Valitse toinen.

edit-project-title = Muokkaa projektia
edit-project-new-badge = uusi
edit-project-deferred-new-members = uusien jäsenten lisäys
edit-project-deferred-removals = jäsenten poisto
edit-project-offline-deferred = Offline: { $items } otetaan käyttöön, kun yhteys palaa.

export-failed = Vienti epäonnistui: { $reason }

history-expense-added = Kulu lisätty: { $name }
history-expense-edited = Kulua muokattu: { $name }
history-expense-deleted = Kulu poistettu: { $name }
move-expense = Siirrä projektiin
move-expense-title = Siirrä kohteeseen…
move-current = Nykyinen
move-converted = { $currency }, muunnettu kuukauden kurssilla
move-note-personal = Valitset seuraavassa vaiheessa, kuka maksoi ja kenen puolesta. Kulu poistuu Omista kuluista.
move-note-group = Kulu poistuu projektista { $project } kaikilta jäseniltä, ja ryhmän saldo lasketaan uudelleen. Valitset seuraavassa vaiheessa, kuka maksoi ja kenen puolesta.
move-banner = { $from } → { $to }
move-submit = Siirrä
move-done = Kulu siirretty projektiin { $project }
history-expense-moved = Kulu siirretty toiseen projektiin: { $name }
personal-badge = Oma
move-members =
    { $count ->
        [one] { $count } jäsen
       *[other] { $count } jäsentä
    }
history-project-edited = Projektia muokattu: { $name }
history-name-changed = Nimi: ”{ $from }” → ”{ $to }”
history-description-added = Kuvaus lisätty: ”{ $value }”
history-description-removed = Kuvaus poistettu: ”{ $value }”
history-description-changed = Kuvaus: ”{ $from }” → ”{ $to }”

### Sweep

field-amount = Summa
expense-name-placeholder = Ravintola, ruokaostokset…
name-suggestions = Ehdotukset
expense-actions = Kulun toiminnot
expense-your-share = Osuutesi
expense-your-share-value = Osuutesi: { $amount } { $currency }
expense-share-percent = { $percent } %
expense-added-by = Lisännyt { $name }, { $date }
expense-inconsistent-detail = Summat eivät täsmää: maksettu { $paid }, velkaa { $owed }, kulun summa { $total }. Korjaa muokkaamalla kulua.
missing-access-key = Pääsyavain puuttuu. Avaa projekti sen jakolinkin kautta.
filter-all = Kaikki
filter-my-payments = Omat maksuni
filter-my-debts = Omat velkani
expense-filter-group = Suodatin
expenses-search = Hae kuluja
expenses-no-match = Yksikään kulu ei vastaa.
expenses-search-open = Hae
expenses-search-clear = Tyhjennä haku
expenses-search-summary =
    { $count ->
        [one] { $count } tulos
       *[other] { $count } tulosta
    } · { $total } · kaikki kuukaudet
participants-shares-for = Osuudet: { $name }
participants-amount-for = Summa: { $name }
participants-unfix = Avaa summan lukitus: { $name }
reimbursement-add = Lisää tasaus
project-forget = Poista listaltani
project-history-title = Historia
history-kind-add = Lisätty
history-kind-delete = Poistettu
history-kind-edit = Muokattu
export = Vie
export-json = Vie JSON
export-csv = Vie CSV
share-link = Jaa
copy-link = Kopioi linkki
in-app-browser = Jatka omassa selaimessasi: tämä sovellus voi kadottaa projektin.
copy-link-failed = Linkin kopiointi epäonnistui
open-in-app = Avaa sovelluksessa
not-found-title = Sivua ei löydy
not-found-back = Takaisin projekteihin

### Charts

charts-period = Ajanjakso
period-all = Kaikki
period-month = Kuukausi
period-3months = 3 kk
period-year = Vuosi
period-custom = Oma
charts-tab-categories = Luokat
charts-tab-trends = Trendit
charts-total-spent = Käytetty yhteensä
charts-avg-per-person = Keskim. / hlö
charts-expense-count =
    { $count ->
        [one] { $count } kulu
       *[other] { $count } kulua
    }
charts-nothing-to-show = Ei näytettävää
charts-my-share-skipped =
    { $count ->
        [one] 1 projektia ei lasketa - osallistujaa ei valittu tai sen tiedot eivät latautuneet.
       *[other] { $count } projektia ei lasketa - osallistujaa ei valittu tai niiden tiedot eivät latautuneet.
    }

### Categories

category-food = Ruoka
category-transport = Liikenne
category-accommodation = Majoitus
category-leisure = Vapaa-aika
category-shopping = Ostokset
category-services = Palvelut
category-parties-gifts = Juhlat ja lahjat
category-other = Muu
categories-manage = Hallitse luokkia
categories-title = Luokat
categories-yours = Omat luokkasi
categories-builtin = Vakioluokat
categories-add = Lisää luokka
categories-in-parent = luokassa { $parent }
categories-renamed-from = nimetty uudelleen · alun perin { $name }
categories-hidden-hint = piilotettu · kulut näkyvät luokassa { $other }
categories-always-shown = näkyy aina
categories-hidden = Piilotettu
categories-new = Uusi luokka
categories-edit = Muokkaa luokkaa
categories-parent = Lasketaan luokkaan
categories-parent-hint = Kaikkien projektiesi tilastoissa { $name } lasketaan luokkaan { $parent }.
categories-create = Luo
categories-hide = Piilota tämä luokka
categories-hide-hint = Sen kulut näkyvät kaikille jäsenille luokassa { $other }.
categories-delete-title = Poistetaanko ”{ $name }”?
categories-delete-body = Siihen kuuluvat kulut ({ $count }) palaavat luokkaan { $parent }. Yhtään kulua ei poisteta.
categories-delete-body-unknown = Sen kulut palaavat luokkaan { $parent }. Yhtään kulua ei poisteta.
categories-delete-warning = Luokka katoaa kaikilta projektin jäseniltä.
categories-summary-created = Luotu: { $count }
categories-summary-renamed = Nimetty uudelleen: { $count }
categories-summary-hidden = Piilotettu: { $count }
categories-summary-default = Ei omia luokkia
categories-offline = Luokkia voi hallita vain verkossa. Yhdistä uudelleen ja yritä uudestaan.
categories-error-too-many = Projektissa voi olla enintään 20 omaa luokkaa.
categories-error-full = Projekti on saavuttanut luokkien enimmäismäärän.
categories-error-name = Anna luokalle nimi.
categories-error-missing = Luokkaa on muutettu sillä välin. Sulje ja yritä uudelleen.
history-category-created = Luokka luotu: { $name }
history-category-edited = Luokkaa muokattu: { $name }
history-category-deleted = Luokka poistettu: { $name }
default-shares-title = Oletusjako
default-shares-caption = Oletusosuudet kulua lisättäessä
default-shares-less = Yksi osuus vähemmän: { $name }
default-shares-more = Yksi osuus lisää: { $name }
default-shares-count =
    { $count ->
        [one] { $count } osuus
       *[other] { $count } osuutta
    }
charts-project = Projekti
charts-all-projects = Kaikki projektit
charts-date-from = Alkaen
charts-date-to = Päättyen
charts-total = Yhteensä
charts-tab-people = Henkilöt
charts-tab-projects = Projektit
charts-scope = Kenen kulut
charts-scope-group = Ryhmä
charts-scope-me = Minä
charts-currency = Valuutta
charts-my-share = Osuuteni
charts-share-of-total = { $pct } % summasta { $total }
charts-i-paid = Maksoin
charts-paid-more = { $amount } enemmän kuin osuuteni
charts-paid-less = { $amount } vähemmän kuin osuuteni
charts-paid-even = Täsmälleen osuuteni
charts-part-title = Osuutesi kustakin luokasta
charts-part-desc = Harmaa on ryhmän kulutus, väri sinun osuutesi.
charts-breakdown-title = Jakauma luokittain
charts-breakdown-desc = Napauta siivua tai riviä nähdäksesi kulut.
charts-of-total = { $amount } / { $total }
charts-show-all = Näytä kaikki ({ $count })
charts-show-less = Näytä vähemmän
charts-spend-title = Kulut ajan mittaan
charts-group-by = Ryhmittele
bucket-day = Päivä
bucket-week = Viikko
bucket-month = Kuukausi
charts-avg = ka.
charts-cat-title-day = { $category }, päivä päivältä
charts-cat-title-week = { $category }, viikko viikolta
charts-cat-title-month = { $category }, kuukausi kuukaudelta
charts-cat-desc = Valitse luokka seurataksesi sitä ajan mittaan.
charts-running-title = Kertymä
charts-running-desc = Alkaen { $date }.
charts-avg-per-day = { $amount } / päivä keskimäärin
charts-avg-per-week = { $amount } / viikko keskimäärin
charts-avg-per-month = { $amount } / kuukausi keskimäärin
charts-people-title = Kuka kantoi ryhmää
charts-people-desc = Mitä kukin maksoi, rinnalla mitä hän kulutti.
charts-paid = Maksettu
charts-fair-share = Reilu osuus
charts-you = (sinä)
charts-net-more = maksoi enemmän
charts-net-less = maksoi vähemmän
charts-balance-title = Saldosi ajan mittaan
charts-balance-desc = Viivan yläpuolella ryhmä on sinulle velkaa. Alapuolella sinä olet velkaa ryhmälle.
charts-owed = Saat
charts-owe = Olet velkaa
charts-projects-title = Osuutesi projekteittain
charts-projects-desc = Summat pidetään valuutoittain.
history-empty = Ei tapahtumia
history-by = { $name }
not-found-hint = Sivua ei ole olemassa, tai se on siirretty.
payers-title-paid-by = Maksaja
payers-title-sender = Lähettäjä
payers-title-received-by = Vastaanottaja
gain-rule-notice = Tästä lähtien tulon saaja on muille velkaa heidän osuutensa. Tämän ryhmän saldot ovat muuttuneet, ja tasattu ryhmä voi taas näyttää velkoja: tasaa ne siirrolla.
gain-rule-notice-dismiss = Selvä
debtors-title-debtors = Velalliset
debtors-title-recipients = Vastaanottajat
debtors-title-beneficiaries = Edunsaajat
debtors-title-for = Kenelle
debtors-title-recipient = Vastaanottaja
expense-split-between = jaettu { $count } kesken
expense-people =
    { $count ->
        [one] { $count } henkilö
       *[other] { $count } henkilöä
    }

### Welcome

welcome-title = Kirjanpitosi ei kuulu kenellekään muulle.
welcome-subtitle = Jaa kulut kavereiden kesken.
welcome-note = Ilmainen. Tiliä ei tarvita. Ei mainoksia.
welcome-link-title = Yksi linkki, ja kaikki ovat mukana.
welcome-link-body = Kenenkään ei tarvitse luoda tiliä.
welcome-link-account = Tili? Ei koskaan pakollinen. Sillä löydät projektisi toiselta laitteelta, kutsut kavereita sovelluksesta ja jaat maksutietosi.
welcome-demo-project = Viikonloppu Lyonissa
welcome-private-title = Kukaan ei voi lukea tilejäsi. Emme edes me.
welcome-private-body = Nimet, summat, projektit: kaikki salataan laitteellasi. Vain sinulla on avain.
welcome-private-names = Nimet
welcome-private-amounts = Summat
welcome-private-projects = Projektit
welcome-scan-title = Ota kuitista kuva.
welcome-scan-body = Summa, päivämäärä ja luokka täyttyvät itsestään. Kaikki tapahtuu puhelimessasi. Kuvaa ei säilytetä.
welcome-eu-title = 100 % eurooppalainen
welcome-no-ads = Ei mainoksia
welcome-no-trackers = Ei seurantaa
welcome-step = Vaihe { $current }/{ $total }
welcome-next = Seuraava
welcome-skip = Ohita
welcome-start = Aloita
welcome-how-it-works = Miten se tarkalleen toimii?

### Help

help-intro = Yleinen kysymys? Napauta avataksesi vastauksen.
help-create-project-q = Miten luon projektin?
help-create-project-a = Napauta aloitusnäytön alareunan +-painiketta. Anna projektille nimi, valitse valuutta, ja valmista.
help-add-participants-q = Miten lisään osallistujia?
help-add-participants-a = Avaa projekti ja lisää osallistujat jäsenlistasta. Jokainen osallistuja voi maksaa kulun tai olla siitä velkaa.
help-share-project-q = Miten jaan projektin?
help-share-project-a = Jaa projektin URL-osoite (osoitepalkissa oleva). Kuka tahansa linkin saanut voi katsella ja muokata projektia.
help-add-expense-q = Miten lisään kulun?
help-add-expense-a = Napauta projektissa +, anna summa, kerro kuka maksoi ja keiden kesken jaetaan. Voit myös valita muun päivämäärän kuin tämän päivän.
help-types-q = Mitä eroa on kululla, siirrolla ja tulolla?
help-types-expense = - yhden henkilön tekemä osto, joka jaetaan usean kesken.
help-types-transfer = - takaisinmaksu henkilöltä toiselle, ilman jakoa.
help-types-gain = - saatu raha (hyvitys, lahja), joka kuuluu usealle henkilölle: sen saanut on muille velkaa heidän osuutensa.
help-gain-filter-q = Mistä löydän tulon suodattimista?
help-gain-filter-a = Saamasi tulo on kohdassa ”Omat velkani”: olet muille velkaa heidän osuutensa. Tulo, josta sinulla on osuus, on kohdassa ”Omat maksuni”.
help-past-date-q = Voinko päivätä kulun menneisyyteen?
help-past-date-a = Kyllä, päivämääräkenttä on vapaa. Kirjauksen luontiaika tallennetaan erikseen.
help-who-owes-q = Miten Counted laskee, kuka on velkaa ja kenelle?
help-who-owes-a = Counted laskee jokaisen osallistujan nettosaldon (mitä hän maksoi miinus mitä hän on velkaa) ja ehdottaa sitten lyhimmän siirtosarjan, joka tasaa kaikki.
help-minimal-transfers-q = Miksi ehdotettujen siirtojen määrä on minimaalinen?
help-minimal-transfers-a = Algoritmi yhdistää ensin saldot, jotka kumoavat toisensa tarkalleen, ja käy sitten loput läpi suurimmasta velkojasta suurimpaan velalliseen. Tulos: vähemmän siirtoja kaiken tasaamiseen.
help-import-tricount-q = Miten tuon projektin Tricountista?
help-import-tricount-a = Napauta aloitusnäytön alareunan ”+”-painiketta ja sitten
help-import-tricount-b = Liitä tuotavan Tricountin jakolinkki.
help-import-json-q = Miten tuon kuluja toisesta sovelluksesta tai laskentataulukosta?
help-import-json-a = Counted lukee tuontimuotoonsa tehdyn JSON-tiedoston, ja tekoälyavustaja osaa kirjoittaa sellaisen melkein mistä tahansa. Napauta ”+”, sitten ”Tuo projekti” ja ”Kopioi kehote tekoälyavustajalle”, tai valitse tiedosto, joka sinulla jo on.
help-encryption-q = Onko tietoni salattu?
help-encryption-a = Kyllä. Counted yhdistää kaksi takuuta:
help-encryption-e2ee-term = Päästä päähän -salaus
help-encryption-e2ee-def = - kaikki sinun ja palvelimen välillä kulkee salattuna.
help-encryption-zero-term = Nollapääsy
help-encryption-zero-def = - salaat tiedot ennen lähettämistä, ja palvelin tallentaa vain salattua tekstiä. Meillä ei ole keinoa lukea sitä.
help-encryption-see = Lisätietoja:
help-forgot-password-q = Mitä tapahtuu, jos unohdan salasanani?
help-forgot-password-warning = Kukaan ei voi palauttaa sitä puolestasi.
help-forgot-password-a = Salasanasi suojaa salausavaimiasi, eikä sitä koskaan lähetetä meille: kukaan - emme mekään - ei voi purkaa projektiesi salausta puolestasi. Säilytä se turvassa, mieluiten salasanojen hallintaohjelmassa.
help-forgot-password-recovery = Asetuksista tehdyllä palautusavaimella valitset uuden salasanan ja saat kaiken takaisin. Ilman palautusavainta unohtunut salasana poistaa asetuksesi, maksutietosi ja kavereiden koodit.
help-archive-delete-q = Miten arkistoin tai poistan projektin?
help-archive-delete-a = Avaa projektin näytöllä valikko ja valitse
help-archive-delete-b = piilottaaksesi sen säilyttäen. Projekti poistetaan lopullisesti, kun sen viimeinen jäsen poistuu.
help-delete-account-q = Miten poistan tilini?
help-delete-account-a = Avaa Asetukset ja käytä ”Poista tilini”. Se tapahtuu heti, eikä sitä voi perua.
help-contact = Muuta kysyttävää? Kirjoita meille osoitteeseen

# Receipt scanning (mobile only)
expense-scan = Skannaa kuitti
scan-in-progress = Luetaan kuittia…
scan-error-capture = Kuvan ottaminen ei onnistunut. Yritä uudelleen tai syötä kulu käsin.
scan-error-unreadable = Kuitista ei löytynyt mitään luettavaa. Syötä kulu käsin.
scan-check-amount = Tarkista loppusumma - se ei ollut selkeästi painettu.
scan-take-photo = Ota kuva
scan-choose-photo = Valitse kuva
expense-converted-from = Maksettu { $amount } { $from } · 1 { $from } = { $rate } { $to }
project-currency = Valuutta
project-currency-locked = Valuutta lukitaan projektia luotaessa.
currency-search = Hae valuuttaa

update-required-title = Päivitys vaaditaan
update-required-body = Tämä Counted-versio on liian vanha keskustellakseen palvelimen kanssa. Päivitä se jatkaaksesi sovelluksen käyttöä.
update-required-button = Päivitä

notifications-label = Ilmoitukset
notifications-title = Ilmoitukset
notifications-empty = Ei uutta
notifications-reminder = Olet velkaa { $amount } projektissa { $project }

friends-title = Kaverit
friends-signedout-title = Kutsu kaverit ilman linkkiä
friends-add-title = Lisää kaveri
friends-add-from-project = Lisää kaveriksi
friends-status-friend = Kavereita
friends-status-sent = Lähetetty
friends-request-sent = Pyyntö lähetetty
friends-no-account-key = Kirjaudu uudelleen hallitaksesi kavereitasi tällä laitteella.
friends-incoming-title = Pyynnöt
friends-accept = Hyväksy
friends-decline = Hylkää
friends-list-title = Kaverini
friends-remove = Poista
friends-remove-confirm-title = Poista kaveri
friends-remove-confirm-message = { $email } ei ole enää kavereissasi, etkä sinä hänen. Kumpi tahansa voi lähettää uuden pyynnön myöhemmin.
friends-no-key = Ei vielä valmis
friends-key-mismatch = Palvelin lähetti tilillesi julkisen avaimen, joka ei vastaa yksityistä avaintasi. Turvakoodisi on piilotettu ja kutsut ovat pois päältä tällä laitteella: joku saattaa peukaloida palvelinta.
keypair-mismatch = Palvelimen tilillesi lähettämät avaimet eivät vastaa tämän laitteen avaimia. Kutsut ja avaimen vaihdot ovat täällä pois käytöstä, kunnes ne vastaavat: joku saattaa peukaloida palvelinta.
friends-outgoing-title = Lähetetyt
friends-notify = Kerro viestillä
friends-notify-message = Siirryn Countediin yhteisiä kulujamme varten. Ilmainen rekisteröityminen osoitteessa https://counted.fr sähköpostiosoitteella { $email }: kaveripyyntöni odottaa siellä.
friends-notify-copied = Viesti kopioitu
friends-notify-copy-failed = Viestin kopiointi epäonnistui
guests-hint-later = Myöhemmin
invite-friends-title = Kutsu kavereita
invite-friends-hint = Projektin avain salataan jokaiselle kaverille tällä laitteella. Palvelin ei koskaan näe sitä.
invite-friends-empty = Ei vielä kutsuttavia kavereita.
invite-friends-button = Kutsu
invite-sent = { $count ->
    [one] Kutsu lähetetty
   *[other] { $count } kutsua lähetetty
}
invitation-badge = Kutsu
invitation-to = Liity projektiin ”{ $name }”
invitation-to-unnamed = Liity projektiin
invitation-unreadable = Tätä kutsua ei voi avata tällä laitteella
invitation-from = Lähettäjä { $email }
invitation-accept = Liity
invitation-decline = Hylkää

# Participants in the create and edit modals, and the "who are you?" picker - see
# docs/plans/friends.md §11.
participants-you-badge = Sinä
participants-others = Muut osallistujat
participants-removed = Poistetut
participant-restore = Palauta
participants-duplicate = ”{ $name }” on jo listalla.
participants-input-label = Lisää kaveri tai kirjoita nimi
participants-input-placeholder = Kaveri tai mikä tahansa nimi
participants-suggest-friend = Kaveri · liittyy nimellä ”{ $name }”, saa kutsun
participants-suggest-not-ready = Kaveri · ei vielä valmis
participants-suggest-guest = Lisää ”{ $text }”
participants-suggest-guest-sub = Vieras
participants-friends = Kaverisi
participants-all-friends = Kaikki kaverit
participants-invite-badge = Kutsu
participants-guest-badge = Vieras
participants-rename = Nimeä { $name } uudelleen
participants-remove = Poista { $name }
participants-rename-label = Uusi nimi
participants-rename-save = Tallenna nimi
participants-rename-hint = Nimi, jonka kaikki näkevät tässä projektissa. Kutsu menee edelleen osoitteeseen { $email }.
participants-invited-badge = Kutsuttu
participants-invited-sub = { $email } · ei vielä hyväksytty
participants-invited-pending = Kutsua ei ole vielä hyväksytty
participants-unlinked = Ei yhdistetty tiliin
add-project-create-invite = Luo ja kutsu { $count }
edit-project-save-invite = Tallenna ja kutsu { $count }
edit-project-you-are = Tässä projektissa olet { $name }
edit-project-no-identity = Et ole vielä valinnut, kuka olet
edit-project-switch = Vaihda
edit-project-choose = Valitse
invite-failed = Näitä kutsuja ei voitu lähettää: { $emails }
invite-waiting = Näiden ystävien täytyy avata Counted kerran, ennen kuin heidät voi kutsua: { $emails }
key-offer-title = Avataanko { $name }?
key-offer-body = Sait uuden pääsyn tähän projektiin. Hyväksy se, jos se tulee joltakulta, jonka tunnet.
key-offer-use = Avaa
invite-again = Kutsu uudelleen
friend-picker-title = Lisää kavereita
user-selection-invited-hint = { $email } kutsui sinut projektiin ”{ $project }”.
user-selection-suggested = Ehdotettu
user-selection-suggested-sub = { $email } lisäsi sinut tällä nimellä
user-selection-confirm-as = Olen { $name }
user-selection-missing = Eikö nimeäsi ole tässä? Pyydä osallistujaa lisäämään sinut projektin asetuksissa.

## Toistuvat kulut

repeat-label = Toista
repeat-none = Ei toistu
repeat-weekly = Joka viikko
repeat-biweekly = Joka toinen viikko
repeat-monthly = Joka kuukausi
repeat-quarterly = 3 kuukauden välein
repeat-yearly = Joka vuosi
repeat-every-weeks = { $count } viikon välein
repeat-every-months = { $count } kuukauden välein
repeat-every-years = { $count } vuoden välein
repeat-custom = Mukautettu…
repeat-every = Välein:
repeat-unit-weeks = viikkoa
repeat-unit-months = kuukautta
repeat-unit-years = vuotta
repeat-on-weekday = päivänä { $weekday }
repeat-on-day = kuun { $day }. päivä
repeat-on-day-month = { $day }. { $month }
repeat-month-end = Lyhyempinä kuukausina se osuu kuun viimeiseen päivään.
repeat-ends = Päättyy
repeat-ends-never = Ei koskaan
repeat-ends-on = Päivämääränä
repeat-ends-after = Kertojen jälkeen
repeat-fewer = Vähemmän
repeat-more = Enemmän
repeat-last-on = viimeinen { $date }
repeat-variable = Summa vaihtelee joka kerta
repeat-variable-hint = Jokainen lisätään viimeisimmällä summalla ja merkitään ”vahvistettavaksi”.
repeat-done = Valmis
repeat-no-end = Ei päättymistä
repeat-until = { $date } asti
repeat-occurrences = Kertoja: { $count }
repeat-offline = Vaatii yhteyden. Itse kulun voi silti lisätä.
repeat-foreign = Toistuu summalla { $amount } { $currency }, muunnettuna kerran tämän päivän kurssilla. Saat varoituksen, jos kurssi muuttuu yli 5 %.
repeat-backfill = Alkaa menneisyydestä. Nyt lisättävät kulut: { $count }.
add-and-repeat = Lisää ja toista
weekday-1 = maanantai
weekday-2 = tiistai
weekday-3 = keskiviikko
weekday-4 = torstai
weekday-5 = perjantai
weekday-6 = lauantai
weekday-7 = sunnuntai
recurring-title = Toistuvat kulut
recurring-strip = Toistuvat kulut: { $count }
recurring-next = Seuraava: { $name }, { $date }
recurring-to-confirm = Vahvistettavia: { $count }
recurring-per-month = Kuukaudessa, noin
recurring-your-share = Sinun osuutesi
recurring-active = Aktiiviset
recurring-paused = Keskeytetyt
recurring-finished = Päättyneet
recurring-paid-by = maksaja { $name }
recurring-next-on = Seuraava { $date }
recurring-progress = { $done }/{ $total }
recurring-rate-badge = Kurssi muuttunut { $percent } %
recurring-empty = Mikään ei vielä toistu. Valitse ”Toista”, kun lisäät kulun: vuokra, tilaukset, laskut.
recurring-next-ones = Tulevat
recurring-added-so-far = Lisätty tähän mennessä
recurring-set-up-by = Luonut
recurring-pause = Keskeytä
recurring-resume = Jatka
recurring-stop = Lopeta toisto
recurring-stop-title = Lopetetaanko ”{ $name }”?
recurring-stop-message = Se ei enää toistu. Jo lisätyt kulut säilyvät.
recurring-resume-title = Jatketaanko ”{ $name }”?
recurring-resume-message = Seuraava { $date }. Tauon aikana väliin jääneitä päiviä ei lisätä.
recurring-edit-title = Muokkaa toistuvaa kulua
recurring-edit-banner = Muutokset koskevat { $date } alkaen. Jo lisätyt kulut pysyvät ennallaan.
recurring-next-on-label = Seuraava
recurring-next-too-early = Seuraavan päivän on oltava viimeksi lisätyn kulun jälkeen.
recurring-use-stop = Lopeta se toistuvan kulun kohdasta ”Lopeta toisto”.
recurring-drift = Valuutan { $currency } kurssi on muuttunut { $percent } % luomisen jälkeen. Jokainen lisätään yhä summalla { $amount } { $project_currency } (1 { $currency } = { $rate }). Tämän päivän kurssilla se olisi { $today_amount } { $project_currency }.
recurring-use-rate = Käytä tämän päivän kurssia
recurring-keep = Pidä { $amount } { $currency }
recurring-added = Lisätyt toistuvat kulut: { $count }
recurring-blocks-removal = Osallistujaa { $name } ei voi vielä poistaa: mukana kuluissa { $rules }. Poista { $name } niistä tai lopeta ne ja tallenna uudelleen.
history-recurring-added = Lisätty automaattisesti: { $name } ({ $date })
history-recurring-created = Toistuva kulu luotu: { $name }
history-recurring-edited = Toistuvaa kulua muokattu: { $name }
history-recurring-paused = Toistuva kulu keskeytetty: { $name }
history-recurring-resumed = Toistuvaa kulua jatkettu: { $name }
history-recurring-stopped = Toistuva kulu lopetettu: { $name }
occurrence-recurring = Toistuva kulu
occurrence-auto = Lisätty automaattisesti toistuvasta kulusta.
occurrence-auto-next = Lisätty automaattisesti toistuvasta kulusta. Seuraava { $date }.
occurrence-auto-stopped = Lisätty automaattisesti toistuvasta kulusta, joka on sittemmin lopetettu.
occurrence-manage = Hallitse
estimate-badge = Vahvistettava
planned-badge = Suunniteltu
catch-up-add = Lisää { $day }
evening-reminder-offer = Muistutus kello { $time }?
evening-reminder-no = Ei kiitos
evening-reminder-yes = Kyllä
evening-reminder-title = Iltamuistutus
evening-reminder-time = Muistutuksen aika
evening-reminder-text = Menoja tänään?
category-parts-title = Useita luokkia
category-parts-single = Vain yksi
category-parts-add = Luokka
category-parts-too-much = Luokkien summa on vähintään koko summa.
category-parts-row = { $category } · { $count } luokkaa
wallets-title = Kortit ja tilit
wallets-unspecified = Ei määritetty
wallets-groups = Ryhmät
wallets-error-too-many = Enintään kahdeksan: arkistoi ensin yksi.
wallet-sheet-title = Kortti tai tili
wallet-deferred = Kuukausiveloitus
wallet-debit-day = Veloituspäivä
wallet-debit-on = Veloitetaan { $day }. { $month }
wallet-paid-with = Maksuväline
wallet-archive = Arkistoi
wallets-offline = Kortteja ja tilejä voi hallita vain verkossa. Yhdistä uudelleen ja yritä uudestaan.
wallets-error-name = Anna nimi.
wallets-error-missing = Tätä on muutettu sillä välin. Sulje ja yritä uudelleen.
history-wallet-added = Kortti tai tili lisätty: { $name }
history-wallet-edited = Kortti tai tili muokattu: { $name }
history-wallet-archived = Kortti tai tili arkistoitu: { $name }
expense-pending = Odottaa
estimate-title = Summa vahvistettava.
estimate-body = Lisätty edellisellä summalla. Syötä oikea summa, kun se selviää.
estimate-confirm = Vahvista summa
apply-to = Koskee
apply-this-only = Vain tätä kulua
apply-and-next = Tätä ja seuraavia
apply-and-next-hint = Toistuva kulu muuttuu { $date } alkaen
apply-rule-failed = Kulu tallennettiin, mutta toistuvaa kulua ei muutettu.
occurrence-delete-message = ”{ $name }” ({ $date }) poistetaan pysyvästi. Toisto jatkuu, eikä tämä päivä palaa.
occurrence-delete-one = Poista vain tämä
occurrence-delete-stop = Poista ja lopeta toisto
error-recurring-clock = Tämän laitteen kello on edellä. Tarkista päivämäärä ja aika.
error-recurring-not-found = Tätä toistuvaa kulua ei ole enää olemassa.
error-recurring-stale = Joku muutti tätä toistuvaa kulua sillä välin. Se on ladattu uudelleen: tarkista se ja tallenna uudelleen.
error-too-many-recurring = Projektissa on jo 50 toistuvaa kulua. Lopeta jokin tarpeeton lisätäksesi uuden.
error-user-in-recurring = Osallistuja on mukana toistuvassa kulussa. Poista osallistuja siitä tai lopeta kulu ensin.

home-owed-to-you = Sinulle velkaa
home-you-owe = Olet velkaa
home-details-show = Näytä erittely
home-details-hide = Piilota erittely
home-all-settled = Kaikki on selvitetty
home-pay = Maksa
home-remind = Muistuta
home-remind-message = Pieni muistutus: projektissa { $project } on vielä maksamattomia korvauksia.
home-remind-sent = Muistutus lähetetty
home-row-owed = sinulle velkaa
home-row-owe = olet velkaa
home-row-settled = Selvitetty
home-row-quits = Olet sujut
home-row-pending =
    { $count ->
        [one] { $count } takaisinmaksu avoinna
       *[other] { $count } takaisinmaksua avoinna
    }
home-totals-partial = Ilman projekteja, joilla ei ole vaihtokurssia
error-account-key-changed = Tilisi avain vaihtui toisella laitteella. Kirjaudu uudelleen jatkaaksesi.
settings-security = Turvallisuus
settings-change-password-hint = Projektisi ja tietosi pysyvät ennallaan. Muut laitteesi kirjataan ulos.
change-password-title = Vaihda salasanasi
change-password-current = Nykyinen salasana
change-password-new = Uusi salasana
change-password-confirm = Vahvista uusi salasana
change-password-mismatch = Uudet salasanat eivät täsmää.
change-password-submit = Vaihda salasana
change-password-submitting = Vaihdetaan…
change-password-done = Salasana vaihdettu. Muut laitteesi kirjattiin ulos.
error-rotation-incomplete = Tilisi muuttui tämän aikana. Yritä uudelleen.
error-key-lifecycle-unavailable = Ei vielä käytettävissä: kaikkien täytyy ensin päivittää sovellus uusimpaan versioon.
compromised-title = Vaihda salasana ja avaimet
compromised-body = Salasanasi ja tilisi avaimet vaihdetaan, ja kaikki muut laitteet kirjataan ulos. Ystäväsi näkevät turvakoodisi vaihtuvan: vertailkaa sitä uudelleen.
compromised-switch = Salasanani on ehkä vaarantunut
compromised-switch-hint = Vaihtaa myös tilisi avaimet.
compromised-recovery-note = Saat uuden palautusavaimen.
compromised-submit = Vaihda salasana ja avaimet
compromised-done = Salasana ja tilin avaimet vaihdettu. Pyydä ystäviäsi vertaamaan uutta turvakoodiasi.
friends-code-matches = Koodi täsmää
friends-code-trusted = Koodi vahvistettu.
settings-recovery-key = Palautusavain
settings-recovery-key-pending = Uusi avain korvaa sen { $when }. Etkö se ollut sinä? Peru se nykyisellä avaimellasi.
settings-recovery-key-pending-new = Uusi avaimesi on voimassa { $when } alkaen.
recovery-key-cancel-replacement = Peru uusi avain
recovery-key-title = Palautusavaimesi
recovery-key-body = Kirjoita se ylös tai tallenna paikkaan, johon vain sinä pääset. Counted ei voi näyttää sitä uudelleen eikä palauttaa sitä puolestasi.
recovery-key-copy = Kopioi
recovery-key-copied = Kopioitu
recovery-key-save = Tallenna tiedostona
recovery-key-print = Tulosta
recovery-key-next = Jatka
recovery-key-confirm-last = Tarkista, että kopioit avaimen oikein, kirjoittamalla sen 4 viimeistä merkkiä.
recovery-key-confirm-mismatch = Merkit eivät täsmää. Tarkista ne ja yritä uudelleen.
recovery-key-password-body = Tallenna avain tiliisi syöttämällä salasanasi.
recovery-key-submit = Tallenna avain
recovery-key-done = Palautusavain tallennettu.
recovery-key-replacement-done = Uusi avain tallennettu. Se korvaa nykyisen 72 tunnin kuluttua; siihen asti nykyinen toimii.
recovery-key-field = Palautusavain
recovery-key-file-intro = Countedin palautusavain
recovery-key-cancel-done = Uusi avain on peruttu.
recovery-check-body = Kirjoita tai liitä palautusavaimesi kerran.
recovery-check-open-file = Avaa tiedosto
recovery-check-done = Valmis
compromised-new-key = Tallenna uusi palautusavaimesi nyt: se korvaa vanhan.
pending-reset-title = Nollausta pyydetty
pending-reset-body = Se tulee voimaan { $when }. Etkö se ollut sinä? Peru se salasanallasi.
pending-reset-cancel = Peru nollaus
pending-reset-cancelled = Nollaus on peruttu.
undelivered-notice-title = Turvaviestiä ei lähetetty
undelivered-password-changed = Salasanasi vaihdettiin
undelivered-recovery-key-set = Palautusavain luotu
undelivered-recovery-key-replacement = Uutta palautusavainta pyydetty
undelivered-reset-requested = Tilin nollausta pyydetty
undelivered-reset-cancelled = Nollaus peruttu
undelivered-account-recovered = Tili palautettu
undelivered-reset-undone = Tili ennallaan
undelivered-account-disabled = Tili poistettu käytöstä
login-forgot = Unohtuiko salasana?
forgot-title = Unohtunut salasana
forgot-body = Syötä sähköpostiosoitteesi. Jos sillä on tili, lähetämme linkin uuden salasanan valintaan.
forgot-submit = Lähetä linkki
forgot-sent = Jos osoitteella on tili, linkki on matkalla. Se vanhenee 24 tunnissa.
reset-title = Palauta tilisi
reset-with-key-body = Syötä palautusavaimesi ja uusi salasana: kaikki palaa ennalleen.
reset-submit-key = Palauta tilini
reset-no-key = Minulla ei ole palautusavainta
reset-without-key-title = Nollaa ilman palautusavainta
reset-without-key-body = Tilisi alkaa alusta uudella salasanalla 72 tunnin kuluttua. Projektisi palaavat laitteistasi ja jakolinkeistä; asetuksesi, maksutietosi ja ystävien koodit eivät. Siihen asti nykyinen salasanasi toimii ja voi perua nollauksen.
reset-name = Nimesi
reset-submit-request = Nollaa tilini
reset-requested = Valmis. Uusi salasanasi toimii { $when } alkaen. Siihen asti nykyinen salasana toimii ja voi perua sen.
reset-pending-already = Nollaus odottaa jo { $when } asti. Uusi pyyntö aloittaa 72 tuntia alusta.
recovered-done = Tilisi on palautettu. Muut laitteesi kirjattiin ulos.
session-ended = Istunto päättyi. Kirjaudu uudelleen: projektisi ovat yhä tallessa.
login-reset-undoable = Tämä salasana korvattiin nollauksella viimeisten 30 päivän aikana. Jos et pyytänyt sitä, peru se: tilisi palaa ennalleen.
login-undo-reset = Peru nollaus
reset-undone = Nollaus on peruttu. Tilisi on ennallaan.
error-reset-pending = Uusi salasana toimii, kun nollaus tulee voimaan, 72 tuntia pyynnön jälkeen.
error-reset-blocks-key-change = Tämän tilin nollaus odottaa. Tämä muutos toimii taas, kun nollaus tulee voimaan tai perutaan.
error-account-disabled = Tili poistettiin pian nollauksen jälkeen ja odottaa pyyhkimistä. Aiempi salasana voi yhä perua nollauksen.
error-deletion-held = Nollaus tai avaimen vaihto odottaa. Jos haluat poistaa nyt, syötä palautusavain, joka sinulla oli ennen sitä.
error-recovery-key-invalid = Tämä palautusavain ei avaa tätä tiliä.
error-recovery-key-held = Tämä uusi avain ei ole vielä käytössä.
error-project-key-required = Projekti tarvitsee avaimensa. Avaa se uudelleen jakolinkistä.
names-or = { $first } tai { $last }
participants-admin-badge = Ylläpitäjä
edit-project-succession = Jos viimeinen ylläpitäjä lähtee projektista, ylläpitäjäksi tulee pisimpään mukana ollut jäsen, jolla on tili.
member-sheet-account = Jäsen, jolla on tili
member-actions = Toiminnot: { $name }
member-make-admin = Tee ylläpitäjäksi
member-make-admin-hint = Voi sitten vaihtaa projektin avaimen ja poistaa jonkun.
member-made-admin = { $name } on nyt ylläpitäjä.
group-security = Projektin turvallisuus
group-security-admin = Projektin turvallisuus · olet ylläpitäjä
group-rotate = Vaihda projektin avain
group-rotate-hint = Jos projektin linkki on vuotanut: vanhan linkin haltijat menettävät pääsyn projektiin.
group-remove = Poista joku projektista
group-remove-hint = Poistaa pääsyn ja vaihtaa avaimen samalla kertaa.
group-admins-only = Vain ylläpitäjille.
group-admins-only-account = Vain ylläpitäjille, joilla on tili.
group-ask-admin = Kysy projektin ylläpitäjältä: { $names }.
group-ask-admins = Kysy projektin ylläpitäjiltä: { $names }.
group-ask-an-admin = Kysy joltakulta projektin ylläpitäjältä.
group-with-account = Tilin kanssa
group-free = Ilmainen
group-sign-in-hint = Projektin ylläpitäjä ({ $names }) voi sitten antaa sinulle roolin.
group-sign-in-hint-any = Projektin ylläpitäjä voi sitten antaa sinulle roolin.
group-no-admin = Projektilla ei ole ylläpitäjää, joten sen avainta ei voi vaihtaa.
group-hide = Piilota joku
group-hide-hint = Piilottaa hänet listoista poistamatta pääsyä: linkki ja avain toimivat yhä.
group-recreate-hint = Projektilla ei ole ylläpitäjää. Jos haluat poistaa jonkun, luo uusi projekti.
group-recreate = Luo uusi projekti
group-no-admin-yet = Projektilla ei ole vielä ylläpitäjää.
group-creator-hint = Vain sinä voit tulla tämän projektin ylläpitäjäksi luomalla tilin.
group-creator-elsewhere-hint = Vain projektin luonut henkilö voi tulla sen ylläpitäjäksi luomalla tilin. Muuten luo uusi projekti, jos haluat poistaa jonkun.
member-revoke-admin = Poista ylläpitäjän rooli
member-revoke-admin-hint = Ei voi enää vaihtaa projektin avainta eikä poistaa ketään.
member-revoked-admin = { $name } ei ole enää ylläpitäjä.
member-step-down = Lopeta ylläpitäjänä
member-step-down-hint = Et voi enää vaihtaa projektin avainta etkä poistaa ketään.
member-stepped-down = Et ole enää ylläpitäjä.
member-remove = Poista projektista
member-remove-hint = Vaihtaa projektin avaimen: { $name } ei voi enää lukea mitään uutta.
member-hide = Piilota listoista
error-user-not-admin = Tämä jäsen ei ole ylläpitäjä.
error-creator-proof-invalid = Tämä laite ei luonut tätä projektia.
error-project-has-admin = Projektilla on jo ylläpitäjä.
error-stale-rev = Tätä muutettiin sillä välin toisella laitteella. Yritä uudelleen.
error-rev-required = Tämän muutoksen tallentamiseen tarvitaan sovelluksen uudempi versio. Päivitä sovellus.
participants-reloaded = Joku muutti osallistujia sillä välin. Ne on ladattu uudelleen: tarkista ne ja tallenna uudelleen.
participants-reload-unreadable = Joitakin osallistujia ei voi lukea tällä laitteella, joten osallistujien muutoksia ei tallennettu. Avaa projekti uudelleen.
error-not-project-admin = Vain projektin ylläpitäjät voivat tehdä tämän.
error-user-not-claimed = Tällä osallistujalla ei ole tiliä, joten hän ei voi olla ylläpitäjä.
error-project-key-rotated = Projektin avain vaihtui. Pyydä uusi linkki joltakulta jäseneltä.
error-project-rotating = Projektin avainta vaihdetaan. Yritä hetken päästä uudelleen.
error-rotation-expired = Avaimen vaihto kesti liian kauan ja peruttiin. Aloita alusta.
error-rotation-rows-changed = Projekti muuttui avaimen vaihdon aikana. Aloita alusta.
project-rotated-title = Sinulla ei ole enää pääsyä tähän projektiin
project-rotated-body = Ylläpitäjä vaihtoi tämän projektin avaimen. Pyydä häneltä uusi linkki.
store-locked-title = Tallennetut tietosi ovat lukossa
store-locked-body = Counted ei voinut avata tähän puhelimeen tallennettuja tietoja. Avaa puhelimen lukitus ja yritä uudelleen.
store-lost-title = Tämä puhelin on kadottanut tietojensa avaimen
store-lost-body = Counted ei voi enää avata tähän puhelimeen tallennettuja tietoja. Palauta se aloittaaksesi alusta: tiliisi tallennetut projektit palaavat, kun kirjaudut sisään.
store-retry = Yritä uudelleen
store-reset = Palauta tämä puhelin
store-reset-warning = Projektit, joita ei ole tallennettu tilille, menetetään lopullisesti.
store-reset-confirm = Palauta ja menetä ne
store-memory-title = Tämä puhelin ei pysty suojaamaan tietojasi
store-memory-body = Counted ei tallenna siihen mitään. Kirjaudu sisään aina kun avaat sovelluksen, niin projektisi ovat siellä.
set-aside-title = Puuttuvia projekteja löytyi: { $count }
set-aside-delete-title = Poistetaanko nämä projektit?
set-aside-delete-message = Tämä laite menettää ne lopullisesti.
project-rotated-open-link = Avaa linkki
rotation-remove-title = Poistetaanko { $name } projektista?
rotation-rotate-title = Vaihdetaanko projektin avain?
rotation-remove-body = Jäsenen poistaminen tarkoittaa uuden avaimen luomista. Uusi linkki pitää jakaa niille, joilla ei ole tiliä.
rotation-rotate-body = Vanhan linkin haltijat menettävät pääsyn projektiin. Uusi linkki pitää jakaa niille, joilla ei ole tiliä.
rotation-boxed =
    { $count ->
        [0] Kukaan muu jäsen ei saa avainta automaattisesti
        [one] { $count } jäsen saa avaimen automaattisesti
       *[other] { $count } jäsentä saa avaimen automaattisesti
    }
rotation-by-link-title = Henkilöt, joille sinun pitää lähettää uusi linkki
rotation-by-link-hint = Näillä henkilöillä ei ole tiliä. Lähetät heille linkin heti tämän jälkeen.
rotation-names-and = { $first } ja { $last }
rotation-names-and-others =
    { $names } ja { $count ->
        [one] { $count } muu
       *[other] { $count } muuta
    }
rotation-confirm-remove = Poista ja vaihda avain
rotation-confirm-rotate = Vaihda avain
claims-reset = Nollaa kuka on kuka
claims-reset-title = Nollataanko kuka on kuka?
claims-reset-body = Jokainen jäsen vahvistaa osallistujansa uudelleen.
claims-reset-first = Nollaa ensin kuka on kuka
claims-unsynced = Odottaa synkronointia
claims-readable = Kuka on kuka on taas luettavissa
rotation-sealed =
    { $count ->
        [one] { $shown } kohde salattu uudelleen
       *[other] { $shown } kohdetta salattu uudelleen
    }
rotation-done-title = Uusi avain käytössä
rotation-done-removed = { $name } ei ole enää mukana projektissa.
rotation-done-rotated = Projektin avain vaihtui.
rotation-done-boxed =
    { $count ->
        [0] Kukaan muu jäsen ei saanut avainta automaattisesti.
        [one] { $count } jäsen sai avaimen automaattisesti.
       *[other] { $count } jäsentä sai avaimen automaattisesti.
    }
rotation-new-link =
    { $count ->
        [0] Projektin uusi linkki
        [one] Uusi linkki lähetettäväksi · { $count } henkilö ilman tiliä
       *[other] Uusi linkki lähetettäväksi · { $count } henkilöä ilman tiliä
    }
rotation-link-renewed = Linkki uusittiin.
security-securing = Suojataan…
login-securing-finish = Viimeistele laitteella, jota käytit.
login-securing-recovery = Käytä palautusavainta
login-securing-reset = Nollaa salasana
security-recovery-check = Tarkistettava
fault-title = Palvelinongelma
fault-waiting = Odottaa
fault-ask-link = Pyydä linkki
fault-replace-keys = Vaihda avaimet
fault-ask-message = Voitko lähettää ”{ $name }” -linkin uudelleen?
fault-to-redo = Tee uudelleen
fault-redo-remove = Poista { $name }
manifest-key-change = Avain vaihtuu
manifest-member-check = Odotetaan jäsentä
history-key-changed = Projektin avain vaihdettu
history-member-removed = { $name } ei ole enää mukana projektissa
history-claim-converted = Tiliyhteys päivitetty: { $name }
project-rotated-row-hint = Avain vaihtui. Pyydä uusi linkki.

## Settings and Friends redesign (docs/plans/friends-settings-redesign.md)
settings-group-sharing = Jakaminen
settings-group-help = Ohjeet ja tiedot
settings-recovery-key-created = Luotu
settings-recovery-key-missing = Luomatta
settings-recovery-key-replacing = Vaihto odottaa
settings-password = Salasana
settings-recovery-key-footnote = Ilman palautusavainta unohtunut salasana poistaa asetuksesi, maksutietosi ja kavereiden koodit.
erase-device-row = Tyhjennä tämä laite
erase-device-row-hint = Kirjaa sinut ulos ja poistaa tähän laitteeseen tallennetut tiedot.
account-delete-hint = Välitön ja pysyvä.
settings-open-source = Avoin lähdekoodi, AGPL-3.0
settings-upsell-short = Ilman tiliä projektisi pysyvät tällä laitteella. Tilin kanssa ne seuraavat sinua kaikkialle, salattuina.
settings-locked-group = Tilin kanssa
settings-locked-payment-short = Näkyy niille, jotka ovat sinulle velkaa
payment-methods-title = Maksutavat
payment-methods-row-hint = Jaettu kavereillesi
payment-methods-intro = Jaettu kavereillesi. Salattu tililläsi.
payment-methods-footnote = Maksutapa jaetaan (enintään 20) projektiesi jäsenille Tasaus-välilehdellä.
payment-method-shared-pill = Jaettu
payment-method-share-groups = Jaa ryhmissäsi
payment-method-label-optional = Nimi (valinnainen)
payment-method-delete-confirm-title = Poistetaanko tämä maksutapa?
payment-method-delete-confirm-message = { $name } ei enää näy projekteissasi.
payment-methods-empty-title = Ei maksutapaa
payment-methods-empty-body = Lisää IBAN-tilinumerosi tai maksusovelluksesi: sinulle velkaa olevat näkevät sen.
payment-method-masked = { $kind }, loppuu { $last }
friends-to-check = Tarkistettavat
friends-code-changed-row = Hänen koodinsa muuttui
friends-own-code = Turvakoodisi
friends-own-code-hint = Kaverisi näkevät tämän koodin, kun he avaavat sivusi. Jos se on heillä sama, he kutsuvat todella sinua.
friends-received = Saapuneet
friends-received-on = Saapunut { $date }
friends-pending = Odottaa
friends-from-project = Projektista
friends-accept-label = Hyväksy käyttäjän { $email } pyyntö
friends-decline-label = Hylkää käyttäjän { $email } pyyntö
friends-send = Lähetä
friends-sent-hint = Ei vielä tiliä? Kerro hänelle: viesti kutsuu hänet rekisteröitymään tällä osoitteella.
friends-add-shares = Tämä henkilö näkee nimesi ja osoitteesi: { $name }, { $email }
friends-shared-projects = Yhteiset projektit
friends-shared-count = { $count ->
    [one] { $count } yhteinen projekti
   *[other] { $count } yhteistä projektia
}
friends-shared-all = Näytä kaikki
friends-name-pending = Ei vielä nimeä
settings-name-title = Nimesi
name-shared-hint = Kaverit näkevät tämän nimen
name-not-shown = Tätä nimeä ei voi näyttää. Vaihda se.
friends-mail-checkbox = Lähetä myös kutsu sähköpostilla
friends-mail-helper = Sähköpostia ei salata päästä päähän, ja palveluntarjoajamme käsittelee sen. Osoitteesi näkyy lähetetyssä viestissä.
friends-mail-learn-more = Lue lisää
friends-sent-mail-hint = Counted lähettää tähän osoitteeseen sähköpostin, ellei se ole äskettäin saanut kutsua tai kieltänyt kutsuja.
friends-sent-private-hint = Mikään ei poistunut salauksesta.
friends-add-another = Lisää toinen
unsubscribe-title = Kutsusähköpostit
unsubscribe-body = Lopetetaanko kaikki Countedin kutsusähköpostit tähän osoitteeseen? Ystäväsi voivat edelleen kutsua sinut sovelluksessa.
unsubscribe-kept = Jotta valinta pysyy voimassa, Counted säilyttää osoitteesta sormenjäljen, ei koskaan itse osoitetta.
unsubscribe-confirm = Älä koskaan lähetä minulle kutsuja sähköpostilla
unsubscribe-done = Valmis. Counted ei enää lähetä kutsusähköposteja tähän osoitteeseen.
friends-their-code = Hänen turvakoodinsa
friends-code-compare-hint = Lukekaa se yhdessä. Hänen pitää nähdä sama koodi Kaverit-sivunsa yläosassa.
friends-no-key-hint = Ei vielä valmis: hänen avaimensa luodaan, kun hän avaa Countedin seuraavan kerran. Siihen asti et voi kutsua häntä.
friends-remove-row = Poista kavereistani
friends-new-code = Uusi koodi
friends-key-changed-hint-short = Tarkistakaa tämä koodi yhdessä tämän sovelluksen ulkopuolella. Siihen asti kutsut hänen kanssaan on estetty.
friends-kem-changed-title = Hänen avaimensa vaihdettiin
friends-kem-changed-body = Hänen avaimensa kvanttiturvallinen osa muuttui, mutta koodi ei. Tilin suojaaminen muuttaa molemmat, joten joku on ehkä vaihtanut tämän avaimen. Kutsut hänen kanssaan pysyvät estettyinä.
friends-kem-changed-hint = Voit poistaa hänet ja lähettää sitten uuden pyynnön: hänen avaimensa kiinnitetään uudelleen.
friends-key-unsigned-body = Hänen avaimensa eivät vastaa hänen koodiaan. Kutsut hänen kanssaan pysyvät estettyinä.
friends-compare-again = Vertaa uudelleen
friends-verified = Vahvistettu
friends-verified-hint = Jokainen avaimen muutos pyytää sinua vertaamaan uudelleen.
friends-qr = QR-koodi
friends-qr-scan = Skannaa heidän QR
friends-qr-match = Koodit täsmäävät
friends-qr-mark = Merkitse vahvistetuksi
friends-qr-mismatch = Koodit eroavat
friends-qr-none = Koodia ei löytynyt
friends-pending-sheet = Pyyntö lähetetty, odottaa.
friends-withdraw-row = Peruuta pyyntö
friends-empty-title = Ei vielä kavereita
friends-empty-body = Lisää joku sähköpostilla ja kutsu hänet sitten projektiin ilman linkin jakamista.
friends-requests-empty-title = Ei pyyntöjä
friends-requests-empty-body = Saamasi ja lähettämäsi pyynnöt näkyvät täällä.
friends-code-hidden = Koodisi on piilotettu.
friends-code-hidden-body = Tilillesi tarjottu avain ei vastaa tätä laitetta. Kutsut ovat pois päältä täällä.

### Link preview

share-preview-title = Yhteiset kulumme Countedissa
share-preview-description = Avaa linkki, niin näet kulut ja kuka on velkaa kenellekin. Ilman tiliä, salattuna laitteellasi.

### Currency names

currency-EUR = Euro
currency-AED = Arabiemiirikuntien dirhami
currency-AFN = Afganistanin afgaani
currency-ALL = Albanian lek
currency-AMD = Armenian dram
currency-AOA = Angolan kwanza
currency-ARS = Argentiinan peso
currency-AUD = Australian dollari
currency-AWG = Aruban floriini
currency-AZN = Azerbaidžanin manat
currency-BAM = Bosnia-Hertsegovinan vaihdettava markka
currency-BBD = Barbadosin dollari
currency-BDT = Bangladeshin taka
currency-BHD = Bahrainin dinaari
currency-BIF = Burundin frangi
currency-BMD = Bermudan dollari
currency-BND = Brunein dollari
currency-BOB = Bolivian boliviano
currency-BRL = Brasilian real
currency-BSD = Bahaman dollari
currency-BTN = Bhutanin ngultrum
currency-BWP = Botswanan pula
currency-BYN = Valko-Venäjän rupla
currency-BZD = Belizen dollari
currency-CAD = Kanadan dollari
currency-CDF = Kongon frangi
currency-CHF = Sveitsin frangi
currency-CLP = Chilen peso
currency-CNY = Kiinan juan
currency-COP = Kolumbian peso
currency-CRC = Costa Rican colón
currency-CUP = Kuuban peso
currency-CVE = Kap Verden escudo
currency-CZK = Tšekin koruna
currency-DJF = Djiboutin frangi
currency-DKK = Tanskan kruunu
currency-DOP = Dominikaanisen tasavallan peso
currency-DZD = Algerian dinaari
currency-EGP = Egyptin punta
currency-ERN = Eritrean nakfa
currency-ETB = Etiopian birr
currency-FJD = Fidžin dollari
currency-FKP = Falklandinsaarten punta
currency-GBP = Englannin punta
currency-GEL = Georgian lari
currency-GHS = Ghanan cedi
currency-GIP = Gibraltarin punta
currency-GMD = Gambian dalasi
currency-GNF = Guinean frangi
currency-GTQ = Guatemalan quetzal
currency-GYD = Guyanan dollari
currency-HKD = Hongkongin dollari
currency-HNL = Hondurasin lempira
currency-HTG = Haitin gourde
currency-HUF = Unkarin forintti
currency-IDR = Indonesian rupia
currency-ILS = Israelin uusi sekeli
currency-INR = Intian rupia
currency-IQD = Irakin dinaari
currency-IRR = Iranin rial
currency-ISK = Islannin kruunu
currency-JMD = Jamaikan dollari
currency-JOD = Jordanian dinaari
currency-JPY = Japanin jeni
currency-KES = Kenian šillinki
currency-KGS = Kirgisian som
currency-KHR = Kambodžan riel
currency-KMF = Komorien frangi
currency-KPW = Pohjois-Korean won
currency-KRW = Etelä-Korean won
currency-KWD = Kuwaitin dinaari
currency-KYD = Caymansaarten dollari
currency-KZT = Kazakstanin tenge
currency-LAK = Laosin kip
currency-LBP = Libanonin punta
currency-LKR = Sri Lankan rupia
currency-LRD = Liberian dollari
currency-LSL = Lesothon loti
currency-LYD = Libyan dinaari
currency-MAD = Marokon dirhami
currency-MDL = Moldovan leu
currency-MGA = Madagaskarin ariary
currency-MKD = Makedonian denaari
currency-MMK = Myanmarin kyat
currency-MNT = Mongolian tugrik
currency-MOP = Macaon pataca
currency-MRU = Mauritanian ouguiya
currency-MUR = Mauritiuksen rupia
currency-MVR = Malediivien rufiyaa
currency-MWK = Malawin kwacha
currency-MXN = Meksikon peso
currency-MYR = Malesian ringgit
currency-MZN = Mosambikin metical
currency-NAD = Namibian dollari
currency-NGN = Nigerian naira
currency-NIO = Nicaraguan córdoba
currency-NOK = Norjan kruunu
currency-NPR = Nepalin rupia
currency-NZD = Uuden-Seelannin dollari
currency-OMR = Omanin rial
currency-PAB = Panaman balboa
currency-PEN = Perun sol
currency-PGK = Papua-Uuden-Guinean kina
currency-PHP = Filippiinien peso
currency-PKR = Pakistanin rupia
currency-PLN = Puolan złoty
currency-PYG = Paraguayn guarani
currency-QAR = Qatarin rial
currency-RON = Romanian leu
currency-RSD = Serbian dinaari
currency-RUB = Venäjän rupla
currency-RWF = Ruandan frangi
currency-SAR = Saudi-Arabian rial
currency-SBD = Salomonsaarten dollari
currency-SCR = Seychellien rupia
currency-SDG = Sudanin punta
currency-SEK = Ruotsin kruunu
currency-SGD = Singaporen dollari
currency-SHP = Saint Helenan punta
currency-SLE = Sierra Leonen leone
currency-SOS = Somalian šillinki
currency-SRD = Surinamen dollari
currency-SSP = Etelä-Sudanin punta
currency-STN = São Tomén ja Príncipen dobra
currency-SVC = El Salvadorin colón
currency-SYP = Syyrian punta
currency-SZL = Swazimaan lilangeni
currency-THB = Thaimaan baht
currency-TJS = Tadžikistanin somoni
currency-TMT = Turkmenistanin manat
currency-TND = Tunisian dinaari
currency-TOP = Tongan pa’anga
currency-TRY = Turkin liira
currency-TTD = Trinidadin ja Tobagon dollari
currency-TWD = Taiwanin uusi dollari
currency-TZS = Tansanian šillinki
currency-UAH = Ukrainan hryvnia
currency-UGX = Ugandan šillinki
currency-USD = Yhdysvaltain dollari
currency-UYU = Uruguayn peso
currency-UZS = Uzbekistanin som
currency-VES = Venezuelan suvereeni bolívar
currency-VND = Vietnamin dong
currency-VUV = Vanuatun vatu
currency-WST = Samoan tala
currency-XAF = CFA-frangi BEAC
currency-XCD = Itä-Karibian dollari
currency-XCG = Caribbean Guilder
currency-XOF = CFA-frangi BCEAO
currency-XPF = CFP-frangi
currency-YER = Jemenin rial
currency-ZAR = Etelä-Afrikan randi
currency-ZMW = Sambian kwacha
currency-ZWG = Zimbabwe Gold
badges-title = Omat merkit
badges-row-count = { $earned } / { $total }
badges-collection = Oma kokoelma
badges-family-discovery = Löydöt
badges-family-security = Turvallisuus
badges-family-together = Yhdessä
badges-family-personal = Omat kulut
badges-show = Näytä merkit
badges-show-hint = Kokoelma ja ”Merkki ansaittu” -ilmoitukset
badges-private = Kukaan muu ei näe näitä merkkejä. Ne lasketaan laitteellasi eivätkä avaa mitään.
badges-earned-toast = Merkki ansaittu: { $name }.
badges-earned-on = Ansaittu { $date }
badges-locked = Ei vielä ansaittu
badge-premier-ticket = Ensimmäinen kuitti
badge-premier-ticket-how = Skannaa kuitti täyttääksesi kulun.
badge-touriste = Turisti
badge-touriste-how = Lisää kulu muussa kuin projektin valuutassa, esimerkiksi kohdassa Omat kulut.
badge-recurrent = Toistuva
badge-recurrent-how = Luo toistuva kulu.
badge-demenagement = Muutto
badge-demenagement-how = Tuo projekti Tricountista.
badge-archiviste = Arkisto
badge-archiviste-how = Vie projekti CSV- tai JSON-muodossa.
badge-hors-ligne = Offline
badge-hors-ligne-how = Muokkaa projektia ilman yhteyttä: muutos lähetetään heti, kun olet taas verkossa.
badge-sur-mesure = Räätälöity
badge-sur-mesure-how = Luo oma luokka.
badge-cle-de-secours = Varmuusavain
badge-cle-de-secours-how = Tallenna palautusavaimesi: sillä saat projektisi takaisin, jos unohdat salasanasi.
badge-code-verifie = Koodi tarkistettu
badge-code-verifie-how = Vahvista ystävän turvakoodi avaimen vaihtumisen jälkeen.
badge-cle-changee = Avain vaihdettu
badge-cle-changee-how = Vaihda projektin ensimmäinen avain.
badge-a-plusieurs = Seurassa
badge-a-plusieurs-how = Joku liittyy johonkin projektiisi omalla tilillään.
badge-premier-ami = Ensimmäinen ystävä
badge-premier-ami-how = Lisää joku ystäväksi.
badge-coordonnees-partagees = Tiedot jaettu
badge-coordonnees-partagees-how = Jaa maksutapa ystäviesi kanssa.
badge-premier-budget = Ensimmäinen budjetti
badge-premier-budget-how = Aseta budjetti kohdassa Omat kulut.
badge-budget-tenu = Budjetissa pysytty
badge-budget-tenu-how = Pysy kaikkien budjettiesi alla koko kuukauden ajan kohdassa Omat kulut.
badges-shown = Näytetty merkki
badges-shown-none = Ei mitään
badges-shown-hint = Näkyy jaettujen projektiesi muille jäsenille. Oletuksena ei mitään.
badge-premiere-heure = Alusta asti
badge-premiere-heure-how = Tili luotu ennen 1. tammikuuta 2027.
badge-anniversaire = Vuosipäivä
badge-anniversaire-how = Vuosia Countedissa: { $years }
badge-shown-note = Se ei kerro mitään kenenkään luotettavuudesta eikä anna oikeuksia projektissa.
members-title = Jäsenet
members-hint = Napauta merkkiä nähdäksesi tiedot.
members-add = Lisää
members-share-link = Jaa linkki
members-add-confirm = Lisää { $count }
members-added = { $count ->
    [one] Jäsen lisätty
   *[other] { $count } jäsentä lisätty
}
members-add-friend = Kaveri

# First project (docs/plans/onboarding-ux.md)
onboarding-question = Mistä aloittaa?
onboarding-share = Jaa kavereiden kanssa
onboarding-track = Seuraa kulujani
personal-signedout-title = Kulusi, vain sinulle
personal-signedout-line = Ilmaisella, salatulla tilillä.
personal-signedout-login = Minulla on jo tili
me-sign-in-title = Kirjaudu uudelleen
me-sign-in-line = Jotta voit avata kulusi tällä laitteella.
me-restart = Aloita alusta
add-project-currency-fixed = Lukitaan luotaessa.
add-project-next = Seuraava
add-project-people-title = Osallistujat
add-project-me-placeholder = Etunimesi
participants-with = Mukana
participants-guest-name = Etunimi
participants-from-friends = Kavereistani
project-invite-title = Kutsu osallistujat

santa-title-tag = Salainen joulupukki -arvonta ilmaiseksi, ilman sähköpostia · Counted
santa-meta-description = Järjestä salainen joulupukki 2 minuutissa: ilmainen arvonta ilman tiliä ja sähköpostia, vältettävät parit ja oma linkki jokaiselle.
santa-h1 = Salaisen joulupukin arvonta
santa-subtitle = Ilmainen nimiarvonta, 2 minuutissa.
santa-chip-no-email = Ei sähköpostia
santa-chip-no-account = Ei tiliä
santa-chip-nothing-stored = Mitään ei tallenneta
santa-app-link = Sovellus
santa-step-event = 1 · Tapahtuma
santa-step-people = 2 · Osallistujat
santa-step-draw = 3 · Arvonta
santa-event-name = Nimi
santa-event-name-placeholder = Perheen joulu
santa-event-date = Päivämäärä
santa-event-budget = Budjetti
santa-event-budget-placeholder = 30 €
santa-rules = Ohjeet kaikille
santa-optional = (valinnainen)
santa-rule-main = Itse tehty
santa-rule-occasion = Käytetty käy hyvin
santa-rule-devine = Arvataan, kuka antoi mitä
santa-rule-emballage = Uudelleenkäytettävä paketointi
santa-rule-mot = Liitä mukaan pieni viesti
santa-rule-other = Jotain muuta? (esim. teema: retro)
santa-next = Seuraava
santa-back = Takaisin
santa-local-note = Mikään ei poistu selaimestasi: arvonta tehdään laitteellasi.
santa-organiser-in = Osallistun myös itse
santa-organiser-name = Etunimesi
santa-me = (minä)
santa-add-person = Lisää etunimi
santa-add = Lisää
santa-remove = Poista { $name }
santa-pairs = Vältettävät parit
santa-pairs-hint = Nämä kaksi eivät arvo toisiaan.
santa-pair = { $a } ja { $b }
santa-pair-add = Lisää
santa-pair-remove = Poista tämä pari
santa-min-people = Vähintään { $count } henkilöä.
santa-problem-event = Anna tapahtumalle nimi.
santa-problem-name = Etunimi puuttuu.
santa-problem-few = Tarvitset vähintään 4 henkilöä.
santa-problem-many = Enintään 50 henkilöä.
santa-problem-same = Kahdella on sama nimi.
santa-problem-no-draw = Arvonta ei ole mahdollinen: poista jokin vältettävä pari.
santa-kind = Millainen arvonta?
santa-kind-secret = Salainen
santa-kind-revealed = Kaikki näkyvillä
santa-per-person = Jokainen antaa lahjan
santa-one-person = 1 henkilölle
santa-two-people = 2 henkilölle
santa-summary = Osallistujia: { $count }
santa-draw = Arvo nimet
santa-drawn = Nimet arvottu
santa-drawn-text = Arvonta on tehty, voit nyt lähettää jokaiselle oman linkin.
santa-see-mine = Näytä omani
santa-share = Jaa
santa-copy = Kopioi henkilön { $name } linkki
santa-sent = Lähetetty
santa-copied = Linkki kopioitu.
santa-links-note = Linkit pysyvät tässä selaimessa. Palaa tälle sivulle lähettääksesi ne uudelleen.
santa-redraw = Arvo uudelleen
santa-redraw-warning = Jo lähetetyt linkit näyttävät vanhan arvonnan. Vahvista napauttamalla uudelleen.
santa-new = Uusi arvonta
santa-share-message = { $name }, tässä linkkisi salaisen joulupukin arvontaan ”{ $event }”. Jos se ei aukea, avaa se selaimessa.
santa-you-give = { $name }, lahjasi saa
santa-and = { $a } ja { $b }
santa-keep-secret = Pidä se salassa! Tämä linkki on sinun, älä välitä sitä eteenpäin.
santa-all-pairs = Kuka antaa kenelle
santa-cta-title = Illallisen lasku jaettavana?
santa-cta-text = Counted pitää kirjaa.
santa-cta = Tutustu
santa-organise-mine = Järjestä oma arvonta
santa-bad-link = Tämä linkki on puutteellinen. Pyydä sitä uudelleen järjestäjältä.
santa-how = Näin se toimii
santa-how-1-title = Lisää nimet
santa-how-1 = Ja tarvittaessa vältettävät parit. Vähintään 4 henkilöä.
santa-how-2-title = Arvo
santa-how-2 = Salainen tai kaikki näkyvillä. Jokainen muistaa 1 tai 2 henkilöä.
santa-how-3-title = Lähetä linkit
santa-how-3 = WhatsAppilla, tekstiviestillä tai miten haluat. Jokainen näkee vain omansa.
santa-faq = Kysymykset
santa-faq-email-q = Tarvitsenko sähköpostiosoitteen?
santa-faq-email-a = Et. Lähetät linkit itse, haluamallasi viestisovelluksella.
santa-faq-organiser-q = Voiko järjestäjä osallistua?
santa-faq-organiser-a = Kyllä. Hänen näytöllään näkyy vain hänen oma tuloksensa.
santa-faq-seen-q = Mitä te näette arvonnastamme?
santa-faq-seen-a = Ei mitään. Arvonta tehdään selaimessasi ja jokainen tulos kulkee linkissä, jota palvelimemme ei koskaan saa.
santa-faq-lost-q = Entä jos hukkaan linkit?
santa-faq-lost-a = Ne säilyvät 30 päivää selaimessa, jolla arvonta tehtiin. Muuten arvo uudelleen.
santa-pair-start = Vältettävä pari
santa-you = (sinä)
santa-intro = Arvo nimet lahjanvaihtoonne 2 minuutissa. Jokainen saa oman linkin ja näkee, kenelle antaa lahjan.
santa-tick-free = Ilmainen, ei tiliä, ei sähköpostiosoitetta
santa-tick-pairs = Vältettävät parit: pariskunta ei koskaan arvo toisiaan
santa-tick-private = Arvonta tehdään selaimessasi: emme näe mitään
santa-banner-title = Jaetaanko jouluillallisen kulut?
santa-banner-text = Counted jakaa laskut ystävien kesken. Salattu, ilmainen.
santa-banner-cta = Tutustu Countediin
santa-nav-features = Ominaisuudet
santa-nav-guides = Oppaat
santa-nav-help = Ohje
santa-open-app = Avaa sovellus
santa-copied-mark = Kopioitu
santa-copy-short = Kopioi
widget-pick = Valitse projekti
widget-pick-action = Valitse
widget-gone = Projekti ei saatavilla
widget-new-month = Uusi kuukausi
widget-open = Avaa
widget-sheet-title = Widget
widget-hide-amounts = Piilota summat
widget-amounts-hidden = Summat piilotettu
widget-you = Sinä
widget-pays-next = maksaa
widget-more =
    { $count ->
        [one] +{ $count } muu
       *[other] +{ $count } muuta
    }
widget-owes-you = { $name } on sinulle velkaa
widget-you-owe = Olet velkaa: { $name }
widget-list-empty = Ei projekteja
widget-label-balance = Projektin saldo
widget-label-list = Omat projektit
app-fault-title = Counted ei enää vastaa
app-fault-reload = Lataa uudelleen
boot-old-title = Tämä selain on liian vanha Countedille
boot-old-continue = Jatka silti
engine-old-title = Päivitä Android System WebView käyttääksesi Countedia
error-certificate = Suojattu yhteys ei onnistu. Tarkista puhelimen päivämäärä ja kellonaika tai kokeile toista verkkoa.
undo = Kumoa
category-group-with = Ryhmitä…
category-group-title = Ryhmitä ”{ $name }”
category-group-confirm = Ryhmitä
category-group-joined = ”{ $name }” lasketaan luokkaan ”{ $parent }”
category-group-count =
    { $count ->
        [one] { $count } luokka
       *[other] { $count } luokkaa
    }
category-group-head = pää
category-group-about = Tietoa ryhmittelystä
category-group-about-body = Luokat ryhmitellään vain tilastoissa. Projektit säilyttävät nimet.
category-group-separate = Erota
category-group-separate-name = Erota ”{ $name }”
category-group-separate-all = Erota kaikki
category-group-separated = ”{ $name }” erotettu
category-group-separated-all =
    { $count ->
        [one] { $count } luokka erotettu
       *[other] { $count } luokkaa erotettu
    }
category-group-counted = lasketaan luokkaan ”{ $name }”
category-group-counted-title = Kaikki projektit -näkymässä lasketaan luokkaan
category-group-only-you = Näkyy vain sinulle
charts-own-projects =
    { $count ->
        [one] { $count } projekti
       *[other] { $count } projektia
    }
bulk-select = Valitse
bulk-selected =
    { $count ->
        [one] { $count } valittu
       *[other] { $count } valittu
    }
bulk-all = Kaikki
bulk-none = Ei mitään
bulk-category-title = Luokka · { $count }
bulk-category-done =
    { $count ->
        [one] { $count } kulu · { $category }
       *[other] { $count } kulua · { $category }
    }
