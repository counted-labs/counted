# Gaeilge. Iomlán seachas na téacsanna dlí (legal-, terms-, privacy-), nach bhfuil ann ach i mBéarla
# agus i bhFraincis agus a thiteann siar ar en.ftl teachtaireacht ar theachtaireacht.

### Common

loading = Á lódáil…
cancel = Cealaigh
discard-title = Na hathruithe a chaitheamh uait?
discard-message = Caillfear a bhfuil curtha isteach agat.
discard = Caith uait
confirm = Deimhnigh
retry = Bain triail eile as
delete = Scrios
back = Siar
language = Teanga
theme = Téama
theme-light = Geal
theme-dark = Dorcha
theme-system = Córas
theme-hint-device = Sábháilte ar an ngléas seo amháin.
theme-hint-system = Leanann sé cuma an ghléis seo.

### Navigation

nav-main = Príomh-nascleanúint
nav-projects = Tionscadail
nav-charts = Staitisticí
nav-settings = Socruithe
nav-personal = Pearsanta
nav-friends-requests = { $count ->
    [one] { $count } iarratas
    [two] { $count } iarratas
    [few] { $count } iarratas
    [many] { $count } n-iarratas
   *[other] { $count } iarratas
}
nav-friends-codes = { $count ->
    [one] { $count } chód le seiceáil
    [two] { $count } chód le seiceáil
    [few] { $count } chód le seiceáil
    [many] { $count } gcód le seiceáil
   *[other] { $count } cód le seiceáil
}
settings-waiting = le críochnú
dock-notice-title = Tá an barra íochtair ag athrú
dock-notice-personal = Cluaisín Pearsanta
dock-notice-friends = Cluaisín Cairde
dock-notice-charts = Ag barr an leathanaigh Tionscadail agus gach tionscadail
dock-notice-settings = Ar dheis ag barr an leathanaigh Tionscadail

### Connectivity

offline-banner = As líne
offline-pending =
    { $count ->
        [one] { $count } ar feitheamh
        [two] { $count } ar feitheamh
        [few] { $count } ar feitheamh
        [many] { $count } ar feitheamh
       *[other] { $count } ar feitheamh
    }

sync-conflict-edit = Coinbhleacht: theip ar “{ $name }” a chur in eagar (mír scriosta). Léimthe thairis.
sync-conflict-other = Coinbhleacht: theip ar an oibríocht ar “{ $name }” (mír scriosta). Léimthe thairis.
sync-error = Earráid sioncronaithe: { $reason }
sync-held = Níorbh fhéidir an t-athrú ar “{ $name }” a sheoladh. Fanann sé ar an ngléas seo.
sync-held-unnamed = Níorbh fhéidir athrú a sheoladh. Fanann sé ar an ngléas seo.
sync-storage-full = Tá stóráil an ghléis seo lán: stopadh an sioncronú. Fanann d'athruithe anseo agus seolfar iad níos déanaí.
queue-not-saved = Níorbh fhéidir an t-athrú seo a shábháil ar an ngléas seo. Níor athraíodh aon rud.
unsent-title = Athruithe nár seoladh
unsent-row-hint = Ní féidir na hathruithe seo a sheoladh ón ngléas seo faoi láthair. Fanann siad anseo go dtí gur féidir iad a sheoladh, nó go gcaitheann tú uait iad.
unsent-body = Tapáil athrú chun é a chaitheamh uait.
unsent-body-choice = Tapáil athrú chun é a fheiceáil nó a chaitheamh uait.
unsent-unnamed = Athrú gan ainm
unsent-discard-title = An t-athrú seo a chaitheamh uait?
unsent-discard-message = Scriosfar é ón ngléas seo agus ní sheolfar choíche é.
unsent-discard-failed = Níorbh fhéidir an t-athrú seo a chaitheamh uait: tá stóráil an ghléis seo lán.
choice-toast = Níorbh fhéidir d'athrú ar “{ $name }” a sheoladh: tá sé ag fanacht le do rogha.
choice-toast-unnamed = Níorbh fhéidir athrú a sheoladh: tá sé ag fanacht le do rogha.
choice-badge = Rogha le déanamh
choice-unsent-waiting = Ag fanacht le do rogha
choice-unsent-discard-only = Ní féidir ach é a chaitheamh uait
choice-kind-edit = Athrú ar chostas
choice-kind-delete = Scriosadh costais
choice-kind-add = Costas nua
choice-kind-project = Athrú ar an tionscadal
choice-conflict-title = Cad ba mhaith leat a choinneáil?
choice-conflict-body = Athraíodh an rud céanna sa tionscadal sular seoladh d'athrú. I ngach cuid, roghnaigh cad a choinneoidh tú. Go dtí sin, fanann d'athrú ar an ngléas seo.
choice-part-money = Suim agus roinnt
choice-part-project = Ainm agus cur síos
choice-part-newer = Ní féidir an chuid seo a thaispeáint anseo. Nuashonraigh an aip chun rogha a dhéanamh.
choice-theirs = Sa tionscadal anois
choice-theirs-by = Athraithe ag { $name }
choice-mine = D'athrú
choice-keep-mine = Coinnigh mo cheann féin
choice-keep-theirs = Coinnigh an rud atá sa tionscadal
choice-keep-theirs-hint = Caithfear uait d'athrú ar an gcuid seo.
choice-pick-each = I ngach cuid, roghnaigh cad a choinneoidh tú.
choice-apply = Cuir mo roghanna i bhfeidhm
choice-discard-mine = Caith uait m'athrú
choice-changed-again = Athraíodh an costas seo arís sa tionscadal ó rinne tú do rogha. Roghnaigh arís.
choice-gone-title = Scriosadh an costas seo
choice-gone-body = Scriosadh é sular seoladh d'athrú, agus fanfaidh sé scriosta. Má tá sé uait fós, cóipeáil an méid a chuir tú isteach nó cuir costas nua leis.
choice-gone-new-title = Níorbh fhéidir an costas seo a chur leis
choice-gone-new-body = Scriosadh an tionscadal, nó níl tú páirteach ann a thuilleadh. Má tá an costas uait fós, cóipeáil an méid a chuir tú isteach.
choice-gone-project-title = Scriosadh an tionscadal seo
choice-gone-project-body = Scriosadh é sular seoladh d'athrú, agus fanfaidh sé scriosta. Seo an tionscadal mar a chonaic an gléas seo é, le d'athrú.
choice-entered = An méid a chuir tú isteach
choice-copy-all = Cóipeáil gach rud
choice-copy-value = Cóipeáil an luach seo
choice-discard = Caith uait an t-athrú seo
choice-remove-title = Athraíodh an costas seo
choice-remove-body = Athraíodh sa tionscadal é sular seoladh do scriosadh. Seo an costas mar atá sé anois.
choice-remove-keep = Coinnigh an costas
choice-remove-anyway = Scrios mar sin féin
choice-remove-confirm-title = Scrios an costas seo?
choice-remove-confirm-body = Tá an scriosadh seo ag fanacht le do dheimhniú. Seo an costas mar atá sé anois.
choice-move-body = Athraíodh sa tionscadal é sular seoladh do bhogadh. Níor bogadh aon rud. Seo an costas mar atá sé anois. Má bhogann tú é mar sin féin, caillfear an t-athrú sin.
choice-move-cancel = Cealaigh an bogadh
choice-move-anyway = Bog mar sin féin
choice-moved-body = Cóipeáladh go “{ $project }” é, agus athraíodh anseo ansin é sular baineadh den tionscadal seo é. Faoi láthair tá sé sa dá thionscadal. Seo an ceann atá sa tionscadal seo mar atá sé anois. Má bhogann tú é mar sin féin, caillfear an t-athrú sin.
choice-part-status = Stádas
choice-on-device = Ar an ngléas seo
choice-on-device-body = Tá an t-athrú seo ag fanacht le do dheimhniú. I ngach cuid, roghnaigh cad a choinneoidh tú. Go dtí sin, fanann d'athrú ar an ngléas seo.
choice-unreadable-expense = Ní féidir an costas seo a sheiceáil faoi láthair. Bain triail eile as nuair a bheidh tú ar líne.
choice-unreadable-project = Ní féidir an tionscadal seo a sheiceáil faoi láthair. Bain triail eile as nuair a bheidh tú ar líne.
choice-nothing-left = Ní raibh aon rud fágtha le caitheamh uait: seoladh nó caitheadh uait an t-athrú seo cheana.

### Errors

error-network = Ní féidir an freastalaí a shroicheadh. Seiceáil do nasc idirlín.
error-rate-limited = Tá an freastalaí gnóthach. Bain triail eile as i gceann nóiméid.
error-generic = Chuaigh rud éigin amú. Bain triail eile as.

error-invalid-email = Níl an seoladh ríomhphoist sin bailí.
error-invalid-password = Níl an pasfhocal sin bailí.
error-password-too-short = Caithfidh 12 charachtar ar a laghad a bheith i do phasfhocal.
error-client-outdated = Tá an leagan seo den aip as dáta. Nuashonraigh é chun logáil isteach.
error-invalid-link = Níl an nasc seo bailí.
error-batch-too-large = An iomarca míreanna in éineacht.
error-payers-required = Roghnaigh íocóir amháin ar a laghad.
error-debtors-required = Roghnaigh duine amháin ar a laghad a bhfuil fiacha air.
error-duplicate-participant = Tá rannpháirtí le feiceáil faoi dhó ar an taobh céanna.
error-participant-not-in-project = Níl an rannpháirtí sin mar chuid den tionscadal seo.
error-too-many-participants = An iomarca rannpháirtithe do chostas amháin.
error-invalid-credentials = Ríomhphost nó pasfhocal mícheart.
error-unauthenticated = Logáil isteach chun é sin a dhéanamh.
error-email-not-verified = Níl do sheoladh ríomhphoist deimhnithe fós.
error-project-not-found = Níl an tionscadal seo ann a thuilleadh.
error-expense-not-found = Níl an costas seo ann a thuilleadh.
error-storage-full = Tá an stóras lán: níorbh fhéidir eochair an tionscadail seo a shábháil ar an ngléas seo. Coinnigh an nasc comhroinnte.
error-user-not-found = Níl an rannpháirtí seo ann a thuilleadh.
error-tricount-not-found = Níor aimsíodh Tricount, nó chuir a API earráid ar ais.
error-too-many-members = Tá teorainn na mball sroichte ag an tionscadal seo.
error-identity-taken = Tá cuntas eile tar éis an rannpháirtí seo a éileamh cheana.
error-claim-proof-invalid = Níl eochair an tionscadail ag an ngléas seo, mar sin ní féidir leis rannpháirtí a éileamh. Oscail an nasc comhroinnte arís.
error-user-has-payments = Tá costais ag an rannpháirtí seo sa tionscadal agus ní féidir é a bhaint.
error-resend-cooldown = Fan 60 soicind sula n-iarrann tú ríomhphost eile.
error-self-friend-request = Ní féidir leat tú féin a chur leis mar chara.
error-not-a-friend = Ní féidir leat ach daoine ó do liosta cairde a thabhairt cuireadh dóibh.
error-friend-has-no-key = Níor oscail an cara seo an leagan is déanaí den aip fós. Iarr air logáil isteach uair amháin, ansin bain triail eile as.
error-friend-request-not-found = Níl an iarraidh chairdis seo ann a thuilleadh.
error-invitation-not-found = Níl an cuireadh seo ann a thuilleadh.
error-too-many-friend-requests = An iomarca iarratas cairdis faoi láthair. Bain triail eile as amárach.
error-too-many-invitations = An iomarca cuirí ar feitheamh.
error-invalid-kdf-salt = Níl na socruithe criptithe bailí. Nuashonraigh an aip agus bain triail eile as.
error-mixed-project-batch = Níl na rannpháirtithe sin go léir sa tionscadal céanna.
error-invalid-payload = Sheol an leagan seo den aip sonraí nach nglacann an freastalaí leo. Nuashonraigh é agus bain triail eile as.
error-invalid-public-key = Níl d'eochair chriptithe bailí. Nuashonraigh an aip agus bain triail eile as.
error-display-name-stale = Athraíodh d’ainm ar ghléas eile. Bain triail eile as.
error-payment-methods-stale = Athraíodh do shonraí íocaíochta ar ghléas eile. Athlódáil agus bain triail eile as.

### Auth

field-email = Ríomhphost
field-email-placeholder = tusa@sampla.ie
field-password = Pasfhocal
field-name = Ainm
field-name-placeholder = Áine Ní Bhriain

login-title = Logáil isteach
login-submit = Logáil isteach
login-submitting = Ag logáil isteach…
login-password-placeholder = Do phasfhocal
login-no-account = Níl cuntas agat fós?
login-unverified = Níl do sheoladh ríomhphoist deimhnithe fós. Seiceáil do bhosca isteach, nó seol an nasc arís.
login-maybe-unverified = Díreach cláraithe? Fíoraigh do sheoladh ar dtús leis an nasc a sheolamar chugat, nó seol arís é.
login-resend = Seol an nasc deimhnithe arís
login-resending = Á sheoladh…
login-resend-sent = Ríomhphost seolta - seiceáil do bhosca isteach.

register-submit = Cruthaigh cuntas
register-submitting = Á chruthú…
register-have-account = An bhfuil cuntas agat cheana?
register-password-placeholder = 12 charachtar ar a laghad
register-password-warning = Scríobh síos do phasfhocal: ní fheicimid riamh é agus ní féidir linn é a thabhairt ar ais duit.
register-check-email-title = Seiceáil do ríomhphost
register-email-sent = Ríomhphost seolta
register-email-sent-hint = Cliceáil an nasc i do bhosca isteach chun do chuntas a ghníomhachtú.
register-not-received-prefix = Ní bhfuair tú é? Seiceáil d'fhillteán turscair, nó
register-sign-in-link = logáil isteach
register-not-received-suffix = chun an nasc a sheoladh arís.
register-terms-prefix = Trí chuntas a chruthú glacann tú lenár
register-terms-link = dtéarmaí úsáide
register-terms-and = agus lenár
register-privacy-link = bpolasaí príobháideachais
register-invited-title = Tá iarraidh chun roinnt ag fanacht leat
register-invited-body = Cruthaigh do chuntas leis an seoladh a fuair an cuireadh: taispeánfar an iarraidh ansin.
register-email-from-link = Líonta ón nasc: seiceáil gur leatsa an seoladh seo.
register-perks-title = Le cuntas
register-perk-friends = Cuireann cairde leo thú trí do sheoladh
register-perk-payment = Roinn do shonraí íocaíochta le tapáil amháin
register-continue-without = Lean ar aghaidh gan cuntas
register-continue-without-hint = Fanann an iarraidh 30 lá: cruthaigh cuntas leis an seoladh seo aon uair is mian leat.

settings-title = Socruithe
settings-preferences = Sainroghanna
settings-preferences-local = Stóráilte ar an ngléas seo.
settings-preferences-synced = Sioncronaithe le do chuntas, criptithe.
settings-anonymous-title = Níl tú logáilte isteach
settings-upsell-title = Do thionscadail, ar gach gléas
settings-upsell-free = Saor in aisce

account-logout = Logáil amach
account-logging-out = Ag logáil amach…
account-delete-title = Scrios mo chuntas
account-delete-confirm-title = Scrios cuntas
account-delete-confirm-message = Scriosfar do chuntas, do sheisiúin agus do liosta tionscadal go buan. Gan do phasfhocal, éiríonn sonraí criptithe tionscadail chomhroinnte doléite duit - ní féidir é seo a chealú.
erase-device-title = An gléas seo a ghlanadh?
erase-device-body = Scriosfar na tionscadail, a n-eochracha agus an taisce ar an ngléas seo, agus ansin cuirfear deireadh leis an seisiún. Fanann do thionscadail i do chuntas: logáil isteach arís chun iad a fháil ar ais.
erase-device-checking = Ag seiceáil go bhfuil do thionscadail i do chuntas…
erase-device-pending = Athruithe atá ag fanacht le seoladh: { $count }. Téigh ar líne arís, agus ansin bain triail eile as.
erase-device-pending-unsent = Athruithe nach féidir a sheoladh: { $count }. Caith uait iad faoi "Athruithe nár seoladh", agus ansin bain triail eile as.
erase-device-unreachable = Níorbh fhéidir a sheiceáil go bhfuil do thionscadail i do chuntas. Seiceáil do nasc, agus ansin bain triail eile as.
erase-device-at-risk = Níl na tionscadail seo i do chuntas agus caillfear iad. Chun iad a choinneáil, cealaigh agus cóipeáil a nasc ar dtús:
erase-device-unconfirmed = Níor dhearbhaigh an freastalaí tionscadal a cruthaíodh ar an ngléas seo. Má tá sé ann, is ag an ngléas seo amháin atá a eochair, agus caillfear go deo é má ghlanann tú an gléas.
erase-device-unconfirmed-other-account = Cruthaíodh é le cuntas eile: chun é a choinneáil, sínigh isteach leis an gcuntas sin ar dtús.
erase-device-unfinished = Níl an daingniú críochnaithe: tar éis an ghlanta, ní bheidh an gléas seo in ann é a chríochnú.
erase-device-confirm = Glan agus logáil amach
erase-device-confirm-anyway = Glan mar sin féin
erase-device-erasing = Á ghlanadh…

settings-payment-methods = Sonraí íocaíochta
payment-method-kind = Modh
payment-method-kind-other = Eile
payment-method-label = Ainm
payment-method-label-placeholder = Príomhchuntas
payment-method-value = Sonraí
payment-method-value-placeholder = IBAN, uimhir ghutháin, ainm úsáideora…
payment-method-add = Cuir leis
payment-method-deleted = Modh íocaíochta scriosta.
payment-method-value-required = Líon isteach sonraí gach modh íocaíochta, nó bain é.
payment-method-label-required = Tabhair ainm do do mhodh saincheaptha.
payment-method-too-long = Tá sé sin rófhada - giorraigh é.
payment-method-invalid-characters = Bain aon bhristeacha líne nó carachtair dhofheicthe.
payment-method-limit = Is féidir leat suas le { $max } modh íocaíochta a shábháil.
payment-methods-saved = Sonraí íocaíochta sábháilte.
payment-methods-offline = Caithfidh tú a bheith ar líne chun do shonraí íocaíochta a shábháil.
payment-methods-stale = Athraíodh do shonraí íocaíochta ar ghléas eile. Athlódáladh iad - bain triail eile as.
payment-methods-key-missing = Logáil isteach arís chun do shonraí íocaíochta a bhainistiú.
payment-method-copy = Cóipeáil { $name }
payment-method-copied = Cóipeáilte.
payment-method-copy-failed = Níorbh fhéidir cóipeáil - roghnaigh an téacs agus cóipeáil de láimh é.

verify-email-checking = Do sheoladh ríomhphoist á dheimhniú…
verify-email-welcome = Ríomhphost deimhnithe - fáilte go Counted!
verify-email-request-waiting = Ríomhphost deimhnithe. Tá iarraidh chun roinnt ag fanacht leat.
verify-email-back-to-login = Ar ais go logáil isteach
verify-email-intro = Cuir isteach do phasfhocal le deimhniú gur leatsa an seoladh seo.
verify-email-submit = Fíoraigh mo sheoladh
verify-email-link-damaged = Is cosúil nach bhfuil an nasc seo iomlán. Oscail arís é ón ríomhphost, nó cóipeáil ina iomláine é isteach i do bhrabhsálaí.
verify-email-link-dead = Ní oibríonn an nasc seo a thuilleadh. B'fhéidir go bhfuil sé imithe in éag (maireann naisc 24 uair an chloig) nó gur tháinig clárú níos déanaí ina áit. Oscail an ríomhphost is déanaí, nó faigh nasc nua thíos.
verify-email-new-link = Faigh nasc nua

### Project status

project-archive = Cartlannaigh
project-sheet-invite = Tabhair cuireadh
project-sheet-recurring = Athfhillteach
project-sheet-edit = Cuir an tionscadal in eagar
project-sheet-close = Dún an tionscadal
project-sheet-archive = Cartlannaigh an tionscadal
project-sheet-reopen = Athoscail an tionscadal
project-sheet-unarchive = Bain an tionscadal as an gcartlann
project-sheet-leave = Fág an tionscadal

### Dates

date-long = { $day } { $month } { $year }

month-1 = Eanáir
month-2 = Feabhra
month-3 = Márta
month-4 = Aibreán
month-5 = Bealtaine
month-6 = Meitheamh
month-7 = Iúil
month-8 = Lúnasa
month-9 = Meán Fómhair
month-10 = Deireadh Fómhair
month-11 = Samhain
month-12 = Nollaig

month-short-1 = Ean
month-short-2 = Feabh
month-short-3 = Márta
month-short-4 = Aib
month-short-5 = Beal
month-short-6 = Meith
month-short-7 = Iúil
month-short-8 = Lún
month-short-9 = MFómh
month-short-10 = DFómh
month-short-11 = Samh
month-short-12 = Noll

### Actions

add = Cuir leis
create = Cruthaigh
creating = Á chruthú…
edit = Cuir in eagar
duplicate = Dúbail
leave = Fág
close = Dún
paste = Greamaigh
join = Glac páirt
import = Iompórtáil
importing = Á iompórtáil…
field-description = Cur síos
field-date = Dáta
date-today = Inniu
date-yesterday = Inné
field-optional = Roghnach

### Projects

projects-filter-active = Gníomhach
projects-filter-all = Uile
projects-count-label = Tionscadail
projects-empty = Gan tionscadail
projects-offline-banner = Sonraí as líne - athnasc chun athnuachan.
demo-banner = Tionscadal taispeána - inléite amháin.
demo-start-own = Cruthaigh do thionscadal féin
demo-badge = Taispeántas
demo-bar = Imíonn d’athruithe nuair a dhúnann tú an cluaisín seo.
demo-leave = Tosaigh i ndáiríre
demo-preparing = Do thaispeántas á ullmhú…
demo-failed = Níorbh fhéidir an taispeántas a ullmhú.
demo-sign-in-blocked = Tá síniú isteach múchta sa taispeántas. Fág é chun síniú isteach nó cuntas a chruthú; níl do thionscadail féin athraithe.
projects-no-local-data = Gan sonraí áitiúla
projects-no-local-data-hint = Logáil isteach chun do thionscadail a lódáil den chéad uair.
projects-add = Cuir tionscadal leis
projects-create = Cruthaigh tionscadal
projects-personal-expense = Costas pearsanta
personal-expense-banner = Curtha le Mo chostais
personal-create-signup = Cruthaigh cuntas
personal-default-name = Mo chostais
personal-start-line = Criptithe ar do ghléasanna.
personal-start-action = Cruthaigh Mo chostais
my-spending-prev-month = An mhí roimhe
my-spending-next-month = An chéad mhí eile
my-spending-spent = Chaith tú
my-spending-groups = Grúpaí
my-spending-income = Ioncam
my-spending-balance = Iarmhéid na míosa
my-spending-unconverted = Fágtar scaireanna in airgeadra eile as go dtí go mbeidh ráta ar eolas.
my-spending-empty = Faic an mhí seo
my-spending-empty-hint = Cuir costas leis le +. Taispeánfar do scaireanna sna grúpaí anseo go huathoibríoch.
my-spending-share-of = as { $amount }
my-spending-uncounted = nár comhaireadh
payer-you = tú
expense-received-by = faighte ag
counted-switch = Comhair in Mo chostais
counted-switch-on = Ar siúl: cuirtear do scair le Mo chostais
counted-switch-off = As: ní thaispeántar do scair in Mo chostais
counted-groups = Grúpaí a chomhairtear
counted-groups-intro = Cuirtear do scair sna grúpaí seo le Mo chostais agus leis na buiséid.
counted-groups-converted = { $from }, tiontaithe go { $to }
counted-groups-encrypted = Tá an rogha seo criptithe le do chuntas agus leanann sé thú ar do ghléasanna.
counted-groups-empty = Níl aon ghrúpa ar an ngléas seo fós.
counted-save-failed = Níorbh fhéidir an rogha seo a shábháil. Bain triail eile as.
budget-left = { $amount } fágtha
budget-over = Sáraithe faoi { $amount }
budget-empty = Gan buiséad
budget-define = Socraigh buiséad
budget-sheet-title = Buiséad
budget-average = Meán 3 mhí dheireanacha: { $amount }
budget-month = Buiséad míosúil
budget-per-day = thart ar { $amount } sa lá
budget-month-start = Tosaíonn an mhí ar lá
off-budget = Lasmuigh den bhuiséad
off-budget-undo = Ar ais sa bhuiséad
budget-rollover = Aistrigh an fuílleach go dtí an mhí seo chugainn
carry-spent = { $amount } comhairthe
month-day = { $day } { $month }
budget-upcoming = Le teacht
budget-by-category = De réir catagóire
budget-ceilings =
    { $count ->
        [0] Gan uasteorainn
        [one] { $count } uasteorainn
        [two] { $count } uasteorainn
        [few] { $count } uasteorainn
        [many] { $count } n-uasteorainn
       *[other] { $count } uasteorainn
    }
my-spending-groups-read = Grúpaí san áireamh: { $read } as { $total }
budget-for = Buiséad { $category }
budget-alert = Tabhair rabhadh dom ag 80 %
budget-alert-hint = Ríomhtha ar an ngléas seo
budget-invalid = Ní suim bhailí é do { $category }.
budget-offline = Ní féidir buiséid a shábháil ach ar líne. Athcheangail agus bain triail eile as.
budget-alert-near = { $category }: { $percent } % de bhuiséad na míosa
budget-alert-over = { $category }: buiséad na míosa sáraithe
budget-total-near = { $percent } % de bhuiséad na míosa
budget-total-over = Buiséad na míosa sáraithe
my-spending-search-summary =
    { $count ->
        [one] { $count } toradh
        [two] { $count } thoradh
        [few] { $count } thoradh
        [many] { $count } dtoradh
       *[other] { $count } toradh
    } · { $total } · pearsanta agus grúpaí, gach mí
projects-join = Glac páirt i dtionscadal
projects-import-tricount = Iompórtáil ó Tricount
project-actions = Gníomhartha tionscadail

status-ongoing = Ar siúl
status-closed = Dúnta
status-archived = Cartlannaithe

nav-help = Cabhair
nav-privacy = Polasaí príobháideachais
nav-terms = Téarmaí úsáide
nav-legal = Fógra dlíthiúil

leave-project-title = An tionscadal a fhágáil?
leave-project-message = Caillfidh tú rochtain ón ngléas seo. Mura bhfuil ball ar bith fágtha, scriostar an tionscadal agus a chostais go léir go buan.
leave-project-unsent = Athruithe atá ag fanacht le seoladh: { $count }. Scriosann fágáil an tionscadail iad ón ngléas seo.

add-project-title = Tionscadal nua
add-project-name-label = Ainm an tionscadail
add-project-name-placeholder = Mo thuras, Comhthithe 2024…
add-project-participants = Rannpháirtithe
add-project-offline = Ní féidir leat tionscadal a chruthú as líne. Athnasc agus bain triail eile as.
add-project-name-required = Tá ainm ag teastáil ón tionscadal.
add-project-recovered = Aisghabhadh tionscadal a chruthaigh tú níos luaithe, “{ $name }”, díreach anois. Seiceáil é sula gcruthaíonn tú ceann eile.
project-still-confirming = Tá tionscadal a chruthaigh tú díreach anois fós á dhearbhú. Bain triail eile as i gceann dhá nóiméad.

join-link-label = Nasc comhroinnte
join-link-hint = Iompraíonn an nasc an eochair dhíchriptithe - cóipeáil é ar fad.
join-invalid-link = Níl an nasc sin bailí. Greamaigh an nasc comhroinnte iomlán, an chuid i ndiaidh # san áireamh.
join-wrong-project = Is do thionscadal eile an nasc sin.

import-tricount-link-label = Nasc nó eochair Tricount
import-tricount-key-required = Cuir isteach nasc nó eochair Tricount.
import-tricount-unimportable = Níor iompórtáladh aon rud: tá baill le cuntas Tricount sa Tricount seo, nó méideanna nach dtagann le chéile (iontrálacha i gceist: { $count }).
projects-import = Iompórtáil tionscadal
import-from-tricount = Ó Tricount
import-from-file = Ó chomhad .json
import-paste = Greamaigh ón ngearrthaisce
import-privacy = Léite ar an ngléas seo. Criptítear gach costas sula seoltar é: ní féidir leis an bhfreastalaí é a léamh.
import-no-file = Níl comhad agat fós?
import-copy-prompt = Cóipeáil an leid do chúntóir IS
import-guide = Treoir don fhormáid (i mBéarla)
import-assistant-hint = Greamaigh an leid sa chomhrá, ansin do chostais. Léifidh an cúntóir gach rud: cuir inisealacha in áit na n-ainmneacha más fearr leat.
import-prompt-copied = Leid cóipeáilte
import-check-title = Seiceáil an iompórtáil
import-new-project = { $currency } · tionscadal nua
import-export-copy = { $currency } · cóip d'easpórtáil Counted
import-participants = { $count ->
    [one] { $count } rannpháirtí
    [two] { $count } rannpháirtí
    [few] { $count } rannpháirtí
    [many] { $count } rannpháirtí
   *[other] { $count } rannpháirtí
}
import-balances = Iarmhéideanna tar éis an iompórtála · { $count ->
    [one] { $count } rannpháirtí
    [two] { $count } rannpháirtí
    [few] { $count } rannpháirtí
    [many] { $count } rannpháirtí
   *[other] { $count } rannpháirtí
}
import-see-all = Féach ar na { $count } eile
import-count-expense = { $count ->
    [one] { $count } chostas
    [two] { $count } chostas
    [few] { $count } chostas
    [many] { $count } gcostas
   *[other] { $count } costas
}
import-count-transfer = { $count ->
    [one] { $count } aistriú
    [two] { $count } aistriú
    [few] { $count } aistriú
    [many] { $count } n-aistriú
   *[other] { $count } aistriú
}
import-count-gain = { $count ->
    [one] { $count } ioncam
    [two] { $count } ioncam
    [few] { $count } ioncam
    [many] { $count } n-ioncam
   *[other] { $count } ioncam
}
import-no-entries = Gan costais
import-period = { $from } go { $to }
import-converted = Tiontaithe ó { $currencies }
import-inferred-categories = { $count ->
    [one] Gheobhaidh { $count } chostas catagóir óna ainm.
    [two] Gheobhaidh { $count } chostas catagóir óna n-ainm.
    [few] Gheobhaidh { $count } chostas catagóir óna n-ainm.
    [many] Gheobhaidh { $count } gcostas catagóir óna n-ainm.
   *[other] Gheobhaidh { $count } costas catagóir óna n-ainm.
}
import-cents-adjusted = { $count ->
    [one] Coigeartaíodh { $count } dáileadh faoi cheint amháin.
    [two] Coigeartaíodh { $count } dháileadh faoi cheint amháin.
    [few] Coigeartaíodh { $count } dháileadh faoi cheint amháin.
    [many] Coigeartaíodh { $count } ndáileadh faoi cheint amháin.
   *[other] Coigeartaíodh { $count } dáileadh faoi cheint amháin.
}
import-legacy-negatives = { $count ->
    [one] Coinníonn { $count } iontráil méid diúltach, mar a scríobh leagan níos sine de Counted í.
    [two] Coinníonn { $count } iontráil méideanna diúltacha, mar a scríobh leagan níos sine de Counted iad.
    [few] Coinníonn { $count } iontráil méideanna diúltacha, mar a scríobh leagan níos sine de Counted iad.
    [many] Coinníonn { $count } n-iontráil méideanna diúltacha, mar a scríobh leagan níos sine de Counted iad.
   *[other] Coinníonn { $count } iontráil méideanna diúltacha, mar a scríobh leagan níos sine de Counted iad.
}
import-export-lost = Ní thugtar anall: costais athfhillteacha (coinnítear na cinn a cruthaíodh cheana), catagóirí saincheaptha nó athainmnithe, an emoji agus na buiséid, cé a d'éiligh cén rannpháirtí, cé a chuir gach costas leis. Ní féidir leis an bhfreastalaí an chóip a léamh, ach buille faoi thuairim a thabhairt go n-athdhéanann sí tionscadal atá ann cheana.
import-removed-unknown = Is ó leagan níos sine an easpórtáil seo: tagann rannpháirtithe a baineadh amach ar ais mar rannpháirtithe.
import-compare = Cuir i gcomparáid le do chuntais féin é. Seiceálann Counted go dtagann gach costas le chéile, ach ní féidir leis a fhios a bheith aige ar léadh suim go mícheart.
import-clear-clipboard = Glan an ghearrthaisce tar éis an iompórtála
import-clear-clipboard-hint = Ní ghlantar ach an mhír a cóipeáladh, ní stair an mhéarchláir.
import-clipboard-not-cleared = Níorbh fhéidir an ghearrthaisce a ghlanadh.
import-confirm = Iompórtáil an tionscadal
import-confirm-empty = Cruthaigh an tionscadal
import-sending-title = Á iompórtáil
import-sent-count = Iontrálacha seolta: { $sent } / { $total }
import-sending-hint = Criptítear na costais ar an ngléas seo sula seoltar iad. Coinnigh Counted oscailte go dtí an deireadh.
import-failed-title = Theip ar an iompórtáil
import-failed-count = { $count ->
    [one] { $count } fhadhb.
    [two] { $count } fhadhb.
    [few] { $count } fhadhb.
    [many] { $count } bhfadhb.
   *[other] { $count } fadhb.
} Níor cruthaíodh aon rud. Ceartaigh é, ansin bain triail eile as.
import-entry = Iontráil { $number }
import-entry-named = Iontráil { $number } “{ $name }”
import-field-line = { $field }: { $message }
import-more-problems = agus { $count } eile
import-copy-problems = Cóipeáil na fadhbanna
import-copy-problems-hint = Má scríobh cúntóir IS an comhad, greamaigh iad sa chomhrá céanna: beidh a fhios aige conas é a cheartú. Mura ndearna, seol iad chuig an duine a thug an comhad duit.
import-problems-copied = Fadhbanna cóipeáilte
import-pick-again = Roghnaigh comhad eile
import-paste-again = Greamaigh arís
import-pick-file = Roghnaigh comhad
import-field-project = Tionscadal
import-field-participants = Rannpháirtithe
import-field-name = Ainm
import-field-date = Dáta
import-field-amount = Suim
import-field-paid-by = Íoctha ag
import-field-split = Cé dó
import-field-type = Cineál
import-field-currency = Airgeadra
import-field-rate = Ráta
import-field-category = Catagóir
import-field-description = Nóta
import-problem-unknown-field = réimse anaithnid “{ $key }”
import-problem-unknown-field-unnamed = níl ainm réimse amháin mar chuid den fhormáid
import-problem-missing-field = réimse “{ $key }” ar iarraidh
import-problem-null-field = is null é “{ $key }”
import-problem-duplicate-key = tá “{ $key }” scríofa faoi dhó san oibiacht chéanna
import-problem-wrong-shape = tá an cineál mícheart ag an luach seo
import-problem-shape-paid-by = caithfidh sé a bheith ina ainm nó ina oibiacht d'ainmneacha agus de shuimeanna
import-problem-shape-split = caithfidh sé a bheith ina liosta ainmneacha, {"{"}"amounts": ...{"}"} nó {"{"}"parts": ...{"}"}
import-problem-not-a-participant = ní rannpháirtí é “{ $name }”
import-problem-appears-twice = tá “{ $name }” ann faoi dhó
import-problem-twins = d'fhéadfaí “{ $first }” agus “{ $second }” a mheascadh le chéile
import-problem-hidden = tá carachtar dofheicthe ann ({ $char })
import-problem-too-many-marks = an iomarca síntí ar litir amháin
import-problem-empty = tá sé folamh
import-problem-too-long = níos faide ná { $max } carachtar
import-problem-not-positive = caithfidh sé a bheith ina uimhir dheimhneach
import-problem-amount-out-of-range = tá an tsuim lasmuigh den raon
import-problem-too-many-decimals = níos mó ná dhá dheachúil
import-problem-bad-date = caithfear “{ $value }” a scríobh mar BBBB-MM-LL
import-problem-date-out-of-range = tá { $value } lasmuigh den raon
import-problem-sum-mismatch = ní hionann an t-iomlán ({ $total }) agus an tsuim ({ $expected })
import-problem-bad-parts = caithfidh na scaireanna a bheith ina n-uimhreacha deimhneacha
import-problem-transfer-needs-split = teastaíonn “split” ó aistriú
import-problem-sends-and-receives = seolann agus faigheann “{ $name }” an t-aistriú seo araon
import-problem-currency-needs-rate = teastaíonn “rate” ó “currency”
import-problem-same-currency = is é “{ $code }” airgeadra an tionscadail
import-problem-unknown-currency = airgeadra anaithnid “{ $code }”
import-problem-bad-rate = caithfidh an ráta a bheith ina uimhir dheimhneach
import-problem-converted-out-of-range = tá an tsuim tiontaithe lasmuigh den raon
import-problem-conversion-mismatch = ní hionann an tsuim agus an tsuim bhunaidh méadaithe faoin ráta
import-problem-unknown-category = catagóir anaithnid “{ $id }”
import-problem-unknown-type = cineál anaithnid “{ $value }”
import-problem-too-many-entries = an iomarca iontrálacha: { $count }, 5000 ar a mhéad
import-problem-too-many-people = daoine: { $count }, 100 ar a mhéad
import-problem-no-people = gan rannpháirtithe
import-problem-file-total = is mó ná 10,000,000,000,000 iomlán na n-iontrálacha
import-problem-row-unreadable = níorbh fhéidir é a léamh san easpórtáil: easpórtáil an tionscadal arís ó ghléas ina n-osclaíonn sé
import-refused-too-large = Tá an comhad nó an téacs cóipeáilte níos mó ná 5 MB. Roinn ina dhá thionscadal é.
import-refused-not-text = Ní téacs é seo. Sábháil arís é mar chomhad .json.
import-refused-no-code = Níl cód iompórtála sa ghearrthaisce. Cóipeáil freagra iomlán an chúntóra, ansin tapáil “Greamaigh arís”.
import-refused-prompt = Tá an leid sa ghearrthaisce, ní freagra an chúntóra. Greamaigh an leid sa chomhrá le do chúntóir, cuir do chostais leis, ansin cóipeáil a fhreagra iomlán agus tapáil “Greamaigh arís”.
import-refused-problem-list = Tá liosta na bhfadhbanna sa ghearrthaisce. Greamaigh é sa chomhrá leis an gcúntóir, ansin cóipeáil a fhreagra ceartaithe.
import-refused-tricount = Tá nasc Tricount sa ghearrthaisce. Úsáid “Ó Tricount” ina ionad.
import-refused-cut-off = Is cosúil go bhfuil an freagra gearrtha. Iarr comhad .json ar an gcúntóir in ionad téacs.
import-refused-malformed = Tá an téacs míchumtha ag líne { $line }, colún { $column }. Is minic a bhíonn camóg nó comhartha athfhriotail ar iarraidh. Iarr an comhad arís ar an gcúntóir.
import-refused-too-complex = Tá an téacs neadaithe ródhomhain nó rófhada ag líne { $line }, colún { $column }.
import-refused-not-counted = Ní comhad iompórtála Counted é seo.
import-refused-newer-version = Is ó leagan níos nuaí an comhad seo: nuashonraigh Counted.
import-refused-unreadable = Níorbh fhéidir an comhad a léamh. Sábháil arís é mar chomhad .json.
import-clipboard-empty = Níl aon téacs sa ghearrthaisce. Cóipeáil an freagra arís. Ní léitear riamh pasfhocal a cóipeáladh ó bhainisteoir pasfhocal.
import-clipboard-denied = Níorbh fhéidir le Counted an ghearrthaisce a léamh. Ceadaigh greamú nuair a iarrtar ort, nó roghnaigh comhad.
import-clipboard-denied-ios = Níorbh fhéidir le Counted an ghearrthaisce a léamh. Ceadaigh é in Settings > Counted > Paste from Other Apps, nó roghnaigh comhad.
import-clipboard-blocked-web = Níorbh fhéidir le Counted an ghearrthaisce a léamh. Ceadaigh an ghearrthaisce i socruithe an tsuímh seo, nó roghnaigh comhad.
import-unfinished = Iompórtáil gan chríochnú. Beidh na hiarmhéideanna neamhiomlán go dtí go gcríochnóidh sé.
import-resume = Lean ar aghaidh
import-resume-wrong-file = Ní hé seo an comhad lenar thosaigh an iompórtáil seo. Roghnaigh an comhad céanna arís, nó cóipeáil an téacs céanna.
import-resume-tricount-changed = D'athraigh an Tricount seo ó thosaigh an iompórtáil. Fág an tionscadal agus iompórtáil arís é.
import-elsewhere = Iompórtáil ar siúl ar ghléas eile. Beidh na hiarmhéideanna neamhiomlán go dtí go gcríochnóidh sé. Oscail an tionscadal arís ar ball.
import-finish-anyway = Críochnaigh mar sin féin
import-finish-anyway-warning = D'fhéadfadh iontrálacha a bheith ar iarraidh. Taispeánfaidh an tionscadal iarmhéideanna an méid a iompórtáladh.

### Expenses

save = Sábháil
saving = Á shábháil…
adding = Á chur leis…
link-copied = Nasc cóipeáilte
missing-encryption-key = Eochair chriptithe ar iarraidh.
missing-encryption-key-title = Eochair chriptithe ar iarraidh
missing-encryption-key-hint = Ní iompraíonn an nasc a d'úsáid tú an eochair atá ag teastáil chun an tionscadal seo a dhíchriptiú. Úsáid an nasc iomlán a chomhroinn an té a chruthaigh é.
project-locked-hint = Níl eochair an tionscadail seo ag an ngléas seo. Oscail a nasc comhroinnte chun é a dhíghlasáil.
expenses-unreadable = Ní féidir roinnt iontrálacha a léamh ar an ngléas seo agus níl siad sna hiomláin. Nuashonraigh an aip chun iad a fheiceáil.
project-unlock = Díghlasáil
project-no-local-data-hint = Logáil isteach chun sonraí an tionscadail seo a lódáil den chéad uair.
project-gone-title = Níl an tionscadal seo ann a thuilleadh
project-gone-hint = Scriosadh é nuair a d'fhág an ball deireanach. Ní oibríonn an nasc comhroinnte a thuilleadh, fiú má athosclaíonn tú é.

expense-add = Cuir costas leis
transfer-add = Cuir aistriú leis
expense-edit-title = Cuir an costas in eagar
expense-category = Catagóir
expense-category-auto = Uath · { $emoji }
emoji-picker-label = Emoji
emoji-none = Gan emoji
expense-currency = Airgeadra na suime
amount-op-add = Móide
amount-op-subtract = Lúide
amount-op-multiply = Iolraigh
amount-op-divide = Roinn
amount-op-equals = Cothrom le
amount-op-done = Déanta
expense-rate = Ráta malairte (roghnach)
expense-rate-hint = Fág folamh chun ráta an Choimisiúin Eorpaigh (InforEuro) do { $month } a úsáid: 1 { $from } = { $rate } { $to }.
expense-rate-invalid = Cuir isteach ráta malairte níos mó ná 0.
expense-rate-unavailable = Níl ráta uathoibríoch ar fáil - cuir isteach ceann de láimh.
expense-delete-title = Scrios an costas
expense-delete-message = Scriosfar “{ $name }” go buan. Ní féidir é seo a chealú.
expense-inconsistent-amounts = Ní thagann na suimeanna le chéile
expenses-empty = Gan costais
expenses-show-more = Taispeáin tuilleadh ({ $count } fágtha)

expense-type-expense = Costas
expense-type-transfer = Aistriú
expense-type-gain = Ioncam
expense-type-group = Cineál
expense-paid-by = íoctha ag
expense-sent-by = seolta ag

expense-name-required = Tá ainm ag teastáil.
expense-amount-not-positive = Caithfidh an tsuim a bheith níos mó ná 0.
expense-amount-unclear = Méid doiléir. Seiceáil an ceann dearg.
expense-no-payer = Roghnaigh íocóir amháin ar a laghad.
expense-no-debtor = Roghnaigh duine amháin ar a laghad a bhfuil fiacha air.
expense-invalid-date = Níl an dáta sin bailí.
expense-payers-mismatch = Is é { $sum } iomlán na n-íocóirí, rud nach dtagann le suim an chostais ({ $total }).
expense-debtors-mismatch = Is é { $sum } iomlán na bhféichiúnaithe, rud nach dtagann le suim an chostais ({ $total }).

participants-none = Duine ar bith
participants-everyone = Gach duine ({ $count })
participants-some = { $count } as { $total }
participants-select-all = Roghnaigh uile
participants-by-shares = De réir scaireanna
split-amounts = Méideanna
participants-remaining = { $amount } fágtha
participants-over-by = { $amount } thar
participants-who-paid = Cé a d'íoc?
participants-who-received = Cé a fuair?
participants-who-transfers = Cé atá ag aistriú?
participants-who-receives = Cé a fhaigheann?
participants-for-whom = Cé dó?

stats-total-expenses = Costais iomlána
stats-my-expenses = Mo chostais

tab-expenses = Costais
tab-balance = Iarmhéid
tab-reimbursements = Socraigh suas
balance-gets-back = Faigheann ar ais
balance-owes = I bhfiacha
balance-settled = Socraithe
reimbursements-empty-title = Gach rud socraithe!
reimbursements-empty-hint = Feictear moltaí socraithe anseo nuair nach mbíonn na cuntais cothrom
reimbursement-owes = Tá fiacha ag { $debtor } ar { $creditor }
reimbursement-record = Socraigh
settlement-recorded = Socrú taifeadta.
reimbursement-pay-with = Íoc
reimbursement-pay-shared-by-title = Comhroinnte ag { $name }
reimbursement-pay-check-recipient = Seiceáil ainm an fhaighteora a thaispeánann d'aip sula seolann tú.
reimbursement-pay-title = Íoc { $name }
reimbursements-mine-title = Tá fiacha ort
reimbursements-others-title = Aisíocaíochtaí eile
copy = Cóipeáil

user-selection-title = Cén rannpháirtí thú?
user-selection-hint = Roghnaigh d'ainm ón liosta.
user-selection-required = Roghnaigh rannpháirtí, le do thoil.
identity-claimed = Nasctha le cuntas
identity-claimed-by = Cuntas { $name }
identity-taken-repick = D'éiligh cuntas eile an rannpháirtí a bhí in úsáid agat. Roghnaigh ceann eile, le do thoil.
participant-gone-repick = Baineadh an rannpháirtí a bhí in úsáid agat den tionscadal seo. Roghnaigh ceann eile, le do thoil.

edit-project-title = Cuir an tionscadal in eagar
edit-project-new-badge = nua
edit-project-deferred-new-members = baill nua a chur leis
edit-project-deferred-removals = baill a bhaint
edit-project-offline-deferred = As líne: cuirfear { $items } i bhfeidhm nuair a athnascann tú.

export-failed = Theip ar an easpórtáil: { $reason }

history-expense-added = Costas curtha leis: { $name }
history-expense-edited = Costas curtha in eagar: { $name }
history-expense-deleted = Costas scriosta: { $name }
move-expense = Bog go tionscadal
move-expense-title = Bog go…
move-current = Reatha
move-converted = { $currency }, tiontaithe ag ráta na míosa
move-note-personal = Roghnóidh tú cé a d’íoc agus cé dó sa chéad chéim eile. Fágfaidh an costas Mo chostais.
move-note-group = Fágfaidh an costas { $project } dá bhaill go léir, agus déanfar iarmhéid an ghrúpa a athríomh. Roghnóidh tú cé a d’íoc agus cé dó sa chéad chéim eile.
move-banner = Ó { $from } go { $to }
move-submit = Bog
move-done = Bogadh an costas go { $project }
history-expense-moved = Bogadh an costas go tionscadal eile: { $name }
personal-badge = Pearsanta
move-members =
    { $count ->
        [one] { $count } ball
        [two] { $count } bhall
        [few] { $count } bhall
        [many] { $count } mball
       *[other] { $count } ball
    }
history-project-edited = Tionscadal curtha in eagar: { $name }
history-name-changed = Ainm: “{ $from }” → “{ $to }”
history-description-added = Cur síos curtha leis: “{ $value }”
history-description-removed = Cur síos bainte: “{ $value }”
history-description-changed = Cur síos: “{ $from }” → “{ $to }”

### Sweep

field-amount = Suim
expense-name-placeholder = Bialann, earraí grósaera…
name-suggestions = Moltaí
expense-actions = Gníomhartha costais
expense-your-share = Do sciar
expense-your-share-value = Do sciar: { $amount } { $currency }
expense-share-percent = { $percent }%
expense-added-by = Curtha leis ag { $name } ar { $date }
expense-inconsistent-detail = Ní thagann na suimeanna le chéile: { $paid } íoctha, { $owed } dlite, do chostas { $total }. Cuir an costas in eagar chun é a cheartú.
missing-access-key = Eochair rochtana ar iarraidh. Oscail an tionscadal seo trína nasc comhroinnte.
filter-all = Uile
filter-my-payments = M'íocaíochtaí
filter-my-debts = Mo chuid fiacha
expense-filter-group = Scagaire
expenses-search = Cuardaigh costais
expenses-no-match = Níl aon chostas ag teacht leis.
expenses-search-open = Cuardaigh
expenses-search-clear = Glan an cuardach
expenses-search-summary =
    { $count ->
        [one] { $count } toradh
        [two] { $count } thoradh
        [few] { $count } thoradh
        [many] { $count } dtoradh
       *[other] { $count } toradh
    } · { $total } · gach mí
participants-shares-for = Scaireanna do { $name }
participants-amount-for = Suim do { $name }
participants-unfix = Díghlasáil an méid do { $name }
reimbursement-add = Cuir socrú leis
project-forget = Bain de mo liosta
project-history-title = Stair
history-kind-add = Curtha leis
history-kind-delete = Scriosta
history-kind-edit = Curtha in eagar
export = Easpórtáil
export-json = Easpórtáil JSON
export-csv = Easpórtáil CSV
share-link = Comhroinn
copy-link = Cóipeáil an nasc
in-app-browser = Lean ar aghaidh i do bhrabhsálaí: d’fhéadfadh an aip seo an tionscadal a chailleadh.
copy-link-failed = Níorbh fhéidir an nasc a chóipeáil
open-in-app = Oscail san aip
not-found-title = Leathanach gan aimsiú
not-found-back = Ar ais chuig tionscadail

### Charts

charts-period = Tréimhse
period-all = Uile
period-month = Mí
period-3months = 3 mhí
period-year = Bliain
period-custom = Saincheaptha
charts-tab-categories = Catagóirí
charts-tab-trends = Treochtaí
charts-total-spent = Iomlán caite
charts-avg-per-person = Meán an duine
charts-expense-count =
    { $count ->
        [one] { $count } chostas
        [two] { $count } chostas
        [few] { $count } chostas
        [many] { $count } gcostas
       *[other] { $count } costas
    }
charts-nothing-to-show = Faic le taispeáint
charts-my-share-skipped =
    { $count ->
        [one] Níl { $count } tionscadal amháin san áireamh - gan rannpháirtí roghnaithe, nó níor lódáladh a shonraí.
        [two] Níl { $count } thionscadal san áireamh - gan rannpháirtí roghnaithe, nó níor lódáladh a sonraí.
        [few] Níl { $count } thionscadal san áireamh - gan rannpháirtí roghnaithe, nó níor lódáladh a sonraí.
        [many] Níl { $count } dtionscadal san áireamh - gan rannpháirtí roghnaithe, nó níor lódáladh a sonraí.
       *[other] Níl { $count } tionscadal san áireamh - gan rannpháirtí roghnaithe, nó níor lódáladh a sonraí.
    }

### Categories

category-food = Bia
category-transport = Iompar
category-accommodation = Lóistín
category-leisure = Fóillíocht
category-shopping = Siopadóireacht
category-services = Seirbhísí
category-parties-gifts = Cóisirí & bronntanais
category-other = Eile
categories-manage = Bainistigh catagóirí
categories-title = Catagóirí
categories-yours = Do chatagóirí
categories-builtin = Réamhshocraithe
categories-add = Cuir catagóir leis
categories-in-parent = sa chatagóir { $parent }
categories-renamed-from = athainmnithe · { $name } ar dtús
categories-hidden-hint = i bhfolach · téann a costais faoi { $other }
categories-always-shown = taispeántar i gcónaí
categories-hidden = I bhfolach
categories-new = Catagóir nua
categories-edit = Cuir an chatagóir in eagar
categories-parent = Comhairtear faoi
categories-parent-hint = I staitisticí do thionscadal go léir, comhairtear { $name } faoi { $parent }.
categories-create = Cruthaigh
categories-hide = Folaigh an chatagóir seo
categories-hide-hint = Taispeántar a costais faoi { $other } do gach ball.
categories-delete-title = Scrios “{ $name }”?
categories-delete-body = Filleann na costais lena mbaineann ({ $count }) ar { $parent }. Ní scriostar aon chostas.
categories-delete-body-unknown = Filleann a costais ar { $parent }. Ní scriostar aon chostas.
categories-delete-warning = Imíonn an chatagóir do gach ball den tionscadal.
categories-summary-created = Cruthaithe: { $count }
categories-summary-renamed = Athainmnithe: { $count }
categories-summary-hidden = I bhfolach: { $count }
categories-summary-default = Gan catagóirí saincheaptha
categories-offline = Ní féidir catagóirí a bhainistiú ach ar líne. Athcheangail agus bain triail eile as.
categories-error-too-many = Bíonn 20 catagóir dá chuid féin ar a mhéad ag tionscadal.
categories-error-full = Tá teorainn na gcatagóirí bainte amach ag an tionscadal seo.
categories-error-name = Tabhair ainm don chatagóir.
categories-error-missing = Athraíodh an chatagóir seo idir an dá linn. Dún agus bain triail eile as.
history-category-created = Catagóir cruthaithe: { $name }
history-category-edited = Catagóir curtha in eagar: { $name }
history-category-deleted = Catagóir scriosta: { $name }
default-shares-title = Scoilt réamhshocraithe
default-shares-caption = Scaireanna réamhshocraithe agus costas á chur leis
default-shares-less = Scair amháin níos lú do { $name }
default-shares-more = Scair amháin níos mó do { $name }
default-shares-count =
    { $count ->
        [one] { $count } scair
        [two] { $count } scair
        [few] { $count } scair
        [many] { $count } scair
       *[other] { $count } scair
    }
charts-project = Tionscadal
charts-all-projects = Gach tionscadal
charts-date-from = Ó
charts-date-to = Go
charts-total = Iomlán
charts-tab-people = Daoine
charts-tab-projects = Tionscadail
charts-scope = Caiteachas cé
charts-scope-group = Grúpa
charts-scope-me = Mise
charts-currency = Airgeadra
charts-my-share = Mo sciar
charts-share-of-total = { $pct }% de { $total }
charts-i-paid = D’íoc mé
charts-paid-more = { $amount } níos mó ná mo sciar
charts-paid-less = { $amount } níos lú ná mo sciar
charts-paid-even = Mo sciar go díreach
charts-part-title = Do chuid de gach catagóir
charts-part-desc = Liath: a chaith an grúpa. Dath: a d’úsáid tusa.
charts-breakdown-title = Miondealú de réir catagóire
charts-breakdown-desc = Tapáil slis nó sraith chun a costais a fheiceáil.
charts-of-total = { $amount } as { $total }
charts-show-all = Taispeáin gach ceann ({ $count })
charts-show-less = Taispeáin níos lú
charts-spend-title = Caiteachas thar am
charts-group-by = Grúpáil de réir
bucket-day = Lá
bucket-week = Seachtain
bucket-month = Mí
charts-avg = meán
charts-cat-title-day = { $category }, lá i ndiaidh lae
charts-cat-title-week = { $category }, seachtain i ndiaidh seachtaine
charts-cat-title-month = { $category }, mí i ndiaidh míosa
charts-cat-desc = Roghnaigh catagóir chun í a leanúint thar am.
charts-running-title = Iomlán reatha
charts-running-desc = Ó { $date }.
charts-avg-per-day = { $amount } / lá ar an meán
charts-avg-per-week = { $amount } / seachtain ar an meán
charts-avg-per-month = { $amount } / mí ar an meán
charts-people-title = Cé a d’iompair an grúpa
charts-people-desc = An méid a d’íoc gach duine, taobh leis an méid a d’úsáid siad.
charts-paid = Íoctha
charts-fair-share = Sciar cothrom
charts-you = (tusa)
charts-net-more = d’íoc níos mó
charts-net-less = d’íoc níos lú
charts-balance-title = Do chothromaíocht thar am
charts-balance-desc = Os cionn na líne tá an grúpa i bhfiacha leat. Faoina bun tá tusa i bhfiacha leis an ngrúpa.
charts-owed = Tá airgead ag dul duit
charts-owe = Tá tú i bhfiacha
charts-projects-title = Do sciar, de réir tionscadail
charts-projects-desc = Coinnítear iomláin de réir airgeadra.
history-empty = Gan imeachtaí
history-by = Ag { $name }
not-found-hint = Níl an leathanach seo ann, nó bogadh é.
payers-title-paid-by = Íoctha ag
payers-title-sender = Seoltóir
payers-title-received-by = Faighte ag
gain-rule-notice = As seo amach, tá a gcuid féin dlite ag an té a fhaigheann ioncam do na daoine eile. Tá na hiarmhéideanna sa ghrúpa seo athraithe, agus féadfaidh fiacha a bheith le feiceáil arís i ngrúpa socraithe: socraigh iad le haistriú.
gain-rule-notice-dismiss = Tuigim
debtors-title-debtors = Fiacha ar
debtors-title-recipients = Faighteoirí
debtors-title-beneficiaries = Tairbhithe
debtors-title-for = Do
debtors-title-recipient = Faighteoir
expense-split-between = roinnte ar { $count }
expense-people =
    { $count ->
        [one] { $count } duine
        [two] { $count } dhuine
        [few] { $count } dhuine
        [many] { $count } nduine
       *[other] { $count } duine
    }

### Welcome

welcome-title = Ní gnó do dhuine ar bith eile do chuntais.
welcome-subtitle = Roinn costais le cairde.
welcome-note = Saor in aisce. Níl cuntas ag teastáil. Gan fógraí.
welcome-link-title = Nasc amháin, agus glacann gach duine páirt.
welcome-link-body = Níl ar dhuine ar bith cuntas a chruthú.
welcome-link-account = Cuntas? Ní bhíonn gá leis riamh. Is le do thionscadail a aimsiú ar ghléas eile, cairde a thabhairt isteach ón aip agus do shonraí íocaíochta a roinnt é.
welcome-demo-project = Deireadh seachtaine in Lyon
welcome-private-title = Ní féidir le duine ar bith do chuntais a léamh. Fiú muidne.
welcome-private-body = Ainmneacha, suimeanna, tionscadail: criptítear iad go léir ar do ghléas. Is agatsa amháin atá an eochair.
welcome-private-names = Ainmneacha
welcome-private-amounts = Suimeanna
welcome-private-projects = Tionscadail
welcome-scan-title = Tóg grianghraf den admháil.
welcome-scan-body = Líontar an tsuim, an dáta agus an chatagóir leo féin. Tarlaíonn gach rud ar do ghuthán. Ní choinnítear an grianghraf.
welcome-eu-title = 100% Eorpach
welcome-no-ads = Gan fógraí
welcome-no-trackers = Gan rianairí
welcome-step = Céim { $current } as { $total }
welcome-next = Ar aghaidh
welcome-skip = Scipeáil
welcome-start = Tosaigh
welcome-how-it-works = Conas a oibríonn sé, go díreach?

### Help

help-intro = Ceist choitianta? Tapáil chun an freagra a leathnú.
help-create-project-q = Conas a chruthaím tionscadal?
help-create-project-a = Ón scáileán baile, tapáil an cnaipe + ag an mbun. Tabhair ainm don tionscadal, roghnaigh a airgeadra, agus tá tú réidh.
help-add-participants-q = Conas a chuirim rannpháirtithe leis?
help-add-participants-a = Oscail an tionscadal, ansin cuir rannpháirtithe leis ón liosta ball. Is féidir le gach rannpháirtí íoc as costas nó a bheith faoi fhiacha air.
help-share-project-q = Conas a chomhroinnim tionscadal?
help-share-project-a = Comhroinn URL an tionscadail (an ceann i do bharra seoltaí). Is féidir le duine ar bith a bhfuil an nasc aige an tionscadal a fheiceáil agus a chur in eagar.
help-add-expense-q = Conas a chuirim costas leis?
help-add-expense-a = Laistigh de thionscadal, tapáil +, cuir isteach an tsuim, abair cé a d'íoc agus cé eatarthu a roinntear é. Is féidir leat dáta seachas an lá inniu a roghnú freisin.
help-types-q = Cad é an difríocht idir costas, aistriú agus ioncam?
help-types-expense = - ceannachán a rinne duine amháin agus a roinntear idir roinnt daoine.
help-types-transfer = - aisíocaíocht ó dhuine amháin go duine eile, gan roinnt.
help-types-gain = - airgead a fuarthas (aisíoc, bronntanas) ar le roinnt daoine é: tá a sciar dlite ag an duine a fuair é do na daoine eile.
help-gain-filter-q = Cá bhfaighidh mé ioncam sna scagairí?
help-gain-filter-a = Tá ioncam a fuair tú faoi “Mo chuid fiacha”: tá a sciar dlite agat do na daoine eile. Tá ioncam a bhfuil sciar agat ann faoi “M'íocaíochtaí”.
help-past-date-q = An féidir liom dáta san am atá thart a chur ar chostas?
help-past-date-a = Is féidir, tá réimse an dáta saor. Coinnítear am cruthaithe an taifid ar leith.
help-who-owes-q = Conas a oibríonn Counted amach cé a bhfuil fiacha air?
help-who-owes-a = Ríomhann Counted glan-iarmhéid gach rannpháirtí (an méid a chuir sé amach lúide an méid atá dlite uaidh), ansin molann sé an tsraith is giorra d'aistrithe a shocraíonn gach duine.
help-minimal-transfers-q = Cén fáth a bhfuil líon na n-aistrithe molta íosta?
help-minimal-transfers-a = Péireálann an t-algartam ar dtús iarmhéideanna a chealaíonn a chéile go díreach, ansin oibríonn sé tríd an gcuid eile ón gcreidiúnaí is mó go dtí an féichiúnaí is mó. An toradh: níos lú aistrithe chun gach rud a shocrú.
help-import-tricount-q = Conas a iompórtálaim tionscadal ó Tricount?
help-import-tricount-a = Ón scáileán baile, tapáil an cnaipe “+” ag an mbun, ansin
help-import-tricount-b = Greamaigh nasc comhroinnte an Tricount is mian leat a iompórtáil.
help-import-json-q = Conas a iompórtálaim costais ó aip eile nó ó scarbhileog?
help-import-json-a = Léann Counted comhad JSON ina fhormáid iompórtála, agus is féidir le cúntóir IS ceann a scríobh ó bheagnach rud ar bith. Tapáil “+”, ansin “Iompórtáil tionscadal” agus “Cóipeáil an leid do chúntóir IS”, nó roghnaigh comhad atá agat cheana.
help-encryption-q = An bhfuil mo shonraí criptithe?
help-encryption-a = Tá. Cuireann Counted dhá ráthaíocht le chéile:
help-encryption-e2ee-term = Criptiú ceann go ceann
help-encryption-e2ee-def = - taistealaíonn gach rud idir tusa agus an freastalaí criptithe.
help-encryption-zero-term = Rochtain nialasach
help-encryption-zero-def = - criptíonn tú na sonraí sula seolann tú iad, agus ní stórálann an freastalaí ach cifearthéacs. Níl aon bhealach againn é a léamh.
help-encryption-see = Le haghaidh na sonraí, féach an
help-forgot-password-q = Cad a tharlaíonn má dhéanaim dearmad ar mo phasfhocal?
help-forgot-password-warning = Ní féidir le duine ar bith é a aisghabháil duit.
help-forgot-password-a = Cosnaíonn do phasfhocal d'eochracha criptithe agus ní sheoltar chugainn riamh é: ní féidir le duine ar bith - muidne san áireamh - do thionscadail a dhíchriptiú ar do shon. Coinnigh slán é, i mbainisteoir pasfhocal más féidir.
help-forgot-password-recovery = Le d’eochair athshlánaithe ó Socruithe, roghnaíonn tú pasfhocal nua agus faigheann tú gach rud ar ais. Gan eochair athshlánaithe, scriosann pasfhocal dearmadta do shainroghanna, do shonraí íocaíochta agus cóid do chairde.
help-archive-delete-q = Conas a chartlannaím nó a scriosaim tionscadal?
help-archive-delete-a = Ó scáileán an tionscadail, oscail an roghchlár agus roghnaigh
help-archive-delete-b = chun é a cheilt agus é a choinneáil. Scriostar tionscadal go deo nuair a fhágann a bhall deireanach é.
help-delete-account-q = Conas a scriosaim mo chuntas?
help-delete-account-a = Oscail Socruithe agus úsáid “Scrios mo chuntas”. Tá sé láithreach agus ní féidir é a chealú.
help-contact = Ceist eile? Scríobh chugainn ag

# Receipt scanning (mobile only)
expense-scan = Scan admháil
scan-in-progress = An admháil á léamh…
scan-error-capture = Níorbh fhéidir an grianghraf sin a thógáil. Bain triail eile as, nó cuir isteach an costas de láimh.
scan-error-unreadable = Faic inléite ar an admháil sin. Cuir isteach an costas de láimh.
scan-check-amount = Seiceáil an t-iomlán - ní raibh sé priontáilte go soiléir.
scan-take-photo = Tóg grianghraf
scan-choose-photo = Roghnaigh grianghraf
expense-converted-from = Íoctha { $amount } { $from } · 1 { $from } = { $rate } { $to }
project-currency = Airgeadra
project-currency-locked = Socraítear an t-airgeadra nuair a chruthaítear an tionscadal.
currency-search = Cuardaigh airgeadra

update-required-title = Nuashonrú ag teastáil
update-required-body = Tá an leagan seo de Counted róshean chun labhairt leis an bhfreastalaí. Nuashonraigh é chun leanúint ar aghaidh ag úsáid na haipe.
update-required-button = Nuashonraigh

notifications-label = Fógraí
notifications-title = Fógraí
notifications-empty = Faic nua
notifications-reminder = Tá { $amount } agat le híoc in { $project }

friends-title = Cairde
friends-signedout-title = Tabhair cuireadh do do chairde gan nasc
friends-add-title = Cuir cara leis
friends-add-from-project = Cuir leis mar chara
friends-status-friend = Cairde
friends-status-sent = Seolta
friends-request-sent = Iarraidh seolta
friends-no-account-key = Logáil isteach arís chun do chairde a bhainistiú ar an ngléas seo.
friends-incoming-title = Iarratais
friends-accept = Glac leis
friends-decline = Diúltaigh
friends-list-title = Mo chairde
friends-remove = Bain
friends-remove-confirm-title = Bain cara
friends-remove-confirm-message = Ní bheidh { $email } i measc do chairde a thuilleadh, ná tusa i measc a chairde siúd. Is féidir le ceachtar agaibh iarratas nua a sheoladh níos déanaí.
friends-no-key = Níl sé réidh fós
friends-key-mismatch = Sheol an freastalaí eochair phoiblí do do chuntas nach dtagann le d'eochair phríobháideach. Tá do chód sábháilteachta i bhfolach agus tá cuirí múchta ar an ngléas seo: b'fhéidir go bhfuil duine éigin ag cur isteach ar an bhfreastalaí.
keypair-mismatch = Ní thagann na heochracha a sheol an freastalaí do do chuntas leis na cinn ar an ngléas seo. Tá cuirí agus athruithe eochrach múchta anseo go dtí go dtagann siad: b'fhéidir go bhfuil duine ag cur isteach ar an bhfreastalaí.
friends-outgoing-title = Seolta
friends-notify = Cuir in iúl le teachtaireacht
friends-notify-message = Táim ag aistriú go Counted dár gcostais roinnte. Clárú saor in aisce ar https://counted.fr leis an seoladh { $email }: tá m'iarratas cairdis ag fanacht ansin.
friends-notify-copied = Teachtaireacht cóipeáilte
friends-notify-copy-failed = Níorbh fhéidir an teachtaireacht a chóipeáil
guests-hint-later = Ar ball
invite-friends-title = Tabhair cuireadh do chairde
invite-friends-hint = Criptítear eochair an tionscadail do gach cara ar an ngléas seo. Ní fheiceann an freastalaí choíche í.
invite-friends-empty = Gan cairde le cuireadh a thabhairt dóibh fós.
invite-friends-button = Tabhair cuireadh
invite-sent = { $count ->
    [one] Cuireadh seolta
    [two] { $count } chuireadh seolta
    [few] { $count } chuireadh seolta
    [many] { $count } gcuireadh seolta
   *[other] { $count } cuireadh seolta
}
invitation-badge = Cuireadh
invitation-to = Glac páirt i “{ $name }”
invitation-to-unnamed = Glac páirt i dtionscadal
invitation-unreadable = Ní féidir an cuireadh seo a oscailt ar an ngléas seo
invitation-from = Ó { $email }
invitation-accept = Glac páirt
invitation-decline = Diúltaigh

# Participants in the create and edit modals, and the "who are you?" picker - see
# docs/plans/friends.md §11.
participants-you-badge = Tusa
participants-others = Rannpháirtithe eile
participants-removed = Bainte
participant-restore = Athchóirigh
participants-duplicate = Tá “{ $name }” ar an liosta cheana.
participants-input-label = Cuir cara leis nó clóscríobh ainm
participants-input-placeholder = Cara nó ainm ar bith
participants-suggest-friend = Cara · glacfaidh páirt mar “{ $name }”, gheobhaidh cuireadh
participants-suggest-not-ready = Cara · níl sé réidh fós
participants-suggest-guest = Cuir “{ $text }” leis
participants-suggest-guest-sub = Aoi
participants-friends = Do chairde
participants-all-friends = Gach cara
participants-invite-badge = Tabhair cuireadh
participants-guest-badge = Aoi
participants-rename = Athainmnigh { $name }
participants-remove = Bain { $name }
participants-rename-label = Ainm nua
participants-rename-save = Sábháil an t-ainm
participants-rename-hint = An t-ainm a fheiceann gach duine sa tionscadal seo. Téann an cuireadh fós chuig { $email }.
participants-invited-badge = Cuireadh tugtha
participants-invited-sub = { $email } · níor glacadh leis fós
participants-invited-pending = Níor glacadh leis an gcuireadh fós
participants-unlinked = Níl sé nasctha le cuntas
add-project-create-invite = Cruthaigh agus tabhair cuireadh do { $count }
edit-project-save-invite = Sábháil agus tabhair cuireadh do { $count }
edit-project-you-are = Sa tionscadal seo is tusa { $name }
edit-project-no-identity = Níor roghnaigh tú fós cé thú féin
edit-project-switch = Athraigh
edit-project-choose = Roghnaigh
invite-failed = Níorbh fhéidir na cuirí seo a sheoladh: { $emails }
invite-waiting = Caithfidh na cairde seo Counted a oscailt uair amháin sular féidir cuireadh a thabhairt dóibh: { $emails }
key-offer-title = Oscail { $name }?
key-offer-body = Fuair tú rochtain nua ar an tionscadal seo. Glac leis má thagann sé ó dhuine a bhfuil aithne agat air.
key-offer-use = Oscail
invite-again = Tabhair cuireadh arís
friend-picker-title = Cuir cairde leis
user-selection-invited-hint = Thug { $email } cuireadh duit chuig “{ $project }”.
user-selection-suggested = Molta
user-selection-suggested-sub = Chuir { $email } leis thú faoin ainm seo
user-selection-confirm-as = Is mise { $name }
user-selection-missing = Níl d'ainm anseo? Iarr ar rannpháirtí thú a chur leis i socruithe an tionscadail.

## Costais athfhillteacha

repeat-label = Athdhéan
repeat-none = Ní athdhéantar
repeat-weekly = Gach seachtain
repeat-biweekly = Gach 2 sheachtain
repeat-monthly = Gach mí
repeat-quarterly = Gach 3 mhí
repeat-yearly = Gach bliain
repeat-every-weeks = Gach { $count } seachtain
repeat-every-months = Gach { $count } mí
repeat-every-years = Gach { $count } bliain
repeat-custom = Saincheaptha…
repeat-every = Gach
repeat-unit-weeks = seachtain
repeat-unit-months = mí
repeat-unit-years = bliain
repeat-on-weekday = lá: { $weekday }
repeat-on-day = ar lá { $day } den mhí
repeat-on-day-month = ar { $day } { $month }
repeat-month-end = I míonna níos giorra, titeann sé ar an lá deireanach.
repeat-ends = Críochnaíonn
repeat-ends-never = Riamh
repeat-ends-on = Ar dháta
repeat-ends-after = Tar éis
repeat-fewer = Níos lú
repeat-more = Níos mó
repeat-last-on = an ceann deireanach ar { $date }
repeat-variable = Athraíonn an tsuim gach uair
repeat-variable-hint = Cuirtear gach ceann leis leis an tsuim dheireanach agus marcáiltear “le deimhniú” é.
repeat-done = Déanta
repeat-no-end = Gan deireadh
repeat-until = Go dtí { $date }
repeat-occurrences = Líon uaireanta: { $count }
repeat-offline = Tá nasc ag teastáil. Is féidir an costas féin a chur leis mar sin féin.
repeat-foreign = Athdhéantar mar { $amount } { $currency }, arna thiontú uair amháin ag ráta an lae inniu. Tabharfar rabhadh duit má athraíonn an ráta níos mó ná 5 %.
repeat-backfill = Tosaíonn san am atá thart. Costais curtha leis anois: { $count }.
add-and-repeat = Cuir leis agus athdhéan
weekday-1 = Dé Luain
weekday-2 = Dé Máirt
weekday-3 = Dé Céadaoin
weekday-4 = Déardaoin
weekday-5 = Dé hAoine
weekday-6 = Dé Sathairn
weekday-7 = Dé Domhnaigh
recurring-title = Costais athfhillteacha
recurring-strip = Costais athfhillteacha: { $count }
recurring-next = An chéad cheann eile: { $name }, { $date }
recurring-to-confirm = Le deimhniú: { $count }
recurring-per-month = In aghaidh na míosa, thart ar
recurring-your-share = Do sciar
recurring-active = Gníomhach
recurring-paused = Ar sos
recurring-finished = Críochnaithe
recurring-paid-by = íoctha ag { $name }
recurring-next-on = An chéad cheann eile ar { $date }
recurring-progress = { $done } as { $total }
recurring-rate-badge = D’athraigh an ráta { $percent } %
recurring-empty = Níl aon rud á athdhéanamh fós. Roghnaigh “Athdhéan” nuair a chuireann tú costas leis: cíos, síntiúis, billí.
recurring-next-ones = Na cinn eile
recurring-added-so-far = Curtha leis go dtí seo
recurring-set-up-by = Cruthaithe ag
recurring-pause = Cuir ar sos
recurring-resume = Lean ar aghaidh
recurring-stop = Stop an t-athdhéanamh
recurring-stop-title = Stop “{ $name }”?
recurring-stop-message = Ní athdhéanfar é a thuilleadh. Fanann na costais atá curtha leis cheana.
recurring-resume-title = Lean ar aghaidh le “{ $name }”?
recurring-resume-message = An chéad cheann eile ar { $date }. Ní chuirtear leis na dátaí a cailleadh le linn an tsosa.
recurring-edit-title = Cuir costas athfhillteach in eagar
recurring-edit-banner = Tá feidhm ag na hathruithe ó { $date }. Fanann na costais atá curtha leis cheana mar atá siad.
recurring-next-on-label = An chéad cheann eile ar
recurring-next-too-early = Caithfidh an chéad dáta eile a bheith i ndiaidh an chostais dheireanaigh a cuireadh leis.
recurring-use-stop = Chun é a chríochnú, úsáid “Stop an t-athdhéanamh” ar an gcostas athfhillteach.
recurring-drift = D’athraigh ráta { $currency } { $percent } % ó cruthaíodh é. Cuirtear gach ceann leis fós mar { $amount } { $project_currency } (1 { $currency } = { $rate }). Ag ráta an lae inniu bheadh sé { $today_amount } { $project_currency }.
recurring-use-rate = Úsáid ráta an lae inniu
recurring-keep = Coinnigh { $amount } { $currency }
recurring-added = Costais athfhillteacha curtha leis: { $count }
recurring-blocks-removal = Ní féidir { $name } a bhaint fós: cuid de { $rules }. Bain { $name } astu nó stop iad, ansin sábháil arís.
history-recurring-added = Curtha leis go huathoibríoch: { $name } ({ $date })
history-recurring-created = Costas athfhillteach socraithe: { $name }
history-recurring-edited = Costas athfhillteach curtha in eagar: { $name }
history-recurring-paused = Costas athfhillteach curtha ar sos: { $name }
history-recurring-resumed = Costas athfhillteach atosaithe: { $name }
history-recurring-stopped = Costas athfhillteach stoptha: { $name }
occurrence-recurring = Costas athfhillteach
occurrence-auto = Curtha leis go huathoibríoch ó chostas athfhillteach.
occurrence-auto-next = Curtha leis go huathoibríoch ó chostas athfhillteach. An chéad cheann eile ar { $date }.
occurrence-auto-stopped = Curtha leis go huathoibríoch ó chostas athfhillteach atá stoptha ó shin.
occurrence-manage = Bainistigh
estimate-badge = Le deimhniú
planned-badge = Pleanáilte
catch-up-add = Cuir leis: { $day }
evening-reminder-offer = Meabhrúchán ag { $time }?
evening-reminder-no = Níor mhaith
evening-reminder-yes = Ba mhaith
evening-reminder-title = Meabhrúchán tráthnóna
evening-reminder-time = Am an mheabhrúcháin
evening-reminder-text = Aon chaiteachas inniu?
category-parts-title = Roinnt catagóirí
category-parts-single = Ceann amháin
category-parts-add = Catagóir
category-parts-too-much = Is ionann suim na gcatagóirí agus an tsuim iomlán nó níos mó.
category-parts-row = { $category } · { $count } chatagóir
wallets-title = Cártaí agus cuntais
wallets-unspecified = Gan sonrú
wallets-groups = Grúpaí
wallets-error-too-many = Ocht gcinn ar a mhéad: cartlannaigh ceann ar dtús.
wallet-sheet-title = Cárta nó cuntas
wallet-deferred = Dochar iarchurtha
wallet-debit-day = Bainfear ar lá
wallet-debit-on = Le baint ar { $day } { $month }
wallet-paid-with = Íoctha le
wallet-archive = Cartlannaigh
wallets-offline = Ní féidir cártaí agus cuntais a bhainistiú ach ar líne. Athcheangail agus bain triail eile as.
wallets-error-name = Tabhair ainm dó.
wallets-error-missing = Athraíodh é seo idir an dá linn. Dún agus bain triail eile as.
history-wallet-added = Cárta nó cuntas curtha leis: { $name }
history-wallet-edited = Cárta nó cuntas curtha in eagar: { $name }
history-wallet-archived = Cárta nó cuntas cartlannaithe: { $name }
expense-pending = Ar feitheamh
estimate-title = Suim le deimhniú.
estimate-body = Curtha leis leis an tsuim roimhe seo. Cuir isteach an fíorshuim nuair a bheidh sí agat.
estimate-confirm = Deimhnigh an tsuim
apply-to = Cuir i bhfeidhm ar
apply-this-only = An costas seo amháin
apply-and-next = An ceann seo agus na cinn eile
apply-and-next-hint = Athraíonn an costas athfhillteach ó { $date }
apply-rule-failed = Sábháladh an costas, ach níor athraíodh an costas athfhillteach.
occurrence-delete-message = Scriosfar “{ $name }” ó { $date } go buan. Leanann an t-athdhéanamh ar aghaidh agus ní thiocfaidh an dáta seo ar ais.
occurrence-delete-one = Scrios an ceann seo amháin
occurrence-delete-stop = Scrios agus stop an t-athdhéanamh
error-recurring-clock = Tá clog an ghléis seo chun tosaigh. Seiceáil an dáta agus an t-am.
error-recurring-not-found = Níl an costas athfhillteach seo ann a thuilleadh.
error-recurring-stale = D’athraigh duine éigin an costas athfhillteach seo idir an dá linn. Athlódáladh é: seiceáil é agus sábháil arís.
error-too-many-recurring = Tá 50 costas athfhillteach sa tionscadal seo cheana. Stop ceann nach bhfuil uait a thuilleadh chun ceann nua a chur leis.
error-user-in-recurring = Tá an rannpháirtí seo i gcostas athfhillteach. Bain as é ar dtús nó stop an costas.

home-owed-to-you = Atá ag dul duit
home-you-owe = Atá ort
home-details-show = Taispeáin sonraí
home-details-hide = Folaigh sonraí
home-all-settled = Tá gach rud socraithe
home-pay = Íoc
home-remind = Meabhraigh
home-remind-message = Meabhrúchán beag: tá aisíocaíochtaí fós le socrú in { $project }.
home-remind-sent = Meabhrúchán seolta
home-row-owed = ag dul duit
home-row-owe = ort
home-row-settled = Socraithe
home-row-quits = Tá tú réidh
home-row-pending =
    { $count ->
        [one] { $count } aisíocaíocht ar feitheamh
        [two] { $count } aisíocaíocht ar feitheamh
        [few] { $count } aisíocaíocht ar feitheamh
        [many] { $count } aisíocaíocht ar feitheamh
       *[other] { $count } aisíocaíocht ar feitheamh
    }
home-totals-partial = Gan tionscadail gan ráta malairte
error-account-key-changed = Athraíodh eochair do chuntais ar ghléas eile. Sínigh isteach arís chun leanúint ar aghaidh.
settings-security = Slándáil
settings-change-password-hint = Fanann do thionscadail agus do shonraí mar atá siad. Sínítear amach do ghléasanna eile.
change-password-title = Athraigh do phasfhocal
change-password-current = Pasfhocal reatha
change-password-new = Pasfhocal nua
change-password-confirm = Deimhnigh an pasfhocal nua
change-password-mismatch = Ní hionann an dá phasfhocal nua.
change-password-submit = Athraigh an pasfhocal
change-password-submitting = Á athrú…
change-password-done = Athraíodh an pasfhocal. Síníodh amach do ghléasanna eile.
error-rotation-incomplete = D’athraigh do chuntas idir an dá linn. Bain triail eile as.
error-key-lifecycle-unavailable = Níl sé ar fáil fós: ar dtús teastaíonn an leagan is déanaí den aip ó gach duine.
compromised-title = Athraigh pasfhocal agus eochracha
compromised-body = Cuirtear pasfhocal agus eochracha nua ar do chuntas, agus sínítear amach gach gléas eile. Feicfidh do chairde go n-athraíonn do chód slándála: cuir i gcomparáid arís é.
compromised-switch = B’fhéidir gur sceitheadh mo phasfhocal
compromised-switch-hint = Athraíonn sé eochracha do chuntais freisin.
compromised-recovery-note = Gheobhaidh tú eochair athshlánaithe nua.
compromised-submit = Athraigh pasfhocal agus eochracha
compromised-done = Tá pasfhocal agus eochracha an chuntais athraithe. Iarr ar do chairde do chód slándála nua a chur i gcomparáid.
friends-code-matches = Tá an cód mar an gcéanna
friends-code-trusted = Cód deimhnithe.
settings-recovery-key = Eochair athshlánaithe
settings-recovery-key-pending = Cuirfear eochair nua ina háit ar { $when }. Nárbh tú a bhí ann? Cealaigh í le d’eochair reatha.
settings-recovery-key-pending-new = Beidh d’eochair nua i bhfeidhm ar { $when }.
recovery-key-cancel-replacement = Cealaigh an eochair nua
recovery-key-title = D’eochair athshlánaithe
recovery-key-body = Scríobh síos í nó sábháil áit nach féidir le duine ar bith eile teacht uirthi. Ní féidir le Counted í a thaispeáint arís ná í a fháil ar ais duit.
recovery-key-copy = Cóipeáil
recovery-key-copied = Cóipeáilte
recovery-key-save = Sábháil mar chomhad
recovery-key-print = Priontáil
recovery-key-next = Ar aghaidh
recovery-key-confirm-last = Chun a sheiceáil gur chóipeáil tú an eochair i gceart, clóscríobh a 4 charachtar deiridh.
recovery-key-confirm-mismatch = Ní hionann na carachtair. Seiceáil iad agus bain triail eile as.
recovery-key-password-body = Cuir isteach do phasfhocal chun an eochair a shábháil ar do chuntas.
recovery-key-submit = Sábháil an eochair
recovery-key-done = Sábháladh an eochair athshlánaithe.
recovery-key-replacement-done = Sábháladh an eochair nua. Cuirfear in áit na heochrach reatha í i gceann 72 uair; go dtí sin oibríonn an eochair reatha fós.
recovery-key-field = Eochair athshlánaithe
recovery-key-file-intro = Eochair athshlánaithe Counted
recovery-key-cancel-done = Cealaíodh an eochair nua.
recovery-check-body = Clóscríobh nó greamaigh d’eochair athshlánaithe uair amháin.
recovery-check-open-file = Oscail comhad
recovery-check-done = Déanta
compromised-new-key = Sábháil d’eochair athshlánaithe nua anois: tagann sí in áit na seaneochrach.
pending-reset-title = Iarradh athshocrú
pending-reset-body = Tiocfaidh sé i bhfeidhm ar { $when }. Nárbh tú a bhí ann? Cealaigh é le do phasfhocal.
pending-reset-cancel = Cealaigh an t-athshocrú
pending-reset-cancelled = Cealaíodh an t-athshocrú.
undelivered-notice-title = Níor seoladh an ríomhphost slándála
undelivered-password-changed = Athraíodh do phasfhocal
undelivered-recovery-key-set = Cruthaíodh eochair athshlánaithe
undelivered-recovery-key-replacement = Iarradh eochair athshlánaithe nua
undelivered-reset-requested = Iarradh athshocrú cuntais
undelivered-reset-cancelled = Cealaíodh an t-athshocrú
undelivered-account-recovered = Athshlánaíodh an cuntas
undelivered-reset-undone = Tá an cuntas mar a bhí
undelivered-account-disabled = Cuntas díchumasaithe
login-forgot = Pasfhocal dearmadta?
forgot-title = Pasfhocal dearmadta
forgot-body = Cuir isteach do ríomhphost. Má tá cuntas aige, seolfaimid nasc chun pasfhocal nua a roghnú.
forgot-submit = Seol an nasc
forgot-sent = Má tá cuntas ag an seoladh seo, tá nasc ar an mbealach. Rachaidh sé in éag i gceann 24 uair.
reset-title = Faigh do chuntas ar ais
reset-with-key-body = Cuir isteach d’eochair athshlánaithe agus pasfhocal nua: tagann gach rud ar ais mar a bhí.
reset-submit-key = Athshlánaigh mo chuntas
reset-no-key = Níl m’eochair athshlánaithe agam
reset-without-key-title = Athshocraigh gan an eochair athshlánaithe
reset-without-key-body = Tosóidh do chuntas as an nua le pasfhocal nua i gceann 72 uair. Tagann do thionscadail ar ais ó do ghléasanna agus ó naisc chomhroinnte; ní thagann do roghanna, do shonraí íocaíochta ná cóid do chairde. Go dtí sin oibríonn do phasfhocal reatha agus is féidir leis an t-athshocrú a chealú.
reset-name = D’ainm
reset-submit-request = Athshocraigh mo chuntas
reset-requested = Déanta. Oibreoidh do phasfhocal nua ó { $when }. Go dtí sin oibríonn do phasfhocal reatha agus is féidir leis é a chealú.
reset-pending-already = Tá athshocrú ar feitheamh cheana go dtí { $when }. Tosaíonn iarratas nua na 72 uair arís.
recovered-done = Tá do chuntas ar ais. Síníodh amach do ghléasanna eile.
session-ended = Tá tú logáilte amach. Logáil isteach arís: tá do thionscadail anseo fós.
login-reset-undoable = Cuireadh athshocrú in áit an phasfhocail seo le 30 lá anuas. Murar iarr tú é, cealaigh é: tagann do chuntas ar ais mar a bhí.
login-undo-reset = Cealaigh an t-athshocrú
reset-undone = Cealaíodh an t-athshocrú. Tá do chuntas mar a bhí.
error-reset-pending = Oibreoidh an pasfhocal nua seo nuair a thiocfaidh an t-athshocrú i bhfeidhm, 72 uair tar éis an iarratais.
error-reset-blocks-key-change = Tá athshocrú ar feitheamh don chuntas seo. Oibreoidh an t-athrú seo arís nuair a thiocfaidh sé i bhfeidhm nó nuair a chealófar é.
error-account-disabled = Scriosadh an cuntas seo go gairid tar éis athshocraithe agus tá sé ag fanacht le léirscriosadh. Is féidir leis an seanphasfhocal an t-athshocrú a chealú fós.
error-deletion-held = Tá athshocrú nó athrú eochrach ar feitheamh. Chun scriosadh anois, cuir isteach an eochair athshlánaithe a bhí agat roimhe.
error-recovery-key-invalid = Ní osclaíonn an eochair athshlánaithe seo an cuntas seo.
error-recovery-key-held = Níl an eochair nua seo gníomhach fós.
error-project-key-required = Teastaíonn a eochair ón tionscadal seo. Oscail arís é óna nasc comhroinnte.
names-or = { $first } nó { $last }
participants-admin-badge = Riarthóir
edit-project-succession = Má fhágann an riarthóir deireanach an tionscadal, déantar riarthóir den bhall le cuntas is faide sa tionscadal.
member-sheet-account = Ball le cuntas
member-actions = Gníomhartha: { $name }
member-make-admin = Tabhair ról an riarthóra
member-make-admin-hint = Is féidir eochair an tionscadail a athrú agus duine a bhaint ansin.
member-made-admin = Tá ról an riarthóra ag { $name } anois.
group-security = Slándáil an tionscadail
group-security-admin = Slándáil an tionscadail · tá ról an riarthóra agat
group-rotate = Athraigh eochair an tionscadail
group-rotate-hint = Má sceitheadh nasc an tionscadail: caillfidh lucht an tseannaisc rochtain ar an tionscadal.
group-remove = Bain duine den tionscadal
group-remove-hint = Baineann sé an rochtain agus athraíonn sé an eochair ag an am céanna.
group-admins-only = Do riarthóirí amháin.
group-admins-only-account = Do riarthóirí amháin, a bhfuil cuntas acu.
group-ask-admin = Iarr ar { $names }, riarthóir an tionscadail.
group-ask-admins = Iarr ar { $names }, riarthóirí an tionscadail.
group-ask-an-admin = Iarr ar dhuine de riarthóirí an tionscadail.
group-with-account = Le cuntas
group-free = Saor in aisce
group-sign-in-hint = Is féidir le riarthóir an tionscadail, { $names }, an ról a thabhairt duit ansin.
group-sign-in-hint-any = Is féidir le riarthóir an tionscadail an ról a thabhairt duit ansin.
group-no-admin = Níl riarthóir ag an tionscadal seo, mar sin ní féidir a eochair a athrú.
group-hide = Folaigh duine
group-hide-hint = Folaíonn sé an duine sna liostaí gan an rochtain a bhaint: oibríonn an nasc agus an eochair fós.
group-recreate-hint = Níl riarthóir ag an tionscadal seo. Chun duine a bhaint, cruthaigh tionscadal nua.
group-recreate = Cruthaigh tionscadal nua
group-no-admin-yet = Níl riarthóir ag an tionscadal seo fós.
group-creator-hint = Is tusa amháin atá in ann a bheith i do riarthóir ar an tionscadal seo, trí chuntas a chruthú.
group-creator-elsewhere-hint = Níl ach an duine a chruthaigh an tionscadal in ann a bheith ina riarthóir air, trí chuntas a chruthú. Seachas sin, cruthaigh tionscadal nua chun duine a bhaint.
member-revoke-admin = Bain ról an riarthóra
member-revoke-admin-hint = Ní féidir eochair an tionscadail a athrú ná duine a bhaint a thuilleadh.
member-revoked-admin = Níl ról an riarthóra ag { $name } a thuilleadh.
member-step-down = Éirigh as mar riarthóir
member-step-down-hint = Ní bheidh tú in ann eochair an tionscadail a athrú ná duine a bhaint a thuilleadh.
member-stepped-down = Níl ról an riarthóra agat a thuilleadh.
member-remove = Bain den tionscadal
member-remove-hint = Athraíonn sé eochair an tionscadail: ní bheidh { $name } in ann aon rud nua a léamh.
member-hide = Folaigh sna liostaí
error-user-not-admin = Ní riarthóir é an ball seo.
error-creator-proof-invalid = Níor chruthaigh an gléas seo an tionscadal seo.
error-project-has-admin = Tá riarthóir ag an tionscadal seo cheana.
error-stale-rev = Athraíodh é seo ar ghléas eile idir an dá linn. Bain triail eile as.
error-rev-required = Tá leagan níos nuaí den aip ag teastáil chun an t-athrú seo a shábháil. Nuashonraigh an aip.
participants-reloaded = D’athraigh duine éigin na rannpháirtithe idir an dá linn. Athlódáladh iad: seiceáil iad agus sábháil arís.
participants-reload-unreadable = Ní féidir roinnt rannpháirtithe a léamh ar an ngléas seo, mar sin níor sábháladh na hathruithe ar na rannpháirtithe. Oscail an tionscadal arís.
error-not-project-admin = Ní féidir ach le riarthóirí an tionscadail é seo a dhéanamh.
error-user-not-claimed = Níl cuntas ag an rannpháirtí seo, agus ní féidir ach le cuntas a bheith ina riarthóir.
error-project-key-rotated = Athraíodh eochair an tionscadail. Iarr an nasc nua ar bhall.
error-project-rotating = Tá eochair an tionscadail á hathrú. Bain triail eile as i gceann nóiméid.
error-rotation-expired = Thóg an t-athrú eochrach rófhada agus cuireadh ar ceal é. Tosaigh arís.
error-rotation-rows-changed = Athraíodh an tionscadal le linn an athraithe eochrach. Tosaigh arís.
project-rotated-title = Níl rochtain agat ar an tionscadal seo a thuilleadh
project-rotated-body = Athraíodh eochair an tionscadail seo. Iarr an nasc nua ar riarthóir an tionscadail.
store-locked-title = Tá na sonraí a shábháil tú faoi ghlas
store-locked-body = Níorbh fhéidir le Counted na sonraí atá sábháilte ar an bhfón seo a oscailt. Díghlasáil do ghuthán, ansin bain triail eile as.
store-lost-title = Chaill an fón seo eochair a chuid sonraí
store-lost-body = Ní féidir le Counted na sonraí atá sábháilte ar an bhfón seo a oscailt a thuilleadh. Athshocraigh é chun tosú as an nua: tagann na tionscadail atá sábháilte i do chuntas ar ais nuair a shíníonn tú isteach.
store-retry = Bain triail eile as
store-reset = Athshocraigh an fón seo
store-reset-warning = Caillfear go deo na tionscadail nach bhfuil sábháilte i gcuntas.
store-reset-confirm = Athshocraigh agus caill iad
store-memory-title = Ní féidir leis an bhfón seo do shonraí a chosaint
store-memory-body = Ní shábhálann Counted aon rud air. Sínigh isteach gach uair a osclaíonn tú an aip agus beidh do thionscadail ann.
set-aside-title = Tionscadail a bhí ar iarraidh aimsithe: { $count }
set-aside-delete-title = Scrios na tionscadail seo?
set-aside-delete-message = Caillfidh an gléas seo go deo iad.
project-rotated-open-link = Oscail nasc
rotation-remove-title = { $name } a bhaint den tionscadal?
rotation-rotate-title = Eochair an tionscadail a athrú?
rotation-remove-body = Nuair a bhaintear ball, cruthaítear eochair nua. Beidh ort an nasc nua a roinnt leis na daoine nach bhfuil cuntas acu.
rotation-rotate-body = Ní bheidh rochtain ar an tionscadal leis an seannasc a thuilleadh. Beidh ort an nasc nua a roinnt leis na daoine nach bhfuil cuntas acu.
rotation-boxed =
    { $count ->
        [0] Ní bhfaighidh aon bhall eile an eochair go huathoibríoch
       *[other] Baill a gheobhaidh an eochair go huathoibríoch: { $count }
    }
rotation-by-link-title = Daoine a mbeidh ort an nasc nua a sheoladh chucu
rotation-by-link-hint = Níl cuntas ag na daoine seo. Seolfaidh tú an nasc chucu díreach ina dhiaidh sin.
rotation-names-and = { $first } agus { $last }
rotation-names-and-others = { $names } agus { $count } eile
rotation-confirm-remove = Bain agus athraigh an eochair
rotation-confirm-rotate = Athraigh an eochair
claims-reset = Athshocraigh cé hé cé
claims-reset-title = Athshocraigh cé hé cé?
claims-reset-body = Deimhníonn gach ball a rannpháirtí arís.
claims-reset-first = Athshocraigh cé hé cé ar dtús
claims-unsynced = Ag fanacht le sioncrónú
claims-readable = Is féidir cé hé cé a léamh arís
rotation-sealed =
    { $count ->
       *[other] Míreanna criptithe arís: { $shown }
    }
rotation-done-title = Tá an eochair nua i bhfeidhm
rotation-done-removed = Níl { $name } páirteach sa tionscadal a thuilleadh.
rotation-done-rotated = Athraíodh eochair an tionscadail.
rotation-done-boxed =
    { $count ->
        [0] Ní bhfuair aon bhall eile an eochair go huathoibríoch.
       *[other] Baill a fuair an eochair go huathoibríoch: { $count }.
    }
rotation-new-link =
    { $count ->
        [0] Nasc nua an tionscadail
       *[other] Nasc nua le seoladh · daoine gan chuntas: { $count }
    }
rotation-link-renewed = Athnuadh an nasc.
security-securing = Á dhaingniú…
login-securing-finish = Críochnaigh é ar an ngléas a d’úsáid tú.
login-securing-recovery = Úsáid eochair athshlánaithe
login-securing-reset = Athshocraigh an pasfhocal
security-recovery-check = Le seiceáil
fault-title = Fadhb freastalaí
fault-waiting = Ag fanacht
fault-ask-link = Iarr nasc
fault-replace-keys = Athraigh eochracha
fault-ask-message = An féidir leat an nasc chuig “{ $name }” a sheoladh chugam arís?
fault-to-redo = Le déanamh arís
fault-redo-remove = Bain { $name }
manifest-key-change = Eochair á hathrú
manifest-member-check = Ag fanacht le ball
history-key-changed = Athraíodh eochair an tionscadail
history-member-removed = Níl { $name } páirteach sa tionscadal a thuilleadh
history-claim-converted = Nasc le cuntas nuashonraithe: { $name }
project-rotated-row-hint = Athraíodh an eochair. Iarr an nasc nua.

## Settings and Friends redesign (docs/plans/friends-settings-redesign.md)
settings-group-sharing = Comhroinnt
settings-group-help = Cabhair agus eolas
settings-recovery-key-created = Cruthaithe
settings-recovery-key-missing = Le cruthú
settings-recovery-key-replacing = Athsholáthar ar feitheamh
settings-password = Pasfhocal
settings-recovery-key-footnote = Gan eochair athshlánaithe, scriosann pasfhocal dearmadta do shainroghanna, do shonraí íocaíochta agus cóid do chairde.
erase-device-row = Glan an gléas seo
erase-device-row-hint = Logálann sé amach thú agus scriosann sé na sonraí a shábháiltear ar an ngléas seo.
account-delete-hint = Láithreach agus buan.
settings-open-source = Foinse oscailte, AGPL-3.0
settings-upsell-short = Gan chuntas, fanann do thionscadail ar an ngléas seo. Le cuntas, leanann siad thú i ngach áit, criptithe.
settings-locked-group = Le cuntas
settings-locked-payment-short = Feiceann an dream a bhfuil airgead acu ort é
payment-methods-title = Modhanna íocaíochta
payment-methods-row-hint = Comhroinnte le do chairde
payment-methods-intro = Comhroinnte le do chairde. Criptithe le do chuntas.
payment-methods-footnote = Comhroinntear modh íocaíochta (20 ar a mhéad) le baill do thionscadal sa chluaisín Socraigh suas.
payment-method-shared-pill = Comhroinnte
payment-method-share-groups = Comhroinn i do ghrúpaí
payment-method-label-optional = Ainm (roghnach)
payment-method-delete-confirm-title = An modh íocaíochta seo a scriosadh?
payment-method-delete-confirm-message = Ní thaispeánfar { $name } i do thionscadail a thuilleadh.
payment-methods-empty-title = Gan modh íocaíochta
payment-methods-empty-body = Cuir d'IBAN nó d'aip íocaíochta leis: feicfidh an dream a bhfuil airgead acu ort é.
payment-method-masked = { $kind } dar críoch { $last }
friends-to-check = Le seiceáil
friends-code-changed-row = D'athraigh a chód
friends-own-code = Do chód sábháilteachta
friends-own-code-hint = Feiceann do chairde an cód seo nuair a osclaíonn siad do leathanach. Má tá sé mar an gcéanna ar a ngléas siúd, is duitse go deimhin atá siad ag tabhairt cuiridh.
friends-received = Faighte
friends-received-on = Faighte ar { $date }
friends-pending = Ar feitheamh
friends-from-project = Ó thionscadal
friends-accept-label = Glac le hiarraidh { $email }
friends-decline-label = Diúltaigh d'iarraidh { $email }
friends-send = Seol
friends-sent-hint = Gan chuntas fós? Cuir in iúl dó é: tugann an teachtaireacht cuireadh dó clárú leis an seoladh seo.
friends-add-shares = Feicfidh an duine seo d’ainm agus do sheoladh: { $name }, { $email }
friends-shared-projects = Tionscadail i gcoiteann
friends-shared-count = { $count ->
    [one] { $count } tionscadal i gcoiteann
    [two] { $count } thionscadal i gcoiteann
    [few] { $count } thionscadal i gcoiteann
    [many] { $count } dtionscadal i gcoiteann
   *[other] { $count } tionscadal i gcoiteann
}
friends-shared-all = Féach gach ceann
friends-name-pending = Gan ainm fós
settings-name-title = D’ainm
name-shared-hint = Feiceann do chairde an t-ainm seo
name-not-shown = Ní féidir an t-ainm seo a thaispeáint. Athraigh é.
friends-mail-checkbox = Seol cuireadh trí ríomhphost freisin
friends-mail-helper = Níl an ríomhphost criptithe ó cheann go ceann agus láimhseálfaidh ár soláthraí é. Beidh do sheoladh le feiceáil sa ríomhphost a sheoltar.
friends-mail-learn-more = Tuilleadh eolais
friends-sent-mail-hint = Seolann Counted ríomhphost chuig an seoladh seo, mura bhfuair sé cuireadh le déanaí nó mura ndearnadh é a dhíliostáil.
friends-sent-private-hint = Níor fhág aon rud an criptiú.
friends-add-another = Cuir duine eile leis
unsubscribe-title = Ríomhphoist chuiridh
unsubscribe-body = Gach ríomhphost cuiridh ó Counted chuig an seoladh seo a stopadh? Is féidir le do chairde cuireadh a thabhairt duit san aip fós.
unsubscribe-kept = Chun an rogha seo a urramú, coinníonn Counted méarlorg den seoladh, ní an seoladh féin riamh.
unsubscribe-confirm = Ná seol cuirí chugam riamh trí ríomhphost
unsubscribe-done = Déanta. Ní sheolfaidh Counted ríomhphoist chuiridh chuig an seoladh seo arís.
friends-their-code = A chód sábháilteachta
friends-code-compare-hint = Léigh le chéile é. Caithfidh sé an cód céanna a fheiceáil ag barr a leathanaigh Cairde.
friends-no-key-hint = Níl sé réidh fós: cruthaítear a eochair an chéad uair eile a osclaíonn sé Counted. Go dtí sin, ní féidir leat cuireadh a thabhairt dó.
friends-remove-row = Bain de mo chairde
friends-new-code = Cód nua
friends-key-changed-hint-short = Seiceáil an cód seo le chéile, taobh amuigh den aip seo. Go dtí sin, tá cuirí leis bactha.
friends-kem-changed-title = Cuireadh eochair eile in áit a eochrach
friends-kem-changed-body = D'athraigh an chuid iarchandamach dá eochair, ach níor athraigh a chód. Athraíonn daingniú cuntais an dá rud, mar sin d'fhéadfadh gur chuir duine éigin eochair eile ina háit. Fanann cuirí leis bactha.
friends-kem-changed-hint = Is féidir leat é a bhaint, ansin iarraidh nua a sheoladh: greamófar a eochair arís.
friends-key-unsigned-body = Ní mheaitseálann a eochracha a chód. Fanann cuirí leis bactha.
friends-compare-again = Cuir i gcomparáid arís
friends-verified = Fíoraithe
friends-verified-hint = Iarrfaidh aon athrú eochrach ort comparáid a dhéanamh arís.
friends-qr = Cód QR
friends-qr-scan = Scan a chód QR
friends-qr-match = Tá na cóid ag teacht
friends-qr-mark = Marcáil mar fhíoraithe
friends-qr-mismatch = Cóid éagsúla
friends-qr-none = Níor aimsíodh cód
friends-pending-sheet = Iarraidh seolta, ar feitheamh.
friends-withdraw-row = Cealaigh an iarraidh
friends-empty-title = Gan cairde fós
friends-empty-body = Cuir duine leis trí ríomhphost, ansin tabhair cuireadh dó chuig tionscadal gan nasc a chomhroinnt.
friends-requests-empty-title = Gan iarratais
friends-requests-empty-body = Taispeántar anseo na hiarratais a fhaigheann agus a sheolann tú.
friends-code-hidden = Tá do chód i bhfolach.
friends-code-hidden-body = Ní mheaitseálann eochair a seoladh do do chuntas an gléas seo. Tá cuirí múchta anseo.

### Link preview

share-preview-title = Ár gcostais ar Counted
share-preview-description = Oscail an nasc chun na costais a fheiceáil agus cé mhéad atá dlite ag gach duine. Gan chuntas, criptithe ar do ghléas.

### Currency names

currency-EUR = Euro
currency-AED = Dirham Aontas na nÉimíríochtaí Arabacha
currency-AFN = Afghani na hAfganastáine
currency-ALL = Lek na hAlbáine
currency-AMD = Dram na hAirméine
currency-AOA = Kwanza Angóla
currency-ARS = Peso na hAirgintíne
currency-AUD = Dollar na hAstráile
currency-AWG = Flóirín Arúba
currency-AZN = Manat na hAsarbaiseáine
currency-BAM = Marg Inmhalartaithe na Boisnia-Heirseagaivéine
currency-BBD = Dollar Bharbadós
currency-BDT = Taka na Banglaidéise
currency-BHD = Dinar Bhairéin
currency-BIF = Franc na Burúine
currency-BMD = Dollar Bheirmiúda
currency-BND = Dollar Bhrúiné
currency-BOB = Boliviano
currency-BRL = Real na Brasaíle
currency-BSD = Dollar na mBahámaí
currency-BTN = Ngultrum na Bútáine
currency-BWP = Pula na Botsuáine
currency-BYN = Rúbal na Bealarúise
currency-BZD = Dollar na Beilíse
currency-CAD = Dollar Cheanada
currency-CDF = Franc an Chongó
currency-CHF = Franc na hEilvéise
currency-CLP = Peso na Sile
currency-CNY = Yuan na Síne
currency-COP = Peso na Colóime
currency-CRC = Colón Chósta Ríce
currency-CUP = Peso Chúba
currency-CVE = Escudo Rinn Verde
currency-CZK = Koruna Phoblacht na Seice
currency-DJF = Franc Djibouti
currency-DKK = Coróin na Danmhairge
currency-DOP = Peso na Poblachta Doiminicí
currency-DZD = Dinar na hAilgéire
currency-EGP = Punt na hÉigipte
currency-ERN = Nakfa na hEiritré
currency-ETB = Birr na hAetóipe
currency-FJD = Dollar Fhidsí
currency-FKP = Punt Oileáin Fháclainne
currency-GBP = Punt Steirling
currency-GEL = Lari na Seoirsia
currency-GHS = Cedi Ghána
currency-GIP = Punt Ghiobráltar
currency-GMD = Dalasi na Gaimbia
currency-GNF = Franc na Guine
currency-GTQ = Quetzal Ghuatamala
currency-GYD = Dollar na Guáine
currency-HKD = Dollar Hong Cong
currency-HNL = Lempira Hondúras
currency-HTG = Gourde Háítí
currency-HUF = Forint na hUngáire
currency-IDR = Rupiah na hIndinéise
currency-ILS = Seiceal Nua Iosrael
currency-INR = Rúipí na hIndia
currency-IQD = Dinar na hIaráice
currency-IRR = Rial na hIaráine
currency-ISK = Króna na hÍoslainne
currency-JMD = Dollar na hIamáice
currency-JOD = Dinar na hIordáine
currency-JPY = Yen na Seapáine
currency-KES = Scilling na Céinia
currency-KGS = Som na Cirgeastáine
currency-KHR = Riel na Cambóide
currency-KMF = Franc Oileáin Chomóra
currency-KPW = Won na Cóiré Thuaidh
currency-KRW = Won na Cóiré Theas
currency-KWD = Dinar Chuáit
currency-KYD = Dollar Oileáin Cayman
currency-KZT = Tenge na Casacstáine
currency-LAK = Kip Laos
currency-LBP = Punt na Liobáine
currency-LKR = Rúipí Shrí Lanca
currency-LRD = Dollar na Libéire
currency-LSL = Loti Leosóta
currency-LYD = Dinar na Libia
currency-MAD = Dirham Mharacó
currency-MDL = Leu na Moldóive
currency-MGA = Ariary Mhadagascar
currency-MKD = Denar na Macadóine
currency-MMK = Kyat Mhaenmar
currency-MNT = Tugrik na Mongóile
currency-MOP = Pataca Mhacao
currency-MRU = Ouguiya na Máratáine
currency-MUR = Rúipí Oileán Mhuirís
currency-MVR = Rufiyaa Oileáin Mhaildíve
currency-MWK = Kwacha na Maláive
currency-MXN = Peso Mheicsiceo
currency-MYR = Ringgit na Malaeisia
currency-MZN = Metical Mhósaimbíc
currency-NAD = Dollar na Namaibe
currency-NGN = Naira na Nigéire
currency-NIO = Córdoba Nicearagua
currency-NOK = Coróin na hIorua
currency-NPR = Rúipí Neipeal
currency-NZD = Dollar na Nua-Shéalainne
currency-OMR = Rial Óman
currency-PAB = Balboa Phanama
currency-PEN = Sol Pheiriú
currency-PGK = Kina Nua-Ghuine Phapua
currency-PHP = Peso na nOileán Filipíneach
currency-PKR = Rúipí na Pacastáine
currency-PLN = Zloty na Polainne
currency-PYG = Guaraní Pharagua
currency-QAR = Riyal Chatar
currency-RON = Leu na Rómáine
currency-RSD = Dinar na Seirbia
currency-RUB = Rúbal na Rúise
currency-RWF = Franc Ruanda
currency-SAR = Riyal na hAraibe Sádaí
currency-SBD = Dollar Oileáin Sholomón
currency-SCR = Rúipí na Séiséal
currency-SDG = Punt na Súdáine
currency-SEK = Coróin na Sualainne
currency-SGD = Dollar Shingeapór
currency-SHP = Punt San Héilin
currency-SLE = Leone Shiarra Leon
currency-SOS = Scilling na Somáile
currency-SRD = Dollar Shuranam
currency-SSP = Punt na Súdáine Theas
currency-STN = Dobra São Tomé agus Príncipe
currency-SVC = Colón na Salvadóire
currency-SYP = Punt na Siria
currency-SZL = Lilangeni na Suasalainne
currency-THB = Baht na Téalainne
currency-TJS = Somoni na Táidsíceastáine
currency-TMT = Manat na Tuircméanastáine
currency-TND = Dinar na Túinéise
currency-TOP = Paʻanga Thonga
currency-TRY = Lira na Tuirce
currency-TTD = Dollar Oileán na Tríonóide agus Tobága
currency-TWD = Dollar Nua na Téaváine
currency-TZS = Scilling na Tansáine
currency-UAH = Hryvnia na hÚcráine
currency-UGX = Scilling Uganda
currency-USD = Dollar S.A.M.
currency-UYU = Peso Uragua
currency-UZS = Sum na hÚisbéiceastáine
currency-VES = Bolívar Veiniséala
currency-VND = Dong Vítneam
currency-VUV = Vatu Vanuatú
currency-WST = Tala Shamó
currency-XAF = Franc CFA na hAfraice Láir
currency-XCD = Dollar na Cairibe Thoir
currency-XCG = Caribbean Guilder
currency-XOF = Franc CFA Iarthar na hAfraice
currency-XPF = Franc CFP
currency-YER = Rial Éimin
currency-ZAR = Rand na hAfraice Theas
currency-ZMW = Kwacha na Saimbia
currency-ZWG = Zimbabwe Gold
badges-title = Mo shuaitheantais
badges-row-count = { $earned } as { $total }
badges-collection = Mo bhailiúchán
badges-family-discovery = Fionnachtain
badges-family-security = Slándáil
badges-family-together = Le chéile
badges-family-personal = Mo chostais
badges-show = Taispeáin suaitheantais
badges-show-hint = An bailiúchán agus na teachtaireachtaí "Suaitheantas faighte"
badges-private = Ní fheiceann aon duine eile na suaitheantais seo. Ríomhtar ar do ghléas iad agus ní dhíghlasálann siad aon rud.
badges-earned-toast = Suaitheantas faighte: { $name }.
badges-earned-on = Faighte ar { $date }
badges-locked = Gan fáil fós
badge-premier-ticket = An chéad admháil
badge-premier-ticket-how = Scanadh admháil chun costas a líonadh.
badge-touriste = Turasóireacht
badge-touriste-how = Cuir costas leis in airgeadra eile seachas airgeadra an tionscadail, mar shampla in "Mo chostais".
badge-recurrent = Athfhillteach
badge-recurrent-how = Cruthaigh costas athfhillteach.
badge-demenagement = Aistriú tí
badge-demenagement-how = Iompórtáil tionscadal ó Tricount.
badge-archiviste = Cartlann
badge-archiviste-how = Easpórtáil tionscadal mar CSV nó JSON.
badge-hors-ligne = As líne
badge-hors-ligne-how = Athraigh tionscadal gan nasc: seoltar an t-athrú a luaithe a bheidh tú ar líne arís.
badge-sur-mesure = Saincheaptha
badge-sur-mesure-how = Cruthaigh do chatagóir féin.
badge-cle-de-secours = Eochair chúltaca
badge-cle-de-secours-how = Sábháil d’eochair aisghabhála: faigheann tú do thionscadail ar ais léi má dhéanann tú dearmad ar do phasfhocal.
badge-code-verifie = Cód fíoraithe
badge-code-verifie-how = Deimhnigh cód slándála carad tar éis athrú eochrach.
badge-cle-changee = Eochair athraithe
badge-cle-changee-how = Athraigh an chéad eochair de thionscadal.
badge-a-plusieurs = I gcuideachta
badge-a-plusieurs-how = Téann duine isteach i gceann de do thionscadail le cuntas féin.
badge-premier-ami = An chéad chara
badge-premier-ami-how = Cuir duine le do chairde.
badge-coordonnees-partagees = Sonraí roinnte
badge-coordonnees-partagees-how = Roinn modh íocaíochta le do chairde.
badge-premier-budget = An chéad bhuiséad
badge-premier-budget-how = Socraigh buiséad in "Mo chostais".
badge-budget-tenu = Buiséad coinnithe
badge-budget-tenu-how = Fan faoi bhun do bhuiséad go léir ar feadh míosa iomláine in "Mo chostais".
badges-shown = Suaitheantas ar taispeáint
badges-shown-none = Dada
badges-shown-hint = Le feiceáil ag baill eile do thionscadal comhroinnte. Dada de réir réamhshocraithe.
badge-premiere-heure = Ón tús
badge-premiere-heure-how = Cuntas cruthaithe roimh 1 Eanáir 2027.
badge-anniversaire = Cothrom lae
badge-anniversaire-how = Blianta ar Counted: { $years }
badge-shown-note = Ní deir sé aon rud faoi iontaofacht duine agus ní thugann sé aon chearta sa tionscadal.
members-title = Baill
members-hint = Tapáil suaitheantas chun na sonraí a fheiceáil.
members-add = Cuir leis
members-share-link = Comhroinn nasc
members-add-confirm = Cuir { $count } leis
members-added = { $count ->
    [one] Ball curtha leis
    [two] { $count } bhall curtha leis
    [few] { $count } bhall curtha leis
    [many] { $count } mball curtha leis
   *[other] { $count } ball curtha leis
}
members-add-friend = Cara

# First project (docs/plans/onboarding-ux.md)
onboarding-question = Cá háit le tosú?
onboarding-share = Roinn le cairde
onboarding-track = Lean mo chostais
personal-signedout-title = Do chostais, duitse amháin
personal-signedout-line = I gcuntas saor in aisce, criptithe.
personal-signedout-login = Tá cuntas agam cheana
me-sign-in-title = Logáil isteach arís
me-sign-in-line = Chun do chostais a oscailt ar an ngléas seo.
me-restart = Tosaigh arís
add-project-currency-fixed = Socraítear é nuair a chruthaítear é.
add-project-next = Ar aghaidh
add-project-people-title = Rannpháirtithe
add-project-me-placeholder = Do chéadainm
participants-with = Le
participants-guest-name = Céadainm
participants-from-friends = Ó mo chairde
project-invite-title = Tabhair cuireadh do na rannpháirtithe

santa-title-tag = Gineadóir Secret Santa saor in aisce, gan ríomhphost · Counted
santa-meta-description = Eagraigh do Secret Santa i 2 nóiméad: tarraingt saor in aisce gan cuntas ná ríomhphost, péirí le seachaint agus nasc amháin do gach duine.
santa-h1 = Eagraí Secret Santa
santa-subtitle = Tarraingt ainmneacha saor in aisce, i 2 nóiméad.
santa-chip-no-email = Gan ríomhphost
santa-chip-no-account = Gan cuntas
santa-chip-nothing-stored = Ní stóráiltear faic
santa-app-link = An aip
santa-step-event = 1 · An ócáid
santa-step-people = 2 · Na daoine
santa-step-draw = 3 · An tarraingt
santa-event-name = Ainm
santa-event-name-placeholder = Nollaig an teaghlaigh
santa-event-date = Dáta
santa-event-budget = Buiséad
santa-event-budget-placeholder = 30 €
santa-rules = Treoracha do chách
santa-optional = (roghnach)
santa-rule-main = Lámhdhéanta
santa-rule-occasion = Tá athláimhe go breá
santa-rule-devine = Tomhais cé a thug cad
santa-rule-emballage = Clúdach in-athúsáidte
santa-rule-mot = Cuir nóta beag leis
santa-rule-other = Aon rud eile? (m.sh. téama: retro)
santa-next = Ar aghaidh
santa-back = Siar
santa-local-note = Ní fhágann aon rud do bhrabhsálaí: déantar an tarraingt ar do ghléas.
santa-organiser-in = Táim páirteach freisin
santa-organiser-name = Do chéadainm
santa-me = (mise)
santa-add-person = Cuir céadainm leis
santa-add = Cuir leis
santa-remove = Bain { $name }
santa-pairs = Péirí le seachaint
santa-pairs-hint = Ní tharraingeoidh an bheirt seo a chéile.
santa-pair = { $a } agus { $b }
santa-pair-add = Cuir leis
santa-pair-remove = Bain an phéire seo
santa-min-people = { $count } duine ar a laghad.
santa-problem-event = Tabhair ainm don ócáid.
santa-problem-name = Tá céadainm in easnamh.
santa-problem-few = Teastaíonn 4 duine ar a laghad.
santa-problem-many = 50 duine ar a mhéad.
santa-problem-same = Tá an t-ainm céanna ar bheirt.
santa-problem-no-draw = Níl tarraingt ar bith indéanta: bain péire le seachaint.
santa-kind = Cén cineál tarraingthe?
santa-kind-secret = Rúnda
santa-kind-revealed = Gach rud nochta
santa-per-person = Tugann gach duine bronntanas do
santa-one-person = 1 duine
santa-two-people = 2 dhuine
santa-summary = { $count } duine
santa-draw = Tarraing ainmneacha
santa-drawn = Ainmneacha tarraingthe
santa-drawn-text = Tá an tarraingt déanta, is féidir leat a nasc féin a sheoladh chuig gach duine anois.
santa-see-mine = Féach ar mo cheann
santa-share = Comhroinn
santa-copy = Cóipeáil nasc { $name }
santa-sent = Seolta
santa-copied = Nasc cóipeáilte.
santa-links-note = Fanann na naisc sa bhrabhsálaí seo. Fill ar an leathanach seo chun iad a sheoladh arís.
santa-redraw = Tarraing arís
santa-redraw-warning = Taispeánfaidh naisc a seoladh cheana an seantarraingt. Tapáil arís chun deimhniú.
santa-new = Tarraingt nua
santa-share-message = { $name }, seo do nasc don Secret Santa "{ $event }". Mura n-osclaíonn sé, oscail i do bhrabhsálaí é.
santa-you-give = { $name }, tá tú ag tabhairt bronntanais do
santa-and = { $a } agus { $b }
santa-keep-secret = Coinnigh faoi rún é! Is leatsa an nasc seo, ná cuir ar aghaidh é.
santa-all-pairs = Cé a thugann do cé
santa-cta-title = Bille an dinnéir le roinnt?
santa-cta-text = Coinníonn Counted an cuntas.
santa-cta = Faigh amach
santa-organise-mine = Eagraigh mo tharraingt féin
santa-bad-link = Tá an nasc seo neamhiomlán. Iarr arís ar an eagraí é.
santa-how = Conas a oibríonn sé
santa-how-1-title = Cuir na hainmneacha leis
santa-how-1 = Agus na péirí le seachaint más gá. 4 duine ar a laghad.
santa-how-2-title = Tarraing
santa-how-2 = Rúnda nó gach rud nochta. Tugann gach duine bronntanas do 1 nó 2 dhuine.
santa-how-3-title = Seol na naisc
santa-how-3 = Trí WhatsApp, téacs nó pé rud is maith leat. Ní fheiceann gach duine ach a cheann féin.
santa-faq = Ceisteanna
santa-faq-email-q = An dteastaíonn seoladh ríomhphoist uaim?
santa-faq-email-a = Ní theastaíonn. Seolann tú féin na naisc, leis an aip teachtaireachta is rogha leat.
santa-faq-organiser-q = An féidir leis an eagraí páirt a ghlacadh?
santa-faq-organiser-a = Is féidir. Ní thaispeánann a scáileán ach a thoradh féin dó.
santa-faq-seen-q = Cad a fheiceann sibh dár dtarraingt?
santa-faq-seen-a = Faic. Déantar an tarraingt i do bhrabhsálaí agus taistealaíonn gach toradh sa nasc, nach bhfaigheann ár bhfreastalaí riamh.
santa-faq-lost-q = Cad má chaillim na naisc?
santa-faq-lost-a = Fanann siad 30 lá sa bhrabhsálaí a rinne an tarraingt. Murach sin, tarraing arís.
santa-pair-start = Péire le seachaint
santa-you = (tusa)
santa-intro = Tarraing ainmneacha do do mhalartú bronntanas i 2 nóiméad. Faigheann gach duine a nasc féin agus feiceann sé cé dó a dtugann sé bronntanas.
santa-tick-free = Saor in aisce, gan cuntas, gan seoladh ríomhphoist
santa-tick-pairs = Péirí le seachaint: ní tharraingíonn lánúin a chéile choíche
santa-tick-private = Déantar an tarraingt i do bhrabhsálaí: ní fheicimid faic
santa-banner-title = Dinnéar na Nollag le roinnt?
santa-banner-text = Roinneann Counted na billí idir chairde. Criptithe, saor in aisce.
santa-banner-cta = Faigh eolas ar Counted
santa-nav-features = Gnéithe
santa-nav-guides = Treoracha
santa-nav-help = Cabhair
santa-open-app = Oscail an aip
santa-copied-mark = Cóipeáilte
santa-copy-short = Cóipeáil
widget-pick = Roghnaigh tionscadal
widget-pick-action = Roghnaigh
widget-gone = Tionscadal gan fáil
widget-new-month = Mí nua
widget-open = Oscail
widget-sheet-title = Giuirléid
widget-hide-amounts = Folaigh suimeanna
widget-amounts-hidden = Suimeanna folaithe
widget-you = Tú
widget-pays-next = íocann
widget-more =
    { $count ->
        [one] +{ $count } eile
        [two] +{ $count } eile
        [few] +{ $count } eile
        [many] +{ $count } eile
       *[other] +{ $count } eile
    }
widget-owes-you = Tá { $name } i bhfiacha leat
widget-you-owe = Tá tú i bhfiacha le { $name }
widget-list-empty = Gan tionscadail
widget-label-balance = Comhardú tionscadail
widget-label-list = Mo thionscadail
app-fault-title = Níl Counted ag freagairt a thuilleadh
app-fault-reload = Athlódáil
boot-old-title = Tá an brabhsálaí seo róshean do Counted
boot-old-continue = Lean ar aghaidh mar sin féin
engine-old-title = Nuashonraigh Android System WebView chun Counted a úsáid
error-certificate = Ní féidir ceangal slán a dhéanamh. Seiceáil dáta agus am an fhóin, nó bain triail as líonra eile.
undo = Aisdéan
category-group-with = Grúpáil le…
category-group-title = Grúpáil “{ $name }”
category-group-confirm = Grúpáil
category-group-joined = Comhairtear “{ $name }” le “{ $parent }”
category-group-count =
    { $count ->
        [one] { $count } chatagóir
        [two] { $count } chatagóir
        [few] { $count } chatagóir
        [many] { $count } gcatagóir
       *[other] { $count } catagóir
    }
category-group-head = príomhcheann
category-group-about = Maidir le grúpáil
category-group-about-body = Ní ghrúpáiltear catagóirí ach sa staitisticí. Coinníonn tionscadail a n-ainmneacha.
category-group-separate = Scar
category-group-separate-name = Scar “{ $name }”
category-group-separate-all = Scar uile
category-group-separated = Scaradh “{ $name }”
category-group-separated-all =
    { $count ->
        [one] { $count } chatagóir scartha
        [two] { $count } chatagóir scartha
        [few] { $count } chatagóir scartha
        [many] { $count } gcatagóir scartha
       *[other] { $count } catagóir scartha
    }
category-group-counted = comhairte le “{ $name }”
category-group-counted-title = In “Gach tionscadal”, comhairte le
category-group-only-you = Ní fheiceann ach tusa é seo
charts-own-projects =
    { $count ->
        [one] { $count } tionscadal
        [two] { $count } thionscadal
        [few] { $count } thionscadal
        [many] { $count } dtionscadal
       *[other] { $count } tionscadal
    }
bulk-select = Roghnaigh
bulk-selected =
    { $count ->
        [one] { $count } chostas roghnaithe
        [two] { $count } chostas roghnaithe
        [few] { $count } chostas roghnaithe
        [many] { $count } gcostas roghnaithe
       *[other] { $count } costas roghnaithe
    }
bulk-all = Uile
bulk-none = Dada
bulk-category-title = Catagóir · { $count }
bulk-category-done =
    { $count ->
        [one] { $count } chostas · { $category }
        [two] { $count } chostas · { $category }
        [few] { $count } chostas · { $category }
        [many] { $count } gcostas · { $category }
       *[other] { $count } costas · { $category }
    }
