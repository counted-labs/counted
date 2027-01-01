# Íslenska. Heil að undanskildum lagatextum (legal-, terms-, privacy-), sem eru aðeins til á ensku og
# frönsku og falla aftur á en.ftl skilaboð fyrir skilaboð.

### Common

loading = Hleður…
cancel = Hætta við
discard-title = Henda breytingunum?
discard-message = Það sem þú slóst inn glatast.
discard = Henda
confirm = Staðfesta
retry = Reyna aftur
delete = Eyða
back = Til baka
language = Tungumál
theme = Þema
theme-light = Ljóst
theme-dark = Dökkt
theme-system = Kerfi
theme-hint-device = Aðeins vistað á þessu tæki.
theme-hint-system = Fylgir útliti þessa tækis.

### Navigation

nav-main = Aðalleiðsögn
nav-projects = Verkefni
nav-charts = Tölfræði
nav-settings = Stillingar
nav-personal = Eigið
nav-friends-requests = { $count ->
    [one] { $count } beiðni
   *[other] { $count } beiðnir
}
nav-friends-codes = { $count ->
    [one] { $count } kóði til athugunar
   *[other] { $count } kóðar til athugunar
}
settings-waiting = ólokið
dock-notice-title = Neðsta stikan breytist
dock-notice-personal = Flipinn Eigið
dock-notice-friends = Flipinn Vinir
dock-notice-charts = Efst í Verkefni og í hverju verkefni
dock-notice-settings = Efst til hægri í Verkefni

### Connectivity

offline-banner = Án nettengingar
offline-pending =
    { $count ->
        [one] { $count } í bið
       *[other] { $count } í bið
    }

sync-conflict-edit = Árekstur: breyting á „{ $name }“ mistókst (atriði eytt). Sleppt.
sync-conflict-other = Árekstur: aðgerð á „{ $name }“ mistókst (atriði eytt). Sleppt.
sync-error = Samstillingarvilla: { $reason }
sync-held = Ekki tókst að senda breytinguna á „{ $name }“. Hún verður áfram í þessu tæki.
sync-held-unnamed = Ekki tókst að senda breytingu. Hún verður áfram í þessu tæki.
sync-storage-full = Geymslan í þessu tæki er full: samstilling stöðvaðist. Breytingarnar þínar verða hér og verða sendar síðar.
queue-not-saved = Ekki tókst að vista þessa breytingu í þessu tæki. Engu var breytt.
unsent-title = Ósendar breytingar
unsent-row-hint = Ekki er hægt að senda þessar breytingar úr þessu tæki eins og er. Þær verða hér þar til hægt er að senda þær eða þar til þú hendir þeim.
unsent-body = Ýttu á breytingu til að henda henni.
unsent-body-choice = Ýttu á breytingu til að skoða hana eða henda henni.
unsent-unnamed = Nafnlaus breyting
unsent-discard-title = Henda þessari breytingu?
unsent-discard-message = Henni verður eytt úr þessu tæki og hún verður aldrei send.
unsent-discard-failed = Ekki tókst að henda þessari breytingu: geymslan í þessu tæki er full.
choice-toast = Ekki tókst að senda breytinguna þína á „{ $name }“: hún bíður eftir vali þínu.
choice-toast-unnamed = Ekki tókst að senda breytingu: hún bíður eftir vali þínu.
choice-badge = Bíður eftir vali
choice-unsent-waiting = Bíður eftir vali þínu
choice-unsent-discard-only = Aðeins hægt að henda
choice-kind-edit = Breyting á útgjöldum
choice-kind-delete = Eyðing útgjalda
choice-kind-add = Ný útgjöld
choice-kind-project = Breyting á verkefni
choice-conflict-title = Hverju viltu halda?
choice-conflict-body = Því sama var breytt í verkefninu áður en hægt var að senda breytinguna þína. Veldu fyrir hvern hluta hverju þú heldur. Þangað til verður breytingin þín áfram í þessu tæki.
choice-part-money = Upphæð og skipting
choice-part-project = Nafn og lýsing
choice-part-newer = Ekki er hægt að sýna þennan hluta hér. Uppfærðu forritið til að velja.
choice-theirs = Núna í verkefninu
choice-theirs-by = Breytt af { $name }
choice-mine = Breytingin þín
choice-keep-mine = Halda minni
choice-keep-theirs = Halda því sem er í verkefninu
choice-keep-theirs-hint = Breytingunni þinni á þessum hluta verður hent.
choice-pick-each = Veldu fyrir hvern hluta hverju þú heldur.
choice-apply = Nota val mitt
choice-discard-mine = Henda breytingunni minni
choice-changed-again = Þessum útgjöldum var breytt aftur í verkefninu eftir að þú valdir. Veldu aftur.
choice-gone-title = Þessum útgjöldum var eytt
choice-gone-body = Þeim var eytt áður en hægt var að senda breytinguna þína, og þau koma ekki aftur. Ef þú þarft enn á þeim að halda skaltu afrita það sem þú slóst inn eða bæta við nýjum útgjöldum.
choice-gone-new-title = Ekki tókst að bæta þessum útgjöldum við
choice-gone-new-body = Verkefninu var eytt eða þú ert ekki lengur hluti af því. Ef þú þarft enn á útgjöldunum að halda skaltu afrita það sem þú slóst inn.
choice-gone-project-title = Þessu verkefni var eytt
choice-gone-project-body = Því var eytt áður en hægt var að senda breytinguna þína, og það kemur ekki aftur. Hér er verkefnið eins og þetta tæki sá það, með breytingunni þinni.
choice-entered = Það sem þú slóst inn
choice-copy-all = Afrita allt
choice-copy-value = Afrita þetta gildi
choice-discard = Henda þessari breytingu
choice-remove-title = Þessum útgjöldum var breytt
choice-remove-body = Þeim var breytt í verkefninu áður en hægt var að senda eyðinguna þína. Hér eru útgjöldin eins og þau eru núna.
choice-remove-keep = Halda útgjöldunum
choice-remove-anyway = Eyða samt
choice-remove-confirm-title = Eyða þessum útgjöldum?
choice-remove-confirm-body = Þessi eyðing bíður eftir staðfestingu þinni. Hér eru útgjöldin eins og þau eru núna.
choice-move-body = Þeim var breytt í verkefninu áður en hægt var að senda tilfærsluna þína. Ekkert var fært. Hér eru útgjöldin eins og þau eru núna. Ef þú færir þau samt tapast sú breyting.
choice-move-cancel = Hætta við að færa
choice-move-anyway = Færa samt
choice-moved-body = Þau voru afrituð í „{ $project }“ og síðan breytt hér áður en hægt var að fjarlægja þau úr þessu verkefni. Sem stendur eru þau í báðum verkefnunum. Hér eru útgjöldin í þessu verkefni eins og þau eru núna. Ef þú færir þau samt tapast sú breyting.
choice-part-status = Staða
choice-on-device = Í þessu tæki
choice-on-device-body = Þessi breyting bíður eftir staðfestingu þinni. Veldu fyrir hvern hluta hverju þú heldur. Þangað til verður breytingin þín áfram í þessu tæki.
choice-unreadable-expense = Ekki er hægt að athuga þessi útgjöld núna. Reyndu aftur þegar þú ert á netinu.
choice-unreadable-project = Ekki er hægt að athuga þetta verkefni núna. Reyndu aftur þegar þú ert á netinu.
choice-nothing-left = Það var ekkert eftir til að henda: þessi breyting hafði þegar verið send eða hent.

### Errors

error-network = Næ ekki sambandi við þjóninn. Athugaðu nettenginguna þína.
error-rate-limited = Þjónninn er upptekinn. Reyndu aftur eftir smástund.
error-generic = Eitthvað fór úrskeiðis. Reyndu aftur.

error-invalid-email = Þetta netfang er ekki gilt.
error-invalid-password = Þetta lykilorð er ekki gilt.
error-password-too-short = Lykilorðið verður að vera að minnsta kosti 12 stafir.
error-client-outdated = Þessi útgáfa forritsins er úrelt. Uppfærðu hana til að skrá þig inn.
error-invalid-link = Þessi tengill er ekki gildur.
error-batch-too-large = Of mörg atriði í einu.
error-payers-required = Veldu að minnsta kosti einn greiðanda.
error-debtors-required = Veldu að minnsta kosti einn sem skuldar.
error-duplicate-participant = Þátttakandi kemur tvisvar fyrir sömu megin.
error-participant-not-in-project = Þessi þátttakandi er ekki í verkefninu.
error-too-many-participants = Of margir þátttakendur fyrir einn útgjaldalið.
error-invalid-credentials = Rangt netfang eða lykilorð.
error-unauthenticated = Skráðu þig inn til að gera þetta.
error-email-not-verified = Netfangið þitt hefur ekki enn verið staðfest.
error-project-not-found = Þetta verkefni er ekki lengur til.
error-expense-not-found = Þessi útgjöld eru ekki lengur til.
error-storage-full = Geymslan er full: ekki tókst að vista lykil þessa verkefnis í þessu tæki. Geymdu deilitengilinn.
error-user-not-found = Þessi þátttakandi er ekki lengur til.
error-tricount-not-found = Tricount fannst ekki, eða API þess skilaði villu.
error-too-many-members = Þetta verkefni hefur náð hámarksfjölda meðlima.
error-identity-taken = Annar aðgangur hefur þegar gert tilkall til þessa þátttakanda.
error-claim-proof-invalid = Þetta tæki hefur ekki lykil verkefnisins og getur því ekki gert tilkall til þátttakanda. Opnaðu deilitengilinn aftur.
error-user-has-payments = Þessi þátttakandi á útgjöld í verkefninu og ekki er hægt að fjarlægja hann.
error-resend-cooldown = Bíddu í 60 sekúndur áður en þú biður um annan tölvupóst.
error-self-friend-request = Þú getur ekki bætt sjálfum þér við sem vini.
error-not-a-friend = Þú getur aðeins boðið fólki af vinalistanum þínum.
error-friend-has-no-key = Þessi vinur hefur ekki enn opnað nýjustu útgáfu forritsins. Biddu hann að skrá sig inn einu sinni og reyndu svo aftur.
error-friend-request-not-found = Þessi vinabeiðni er ekki lengur til.
error-invitation-not-found = Þetta boð er ekki lengur til.
error-too-many-friend-requests = Of margar vinabeiðnir í bili. Reyndu aftur á morgun.
error-too-many-invitations = Of mörg boð í bið.
error-invalid-kdf-salt = Dulkóðunarstillingarnar eru ógildar. Uppfærðu forritið og reyndu aftur.
error-mixed-project-batch = Þessir þátttakendur eru ekki allir í sama verkefni.
error-invalid-payload = Þessi útgáfa forritsins sendi gögn sem netþjónninn tekur ekki við. Uppfærðu hana og reyndu aftur.
error-invalid-public-key = Dulkóðunarlykillinn þinn er ógildur. Uppfærðu forritið og reyndu aftur.
error-display-name-stale = Nafninu þínu var breytt í öðru tæki. Reyndu aftur.
error-payment-methods-stale = Greiðsluupplýsingunum þínum var breytt í öðru tæki. Endurhlaðu og reyndu aftur.

### Auth

field-email = Netfang
field-email-placeholder = thu@daemi.is
field-password = Lykilorð
field-name = Nafn
field-name-placeholder = Anna Jónsdóttir

login-title = Skrá inn
login-submit = Skrá inn
login-submitting = Skráir inn…
login-password-placeholder = Lykilorðið þitt
login-no-account = Ertu ekki með aðgang?
login-unverified = Netfangið þitt hefur ekki enn verið staðfest. Athugaðu pósthólfið eða sendu tengilinn aftur.
login-maybe-unverified = Varstu að skrá þig? Staðfestu fyrst netfangið með hlekknum sem við sendum þér, eða sendu hann aftur.
login-resend = Senda staðfestingartengil aftur
login-resending = Sendir…
login-resend-sent = Tölvupóstur sendur - athugaðu pósthólfið þitt.

register-submit = Stofna aðgang
register-submitting = Stofnar…
register-have-account = Ertu þegar með aðgang?
register-password-placeholder = Að minnsta kosti 12 stafir
register-password-warning = Skrifaðu lykilorðið þitt niður: við sjáum það aldrei og getum ekki látið þig fá það aftur.
register-check-email-title = Athugaðu tölvupóstinn þinn
register-email-sent = Tölvupóstur sendur
register-email-sent-hint = Smelltu á tengilinn í pósthólfinu til að virkja aðganginn.
register-not-received-prefix = Fékkstu hann ekki? Athugaðu ruslpóstinn eða
register-sign-in-link = skráðu þig inn
register-not-received-suffix = til að senda tengilinn aftur.
register-terms-prefix = Með því að stofna aðgang samþykkir þú
register-terms-link = notkunarskilmála
register-terms-and = og
register-privacy-link = persónuverndarstefnu okkar
register-invited-title = Beiðni um deilingu bíður þín
register-invited-body = Stofnaðu aðgang með netfanginu sem fékk boðið: beiðnin birtist þar.
register-email-from-link = Fyllt út úr tenglinum: athugaðu að þetta sé netfangið þitt.
register-perks-title = Með aðgangi
register-perk-friends = Vinir bæta þér við með netfanginu þínu
register-perk-payment = Deildu greiðsluupplýsingunum þínum í einu handtaki
register-continue-without = Halda áfram án aðgangs
register-continue-without-hint = Beiðnin bíður í 30 daga: stofnaðu aðgang með þessu netfangi hvenær sem þú vilt.

settings-title = Stillingar
settings-preferences = Kjörstillingar
settings-preferences-local = Vistað á þessu tæki.
settings-preferences-synced = Samstillt við aðganginn þinn, dulkóðað.
settings-anonymous-title = Þú ert ekki skráð(ur) inn
settings-upsell-title = Verkefnin þín, á öllum tækjum
settings-upsell-free = Ókeypis

account-logout = Skrá út
account-logging-out = Skráir út…
account-delete-title = Eyða aðganginum mínum
account-delete-confirm-title = Eyða aðgangi
account-delete-confirm-message = Aðgangi þínum, lotum og verkefnalista verður eytt varanlega. Án lykilorðsins verða dulkóðuð gögn sameiginlegs verkefnis ólæsileg fyrir þig - þetta er ekki hægt að afturkalla.
erase-device-title = Hreinsa þetta tæki?
erase-device-body = Verkefnum, lyklum þeirra og skyndiminni á þessu tæki verður eytt og síðan verður lotunni lokað. Verkefnin þín verða áfram á aðganginum þínum: skráðu þig inn aftur til að fá þau aftur.
erase-device-checking = Athuga hvort verkefnin þín séu á aðganginum þínum…
erase-device-pending = Breytingar sem bíða sendingar: { $count }. Tengstu netinu aftur og reyndu svo aftur.
erase-device-pending-unsent = Breytingar sem ekki er hægt að senda: { $count }. Hentu þeim undir „Ósendar breytingar“ og reyndu svo aftur.
erase-device-unreachable = Ekki tókst að athuga hvort verkefnin þín séu á aðganginum þínum. Athugaðu tenginguna og reyndu svo aftur.
erase-device-at-risk = Þessi verkefni eru ekki á aðganginum þínum og munu glatast. Til að halda þeim skaltu hætta við og afrita fyrst tengilinn þeirra:
erase-device-unconfirmed = Verkefni sem búið var til í þessu tæki hefur ekki verið staðfest af þjóninum. Ef það er til er lykill þess aðeins í þessu tæki og ef þú hreinsar glatast það fyrir fullt og allt.
erase-device-unconfirmed-other-account = Það var búið til með öðrum aðgangi: skráðu þig fyrst inn með þeim aðgangi til að halda því.
erase-device-unfinished = Tryggingu er ekki lokið: eftir hreinsun getur þetta tæki ekki lengur lokið henni.
erase-device-confirm = Hreinsa og skrá út
erase-device-confirm-anyway = Hreinsa samt
erase-device-erasing = Hreinsa…

settings-payment-methods = Greiðsluupplýsingar
payment-method-kind = Aðferð
payment-method-kind-other = Annað
payment-method-label = Nafn
payment-method-label-placeholder = Aðalreikningur
payment-method-value = Upplýsingar
payment-method-value-placeholder = IBAN, símanúmer, notandanafn…
payment-method-add = Bæta við
payment-method-deleted = Greiðslumáta eytt.
payment-method-value-required = Fylltu út upplýsingar hvers greiðslumáta, eða fjarlægðu hann.
payment-method-label-required = Gefðu sérsniðna greiðslumátanum nafn.
payment-method-too-long = Þetta er of langt - styttu það.
payment-method-invalid-characters = Fjarlægðu línubil eða ósýnilega stafi.
payment-method-limit = Þú getur vistað allt að { $max } greiðslumáta.
payment-methods-saved = Greiðsluupplýsingar vistaðar.
payment-methods-offline = Þú þarft að vera nettengd(ur) til að vista greiðsluupplýsingar.
payment-methods-stale = Greiðsluupplýsingum þínum var breytt á öðru tæki. Þær hafa verið endurhlaðnar - reyndu aftur.
payment-methods-key-missing = Skráðu þig inn aftur til að stjórna greiðsluupplýsingum.
payment-method-copy = Afrita { $name }
payment-method-copied = Afritað.
payment-method-copy-failed = Tókst ekki að afrita - veldu textann og afritaðu hann handvirkt.

verify-email-checking = Staðfesti netfangið þitt…
verify-email-welcome = Netfang staðfest - velkomin(n) í Counted!
verify-email-request-waiting = Netfang staðfest. Beiðni um deilingu bíður þín.
verify-email-back-to-login = Aftur í innskráningu
verify-email-intro = Sláðu inn lykilorðið þitt til að staðfesta að þetta netfang sé þitt.
verify-email-submit = Staðfesta netfangið mitt
verify-email-link-damaged = Þessi tengill virðist ófullkominn. Opnaðu hann aftur úr póstinum eða afritaðu hann allan í vafrann.
verify-email-link-dead = Þessi tengill virkar ekki lengur. Hann gæti hafa runnið út (tenglar gilda í 24 klukkustundir) eða nýrri skráning komið í staðinn. Opnaðu nýjasta póstinn eða fáðu nýjan tengil hér fyrir neðan.
verify-email-new-link = Fá nýjan tengil

### Project status

project-archive = Setja í geymslu
project-sheet-invite = Bjóða
project-sheet-recurring = Endurtekið
project-sheet-edit = Breyta verkefni
project-sheet-close = Loka verkefni
project-sheet-archive = Setja verkefni í geymslu
project-sheet-reopen = Opna verkefni aftur
project-sheet-unarchive = Taka verkefni úr geymslu
project-sheet-leave = Yfirgefa verkefni

### Dates

date-long = { $day }. { $month } { $year }

month-1 = janúar
month-2 = febrúar
month-3 = mars
month-4 = apríl
month-5 = maí
month-6 = júní
month-7 = júlí
month-8 = ágúst
month-9 = september
month-10 = október
month-11 = nóvember
month-12 = desember

month-short-1 = jan
month-short-2 = feb
month-short-3 = mar
month-short-4 = apr
month-short-5 = maí
month-short-6 = jún
month-short-7 = júl
month-short-8 = ágú
month-short-9 = sep
month-short-10 = okt
month-short-11 = nóv
month-short-12 = des

### Actions

add = Bæta við
create = Stofna
creating = Stofnar…
edit = Breyta
duplicate = Tvítaka
leave = Yfirgefa
close = Loka
paste = Líma
join = Taka þátt
import = Flytja inn
importing = Flytur inn…
field-description = Lýsing
field-date = Dagsetning
date-today = Í dag
date-yesterday = Í gær
field-optional = Valfrjálst

### Projects

projects-filter-active = Virk
projects-filter-all = Öll
projects-count-label = Verkefni
projects-empty = Engin verkefni
projects-offline-banner = Gögn án nettengingar - tengstu aftur til að uppfæra.
demo-banner = Sýniverkefni - aðeins til lestrar.
demo-start-own = Stofnaðu eigið verkefni
demo-badge = Prufa
demo-bar = Breytingarnar hverfa þegar þú lokar þessum flipa.
demo-leave = Byrja fyrir alvöru
demo-preparing = Undirbý prufuna þína…
demo-failed = Ekki tókst að undirbúa prufuna.
demo-sign-in-blocked = Innskráning er óvirk í prufunni. Farðu úr henni til að skrá þig inn eða stofna aðgang; þín eigin verkefni eru ósnert.
projects-no-local-data = Engin staðbundin gögn
projects-no-local-data-hint = Skráðu þig inn til að hlaða verkefnunum þínum í fyrsta sinn.
projects-add = Bæta við verkefni
projects-create = Stofna verkefni
projects-personal-expense = Eigin útgjöld
personal-expense-banner = Bætt við Mín útgjöld
personal-create-signup = Stofna aðgang
personal-default-name = Mín útgjöld
personal-start-line = Dulkóðuð í tækjunum þínum.
personal-start-action = Stofna Mín útgjöld
my-spending-prev-month = Fyrri mánuður
my-spending-next-month = Næsti mánuður
my-spending-spent = Þú eyddir
my-spending-groups = Hópar
my-spending-income = Tekjur
my-spending-balance = Staða mánaðarins
my-spending-unconverted = Hlutir í öðrum gjaldmiðli eru utan við þar til gengi er þekkt.
my-spending-empty = Ekkert þennan mánuð
my-spending-empty-hint = Bættu við útgjöldum með +. Hlutir þínir í hópum birtast hér sjálfkrafa.
my-spending-share-of = af { $amount }
my-spending-uncounted = ekki talið
payer-you = þér
expense-received-by = móttekið af
counted-switch = Telja með í Mín útgjöld
counted-switch-on = Kveikt: hlutur þinn bætist við Mín útgjöld
counted-switch-off = Slökkt: hlutur þinn birtist ekki í Mín útgjöld
counted-groups = Taldir hópar
counted-groups-intro = Hlutur þinn í þessum hópum bætist við Mín útgjöld og fjárhagsáætlanirnar.
counted-groups-converted = { $from }, umreiknað í { $to }
counted-groups-encrypted = Þetta val er dulkóðað með reikningnum þínum og fylgir tækjunum þínum.
counted-groups-empty = Enginn hópur á þessu tæki enn.
counted-save-failed = Ekki tókst að vista þetta val. Reyndu aftur.
budget-left = { $amount } eftir
budget-over = Farið yfir um { $amount }
budget-empty = Engin fjárhagsáætlun
budget-define = Setja fjárhagsáætlun
budget-sheet-title = Fjárhagsáætlun
budget-average = Meðaltal síðustu 3 mánaða: { $amount }
budget-month = Mánaðaráætlun
budget-per-day = um { $amount } á dag
budget-month-start = Mánuðurinn hefst þann
off-budget = Utan fjárhagsáætlunar
off-budget-undo = Aftur í fjárhagsáætlun
budget-rollover = Flytja afganginn yfir á næsta mánuð
carry-spent = { $amount } talið
month-day = { $day }. { $month }
budget-upcoming = Framundan
budget-by-category = Eftir flokkum
budget-ceilings =
    { $count ->
        [0] Ekkert þak
        [one] { $count } þak
       *[other] { $count } þök
    }
my-spending-groups-read = Hópar taldir með: { $read } af { $total }
budget-for = Áætlun { $category }
budget-alert = Láttu mig vita við 80 %
budget-alert-hint = Reiknað á þessu tæki
budget-invalid = Ógild upphæð fyrir { $category }.
budget-offline = Áætlanir vistast aðeins á netinu. Tengstu aftur og reyndu aftur.
budget-alert-near = { $category }: { $percent } % af áætlun mánaðarins
budget-alert-over = { $category }: farið yfir áætlun mánaðarins
budget-total-near = { $percent } % af áætlun mánaðarins
budget-total-over = Farið yfir áætlun mánaðarins
my-spending-search-summary =
    { $count ->
        [one] { $count } niðurstaða
       *[other] { $count } niðurstöður
    } · { $total } · persónuleg og hópar, allir mánuðir
projects-join = Taka þátt í verkefni
projects-import-tricount = Flytja inn úr Tricount
project-actions = Aðgerðir verkefnis

status-ongoing = Í gangi
status-closed = Lokað
status-archived = Í geymslu

nav-help = Hjálp
nav-privacy = Persónuverndarstefna
nav-terms = Notkunarskilmálar
nav-legal = Lagalegar upplýsingar

leave-project-title = Yfirgefa verkefnið?
leave-project-message = Þú missir aðgang frá þessu tæki. Ef enginn meðlimur er eftir er verkefninu og öllum útgjöldum þess eytt varanlega.
leave-project-unsent = Breytingar sem bíða sendingar: { $count }. Að yfirgefa verkefnið eyðir þeim úr þessu tæki.

add-project-title = Nýtt verkefni
add-project-name-label = Heiti verkefnis
add-project-name-placeholder = Ferðin mín, Sambýlið 2024…
add-project-participants = Þátttakendur
add-project-offline = Ekki er hægt að stofna verkefni án nettengingar. Tengstu aftur og reyndu á ný.
add-project-name-required = Verkefnið þarf heiti.
add-project-recovered = Verkefni sem þú bjóst til áðan, „{ $name }“, var rétt í þessu endurheimt. Skoðaðu það áður en þú býrð til annað.
project-still-confirming = Verkefni sem þú bjóst til rétt í þessu er enn í staðfestingu. Reyndu aftur eftir tvær mínútur.

join-link-label = Deilitengill
join-link-hint = Tengillinn inniheldur afkóðunarlykilinn - afritaðu hann allan.
join-invalid-link = Þessi tengill er ekki gildur. Límdu allan deilitengilinn, þar með talið hlutann á eftir #.
join-wrong-project = Þessi tengill er fyrir annað verkefni.

import-tricount-link-label = Tricount-tengill eða -lykill
import-tricount-key-required = Sláðu inn Tricount-tengil eða -lykil.
import-tricount-unimportable = Ekkert var flutt inn: þessi Tricount er með meðlimi með Tricount-aðgang eða upphæðir sem ganga ekki upp (færslur sem um ræðir: { $count }).
projects-import = Flytja inn verkefni
import-from-tricount = Úr Tricount
import-from-file = Úr .json-skrá
import-paste = Líma af klippiborði
import-privacy = Lesið í þessu tæki. Hver útgjaldaliður er dulkóðaður áður en hann er sendur: þjónninn getur ekki lesið hann.
import-no-file = Engin skrá enn?
import-copy-prompt = Afrita fyrirmæli fyrir gervigreind
import-guide = Leiðbeiningar um sniðið (á ensku)
import-assistant-hint = Límdu fyrirmælin inn í samtalið og svo útgjöldin þín. Gervigreindin les allt: notaðu upphafsstafi í stað nafna ef þú vilt.
import-prompt-copied = Fyrirmæli afrituð
import-check-title = Yfirfara innflutninginn
import-new-project = { $currency } · nýtt verkefni
import-export-copy = { $currency } · afrit af útflutningi úr Counted
import-participants = { $count ->
    [one] { $count } þátttakandi
   *[other] { $count } þátttakendur
}
import-balances = Staða eftir innflutning · { $count ->
    [one] { $count } þátttakandi
   *[other] { $count } þátttakendur
}
import-see-all = Sjá hina { $count }
import-count-expense = { $count ->
    [one] { $count } útgjaldaliður
   *[other] { $count } útgjaldaliðir
}
import-count-transfer = { $count ->
    [one] { $count } millifærsla
   *[other] { $count } millifærslur
}
import-count-gain = { $count ->
    [one] { $count } innkoma
   *[other] { $count } innkomur
}
import-no-entries = Engin útgjöld
import-period = { $from } til { $to }
import-converted = Umreiknað úr { $currencies }
import-inferred-categories = { $count ->
    [one] { $count } útgjaldaliður fær flokk út frá heiti sínu.
   *[other] { $count } útgjaldaliðir fá flokk út frá heiti sínu.
}
import-cents-adjusted = { $count ->
    [one] { $count } skipting var leiðrétt um einn eyri.
   *[other] { $count } skiptingar voru leiðréttar um einn eyri.
}
import-legacy-negatives = { $count ->
    [one] { $count } færsla heldur neikvæðri upphæð, eins og eldri útgáfa af Counted skráði hana.
   *[other] { $count } færslur halda neikvæðri upphæð, eins og eldri útgáfa af Counted skráði þær.
}
import-export-lost = Ekki flutt yfir: endurtekin útgjöld (þau sem þegar hafa verið stofnuð haldast), sérsniðnir eða endurnefndir flokkar, tjáknið og fjárhagsáætlanir, hver gerði tilkall til hvaða þátttakanda, hver bætti hverjum útgjaldalið við. Þjónninn getur ekki lesið afritið, aðeins giskað á að það endurtaki fyrirliggjandi verkefni.
import-removed-unknown = Þessi útflutningur kemur úr eldri útgáfu: fjarlægðir þátttakendur koma aftur sem þátttakendur.
import-compare = Berðu saman við þitt eigið bókhald. Counted athugar að hver útgjaldaliður gangi upp en getur ekki vitað hvort upphæð hafi verið mislesin.
import-clear-clipboard = Hreinsa klippiborðið eftir innflutning
import-clear-clipboard-hint = Aðeins afritaða atriðið er hreinsað, ekki ferill lyklaborðsins.
import-clipboard-not-cleared = Ekki tókst að hreinsa klippiborðið.
import-confirm = Flytja inn verkefnið
import-confirm-empty = Stofna verkefnið
import-sending-title = Flytur inn
import-sent-count = Sendar færslur: { $sent } / { $total }
import-sending-hint = Útgjöldin eru dulkóðuð í þessu tæki áður en þau eru send. Hafðu Counted opið þar til þessu lýkur.
import-failed-title = Innflutningurinn mistókst
import-failed-count = { $count ->
    [one] { $count } vandamál.
   *[other] { $count } vandamál.
} Ekkert var stofnað. Lagaðu það og reyndu svo aftur.
import-entry = Færsla { $number }
import-entry-named = Færsla { $number } „{ $name }“
import-field-line = { $field }: { $message }
import-more-problems = og { $count } í viðbót
import-copy-problems = Afrita vandamálin
import-copy-problems-hint = Ef gervigreind skrifaði skrána skaltu líma þau inn í sama samtal: hún veit hvernig á að laga hana. Annars skaltu senda þau þeim sem lét þig fá skrána.
import-problems-copied = Vandamál afrituð
import-pick-again = Velja aðra skrá
import-paste-again = Líma aftur
import-pick-file = Velja skrá
import-field-project = Verkefni
import-field-participants = Þátttakendur
import-field-name = Nafn
import-field-date = Dagsetning
import-field-amount = Upphæð
import-field-paid-by = Greitt af
import-field-split = Fyrir hvern
import-field-type = Tegund
import-field-currency = Gjaldmiðill
import-field-rate = Gengi
import-field-category = Flokkur
import-field-description = Athugasemd
import-problem-unknown-field = óþekktur reitur „{ $key }“
import-problem-unknown-field-unnamed = reitarheiti er ekki hluti af sniðinu
import-problem-missing-field = reitinn „{ $key }“ vantar
import-problem-null-field = „{ $key }“ er null
import-problem-duplicate-key = „{ $key }“ kemur tvisvar fyrir í sama hlut
import-problem-wrong-shape = þetta gildi er af rangri tegund
import-problem-shape-paid-by = verður að vera nafn eða hlutur með nöfnum og upphæðum
import-problem-shape-split = verður að vera listi af nöfnum, {"{"}"amounts": ...{"}"} eða {"{"}"parts": ...{"}"}
import-problem-not-a-participant = „{ $name }“ er ekki þátttakandi
import-problem-appears-twice = „{ $name }“ kemur tvisvar fyrir
import-problem-twins = „{ $first }“ og „{ $second }“ gætu ruglast saman
import-problem-hidden = inniheldur ósýnilegt tákn ({ $char })
import-problem-too-many-marks = of mörg áherslumerki á einum staf
import-problem-empty = er tómt
import-problem-too-long = lengra en { $max } stafir
import-problem-not-positive = verður að vera jákvæð tala
import-problem-amount-out-of-range = upphæðin er utan leyfilegra marka
import-problem-too-many-decimals = fleiri en tveir aukastafir
import-problem-bad-date = „{ $value }“ verður að vera skrifað ÁÁÁÁ-MM-DD
import-problem-date-out-of-range = { $value } er utan leyfilegra marka
import-problem-sum-mismatch = samtalan ({ $total }) passar ekki við upphæðina ({ $expected })
import-problem-bad-parts = hlutar verða að vera jákvæðar tölur
import-problem-transfer-needs-split = millifærsla þarf „split“
import-problem-sends-and-receives = „{ $name }“ bæði sendir og tekur við þessari millifærslu
import-problem-currency-needs-rate = „currency“ þarf „rate“
import-problem-same-currency = „{ $code }“ er gjaldmiðill verkefnisins
import-problem-unknown-currency = óþekktur gjaldmiðill „{ $code }“
import-problem-bad-rate = gengið verður að vera jákvæð tala
import-problem-converted-out-of-range = umreiknaða upphæðin er utan leyfilegra marka
import-problem-conversion-mismatch = upphæðin passar ekki við upprunalegu upphæðina sinnum gengið
import-problem-unknown-category = óþekktur flokkur „{ $id }“
import-problem-unknown-type = óþekkt tegund „{ $value }“
import-problem-too-many-entries = of margar færslur: { $count }, að hámarki 5000
import-problem-too-many-people = { $count } manns, að hámarki 100
import-problem-no-people = engir þátttakendur
import-problem-file-total = færslurnar eru samtals meira en 10.000.000.000.000
import-problem-row-unreadable = ekki var hægt að lesa hana í útflutningnum: flyttu verkefnið aftur út úr tæki þar sem það opnast
import-refused-too-large = Skráin eða afritaði textinn er stærri en 5 MB. Skiptu henni í tvö verkefni.
import-refused-not-text = Þetta er ekki texti. Vistaðu það aftur sem .json-skrá.
import-refused-no-code = Klippiborðið inniheldur engan innflutningskóða. Afritaðu allt svar gervigreindarinnar og ýttu svo á „Líma aftur“.
import-refused-prompt = Klippiborðið inniheldur fyrirmælin, ekki svar gervigreindarinnar. Límdu fyrirmælin inn í samtalið við gervigreindina, bættu við útgjöldunum þínum, afritaðu svo allt svarið og ýttu á „Líma aftur“.
import-refused-problem-list = Klippiborðið inniheldur listann yfir vandamál. Límdu hann inn í samtalið við gervigreindina og afritaðu svo leiðrétta svarið.
import-refused-tricount = Klippiborðið inniheldur Tricount-tengil. Notaðu frekar „Úr Tricount“.
import-refused-cut-off = Svarið virðist skorið af. Biddu gervigreindina um .json-skrá í stað texta.
import-refused-malformed = Textinn er gallaður í línu { $line }, dálki { $column }. Oft vantar kommu eða gæsalappir. Biddu gervigreindina aftur um skrána.
import-refused-too-complex = Textinn er of djúpt hreiðraður eða of langur í línu { $line }, dálki { $column }.
import-refused-not-counted = Þetta er ekki innflutningsskrá frá Counted.
import-refused-newer-version = Þessi skrá kemur úr nýrri útgáfu: uppfærðu Counted.
import-refused-unreadable = Ekki tókst að lesa skrána. Vistaðu hana aftur sem .json-skrá.
import-clipboard-empty = Klippiborðið inniheldur engan texta. Afritaðu svarið aftur. Lykilorð sem er afritað úr lykilorðastjóra er aldrei lesið.
import-clipboard-denied = Counted gat ekki lesið klippiborðið. Leyfðu límingu þegar beðið er um það, eða veldu skrá.
import-clipboard-denied-ios = Counted gat ekki lesið klippiborðið. Leyfðu það í Stillingar > Counted > Líma úr öðrum forritum, eða veldu skrá.
import-clipboard-blocked-web = Counted gat ekki lesið klippiborðið. Leyfðu klippiborðið í stillingum þessa vefsvæðis, eða veldu skrá.
import-unfinished = Innflutningi er ekki lokið. Staðan verður ófullkomin þar til honum lýkur.
import-resume = Halda áfram
import-resume-wrong-file = Þetta er ekki skráin sem innflutningurinn byrjaði á. Veldu sömu skrá aftur eða afritaðu sama texta.
import-resume-tricount-changed = Þessu Tricount var breytt eftir að innflutningurinn hófst. Yfirgefðu verkefnið og fluttu það inn aftur.
import-elsewhere = Innflutningur stendur yfir í öðru tæki. Staðan verður ófullkomin þar til honum lýkur. Opnaðu verkefnið aftur síðar.
import-finish-anyway = Ljúka samt
import-finish-anyway-warning = Einhverjar færslur gæti vantað. Verkefnið sýnir stöðuna fyrir það sem var flutt inn.

### Expenses

save = Vista
saving = Vistar…
adding = Bætir við…
link-copied = Tengill afritaður
missing-encryption-key = Dulkóðunarlykil vantar.
missing-encryption-key-title = Dulkóðunarlykil vantar
missing-encryption-key-hint = Tengillinn sem þú notaðir inniheldur ekki lykilinn sem þarf til að afkóða þetta verkefni. Notaðu allan tengilinn sem sá sem stofnaði það deildi.
project-locked-hint = Þetta tæki hefur ekki lykil þessa verkefnis. Opnaðu deilitengil þess til að aflæsa því.
expenses-unreadable = Ekki er hægt að lesa sumar færslur í þessu tæki og þær eru ekki taldar með í samtölum. Uppfærðu forritið til að sjá þær.
project-unlock = Aflæsa
project-no-local-data-hint = Skráðu þig inn til að hlaða gögnum þessa verkefnis í fyrsta sinn.
project-gone-title = Þetta verkefni er ekki lengur til
project-gone-hint = Því var eytt þegar síðasti meðlimurinn yfirgaf það. Deilitengillinn virkar ekki lengur, jafnvel þótt þú opnir hann aftur.

expense-add = Bæta við útgjöldum
transfer-add = Bæta við millifærslu
expense-edit-title = Breyta útgjöldum
expense-category = Flokkur
expense-category-auto = Sjálfvirkt · { $emoji }
emoji-picker-label = Tjákn
emoji-none = Ekkert tjákn
expense-currency = Gjaldmiðill upphæðar
amount-op-add = Plús
amount-op-subtract = Mínus
amount-op-multiply = Margfalda
amount-op-divide = Deila
amount-op-equals = Jafnt og
amount-op-done = Lokið
expense-rate = Gengi (valfrjálst)
expense-rate-hint = Skildu eftir autt til að nota gengi Evrópusambandsins (InforEuro) fyrir { $month }: 1 { $from } = { $rate } { $to }.
expense-rate-invalid = Sláðu inn gengi hærra en 0.
expense-rate-unavailable = Ekkert sjálfvirkt gengi í boði - sláðu það inn handvirkt.
expense-delete-title = Eyða útgjöldum
expense-delete-message = „{ $name }“ verður eytt varanlega. Þetta er ekki hægt að afturkalla.
expense-inconsistent-amounts = Upphæðir stemma ekki
expenses-empty = Engin útgjöld
expenses-show-more = Sýna meira ({ $count } eftir)

expense-type-expense = Útgjöld
expense-type-transfer = Millifærsla
expense-type-gain = Innkoma
expense-type-group = Tegund
expense-paid-by = greitt af
expense-sent-by = sent af

expense-name-required = Heiti er nauðsynlegt.
expense-amount-not-positive = Upphæðin verður að vera hærri en 0.
expense-amount-unclear = Óskýr upphæð. Athugaðu þá rauðu.
expense-no-payer = Veldu að minnsta kosti einn greiðanda.
expense-no-debtor = Veldu að minnsta kosti einn sem skuldar.
expense-invalid-date = Þessi dagsetning er ekki gild.
expense-payers-mismatch = Greiðendur nema samtals { $sum }, sem passar ekki við upphæð útgjaldanna ({ $total }).
expense-debtors-mismatch = Skuldarar nema samtals { $sum }, sem passar ekki við upphæð útgjaldanna ({ $total }).

participants-none = Enginn
participants-everyone = Allir ({ $count })
participants-some = { $count } af { $total }
participants-select-all = Velja alla
participants-by-shares = Eftir hlutum
split-amounts = Upphæðir
participants-remaining = { $amount } eftir
participants-over-by = { $amount } umfram
participants-who-paid = Hver borgaði?
participants-who-received = Hver fékk?
participants-who-transfers = Hver millifærir?
participants-who-receives = Hver tekur við?
participants-for-whom = Fyrir hvern?

stats-total-expenses = Heildarútgjöld
stats-my-expenses = Mín útgjöld

tab-expenses = Útgjöld
tab-balance = Staða
tab-reimbursements = Gera upp
balance-gets-back = Fær til baka
balance-owes = Skuldar
balance-settled = Uppgert
reimbursements-empty-title = Allt gert upp!
reimbursements-empty-hint = Uppgjörstillögur birtast hér þegar reikningar stemma ekki
reimbursement-owes = { $debtor } skuldar { $creditor }
reimbursement-record = Gera upp
settlement-recorded = Uppgjör skráð.
reimbursement-pay-with = Borga
reimbursement-pay-shared-by-title = Deilt af { $name }
reimbursement-pay-check-recipient = Athugaðu nafn viðtakanda sem forritið þitt sýnir áður en þú sendir.
reimbursement-pay-title = Borga { $name }
reimbursements-mine-title = Þú skuldar
reimbursements-others-title = Aðrar endurgreiðslur
copy = Afrita

user-selection-title = Hvaða þátttakandi ert þú?
user-selection-hint = Veldu nafnið þitt af listanum.
user-selection-required = Veldu þátttakanda.
identity-claimed = Tengt við aðgang
identity-claimed-by = Aðgangur { $name }
identity-taken-repick = Annar aðgangur hefur gert tilkall til þátttakandans sem þú notaðir. Veldu annan.
participant-gone-repick = Þátttakandinn sem þú notaðir hefur verið fjarlægður úr þessu verkefni. Veldu annan.

edit-project-title = Breyta verkefni
edit-project-new-badge = nýtt
edit-project-deferred-new-members = að bæta við nýjum meðlimum
edit-project-deferred-removals = að fjarlægja meðlimi
edit-project-offline-deferred = Án nettengingar: { $items } tekur gildi þegar þú tengist aftur.

export-failed = Útflutningur mistókst: { $reason }

history-expense-added = Útgjöldum bætt við: { $name }
history-expense-edited = Útgjöldum breytt: { $name }
history-expense-deleted = Útgjöldum eytt: { $name }
move-expense = Færa í verkefni
move-expense-title = Færa í…
move-current = Núverandi
move-converted = { $currency }, umreiknað á gengi mánaðarins
move-note-personal = Þú velur í næsta skrefi hver greiddi og fyrir hvern. Útgjöldin fara úr Mín útgjöld.
move-note-group = Útgjöldin fara úr { $project } hjá öllum meðlimum og staða hópsins verður reiknuð aftur. Þú velur í næsta skrefi hver greiddi og fyrir hvern.
move-banner = Frá { $from } í { $to }
move-submit = Færa
move-done = Útgjöld færð í { $project }
history-expense-moved = Útgjöld færð í annað verkefni: { $name }
personal-badge = Eigið
move-members =
    { $count ->
        [one] { $count } meðlimur
       *[other] { $count } meðlimir
    }
history-project-edited = Verkefni breytt: { $name }
history-name-changed = Heiti: „{ $from }“ → „{ $to }“
history-description-added = Lýsingu bætt við: „{ $value }“
history-description-removed = Lýsing fjarlægð: „{ $value }“
history-description-changed = Lýsing: „{ $from }“ → „{ $to }“

### Sweep

field-amount = Upphæð
expense-name-placeholder = Veitingastaður, matvörur…
name-suggestions = Tillögur
expense-actions = Aðgerðir útgjalda
expense-your-share = Þinn hluti
expense-your-share-value = Þinn hluti: { $amount } { $currency }
expense-share-percent = { $percent }%
expense-added-by = Bætt við af { $name }, { $date }
expense-inconsistent-detail = Upphæðir stemma ekki: { $paid } greitt, { $owed } skuldað, fyrir útgjöld upp á { $total }. Breyttu útgjöldunum til að laga það.
missing-access-key = Aðgangslykil vantar. Opnaðu þetta verkefni í gegnum deilitengil þess.
filter-all = Allt
filter-my-payments = Mínar greiðslur
filter-my-debts = Það sem ég skulda
expense-filter-group = Sía
expenses-search = Leita í útgjöldum
expenses-no-match = Engin útgjöld passa.
expenses-search-open = Leita
expenses-search-clear = Hreinsa leit
expenses-search-summary =
    { $count ->
        [one] { $count } niðurstaða
       *[other] { $count } niðurstöður
    } · { $total } · allir mánuðir
participants-shares-for = Hlutir fyrir { $name }
participants-amount-for = Upphæð fyrir { $name }
participants-unfix = Opnaðu upphæðina fyrir { $name }
reimbursement-add = Bæta við uppgjöri
project-forget = Fjarlægja af listanum mínum
project-history-title = Saga
history-kind-add = Bætt við
history-kind-delete = Eytt
history-kind-edit = Breytt
export = Flytja út
export-json = Flytja út JSON
export-csv = Flytja út CSV
share-link = Deila
copy-link = Afrita tengil
in-app-browser = Haltu áfram í vafranum þínum: þetta forrit gæti týnt verkefninu.
copy-link-failed = Tókst ekki að afrita tengilinn
open-in-app = Opna í forritinu
not-found-title = Síða fannst ekki
not-found-back = Aftur í verkefni

### Charts

charts-period = Tímabil
period-all = Allt
period-month = Mánuður
period-3months = 3 mán.
period-year = Ár
period-custom = Sérsniðið
charts-tab-categories = Flokkar
charts-tab-trends = Þróun
charts-total-spent = Samtals eytt
charts-avg-per-person = Meðaltal á mann
charts-expense-count =
    { $count ->
        [one] { $count } útgjaldaliður
       *[other] { $count } útgjaldaliðir
    }
charts-nothing-to-show = Ekkert að sýna
charts-my-share-skipped =
    { $count ->
        [one] 1 verkefni er ekki talið með - enginn þátttakandi valinn eða gögn þess hlóðust ekki.
       *[other] { $count } verkefni eru ekki talin með - enginn þátttakandi valinn eða gögn þeirra hlóðust ekki.
    }

### Categories

category-food = Matur
category-transport = Samgöngur
category-accommodation = Gisting
category-leisure = Afþreying
category-shopping = Verslun
category-services = Þjónusta
category-parties-gifts = Veislur og gjafir
category-other = Annað
categories-manage = Sýsla með flokka
categories-title = Flokkar
categories-yours = Þínir flokkar
categories-builtin = Sjálfgefnir
categories-add = Bæta við flokki
categories-in-parent = í flokknum { $parent }
categories-renamed-from = endurnefndur · upphaflega { $name }
categories-hidden-hint = falinn · útgjöldin fara í flokkinn { $other }
categories-always-shown = alltaf sýndur
categories-hidden = Falinn
categories-new = Nýr flokkur
categories-edit = Breyta flokki
categories-parent = Talinn með í
categories-parent-hint = Í tölfræði allra verkefna þinna telst { $name } með í flokknum { $parent }.
categories-create = Stofna
categories-hide = Fela þennan flokk
categories-hide-hint = Útgjöld hans birtast öllum meðlimum í flokknum { $other }.
categories-delete-title = Eyða „{ $name }“?
categories-delete-body = Útgjöldin sem um ræðir ({ $count }) fara aftur í flokkinn { $parent }. Engum útgjöldum er eytt.
categories-delete-body-unknown = Útgjöld hans fara aftur í flokkinn { $parent }. Engum útgjöldum er eytt.
categories-delete-warning = Flokkurinn hverfur hjá öllum meðlimum verkefnisins.
categories-summary-created = Stofnaðir: { $count }
categories-summary-renamed = Endurnefndir: { $count }
categories-summary-hidden = Faldir: { $count }
categories-summary-default = Engir eigin flokkar
categories-offline = Aðeins er hægt að sýsla með flokka á netinu. Tengstu aftur og reyndu aftur.
categories-error-too-many = Verkefni getur haft í mesta lagi 20 eigin flokka.
categories-error-full = Þetta verkefni hefur náð hámarksfjölda flokka.
categories-error-name = Gefðu flokknum heiti.
categories-error-missing = Þessum flokki var breytt á meðan. Lokaðu og reyndu aftur.
history-category-created = Flokkur stofnaður: { $name }
history-category-edited = Flokki breytt: { $name }
history-category-deleted = Flokki eytt: { $name }
default-shares-title = Sjálfgefin skipting
default-shares-caption = Sjálfgefnir hlutir þegar þú bætir við útgjaldalið
default-shares-less = Einum hlut færra fyrir { $name }
default-shares-more = Einum hlut fleira fyrir { $name }
default-shares-count =
    { $count ->
        [one] { $count } hlutur
       *[other] { $count } hlutir
    }
charts-project = Verkefni
charts-all-projects = Öll verkefni
charts-date-from = Frá
charts-date-to = Til
charts-total = Samtals
charts-tab-people = Fólk
charts-tab-projects = Verkefni
charts-scope = Útgjöld hvers
charts-scope-group = Hópur
charts-scope-me = Ég
charts-currency = Gjaldmiðill
charts-my-share = Minn hluti
charts-share-of-total = { $pct }% af { $total }
charts-i-paid = Ég greiddi
charts-paid-more = { $amount } meira en minn hluti
charts-paid-less = { $amount } minna en minn hluti
charts-paid-even = Nákvæmlega minn hluti
charts-part-title = Þinn hluti í hverjum flokki
charts-part-desc = Grátt er það sem hópurinn eyddi, litur það sem þú notaðir.
charts-breakdown-title = Sundurliðun eftir flokkum
charts-breakdown-desc = Pikkaðu á sneið eða línu til að sjá útgjöldin.
charts-of-total = { $amount } af { $total }
charts-show-all = Sýna allt ({ $count })
charts-show-less = Sýna færri
charts-spend-title = Útgjöld yfir tíma
charts-group-by = Flokka eftir
bucket-day = Dagur
bucket-week = Vika
bucket-month = Mánuður
charts-avg = meðalt.
charts-cat-title-day = { $category }, dag frá degi
charts-cat-title-week = { $category }, viku frá viku
charts-cat-title-month = { $category }, mánuð frá mánuði
charts-cat-desc = Veldu flokk til að fylgjast með honum yfir tíma.
charts-running-title = Uppsöfnuð summa
charts-running-desc = Frá { $date }.
charts-avg-per-day = { $amount } / dag að meðaltali
charts-avg-per-week = { $amount } / viku að meðaltali
charts-avg-per-month = { $amount } / mánuð að meðaltali
charts-people-title = Hver bar hópinn
charts-people-desc = Hvað hver greiddi, við hlið þess sem hann notaði.
charts-paid = Greitt
charts-fair-share = Sanngjarn hluti
charts-you = (þú)
charts-net-more = greiddi meira
charts-net-less = greiddi minna
charts-balance-title = Staðan þín yfir tíma
charts-balance-desc = Fyrir ofan línuna skuldar hópurinn þér. Fyrir neðan skuldar þú hópnum.
charts-owed = Þú átt inni
charts-owe = Þú skuldar
charts-projects-title = Þinn hluti eftir verkefni
charts-projects-desc = Summur eru haldnar eftir gjaldmiðli.
history-empty = Engir atburðir
history-by = Af { $name }
not-found-hint = Þessi síða er ekki til eða hefur verið færð.
payers-title-paid-by = Greitt af
payers-title-sender = Sendandi
payers-title-received-by = Móttekið af
gain-rule-notice = Héðan í frá skuldar sá sem fær innkomu hinum þeirra hlut. Staðan í þessum hópi hefur breyst og uppgerður hópur getur aftur sýnt skuldir: gerðu þær upp með millifærslu.
gain-rule-notice-dismiss = Skil
debtors-title-debtors = Skuldar
debtors-title-recipients = Viðtakendur
debtors-title-beneficiaries = Njótendur
debtors-title-for = Fyrir
debtors-title-recipient = Viðtakandi
expense-split-between = skipt á milli { $count }
expense-people =
    { $count ->
        [one] { $count } manneskja
       *[other] { $count } manneskjur
    }

### Welcome

welcome-title = Bókhaldið þitt kemur engum öðrum við.
welcome-subtitle = Skiptu útgjöldum með vinum.
welcome-note = Ókeypis. Enginn aðgangur nauðsynlegur. Engar auglýsingar.
welcome-link-title = Einn hlekkur og allir taka þátt.
welcome-link-body = Enginn þarf að stofna aðgang.
welcome-link-account = Aðgangur? Aldrei skylda. Hann nýtist til að finna verkefnin þín í öðru tæki, bjóða vinum úr appinu og deila greiðsluupplýsingunum þínum.
welcome-demo-project = Helgi í Lyon
welcome-private-title = Enginn getur lesið reikningana þína. Ekki einu sinni við.
welcome-private-body = Nöfn, upphæðir, verkefni: allt er dulkóðað á tækinu þínu. Þú ein(n) hefur lykilinn.
welcome-private-names = Nöfn
welcome-private-amounts = Upphæðir
welcome-private-projects = Verkefni
welcome-scan-title = Taktu mynd af kvittuninni.
welcome-scan-body = Upphæð, dagsetning og flokkur fyllast út sjálfkrafa. Allt gerist í símanum þínum. Myndin er ekki geymd.
welcome-eu-title = 100% evrópskt
welcome-no-ads = Engar auglýsingar
welcome-no-trackers = Engir rekjarar
welcome-step = Skref { $current } af { $total }
welcome-next = Áfram
welcome-skip = Sleppa
welcome-start = Byrja
welcome-how-it-works = Hvernig virkar þetta nákvæmlega?

### Help

help-intro = Algeng spurning? Ýttu til að sjá svarið.
help-create-project-q = Hvernig stofna ég verkefni?
help-create-project-a = Á heimaskjánum ýtirðu á +-hnappinn neðst. Gefðu verkefninu heiti, veldu gjaldmiðil og þá ertu til.
help-add-participants-q = Hvernig bæti ég við þátttakendum?
help-add-participants-a = Opnaðu verkefnið og bættu við þátttakendum af meðlimalistanum. Hver þátttakandi getur borgað fyrir eða skuldað vegna útgjalda.
help-share-project-q = Hvernig deili ég verkefni?
help-share-project-a = Deildu vefslóð verkefnisins (þeirri í veffangastikunni). Allir sem hafa tengilinn geta skoðað og breytt verkefninu.
help-add-expense-q = Hvernig bæti ég við útgjöldum?
help-add-expense-a = Inni í verkefni ýtirðu á +, slærð inn upphæðina, hver borgaði og á milli hverra á að skipta. Þú getur líka valið aðra dagsetningu en daginn í dag.
help-types-q = Hver er munurinn á útgjöldum, millifærslu og innkomu?
help-types-expense = - kaup sem ein manneskja gerði og skipt er á milli nokkurra.
help-types-transfer = - endurgreiðsla frá einni manneskju til annarrar, án skiptingar.
help-types-gain = - peningar sem fengust (endurgreiðsla, gjöf) og tilheyra nokkrum: sá sem fékk þá skuldar hinum þeirra hlut.
help-gain-filter-q = Hvar finn ég innkomu í síunum?
help-gain-filter-a = Innkoma sem þú fékkst er undir „Það sem ég skulda“: þú skuldar hinum þeirra hlut. Innkoma sem þú átt hlut í er undir „Mínar greiðslur“.
help-past-date-q = Get ég dagsett útgjöld aftur í tímann?
help-past-date-a = Já, dagsetningarreiturinn er frjáls. Stofntími færslunnar er geymdur sér.
help-who-owes-q = Hvernig reiknar Counted út hver skuldar hvað?
help-who-owes-a = Counted reiknar nettóstöðu hvers þátttakanda (það sem hann lagði út mínus það sem hann skuldar) og leggur svo til stystu röð millifærslna sem gerir upp við alla.
help-minimal-transfers-q = Af hverju er fjöldi tillagðra millifærslna í lágmarki?
help-minimal-transfers-a = Reikniritið parar fyrst saman stöður sem jafnast nákvæmlega út og fer svo yfir afganginn frá stærsta kröfuhafa til stærsta skuldara. Niðurstaðan: færri millifærslur til að gera allt upp.
help-import-tricount-q = Hvernig flyt ég inn verkefni úr Tricount?
help-import-tricount-a = Á heimaskjánum ýtirðu á „+“-hnappinn neðst og svo
help-import-tricount-b = Límdu deilitengil Tricount-verkefnisins sem þú vilt flytja inn.
help-import-json-q = Hvernig flyt ég inn útgjöld úr öðru forriti eða töflureikni?
help-import-json-a = Counted les JSON-skrá á innflutningssniði sínu og gervigreind getur skrifað hana út frá nánast hverju sem er. Ýttu á „+“, svo á „Flytja inn verkefni“ og „Afrita fyrirmæli fyrir gervigreind“, eða veldu skrá sem þú átt þegar.
help-encryption-q = Eru gögnin mín dulkóðuð?
help-encryption-a = Já. Counted sameinar tvær tryggingar:
help-encryption-e2ee-term = Enda-í-enda dulkóðun
help-encryption-e2ee-def = - allt á milli þín og þjónsins ferðast dulkóðað.
help-encryption-zero-term = Enginn aðgangur
help-encryption-zero-def = - þú dulkóðar gögnin áður en þú sendir þau og þjónninn geymir aðeins dulritaðan texta. Við höfum enga leið til að lesa hann.
help-encryption-see = Nánar má lesa í
help-forgot-password-q = Hvað gerist ef ég gleymi lykilorðinu mínu?
help-forgot-password-warning = Enginn getur endurheimt það fyrir þig.
help-forgot-password-a = Lykilorðið þitt verndar dulkóðunarlyklana þína og er aldrei sent til okkar: enginn - ekki einu sinni við - getur afkóðað verkefnin þín fyrir þig. Geymdu það á öruggum stað, helst í lykilorðastjóra.
help-forgot-password-recovery = Með endurheimtarlyklinum úr Stillingum velur þú nýtt lykilorð og færð allt aftur. Án endurheimtarlykils eyðir gleymt lykilorð kjörstillingum þínum, greiðsluupplýsingum og kóðum vina.
help-archive-delete-q = Hvernig set ég verkefni í geymslu eða eyði því?
help-archive-delete-a = Á verkefnaskjánum opnarðu valmyndina og velur
help-archive-delete-b = til að fela það en halda því. Verkefni er eytt fyrir fullt og allt þegar síðasti meðlimurinn yfirgefur það.
help-delete-account-q = Hvernig eyði ég aðganginum mínum?
help-delete-account-a = Opnaðu Stillingar og notaðu „Eyða aðganginum mínum“. Það gerist strax og er ekki hægt að afturkalla.
help-contact = Önnur spurning? Skrifaðu okkur á

# Receipt scanning (mobile only)
expense-scan = Skanna kvittun
scan-in-progress = Les kvittunina…
scan-error-capture = Tókst ekki að taka myndina. Reyndu aftur eða sláðu útgjöldin inn handvirkt.
scan-error-unreadable = Ekkert læsilegt á þessari kvittun. Sláðu útgjöldin inn handvirkt.
scan-check-amount = Athugaðu heildarupphæðina - hún var ekki skýrt prentuð.
scan-take-photo = Taka mynd
scan-choose-photo = Velja mynd
expense-converted-from = Greitt { $amount } { $from } · 1 { $from } = { $rate } { $to }
project-currency = Gjaldmiðill
project-currency-locked = Gjaldmiðillinn er festur þegar verkefnið er stofnað.
currency-search = Leita að gjaldmiðli

update-required-title = Uppfærslu krafist
update-required-body = Þessi útgáfa af Counted er of gömul til að tala við þjóninn. Uppfærðu hana til að halda áfram að nota forritið.
update-required-button = Uppfæra

notifications-label = Tilkynningar
notifications-title = Tilkynningar
notifications-empty = Ekkert nýtt
notifications-reminder = Þú skuldar { $amount } í { $project }

friends-title = Vinir
friends-signedout-title = Bjóddu vinum þínum án tengils
friends-add-title = Bæta við vini
friends-add-from-project = Bæta við sem vini
friends-status-friend = Vinir
friends-status-sent = Send
friends-request-sent = Beiðni send
friends-no-account-key = Skráðu þig inn aftur til að stjórna vinum þínum á þessu tæki.
friends-incoming-title = Beiðnir
friends-accept = Samþykkja
friends-decline = Hafna
friends-list-title = Vinir mínir
friends-remove = Fjarlægja
friends-remove-confirm-title = Fjarlægja vin
friends-remove-confirm-message = { $email } verður ekki lengur meðal vina þinna, og þú ekki meðal þeirra. Hvort ykkar sem er getur sent nýja beiðni síðar.
friends-no-key = Ekki tilbúið enn
friends-key-mismatch = Þjónninn sendi opinberan lykil fyrir aðganginn þinn sem passar ekki við einkalykilinn þinn. Öryggiskóðinn þinn er falinn og boð eru óvirk í þessu tæki: einhver gæti verið að eiga við þjóninn.
keypair-mismatch = Lyklarnir sem þjónninn sendi fyrir reikninginn þinn passa ekki við þá sem eru á þessu tæki. Boð og lyklaskipti eru slökkt hér þar til þeir passa: einhver gæti verið að eiga við þjóninn.
friends-outgoing-title = Sendar
friends-notify = Láta vita með skilaboðum
friends-notify-message = Ég er að skipta yfir í Counted fyrir sameiginleg útgjöld okkar. Ókeypis skráning á https://counted.fr með netfanginu { $email }: vinabeiðnin mín bíður þar.
friends-notify-copied = Skilaboð afrituð
friends-notify-copy-failed = Ekki tókst að afrita skilaboðin
guests-hint-later = Seinna
invite-friends-title = Bjóða vinum
invite-friends-hint = Lykill verkefnisins er dulkóðaður fyrir hvern vin á þessu tæki. Þjónninn sér hann aldrei.
invite-friends-empty = Engir vinir til að bjóða enn.
invite-friends-button = Bjóða
invite-sent = { $count ->
    [one] Boð sent
   *[other] { $count } boð send
}
invitation-badge = Boð
invitation-to = Taka þátt í „{ $name }“
invitation-to-unnamed = Taka þátt í verkefni
invitation-unreadable = Ekki er hægt að opna þetta boð á þessu tæki
invitation-from = Frá { $email }
invitation-accept = Taka þátt
invitation-decline = Hafna

# Participants in the create and edit modals, and the "who are you?" picker - see
# docs/plans/friends.md §11.
participants-you-badge = Þú
participants-others = Aðrir þátttakendur
participants-removed = Fjarlægðir
participant-restore = Endurheimta
participants-duplicate = „{ $name }“ er þegar á listanum.
participants-input-label = Bæta við vini eða skrifa nafn
participants-input-placeholder = Vinur eða hvaða nafn sem er
participants-suggest-friend = Vinur · tekur þátt sem „{ $name }“, fær boð
participants-suggest-not-ready = Vinur · ekki tilbúinn enn
participants-suggest-guest = Bæta „{ $text }“ við
participants-suggest-guest-sub = Gestur
participants-friends = Vinir þínir
participants-all-friends = Allir vinir
participants-invite-badge = Bjóða
participants-guest-badge = Gestur
participants-rename = Endurnefna { $name }
participants-remove = Fjarlægja { $name }
participants-rename-label = Nýtt nafn
participants-rename-save = Vista nafnið
participants-rename-hint = Nafnið sem allir sjá í þessu verkefni. Boðið fer samt til { $email }.
participants-invited-badge = Boðið
participants-invited-sub = { $email } · ekki samþykkt enn
participants-invited-pending = Boð ekki samþykkt enn
participants-unlinked = Ekki tengt aðgangi
add-project-create-invite = Stofna og bjóða { $count }
edit-project-save-invite = Vista og bjóða { $count }
edit-project-you-are = Í þessu verkefni ert þú { $name }
edit-project-no-identity = Þú hefur ekki enn valið hver þú ert
edit-project-switch = Skipta
edit-project-choose = Velja
invite-failed = Ekki tókst að senda þessi boð: { $emails }
invite-waiting = Þessir vinir þurfa að opna Counted einu sinni áður en hægt er að bjóða þeim: { $emails }
key-offer-title = Opna { $name }?
key-offer-body = Þú fékkst nýjan aðgang að þessu verkefni. Samþykktu hann ef hann kemur frá einhverjum sem þú þekkir.
key-offer-use = Opna
invite-again = Bjóða aftur
friend-picker-title = Bæta við vinum
user-selection-invited-hint = { $email } bauð þér í „{ $project }“.
user-selection-suggested = Tillaga
user-selection-suggested-sub = { $email } bætti þér við undir þessu nafni
user-selection-confirm-as = Ég er { $name }
user-selection-missing = Er nafnið þitt ekki hér? Biddu þátttakanda að bæta þér við í stillingum verkefnisins.

## Endurteknir kostnaðarliðir

repeat-label = Endurtaka
repeat-none = Endurtekst ekki
repeat-weekly = Vikulega
repeat-biweekly = Aðra hverja viku
repeat-monthly = Mánaðarlega
repeat-quarterly = Á 3 mánaða fresti
repeat-yearly = Árlega
repeat-every-weeks = Á { $count } vikna fresti
repeat-every-months = Á { $count } mánaða fresti
repeat-every-years = Á { $count } ára fresti
repeat-custom = Sérsniðið…
repeat-every = Á fresti:
repeat-unit-weeks = vikur
repeat-unit-months = mánuðir
repeat-unit-years = ár
repeat-on-weekday = á { $weekday }
repeat-on-day = þann { $day }.
repeat-on-day-month = þann { $day }. { $month }
repeat-month-end = Í styttri mánuðum lendir hann á síðasta degi.
repeat-ends = Lýkur
repeat-ends-never = Aldrei
repeat-ends-on = Á dagsetningu
repeat-ends-after = Eftir
repeat-fewer = Færri
repeat-more = Fleiri
repeat-last-on = síðast { $date }
repeat-variable = Upphæðin breytist í hvert sinn
repeat-variable-hint = Hver og einn bætist við með síðustu upphæð og er merktur „á eftir að staðfesta“.
repeat-done = Lokið
repeat-no-end = Engin lok
repeat-until = Til { $date }
repeat-occurrences = Fjöldi skipta: { $count }
repeat-offline = Krefst tengingar. Samt er hægt að bæta kostnaðinum sjálfum við.
repeat-foreign = Endurtekst sem { $amount } { $currency }, umreiknað einu sinni á gengi dagsins. Þú færð viðvörun ef gengið breytist um meira en 5 %.
repeat-backfill = Byrjar í fortíðinni. Kostnaður bættur við núna: { $count }.
add-and-repeat = Bæta við og endurtaka
weekday-1 = mánudegi
weekday-2 = þriðjudegi
weekday-3 = miðvikudegi
weekday-4 = fimmtudegi
weekday-5 = föstudegi
weekday-6 = laugardegi
weekday-7 = sunnudegi
recurring-title = Endurtekinn kostnaður
recurring-strip = Endurtekinn kostnaður: { $count }
recurring-next = Næst: { $name }, { $date }
recurring-to-confirm = Á eftir að staðfesta: { $count }
recurring-per-month = Á mánuði, u.þ.b.
recurring-your-share = Þinn hluti
recurring-active = Virkir
recurring-paused = Í hléi
recurring-finished = Lokið
recurring-paid-by = greitt af { $name }
recurring-next-on = Næst { $date }
recurring-progress = { $done } af { $total }
recurring-rate-badge = Gengi breytt um { $percent } %
recurring-empty = Ekkert endurtekst enn. Veldu „Endurtaka“ þegar þú bætir við kostnaði: leiga, áskriftir, reikningar.
recurring-next-ones = Næstu
recurring-added-so-far = Bætt við hingað til
recurring-set-up-by = Stofnað af
recurring-pause = Gera hlé
recurring-resume = Halda áfram
recurring-stop = Hætta að endurtaka
recurring-stop-title = Stöðva „{ $name }“?
recurring-stop-message = Hann endurtekst ekki lengur. Kostnaður sem þegar hefur verið bætt við helst.
recurring-resume-title = Halda „{ $name }“ áfram?
recurring-resume-message = Næst { $date }. Dagsetningum sem féllu niður í hléinu er ekki bætt við.
recurring-edit-title = Breyta endurteknum kostnaði
recurring-edit-banner = Breytingar gilda frá { $date }. Kostnaður sem þegar hefur verið bætt við helst óbreyttur.
recurring-next-on-label = Næst
recurring-next-too-early = Næsta dagsetning verður að vera á eftir síðasta kostnaði sem bætt var við.
recurring-use-stop = Notaðu „Hætta að endurtaka“ á endurtekna kostnaðinum til að ljúka honum.
recurring-drift = Gengi { $currency } hefur breyst um { $percent } % frá stofnun. Hver og einn bætist enn við sem { $amount } { $project_currency } (1 { $currency } = { $rate }). Á gengi dagsins væri það { $today_amount } { $project_currency }.
recurring-use-rate = Nota gengi dagsins
recurring-keep = Halda { $amount } { $currency }
recurring-added = Endurtekinn kostnaður bættur við: { $count }
recurring-blocks-removal = Ekki er enn hægt að fjarlægja { $name }: hluti af { $rules }. Taktu { $name } út úr þeim eða stöðvaðu þá og vistaðu aftur.
history-recurring-added = Bætt við sjálfkrafa: { $name } ({ $date })
history-recurring-created = Endurtekin útgjöld stofnuð: { $name }
history-recurring-edited = Endurteknum útgjöldum breytt: { $name }
history-recurring-paused = Endurtekin útgjöld sett í hlé: { $name }
history-recurring-resumed = Endurtekin útgjöld hafin á ný: { $name }
history-recurring-stopped = Endurtekin útgjöld stöðvuð: { $name }
occurrence-recurring = Endurtekinn kostnaður
occurrence-auto = Bætt við sjálfkrafa af endurteknum kostnaði.
occurrence-auto-next = Bætt við sjálfkrafa af endurteknum kostnaði. Næst { $date }.
occurrence-auto-stopped = Bætt við sjálfkrafa af endurteknum kostnaði sem hefur síðan verið stöðvaður.
occurrence-manage = Stjórna
estimate-badge = Á eftir að staðfesta
planned-badge = Áætlað
catch-up-add = Bæta við á { $day }
evening-reminder-offer = Áminning kl. { $time }?
evening-reminder-no = Nei takk
evening-reminder-yes = Já
evening-reminder-title = Kvöldáminning
evening-reminder-time = Tími áminningar
evening-reminder-text = Einhver útgjöld í dag?
category-parts-title = Fleiri flokkar
category-parts-single = Bara einn
category-parts-add = Flokkur
category-parts-too-much = Flokkarnir ná samtals allri upphæðinni eða meira.
category-parts-row = { $category } · { $count } flokkar
wallets-title = Kort og reikningar
wallets-unspecified = Ekki tilgreint
wallets-groups = Hópar
wallets-error-too-many = Átta að hámarki: settu eitt í geymslu fyrst.
wallet-sheet-title = Kort eða reikningur
wallet-deferred = Mánaðaruppgjör
wallet-debit-day = Skuldfært þann
wallet-debit-on = Skuldfært þann { $day }. { $month }
wallet-paid-with = Greitt með
wallet-archive = Setja í geymslu
wallets-offline = Aðeins er hægt að sýsla með kort og reikninga á netinu. Tengstu aftur og reyndu aftur.
wallets-error-name = Gefðu því heiti.
wallets-error-missing = Þessu var breytt á meðan. Lokaðu og reyndu aftur.
history-wallet-added = Korti eða reikningi bætt við: { $name }
history-wallet-edited = Korti eða reikningi breytt: { $name }
history-wallet-archived = Kort eða reikningur sett í geymslu: { $name }
expense-pending = Í bið
estimate-title = Upphæð á eftir að staðfesta.
estimate-body = Bætt við með fyrri upphæð. Sláðu inn rétta upphæð þegar hún liggur fyrir.
estimate-confirm = Staðfesta upphæð
apply-to = Gildir um
apply-this-only = Aðeins þennan kostnað
apply-and-next = Þennan og þá næstu
apply-and-next-hint = Endurtekni kostnaðurinn breytist frá { $date }
apply-rule-failed = Kostnaðurinn var vistaður, en endurtekna kostnaðinum var ekki breytt.
occurrence-delete-message = „{ $name }“ frá { $date } verður eytt varanlega. Hann heldur áfram að endurtakast og þessi dagsetning kemur ekki aftur.
occurrence-delete-one = Eyða aðeins þessum
occurrence-delete-stop = Eyða og hætta að endurtaka
error-recurring-clock = Klukka þessa tækis er of fljót. Athugaðu dagsetningu og tíma.
error-recurring-not-found = Þessi endurtekni kostnaður er ekki lengur til.
error-recurring-stale = Einhver breytti þessum endurtekna kostnaði á meðan. Hann var endurhlaðinn: athugaðu hann og vistaðu aftur.
error-too-many-recurring = Verkefnið hefur þegar 50 endurtekna kostnaðarliði. Stöðvaðu einn sem þú þarft ekki lengur til að bæta við nýjum.
error-user-in-recurring = Þátttakandinn er hluti af endurteknum kostnaði. Fjarlægðu þátttakandann þaðan eða stöðvaðu kostnaðinn fyrst.

home-owed-to-you = Þú átt inni
home-you-owe = Þú skuldar
home-details-show = Sýna nánar
home-details-hide = Fela nánar
home-all-settled = Allt er uppgert
home-pay = Borga
home-remind = Minna á
home-remind-message = Smá áminning: enn eru endurgreiðslur ógerðar í { $project }.
home-remind-sent = Áminning send
home-row-owed = þú átt inni
home-row-owe = þú skuldar
home-row-settled = Uppgert
home-row-quits = Þitt er uppgert
home-row-pending =
    { $count ->
        [one] { $count } endurgreiðsla í bið
       *[other] { $count } endurgreiðslur í bið
    }
home-totals-partial = Án verkefna án gengis
error-account-key-changed = Lykill reikningsins þíns breyttist í öðru tæki. Skráðu þig inn aftur til að halda áfram.
settings-security = Öryggi
settings-change-password-hint = Verkefnin þín og gögnin haldast óbreytt. Önnur tæki þín eru skráð út.
change-password-title = Breyttu lykilorðinu þínu
change-password-current = Núverandi lykilorð
change-password-new = Nýtt lykilorð
change-password-confirm = Staðfestu nýja lykilorðið
change-password-mismatch = Nýju lykilorðin tvö passa ekki saman.
change-password-submit = Breyta lykilorði
change-password-submitting = Breyti…
change-password-done = Lykilorði breytt. Önnur tæki þín voru skráð út.
error-rotation-incomplete = Reikningurinn þinn breyttist á meðan. Reyndu aftur.
error-key-lifecycle-unavailable = Ekki í boði enn: fyrst þurfa allir nýjustu útgáfu appsins.
compromised-title = Breyta lykilorði og lyklum
compromised-body = Lykilorðinu þínu og lyklum reikningsins er skipt út og öll önnur tæki eru skráð út. Vinir þínir sjá öryggiskóðann þinn breytast: berðu hann aftur saman við þá.
compromised-switch = Lykilorðið mitt gæti hafa lekið
compromised-switch-hint = Skiptir líka um lykla reikningsins.
compromised-recovery-note = Þú færð nýjan endurheimtarlykil.
compromised-submit = Skipta um lykilorð og lykla
compromised-done = Lykilorði og lyklum reikningsins skipt út. Biddu vini þína að bera saman nýja öryggiskóðann þinn.
friends-code-matches = Kóðinn passar
friends-code-trusted = Kóði staðfestur.
settings-recovery-key = Endurheimtarlykill
settings-recovery-key-pending = Nýr lykill kemur í staðinn { $when }. Varstu þetta ekki þú? Hættu við með núverandi lykli.
settings-recovery-key-pending-new = Nýi lykillinn þinn tekur gildi { $when }.
recovery-key-cancel-replacement = Hætta við nýja lykilinn
recovery-key-title = Endurheimtarlykillinn þinn
recovery-key-body = Skrifaðu hann niður eða vistaðu þar sem aðeins þú nærð til hans. Counted getur hvorki sýnt hann aftur né sótt hann fyrir þig.
recovery-key-copy = Afrita
recovery-key-copied = Afritað
recovery-key-save = Vista sem skrá
recovery-key-print = Prenta
recovery-key-next = Áfram
recovery-key-confirm-last = Til að athuga hvort þú afritaðir lykilinn rétt skaltu slá inn síðustu 4 stafina í honum.
recovery-key-confirm-mismatch = Stafirnir passa ekki. Athugaðu þá og reyndu aftur.
recovery-key-password-body = Sláðu inn lykilorðið til að vista lykilinn á reikninginn.
recovery-key-submit = Vista lykilinn
recovery-key-done = Endurheimtarlykill vistaður.
recovery-key-replacement-done = Nýr lykill vistaður. Hann kemur í stað núverandi eftir 72 klukkustundir; þangað til virkar núverandi enn.
recovery-key-field = Endurheimtarlykill
recovery-key-file-intro = Endurheimtarlykill Counted
recovery-key-cancel-done = Hætt hefur verið við nýja lykilinn.
recovery-check-body = Sláðu inn eða límdu endurheimtarlykilinn þinn einu sinni.
recovery-check-open-file = Opna skrá
recovery-check-done = Lokið
compromised-new-key = Vistaðu nýja endurheimtarlykilinn núna: hann kemur í stað þess gamla.
pending-reset-title = Beðið um endurstillingu
pending-reset-body = Hún tekur gildi { $when }. Varstu þetta ekki þú? Hættu við með lykilorðinu þínu.
pending-reset-cancel = Hætta við endurstillingu
pending-reset-cancelled = Hætt hefur verið við endurstillinguna.
undelivered-notice-title = Öryggispóstur ekki sendur
undelivered-password-changed = Lykilorðinu þínu var breytt
undelivered-recovery-key-set = Endurheimtarlykill búinn til
undelivered-recovery-key-replacement = Beðið um nýjan endurheimtarlykil
undelivered-reset-requested = Beðið um endurstillingu reiknings
undelivered-reset-cancelled = Hætt við endurstillingu
undelivered-account-recovered = Reikningur endurheimtur
undelivered-reset-undone = Endurstilling afturkölluð
undelivered-account-disabled = Reikningur gerður óvirkur
login-forgot = Gleymt lykilorð?
forgot-title = Gleymt lykilorð
forgot-body = Sláðu inn netfangið. Ef það er með reikning sendum við tengil til að velja nýtt lykilorð.
forgot-submit = Senda tengilinn
forgot-sent = Ef netfangið er með reikning er tengill á leiðinni. Hann rennur út eftir 24 klukkustundir.
reset-title = Endurheimtu reikninginn þinn
reset-with-key-body = Sláðu inn endurheimtarlykilinn og nýtt lykilorð: allt kemur aftur eins og það var.
reset-submit-key = Endurheimta reikninginn minn
reset-no-key = Ég er ekki með endurheimtarlykilinn
reset-without-key-title = Endurstilla án endurheimtarlykils
reset-without-key-body = Reikningurinn byrjar upp á nýtt með nýju lykilorði eftir 72 klukkustundir. Verkefnin koma aftur úr tækjunum þínum og deilitenglum; stillingar, greiðsluupplýsingar og kóðar vina ekki. Þangað til virkar núverandi lykilorð og getur hætt við endurstillinguna.
reset-name = Nafnið þitt
reset-submit-request = Endurstilla reikninginn minn
reset-requested = Búið. Nýja lykilorðið virkar frá { $when }. Þangað til virkar núverandi lykilorð og getur hætt við.
reset-pending-already = Endurstilling bíður nú þegar til { $when }. Ný beiðni byrjar 72 klukkustundirnar upp á nýtt.
recovered-done = Reikningurinn þinn er kominn aftur. Önnur tæki voru skráð út.
session-ended = Innskráningin rann út. Skráðu þig aftur inn: verkefnin þín eru enn hér.
login-reset-undoable = Þessu lykilorði var skipt út með endurstillingu síðustu 30 daga. Ef þú baðst ekki um það skaltu afturkalla það: reikningurinn kemur aftur eins og hann var.
login-undo-reset = Afturkalla endurstillingu
reset-undone = Endurstillingin hefur verið afturkölluð. Reikningurinn er eins og áður.
error-reset-pending = Nýja lykilorðið virkar þegar endurstillingin tekur gildi, 72 klukkustundum eftir beiðnina.
error-reset-blocks-key-change = Endurstilling á þessum aðgangi bíður. Þessi breyting virkar aftur þegar hún tekur gildi eða hætt er við hana.
error-account-disabled = Reikningnum var eytt skömmu eftir endurstillingu og bíður þess að verða þurrkaður út. Fyrra lykilorðið getur enn afturkallað endurstillinguna.
error-deletion-held = Endurstilling eða lyklabreyting er í bið. Til að eyða núna skaltu slá inn endurheimtarlykilinn sem þú varst með áður.
error-recovery-key-invalid = Þessi endurheimtarlykill opnar ekki þennan reikning.
error-recovery-key-held = Þessi nýi lykill er ekki virkur enn.
error-project-key-required = Verkefnið þarf lykilinn sinn. Opnaðu það aftur úr deilitenglinum.
names-or = { $first } eða { $last }
participants-admin-badge = Stjórnandi
edit-project-succession = Ef síðasti stjórnandinn yfirgefur verkefnið verður sá meðlimur með aðgang sem hefur verið lengst í verkefninu stjórnandi.
member-sheet-account = Meðlimur með aðgang
member-actions = Aðgerðir fyrir { $name }
member-make-admin = Gera að stjórnanda
member-make-admin-hint = Getur þá breytt lykli verkefnisins og fjarlægt einhvern.
member-made-admin = { $name } er nú stjórnandi.
group-security = Öryggi verkefnisins
group-security-admin = Öryggi verkefnisins · þú ert stjórnandi
group-rotate = Breyta lykli verkefnisins
group-rotate-hint = Ef tengill verkefnisins hefur lekið: þau sem eru með gamla tengilinn missa aðgang að verkefninu.
group-remove = Fjarlægja einhvern úr verkefninu
group-remove-hint = Tekur aðganginn af og breytir lyklinum um leið.
group-admins-only = Aðeins fyrir stjórnendur.
group-admins-only-account = Aðeins fyrir stjórnendur, sem eru með aðgang.
group-ask-admin = Spurðu { $names }, stjórnanda verkefnisins.
group-ask-admins = Spurðu { $names }, stjórnendur verkefnisins.
group-ask-an-admin = Spurðu einn af stjórnendum verkefnisins.
group-with-account = Með aðgangi
group-free = Ókeypis
group-sign-in-hint = Stjórnandi verkefnisins, { $names }, getur svo gefið þér hlutverkið.
group-sign-in-hint-any = Stjórnandi verkefnisins getur svo gefið þér hlutverkið.
group-no-admin = Þetta verkefni hefur engan stjórnanda, svo ekki er hægt að breyta lyklinum.
group-hide = Fela einhvern
group-hide-hint = Felur viðkomandi í listunum án þess að taka aðganginn af: tengillinn og lykillinn virka áfram.
group-recreate-hint = Þetta verkefni hefur engan stjórnanda. Til að fjarlægja einhvern skaltu búa til nýtt verkefni.
group-recreate = Búa til nýtt verkefni
group-no-admin-yet = Þetta verkefni hefur engan stjórnanda enn.
group-creator-hint = Aðeins þú getur orðið stjórnandi þessa verkefnis, með því að stofna aðgang.
group-creator-elsewhere-hint = Aðeins manneskjan sem stofnaði verkefnið getur orðið stjórnandi þess, með því að stofna aðgang. Annars skaltu búa til nýtt verkefni til að fjarlægja einhvern.
member-revoke-admin = Taka stjórnandahlutverk af
member-revoke-admin-hint = Getur ekki lengur breytt lykli verkefnisins né fjarlægt neinn.
member-revoked-admin = { $name } er ekki lengur stjórnandi.
member-step-down = Hætta sem stjórnandi
member-step-down-hint = Þú getur ekki lengur breytt lykli verkefnisins né fjarlægt neinn.
member-stepped-down = Þú ert ekki lengur stjórnandi.
member-remove = Fjarlægja úr verkefninu
member-remove-hint = Breytir lykli verkefnisins: { $name } getur ekki lengur lesið neitt nýtt.
member-hide = Fela í listunum
error-user-not-admin = Þessi meðlimur er ekki stjórnandi.
error-creator-proof-invalid = Þetta tæki stofnaði ekki þetta verkefni.
error-project-has-admin = Þetta verkefni hefur nú þegar stjórnanda.
error-stale-rev = Þessu var breytt á öðru tæki á meðan. Reyndu aftur.
error-rev-required = Nýrri útgáfu forritsins þarf til að vista þessa breytingu. Uppfærðu forritið.
participants-reloaded = Einhver breytti þátttakendunum á meðan. Þeir voru endurhlaðnir: athugaðu þá og vistaðu aftur.
participants-reload-unreadable = Ekki er hægt að lesa suma þátttakendur í þessu tæki, svo breytingarnar á þátttakendum voru ekki vistaðar. Opnaðu verkefnið aftur.
error-not-project-admin = Aðeins stjórnendur verkefnisins geta gert þetta.
error-user-not-claimed = Þessi þátttakandi er ekki með aðgang og getur því ekki verið stjórnandi.
error-project-key-rotated = Lykli verkefnisins var breytt. Biddu meðlim um nýja tengilinn.
error-project-rotating = Verið er að breyta lykli verkefnisins. Reyndu aftur eftir smástund.
error-rotation-expired = Lyklabreytingin tók of langan tíma og var hætt við hana. Byrjaðu aftur.
error-rotation-rows-changed = Verkefnið breyttist meðan lyklinum var breytt. Byrjaðu aftur.
project-rotated-title = Þú hefur ekki lengur aðgang að þessu verkefni
project-rotated-body = Stjórnandi breytti lykli þessa verkefnis. Biddu stjórnandann um nýja tengilinn.
store-locked-title = Vistuðu gögnin þín eru læst
store-locked-body = Counted gat ekki opnað gögnin sem eru vistuð í þessum síma. Taktu símann úr lás og reyndu aftur.
store-lost-title = Þessi sími hefur glatað lyklinum að gögnunum sínum
store-lost-body = Counted getur ekki lengur opnað gögnin sem eru vistuð í þessum síma. Endurstilltu hann til að byrja upp á nýtt: verkefni sem eru vistuð á reikningnum þínum koma aftur þegar þú skráir þig inn.
store-retry = Reyna aftur
store-reset = Endurstilla þennan síma
store-reset-warning = Verkefni sem eru ekki vistuð á reikningi glatast fyrir fullt og allt.
store-reset-confirm = Endurstilla og glata þeim
store-memory-title = Þessi sími getur ekki varið gögnin þín
store-memory-body = Counted vistar ekkert á honum. Skráðu þig inn í hvert sinn sem þú opnar appið og verkefnin þín eru þar.
set-aside-title = Verkefni sem vantaði fundust: { $count }
set-aside-delete-title = Eyða þessum verkefnum?
set-aside-delete-message = Þetta tæki glatar þeim fyrir fullt og allt.
project-rotated-open-link = Opna tengil
rotation-remove-title = Fjarlægja { $name } úr verkefninu?
rotation-rotate-title = Breyta lykli verkefnisins?
rotation-remove-body = Að fjarlægja meðlim þýðir að nýr lykill er búinn til. Það þarf að deila nýja tenglinum með fólki sem er ekki með aðgang.
rotation-rotate-body = Með gamla tenglinum verður ekki lengur hægt að opna verkefnið. Það þarf að deila nýja tenglinum með fólki sem er ekki með aðgang.
rotation-boxed =
    { $count ->
        [0] Enginn annar meðlimur fær lykilinn sjálfkrafa
        [one] { $count } meðlimur fær lykilinn sjálfkrafa
       *[other] { $count } meðlimir fá lykilinn sjálfkrafa
    }
rotation-by-link-title = Fólk sem þú þarft að senda nýja tengilinn
rotation-by-link-hint = Þetta fólk er ekki með aðgang. Þú sendir því tengilinn strax á eftir.
rotation-names-and = { $first } og { $last }
rotation-names-and-others = { $names } og { $count } í viðbót
rotation-confirm-remove = Fjarlægja og breyta lyklinum
rotation-confirm-rotate = Breyta lyklinum
claims-reset = Endurstilla hver er hver
claims-reset-title = Endurstilla hver er hver?
claims-reset-body = Hver meðlimur staðfestir þátttakanda sinn aftur.
claims-reset-first = Endurstilltu hver er hver fyrst
claims-unsynced = Bíður eftir samstillingu
claims-readable = Hver er hver er aftur læsilegt
rotation-sealed =
    { $count ->
        [one] { $shown } atriði dulkóðað aftur
       *[other] { $shown } atriði dulkóðuð aftur
    }
rotation-done-title = Nýr lykill kominn
rotation-done-removed = { $name } er ekki lengur hluti af verkefninu.
rotation-done-rotated = Lykli verkefnisins var breytt.
rotation-done-boxed =
    { $count ->
        [0] Enginn annar meðlimur fékk lykilinn sjálfkrafa.
        [one] { $count } meðlimur fékk lykilinn sjálfkrafa.
       *[other] { $count } meðlimir fengu lykilinn sjálfkrafa.
    }
rotation-new-link =
    { $count ->
        [0] Nýr tengill verkefnisins
       *[other] Nýr tengill til að senda · án aðgangs: { $count }
    }
rotation-link-renewed = Tengillinn var endurnýjaður.
security-securing = Verið að tryggja…
login-securing-finish = Ljúktu því á tækinu sem þú notaðir.
login-securing-recovery = Nota endurheimtarlykil
login-securing-reset = Endurstilla lykilorð
security-recovery-check = Til athugunar
fault-title = Vandamál með netþjón
fault-waiting = Bíður
fault-ask-link = Biðja um tengil
fault-replace-keys = Skipta um lykla
fault-ask-message = Geturðu sent mér tengilinn á „{ $name }“ aftur?
fault-to-redo = Gera aftur
fault-redo-remove = Fjarlægja { $name }
manifest-key-change = Lykli er skipt
manifest-member-check = Beðið eftir meðlimi
history-key-changed = Lykli verkefnisins breytt
history-member-removed = { $name } er ekki lengur hluti af verkefninu
history-claim-converted = Tenging við aðgang uppfærð: { $name }
project-rotated-row-hint = Lyklinum var breytt. Biddu um nýja tengilinn.

## Settings and Friends redesign (docs/plans/friends-settings-redesign.md)
settings-group-sharing = Deiling
settings-group-help = Hjálp og upplýsingar
settings-recovery-key-created = Búinn til
settings-recovery-key-missing = Á eftir að búa til
settings-recovery-key-replacing = Skipti í bið
settings-password = Lykilorð
settings-recovery-key-footnote = Án endurheimtarlykils eyðir gleymt lykilorð kjörstillingum þínum, greiðsluupplýsingum og kóðum vina.
erase-device-row = Hreinsa þetta tæki
erase-device-row-hint = Skráir þig út og eyðir gögnunum sem eru vistuð á þessu tæki.
account-delete-hint = Tafarlaust og varanlegt.
settings-open-source = Opinn hugbúnaður, AGPL-3.0
settings-upsell-short = Án aðgangs eru verkefnin þín á þessu tæki. Með aðgangi fylgja þau þér hvert sem er, dulkóðuð.
settings-locked-group = Með aðgangi
settings-locked-payment-short = Sýnilegt þeim sem skulda þér
payment-methods-title = Greiðslumátar
payment-methods-row-hint = Deilt með vinum þínum
payment-methods-intro = Deilt með vinum þínum. Dulkóðað með aðganginum þínum.
payment-methods-footnote = Greiðslumáta er deilt (mest 20) með meðlimum verkefna þinna í flipanum Gera upp.
payment-method-shared-pill = Deilt
payment-method-share-groups = Deila í hópunum þínum
payment-method-label-optional = Nafn (valfrjálst)
payment-method-delete-confirm-title = Eyða þessum greiðslumáta?
payment-method-delete-confirm-message = { $name } verður ekki lengur sýnt í verkefnunum þínum.
payment-methods-empty-title = Enginn greiðslumáti
payment-methods-empty-body = Bættu við IBAN-númerinu þínu eða greiðsluforriti: þeir sem skulda þér sjá það.
payment-method-masked = { $kind } sem endar á { $last }
friends-to-check = Til athugunar
friends-code-changed-row = Kóði hans breyttist
friends-own-code = Öryggiskóðinn þinn
friends-own-code-hint = Vinir þínir sjá þennan kóða þegar þeir opna síðuna þína. Ef hann er eins hjá þeim eru þeir í raun að bjóða þér.
friends-received = Mótteknar
friends-received-on = Móttekin { $date }
friends-pending = Í bið
friends-from-project = Úr verkefni
friends-accept-label = Samþykkja beiðni frá { $email }
friends-decline-label = Hafna beiðni frá { $email }
friends-send = Senda
friends-sent-hint = Enginn aðgangur enn? Láttu vita: skilaboðin bjóða viðkomandi að skrá sig með þessu netfangi.
friends-add-shares = Þessi manneskja sér nafnið þitt og netfangið: { $name }, { $email }
friends-shared-projects = Sameiginleg verkefni
friends-shared-count = { $count ->
    [one] { $count } sameiginlegt verkefni
   *[other] { $count } sameiginleg verkefni
}
friends-shared-all = Sýna allt
friends-name-pending = Ekkert nafn enn
settings-name-title = Nafnið þitt
name-shared-hint = Vinir þínir sjá þetta nafn
name-not-shown = Ekki er hægt að sýna þetta nafn. Breyttu því.
friends-mail-checkbox = Senda líka boð í tölvupósti
friends-mail-helper = Tölvupósturinn er ekki dulkóðaður frá enda til enda og þjónustuaðili okkar vinnur úr honum. Netfangið þitt birtist í tölvupóstinum sem er sendur.
friends-mail-learn-more = Nánar
friends-sent-mail-hint = Counted sendir tölvupóst á þetta netfang, nema það hafi nýlega fengið boð eða afþakkað þau.
friends-sent-private-hint = Ekkert fór út fyrir dulkóðunina.
friends-add-another = Bæta annarri manneskju við
unsubscribe-title = Boð í tölvupósti
unsubscribe-body = Stöðva öll boð í tölvupósti frá Counted á þetta netfang? Vinir þínir geta samt boðið þér í forritinu.
unsubscribe-kept = Til að virða þetta val geymir Counted fingrafar netfangsins, aldrei netfangið sjálft.
unsubscribe-confirm = Aldrei senda mér boð í tölvupósti
unsubscribe-done = Lokið. Counted sendir ekki fleiri boð í tölvupósti á þetta netfang.
friends-their-code = Öryggiskóði hans
friends-code-compare-hint = Lesið hann saman. Hann á að sjá sama kóða efst á Vinir-síðunni sinni.
friends-no-key-hint = Ekki tilbúið enn: lykill hans verður til næst þegar hann opnar Counted. Þangað til geturðu ekki boðið honum.
friends-remove-row = Fjarlægja úr vinum mínum
friends-new-code = Nýr kóði
friends-key-changed-hint-short = Athugið þennan kóða saman, utan þessa forrits. Þangað til eru boð með honum læst.
friends-kem-changed-title = Skipt var um lykil hans
friends-kem-changed-body = Skammtaþolni hluti lykils hans breyttist, en ekki kóðinn. Að tryggja aðgang breytir hvoru tveggja, svo einhver gæti hafa skipt út þessum lykli. Boð með honum eru áfram læst.
friends-kem-changed-hint = Þú getur fjarlægt hann og sent svo nýja beiðni: lykill hans verður festur aftur.
friends-key-unsigned-body = Lyklar hans passa ekki við kóðann hans. Boð með honum eru áfram læst.
friends-compare-again = Berðu saman aftur
friends-verified = Staðfest
friends-verified-hint = Hver lyklabreyting biður þig að bera saman aftur.
friends-qr = QR-kóði
friends-qr-scan = Skanna QR þeirra
friends-qr-match = Kóðarnir passa
friends-qr-mark = Merkja staðfest
friends-qr-mismatch = Kóðarnir eru ólíkir
friends-qr-none = Enginn kóði fannst
friends-pending-sheet = Beiðni send, í bið.
friends-withdraw-row = Hætta við beiðnina
friends-empty-title = Engir vinir enn
friends-empty-body = Bættu einhverjum við með netfangi og bjóddu honum svo í verkefni án þess að deila tengli.
friends-requests-empty-title = Engar beiðnir
friends-requests-empty-body = Beiðnir sem þú færð og sendir birtast hér.
friends-code-hidden = Kóðinn þinn er falinn.
friends-code-hidden-body = Lykill sem var afhentur fyrir aðganginn þinn passar ekki við þetta tæki. Boð eru óvirk hér.

### Link preview

share-preview-title = Útgjöldin okkar á Counted
share-preview-description = Opnaðu hlekkinn til að sjá útgjöldin og hver skuldar hverjum. Enginn aðgangur, dulkóðað í tækinu þínu.

### Currency names

currency-EUR = Evra
currency-AED = Arabískt dírham
currency-AFN = Afgani
currency-ALL = Albanskt lek
currency-AMD = Armenskt dramm
currency-AOA = Angólsk kvansa
currency-ARS = Argentínskur pesi
currency-AUD = Ástralskur dalur
currency-AWG = Arúbönsk flórína
currency-AZN = Aserskt manat
currency-BAM = Skiptanlegt Bosníu og Hersegóvínu-mark
currency-BBD = Barbadoskur dalur
currency-BDT = Bangladessk taka
currency-BHD = Bareinskur denari
currency-BIF = Búrúndískur franki
currency-BMD = Bermúdadalur
currency-BND = Brúneiskur dalur
currency-BOB = Bólivíani
currency-BRL = Brasilískt ríal
currency-BSD = Bahamadalur
currency-BTN = Bútanskt núltrum
currency-BWP = Botsvönsk púla
currency-BYN = Hvítrússnesk rúbla
currency-BZD = Belískur dalur
currency-CAD = Kanadadalur
currency-CDF = Kongóskur franki
currency-CHF = Svissneskur franki
currency-CLP = Síleskur pesi
currency-CNY = Kínverskt júan
currency-COP = Kólumbískur pesi
currency-CRC = Kostarískt kólon
currency-CUP = Kúbverskur pesi
currency-CVE = Grænhöfðeyskur skúti
currency-CZK = Tékknesk króna
currency-DJF = Djíbútískur franki
currency-DKK = Dönsk króna
currency-DOP = Dóminískur pesi
currency-DZD = Alsírskur denari
currency-EGP = Egypskt pund
currency-ERN = Erítresk nakfa
currency-ETB = Eþíópískt birr
currency-FJD = Fídjískur dalur
currency-FKP = Falklenskt pund
currency-GBP = Sterlingspund
currency-GEL = Georgískur lari
currency-GHS = Ganverskur sedi
currency-GIP = Gíbraltarspund
currency-GMD = Gambískur dalasi
currency-GNF = Gíneufranki
currency-GTQ = Gvatemalskt kvesal
currency-GYD = Gvæjanskur dalur
currency-HKD = Hong Kong-dalur
currency-HNL = Hondúrsk lempíra
currency-HTG = Haítískur gúrdi
currency-HUF = Ungversk fórinta
currency-IDR = Indónesísk rúpía
currency-ILS = Nýr ísraelskur sikill
currency-INR = Indversk rúpía
currency-IQD = Írakskur denari
currency-IRR = Íranskt ríal
currency-ISK = Íslensk króna
currency-JMD = Jamaískur dalur
currency-JOD = Jórdanskur denari
currency-JPY = Japanskt jen
currency-KES = Kenískur skildingur
currency-KGS = Kirgiskt som
currency-KHR = Kambódískt ríal
currency-KMF = Kómoreyskur franki
currency-KPW = Norðurkóreskt vonn
currency-KRW = Suðurkóreskt vonn
currency-KWD = Kúveiskur denari
currency-KYD = Caymaneyskur dalur
currency-KZT = Kasakst tengi
currency-LAK = Laoskt kip
currency-LBP = Líbanskt pund
currency-LKR = Srílönsk rúpía
currency-LRD = Líberískur dalur
currency-LSL = Lesótóskur lóti
currency-LYD = Líbískur denari
currency-MAD = Marokkóskt dírham
currency-MDL = Moldavískt lei
currency-MGA = Madagaskararjari
currency-MKD = Makedónskur denari
currency-MMK = Mjanmarskt kjat
currency-MNT = Mongólskur túríkur
currency-MOP = Makaósk pataka
currency-MRU = Márítönsk úgía
currency-MUR = Máritísk rúpía
currency-MVR = Maldíveysk rúpía
currency-MWK = Malavísk kvaka
currency-MXN = Mexíkóskur pesi
currency-MYR = Malasískt ringit
currency-MZN = Mósambískt metikal
currency-NAD = Namibískur dalur
currency-NGN = Nígerísk næra
currency-NIO = Níkarögsk kordóva
currency-NOK = Norsk króna
currency-NPR = Nepölsk rúpía
currency-NZD = Nýsjálenskur dalur
currency-OMR = Ómanskt ríal
currency-PAB = Balbói
currency-PEN = Perúskt sól
currency-PGK = Papúsk kína
currency-PHP = Filippseyskur pesi
currency-PKR = Pakistönsk rúpía
currency-PLN = Pólskt slot
currency-PYG = Paragvæskt gvaraní
currency-QAR = Katarskt ríal
currency-RON = Rúmenskt lei
currency-RSD = Serbneskur denari
currency-RUB = Rússnesk rúbla
currency-RWF = Rúandskur franki
currency-SAR = Sádíarabískt ríal
currency-SBD = Salómonseyskur dalur
currency-SCR = Seychellesrúpía
currency-SDG = Súdanskt pund
currency-SEK = Sænsk króna
currency-SGD = Singapúrskur dalur
currency-SHP = Helenskt pund
currency-SLE = Síerraleónsk ljóna
currency-SOS = Sómalískur skildingur
currency-SRD = Súrínamdalur
currency-SSP = Suðursúdanskt pund
currency-STN = Saó Tóme og Prinsípe-dóbra
currency-SVC = El Salvador Colon
currency-SYP = Sýrlenskt pund
currency-SZL = Svasílenskur lílangeni
currency-THB = Taílenskt bat
currency-TJS = Tadsjikskur sómóni
currency-TMT = Túrkmenskt manat
currency-TND = Túniskur denari
currency-TOP = Tongapanga
currency-TRY = Tyrknesk líra
currency-TTD = Trínidad og Tóbagó-dalur
currency-TWD = Taívanskur dalur
currency-TZS = Tansanískur skildingur
currency-UAH = Úkraínsk hrinja
currency-UGX = Úgandskur skildingur
currency-USD = Bandaríkjadalur
currency-UYU = Úrúgvæskur pesi
currency-UZS = Úsbekskt súm
currency-VES = Venesúelskur bólívari
currency-VND = Víetnamskt dong
currency-VUV = Vanúatúskt vatú
currency-WST = Samóatala
currency-XAF = Miðafrískur franki
currency-XCD = Austurkarabískur dalur
currency-XCG = Caribbean Guilder
currency-XOF = Vesturafrískur franki
currency-XPF = Pólinesískur franki
currency-YER = Jemenskt ríal
currency-ZAR = Suðurafrískt rand
currency-ZMW = Sambísk kvaka
currency-ZWG = Zimbabwe Gold
badges-title = Merkin mín
badges-row-count = { $earned } af { $total }
badges-collection = Safnið mitt
badges-family-discovery = Uppgötvun
badges-family-security = Öryggi
badges-family-together = Saman
badges-family-personal = Mín útgjöld
badges-show = Sýna merki
badges-show-hint = Safnið og skilaboðin „Merki fengið“
badges-private = Enginn annar sér þessi merki. Þau eru reiknuð í tækinu þínu og opna ekkert.
badges-earned-toast = Merki fengið: { $name }.
badges-earned-on = Fengið { $date }
badges-locked = Ekki fengið enn
badge-premier-ticket = Fyrsta kvittunin
badge-premier-ticket-how = Skannaðu kvittun til að fylla út útgjöld.
badge-touriste = Ferðalag
badge-touriste-how = Bættu við útgjöldum í annarri mynt en verkefnisins, til dæmis í „Mín útgjöld“.
badge-recurrent = Endurtekið
badge-recurrent-how = Búðu til endurtekin útgjöld.
badge-demenagement = Flutningur
badge-demenagement-how = Fluttu inn verkefni frá Tricount.
badge-archiviste = Skjalasafn
badge-archiviste-how = Fluttu út verkefni sem CSV eða JSON.
badge-hors-ligne = Ótengt
badge-hors-ligne-how = Breyttu verkefni án tengingar: breytingin er send um leið og tenging kemst á aftur.
badge-sur-mesure = Sérsniðið
badge-sur-mesure-how = Búðu til eigin flokk.
badge-cle-de-secours = Varalykill
badge-cle-de-secours-how = Vistaðu endurheimtarlykilinn: með honum færðu verkefnin aftur ef þú gleymir lykilorðinu.
badge-code-verifie = Kóði staðfestur
badge-code-verifie-how = Staðfestu öryggiskóða vinar eftir lyklaskipti.
badge-cle-changee = Lykli skipt
badge-cle-changee-how = Skiptu um fyrsta lykil verkefnis.
badge-a-plusieurs = Í félagsskap
badge-a-plusieurs-how = Einhver gengur í eitt af verkefnunum þínum með eigin aðgangi.
badge-premier-ami = Fyrsta vináttan
badge-premier-ami-how = Bættu einhverjum við sem vini.
badge-coordonnees-partagees = Upplýsingum deilt
badge-coordonnees-partagees-how = Deildu greiðsluleið með vinum þínum.
badge-premier-budget = Fyrsta fjárhagsáætlunin
badge-premier-budget-how = Settu fjárhagsáætlun í „Mín útgjöld“.
badge-budget-tenu = Áætlun haldið
badge-budget-tenu-how = Haltu þig undir öllum fjárhagsáætlunum í heilan mánuð í „Mín útgjöld“.
badges-shown = Merki sýnt
badges-shown-none = Ekkert
badges-shown-hint = Sýnilegt öðrum meðlimum sameiginlegra verkefna þinna. Ekkert sjálfgefið.
badge-premiere-heure = Frá upphafi
badge-premiere-heure-how = Aðgangur stofnaður fyrir 1. janúar 2027.
badge-anniversaire = Afmæli
badge-anniversaire-how = Ár á Counted: { $years }
badge-shown-note = Það segir ekkert um hversu áreiðanleg manneskja er og veitir engin réttindi í verkefninu.
members-title = Meðlimir
members-hint = Ýttu á merki til að sjá nánar.
members-add = Bæta við
members-share-link = Deila tengli
members-add-confirm = Bæta við { $count }
members-added = { $count ->
    [one] Meðlimi bætt við
   *[other] { $count } meðlimum bætt við
}
members-add-friend = Vinur

# First project (docs/plans/onboarding-ux.md)
onboarding-question = Hvar á að byrja?
onboarding-share = Deila með vinum
onboarding-track = Fylgjast með útgjöldum mínum
personal-signedout-title = Útgjöldin þín, bara fyrir þig
personal-signedout-line = Á ókeypis, dulkóðuðum aðgangi.
personal-signedout-login = Ég er nú þegar með aðgang
me-sign-in-title = Skráðu þig inn aftur
me-sign-in-line = Til að opna útgjöldin þín á þessu tæki.
me-restart = Byrja upp á nýtt
add-project-currency-fixed = Festur við stofnun.
add-project-next = Áfram
add-project-people-title = Þátttakendur
add-project-me-placeholder = Fornafnið þitt
participants-with = Með
participants-guest-name = Fornafn
participants-from-friends = Frá vinum mínum
project-invite-title = Bjóddu þátttakendum

santa-title-tag = Leynivinur á netinu, ókeypis og án tölvupósts · Counted
santa-meta-description = Skipuleggðu leynivinaleik (Secret Santa) á 2 mínútum: ókeypis útdráttur án aðgangs og tölvupósts, pör sem á að forðast og einn tengill á mann.
santa-h1 = Skipuleggðu leynivinaleik
santa-subtitle = Ókeypis nafnadráttur á 2 mínútum.
santa-chip-no-email = Enginn tölvupóstur
santa-chip-no-account = Enginn aðgangur
santa-chip-nothing-stored = Ekkert vistað
santa-app-link = Appið
santa-step-event = 1 · Viðburðurinn
santa-step-people = 2 · Þátttakendur
santa-step-draw = 3 · Útdrátturinn
santa-event-name = Heiti
santa-event-name-placeholder = Fjölskyldujól
santa-event-date = Dagsetning
santa-event-budget = Verðhámark
santa-event-budget-placeholder = 5.000 kr.
santa-rules = Leiðbeiningar fyrir alla
santa-optional = (valfrjálst)
santa-rule-main = Heimagert
santa-rule-occasion = Notað er í lagi
santa-rule-devine = Giskað á hver gaf hvað
santa-rule-emballage = Margnota umbúðir
santa-rule-mot = Lítill miði með
santa-rule-other = Eitthvað fleira? (t.d. þema: retró)
santa-next = Áfram
santa-back = Til baka
santa-local-note = Ekkert fer úr vafranum þínum: dregið er í tækinu þínu.
santa-organiser-in = Ég tek líka þátt
santa-organiser-name = Fornafnið þitt
santa-me = (ég)
santa-add-person = Bæta við fornafni
santa-add = Bæta við
santa-remove = Fjarlægja { $name }
santa-pairs = Pör sem á að forðast
santa-pairs-hint = Þessi tvö draga ekki hvort annað.
santa-pair = { $a } og { $b }
santa-pair-add = Bæta við
santa-pair-remove = Fjarlægja þetta par
santa-min-people = Að lágmarki { $count } manns.
santa-problem-event = Gefðu viðburðinum heiti.
santa-problem-name = Það vantar fornafn.
santa-problem-few = Það þarf að minnsta kosti 4 manns.
santa-problem-many = Að hámarki 50 manns.
santa-problem-same = Tveir þátttakendur heita það sama.
santa-problem-no-draw = Ekki er hægt að draga: fjarlægðu par sem á að forðast.
santa-kind = Hvernig útdráttur?
santa-kind-secret = Leynilegur
santa-kind-revealed = Allt opinbert
santa-per-person = Hver og einn gefur
santa-one-person = 1 manneskju
santa-two-people = 2 manneskjum
santa-summary = Þátttakendur: { $count }
santa-draw = Draga nöfn
santa-drawn = Búið að draga
santa-drawn-text = Búið er að draga, nú geturðu sent hverjum og einum sinn tengil.
santa-see-mine = Sjá minn
santa-share = Deila
santa-copy = Afrita tengilinn fyrir { $name }
santa-sent = Sent
santa-copied = Tengill afritaður.
santa-links-note = Tenglarnir verða eftir í þessum vafra. Komdu aftur á þessa síðu til að senda þá aftur.
santa-redraw = Draga aftur
santa-redraw-warning = Tenglar sem þegar hafa verið sendir sýna gamla útdráttinn. Ýttu aftur til að staðfesta.
santa-new = Nýr útdráttur
santa-share-message = { $name }, hér er tengillinn þinn fyrir leynivinaleikinn „{ $event }“. Ef hann opnast ekki skaltu opna hann í vafranum.
santa-you-give = { $name }, þú gefur
santa-and = { $a } og { $b }
santa-keep-secret = Haltu þessu leyndu! Þessi tengill er þinn, ekki áframsenda hann.
santa-all-pairs = Hver gefur hverjum
santa-cta-title = Þarf að skipta reikningnum fyrir matinn?
santa-cta-text = Counted heldur utan um reikninginn.
santa-cta = Skoða
santa-organise-mine = Skipuleggja minn eigin útdrátt
santa-bad-link = Þessi tengill er ófullgerður. Biddu skipuleggjandann um hann aftur.
santa-how = Svona virkar þetta
santa-how-1-title = Bættu við nöfnum
santa-how-1 = Og pörum sem á að forðast ef þarf. Að lágmarki 4 manns.
santa-how-2-title = Dragðu
santa-how-2 = Leynilegt eða allt opinbert. Hver og einn gleður 1 eða 2.
santa-how-3-title = Sendu tenglana
santa-how-3 = Með WhatsApp, SMS eða hverju sem er. Hver og einn sér bara sinn.
santa-faq = Spurningar
santa-faq-email-q = Þarf ég netfang?
santa-faq-email-a = Nei. Þú sendir tenglana í því skilaboðaforriti sem þú vilt.
santa-faq-organiser-q = Getur skipuleggjandinn tekið þátt?
santa-faq-organiser-a = Já. Á skjánum sést bara eigin niðurstaða.
santa-faq-seen-q = Hvað sjáið þið af útdrættinum okkar?
santa-faq-seen-a = Ekkert. Dregið er í vafranum þínum og hver niðurstaða ferðast í tenglinum, sem netþjónninn okkar fær aldrei.
santa-faq-lost-q = Hvað ef ég týni tenglunum?
santa-faq-lost-a = Þeir haldast í 30 daga í vafranum sem dró. Annars skaltu draga aftur.
santa-pair-start = Par sem á að forðast
santa-you = (þú)
santa-intro = Dragðu nöfn fyrir gjafaskiptin á 2 mínútum. Hver og einn fær sinn eigin tengil og kemst að því hverjum hann gefur gjöf.
santa-tick-free = Ókeypis, enginn aðgangur, ekkert netfang
santa-tick-pairs = Pör sem á að forðast: par dregur aldrei hvort annað
santa-tick-private = Dregið er í vafranum þínum: við sjáum ekkert
santa-banner-title = Á að skipta jólamatnum?
santa-banner-text = Counted skiptir reikningunum milli vina. Dulkóðað, ókeypis.
santa-banner-cta = Kynntu þér Counted
santa-nav-features = Eiginleikar
santa-nav-guides = Leiðbeiningar
santa-nav-help = Hjálp
santa-open-app = Opna appið
santa-copied-mark = Afritað
santa-copy-short = Afrita
widget-pick = Veldu verkefni
widget-pick-action = Velja
widget-gone = Verkefni ekki tiltækt
widget-new-month = Nýr mánuður
widget-open = Opna
widget-sheet-title = Græja
widget-hide-amounts = Fela upphæðir
widget-amounts-hidden = Upphæðir faldar
widget-you = Þú
widget-pays-next = borgar
widget-more =
    { $count ->
        [one] +{ $count } í viðbót
       *[other] +{ $count } í viðbót
    }
widget-owes-you = { $name } skuldar þér
widget-you-owe = Þú skuldar: { $name }
widget-list-empty = Engin verkefni
widget-label-balance = Staða verkefnis
widget-label-list = Verkefnin mín
app-fault-title = Counted svarar ekki lengur
app-fault-reload = Endurhlaða
boot-old-title = Þessi vafri er of gamall fyrir Counted
boot-old-continue = Halda samt áfram
engine-old-title = Uppfærðu Android System WebView til að nota Counted
error-certificate = Ekki tókst að tengjast á öruggan hátt. Athugaðu dagsetningu og tíma símans eða prófaðu annað net.
undo = Afturkalla
category-group-with = Hópa með…
category-group-title = Hópa „{ $name }“
category-group-confirm = Hópa
category-group-joined = „{ $name }“ talinn með „{ $parent }“
category-group-count =
    { $count ->
        [one] { $count } flokkur
       *[other] { $count } flokkar
    }
category-group-head = aðal
category-group-about = Um hópun
category-group-about-body = Flokkar eru aðeins hópaðir í tölfræðinni. Verkefni halda heitum sínum.
category-group-separate = Aðskilja
category-group-separate-name = Aðskilja „{ $name }“
category-group-separate-all = Aðskilja alla
category-group-separated = „{ $name }“ aðskilinn
category-group-separated-all =
    { $count ->
        [one] { $count } flokkur aðskilinn
       *[other] { $count } flokkar aðskildir
    }
category-group-counted = talinn með „{ $name }“
category-group-counted-title = Í „Öll verkefni“, talinn með
category-group-only-you = Aðeins þú sérð þetta
charts-own-projects =
    { $count ->
        [one] { $count } verkefni
       *[other] { $count } verkefni
    }
bulk-select = Velja
bulk-selected =
    { $count ->
        [one] { $count } valinn
       *[other] { $count } valdir
    }
bulk-all = Allt
bulk-none = Ekkert
bulk-category-title = Flokkur · { $count }
bulk-category-done =
    { $count ->
        [one] { $count } útgjaldaliður · { $category }
       *[other] { $count } útgjaldaliðir · { $category }
    }
