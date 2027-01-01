# Македонски. Целосен, освен правните текстови (legal-, terms-, privacy-), кои постојат само на
# англиски и француски и за секоја порака одделно се враќаат на en.ftl.

### Common

loading = Вчитување…
cancel = Откажи
discard-title = Да се отфрлат промените?
discard-message = Она што го внесе ќе се изгуби.
discard = Отфрли
confirm = Потврди
retry = Обиди се повторно
delete = Избриши
back = Назад
language = Јазик
theme = Тема
theme-light = Светла
theme-dark = Темна
theme-system = Системска
theme-hint-device = Зачувано само на овој уред.
theme-hint-system = Го следи изгледот на овој уред.

### Navigation

nav-main = Главна навигација
nav-projects = Проекти
nav-charts = Статистика
nav-settings = Поставки
nav-personal = Лично
nav-friends-requests = { $count ->
    [one] { $count } барање
   *[other] { $count } барања
}
nav-friends-codes = { $count ->
    [one] { $count } код за проверка
   *[other] { $count } кодови за проверка
}
settings-waiting = за довршување
dock-notice-title = Долната лента се менува
dock-notice-personal = Картичка Лично
dock-notice-friends = Картичка Пријатели
dock-notice-charts = На врвот на страницата Проекти и на секој проект
dock-notice-settings = Горе десно на страницата Проекти

### Connectivity

offline-banner = Офлајн
offline-pending =
    { $count ->
        [one] { $count } на чекање
       *[other] { $count } на чекање
    }

sync-conflict-edit = Конфликт: уредувањето на „{ $name }“ не успеа (ставката е избришана). Прескокнато.
sync-conflict-other = Конфликт: операцијата на „{ $name }“ не успеа (ставката е избришана). Прескокнато.
sync-error = Грешка при синхронизација: { $reason }
sync-held = Промената на „{ $name }“ не можеше да се испрати. Останува на овој уред.
sync-held-unnamed = Една промена не можеше да се испрати. Останува на овој уред.
sync-storage-full = Меморијата на овој уред е полна: синхронизацијата запре. Твоите промени остануваат тука и ќе бидат испратени подоцна.
queue-not-saved = Оваа промена не можеше да се зачува на овој уред. Ништо не е променето.
unsent-title = Неиспратени промени
unsent-row-hint = Овие промени засега не можат да се испратат од овој уред. Остануваат тука додека не можат да се испратат или додека не ги отфрлиш.
unsent-body = Допри промена за да ја отфрлиш.
unsent-body-choice = Допри промена за да ја видиш или отфрлиш.
unsent-unnamed = Промена без име
unsent-discard-title = Да се отфрли оваа промена?
unsent-discard-message = Ќе биде избришана од овој уред и никогаш нема да биде испратена.
unsent-discard-failed = Оваа промена не можеше да се отфрли: меморијата на овој уред е полна.
choice-toast = Твојата промена на „{ $name }“ не можеше да се испрати: чека твој избор.
choice-toast-unnamed = Една промена не можеше да се испрати: чека твој избор.
choice-badge = Чека избор
choice-unsent-waiting = Чека твој избор
choice-unsent-discard-only = Може само да се отфрли
choice-kind-edit = Промена на трошок
choice-kind-delete = Бришење на трошок
choice-kind-add = Нов трошок
choice-kind-project = Промена на проектот
choice-conflict-title = Што сакаш да задржиш?
choice-conflict-body = Истото беше променето во проектот пред да може да се испрати твојата промена. За секој дел избери што задржуваш. Дотогаш твојата промена останува на овој уред.
choice-part-money = Износ и поделба
choice-part-project = Име и опис
choice-part-newer = Овој дел не може да се прикаже тука. Ажурирај ја апликацијата за да избереш.
choice-theirs = Сега во проектот
choice-theirs-by = Променето од { $name }
choice-mine = Твојата промена
choice-keep-mine = Задржи ја мојата
choice-keep-theirs = Задржи го она од проектот
choice-keep-theirs-hint = Твојата промена во овој дел ќе биде отфрлена.
choice-pick-each = За секој дел избери што задржуваш.
choice-apply = Примени ги моите избори
choice-discard-mine = Отфрли ја мојата промена
choice-changed-again = Овој трошок повторно беше променет во проектот по твојот избор. Избери повторно.
choice-gone-title = Овој трошок беше избришан
choice-gone-body = Беше избришан пред да може да се испрати твојата промена и останува избришан. Ако сè уште ти треба, копирај ги внесените податоци или додај нов трошок.
choice-gone-new-title = Овој трошок не можеше да се додаде
choice-gone-new-body = Проектот беше избришан или веќе не си дел од него. Ако трошокот сè уште ти треба, копирај ги внесените податоци.
choice-gone-project-title = Овој проект беше избришан
choice-gone-project-body = Беше избришан пред да може да се испрати твојата промена и останува избришан. Еве го проектот како што го виде овој уред, со твојата промена.
choice-entered = Внесени податоци
choice-copy-all = Копирај сè
choice-copy-value = Копирај ја оваа вредност
choice-discard = Отфрли ја оваа промена
choice-remove-title = Овој трошок беше променет
choice-remove-body = Беше променет во проектот пред да може да се испрати твоето бришење. Еве го трошокот каков што е сега.
choice-remove-keep = Задржи го трошокот
choice-remove-anyway = Сепак избриши
choice-remove-confirm-title = Да се избрише овој трошок?
choice-remove-confirm-body = Ова бришење чека твоја потврда. Еве го трошокот каков што е сега.
choice-move-body = Беше променет во проектот пред да може да се испрати твоето преместување. Ништо не е преместено. Еве го трошокот каков што е сега. Ако сепак го преместиш, таа промена ќе се изгуби.
choice-move-cancel = Откажи го преместувањето
choice-move-anyway = Сепак премести
choice-moved-body = Беше копиран во „{ $project }“, а потоа променет тука пред да може да се отстрани од овој проект. Засега е во двата проекта. Еве го оној од овој проект каков што е сега. Ако сепак го преместиш, таа промена ќе се изгуби.
choice-part-status = Статус
choice-on-device = На овој уред
choice-on-device-body = Оваа промена чека твоја потврда. За секој дел избери што задржуваш. Дотогаш твојата промена останува на овој уред.
choice-unreadable-expense = Овој трошок не може да се провери во моментов. Обиди се повторно кога ќе бидеш на мрежа.
choice-unreadable-project = Овој проект не може да се провери во моментов. Обиди се повторно кога ќе бидеш на мрежа.
choice-nothing-left = Немаше ништо за отфрлање: оваа промена веќе беше испратена или отфрлена.

### Errors

error-network = Серверот не е достапен. Провери ја интернет врската.
error-rate-limited = Серверот е преоптоварен. Обиди се повторно за момент.
error-generic = Нешто тргна наопаку. Обиди се повторно.

error-invalid-email = Оваа е-пошта не е важечка.
error-invalid-password = Оваа лозинка не е важечка.
error-password-too-short = Лозинката мора да има најмалку 12 знаци.
error-client-outdated = Оваа верзија на апликацијата е застарена. Ажурирај ја за да се најавиш.
error-invalid-link = Овој линк не е важечки.
error-batch-too-large = Премногу ставки одеднаш.
error-payers-required = Избери барем еден плаќач.
error-debtors-required = Избери барем едно лице кое должи.
error-duplicate-participant = Учесник се појавува двапати на истата страна.
error-participant-not-in-project = Тој учесник не е дел од овој проект.
error-too-many-participants = Премногу учесници за еден трошок.
error-invalid-credentials = Погрешна е-пошта или лозинка.
error-unauthenticated = Најави се за да го направиш тоа.
error-email-not-verified = Твојата е-пошта сè уште не е потврдена.
error-project-not-found = Овој проект повеќе не постои.
error-expense-not-found = Овој трошок повеќе не постои.
error-storage-full = Складот е полн: клучот на овој проект не можеше да се зачува на овој уред. Зачувај ја врската за споделување.
error-user-not-found = Овој учесник повеќе не постои.
error-tricount-not-found = Tricount не е пронајден или неговото API врати грешка.
error-too-many-members = Овој проект го достигна лимитот на членови.
error-identity-taken = Друга сметка веќе го презеде овој учесник.
error-claim-proof-invalid = Овој уред го нема клучот на проектот, па не може да преземе учесник. Отвори го повторно линкот за споделување.
error-user-has-payments = Овој учесник има трошоци во проектот и не може да се отстрани.
error-resend-cooldown = Почекај 60 секунди пред да побараш нова е-пошта.
error-self-friend-request = Не можеш да се додадеш себеси како пријател.
error-not-a-friend = Можеш да покануваш само луѓе од листата на пријатели.
error-friend-has-no-key = Овој пријател сè уште не ја отворил најновата верзија на апликацијата. Замоли го да се најави еднаш, па обиди се повторно.
error-friend-request-not-found = Ова барање за пријателство повеќе не постои.
error-invitation-not-found = Оваа покана повеќе не постои.
error-too-many-friend-requests = Засега премногу барања за пријателство. Обиди се утре.
error-too-many-invitations = Премногу покани на чекање.
error-invalid-kdf-salt = Поставките за криптирање не се валидни. Ажурирај ја апликацијата и обиди се повторно.
error-mixed-project-batch = Овие учесници не се сите во ист проект.
error-invalid-payload = Оваа верзија на апликацијата испрати податоци што серверот не ги прифаќа. Ажурирај ја и обиди се повторно.
error-invalid-public-key = Твојот клуч за криптирање не е валиден. Ажурирај ја апликацијата и обиди се повторно.
error-display-name-stale = Твоето име е сменето на друг уред. Обиди се повторно.
error-payment-methods-stale = Твоите податоци за плаќање се сменети на друг уред. Освежи и обиди се повторно.

### Auth

field-email = Е-пошта
field-email-placeholder = ti@primer.mk
field-password = Лозинка
field-name = Име
field-name-placeholder = Ана Стојанова

login-title = Најава
login-submit = Најави се
login-submitting = Најавување…
login-password-placeholder = Твојата лозинка
login-no-account = Сè уште немаш сметка?
login-unverified = Твојата е-пошта сè уште не е потврдена. Провери го сандачето или испрати го линкот повторно.
login-maybe-unverified = Штотуку се регистрираше? Прво потврди ја адресата со линкот што ти го испративме или испрати го повторно.
login-resend = Испрати го линкот за потврда повторно
login-resending = Испраќање…
login-resend-sent = Е-поштата е испратена - провери го сандачето.

register-submit = Создај сметка
register-submitting = Создавање…
register-have-account = Веќе имаш сметка?
register-password-placeholder = Најмалку 12 знаци
register-password-warning = Запиши ја лозинката: ние никогаш не ја гледаме и не можеме да ти ја вратиме.
register-check-email-title = Провери ја е-поштата
register-email-sent = Е-поштата е испратена
register-email-sent-hint = Кликни на линкот во сандачето за да ја активираш сметката.
register-not-received-prefix = Не ја доби? Провери во спам или
register-sign-in-link = најави се
register-not-received-suffix = за да го испратиш линкот повторно.
register-terms-prefix = Со создавање сметка ги прифаќаш нашите
register-terms-link = услови за користење
register-terms-and = и нашата
register-privacy-link = политика за приватност
register-invited-title = Те чека барање за споделување
register-invited-body = Создај сметка со адресата на која стигна поканата: барањето ќе се појави таму.
register-email-from-link = Пополнето од линкот: провери дали тоа е твојата адреса.
register-perks-title = Со сметка
register-perk-friends = Пријателите те додаваат преку твојата адреса
register-perk-payment = Сподели ги твоите податоци за плаќање со еден допир
register-continue-without = Продолжи без сметка
register-continue-without-hint = Барањето чека 30 дена: создај сметка со оваа адреса кога сакаш.

settings-title = Поставки
settings-preferences = Претпочитања
settings-preferences-local = Зачувано на овој уред.
settings-preferences-synced = Синхронизирано со твојата сметка, шифрирано.
settings-anonymous-title = Не си најавен
settings-upsell-title = Твоите проекти на секој уред
settings-upsell-free = Бесплатно

account-logout = Одјава
account-logging-out = Одјавување…
account-delete-title = Избриши ја мојата сметка
account-delete-confirm-title = Избриши сметка
account-delete-confirm-message = Твојата сметка, сесиите и листата на проекти ќе бидат трајно избришани. Без лозинката шифрираните податоци на споделен проект стануваат нечитливи за тебе - ова не може да се врати.
erase-device-title = Да се избрише овој уред?
erase-device-body = Проектите, нивните клучеви и кешот на овој уред ќе бидат избришани, а потоа сесијата ќе заврши. Твоите проекти остануваат на твојата сметка: најави се повторно за да ги вратиш.
erase-device-checking = Проверувам дали твоите проекти се на твојата сметка…
erase-device-pending = Промени што чекаат да се испратат: { $count }. Поврзи се повторно на интернет и обиди се пак.
erase-device-pending-unsent = Промени што не можат да се испратат: { $count }. Отфрли ги во „Неиспратени промени“ и обиди се пак.
erase-device-unreachable = Не можев да проверам дали твоите проекти се на твојата сметка. Провери ја врската и обиди се пак.
erase-device-at-risk = Овие проекти не се на твојата сметка и ќе бидат изгубени. За да ги зачуваш, откажи и прво копирај го нивниот линк:
erase-device-unconfirmed = Проект создаден на овој уред не е потврден од серверот. Ако постои, само овој уред го чува неговиот клуч, а со бришењето засекогаш се губи.
erase-device-unconfirmed-other-account = Создаден е со друга сметка: за да го зачуваш, прво најави се со таа сметка.
erase-device-unfinished = Обезбедувањето не е завршено: по бришењето, овој уред повеќе нема да може да го заврши.
erase-device-confirm = Избриши и одјави се
erase-device-confirm-anyway = Сепак избриши
erase-device-erasing = Се брише…

settings-payment-methods = Податоци за плаќање
payment-method-kind = Начин
payment-method-kind-other = Друго
payment-method-label = Име
payment-method-label-placeholder = Главна сметка
payment-method-value = Податоци
payment-method-value-placeholder = IBAN, телефонски број, корисничко име…
payment-method-add = Додај
payment-method-deleted = Начинот на плаќање е избришан.
payment-method-value-required = Пополни ги податоците на секој начин на плаќање или отстрани го.
payment-method-label-required = Дај име на својот сопствен начин.
payment-method-too-long = Тоа е предолго - скрати го.
payment-method-invalid-characters = Отстрани ги новите редови или невидливите знаци.
payment-method-limit = Можеш да зачуваш до { $max } начини на плаќање.
payment-methods-saved = Податоците за плаќање се зачувани.
payment-methods-offline = Мораш да бидеш онлајн за да ги зачуваш податоците за плаќање.
payment-methods-stale = Твоите податоци за плаќање беа променети на друг уред. Повторно се вчитани - обиди се повторно.
payment-methods-key-missing = Најави се повторно за да управуваш со податоците за плаќање.
payment-method-copy = Копирај { $name }
payment-method-copied = Копирано.
payment-method-copy-failed = Не можеше да се копира - означи го текстот и копирај го рачно.

verify-email-checking = Потврдување на е-поштата…
verify-email-welcome = Е-поштата е потврдена - добредојде во Counted!
verify-email-request-waiting = Е-поштата е потврдена. Те чека барање за споделување.
verify-email-back-to-login = Назад кон најава
verify-email-intro = Внеси ја твојата лозинка за да потврдиш дека оваа адреса е твоја.
verify-email-submit = Потврди ја мојата адреса
verify-email-link-damaged = Овој линк изгледа нецелосен. Отвори го повторно од пораката или копирај го целиот во прелистувачот.
verify-email-link-dead = Овој линк веќе не работи. Можеби истекол (линковите важат 24 часа) или го заменила понова регистрација. Отвори ја најновата порака или побарај нов линк подолу.
verify-email-new-link = Испрати нов линк

### Project status

project-archive = Архивирај
project-sheet-invite = Покани
project-sheet-recurring = Повторливи
project-sheet-edit = Уреди го проектот
project-sheet-close = Затвори го проектот
project-sheet-archive = Архивирај го проектот
project-sheet-reopen = Отвори го проектот повторно
project-sheet-unarchive = Врати го проектот од архива
project-sheet-leave = Напушти го проектот

### Dates

date-long = { $day } { $month } { $year }

month-1 = јануари
month-2 = февруари
month-3 = март
month-4 = април
month-5 = мај
month-6 = јуни
month-7 = јули
month-8 = август
month-9 = септември
month-10 = октомври
month-11 = ноември
month-12 = декември

month-short-1 = јан
month-short-2 = фев
month-short-3 = мар
month-short-4 = апр
month-short-5 = мај
month-short-6 = јун
month-short-7 = јул
month-short-8 = авг
month-short-9 = сеп
month-short-10 = окт
month-short-11 = ное
month-short-12 = дек

### Actions

add = Додај
create = Создај
creating = Создавање…
edit = Уреди
duplicate = Дуплирај
leave = Напушти
close = Затвори
paste = Залепи
join = Приклучи се
import = Увези
importing = Увезување…
field-description = Опис
field-date = Датум
date-today = Денес
date-yesterday = Вчера
field-optional = По избор

### Projects

projects-filter-active = Активни
projects-filter-all = Сите
projects-count-label = Проекти
projects-empty = Нема проекти
projects-offline-banner = Офлајн податоци - поврзи се повторно за освежување.
demo-banner = Демо проект - само за читање.
demo-start-own = Создај свој проект
demo-badge = Демо
demo-bar = Твоите измени исчезнуваат кога ќе го затвориш ова јазиче.
demo-leave = Започни навистина
demo-preparing = Се подготвува твоето демо…
demo-failed = Демото не можеше да се подготви.
demo-sign-in-blocked = Најавувањето е исклучено во демото. Излези за да се најавиш или да создадеш сметка; твоите проекти остануваат недопрени.
projects-no-local-data = Нема локални податоци
projects-no-local-data-hint = Најави се за да ги вчиташ проектите за прв пат.
projects-add = Додај проект
projects-create = Создај проект
projects-personal-expense = Личен трошок
personal-expense-banner = Додадено во Мои трошоци
personal-create-signup = Создај сметка
personal-default-name = Мои трошоци
personal-start-line = Шифрирани на твоите уреди.
personal-start-action = Создај Мои трошоци
my-spending-prev-month = Претходен месец
my-spending-next-month = Следен месец
my-spending-spent = Потроши
my-spending-groups = Групи
my-spending-income = Приходи
my-spending-balance = Салдо за месецот
my-spending-unconverted = Уделите во друга валута остануваат настрана додека не е познат курс.
my-spending-empty = Ништо овој месец
my-spending-empty-hint = Додај трошок со +. Твоите удели во групите ќе се појавуваат тука автоматски.
my-spending-share-of = од { $amount }
my-spending-uncounted = не се брои
payer-you = тебе
expense-received-by = примено од
counted-switch = Брои во Мои трошоци
counted-switch-on = Вклучено: твојот удел се додава во Мои трошоци
counted-switch-off = Исклучено: твојот удел не се прикажува во Мои трошоци
counted-groups = Броени групи
counted-groups-intro = Твојот удел во овие групи се додава во Мои трошоци и во буџетите.
counted-groups-converted = { $from }, претворено во { $to }
counted-groups-encrypted = Овој избор е шифриран со твојата сметка и те следи на твоите уреди.
counted-groups-empty = Сè уште нема група на овој уред.
counted-save-failed = Изборот не можеше да се зачува. Обиди се повторно.
budget-left = Остануваат { $amount }
budget-over = Надминато за { $amount }
budget-empty = Нема буџет
budget-define = Постави буџет
budget-sheet-title = Буџет
budget-average = Просек последни 3 месеци: { $amount }
budget-month = Месечен буџет
budget-per-day = околу { $amount } на ден
budget-month-start = Месецот почнува на
off-budget = Надвор од буџетот
off-budget-undo = Врати во буџетот
budget-rollover = Пренеси го остатокот во следниот месец
carry-spent = { $amount } пресметано
month-day = { $day } { $month }
budget-upcoming = Претстојни
budget-by-category = По категорија
budget-ceilings =
    { $count ->
        [0] Нема граница
        [one] { $count } граница
       *[other] { $count } граници
    }
my-spending-groups-read = Вклучени групи: { $read } од { $total }
budget-for = Буџет { $category }
budget-alert = Предупреди ме на 80 %
budget-alert-hint = Пресметано на овој уред
budget-invalid = Неважечки износ за { $category }.
budget-offline = Буџетите се зачувуваат само онлајн. Поврзи се повторно и обиди се пак.
budget-alert-near = { $category }: { $percent } % од месечниот буџет
budget-alert-over = { $category }: месечниот буџет е надминат
budget-total-near = { $percent } % од месечниот буџет
budget-total-over = Месечниот буџет е надминат
my-spending-search-summary =
    { $count ->
        [one] { $count } резултат
       *[other] { $count } резултати
    } · { $total } · лични и групи, сите месеци
projects-join = Приклучи се на проект
projects-import-tricount = Увези од Tricount
project-actions = Дејства за проектот

status-ongoing = Во тек
status-closed = Затворен
status-archived = Архивиран

nav-help = Помош
nav-privacy = Политика за приватност
nav-terms = Услови за користење
nav-legal = Правни информации

leave-project-title = Да го напуштиш проектот?
leave-project-message = Ќе го изгубиш пристапот од овој уред. Ако не остане ниту еден член, проектот и сите негови трошоци трајно се бришат.
leave-project-unsent = Промени што чекаат да се испратат: { $count }. Напуштањето на проектот ги брише од овој уред.

add-project-title = Нов проект
add-project-name-label = Име на проектот
add-project-name-placeholder = Моето патување, Цимери 2024…
add-project-participants = Учесници
add-project-offline = Не можеш да создадеш проект офлајн. Поврзи се повторно и обиди се пак.
add-project-name-required = Проектот треба име.
add-project-recovered = Проектот „{ $name }“, создаден претходно, штотуку е вратен. Провери го пред да создадеш друг.
project-still-confirming = Проектот што штотуку го создаде сè уште се потврдува. Обиди се повторно за две минути.

join-link-label = Линк за споделување
join-link-hint = Линкот го содржи клучот за дешифрирање - копирај го целиот.
join-invalid-link = Тој линк не е важечки. Залепи го целиот линк за споделување, вклучувајќи го делот по #.
join-wrong-project = Тој линк е за друг проект.

import-tricount-link-label = Tricount линк или клуч
import-tricount-key-required = Внеси Tricount линк или клуч.
import-tricount-unimportable = Ништо не е увезено: овој Tricount има членови со Tricount сметка или износи што не се совпаѓаат (засегнати записи: { $count }).
projects-import = Увези проект
import-from-tricount = Од Tricount
import-from-file = Од датотека .json
import-paste = Залепи од клипбордот
import-privacy = Се чита на овој уред. Секој трошок се шифрира пред да се испрати: серверот не може да го прочита.
import-no-file = Сè уште немаш датотека?
import-copy-prompt = Копирај го промптот за ВИ асистент
import-guide = Водич за форматот (на англиски)
import-assistant-hint = Залепи го промптот во разговорот, потоа твоите трошоци. Асистентот чита сè: замени ги имињата со иницијали ако сакаш.
import-prompt-copied = Промптот е копиран
import-check-title = Провери го увозот
import-new-project = { $currency } · нов проект
import-export-copy = { $currency } · копија од извоз од Counted
import-participants = { $count ->
    [one] { $count } учесник
   *[other] { $count } учесници
}
import-balances = Состојби по увозот · { $count ->
    [one] { $count } учесник
   *[other] { $count } учесници
}
import-see-all = Види ги останатите { $count }
import-count-expense = { $count ->
    [one] { $count } трошок
   *[other] { $count } трошоци
}
import-count-transfer = { $count ->
    [one] { $count } трансфер
   *[other] { $count } трансфери
}
import-count-gain = { $count ->
    [one] { $count } приход
   *[other] { $count } приходи
}
import-no-entries = Нема трошоци
import-period = Од { $from } до { $to }
import-converted = Конвертирано од { $currencies }
import-inferred-categories = { $count ->
    [one] { $count } трошок ќе добие категорија според своето име.
   *[other] { $count } трошоци ќе добијат категорија според своето име.
}
import-cents-adjusted = { $count ->
    [one] { $count } поделба е прилагодена за еден цент.
   *[other] { $count } поделби се прилагодени за еден цент.
}
import-legacy-negatives = { $count ->
    [one] { $count } запис задржува негативен износ, како што го запишала постара верзија на Counted.
   *[other] { $count } записи задржуваат негативен износ, како што ги запишала постара верзија на Counted.
}
import-export-lost = Не се пренесува: повторливите трошоци (веќе создадените се задржуваат), прилагодените или преименуваните категории, емоџито и буџетите, кој кој учесник го презел, кој го додал секој трошок. Серверот не може да ја прочита копијата, само да претпостави дека повторува постоечки проект.
import-removed-unknown = Овој извоз е од постара верзија: отстранетите учесници се враќаат како учесници.
import-compare = Спореди со твоите сметки. Counted проверува дали секој трошок се сведува точно, но не може да знае дали некој износ е погрешно прочитан.
import-clear-clipboard = Исчисти го клипбордот по увозот
import-clear-clipboard-hint = Се брише само копираната ставка, не историјата на тастатурата.
import-clipboard-not-cleared = Клипбордот не можеше да се исчисти.
import-confirm = Увези го проектот
import-confirm-empty = Создај го проектот
import-sending-title = Увезување
import-sent-count = Испратени записи: { $sent } / { $total }
import-sending-hint = Трошоците се шифрираат на овој уред пред да се испратат. Држи го Counted отворен до крајот.
import-failed-title = Увозот не успеа
import-failed-count = { $count ->
    [one] { $count } проблем.
   *[other] { $count } проблеми.
} Ништо не е создадено. Поправи и обиди се пак.
import-entry = Запис { $number }
import-entry-named = Запис { $number } „{ $name }“
import-field-line = { $field }: { $message }
import-more-problems = и уште { $count }
import-copy-problems = Копирај ги проблемите
import-copy-problems-hint = Ако датотеката ја напишал ВИ асистент, залепи ги во истиот разговор: ќе знае како да ја поправи. Инаку, испрати ги на тој што ти ја дал датотеката.
import-problems-copied = Проблемите се копирани
import-pick-again = Избери друга датотека
import-paste-again = Залепи повторно
import-pick-file = Избери датотека
import-field-project = Проект
import-field-participants = Учесници
import-field-name = Име
import-field-date = Датум
import-field-amount = Износ
import-field-paid-by = Платено од
import-field-split = За кого
import-field-type = Тип
import-field-currency = Валута
import-field-rate = Курс
import-field-category = Категорија
import-field-description = Белешка
import-problem-unknown-field = непознато поле „{ $key }“
import-problem-unknown-field-unnamed = име на поле не е дел од форматот
import-problem-missing-field = недостасува полето „{ $key }“
import-problem-null-field = „{ $key }“ е null
import-problem-duplicate-key = „{ $key }“ е напишано двапати во истиот објект
import-problem-wrong-shape = оваа вредност е од погрешен тип
import-problem-shape-paid-by = мора да биде име или објект со имиња и износи
import-problem-shape-split = мора да биде листа со имиња, {"{"}"amounts": ...{"}"} или {"{"}"parts": ...{"}"}
import-problem-not-a-participant = „{ $name }“ не е учесник
import-problem-appears-twice = „{ $name }“ се појавува двапати
import-problem-twins = „{ $first }“ и „{ $second }“ може да се помешаат
import-problem-hidden = содржи невидлив знак ({ $char })
import-problem-too-many-marks = премногу дијакритички знаци на една буква
import-problem-empty = е празно
import-problem-too-long = подолго од { $max } знаци
import-problem-not-positive = мора да биде позитивен број
import-problem-amount-out-of-range = износот е надвор од дозволениот опсег
import-problem-too-many-decimals = повеќе од две децимали
import-problem-bad-date = „{ $value }“ мора да се напише како ГГГГ-ММ-ДД
import-problem-date-out-of-range = { $value } е надвор од дозволениот опсег
import-problem-sum-mismatch = вкупното ({ $total }) не се совпаѓа со износот ({ $expected })
import-problem-bad-parts = уделите мора да бидат позитивни броеви
import-problem-transfer-needs-split = на трансферот му треба „split“
import-problem-sends-and-receives = „{ $name }“ и го испраќа и го прима овој трансфер
import-problem-currency-needs-rate = на „currency“ му треба „rate“
import-problem-same-currency = „{ $code }“ е валутата на проектот
import-problem-unknown-currency = непозната валута „{ $code }“
import-problem-bad-rate = курсот мора да биде позитивен број
import-problem-converted-out-of-range = конвертираниот износ е надвор од дозволениот опсег
import-problem-conversion-mismatch = износот не се совпаѓа со изворниот износ помножен со курсот
import-problem-unknown-category = непозната категорија „{ $id }“
import-problem-unknown-type = непознат тип „{ $value }“
import-problem-too-many-entries = премногу записи: { $count }, најмногу 5000
import-problem-too-many-people = { $count } лица, најмногу 100
import-problem-no-people = нема учесници
import-problem-file-total = записите вкупно надминуваат 10.000.000.000.000
import-problem-row-unreadable = не можеше да се прочита во извозот: извези го проектот повторно од уред на кој се отвора
import-refused-too-large = Датотеката или копираниот текст е поголем од 5 MB. Подели го на два проекти.
import-refused-not-text = Ова не е текст. Зачувај го повторно како датотека .json.
import-refused-no-code = Клипбордот не содржи код за увоз. Копирај го целиот одговор на асистентот, потоа допри „Залепи повторно“.
import-refused-prompt = Клипбордот го содржи промптот, а не одговорот на асистентот. Залепи го промптот во разговорот со твојот асистент, додај ги твоите трошоци, потоа копирај го целиот негов одговор и допри „Залепи повторно“.
import-refused-problem-list = Клипбордот ја содржи листата со проблеми. Залепи ја во разговорот со асистентот, потоа копирај го неговиот поправен одговор.
import-refused-tricount = Клипбордот содржи линк од Tricount. Наместо тоа, користи „Од Tricount“.
import-refused-cut-off = Одговорот изгледа скратен. Побарај од асистентот датотека .json наместо текст.
import-refused-malformed = Текстот е неправилен на ред { $line }, колона { $column }. Често недостасува запирка или наводник. Побарај ја датотеката повторно од асистентот.
import-refused-too-complex = Текстот е премногу длабоко вгнезден или премногу долг на ред { $line }, колона { $column }.
import-refused-not-counted = Ова не е датотека за увоз во Counted.
import-refused-newer-version = Оваа датотека е од понова верзија: ажурирај го Counted.
import-refused-unreadable = Датотеката не можеше да се прочита. Зачувај ја повторно како датотека .json.
import-clipboard-empty = Клипбордот не содржи текст. Копирај го одговорот повторно. Лозинка копирана од менаџер за лозинки никогаш не се чита.
import-clipboard-denied = Counted не можеше да го прочита клипбордот. Дозволи залепување кога ќе биде побарано, или избери датотека.
import-clipboard-denied-ios = Counted не можеше да го прочита клипбордот. Дозволи го во Поставки > Counted > Залепување од други апликации, или избери датотека.
import-clipboard-blocked-web = Counted не можеше да го прочита клипбордот. Дозволи го клипбордот во поставките на оваа страница, или избери датотека.
import-unfinished = Увозот не е завршен. Состојбите ќе бидат нецелосни додека не заврши.
import-resume = Продолжи
import-resume-wrong-file = Ова не е датотеката со која започна овој увоз. Избери ја повторно истата датотека или копирај го истиот текст.
import-resume-tricount-changed = Овој Tricount се промени откако започна увозот. Напушти го проектот и увези го повторно.
import-elsewhere = Увоз во тек на друг уред. Состојбите ќе бидат нецелосни додека не заврши. Отвори го проектот повторно подоцна.
import-finish-anyway = Сепак заврши
import-finish-anyway-warning = Можно е да недостасуваат некои записи. Проектот ќе ги прикаже состојбите од она што е увезено.

### Expenses

save = Зачувај
saving = Зачувување…
adding = Додавање…
link-copied = Линкот е копиран
missing-encryption-key = Недостасува клуч за шифрирање.
missing-encryption-key-title = Недостасува клуч за шифрирање
missing-encryption-key-hint = Линкот што го користеше не го содржи клучот потребен за дешифрирање на овој проект. Користи го целосниот линк споделен од оној што го создал.
project-locked-hint = Овој уред го нема клучот на овој проект. Отвори го неговиот линк за споделување за да го отклучиш.
expenses-unreadable = Некои записи не можат да се прочитаат на овој уред и не се вклучени во збировите. Ажурирај ја апликацијата за да ги видиш.
project-unlock = Отклучи
project-no-local-data-hint = Најави се за да ги вчиташ податоците на овој проект за прв пат.
project-gone-title = Овој проект повеќе не постои
project-gone-hint = Беше избришан кога последниот член го напушти. Линкот за споделување повеќе не работи, дури и ако го отвориш повторно.

expense-add = Додај трошок
transfer-add = Додај трансфер
expense-edit-title = Уреди трошок
expense-category = Категорија
expense-category-auto = Авто · { $emoji }
emoji-picker-label = Емоџи
emoji-none = Без емоџи
expense-currency = Валута на износот
amount-op-add = Плус
amount-op-subtract = Минус
amount-op-multiply = Помножи
amount-op-divide = Подели
amount-op-equals = Еднакво
amount-op-done = Готово
expense-rate = Девизен курс (по избор)
expense-rate-hint = Остави празно за курсот на Европската комисија (InforEuro) за { $month }: 1 { $from } = { $rate } { $to }.
expense-rate-invalid = Внеси девизен курс поголем од 0.
expense-rate-unavailable = Нема автоматски курс - внеси го рачно.
expense-delete-title = Избриши трошок
expense-delete-message = „{ $name }“ ќе биде трајно избришан. Ова не може да се врати.
expense-inconsistent-amounts = Износите не се совпаѓаат
expenses-empty = Нема трошоци
expenses-show-more = Прикажи повеќе (уште { $count })

expense-type-expense = Трошок
expense-type-transfer = Трансфер
expense-type-gain = Приход
expense-type-group = Вид
expense-paid-by = платено од
expense-sent-by = испратено од

expense-name-required = Името е задолжително.
expense-amount-not-positive = Износот мора да биде поголем од 0.
expense-amount-unclear = Нејасен износ. Провери го тој во црвено.
expense-no-payer = Избери барем еден плаќач.
expense-no-debtor = Избери барем едно лице кое должи.
expense-invalid-date = Тој датум не е важечки.
expense-payers-mismatch = Збирот на плаќачите е { $sum }, што не одговара на износот на трошокот ({ $total }).
expense-debtors-mismatch = Збирот на должниците е { $sum }, што не одговара на износот на трошокот ({ $total }).

participants-none = Никој
participants-everyone = Сите ({ $count })
participants-some = { $count } од { $total }
participants-select-all = Избери сè
participants-by-shares = По удели
split-amounts = Износи
participants-remaining = Преостанува { $amount }
participants-over-by = { $amount } повеќе
participants-who-paid = Кој платил?
participants-who-received = Кој примил?
participants-who-transfers = Кој префрла?
participants-who-receives = Кој прима?
participants-for-whom = За кого?

stats-total-expenses = Вкупни трошоци
stats-my-expenses = Моите трошоци

tab-expenses = Трошоци
tab-balance = Состојба
tab-reimbursements = Порамнување
balance-gets-back = Добива назад
balance-owes = Должи
balance-settled = Подмирено
reimbursements-empty-title = Сè е порамнето!
reimbursements-empty-hint = Предлози за порамнување се појавуваат овде кога сметките не се балансирани
reimbursement-owes = { $debtor } должи на { $creditor }
reimbursement-record = Порамни
settlement-recorded = Порамнувањето е запишано.
reimbursement-pay-with = Плати
reimbursement-pay-shared-by-title = Споделено од { $name }
reimbursement-pay-check-recipient = Провери го името на примачот што го прикажува твојата апликација пред да испратиш.
reimbursement-pay-title = Плати на { $name }
reimbursements-mine-title = Ти должиш
reimbursements-others-title = Други враќања
copy = Копирај

user-selection-title = Кој учесник си ти?
user-selection-hint = Избери го своето име од листата.
user-selection-required = Избери учесник.
identity-claimed = Поврзано со сметка
identity-claimed-by = Сметка на { $name }
identity-taken-repick = Друга сметка го презеде учесникот што го користеше. Избери друг.
participant-gone-repick = Учесникот што го користеше е отстранет од овој проект. Избери друг.

edit-project-title = Уреди проект
edit-project-new-badge = ново
edit-project-deferred-new-members = додавањето нови членови
edit-project-deferred-removals = отстранувањето членови
edit-project-offline-deferred = Офлајн: { $items } ќе се примени при повторно поврзување.

export-failed = Извозот не успеа: { $reason }

history-expense-added = Додаден трошок: { $name }
history-expense-edited = Уреден трошок: { $name }
history-expense-deleted = Избришан трошок: { $name }
move-expense = Премести во проект
move-expense-title = Премести во…
move-current = Тековен
move-converted = { $currency }, претворено по месечниот курс
move-note-personal = Во следниот чекор ќе избереш кој платил и за кого. Трошокот ќе ги напушти Мои трошоци.
move-note-group = Трошокот ќе го напушти { $project } за сите членови, а салдото на групата ќе се пресмета повторно. Во следниот чекор ќе избереш кој платил и за кого.
move-banner = Од { $from } во { $to }
move-submit = Премести
move-done = Трошокот е преместен во { $project }
history-expense-moved = Трошокот е преместен во друг проект: { $name }
personal-badge = Лично
move-members =
    { $count ->
        [one] { $count } член
       *[other] { $count } членови
    }
history-project-edited = Уреден проект: { $name }
history-name-changed = Име: „{ $from }“ → „{ $to }“
history-description-added = Додаден опис: „{ $value }“
history-description-removed = Отстранет опис: „{ $value }“
history-description-changed = Опис: „{ $from }“ → „{ $to }“

### Sweep

field-amount = Износ
expense-name-placeholder = Ресторан, намирници…
name-suggestions = Предлози
expense-actions = Дејства за трошокот
expense-your-share = Твојот удел
expense-your-share-value = Твојот удел: { $amount } { $currency }
expense-share-percent = { $percent }%
expense-added-by = Додадено од { $name } на { $date }
expense-inconsistent-detail = Износите не се совпаѓаат: { $paid } платено, { $owed } должено, за трошок од { $total }. Уреди го трошокот за да го поправиш.
missing-access-key = Недостасува клуч за пристап. Отвори го овој проект преку неговиот линк за споделување.
filter-all = Сите
filter-my-payments = Моите плаќања
filter-my-debts = Што должам
expense-filter-group = Филтер
expenses-search = Пребарај трошоци
expenses-no-match = Ниеден трошок не одговара.
expenses-search-open = Пребарај
expenses-search-clear = Исчисти пребарување
expenses-search-summary =
    { $count ->
        [one] { $count } резултат
       *[other] { $count } резултати
    } · { $total } · сите месеци
participants-shares-for = Удели за { $name }
participants-amount-for = Износ за { $name }
participants-unfix = Отклучи го износот за { $name }
reimbursement-add = Додај порамнување
project-forget = Отстрани од мојата листа
project-history-title = Историја
history-kind-add = Додадено
history-kind-delete = Избришано
history-kind-edit = Уредено
export = Извези
export-json = Извези JSON
export-csv = Извези CSV
share-link = Сподели
copy-link = Копирај линк
in-app-browser = Продолжи во твојот прелистувач: оваа апликација може да го изгуби проектот.
copy-link-failed = Линкот не можеше да се копира
open-in-app = Отвори во апликацијата
not-found-title = Страницата не е пронајдена
not-found-back = Назад кон проектите

### Charts

charts-period = Период
period-all = Сè
period-month = Месец
period-3months = 3 мес.
period-year = Година
period-custom = По избор
charts-tab-categories = Категории
charts-tab-trends = Трендови
charts-total-spent = Вкупно потрошено
charts-avg-per-person = Просек по лице
charts-expense-count =
    { $count ->
        [one] { $count } трошок
       *[other] { $count } трошоци
    }
charts-nothing-to-show = Нема што да се прикаже
charts-my-share-skipped =
    { $count ->
        [one] 1 проект не е засметан - не е избран учесник или неговите податоци не се вчитаа.
       *[other] { $count } проекти не се засметани - не е избран учесник или нивните податоци не се вчитаа.
    }

### Categories

category-food = Храна
category-transport = Превоз
category-accommodation = Сместување
category-leisure = Слободно време
category-shopping = Шопинг
category-services = Услуги
category-parties-gifts = Забави и подароци
category-other = Друго
categories-manage = Управувај со категориите
categories-title = Категории
categories-yours = Твои категории
categories-builtin = Стандардни
categories-add = Додај категорија
categories-in-parent = во { $parent }
categories-renamed-from = преименувана · првично { $name }
categories-hidden-hint = скриена · нејзините трошоци одат во { $other }
categories-always-shown = секогаш видлива
categories-hidden = Скриена
categories-new = Нова категорија
categories-edit = Уреди ја категоријата
categories-parent = Се брои во
categories-parent-hint = Во статистиката на сите твои проекти, { $name } се брои во { $parent }.
categories-create = Создај
categories-hide = Скриј ја оваа категорија
categories-hide-hint = Нејзините трошоци се прикажуваат во { $other } за сите членови.
categories-delete-title = Да се избрише „{ $name }“?
categories-delete-body = Засегнатите трошоци ({ $count }) се враќаат во { $parent }. Ниеден трошок не се брише.
categories-delete-body-unknown = Нејзините трошоци се враќаат во { $parent }. Ниеден трошок не се брише.
categories-delete-warning = Категоријата исчезнува за сите членови на проектот.
categories-summary-created = Создадени: { $count }
categories-summary-renamed = Преименувани: { $count }
categories-summary-hidden = Скриени: { $count }
categories-summary-default = Нема сопствени категории
categories-offline = Категориите се управуваат само онлајн. Поврзи се повторно и обиди се пак.
categories-error-too-many = Еден проект има најмногу 20 сопствени категории.
categories-error-full = Овој проект го достигна ограничувањето за категории.
categories-error-name = Дај име на категоријата.
categories-error-missing = Оваа категорија во меѓувреме се промени. Затвори и обиди се пак.
history-category-created = Создадена категорија: { $name }
history-category-edited = Уредена категорија: { $name }
history-category-deleted = Избришана категорија: { $name }
default-shares-title = Стандардна поделба
default-shares-caption = Стандардни удели при додавање трошок
default-shares-less = Еден удел помалку за { $name }
default-shares-more = Еден удел повеќе за { $name }
default-shares-count =
    { $count ->
        [one] { $count } удел
       *[other] { $count } удели
    }
charts-project = Проект
charts-all-projects = Сите проекти
charts-date-from = Од
charts-date-to = До
charts-total = Вкупно
charts-tab-people = Луѓе
charts-tab-projects = Проекти
charts-scope = Чии трошоци
charts-scope-group = Група
charts-scope-me = Јас
charts-currency = Валута
charts-my-share = Мој удел
charts-share-of-total = { $pct }% од { $total }
charts-i-paid = Платив
charts-paid-more = { $amount } повеќе од мојот удел
charts-paid-less = { $amount } помалку од мојот удел
charts-paid-even = Точно мојот удел
charts-part-title = Твојот дел од секоја категорија
charts-part-desc = Сиво е она што го потроши групата, боја е она што го потроши ти.
charts-breakdown-title = Распределба по категории
charts-breakdown-desc = Допри парче или ред за да ги видиш трошоците.
charts-of-total = { $amount } од { $total }
charts-show-all = Прикажи сè ({ $count })
charts-show-less = Прикажи помалку
charts-spend-title = Трошоци низ времето
charts-group-by = Групирај по
bucket-day = Ден
bucket-week = Недела
bucket-month = Месец
charts-avg = просек
charts-cat-title-day = { $category }, ден по ден
charts-cat-title-week = { $category }, недела по недела
charts-cat-title-month = { $category }, месец по месец
charts-cat-desc = Избери категорија за да ја следиш низ времето.
charts-running-title = Вкупно досега
charts-running-desc = Од { $date }.
charts-avg-per-day = { $amount } / ден во просек
charts-avg-per-week = { $amount } / недела во просек
charts-avg-per-month = { $amount } / месец во просек
charts-people-title = Кој ја носеше групата
charts-people-desc = Колку платил секој, покрај она што го потрошил.
charts-paid = Платено
charts-fair-share = Фер удел
charts-you = (ти)
charts-net-more = платил повеќе
charts-net-less = платил помалку
charts-balance-title = Твоето салдо низ времето
charts-balance-desc = Над линијата групата ти должи. Под неа ти ѝ должиш на групата.
charts-owed = Ти должат
charts-owe = Должиш
charts-projects-title = Твојот удел по проект
charts-projects-desc = Збировите се водат по валута.
history-empty = Нема настани
history-by = Од { $name }
not-found-hint = Оваа страница не постои или е преместена.
payers-title-paid-by = Платено од
payers-title-sender = Испраќач
payers-title-received-by = Примач
gain-rule-notice = Отсега, тој што ќе прими приход им должи на другите нивен дел. Салдата во оваа група се сменија и подмирена група може повторно да покажува долгови: подмири ги со трансфер.
gain-rule-notice-dismiss = Разбрав
debtors-title-debtors = Должи
debtors-title-recipients = Примачи
debtors-title-beneficiaries = Корисници
debtors-title-for = За
debtors-title-recipient = Примач
expense-split-between = поделено меѓу { $count }
expense-people =
    { $count ->
        [one] { $count } лице
       *[other] { $count } лица
    }

### Welcome

welcome-title = Твоите сметки не се ничија работа.
welcome-subtitle = Дели трошоци со пријатели.
welcome-note = Бесплатно. Без сметка. Без реклами.
welcome-link-title = Една врска и сите учествуваат.
welcome-link-body = Никој не мора да создава сметка.
welcome-link-account = Сметка? Никогаш задолжителна. Служи за да ги најдеш своите проекти на друг уред, да поканиш пријатели од апликацијата и да ги споделиш своите податоци за плаќање.
welcome-demo-project = Викенд во Лион
welcome-private-title = Никој не може да ги чита твоите сметки. Ни ние.
welcome-private-body = Имиња, износи, проекти: сè се шифрира на твојот уред. Само ти го имаш клучот.
welcome-private-names = Имиња
welcome-private-amounts = Износи
welcome-private-projects = Проекти
welcome-scan-title = Фотографирај ја сметката.
welcome-scan-body = Износот, датумот и категоријата се пополнуваат сами. Сè се случува на твојот телефон. Фотографијата не се чува.
welcome-eu-title = 100 % европски
welcome-no-ads = Без реклами
welcome-no-trackers = Без следачи
welcome-step = Чекор { $current } од { $total }
welcome-next = Следно
welcome-skip = Прескокни
welcome-start = Започни
welcome-how-it-works = Како точно работи?

### Help

help-intro = Често прашање? Допри за да го отвориш одговорот.
help-create-project-q = Како да создадам проект?
help-create-project-a = Од почетниот екран допри го копчето + долу. Дај му име на проектот, избери валута и готово.
help-add-participants-q = Како да додадам учесници?
help-add-participants-a = Отвори го проектот, па додај учесници од листата на членови. Секој учесник може да плати или да должи за трошок.
help-share-project-q = Како да споделам проект?
help-share-project-a = Сподели го URL-то на проектот (тоа во адресната лента). Секој со линкот може да го гледа и уредува проектот.
help-add-expense-q = Како да додадам трошок?
help-add-expense-a = Во проект допри +, внеси го износот, кажи кој платил и меѓу кого да се подели. Можеш и да избереш датум различен од денешниот.
help-types-q = Која е разликата меѓу трошок, трансфер и приход?
help-types-expense = - купување направено од едно лице и поделено меѓу повеќе.
help-types-transfer = - враќање пари од едно лице на друго, без делење.
help-types-gain = - примени пари (повраток, подарок) што им припаѓаат на повеќе лица: кој ги примил, им должи на другите нивен дел.
help-gain-filter-q = Каде да најдам приход во филтрите?
help-gain-filter-a = Приход што го примил ти е под „Што должам“: им должиш на другите нивен дел. Приход во кој имаш дел е под „Моите плаќања“.
help-past-date-q = Можам ли да датирам трошок во минатото?
help-past-date-a = Да, полето за датум е слободно. Времето на создавање на записот се чува одделно.
help-who-owes-q = Како Counted пресметува кој што должи?
help-who-owes-a = Counted го пресметува нето салдото на секој учесник (што платил однапред минус што должи), па предлага најкратка низа трансфери што ги порамнува сите.
help-minimal-transfers-q = Зошто бројот на предложени трансфери е минимален?
help-minimal-transfers-a = Алгоритмот прво спарува салда што точно се поништуваат, па го обработува остатокот од најголемиот доверител до најголемиот должник. Резултат: помалку трансфери за да се порамни сè.
help-import-tricount-q = Како да увезам проект од Tricount?
help-import-tricount-a = Од почетниот екран допри го копчето „+“ долу, потоа
help-import-tricount-b = Залепи го линкот за споделување на Tricount што сакаш да го увезеш.
help-import-json-q = Како да увезам трошоци од друга апликација или табела?
help-import-json-a = Counted чита JSON датотека во својот формат за увоз, а ВИ асистент може да ја напише од речиси сè. Допри „+“, потоа „Увези проект“ и „Копирај го промптот за ВИ асистент“, или избери датотека што веќе ја имаш.
help-encryption-q = Дали моите податоци се шифрирани?
help-encryption-a = Да. Counted комбинира две гаранции:
help-encryption-e2ee-term = Шифрирање од крај до крај
help-encryption-e2ee-def = - сè меѓу тебе и серверот патува шифрирано.
help-encryption-zero-term = Нулти пристап
help-encryption-zero-def = - ти ги шифрираш податоците пред да ги испратиш, а серверот чува само шифриран текст. Немаме начин да го прочитаме.
help-encryption-see = За детали, види ја
help-forgot-password-q = Што се случува ако ја заборавам лозинката?
help-forgot-password-warning = Никој не може да ја врати наместо тебе.
help-forgot-password-a = Твојата лозинка ги штити твоите клучеви за шифрирање и никогаш не ни се испраќа: никој - вклучително и ние - не може да ги дешифрира твоите проекти наместо тебе. Чувај ја безбедно, идеално во менаџер за лозинки.
help-forgot-password-recovery = Со клучот за враќање од Поставки избираш нова лозинка и враќаш сè. Без клуч за враќање, заборавената лозинка ги брише твоите претпочитања, податоците за плаќање и кодовите на пријателите.
help-archive-delete-q = Како да архивирам или избришам проект?
help-archive-delete-a = Од екранот на проектот отвори го менито и избери
help-archive-delete-b = за да го сокриеш, а да го задржиш. Проектот трајно се брише кога последниот член ќе го напушти.
help-delete-account-q = Како да ја избришам сметката?
help-delete-account-a = Отвори Поставки и користи „Избриши ја мојата сметка“. Веднаш е и не може да се врати.
help-contact = Друго прашање? Пиши ни на

# Receipt scanning (mobile only)
expense-scan = Скенирај сметка
scan-in-progress = Читање на сметката…
scan-error-capture = Не можеше да се направи таа фотографија. Обиди се повторно или внеси го трошокот рачно.
scan-error-unreadable = Ништо читливо на таа сметка. Внеси го трошокот рачно.
scan-check-amount = Провери го вкупниот износ - не беше јасно отпечатен.
scan-take-photo = Направи фотографија
scan-choose-photo = Избери фотографија
expense-converted-from = Платено { $amount } { $from } · 1 { $from } = { $rate } { $to }
project-currency = Валута
project-currency-locked = Валутата се определува при создавањето на проектот.
currency-search = Пребарај валута

update-required-title = Потребно е ажурирање
update-required-body = Оваа верзија на Counted е престара за да комуницира со серверот. Ажурирај ја за да продолжиш да ја користиш апликацијата.
update-required-button = Ажурирај

notifications-label = Известувања
notifications-title = Известувања
notifications-empty = Ништо ново
notifications-reminder = Должиш { $amount } во { $project }

friends-title = Пријатели
friends-signedout-title = Покани ги пријателите без линк
friends-add-title = Додај пријател
friends-add-from-project = Додај како пријател
friends-status-friend = Пријатели
friends-status-sent = Испратено
friends-request-sent = Барањето е испратено
friends-no-account-key = Најави се повторно за да управуваш со пријателите на овој уред.
friends-incoming-title = Барања
friends-accept = Прифати
friends-decline = Одбиј
friends-list-title = Моите пријатели
friends-remove = Отстрани
friends-remove-confirm-title = Отстрани пријател
friends-remove-confirm-message = { $email } веќе нема да биде меѓу твоите пријатели, ниту ти меѓу неговите. Секој од вас може подоцна да испрати ново барање.
friends-no-key = Сè уште не е подготвено
friends-key-mismatch = Серверот испрати јавен клуч за твојата сметка што не одговара на твојот приватен клуч. Твојот безбедносен код е скриен, а поканите се исклучени на овој уред: можеби некој манипулира со серверот.
keypair-mismatch = Клучевите што серверот ги испрати за твојата сметка не се совпаѓаат со оние на овој уред. Поканите и промените на клуч се исклучени тука додека не се совпаднат: некој можеби манипулира со серверот.
friends-outgoing-title = Испратени
friends-notify = Испрати порака
friends-notify-message = Преминувам на Counted за нашите заеднички трошоци. Бесплатна регистрација на https://counted.fr со адресата { $email }: таму чека моето барање за пријателство.
friends-notify-copied = Пораката е копирана
friends-notify-copy-failed = Пораката не може да се копира
guests-hint-later = Подоцна
invite-friends-title = Покани пријатели
invite-friends-hint = Клучот на проектот се шифрира за секој пријател на овој уред. Серверот никогаш не го гледа.
invite-friends-empty = Сè уште нема пријатели за покана.
invite-friends-button = Покани
invite-sent = { $count ->
    [one] Поканата е испратена
   *[other] Испратени се { $count } покани
}
invitation-badge = Покана
invitation-to = Приклучи се на „{ $name }“
invitation-to-unnamed = Приклучи се на проект
invitation-unreadable = Оваа покана не може да се отвори на овој уред
invitation-from = Од { $email }
invitation-accept = Приклучи се
invitation-decline = Одбиј

# Participants in the create and edit modals, and the "who are you?" picker - see
# docs/plans/friends.md §11.
participants-you-badge = Ти
participants-others = Други учесници
participants-removed = Отстранети
participant-restore = Врати
participants-duplicate = „{ $name }“ веќе е на листата.
participants-input-label = Додај пријател или внеси име
participants-input-placeholder = Пријател или кое било име
participants-suggest-friend = Пријател · се приклучува како „{ $name }“, добива покана
participants-suggest-not-ready = Пријател · сè уште не е подготвен
participants-suggest-guest = Додај „{ $text }“
participants-suggest-guest-sub = Гостин
participants-friends = Твоите пријатели
participants-all-friends = Сите пријатели
participants-invite-badge = Покани
participants-guest-badge = Гостин
participants-rename = Преименувај: { $name }
participants-remove = Отстрани: { $name }
participants-rename-label = Ново име
participants-rename-save = Зачувај го името
participants-rename-hint = Името што сите го гледаат во овој проект. Поканата сепак оди до { $email }.
participants-invited-badge = Поканет
participants-invited-sub = { $email } · сè уште не е прифатено
participants-invited-pending = Поканата сè уште не е прифатена
participants-unlinked = Не е поврзано со сметка
add-project-create-invite = Создај и покани: { $count }
edit-project-save-invite = Зачувај и покани: { $count }
edit-project-you-are = Во овој проект ти си { $name }
edit-project-no-identity = Сè уште не си избрал(а) кој си
edit-project-switch = Смени
edit-project-choose = Избери
invite-failed = Овие покани не можеа да се испратат: { $emails }
invite-waiting = Овие пријатели мора еднаш да го отворат Counted пред да можат да бидат поканети: { $emails }
key-offer-title = Да се отвори { $name }?
key-offer-body = Доби нов пристап до овој проект. Прифати го ако доаѓа од некој што го познаваш.
key-offer-use = Отвори
invite-again = Покани повторно
friend-picker-title = Додај пријатели
user-selection-invited-hint = { $email } те покани во „{ $project }“.
user-selection-suggested = Предложено
user-selection-suggested-sub = { $email } те додаде под ова име
user-selection-confirm-as = Јас сум { $name }
user-selection-missing = Твоето име го нема? Замоли учесник да те додаде во поставките на проектот.

## Повторливи трошоци

repeat-label = Повторувај
repeat-none = Не се повторува
repeat-weekly = Секоја недела
repeat-biweekly = На секои 2 недели
repeat-monthly = Секој месец
repeat-quarterly = На секои 3 месеци
repeat-yearly = Секоја година
repeat-every-weeks = На секои { $count } нед.
repeat-every-months = На секои { $count } мес.
repeat-every-years = На секои { $count } год.
repeat-custom = Прилагодено…
repeat-every = На секои
repeat-unit-weeks = нед.
repeat-unit-months = мес.
repeat-unit-years = год.
repeat-on-weekday = ден: { $weekday }
repeat-on-day = на { $day }-ти
repeat-on-day-month = на { $day } { $month }
repeat-month-end = Во пократките месеци паѓа на последниот ден.
repeat-ends = Завршува
repeat-ends-never = Никогаш
repeat-ends-on = На датум
repeat-ends-after = По
repeat-fewer = Помалку
repeat-more = Повеќе
repeat-last-on = последен на { $date }
repeat-variable = Износот се менува секој пат
repeat-variable-hint = Секој се додава со последниот износ и се означува „за потврда“.
repeat-done = Готово
repeat-no-end = Без крај
repeat-until = До { $date }
repeat-occurrences = Број на повторувања: { $count }
repeat-offline = Потребна е врска. Самиот трошок сепак може да се додаде.
repeat-foreign = Се повторува како { $amount } { $currency }, претворено еднаш по денешниот курс. Ќе добиеш предупредување ако курсот се промени за повеќе од 5 %.
repeat-backfill = Почнува во минатото. Трошоци додадени сега: { $count }.
add-and-repeat = Додај и повторувај
weekday-1 = понеделник
weekday-2 = вторник
weekday-3 = среда
weekday-4 = четврток
weekday-5 = петок
weekday-6 = сабота
weekday-7 = недела
recurring-title = Повторливи трошоци
recurring-strip = Повторливи трошоци: { $count }
recurring-next = Следен: { $name }, { $date }
recurring-to-confirm = За потврда: { $count }
recurring-per-month = Месечно, околу
recurring-your-share = Твојот удел
recurring-active = Активни
recurring-paused = Паузирани
recurring-finished = Завршени
recurring-paid-by = плаќа { $name }
recurring-next-on = Следен на { $date }
recurring-progress = { $done } од { $total }
recurring-rate-badge = Курсот се смени за { $percent } %
recurring-empty = Сè уште ништо не се повторува. Избери „Повторувај“ кога додаваш трошок: кирија, претплати, сметки.
recurring-next-ones = Следни
recurring-added-so-far = Досега додадени
recurring-set-up-by = Создаде
recurring-pause = Паузирај
recurring-resume = Продолжи
recurring-stop = Запри го повторувањето
recurring-stop-title = Да се запре „{ $name }“?
recurring-stop-message = Нема повеќе да се повторува. Веќе додадените трошоци остануваат.
recurring-resume-title = Да продолжи „{ $name }“?
recurring-resume-message = Следен на { $date }. Датумите пропуштени за време на паузата не се додаваат.
recurring-edit-title = Уреди повторлив трошок
recurring-edit-banner = Промените важат од { $date }. Веќе додадените трошоци остануваат какви што се.
recurring-next-on-label = Следен на
recurring-next-too-early = Следниот датум мора да биде по последниот веќе додаден трошок.
recurring-use-stop = За да го завршиш, користи „Запри го повторувањето“ на повторливиот трошок.
recurring-drift = Курсот на { $currency } се сменил за { $percent } % од создавањето. Секој сè уште се додава како { $amount } { $project_currency } (1 { $currency } = { $rate }). По денешниот курс би бил { $today_amount } { $project_currency }.
recurring-use-rate = Користи го денешниот курс
recurring-keep = Задржи { $amount } { $currency }
recurring-added = Додадени повторливи трошоци: { $count }
recurring-blocks-removal = { $name } сè уште не може да се отстрани: дел е од { $rules }. Извади го { $name } од нив или запри ги, па зачувај повторно.
history-recurring-added = Автоматски додадено: { $name } ({ $date })
history-recurring-created = Поставен повторлив трошок: { $name }
history-recurring-edited = Уреден повторлив трошок: { $name }
history-recurring-paused = Паузиран повторлив трошок: { $name }
history-recurring-resumed = Продолжен повторлив трошок: { $name }
history-recurring-stopped = Запрен повторлив трошок: { $name }
occurrence-recurring = Повторлив трошок
occurrence-auto = Автоматски додадено од повторлив трошок.
occurrence-auto-next = Автоматски додадено од повторлив трошок. Следен на { $date }.
occurrence-auto-stopped = Автоматски додадено од повторлив трошок што оттогаш е запрен.
occurrence-manage = Управувај
estimate-badge = За потврда
planned-badge = Планирано
catch-up-add = Додај { $day }
evening-reminder-offer = Потсетник во { $time }?
evening-reminder-no = Не, фала
evening-reminder-yes = Да
evening-reminder-title = Вечерен потсетник
evening-reminder-time = Време на потсетникот
evening-reminder-text = Некој трошок денес?
category-parts-title = Повеќе категории
category-parts-single = Само една
category-parts-add = Категорија
category-parts-too-much = Категориите заедно го достигнуваат или надминуваат целиот износ.
category-parts-row = { $category } · { $count } категории
wallets-title = Картички и сметки
wallets-unspecified = Не е наведено
wallets-groups = Групи
wallets-error-too-many = Најмногу осум: прво архивирај една.
wallet-sheet-title = Картичка или сметка
wallet-deferred = Одложено задолжување
wallet-debit-day = Задолжување на
wallet-debit-on = Задолжување на { $day } { $month }
wallet-paid-with = Платено со
wallet-archive = Архивирај
wallets-offline = Картичките и сметките се управуваат само онлајн. Поврзи се повторно и обиди се пак.
wallets-error-name = Дај име.
wallets-error-missing = Ова во меѓувреме се промени. Затвори и обиди се пак.
history-wallet-added = Додадена картичка или сметка: { $name }
history-wallet-edited = Изменета картичка или сметка: { $name }
history-wallet-archived = Архивирана картичка или сметка: { $name }
expense-pending = Во чекање
estimate-title = Износ за потврда.
estimate-body = Додадено со претходниот износ. Внеси го вистинскиот кога ќе го дознаеш.
estimate-confirm = Потврди износ
apply-to = Примени на
apply-this-only = Само овој трошок
apply-and-next = Овој и следните
apply-and-next-hint = Повторливиот трошок се менува од { $date }
apply-rule-failed = Трошокот е зачуван, но повторливиот трошок не е променет.
occurrence-delete-message = „{ $name }“ од { $date } ќе биде трајно избришан. Повторувањето продолжува и овој датум нема да се врати.
occurrence-delete-one = Избриши го само овој
occurrence-delete-stop = Избриши и запри го повторувањето
error-recurring-clock = Часовникот на овој уред брза. Провери датум и време.
error-recurring-not-found = Овој повторлив трошок повеќе не постои.
error-recurring-stale = Некој во меѓувреме го смени овој повторлив трошок. Повторно е вчитан: провери го и зачувај повторно.
error-too-many-recurring = Овој проект веќе има 50 повторливи трошоци. Запри еден што повеќе не ти треба за да додадеш нов.
error-user-in-recurring = Овој учесник е дел од повторлив трошок. Прво извади го оттаму или запри го трошокот.

home-owed-to-you = Ти должат
home-you-owe = Должиш
home-details-show = Детали
home-details-hide = Скриј детали
home-all-settled = Сè е подмирено
home-pay = Плати
home-remind = Потсети
home-remind-message = Мал потсетник: во { $project } сè уште има неподмирени враќања.
home-remind-sent = Потсетникот е испратен
home-row-owed = ти должат
home-row-owe = должиш
home-row-settled = Подмирено
home-row-quits = Кај тебе подмирено
home-row-pending =
    { $count ->
        [one] { $count } враќање на чекање
       *[other] { $count } враќања на чекање
    }
home-totals-partial = Без проекти без девизен курс
error-account-key-changed = Клучот на твојата сметка е сменет на друг уред. Најави се повторно за да продолжиш.
settings-security = Безбедност
settings-change-password-hint = Твоите проекти и податоци остануваат исти. Твоите други уреди се одјавуваат.
change-password-title = Промени ја лозинката
change-password-current = Тековна лозинка
change-password-new = Нова лозинка
change-password-confirm = Потврди ја новата лозинка
change-password-mismatch = Двете нови лозинки не се совпаѓаат.
change-password-submit = Промени лозинка
change-password-submitting = Се менува…
change-password-done = Лозинката е сменета. Твоите други уреди се одјавени.
error-rotation-incomplete = Твојата сметка се промени во меѓувреме. Обиди се повторно.
error-key-lifecycle-unavailable = Сѐ уште не е достапно: прво сите треба да ја имаат најновата верзија на апликацијата.
compromised-title = Промени лозинка и клучеви
compromised-body = Твојата лозинка и клучевите на сметката се заменуваат, а сите други уреди се одјавуваат. Пријателите ќе видат дека твојот безбедносен код се менува: споредете го повторно.
compromised-switch = Мојата лозинка можеби е откриена
compromised-switch-hint = Ги заменува и клучевите на твојата сметка.
compromised-recovery-note = Ќе добиеш нов клуч за враќање.
compromised-submit = Замени лозинка и клучеви
compromised-done = Лозинката и клучевите на сметката се заменети. Замоли ги пријателите да го споредат твојот нов безбедносен код.
friends-code-matches = Кодот се совпаѓа
friends-code-trusted = Кодот е потврден.
settings-recovery-key = Клуч за враќање
settings-recovery-key-pending = Нов клуч го заменува на { $when }. Не беше ти? Откажи со тековниот клуч.
settings-recovery-key-pending-new = Твојот нов клуч важи од { $when }.
recovery-key-cancel-replacement = Откажи го новиот клуч
recovery-key-title = Твојот клуч за враќање
recovery-key-body = Запиши го или зачувај го таму каде што само ти имаш пристап. Counted не може повторно да го прикаже ниту да го врати наместо тебе.
recovery-key-copy = Копирај
recovery-key-copied = Копирано
recovery-key-save = Зачувај како датотека
recovery-key-print = Печати
recovery-key-next = Продолжи
recovery-key-confirm-last = За да провериш дали клучот е правилно копиран, внеси ги неговите последни 4 знаци.
recovery-key-confirm-mismatch = Знаците не се совпаѓаат. Провери ги и обиди се повторно.
recovery-key-password-body = Внеси ја лозинката за да го зачуваш клучот во сметката.
recovery-key-submit = Зачувај го клучот
recovery-key-done = Клучот за враќање е зачуван.
recovery-key-replacement-done = Новиот клуч е зачуван. Го заменува тековниот за 72 часа; дотогаш тековниот сѐ уште работи.
recovery-key-field = Клуч за враќање
recovery-key-file-intro = Клуч за враќање на Counted
recovery-key-cancel-done = Новиот клуч е откажан.
recovery-check-body = Внеси или залепи го твојот клуч за враќање еднаш.
recovery-check-open-file = Отвори датотека
recovery-check-done = Готово
compromised-new-key = Зачувај го новиот клуч за враќање сега: го заменува стариот.
pending-reset-title = Побарано ресетирање
pending-reset-body = Стапува на сила на { $when }. Не беше ти? Откажи со својата лозинка.
pending-reset-cancel = Откажи го ресетирањето
pending-reset-cancelled = Ресетирањето е откажано.
undelivered-notice-title = Безбедносната е-порака не е испратена
undelivered-password-changed = Твојата лозинка е променета
undelivered-recovery-key-set = Создаден е клуч за враќање
undelivered-recovery-key-replacement = Побаран е нов клуч за враќање
undelivered-reset-requested = Побарано е ресетирање на сметката
undelivered-reset-cancelled = Ресетирањето е откажано
undelivered-account-recovered = Сметката е вратена
undelivered-reset-undone = Сметката е вратена во претходната состојба
undelivered-account-disabled = Сметката е деактивирана
login-forgot = Заборавена лозинка?
forgot-title = Заборавена лозинка
forgot-body = Внеси ја е-поштата. Ако има сметка, испраќаме врска за избор на нова лозинка.
forgot-submit = Испрати ја врската
forgot-sent = Ако оваа адреса има сметка, врската е на пат. Истекува за 24 часа.
reset-title = Врати ја својата сметка
reset-with-key-body = Внеси го клучот за враќање и нова лозинка: сѐ се враќа како што беше.
reset-submit-key = Врати ја мојата сметка
reset-no-key = Го немам клучот за враќање
reset-without-key-title = Ресетирај без клуч за враќање
reset-without-key-body = Твојата сметка почнува одново со нова лозинка за 72 часа. Проектите се враќаат од твоите уреди и врските за споделување; поставките, податоците за плаќање и кодовите на пријатели не. Дотогаш тековната лозинка работи и може да го откаже ресетирањето.
reset-name = Твоето име
reset-submit-request = Ресетирај ја мојата сметка
reset-requested = Готово. Новата лозинка работи од { $when }. Дотогаш тековната лозинка работи и може да откаже.
reset-pending-already = Веќе чека ресетирање до { $when }. Ново барање ги почнува 72-та часа одново.
recovered-done = Сметката ти е вратена. Другите уреди се одјавени.
session-ended = Сесијата заврши. Најави се повторно: твоите проекти сè уште се тука.
login-reset-undoable = Оваа лозинка беше заменета со ресетирање во последните 30 дена. Ако не си го побарал, поништи го: сметката се враќа каква што беше.
login-undo-reset = Поништи го ресетирањето
reset-undone = Ресетирањето е поништено. Сметката е како порано.
error-reset-pending = Новата лозинка работи кога ресетирањето ќе стапи на сила, 72 часа по барањето.
error-reset-blocks-key-change = Ресетирање на оваа сметка чека. Оваа промена повторно ќе работи кога ресетирањето ќе стапи во сила или ќе биде откажано.
error-account-disabled = Оваа сметка беше избришана кратко по ресетирање и чека да биде избришана. Претходната лозинка сѐ уште може да го поништи ресетирањето.
error-deletion-held = Има нулирање или промена на клуч во исчекување. За да избришеш сега, внеси го клучот за обновување што го имаше пред тоа.
error-recovery-key-invalid = Овој клуч за враќање не ја отвора оваа сметка.
error-recovery-key-held = Овој нов клуч сè уште не е активен.
error-project-key-required = Овој проект има потреба од својот клуч. Отвори го повторно од врската за споделување.
names-or = { $first } или { $last }
participants-admin-badge = Админ
edit-project-succession = Ако во проектот не остане ниеден админ, улогата ја презема членот со сметка што е најдолго во проектот.
member-sheet-account = Член со сметка
member-actions = Дејства: { $name }
member-make-admin = Додели улога на админ
member-make-admin-hint = Ќе може да го смени клучот на проектот и да отстрани некого.
member-made-admin = { $name } сега има улога на админ.
group-security = Безбедност на проектот
group-security-admin = Безбедност на проектот · имаш улога на админ
group-rotate = Смени го клучот на проектот
group-rotate-hint = Ако врската на проектот протекла: тие што ја имаат старата врска го губат пристапот до проектот.
group-remove = Отстрани некого од проектот
group-remove-hint = Го одзема пристапот и истовремено го менува клучот.
group-admins-only = Само за админи.
group-admins-only-account = Само за админи, кои имаат сметка.
group-ask-admin = Прашај го админот на проектот: { $names }.
group-ask-admins = Прашај ги админите на проектот: { $names }.
group-ask-an-admin = Прашај некој од админите на проектот.
group-with-account = Со сметка
group-free = Бесплатно
group-sign-in-hint = Админ на проектот ({ $names }) потоа може да ти ја додели улогата.
group-sign-in-hint-any = Админ на проектот потоа може да ти ја додели улогата.
group-no-admin = Овој проект нема админ, па неговиот клуч не може да се смени.
group-hide = Скриј некого
group-hide-hint = Ја крие личноста од листите без да ѝ го одземе пристапот: врската и клучот сè уште работат.
group-recreate-hint = Овој проект нема админ. За да отстраниш некого, создај нов проект.
group-recreate = Создај нов проект
group-no-admin-yet = Овој проект сè уште нема админ.
group-creator-hint = Само ти можеш да станеш админ на овој проект, ако создадеш сметка.
group-creator-elsewhere-hint = Само личноста што го создаде проектот може да стане негов админ, ако создаде сметка. Инаку, создај нов проект за да отстраниш некого.
member-revoke-admin = Одземи ја улогата на админ
member-revoke-admin-hint = Повеќе нема да може да го менува клучот на проектот ниту да отстранува никого.
member-revoked-admin = { $name } повеќе нема улога на админ.
member-step-down = Престани да бидеш админ
member-step-down-hint = Повеќе нема да можеш да го менуваш клучот на проектот ниту да отстрануваш никого.
member-stepped-down = Повеќе немаш улога на админ.
member-remove = Отстрани од проектот
member-remove-hint = Го менува клучот на проектот: { $name } нема да може да чита ништо ново.
member-hide = Скриј од листите
error-user-not-admin = Овој член не е админ.
error-creator-proof-invalid = Овој уред не го создаде овој проект.
error-project-has-admin = Овој проект веќе има админ.
error-stale-rev = Ова во меѓувреме е сменето на друг уред. Обиди се повторно.
error-rev-required = За да ја зачуваш оваа промена, потребна е понова верзија на апликацијата. Ажурирај ја апликацијата.
participants-reloaded = Некој во меѓувреме ги смени учесниците. Повторно се вчитани: провери ги и зачувај повторно.
participants-reload-unreadable = Некои учесници не може да се прочитаат на овој уред, па промените на учесниците не се зачувани. Отвори го проектот повторно.
error-not-project-admin = Ова можат да го направат само админите на проектот.
error-user-not-claimed = Ова лице нема сметка, па не може да биде админ.
error-project-key-rotated = Клучот на проектот е сменет. Побарај ја новата врска од член.
error-project-rotating = Клучот на проектот се менува. Обиди се повторно за момент.
error-rotation-expired = Смената на клучот траеше предолго и е откажана. Почни одново.
error-rotation-rows-changed = Проектот се промени за време на смената на клучот. Почни одново.
project-rotated-title = Веќе немаш пристап до овој проект
project-rotated-body = Клучот на овој проект е сменет од админот. Побарај ја новата врска од админот.
store-locked-title = Твоите зачувани податоци се заклучени
store-locked-body = Counted не можеше да ги отвори податоците зачувани на овој телефон. Отклучи го телефонот, па обиди се повторно.
store-lost-title = Овој телефон го изгуби клучот за своите податоци
store-lost-body = Counted повеќе не може да ги отвори податоците зачувани на овој телефон. Ресетирај го за да почнеш одново: проектите зачувани на твојата сметка се враќаат кога ќе се најавиш.
store-retry = Обиди се повторно
store-reset = Ресетирај го овој телефон
store-reset-warning = Проектите што не се зачувани на сметка ќе бидат засекогаш изгубени.
store-reset-confirm = Ресетирај и изгуби ги
store-memory-title = Овој телефон не може да ги заштити твоите податоци
store-memory-body = Counted не зачувува ништо на него. Најави се секогаш кога ја отвораш апликацијата и твоите проекти се тука.
set-aside-title = Пронајдени проекти што недостасуваат: { $count }
set-aside-delete-title = Да се избришат овие проекти?
set-aside-delete-message = Овој уред ќе ги изгуби засекогаш.
project-rotated-open-link = Отвори врска
rotation-remove-title = Да се отстрани ли { $name } од проектот?
rotation-rotate-title = Да се смени ли клучот на проектот?
rotation-remove-body = Отстранувањето член значи нов клуч. Новата врска треба да се сподели со луѓето без сметка.
rotation-rotate-body = Со старата врска веќе нема да има пристап до проектот. Новата врска треба да се сподели со луѓето без сметка.
rotation-boxed =
    { $count ->
        [0] Ниеден друг член нема автоматски да го добие клучот
        [one] { $count } член автоматски ќе го добие клучот
       *[other] { $count } членови автоматски ќе го добијат клучот
    }
rotation-by-link-title = Луѓе на кои треба да им ја испратиш новата врска
rotation-by-link-hint = Овие луѓе немаат сметка. Ќе им ја испратиш врската веднаш потоа.
rotation-names-and = { $first } и { $last }
rotation-names-and-others = { $names } и уште { $count }
rotation-confirm-remove = Отстрани и смени го клучот
rotation-confirm-rotate = Смени го клучот
claims-reset = Ресетирај кој кој е
claims-reset-title = Ресетирање на кој кој е?
claims-reset-body = Секој член повторно го потврдува својот учесник.
claims-reset-first = Прво ресетирај кој кој е
claims-unsynced = Се чека синхронизација
claims-readable = Кој кој е повторно се чита
rotation-sealed =
    { $count ->
        [one] { $shown } ставка повторно шифрирана
       *[other] { $shown } ставки повторно шифрирани
    }
rotation-done-title = Новиот клуч е активен
rotation-done-removed = { $name } веќе не е дел од проектот.
rotation-done-rotated = Клучот на проектот е сменет.
rotation-done-boxed =
    { $count ->
        [0] Ниеден друг член не го доби клучот автоматски.
        [one] { $count } член автоматски го доби клучот.
       *[other] { $count } членови автоматски го добија клучот.
    }
rotation-new-link =
    { $count ->
        [0] Нова врска до проектот
        [one] Нова врска за испраќање · { $count } човек без сметка
       *[other] Нова врска за испраќање · { $count } луѓе без сметка
    }
rotation-link-renewed = Врската е успешно обновена.
security-securing = Се обезбедува…
login-securing-finish = Заврши на уредот што го користеше.
login-securing-recovery = Користи клуч за враќање
login-securing-reset = Ресетирај лозинка
security-recovery-check = За проверка
fault-title = Проблем со серверот
fault-waiting = Чекање
fault-ask-link = Побарај линк
fault-replace-keys = Замени клучеви
fault-ask-message = Можеш ли пак да ми го пратиш линкот за „{ $name }“?
fault-to-redo = За повторување
fault-redo-remove = Отстрани: { $name }
manifest-key-change = Клучот се менува
manifest-member-check = Се чека член
history-key-changed = Клучот на проектот е сменет
history-member-removed = { $name } веќе не е дел од проектот
history-claim-converted = Ажурирана врска со сметка: { $name }
project-rotated-row-hint = Клучот е сменет. Побарај ја новата врска.

## Settings and Friends redesign (docs/plans/friends-settings-redesign.md)
settings-group-sharing = Споделување
settings-group-help = Помош и информации
settings-recovery-key-created = Создаден
settings-recovery-key-missing = Треба да се создаде
settings-recovery-key-replacing = Замената е во тек
settings-password = Лозинка
settings-recovery-key-footnote = Без клуч за враќање, заборавената лозинка ги брише твоите претпочитања, податоците за плаќање и кодовите на пријателите.
erase-device-row = Избриши го овој уред
erase-device-row-hint = Те одјавува и ги брише податоците зачувани на овој уред.
account-delete-hint = Веднаш и трајно.
settings-open-source = Отворен код, AGPL-3.0
settings-upsell-short = Без сметка, твоите проекти остануваат на овој уред. Со сметка те следат насекаде, шифрирани.
settings-locked-group = Со сметка
settings-locked-payment-short = Го гледаат тие што ти должат
payment-methods-title = Начини на плаќање
payment-methods-row-hint = Споделени со твоите пријатели
payment-methods-intro = Споделени со твоите пријатели. Шифрирани со твојата сметка.
payment-methods-footnote = Начинот на плаќање се споделува (макс. 20) со членовите на твоите проекти во картичката Порамнување.
payment-method-shared-pill = Споделен
payment-method-share-groups = Сподели во своите групи
payment-method-label-optional = Име (по избор)
payment-method-delete-confirm-title = Да се избрише овој начин на плаќање?
payment-method-delete-confirm-message = { $name } веќе нема да се прикажува во твоите проекти.
payment-methods-empty-title = Нема начин на плаќање
payment-methods-empty-body = Додај го својот IBAN или апликација за плаќање: ќе го гледаат тие што ти должат.
payment-method-masked = { $kind } што завршува на { $last }
friends-to-check = За проверка
friends-code-changed-row = Неговиот код е сменет
friends-own-code = Твојот безбедносен код
friends-own-code-hint = Пријателите го гледаат овој код кога ќе ја отворат твојата страница. Ако е ист и кај нив, навистина те покануваат тебе.
friends-received = Примени
friends-received-on = Примено на { $date }
friends-pending = Во чекање
friends-from-project = Од проект
friends-accept-label = Прифати го барањето од { $email }
friends-decline-label = Одбиј го барањето од { $email }
friends-send = Испрати
friends-sent-hint = Сè уште нема сметка? Кажи му: пораката го поканува да се регистрира со оваа адреса.
friends-add-shares = Оваа личност ќе ги види твоето име и адреса: { $name }, { $email }
friends-shared-projects = Заеднички проекти
friends-shared-count = { $count ->
    [one] { $count } заеднички проект
   *[other] { $count } заеднички проекти
}
friends-shared-all = Прикажи ги сите
friends-name-pending = Сè уште нема име
settings-name-title = Твоето име
name-shared-hint = Пријателите го гледаат ова име
name-not-shown = Ова име не може да се прикаже. Смени го.
friends-mail-checkbox = Испрати и покана по е-пошта
friends-mail-helper = Е-поштата не е шифрирана од крај до крај и ќе ја обработува нашиот провајдер. Твојата адреса ќе се појави во испратената порака.
friends-mail-learn-more = Дознај повеќе
friends-sent-mail-hint = Counted испраќа е-пошта на оваа адреса, освен ако неодамна добила покана или се одјавила.
friends-sent-private-hint = Ништо не го напушти шифрирањето.
friends-add-another = Додај уште некого
unsubscribe-title = Покани по е-пошта
unsubscribe-body = Да се запрат сите покани по е-пошта од Counted до оваа адреса? Пријателите сепак можат да те поканат во апликацијата.
unsubscribe-kept = За да се почитува овој избор, Counted чува отпечаток од адресата, никогаш самата адреса.
unsubscribe-confirm = Никогаш не ми праќај покани по е-пошта
unsubscribe-done = Готово. Counted повеќе нема да праќа покани по е-пошта до оваа адреса.
friends-their-code = Неговиот безбедносен код
friends-code-compare-hint = Прочитајте го заедно. Тој мора да го гледа истиот код на врвот на својата страница Пријатели.
friends-no-key-hint = Сè уште не е подготвено: неговиот клуч се создава следниот пат кога ќе го отвори Counted. Дотогаш не можеш да го поканиш.
friends-remove-row = Отстрани од моите пријатели
friends-new-code = Нов код
friends-key-changed-hint-short = Проверете го овој код заедно, надвор од оваа апликација. Дотогаш поканите со него се блокирани.
friends-kem-changed-title = Неговиот клуч е заменет
friends-kem-changed-body = Пост-квантниот дел од неговиот клуч се смени, но неговиот код не. Заштитата на сметка ги менува двете, па можеби некој го подметнал овој клуч. Поканите со него остануваат блокирани.
friends-kem-changed-hint = Можеш да го отстраниш, па да испратиш ново барање: неговиот клуч ќе биде повторно закачен.
friends-key-unsigned-body = Неговите клучеви не одговараат на неговиот код. Поканите со него остануваат блокирани.
friends-compare-again = Спореди повторно
friends-verified = Потврдено
friends-verified-hint = Секоја промена на клучот ќе те замоли повторно да споредиш.
friends-qr = QR код
friends-qr-scan = Скенирај го QR
friends-qr-match = Кодовете се совпаѓаат
friends-qr-mark = Означи како потврдено
friends-qr-mismatch = Кодовете се различни
friends-qr-none = Не е пронајден код
friends-pending-sheet = Барањето е испратено, во чекање.
friends-withdraw-row = Откажи го барањето
friends-empty-title = Сè уште нема пријатели
friends-empty-body = Додај некого преку е-пошта, па покани го во проект без споделување линк.
friends-requests-empty-title = Нема барања
friends-requests-empty-body = Барањата што ги примаш и испраќаш се појавуваат тука.
friends-code-hidden = Твојот код е скриен.
friends-code-hidden-body = Клуч испратен за твојата сметка не одговара на овој уред. Поканите се исклучени тука.

### Link preview

share-preview-title = Нашите трошоци на Counted
share-preview-description = Отвори ја врската за да ги видиш трошоците и кој колку должи. Без сметка, шифрирано на твојот уред.

### Currency names

currency-EUR = Евро
currency-AED = Дирхам на Обединети Арапски Емирати
currency-AFN = Авганистански авгани
currency-ALL = Албански лек
currency-AMD = Ерменски драм
currency-AOA = Анголска кванза
currency-ARS = Аргентински пезос
currency-AUD = Австралиски долар
currency-AWG = Арубиски флорин
currency-AZN = Азербејџански манат
currency-BAM = Босанско-херцеговска конвертибилна марка
currency-BBD = Барбадоски долар
currency-BDT = Бангладешка така
currency-BHD = Бахреински динар
currency-BIF = Бурундиски франк
currency-BMD = Бермудски долар
currency-BND = Брунејски долар
currency-BOB = Боливиски боливиано
currency-BRL = Бразилски реал
currency-BSD = Бахамски долар
currency-BTN = Бутански нгултрум
currency-BWP = Боцванска пула
currency-BYN = Белоруска рубља
currency-BZD = Белизиски долар
currency-CAD = Канадски долар
currency-CDF = Конголски франк
currency-CHF = Швајцарски франк
currency-CLP = Чилеански пезос
currency-CNY = Кинески јуан
currency-COP = Колумбиски пезос
currency-CRC = Костарикански колон
currency-CUP = Кубански пезос
currency-CVE = Зелено’ртски ескудо
currency-CZK = Чешка круна
currency-DJF = Џибутски франк
currency-DKK = Данска круна
currency-DOP = Доминикански пезос
currency-DZD = Алжирски динар
currency-EGP = Египетска фунта
currency-ERN = Еритрејска накфа
currency-ETB = Етиописки бир
currency-FJD = Фиџиски долар
currency-FKP = Фолкландска фунта
currency-GBP = Британска фунта
currency-GEL = Грузиски лари
currency-GHS = Гански седи
currency-GIP = Гибралтарска фунта
currency-GMD = Гамбиски даласи
currency-GNF = Гвинејски франк
currency-GTQ = Гватемалски кветцал
currency-GYD = Гвајански долар
currency-HKD = Хонгконшки долар
currency-HNL = Хондурска лемпира
currency-HTG = Хаитски гурд
currency-HUF = Унгарска форинта
currency-IDR = Индонезиска рупија
currency-ILS = Израелски нов шекел
currency-INR = Индиска рупија
currency-IQD = Ирачки динар
currency-IRR = Ирански риал
currency-ISK = Исландска крона
currency-JMD = Јамајкански долар
currency-JOD = Јордански динар
currency-JPY = Јапонски јен
currency-KES = Кениски шилинг
currency-KGS = Киргистански сом
currency-KHR = Камбоџиски рел
currency-KMF = Коморски франк
currency-KPW = Северно корејски вон
currency-KRW = Јужно корејски вон
currency-KWD = Кувајтски динар
currency-KYD = Кајмански долар
currency-KZT = Казахстанска тенга
currency-LAK = Лаоски кип
currency-LBP = Либанска фунта
currency-LKR = Шриланканска рупија
currency-LRD = Либериски долар
currency-LSL = Лесотско лоти
currency-LYD = Либијски динар
currency-MAD = Марокански дирхам
currency-MDL = Молдавски леу
currency-MGA = Малагасиски ариари
currency-MKD = Македонски денар
currency-MMK = Мјанмарски киат
currency-MNT = Монголиски тугрик
currency-MOP = Макао патака
currency-MRU = Мавританска угија
currency-MUR = Мавританска рупија
currency-MVR = Малдивска руфија
currency-MWK = Малависка квача
currency-MXN = Мексикански пезос
currency-MYR = Малезиски рингит
currency-MZN = Мозамбиски метикал
currency-NAD = Намибиски долар
currency-NGN = Нигериска наира
currency-NIO = Никарагванска кордоба
currency-NOK = Норвешка круна
currency-NPR = Непалска рупија
currency-NZD = Новозеландски долар
currency-OMR = Омански риал
currency-PAB = Панамска балбоа
currency-PEN = Перуански сол
currency-PGK = Папуа новогвинејска кина
currency-PHP = Филипински пезос
currency-PKR = Пакистанска рупија
currency-PLN = Полска злота
currency-PYG = Парагвајска гуарана
currency-QAR = Катарски риал
currency-RON = Романски леу
currency-RSD = Српски динар
currency-RUB = Руска рубља
currency-RWF = Руандски франк
currency-SAR = Саудиски ријал
currency-SBD = Соломонски долар
currency-SCR = Сејшелска рупија
currency-SDG = Суданска фунта
currency-SEK = Шведска круна
currency-SGD = Сингапурски долар
currency-SHP = Фунта на Света Елена
currency-SLE = Сиералеонско леоне
currency-SOS = Сомалијски шилинг
currency-SRD = Суринамски долар
currency-SSP = Јужносуданска фунта
currency-STN = Добра на Сао Томе и Принсипе
currency-SVC = Салвадорски колон
currency-SYP = Сиријска фунта
currency-SZL = Свазилендски лиланген
currency-THB = Таи бат
currency-TJS = Таџикистански сомони
currency-TMT = Туркменист. манат
currency-TND = Тунизиски динар
currency-TOP = Тонганска панга
currency-TRY = Турска лира
currency-TTD = Долар на Тринидад и Тобаго
currency-TWD = Тајвански нов долар
currency-TZS = Танзаниски шилинг
currency-UAH = Украинска хривнија
currency-UGX = Угандиски шилинг
currency-USD = Американски долар
currency-UYU = Уругвајски пезос
currency-UZS = Узбекистански сом
currency-VES = Венецуелски боливар
currency-VND = Виетнамски донг
currency-VUV = Ванатски вату
currency-WST = Самоанска тала
currency-XAF = Централноафрикански франк
currency-XCD = Источнокарипски долар
currency-XCG = Caribbean Guilder
currency-XOF = Западноафрикански франк
currency-XPF = ЦФП франк
currency-YER = Јеменски риал
currency-ZAR = Јужноафрикански ранд
currency-ZMW = Замбијска квача
currency-ZWG = Zimbabwe Gold
badges-title = Мои значки
badges-row-count = { $earned } од { $total }
badges-collection = Моја колекција
badges-family-discovery = Откривање
badges-family-security = Безбедност
badges-family-together = Заедно
badges-family-personal = Мои трошоци
badges-show = Прикажувај значки
badges-show-hint = Колекцијата и пораките „Освоена значка“
badges-private = Никој друг не ги гледа овие значки. Се пресметуваат на твојот уред и не отклучуваат ништо.
badges-earned-toast = Освоена значка: { $name }.
badges-earned-on = Освоена на { $date }
badges-locked = Сѐ уште не е освоена
badge-premier-ticket = Прва сметка
badge-premier-ticket-how = Скенирај сметка за да пополниш трошок.
badge-touriste = Патување
badge-touriste-how = Додај трошок во валута различна од валутата на проектот, на пример во Мои трошоци.
badge-recurrent = Повторување
badge-recurrent-how = Создај трошок што се повторува.
badge-demenagement = Преселба
badge-demenagement-how = Увези проект од Tricount.
badge-archiviste = Архива
badge-archiviste-how = Извези проект како CSV или JSON.
badge-hors-ligne = Офлајн
badge-hors-ligne-how = Измени проект без врска: измената се испраќа штом повторно си на интернет.
badge-sur-mesure = По мерка
badge-sur-mesure-how = Создај сопствена категорија.
badge-cle-de-secours = Резервен клуч
badge-cle-de-secours-how = Зачувај го клучот за враќање: со него ги враќаш проектите ако ја заборавиш лозинката.
badge-code-verifie = Проверен код
badge-code-verifie-how = Потврди го безбедносниот код на пријател по промена на клучот.
badge-cle-changee = Сменет клуч
badge-cle-changee-how = Смени го првиот клуч на проект.
badge-a-plusieurs = Во друштво
badge-a-plusieurs-how = Некој се приклучува на твој проект со сопствена сметка.
badge-premier-ami = Прво пријателство
badge-premier-ami-how = Додај некого за пријател.
badge-coordonnees-partagees = Споделени податоци
badge-coordonnees-partagees-how = Сподели начин на плаќање со пријателите.
badge-premier-budget = Прв буџет
badge-premier-budget-how = Постави буџет во Мои трошоци.
badge-budget-tenu = Почитуван буџет
badge-budget-tenu-how = Остани под сите свои буџети цел месец во Мои трошоци.
badges-shown = Прикажана значка
badges-shown-none = Нема
badges-shown-hint = Видлива за другите членови на твоите заеднички проекти. Стандардно нема.
badge-premiere-heure = Од почеток
badge-premiere-heure-how = Сметката е создадена пред 1 јануари 2027.
badge-anniversaire = Годишнина
badge-anniversaire-how = Години на Counted: { $years }
badge-shown-note = Не кажува ништо за доверливоста на никого и не дава права во проектот.
members-title = Членови
members-hint = Допри значка за детали.
members-add = Додај
members-share-link = Сподели линк
members-add-confirm = Додај { $count }
members-added = { $count ->
    [one] Член додаден
   *[other] { $count } члена додадени
}
members-add-friend = Пријател

# First project (docs/plans/onboarding-ux.md)
onboarding-question = Од каде да почнеш?
onboarding-share = Сподели со пријатели
onboarding-track = Следи ги своите трошоци
personal-signedout-title = Твоите трошоци, само за тебе
personal-signedout-line = Во бесплатна, шифрирана сметка.
personal-signedout-login = Веќе имам сметка
me-sign-in-title = Најави се повторно
me-sign-in-line = За да ги отвориш твоите трошоци на овој уред.
me-restart = Почни одново
add-project-currency-fixed = Се определува при создавањето.
add-project-next = Следно
add-project-people-title = Учесници
add-project-me-placeholder = Твоето име
participants-with = Со
participants-guest-name = Име
participants-from-friends = Од моите пријатели
project-invite-title = Покани ги учесниците

santa-title-tag = Таен Дедо Мраз: бесплатна ждрепка без е-пошта · Counted
santa-meta-description = Организирај Таен Дедо Мраз (Secret Santa) за 2 минути: бесплатна ждрепка без сметка и без е-пошта, парови за избегнување и линк за секого.
santa-h1 = Организатор за Таен Дедо Мраз
santa-subtitle = Бесплатно извлекување имиња за 2 минути.
santa-chip-no-email = Без е-пошта
santa-chip-no-account = Без сметка
santa-chip-nothing-stored = Ништо не се чува
santa-app-link = Апликацијата
santa-step-event = 1 · Настанот
santa-step-people = 2 · Учесниците
santa-step-draw = 3 · Ждрепката
santa-event-name = Име
santa-event-name-placeholder = Семеен Божиќ
santa-event-date = Датум
santa-event-budget = Буџет
santa-event-budget-placeholder = 1.500 ден.
santa-rules = Упатства за сите
santa-optional = (по избор)
santa-rule-main = Рачна изработка
santa-rule-occasion = Може и половно
santa-rule-devine = Погоди кој што подарил
santa-rule-emballage = Пакување за повеќекратна употреба
santa-rule-mot = Додај кратка порака
santa-rule-other = Нешто друго? (пр. тема: ретро)
santa-next = Следно
santa-back = Назад
santa-local-note = Ништо не го напушта твојот прелистувач: ждрепката се прави на твојот уред.
santa-organiser-in = И јас учествувам
santa-organiser-name = Твоето име
santa-me = (јас)
santa-add-person = Додај име
santa-add = Додај
santa-remove = Отстрани { $name }
santa-pairs = Парови за избегнување
santa-pairs-hint = Овие двајца нема да се извлечат еден со друг.
santa-pair = { $a } и { $b }
santa-pair-add = Додај
santa-pair-remove = Отстрани го парот
santa-min-people = Најмалку { $count } луѓе.
santa-problem-event = Дај име на настанот.
santa-problem-name = Недостасува име.
santa-problem-few = Потребни се најмалку 4 луѓе.
santa-problem-many = Најмногу 50 луѓе.
santa-problem-same = Двајца имаат исто име.
santa-problem-no-draw = Ждрепката не е можна: отстрани еден пар за избегнување.
santa-kind = Каква ждрепка?
santa-kind-secret = Тајна
santa-kind-revealed = Сè откриено
santa-per-person = Секој купува подарок за
santa-one-person = 1 човек
santa-two-people = 2 луѓе
santa-summary = { $count } луѓе
santa-draw = Извлечи имиња
santa-drawn = Имињата се извлечени
santa-drawn-text = Ждрепката е готова, сега можеш на секого да му го пратиш неговиот линк.
santa-see-mine = Види го мојот
santa-share = Сподели
santa-copy = Копирај го линкот на { $name }
santa-sent = Пратено
santa-copied = Линкот е копиран.
santa-links-note = Линковите остануваат во овој прелистувач. Врати се на оваа страница за да ги пратиш повторно.
santa-redraw = Извлечи повторно
santa-redraw-warning = Веќе пратените линкови ќе ја покажуваат старата ждрепка. Допри повторно за да потврдиш.
santa-new = Нова ждрепка
santa-share-message = { $name }, еве го твојот линк за Таен Дедо Мраз „{ $event }“. Ако не се отвора, отвори го во прелистувачот.
santa-you-give = { $name }, ти купуваш подарок за
santa-and = { $a } и { $b }
santa-keep-secret = Чувај ја тајната! Овој линк е твој, не го препраќај.
santa-all-pairs = Кој на кого подарува
santa-cta-title = Ја делите сметката за вечерата?
santa-cta-text = Counted ги води сметките.
santa-cta = Откриј
santa-organise-mine = Организирај своја ждрепка
santa-bad-link = Овој линк е нецелосен. Побарај го повторно од организаторот.
santa-how = Како функционира
santa-how-1-title = Додај ги имињата
santa-how-1 = И паровите за избегнување ако треба. Најмалку 4 луѓе.
santa-how-2-title = Извлечи
santa-how-2 = Тајна или сè откриено. Секој зарадува 1 или 2 луѓе.
santa-how-3-title = Прати ги линковите
santa-how-3 = Преку WhatsApp, SMS или како сакаш. Секој го гледа само својот.
santa-faq = Прашања
santa-faq-email-q = Ми треба ли е-адреса?
santa-faq-email-a = Не. Сам ги праќаш линковите, преку апликација за пораки по твој избор.
santa-faq-organiser-q = Може ли организаторот да учествува?
santa-faq-organiser-a = Да. Неговиот екран му го покажува само неговиот резултат.
santa-faq-seen-q = Што гледате од нашата ждрепка?
santa-faq-seen-a = Ништо. Ждрепката се прави во твојот прелистувач и секој резултат патува во линкот, кој нашиот сервер никогаш не го прима.
santa-faq-lost-q = Што ако ги изгубам линковите?
santa-faq-lost-a = Остануваат 30 дена во прелистувачот што ја направил ждрепката. Инаку, извлечи повторно.
santa-pair-start = Пар за избегнување
santa-you = (ти)
santa-intro = Ждрепката за размената на подароци, за 2 минути. Секој добива свој линк и дознава за кого купува подарок.
santa-tick-free = Бесплатно, без сметка, без адреса за е-пошта
santa-tick-pairs = Парови за избегнување: еден пар никогаш не се извлекува меѓусебно
santa-tick-private = Ждрепката се прави во твојот прелистувач: ние не гледаме ништо
santa-banner-title = Ја делите божиќната вечера?
santa-banner-text = Counted ги дели сметките меѓу пријатели. Шифрирано, бесплатно.
santa-banner-cta = Откриј го Counted
santa-nav-features = Функции
santa-nav-guides = Водичи
santa-nav-help = Помош
santa-open-app = Отвори ја апликацијата
santa-copied-mark = Копирано
santa-copy-short = Копирај
widget-pick = Избери проект
widget-pick-action = Избери
widget-gone = Проектот не е достапен
widget-new-month = Нов месец
widget-open = Отвори
widget-sheet-title = Виџет
widget-hide-amounts = Скриј ги износите
widget-amounts-hidden = Износите се скриени
widget-you = Ти
widget-pays-next = плаќа
widget-more =
    { $count ->
        [one] +{ $count } друг
       *[other] +{ $count } други
    }
widget-owes-you = { $name } ти должи
widget-you-owe = Должиш на { $name }
widget-list-empty = Нема проекти
widget-label-balance = Салдо на проект
widget-label-list = Моите проекти
app-fault-title = Counted повеќе не одговара
app-fault-reload = Вчитај повторно
boot-old-title = Овој прелистувач е престар за Counted
boot-old-continue = Сепак продолжи
engine-old-title = Ажурирај го Android System WebView за да користиш Counted
error-certificate = Не може да се воспостави безбедна врска. Провери ги датумот и времето на телефонот или пробај друга мрежа.
undo = Поништи
category-group-with = Групирај со…
category-group-title = Групирај „{ $name }“
category-group-confirm = Групирај
category-group-joined = „{ $name }“ се брои со „{ $parent }“
category-group-count =
    { $count ->
        [one] { $count } категорија
       *[other] { $count } категории
    }
category-group-head = главна
category-group-about = За групирањето
category-group-about-body = Категориите се групираат само во статистиката. Проектите ги задржуваат имињата.
category-group-separate = Одвои
category-group-separate-name = Одвои „{ $name }“
category-group-separate-all = Одвои ги сите
category-group-separated = „{ $name }“ е одвоена
category-group-separated-all =
    { $count ->
        [one] { $count } одвоена категорија
       *[other] { $count } одвоени категории
    }
category-group-counted = се брои со „{ $name }“
category-group-counted-title = Во Сите проекти се брои со
category-group-only-you = Го гледаш само ти
charts-own-projects =
    { $count ->
        [one] { $count } проект
       *[other] { $count } проекти
    }
bulk-select = Избери
bulk-selected =
    { $count ->
        [one] { $count } избран
       *[other] { $count } избрани
    }
bulk-all = Сите
bulk-none = Ниеден
bulk-category-title = Категорија · { $count }
bulk-category-done =
    { $count ->
        [one] { $count } трошок · { $category }
       *[other] { $count } трошоци · { $category }
    }
