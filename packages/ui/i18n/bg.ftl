# Български. Пълен, с изключение на правните текстове (legal-, terms-, privacy-), които съществуват
# само на английски и френски и за всяко съобщение поотделно се връщат към en.ftl.

### Common

loading = Зареждане…
cancel = Отказ
discard-title = Да се отхвърлят ли промените?
discard-message = Въведеното ще се загуби.
discard = Отхвърли
confirm = Потвърди
retry = Опитай отново
delete = Изтрий
back = Назад
language = Език
theme = Тема
theme-light = Светла
theme-dark = Тъмна
theme-system = Системна
theme-hint-device = Запазва се само на това устройство.
theme-hint-system = Следва облика на това устройство.

### Navigation

nav-main = Главна навигация
nav-projects = Проекти
nav-charts = Статистика
nav-settings = Настройки
nav-personal = Лично
nav-friends-requests = { $count ->
    [one] { $count } заявка
   *[other] { $count } заявки
}
nav-friends-codes = { $count ->
    [one] { $count } код за проверка
   *[other] { $count } кода за проверка
}
settings-waiting = за довършване
dock-notice-title = Долната лента се променя
dock-notice-personal = Раздел Лично
dock-notice-friends = Раздел Приятели
dock-notice-charts = Най-горе в Проекти и във всеки проект
dock-notice-settings = Горе вдясно в Проекти

### Connectivity

offline-banner = Офлайн
offline-pending =
    { $count ->
        [one] { $count } чакаща
       *[other] { $count } чакащи
    }

sync-conflict-edit = Конфликт: редакцията на „{ $name }“ не успя (елементът е изтрит). Пропуснато.
sync-conflict-other = Конфликт: операцията върху „{ $name }“ не успя (елементът е изтрит). Пропуснато.
sync-error = Грешка при синхронизация: { $reason }
sync-held = Промяната на „{ $name }“ не можа да бъде изпратена. Остава на това устройство.
sync-held-unnamed = Една промяна не можа да бъде изпратена. Остава на това устройство.
sync-storage-full = Паметта на това устройство е пълна: синхронизацията спря. Промените ти остават тук и ще бъдат изпратени по-късно.
queue-not-saved = Тази промяна не можа да бъде запазена на това устройство. Нищо не е променено.
unsent-title = Неизпратени промени
unsent-row-hint = Тези промени засега не могат да бъдат изпратени от това устройство. Остават тук, докато не могат да бъдат изпратени или докато не ги отхвърлиш.
unsent-body = Докосни промяна, за да я отхвърлиш.
unsent-body-choice = Докосни промяна, за да я видиш или отхвърлиш.
unsent-unnamed = Промяна без име
unsent-discard-title = Да се отхвърли ли тази промяна?
unsent-discard-message = Тя ще бъде изтрита от това устройство и никога няма да бъде изпратена.
unsent-discard-failed = Тази промяна не можа да бъде отхвърлена: паметта на това устройство е пълна.
choice-toast = Промяната ти на „{ $name }“ не можа да бъде изпратена: чака твоя избор.
choice-toast-unnamed = Една промяна не можа да бъде изпратена: чака твоя избор.
choice-badge = Чака избор
choice-unsent-waiting = Чака твоя избор
choice-unsent-discard-only = Може само да се отхвърли
choice-kind-edit = Промяна на разход
choice-kind-delete = Изтриване на разход
choice-kind-add = Нов разход
choice-kind-project = Промяна на проекта
choice-conflict-title = Какво искаш да запазиш?
choice-conflict-body = Същото беше променено в проекта, преди промяната ти да бъде изпратена. За всяка част избери какво запазваш. Дотогава промяната ти остава на това устройство.
choice-part-money = Сума и разпределение
choice-part-project = Име и описание
choice-part-newer = Тази част не може да се покаже тук. Обнови приложението, за да избереш.
choice-theirs = Сега в проекта
choice-theirs-by = Променено от { $name }
choice-mine = Твоята промяна
choice-keep-mine = Запази моята
choice-keep-theirs = Запази това от проекта
choice-keep-theirs-hint = Промяната ти в тази част ще бъде отхвърлена.
choice-pick-each = За всяка част избери какво запазваш.
choice-apply = Приложи избора ми
choice-discard-mine = Отхвърли моята промяна
choice-changed-again = Този разход отново беше променен в проекта след твоя избор. Избери отново.
choice-gone-title = Този разход беше изтрит
choice-gone-body = Беше изтрит, преди промяната ти да бъде изпратена, и остава изтрит. Ако още ти трябва, копирай въведените данни или добави нов разход.
choice-gone-new-title = Този разход не можа да бъде добавен
choice-gone-new-body = Проектът беше изтрит или вече не си част от него. Ако разходът още ти трябва, копирай въведените данни.
choice-gone-project-title = Този проект беше изтрит
choice-gone-project-body = Беше изтрит, преди промяната ти да бъде изпратена, и остава изтрит. Ето проекта, както го видя това устройство, с твоята промяна.
choice-entered = Въведени данни
choice-copy-all = Копирай всичко
choice-copy-value = Копирай тази стойност
choice-discard = Отхвърли тази промяна
choice-remove-title = Този разход беше променен
choice-remove-body = Беше променен в проекта, преди изтриването ти да бъде изпратено. Ето разхода, какъвто е сега.
choice-remove-keep = Запази разхода
choice-remove-anyway = Изтрий въпреки това
choice-remove-confirm-title = Да се изтрие ли този разход?
choice-remove-confirm-body = Това изтриване чака твоето потвърждение. Ето разхода, какъвто е сега.
choice-move-body = Беше променен в проекта, преди преместването ти да бъде изпратено. Нищо не е преместено. Ето разхода, какъвто е сега. Ако все пак го преместиш, тази промяна ще се загуби.
choice-move-cancel = Отмени преместването
choice-move-anyway = Премести въпреки това
choice-moved-body = Беше копиран в „{ $project }“, а след това променен тук, преди да бъде премахнат от този проект. Засега е и в двата проекта. Ето този от този проект, какъвто е сега. Ако все пак го преместиш, тази промяна ще се загуби.
choice-part-status = Статус
choice-on-device = На това устройство
choice-on-device-body = Тази промяна чака твоето потвърждение. За всяка част избери какво запазваш. Дотогава промяната ти остава на това устройство.
choice-unreadable-expense = В момента този разход не може да бъде проверен. Опитай отново, когато имаш връзка.
choice-unreadable-project = В момента този проект не може да бъде проверен. Опитай отново, когато имаш връзка.
choice-nothing-left = Нямаше нищо за отхвърляне: тази промяна вече беше изпратена или отхвърлена.

### Errors

error-network = Сървърът не е достъпен. Провери интернет връзката си.
error-rate-limited = Сървърът е претоварен. Опитай отново след малко.
error-generic = Нещо се обърка. Опитай отново.

error-invalid-email = Този имейл адрес не е валиден.
error-invalid-password = Тази парола не е валидна.
error-password-too-short = Паролата трябва да е поне 12 знака.
error-client-outdated = Тази версия на приложението е остаряла. Обнови я, за да влезеш.
error-invalid-link = Тази връзка не е валидна.
error-batch-too-large = Твърде много елементи наведнъж.
error-payers-required = Избери поне един платец.
error-debtors-required = Избери поне един човек, който дължи.
error-duplicate-participant = Участник се появява два пъти от една и съща страна.
error-participant-not-in-project = Този участник не е част от проекта.
error-too-many-participants = Твърде много участници за един разход.
error-invalid-credentials = Грешен имейл или парола.
error-unauthenticated = Влез, за да направиш това.
error-email-not-verified = Имейл адресът ти още не е потвърден.
error-project-not-found = Този проект вече не съществува.
error-expense-not-found = Този разход вече не съществува.
error-storage-full = Хранилището е пълно: ключът на този проект не можа да се запази на това устройство. Запази връзката за споделяне.
error-user-not-found = Този участник вече не съществува.
error-tricount-not-found = Tricount не е намерен или неговото API върна грешка.
error-too-many-members = Този проект е достигнал лимита си за членове.
error-identity-taken = Друг акаунт вече е заявил този участник.
error-claim-proof-invalid = Това устройство няма ключа на проекта, затова не може да заяви участник. Отвори отново връзката за споделяне.
error-user-has-payments = Този участник има разходи в проекта и не може да бъде премахнат.
error-resend-cooldown = Изчакай 60 секунди, преди да поискаш нов имейл.
error-self-friend-request = Не можеш да добавиш себе си като приятел.
error-not-a-friend = Можеш да каниш само хора от списъка си с приятели.
error-friend-has-no-key = Този приятел още не е отворил последната версия на приложението. Помоли го да влезе веднъж, после опитай отново.
error-friend-request-not-found = Тази заявка за приятелство вече не съществува.
error-invitation-not-found = Тази покана вече не съществува.
error-too-many-friend-requests = Твърде много заявки за приятелство засега. Опитай утре.
error-too-many-invitations = Твърде много чакащи покани.
error-invalid-kdf-salt = Настройките за криптиране не са валидни. Обнови приложението и опитай отново.
error-mixed-project-batch = Тези участници не са всички в един и същ проект.
error-invalid-payload = Тази версия на приложението изпрати данни, които сървърът не приема. Обнови я и опитай отново.
error-invalid-public-key = Ключът ти за криптиране не е валиден. Обнови приложението и опитай отново.
error-display-name-stale = Името ти беше променено на друго устройство. Опитай отново.
error-payment-methods-stale = Платежните ти данни са променени на друго устройство. Презареди и опитай отново.

### Auth

field-email = Имейл
field-email-placeholder = ti@primer.bg
field-password = Парола
field-name = Име
field-name-placeholder = Мария Иванова

login-title = Вход
login-submit = Влез
login-submitting = Влизане…
login-password-placeholder = Твоята парола
login-no-account = Още нямаш акаунт?
login-unverified = Имейл адресът ти още не е потвърден. Провери пощата си или изпрати връзката отново.
login-maybe-unverified = Току-що се регистрира? Първо потвърди адреса си с линка, който ти изпратихме, или го изпрати отново.
login-resend = Изпрати връзката за потвърждение отново
login-resending = Изпращане…
login-resend-sent = Имейлът е изпратен - провери пощата си.

register-submit = Създай акаунт
register-submitting = Създаване…
register-have-account = Вече имаш акаунт?
register-password-placeholder = Поне 12 знака
register-password-warning = Запиши си паролата: ние никога не я виждаме и не можем да ти я върнем.
register-check-email-title = Провери имейла си
register-email-sent = Имейлът е изпратен
register-email-sent-hint = Натисни връзката в пощата си, за да активираш акаунта.
register-not-received-prefix = Не го получи? Провери папката за спам или
register-sign-in-link = влез
register-not-received-suffix = за да изпратиш връзката отново.
register-terms-prefix = Със създаването на акаунт приемаш нашите
register-terms-link = условия за ползване
register-terms-and = и нашата
register-privacy-link = политика за поверителност
register-invited-title = Чака те заявка за споделяне
register-invited-body = Създай акаунта си с адреса, на който дойде поканата: заявката ще се появи там.
register-email-from-link = Попълнено от връзката: провери дали това е твоят адрес.
register-perks-title = С акаунт
register-perk-friends = Приятелите те добавят чрез адреса ти
register-perk-payment = Сподели данните си за плащане с едно докосване
register-continue-without = Продължи без акаунт
register-continue-without-hint = Заявката чака 30 дни: създай акаунт с този адрес, когато пожелаеш.

settings-title = Настройки
settings-preferences = Предпочитания
settings-preferences-local = Запазени на това устройство.
settings-preferences-synced = Синхронизирани с акаунта ти, шифровани.
settings-anonymous-title = Не си влязъл
settings-upsell-title = Твоите проекти на всяко устройство
settings-upsell-free = Безплатно

account-logout = Изход
account-logging-out = Излизане…
account-delete-title = Изтрий акаунта ми
account-delete-confirm-title = Изтриване на акаунт
account-delete-confirm-message = Акаунтът, сесиите и списъкът с проекти ще бъдат изтрити окончателно. Без паролата ти шифрованите данни на споделен проект стават нечетими за теб - това не може да бъде отменено.
erase-device-title = Да се изтрие ли това устройство?
erase-device-body = Проектите, техните ключове и кешът на това устройство ще бъдат изтрити, след което сесията ще бъде прекратена. Проектите ти остават в акаунта ти: влез отново, за да си ги върнеш.
erase-device-checking = Проверявам дали проектите ти са в акаунта ти…
erase-device-pending = Промени, които чакат да бъдат изпратени: { $count }. Свържи се отново с интернет и опитай пак.
erase-device-pending-unsent = Промени, които не могат да бъдат изпратени: { $count }. Откажи се от тях в „Неизпратени промени“ и опитай пак.
erase-device-unreachable = Не успях да проверя дали проектите ти са в акаунта ти. Провери връзката и опитай пак.
erase-device-at-risk = Тези проекти не са в акаунта ти и ще бъдат загубени. За да ги запазиш, откажи и първо копирай връзката им:
erase-device-unconfirmed = Проект, създаден на това устройство, не е потвърден от сървъра. Ако съществува, само това устройство пази ключа му и след изтриването ще бъде загубен завинаги.
erase-device-unconfirmed-other-account = Създаден е с друг акаунт: за да го запазиш, първо влез с този акаунт.
erase-device-unfinished = Защитаването не е завършено: след изтриването това устройство вече не може да го завърши.
erase-device-confirm = Изтрий и излез
erase-device-confirm-anyway = Изтрий въпреки това
erase-device-erasing = Изтриване…

settings-payment-methods = Данни за плащане
payment-method-kind = Начин
payment-method-kind-other = Друг
payment-method-label = Име
payment-method-label-placeholder = Основна сметка
payment-method-value = Данни
payment-method-value-placeholder = IBAN, телефонен номер, потребителско име…
payment-method-add = Добави
payment-method-deleted = Начинът на плащане е изтрит.
payment-method-value-required = Попълни данните на всеки начин на плащане или го премахни.
payment-method-label-required = Дай име на своя собствен начин.
payment-method-too-long = Твърде дълго е - съкрати го.
payment-method-invalid-characters = Премахни новите редове или невидимите знаци.
payment-method-limit = Можеш да запазиш до { $max } начина на плащане.
payment-methods-saved = Данните за плащане са запазени.
payment-methods-offline = Трябва да си онлайн, за да запазиш данните за плащане.
payment-methods-stale = Данните ти за плащане бяха променени на друго устройство. Презаредени са - опитай отново.
payment-methods-key-missing = Влез отново, за да управляваш данните си за плащане.
payment-method-copy = Копирай { $name }
payment-method-copied = Копирано.
payment-method-copy-failed = Неуспешно копиране - маркирай текста и го копирай ръчно.

verify-email-checking = Потвърждаване на имейл адреса…
verify-email-welcome = Имейлът е потвърден - добре дошъл в Counted!
verify-email-request-waiting = Имейлът е потвърден. Чака те заявка за споделяне.
verify-email-back-to-login = Обратно към входа
verify-email-intro = Въведи паролата си, за да потвърдиш, че този адрес е твой.
verify-email-submit = Потвърди адреса ми
verify-email-link-damaged = Тази връзка изглежда непълна. Отвори я отново от имейла или я копирай цялата в браузъра си.
verify-email-link-dead = Тази връзка вече не работи. Може да е изтекла (връзките важат 24 часа) или да е заменена от по-нова регистрация. Отвори най-новия имейл или поискай нова връзка по-долу.
verify-email-new-link = Изпрати нова връзка

### Project status

project-archive = Архивирай
project-sheet-invite = Покани
project-sheet-recurring = Повтарящи се
project-sheet-edit = Редактирай проекта
project-sheet-close = Затвори проекта
project-sheet-archive = Архивирай проекта
project-sheet-reopen = Отвори проекта отново
project-sheet-unarchive = Разархивирай проекта
project-sheet-leave = Напусни проекта

### Dates

date-long = { $day } { $month } { $year } г.

month-1 = януари
month-2 = февруари
month-3 = март
month-4 = април
month-5 = май
month-6 = юни
month-7 = юли
month-8 = август
month-9 = септември
month-10 = октомври
month-11 = ноември
month-12 = декември

month-short-1 = яну
month-short-2 = фев
month-short-3 = мар
month-short-4 = апр
month-short-5 = май
month-short-6 = юни
month-short-7 = юли
month-short-8 = авг
month-short-9 = сеп
month-short-10 = окт
month-short-11 = ное
month-short-12 = дек

### Actions

add = Добави
create = Създай
creating = Създаване…
edit = Редактирай
duplicate = Дублирай
leave = Напусни
close = Затвори
paste = Постави
join = Присъедини се
import = Импортирай
importing = Импортиране…
field-description = Описание
field-date = Дата
date-today = Днес
date-yesterday = Вчера
field-optional = По избор

### Projects

projects-filter-active = Активни
projects-filter-all = Всички
projects-count-label = Проекти
projects-empty = Няма проекти
projects-offline-banner = Офлайн данни - свържи се отново, за да обновиш.
demo-banner = Демонстрационен проект - само за четене.
demo-start-own = Създай свой проект
demo-badge = Демо
demo-bar = Промените ти изчезват, когато затвориш този раздел.
demo-leave = Започни наистина
demo-preparing = Демото се подготвя…
demo-failed = Демото не можа да бъде подготвено.
demo-sign-in-blocked = Влизането е изключено в демото. Излез от него, за да влезеш или създадеш акаунт; твоите проекти остават непокътнати.
projects-no-local-data = Няма локални данни
projects-no-local-data-hint = Влез, за да заредиш проектите си за първи път.
projects-add = Добави проект
projects-create = Създай проект
projects-personal-expense = Личен разход
personal-expense-banner = Добавено в Моите разходи
personal-create-signup = Създай профил
personal-default-name = Моите разходи
personal-start-line = Шифровани на твоите устройства.
personal-start-action = Създай Моите разходи
my-spending-prev-month = Предишен месец
my-spending-next-month = Следващ месец
my-spending-spent = Похарчи
my-spending-groups = Групи
my-spending-income = Приходи
my-spending-balance = Баланс за месеца
my-spending-unconverted = Дяловете в друга валута остават настрана, докато не е известен курс.
my-spending-empty = Нищо този месец
my-spending-empty-hint = Добави разход с +. Дяловете ти в групите ще се появяват тук автоматично.
my-spending-share-of = от { $amount }
my-spending-uncounted = не се отчита
payer-you = теб
expense-received-by = получен от
counted-switch = Отчитай в Моите разходи
counted-switch-on = Включено: дялът ти се добавя към Моите разходи
counted-switch-off = Изключено: дялът ти не се показва в Моите разходи
counted-groups = Отчитани групи
counted-groups-intro = Дялът ти в тези групи се добавя към Моите разходи и към бюджетите.
counted-groups-converted = { $from }, превалутирано в { $to }
counted-groups-encrypted = Този избор е шифрован с акаунта ти и те следва на устройствата ти.
counted-groups-empty = Все още няма група на това устройство.
counted-save-failed = Изборът не можа да бъде запазен. Опитай отново.
budget-left = Остават { $amount }
budget-over = Надвишен с { $amount }
budget-empty = Няма бюджет
budget-define = Задаване на бюджет
budget-sheet-title = Бюджет
budget-average = Ср. последни 3 месеца: { $amount }
budget-month = Месечен бюджет
budget-per-day = около { $amount } на ден
budget-month-start = Месецът започва на
off-budget = Извън бюджета
off-budget-undo = Обратно в бюджета
budget-rollover = Прехвърли остатъка към следващия месец
carry-spent = { $amount } отчетени
month-day = { $day } { $month }
budget-upcoming = Предстоящи
budget-by-category = По категория
budget-ceilings =
    { $count ->
        [0] Няма таван
        [one] { $count } таван
       *[other] { $count } тавана
    }
my-spending-groups-read = Включени групи: { $read } от { $total }
budget-for = Бюджет { $category }
budget-alert = Предупреди ме при 80 %
budget-alert-hint = Изчислено на това устройство
budget-invalid = Невалидна сума за { $category }.
budget-offline = Бюджетите се запазват само онлайн. Свържи се отново и опитай пак.
budget-alert-near = { $category }: { $percent } % от бюджета за месеца
budget-alert-over = { $category }: бюджетът за месеца е надвишен
budget-total-near = { $percent } % от бюджета за месеца
budget-total-over = Бюджетът за месеца е надвишен
my-spending-search-summary =
    { $count ->
        [one] { $count } резултат
       *[other] { $count } резултата
    } · { $total } · лични и групи, всички месеци
projects-join = Присъедини се към проект
projects-import-tricount = Импортирай от Tricount
project-actions = Действия с проекта

status-ongoing = Текущ
status-closed = Затворен
status-archived = Архивиран

nav-help = Помощ
nav-privacy = Политика за поверителност
nav-terms = Условия за ползване
nav-legal = Правна информация

leave-project-title = Напускане на проекта?
leave-project-message = Ще загубиш достъп от това устройство. Ако не остане нито един член, проектът и всичките му разходи се изтриват окончателно.
leave-project-unsent = Промени, които чакат да бъдат изпратени: { $count }. Напускането на проекта ги изтрива от това устройство.

add-project-title = Нов проект
add-project-name-label = Име на проекта
add-project-name-placeholder = Моето пътуване, Съквартиранти 2024…
add-project-participants = Участници
add-project-offline = Не можеш да създадеш проект офлайн. Свържи се отново и опитай пак.
add-project-name-required = Проектът има нужда от име.
add-project-recovered = Проект, който създаде по-рано, „{ $name }“, току-що беше възстановен. Провери го, преди да създадеш друг.
project-still-confirming = Проект, който току-що създаде, все още се потвърждава. Опитай отново след две минути.

join-link-label = Връзка за споделяне
join-link-hint = Връзката съдържа ключа за дешифриране - копирай я цялата.
join-invalid-link = Тази връзка не е валидна. Постави цялата връзка за споделяне, включително частта след #.
join-wrong-project = Тази връзка е за друг проект.

import-tricount-link-label = Връзка или ключ на Tricount
import-tricount-key-required = Въведи връзка или ключ на Tricount.
import-tricount-unimportable = Нищо не е импортирано: този Tricount има участници с акаунт в Tricount или суми, които не се връзват (засегнати записи: { $count }).
projects-import = Импортирай проект
import-from-tricount = От Tricount
import-from-file = От файл .json
import-paste = Постави от клипборда
import-privacy = Чете се на това устройство. Всеки разход се шифрова преди изпращане: сървърът не може да го прочете.
import-no-file = Още нямаш файл?
import-copy-prompt = Копирай промпта за ИИ асистент
import-guide = Ръководство за формата (на английски)
import-assistant-hint = Постави промпта в разговора, после разходите си. Асистентът чете всичко: замени имената с инициали, ако предпочиташ.
import-prompt-copied = Промптът е копиран
import-check-title = Провери импорта
import-new-project = { $currency } · нов проект
import-export-copy = { $currency } · копие на експорт от Counted
import-participants = { $count ->
    [one] { $count } участник
   *[other] { $count } участници
}
import-balances = Баланси след импорта · { $count ->
    [one] { $count } участник
   *[other] { $count } участници
}
import-see-all = Виж останалите { $count }
import-count-expense = { $count ->
    [one] { $count } разход
   *[other] { $count } разхода
}
import-count-transfer = { $count ->
    [one] { $count } превод
   *[other] { $count } превода
}
import-count-gain = { $count ->
    [one] { $count } приход
   *[other] { $count } прихода
}
import-no-entries = Няма разходи
import-period = От { $from } до { $to }
import-converted = Конвертирано от { $currencies }
import-inferred-categories = { $count ->
    [one] { $count } разход ще получи категория според името си.
   *[other] { $count } разхода ще получат категория според името си.
}
import-cents-adjusted = { $count ->
    [one] { $count } разпределение е коригирано с един цент.
   *[other] { $count } разпределения са коригирани с един цент.
}
import-legacy-negatives = { $count ->
    [one] { $count } запис запазва отрицателна сума, както я е записала по-стара версия на Counted.
   *[other] { $count } записа запазват отрицателна сума, както ги е записала по-стара версия на Counted.
}
import-export-lost = Не се пренасят: повтарящите се разходи (вече създадените се запазват), персонализираните или преименуваните категории, емоджито и бюджетите, кой кой участник е заявил за себе си, кой е добавил всеки разход. Сървърът не може да прочете копието, само да предположи, че повтаря съществуващ проект.
import-removed-unknown = Този експорт е от по-стара версия: премахнатите участници се връщат като участници.
import-compare = Сравни със собствените си сметки. Counted проверява дали всеки разход излиза точно, но не може да знае дали някоя сума е прочетена грешно.
import-clear-clipboard = Изчисти клипборда след импорта
import-clear-clipboard-hint = Изчиства се само копираният елемент, не историята на клавиатурата.
import-clipboard-not-cleared = Клипбордът не можа да бъде изчистен.
import-confirm = Импортирай проекта
import-confirm-empty = Създай проекта
import-sending-title = Импортиране
import-sent-count = Изпратени записи: { $sent } / { $total }
import-sending-hint = Разходите се шифроват на това устройство преди изпращане. Дръж Counted отворен до края.
import-failed-title = Импортът не успя
import-failed-count = { $count ->
    [one] { $count } проблем.
   *[other] { $count } проблема.
} Нищо не е създадено. Поправи и опитай пак.
import-entry = Запис { $number }
import-entry-named = Запис { $number } „{ $name }“
import-field-line = { $field }: { $message }
import-more-problems = и още { $count }
import-copy-problems = Копирай проблемите
import-copy-problems-hint = Ако файлът е написан от ИИ асистент, постави ги в същия разговор: той ще знае как да го поправи. Иначе ги изпрати на човека, който ти е дал файла.
import-problems-copied = Проблемите са копирани
import-pick-again = Избери друг файл
import-paste-again = Постави отново
import-pick-file = Избери файл
import-field-project = Проект
import-field-participants = Участници
import-field-name = Име
import-field-date = Дата
import-field-amount = Сума
import-field-paid-by = Платено от
import-field-split = За кого
import-field-type = Тип
import-field-currency = Валута
import-field-rate = Курс
import-field-category = Категория
import-field-description = Бележка
import-problem-unknown-field = непознато поле „{ $key }“
import-problem-unknown-field-unnamed = име на поле не е част от формата
import-problem-missing-field = липсва поле „{ $key }“
import-problem-null-field = „{ $key }“ е null
import-problem-duplicate-key = „{ $key }“ е написано два пъти в един и същ обект
import-problem-wrong-shape = тази стойност е от грешен тип
import-problem-shape-paid-by = трябва да е име или обект с имена и суми
import-problem-shape-split = трябва да е списък с имена, {"{"}"amounts": ...{"}"} или {"{"}"parts": ...{"}"}
import-problem-not-a-participant = „{ $name }“ не е участник
import-problem-appears-twice = „{ $name }“ се появява два пъти
import-problem-twins = „{ $first }“ и „{ $second }“ могат да бъдат объркани
import-problem-hidden = съдържа невидим знак ({ $char })
import-problem-too-many-marks = твърде много диакритични знаци върху една буква
import-problem-empty = е празно
import-problem-too-long = повече от { $max } знака
import-problem-not-positive = трябва да е положително число
import-problem-amount-out-of-range = сумата е извън допустимите граници
import-problem-too-many-decimals = повече от два знака след десетичната запетая
import-problem-bad-date = „{ $value }“ трябва да е във формат ГГГГ-ММ-ДД
import-problem-date-out-of-range = { $value } е извън допустимите граници
import-problem-sum-mismatch = общата сума ({ $total }) не съвпада със сумата ({ $expected })
import-problem-bad-parts = дяловете трябва да са положителни числа
import-problem-transfer-needs-split = преводът изисква „split“
import-problem-sends-and-receives = „{ $name }“ едновременно изпраща и получава този превод
import-problem-currency-needs-rate = „currency“ изисква „rate“
import-problem-same-currency = „{ $code }“ е валутата на проекта
import-problem-unknown-currency = непозната валута „{ $code }“
import-problem-bad-rate = курсът трябва да е положително число
import-problem-converted-out-of-range = конвертираната сума е извън допустимите граници
import-problem-conversion-mismatch = сумата не съвпада с изходната сума, умножена по курса
import-problem-unknown-category = непозната категория „{ $id }“
import-problem-unknown-type = непознат тип „{ $value }“
import-problem-too-many-entries = твърде много записи: { $count }, най-много 5000
import-problem-too-many-people = { $count } души, най-много 100
import-problem-no-people = няма участници
import-problem-file-total = записите надхвърлят общо 10 000 000 000 000
import-problem-row-unreadable = не може да бъде прочетен в експорта: експортирай проекта отново от устройство, на което се отваря
import-refused-too-large = Файлът или копираният текст е по-голям от 5 MB. Раздели го на два проекта.
import-refused-not-text = Това не е текст. Запази го отново като файл .json.
import-refused-no-code = Клипбордът не съдържа код за импорт. Копирай целия отговор на асистента, после докосни „Постави отново“.
import-refused-prompt = Клипбордът съдържа промпта, а не отговора на асистента. Постави промпта в разговора с асистента си, добави разходите си, после копирай целия му отговор и докосни „Постави отново“.
import-refused-problem-list = Клипбордът съдържа списъка с проблеми. Постави го в разговора с асистента, после копирай поправения му отговор.
import-refused-tricount = Клипбордът съдържа връзка към Tricount. Вместо това използвай „От Tricount“.
import-refused-cut-off = Отговорът изглежда отрязан. Поискай от асистента файл .json вместо текст.
import-refused-malformed = Текстът е неправилен на ред { $line }, колона { $column }. Често липсва запетая или кавичка. Поискай файла отново от асистента.
import-refused-too-complex = Текстът е твърде дълбоко вложен или твърде дълъг на ред { $line }, колона { $column }.
import-refused-not-counted = Това не е файл за импорт в Counted.
import-refused-newer-version = Този файл е от по-нова версия: обнови Counted.
import-refused-unreadable = Файлът не можа да бъде прочетен. Запази го отново като файл .json.
import-clipboard-empty = Клипбордът не съдържа текст. Копирай отговора отново. Парола, копирана от мениджър на пароли, никога не се чете.
import-clipboard-denied = Counted не можа да прочете клипборда. Разреши поставянето, когато системата попита, или избери файл.
import-clipboard-denied-ios = Counted не можа да прочете клипборда. Разреши го в Настройки > Counted > Поставяне от други приложения, или избери файл.
import-clipboard-blocked-web = Counted не можа да прочете клипборда. Разреши клипборда в настройките на този сайт, или избери файл.
import-unfinished = Импортът не е завършен. Балансите ще са непълни, докато не приключи.
import-resume = Продължи
import-resume-wrong-file = Това не е файлът, с който започна този импорт. Избери отново същия файл или копирай същия текст.
import-resume-tricount-changed = Този Tricount се промени, откакто започна импортът. Напусни проекта и го импортирай отново.
import-elsewhere = Импорт в ход на друго устройство. Балансите ще са непълни, докато не приключи. Отвори проекта отново по-късно.
import-finish-anyway = Завърши въпреки това
import-finish-anyway-warning = Някои записи може да липсват. Проектът ще показва балансите на импортираното.

### Expenses

save = Запази
saving = Запазване…
adding = Добавяне…
link-copied = Връзката е копирана
missing-encryption-key = Липсва ключ за шифроване.
missing-encryption-key-title = Липсва ключ за шифроване
missing-encryption-key-hint = Използваната връзка не съдържа ключа, нужен за дешифриране на този проект. Използвай пълната връзка, споделена от този, който го е създал.
project-locked-hint = Това устройство няма ключа на този проект. Отвори връзката му за споделяне, за да го отключиш.
expenses-unreadable = Някои записи не могат да се прочетат на това устройство и не са включени в сумите. Обнови приложението, за да ги видиш.
project-unlock = Отключи
project-no-local-data-hint = Влез, за да заредиш данните на този проект за първи път.
project-gone-title = Този проект вече не съществува
project-gone-hint = Беше изтрит, когато последният му член го напусна. Връзката за споделяне вече не работи, дори да я отвориш отново.

expense-add = Добави разход
transfer-add = Добави превод
expense-edit-title = Редактиране на разхода
expense-category = Категория
expense-category-auto = Авто · { $emoji }
emoji-picker-label = Емоджи
emoji-none = Без емоджи
expense-currency = Валута на сумата
amount-op-add = Плюс
amount-op-subtract = Минус
amount-op-multiply = Умножи
amount-op-divide = Раздели
amount-op-equals = Равно
amount-op-done = Готово
expense-rate = Обменен курс (по избор)
expense-rate-hint = Остави празно, за да използваш курса на Европейската комисия (InforEuro) за { $month }: 1 { $from } = { $rate } { $to }.
expense-rate-invalid = Въведи обменен курс, по-голям от 0.
expense-rate-unavailable = Няма автоматичен курс - въведи го ръчно.
expense-delete-title = Изтриване на разхода
expense-delete-message = „{ $name }“ ще бъде изтрит окончателно. Това не може да бъде отменено.
expense-inconsistent-amounts = Сумите не се равняват
expenses-empty = Няма разходи
expenses-show-more = Покажи още (остават { $count })

expense-type-expense = Разход
expense-type-transfer = Превод
expense-type-gain = Приход
expense-type-group = Вид
expense-paid-by = платен от
expense-sent-by = изпратен от

expense-name-required = Името е задължително.
expense-amount-not-positive = Сумата трябва да е по-голяма от 0.
expense-amount-unclear = Неясна сума. Провери тази в червено.
expense-no-payer = Избери поне един платец.
expense-no-debtor = Избери поне един човек, който дължи.
expense-invalid-date = Тази дата не е валидна.
expense-payers-mismatch = Платците дават общо { $sum }, което не съвпада със сумата на разхода ({ $total }).
expense-debtors-mismatch = Длъжниците дават общо { $sum }, което не съвпада със сумата на разхода ({ $total }).

participants-none = Никой
participants-everyone = Всички ({ $count })
participants-some = { $count } от { $total }
participants-select-all = Избери всички
participants-by-shares = По дялове
split-amounts = Суми
participants-remaining = Остават { $amount }
participants-over-by = { $amount } в повече
participants-who-paid = Кой плати?
participants-who-received = Кой получи?
participants-who-transfers = Кой превежда?
participants-who-receives = Кой получава?
participants-for-whom = За кого?

stats-total-expenses = Общо разходи
stats-my-expenses = Моите разходи

tab-expenses = Разходи
tab-balance = Баланс
tab-reimbursements = Уреждане
balance-gets-back = Получава обратно
balance-owes = Дължи
balance-settled = Уредено
reimbursements-empty-title = Всичко е уредено!
reimbursements-empty-hint = Предложения за уреждане се появяват тук, когато сметките не са балансирани
reimbursement-owes = { $debtor } дължи на { $creditor }
reimbursement-record = Уреди
settlement-recorded = Изравняването е записано.
reimbursement-pay-with = Плати
reimbursement-pay-shared-by-title = Споделено от { $name }
reimbursement-pay-check-recipient = Преди да изпратиш, провери името на получателя, което показва приложението ти.
reimbursement-pay-title = Плати на { $name }
reimbursements-mine-title = Ти дължиш
reimbursements-others-title = Други връщания
copy = Копирай

user-selection-title = Кой участник си ти?
user-selection-hint = Избери името си от списъка.
user-selection-required = Моля, избери участник.
identity-claimed = Свързан с акаунт
identity-claimed-by = Акаунт на { $name }
identity-taken-repick = Друг акаунт е заявил участника, който използваше. Моля, избери друг.
participant-gone-repick = Участникът, който използваше, е премахнат от този проект. Моля, избери друг.

edit-project-title = Редактиране на проекта
edit-project-new-badge = нов
edit-project-deferred-new-members = добавянето на нови членове
edit-project-deferred-removals = премахването на членове
edit-project-offline-deferred = Офлайн: { $items } ще се приложи при повторно свързване.

export-failed = Експортът не успя: { $reason }

history-expense-added = Добавен разход: { $name }
history-expense-edited = Редактиран разход: { $name }
history-expense-deleted = Изтрит разход: { $name }
move-expense = Преместване в проект
move-expense-title = Преместване в…
move-current = Текущ
move-converted = { $currency }, превърнато по месечния курс
move-note-personal = В следващата стъпка ще избереш кой е платил и за кого. Разходът ще напусне Моите разходи.
move-note-group = Разходът ще напусне { $project } за всички членове и балансът на групата ще бъде преизчислен. В следващата стъпка ще избереш кой е платил и за кого.
move-banner = От { $from } в { $to }
move-submit = Премести
move-done = Разходът е преместен в { $project }
history-expense-moved = Разходът е преместен в друг проект: { $name }
personal-badge = Лично
move-members =
    { $count ->
        [one] { $count } член
       *[other] { $count } члена
    }
history-project-edited = Редактиран проект: { $name }
history-name-changed = Име: „{ $from }“ → „{ $to }“
history-description-added = Добавено описание: „{ $value }“
history-description-removed = Премахнато описание: „{ $value }“
history-description-changed = Описание: „{ $from }“ → „{ $to }“

### Sweep

field-amount = Сума
expense-name-placeholder = Ресторант, пазаруване…
name-suggestions = Предложения
expense-actions = Действия с разхода
expense-your-share = Твоят дял
expense-your-share-value = Твоят дял: { $amount } { $currency }
expense-share-percent = { $percent }%
expense-added-by = Добавено от { $name } на { $date }
expense-inconsistent-detail = Сумите не се равняват: { $paid } платени, { $owed } дължими, за разход от { $total }. Редактирай разхода, за да го поправиш.
missing-access-key = Липсва ключ за достъп. Отвори този проект през връзката му за споделяне.
filter-all = Всички
filter-my-payments = Моите плащания
filter-my-debts = Какво дължа
expense-filter-group = Филтър
expenses-search = Търсене на разходи
expenses-no-match = Няма съвпадащи разходи.
expenses-search-open = Търсене
expenses-search-clear = Изчистване на търсенето
expenses-search-summary =
    { $count ->
        [one] { $count } резултат
       *[other] { $count } резултата
    } · { $total } · всички месеци
participants-shares-for = Дялове за { $name }
participants-amount-for = Сума за { $name }
participants-unfix = Отключи сумата за { $name }
reimbursement-add = Добави уреждане
project-forget = Премахни от списъка ми
project-history-title = История
history-kind-add = Добавено
history-kind-delete = Изтрито
history-kind-edit = Редактирано
export = Експортирай
export-json = Експортирай JSON
export-csv = Експортирай CSV
share-link = Сподели
copy-link = Копирай връзката
in-app-browser = Продължи в браузъра си: това приложение може да загуби проекта.
copy-link-failed = Връзката не можа да бъде копирана
open-in-app = Отвори в приложението
not-found-title = Страницата не е намерена
not-found-back = Обратно към проектите

### Charts

charts-period = Период
period-all = Всичко
period-month = Месец
period-3months = 3 мес.
period-year = Година
period-custom = По избор
charts-tab-categories = Категории
charts-tab-trends = Тенденции
charts-total-spent = Общо похарчено
charts-avg-per-person = Средно на човек
charts-expense-count =
    { $count ->
        [one] { $count } разход
       *[other] { $count } разхода
    }
charts-nothing-to-show = Няма нищо за показване
charts-my-share-skipped =
    { $count ->
        [one] 1 проект не е отчетен - не е избран участник или данните му не се заредиха.
       *[other] { $count } проекта не са отчетени - не е избран участник или данните им не се заредиха.
    }

### Categories

category-food = Храна
category-transport = Транспорт
category-accommodation = Настаняване
category-leisure = Развлечения
category-shopping = Пазаруване
category-services = Услуги
category-parties-gifts = Партита и подаръци
category-other = Друго
categories-manage = Управлявай категориите
categories-title = Категории
categories-yours = Твоите категории
categories-builtin = Стандартни
categories-add = Добави категория
categories-in-parent = в { $parent }
categories-renamed-from = преименувана · първоначално { $name }
categories-hidden-hint = скрита · разходите ѝ отиват в { $other }
categories-always-shown = винаги видима
categories-hidden = Скрита
categories-new = Нова категория
categories-edit = Редактирай категорията
categories-parent = Отчита се в
categories-parent-hint = В статистиката на всичките ти проекти { $name } се отчита в { $parent }.
categories-create = Създай
categories-hide = Скрий тази категория
categories-hide-hint = Разходите ѝ се показват в { $other } за всички членове.
categories-delete-title = Да се изтрие ли „{ $name }“?
categories-delete-body = Засегнатите разходи ({ $count }) се връщат в { $parent }. Нито един разход не се изтрива.
categories-delete-body-unknown = Разходите ѝ се връщат в { $parent }. Нито един разход не се изтрива.
categories-delete-warning = Категорията изчезва за всички членове на проекта.
categories-summary-created = Създадени: { $count }
categories-summary-renamed = Преименувани: { $count }
categories-summary-hidden = Скрити: { $count }
categories-summary-default = Няма собствени категории
categories-offline = Категориите се управляват само онлайн. Свържи се отново и опитай пак.
categories-error-too-many = Един проект има най-много 20 собствени категории.
categories-error-full = Този проект достигна лимита си за категории.
categories-error-name = Дай име на категорията.
categories-error-missing = Тази категория междувременно се промени. Затвори и опитай пак.
history-category-created = Създадена категория: { $name }
history-category-edited = Редактирана категория: { $name }
history-category-deleted = Изтрита категория: { $name }
default-shares-title = Разпределение по подразбиране
default-shares-caption = Дялове по подразбиране при добавяне на разход
default-shares-less = Един дял по-малко за { $name }
default-shares-more = Един дял повече за { $name }
default-shares-count =
    { $count ->
        [one] { $count } дял
       *[other] { $count } дяла
    }
charts-project = Проект
charts-all-projects = Всички проекти
charts-date-from = От
charts-date-to = До
charts-total = Общо
charts-tab-people = Хора
charts-tab-projects = Проекти
charts-scope = Чии разходи
charts-scope-group = Група
charts-scope-me = Аз
charts-currency = Валута
charts-my-share = Моят дял
charts-share-of-total = { $pct }% от { $total }
charts-i-paid = Платих
charts-paid-more = С { $amount } повече от моя дял
charts-paid-less = С { $amount } по-малко от моя дял
charts-paid-even = Точно моят дял
charts-part-title = Твоят дял във всяка категория
charts-part-desc = Сивото е похарченото от групата, цветното – потребеното от теб.
charts-breakdown-title = Разбивка по категории
charts-breakdown-desc = Докосни сектор или ред, за да видиш разходите.
charts-of-total = { $amount } от { $total }
charts-show-all = Покажи всички ({ $count })
charts-show-less = Покажи по-малко
charts-spend-title = Разходи във времето
charts-group-by = Групирай по
bucket-day = Ден
bucket-week = Седмица
bucket-month = Месец
charts-avg = ср.
charts-cat-title-day = { $category }, ден по ден
charts-cat-title-week = { $category }, седмица по седмица
charts-cat-title-month = { $category }, месец по месец
charts-cat-desc = Избери категория, за да я следиш във времето.
charts-running-title = Натрупана сума
charts-running-desc = От { $date }.
charts-avg-per-day = { $amount } / ден средно
charts-avg-per-week = { $amount } / седмица средно
charts-avg-per-month = { $amount } / месец средно
charts-people-title = Кой носеше групата
charts-people-desc = Колко е платил всеки, до това, което е потребил.
charts-paid = Платено
charts-fair-share = Справедлив дял
charts-you = (ти)
charts-net-more = платил повече
charts-net-less = платил по-малко
charts-balance-title = Твоят баланс във времето
charts-balance-desc = Над линията групата ти дължи. Под нея ти дължиш на групата.
charts-owed = Дължат ти
charts-owe = Дължиш
charts-projects-title = Твоят дял по проекти
charts-projects-desc = Сумите се водят по валута.
history-empty = Няма събития
history-by = От { $name }
not-found-hint = Тази страница не съществува или е преместена.
payers-title-paid-by = Платено от
payers-title-sender = Подател
payers-title-received-by = Получател
gain-rule-notice = Отсега нататък който получи приход, дължи на останалите техния дял. Балансите в тази група се промениха и уредена група може отново да показва дългове: уреди ги с превод.
gain-rule-notice-dismiss = Разбрах
debtors-title-debtors = Дължат
debtors-title-recipients = Получатели
debtors-title-beneficiaries = Бенефициенти
debtors-title-for = За
debtors-title-recipient = Получател
expense-split-between = разделено между { $count }
expense-people =
    { $count ->
        [one] { $count } човек
       *[other] { $count } души
    }

### Welcome

welcome-title = Сметките ти не са ничия работа.
welcome-subtitle = Дели разходи с приятели.
welcome-note = Безплатно. Без акаунт. Без реклами.
welcome-link-title = Един линк и всички участват.
welcome-link-body = Никой не трябва да създава акаунт.
welcome-link-account = Акаунт? Никога задължителен. Служи да намираш проектите си на друго устройство, да каниш приятели от приложението и да споделяш данните си за плащане.
welcome-demo-project = Уикенд в Лион
welcome-private-title = Никой не може да чете сметките ти. Дори ние.
welcome-private-body = Имена, суми, проекти: всичко се шифрова на устройството ти. Само ти държиш ключа.
welcome-private-names = Имена
welcome-private-amounts = Суми
welcome-private-projects = Проекти
welcome-scan-title = Снимай касовата бележка.
welcome-scan-body = Сумата, датата и категорията се попълват сами. Всичко става на телефона ти. Снимката не се пази.
welcome-eu-title = 100% европейско
welcome-no-ads = Без реклами
welcome-no-trackers = Без тракери
welcome-step = Стъпка { $current } от { $total }
welcome-next = Напред
welcome-skip = Пропусни
welcome-start = Започни
welcome-how-it-works = Как точно работи?

### Help

help-intro = Често задаван въпрос? Докосни, за да разгънеш отговора.
help-create-project-q = Как да създам проект?
help-create-project-a = От началния екран докосни бутона + отдолу. Дай име на проекта, избери валутата му и си готов.
help-add-participants-q = Как да добавя участници?
help-add-participants-a = Отвори проекта и добави участници от списъка с членове. Всеки участник може да плаща или да дължи по разход.
help-share-project-q = Как да споделя проект?
help-share-project-a = Сподели URL адреса на проекта (този в адресната лента). Всеки с връзката може да вижда и редактира проекта.
help-add-expense-q = Как да добавя разход?
help-add-expense-a = В проекта докосни +, въведи сумата, посочи кой е платил и между кого да се раздели. Можеш да избереш и дата, различна от днешната.
help-types-q = Каква е разликата между разход, превод и приход?
help-types-expense = - покупка, направена от един човек и разделена между няколко.
help-types-transfer = - връщане на пари от един човек на друг, без разделяне.
help-types-gain = - получени пари (възстановяване, подарък), които принадлежат на няколко души: който ги е получил, дължи на другите техния дял.
help-gain-filter-q = Къде да намеря приход във филтрите?
help-gain-filter-a = Приход, който си получил, е в „Какво дължа“: дължиш на другите техния дял. Приход, в който имаш дял, е в „Моите плащания“.
help-past-date-q = Мога ли да датирам разход в миналото?
help-past-date-a = Да, полето за дата е свободно. Времето на създаване на записа се пази отделно.
help-who-owes-q = Как Counted изчислява кой какво дължи?
help-who-owes-a = Counted изчислява нетния баланс на всеки участник (колко е дал минус колко дължи), после предлага най-кратката поредица от преводи, която урежда всички.
help-minimal-transfers-q = Защо броят на предложените преводи е минимален?
help-minimal-transfers-a = Алгоритъмът първо съчетава баланси, които се компенсират точно, после обработва останалите от най-големия кредитор към най-големия длъжник. Резултатът: по-малко преводи, за да се уреди всичко.
help-import-tricount-q = Как да импортирам проект от Tricount?
help-import-tricount-a = От началния екран докосни бутона „+“ отдолу, после
help-import-tricount-b = Постави връзката за споделяне на Tricount, който искаш да импортираш.
help-import-json-q = Как да импортирам разходи от друго приложение или от таблица?
help-import-json-a = Counted чете JSON файл в своя формат за импорт, а ИИ асистент може да го напише от почти всичко. Докосни „+“, после „Импортирай проект“ и „Копирай промпта за ИИ асистент“, или избери файл, който вече имаш.
help-encryption-q = Шифровани ли са данните ми?
help-encryption-a = Да. Counted съчетава две гаранции:
help-encryption-e2ee-term = Шифроване от край до край
help-encryption-e2ee-def = - всичко между теб и сървъра пътува шифровано.
help-encryption-zero-term = Нулев достъп
help-encryption-zero-def = - ти шифроваш данните, преди да ги изпратиш, а сървърът пази само шифрован текст. Нямаме начин да го прочетем.
help-encryption-see = За подробности виж
help-forgot-password-q = Какво става, ако забравя паролата си?
help-forgot-password-warning = Никой не може да я възстанови вместо теб.
help-forgot-password-a = Паролата ти защитава ключовете ти за шифроване и никога не ни се изпраща: никой - включително ние - не може да дешифрира проектите ти вместо теб. Пази я добре, най-добре в мениджър на пароли.
help-forgot-password-recovery = С ключа за възстановяване от Настройки избираш нова парола и си връщаш всичко. Без ключ за възстановяване забравената парола изтрива предпочитанията ти, данните за плащане и кодовете на приятелите.
help-archive-delete-q = Как да архивирам или изтрия проект?
help-archive-delete-a = От екрана на проекта отвори менюто и избери
help-archive-delete-b = за да го скриеш, като го запазиш. Проектът се изтрива окончателно, когато последният му член го напусне.
help-delete-account-q = Как да изтрия акаунта си?
help-delete-account-a = Отвори Настройки и използвай „Изтрий акаунта ми“. Става незабавно и не може да бъде отменено.
help-contact = Друг въпрос? Пиши ни на

# Receipt scanning (mobile only)
expense-scan = Сканирай касова бележка
scan-in-progress = Четене на бележката…
scan-error-capture = Снимката не се получи. Опитай отново или въведи разхода ръчно.
scan-error-unreadable = Нищо четимо на тази бележка. Въведи разхода ръчно.
scan-check-amount = Провери сумата - не беше отпечатана ясно.
scan-take-photo = Направи снимка
scan-choose-photo = Избери снимка
expense-converted-from = Платени { $amount } { $from } · 1 { $from } = { $rate } { $to }
project-currency = Валута
project-currency-locked = Валутата се определя при създаването на проекта.
currency-search = Търсене на валута

update-required-title = Необходимо е обновяване
update-required-body = Тази версия на Counted е твърде стара, за да общува със сървъра. Обнови я, за да продължиш да използваш приложението.
update-required-button = Обнови

notifications-label = Известия
notifications-title = Известия
notifications-empty = Нищо ново
notifications-reminder = Дължиш { $amount } в { $project }

friends-title = Приятели
friends-signedout-title = Покани приятелите си без връзка
friends-add-title = Добави приятел
friends-add-from-project = Добави като приятел
friends-status-friend = Приятели
friends-status-sent = Изпратена
friends-request-sent = Заявката е изпратена
friends-no-account-key = Влез отново, за да управляваш приятелите си на това устройство.
friends-incoming-title = Заявки
friends-accept = Приеми
friends-decline = Откажи
friends-list-title = Моите приятели
friends-remove = Премахни
friends-remove-confirm-title = Премахване на приятел
friends-remove-confirm-message = { $email } вече няма да е сред приятелите ти, а ти – сред неговите. Всеки от вас може да изпрати нова покана по-късно.
friends-no-key = Още не е готово
friends-key-mismatch = Сървърът изпрати за акаунта ти публичен ключ, който не съвпада с личния ти ключ. Кодът ти за сигурност е скрит, а поканите са изключени на това устройство: някой може би манипулира сървъра.
keypair-mismatch = Ключовете, които сървърът изпрати за твоя акаунт, не съвпадат с тези на това устройство. Поканите и смените на ключ са изключени тук, докато не съвпаднат: някой може да манипулира сървъра.
friends-outgoing-title = Изпратени
friends-notify = Изпрати съобщение
friends-notify-message = Минавам на Counted за общите ни разходи. Безплатна регистрация на https://counted.fr с адреса { $email }: там чака моята покана за приятелство.
friends-notify-copied = Съобщението е копирано
friends-notify-copy-failed = Съобщението не можа да се копира
guests-hint-later = По-късно
invite-friends-title = Покани приятели
invite-friends-hint = Ключът на проекта се шифрова за всеки приятел на това устройство. Сървърът никога не го вижда.
invite-friends-empty = Още няма приятели за покана.
invite-friends-button = Покани
invite-sent = { $count ->
    [one] Поканата е изпратена
   *[other] Изпратени са { $count } покани
}
invitation-badge = Покана
invitation-to = Присъедини се към „{ $name }“
invitation-to-unnamed = Присъедини се към проект
invitation-unreadable = Тази покана не може да бъде отворена на това устройство
invitation-from = От { $email }
invitation-accept = Присъедини се
invitation-decline = Откажи

# Participants in the create and edit modals, and the "who are you?" picker - see
# docs/plans/friends.md §11.
participants-you-badge = Ти
participants-others = Други участници
participants-removed = Премахнати
participant-restore = Възстанови
participants-duplicate = „{ $name }“ вече е в списъка.
participants-input-label = Добави приятел или въведи име
participants-input-placeholder = Приятел или някакво име
participants-suggest-friend = Приятел · влиза като „{ $name }“, получава покана
participants-suggest-not-ready = Приятел · още не е готов
participants-suggest-guest = Добави „{ $text }“
participants-suggest-guest-sub = Гост
participants-friends = Твоите приятели
participants-all-friends = Всички приятели
participants-invite-badge = Покани
participants-guest-badge = Гост
participants-rename = Преименувай: { $name }
participants-remove = Премахни: { $name }
participants-rename-label = Ново име
participants-rename-save = Запази името
participants-rename-hint = Името, което всички виждат в този проект. Поканата пак отива до { $email }.
participants-invited-badge = Поканен
participants-invited-sub = { $email } · още не е приета
participants-invited-pending = Поканата още не е приета
participants-unlinked = Не е свързан с профил
add-project-create-invite = Създай и покани: { $count }
edit-project-save-invite = Запази и покани: { $count }
edit-project-you-are = В този проект ти си { $name }
edit-project-no-identity = Още не си избрал(а) кой си
edit-project-switch = Смени
edit-project-choose = Избери
invite-failed = Тези покани не можаха да бъдат изпратени: { $emails }
invite-waiting = Тези приятели трябва да отворят Counted веднъж, преди да могат да бъдат поканени: { $emails }
key-offer-title = Отваряне на { $name }?
key-offer-body = Получи нов достъп до този проект. Приеми го, ако идва от човек, когото познаваш.
key-offer-use = Отвори
invite-again = Покани отново
friend-picker-title = Добави приятели
user-selection-invited-hint = { $email } те покани в „{ $project }“.
user-selection-suggested = Предложено
user-selection-suggested-sub = { $email } те добави с това име
user-selection-confirm-as = Аз съм { $name }
user-selection-missing = Името ти го няма? Помоли участник да те добави в настройките на проекта.

## Повтарящи се разходи

repeat-label = Повтаряне
repeat-none = Не се повтаря
repeat-weekly = Всяка седмица
repeat-biweekly = На всеки 2 седмици
repeat-monthly = Всеки месец
repeat-quarterly = На всеки 3 месеца
repeat-yearly = Всяка година
repeat-every-weeks = На всеки { $count } седм.
repeat-every-months = На всеки { $count } мес.
repeat-every-years = На всеки { $count } г.
repeat-custom = Персонализирано…
repeat-every = На всеки
repeat-unit-weeks = седм.
repeat-unit-months = мес.
repeat-unit-years = г.
repeat-on-weekday = ден: { $weekday }
repeat-on-day = на { $day }-о число
repeat-on-day-month = на { $day } { $month }
repeat-month-end = В по-кратките месеци се пада на последния ден.
repeat-ends = Край
repeat-ends-never = Никога
repeat-ends-on = На дата
repeat-ends-after = След
repeat-fewer = По-малко
repeat-more = Повече
repeat-last-on = последен на { $date }
repeat-variable = Сумата се променя всеки път
repeat-variable-hint = Всеки се добавя с последната сума и се отбелязва „за потвърждение“.
repeat-done = Готово
repeat-no-end = Без край
repeat-until = До { $date }
repeat-occurrences = Брой повторения: { $count }
repeat-offline = Нужна е връзка. Самият разход пак може да се добави.
repeat-foreign = Повтаря се като { $amount } { $currency }, превалутирано веднъж по днешния курс. Ще бъдеш предупреден, ако курсът се промени с повече от 5 %.
repeat-backfill = Започва в миналото. Разходи, добавени сега: { $count }.
add-and-repeat = Добави и повтаряй
weekday-1 = понеделник
weekday-2 = вторник
weekday-3 = сряда
weekday-4 = четвъртък
weekday-5 = петък
weekday-6 = събота
weekday-7 = неделя
recurring-title = Повтарящи се разходи
recurring-strip = Повтарящи се разходи: { $count }
recurring-next = Следващ: { $name }, { $date }
recurring-to-confirm = За потвърждение: { $count }
recurring-per-month = На месец, прибл.
recurring-your-share = Твоят дял
recurring-active = Активни
recurring-paused = На пауза
recurring-finished = Приключени
recurring-paid-by = плаща { $name }
recurring-next-on = Следващ на { $date }
recurring-progress = { $done } от { $total }
recurring-rate-badge = Курсът се промени с { $percent } %
recurring-empty = Още нищо не се повтаря. Избери „Повтаряне“, когато добавяш разход: наем, абонаменти, сметки.
recurring-next-ones = Следващи
recurring-added-so-far = Добавени досега
recurring-set-up-by = Създаден от
recurring-pause = Пауза
recurring-resume = Продължи
recurring-stop = Спри повтарянето
recurring-stop-title = Да се спре ли „{ $name }“?
recurring-stop-message = Няма да се повтаря повече. Вече добавените разходи остават.
recurring-resume-title = Да продължи ли „{ $name }“?
recurring-resume-message = Следващ на { $date }. Пропуснатите по време на паузата дати не се добавят.
recurring-edit-title = Редактиране на повтарящ се разход
recurring-edit-banner = Промените важат от { $date }. Вече добавените разходи остават непроменени.
recurring-next-on-label = Следващ на
recurring-next-too-early = Следващата дата трябва да е след последния вече добавен разход.
recurring-use-stop = За да го прекратиш, използвай „Спри повтарянето“ в повтарящия се разход.
recurring-drift = Курсът на { $currency } се е променил с { $percent } % от създаването. Всеки още се добавя като { $amount } { $project_currency } (1 { $currency } = { $rate }). По днешния курс би бил { $today_amount } { $project_currency }.
recurring-use-rate = Използвай днешния курс
recurring-keep = Запази { $amount } { $currency }
recurring-added = Добавени повтарящи се разходи: { $count }
recurring-blocks-removal = { $name } още не може да бъде премахнат: участва в { $rules }. Извади { $name } от тях или ги спри и запази отново.
history-recurring-added = Добавен автоматично: { $name } ({ $date })
history-recurring-created = Създаден повтарящ се разход: { $name }
history-recurring-edited = Редактиран повтарящ се разход: { $name }
history-recurring-paused = Повтарящ се разход на пауза: { $name }
history-recurring-resumed = Възобновен повтарящ се разход: { $name }
history-recurring-stopped = Спрян повтарящ се разход: { $name }
occurrence-recurring = Повтарящ се разход
occurrence-auto = Добавен автоматично от повтарящ се разход.
occurrence-auto-next = Добавен автоматично от повтарящ се разход. Следващ на { $date }.
occurrence-auto-stopped = Добавен автоматично от повтарящ се разход, който оттогава е спрян.
occurrence-manage = Управление
estimate-badge = За потвърждение
planned-badge = Планирано
catch-up-add = Добави { $day }
evening-reminder-offer = Напомняне в { $time }?
evening-reminder-no = Не, благодаря
evening-reminder-yes = Да
evening-reminder-title = Вечерно напомняне
evening-reminder-time = Час на напомнянето
evening-reminder-text = Някакъв разход днес?
category-parts-title = Няколко категории
category-parts-single = Само една
category-parts-add = Категория
category-parts-too-much = Категориите заедно достигат или надхвърлят цялата сума.
category-parts-row = { $category } · { $count } категории
wallets-title = Карти и сметки
wallets-unspecified = Не е посочено
wallets-groups = Групи
wallets-error-too-many = Най-много осем: първо архивирай една.
wallet-sheet-title = Карта или сметка
wallet-deferred = Отложено дебитиране
wallet-debit-day = Дебитиране на
wallet-debit-on = Дебитиране на { $day } { $month }
wallet-paid-with = Платено с
wallet-archive = Архивирай
wallets-offline = Картите и сметките се управляват само онлайн. Свържи се отново и опитай пак.
wallets-error-name = Дай име.
wallets-error-missing = Това междувременно се промени. Затвори и опитай пак.
history-wallet-added = Добавена карта или сметка: { $name }
history-wallet-edited = Редактирана карта или сметка: { $name }
history-wallet-archived = Архивирана карта или сметка: { $name }
expense-pending = Изчаква
estimate-title = Сума за потвърждение.
estimate-body = Добавен с предишната сума. Въведи истинската, когато я научиш.
estimate-confirm = Потвърди сумата
apply-to = Приложи за
apply-this-only = Само този разход
apply-and-next = Този и следващите
apply-and-next-hint = Повтарящият се разход се променя от { $date }
apply-rule-failed = Разходът е запазен, но повтарящият се разход не е променен.
occurrence-delete-message = „{ $name }“ от { $date } ще бъде изтрит окончателно. Повтарянето продължава и тази дата няма да се върне.
occurrence-delete-one = Изтрий само този
occurrence-delete-stop = Изтрий и спри повтарянето
error-recurring-clock = Часовникът на това устройство избързва. Провери датата и часа.
error-recurring-not-found = Този повтарящ се разход вече не съществува.
error-recurring-stale = Някой междувременно промени този повтарящ се разход. Той е презареден: провери го и запази отново.
error-too-many-recurring = Този проект вече има 50 повтарящи се разхода. Спри някой ненужен, за да добавиш нов.
error-user-in-recurring = Този участник е част от повтарящ се разход. Първо го извади оттам или спри разхода.

home-owed-to-you = Дължат ти
home-you-owe = Дължиш
home-details-show = Подробности
home-details-hide = Скрий подробностите
home-all-settled = Всичко е уредено
home-pay = Плати
home-remind = Напомни
home-remind-message = Малко напомняне: в { $project } още има неуредени възстановявания.
home-remind-sent = Напомнянето е изпратено
home-row-owed = дължат ти
home-row-owe = дължиш
home-row-settled = Уредено
home-row-quits = При теб е уредено
home-row-pending =
    { $count ->
        [one] { $count } чакащо плащане
       *[other] { $count } чакащи плащания
    }
home-totals-partial = Без проекти без обменен курс
error-account-key-changed = Ключът на акаунта ти беше сменен на друго устройство. Влез отново, за да продължиш.
settings-security = Сигурност
settings-change-password-hint = Проектите и данните ти остават същите. Другите ти устройства излизат от акаунта.
change-password-title = Смени паролата си
change-password-current = Текуща парола
change-password-new = Нова парола
change-password-confirm = Потвърди новата парола
change-password-mismatch = Двете нови пароли не съвпадат.
change-password-submit = Смени паролата
change-password-submitting = Сменя се…
change-password-done = Паролата е сменена. Другите ти устройства излязоха от акаунта.
error-rotation-incomplete = Акаунтът ти се промени междувременно. Опитай отново.
error-key-lifecycle-unavailable = Още не е налично: първо всички трябва да имат най-новата версия на приложението.
compromised-title = Смени паролата и ключовете
compromised-body = Паролата и ключовете на акаунта ти се сменят, а всички други устройства излизат. Приятелите ти ще видят, че кодът ти за сигурност се променя: сравнете го отново.
compromised-switch = Паролата ми може да е разкрита
compromised-switch-hint = Сменя и ключовете на акаунта ти.
compromised-recovery-note = Ще получиш нов ключ за възстановяване.
compromised-submit = Смени паролата и ключовете
compromised-done = Паролата и ключовете на акаунта са сменени. Помоли приятелите си да сравнят новия ти код за сигурност.
friends-code-matches = Кодът съвпада
friends-code-trusted = Кодът е потвърден.
settings-recovery-key = Ключ за възстановяване
settings-recovery-key-pending = Нов ключ го заменя на { $when }. Не беше ти? Отмени с текущия си ключ.
settings-recovery-key-pending-new = Новият ти ключ важи от { $when }.
recovery-key-cancel-replacement = Отмени новия ключ
recovery-key-title = Твоят ключ за възстановяване
recovery-key-body = Запиши го или го запази там, където само ти имаш достъп. Counted не може да го покаже отново или да го възстанови вместо теб.
recovery-key-copy = Копирай
recovery-key-copied = Копирано
recovery-key-save = Запази като файл
recovery-key-print = Отпечатай
recovery-key-next = Продължи
recovery-key-confirm-last = За да провериш дали ключът е копиран правилно, въведи последните му 4 знака.
recovery-key-confirm-mismatch = Знаците не съвпадат. Провери ги и опитай отново.
recovery-key-password-body = Въведи паролата си, за да запазиш ключа в акаунта.
recovery-key-submit = Запази ключа
recovery-key-done = Ключът за възстановяване е запазен.
recovery-key-replacement-done = Новият ключ е запазен. Заменя текущия след 72 часа; дотогава текущият още работи.
recovery-key-field = Ключ за възстановяване
recovery-key-file-intro = Ключ за възстановяване на Counted
recovery-key-cancel-done = Новият ключ е отменен.
recovery-check-body = Въведи или постави ключа си за възстановяване веднъж.
recovery-check-open-file = Отвори файл
recovery-check-done = Готово
compromised-new-key = Запази новия ключ за възстановяване сега: заменя стария.
pending-reset-title = Поискано е нулиране
pending-reset-body = Влиза в сила на { $when }. Не беше ти? Отмени с паролата си.
pending-reset-cancel = Отмени нулирането
pending-reset-cancelled = Нулирането е отменено.
undelivered-notice-title = Имейлът за сигурност не е изпратен
undelivered-password-changed = Паролата ти беше сменена
undelivered-recovery-key-set = Създаден е ключ за възстановяване
undelivered-recovery-key-replacement = Поискан е нов ключ за възстановяване
undelivered-reset-requested = Поискано е нулиране на акаунта
undelivered-reset-cancelled = Нулирането е отменено
undelivered-account-recovered = Акаунтът е възстановен
undelivered-reset-undone = Акаунтът е върнат в предишното състояние
undelivered-account-disabled = Акаунтът е деактивиран
login-forgot = Забравена парола?
forgot-title = Забравена парола
forgot-body = Въведи имейла си. Ако има акаунт, ще изпратим връзка за избор на нова парола.
forgot-submit = Изпрати връзката
forgot-sent = Ако този адрес има акаунт, връзката е на път. Изтича след 24 часа.
reset-title = Върни акаунта си
reset-with-key-body = Въведи ключа за възстановяване и нова парола: всичко се връща както беше.
reset-submit-key = Възстанови акаунта ми
reset-no-key = Нямам ключа за възстановяване
reset-without-key-title = Нулиране без ключ за възстановяване
reset-without-key-body = Акаунтът ти започва отначало с нова парола след 72 часа. Проектите се връщат от устройствата ти и връзките за споделяне; настройките, данните за плащане и кодовете на приятелите не. Дотогава текущата парола работи и може да отмени нулирането.
reset-name = Твоето име
reset-submit-request = Нулирай акаунта ми
reset-requested = Готово. Новата парола работи от { $when }. Дотогава текущата парола работи и може да отмени.
reset-pending-already = Вече има чакащо нулиране до { $when }. Нова заявка започва 72-та часа отначало.
recovered-done = Акаунтът ти е върнат. Другите устройства излязоха.
session-ended = Сесията ти изтече. Влез отново: проектите ти все още са тук.
login-reset-undoable = Тази парола беше заменена с нулиране през последните 30 дни. Ако не си го поискал, отмени го: акаунтът се връща какъвто беше.
login-undo-reset = Отмени нулирането
reset-undone = Нулирането е отменено. Акаунтът е както преди.
error-reset-pending = Новата парола работи, когато нулирането влезе в сила, 72 часа след заявката.
error-reset-blocks-key-change = Нулиране на този акаунт чака. Тази промяна отново ще работи, когато нулирането влезе в сила или бъде отменено.
error-account-disabled = Този акаунт беше изтрит малко след нулиране и чака да бъде заличен. Предишната парола все още може да отмени нулирането.
error-deletion-held = Предстои нулиране или смяна на ключ. За да изтриеш сега, въведи ключа за възстановяване, който имаше преди.
error-recovery-key-invalid = Този ключ за възстановяване не отваря този акаунт.
error-recovery-key-held = Този нов ключ още не е активен.
error-project-key-required = Този проект се нуждае от ключа си. Отвори го отново от връзката за споделяне.
names-or = { $first } или { $last }
participants-admin-badge = Админ
edit-project-succession = Ако в проекта не остане админ, ролята поема членът с акаунт, който е в него най-отдавна.
member-sheet-account = Член с акаунт
member-actions = Действия: { $name }
member-make-admin = Дай роля на админ
member-make-admin-hint = Ще може да сменя ключа на проекта и да премахва членове.
member-made-admin = { $name } вече има роля на админ.
group-security = Сигурност на проекта
group-security-admin = Сигурност на проекта · имаш роля на админ
group-rotate = Смени ключа на проекта
group-rotate-hint = Ако връзката към проекта е изтекла: притежателите на старата връзка губят достъп до проекта.
group-remove = Премахни някого от проекта
group-remove-hint = Отнема достъпа и едновременно сменя ключа.
group-admins-only = Само за админи.
group-admins-only-account = Само за админи, които имат акаунт.
group-ask-admin = Попитай админа на проекта: { $names }.
group-ask-admins = Попитай админите на проекта: { $names }.
group-ask-an-admin = Попитай някой от админите на проекта.
group-with-account = С акаунт
group-free = Безплатно
group-sign-in-hint = Админ на проекта ({ $names }) после може да ти даде ролята.
group-sign-in-hint-any = Админ на проекта после може да ти даде ролята.
group-no-admin = Този проект няма админ, затова ключът му не може да се смени.
group-hide = Скрий някого
group-hide-hint = Скрива човека от списъците, без да отнема достъпа му: връзката и ключът продължават да работят.
group-recreate-hint = Този проект няма админ. За да премахнеш някого, създай нов проект.
group-recreate = Създай нов проект
group-no-admin-yet = Този проект все още няма админ.
group-creator-hint = Само ти можеш да станеш админ на този проект, като създадеш акаунт.
group-creator-elsewhere-hint = Само лицето, създало проекта, може да стане негов админ, като създаде акаунт. Иначе създай нов проект, за да премахнеш някого.
member-revoke-admin = Отнеми ролята на админ
member-revoke-admin-hint = Вече няма да може да сменя ключа на проекта, нито да премахва членове.
member-revoked-admin = { $name } вече няма роля на админ.
member-step-down = Спри да бъдеш админ
member-step-down-hint = Вече няма да можеш да сменяш ключа на проекта, нито да премахваш членове.
member-stepped-down = Вече нямаш роля на админ.
member-remove = Премахни от проекта
member-remove-hint = Сменя ключа на проекта: { $name } няма да може да чете нищо ново.
member-hide = Скрий от списъците
error-user-not-admin = Този член не е админ.
error-creator-proof-invalid = Това устройство не е създало този проект.
error-project-has-admin = Този проект вече има админ.
error-stale-rev = Това беше променено междувременно на друго устройство. Опитай отново.
error-rev-required = За да запазиш тази промяна, е нужна по-нова версия на приложението. Обнови приложението.
participants-reloaded = Някой междувременно промени участниците. Те са презаредени: провери ги и запази отново.
participants-reload-unreadable = Някои участници не могат да бъдат прочетени на това устройство, затова промените по участниците не са запазени. Отвори проекта отново.
error-not-project-admin = Само админите на проекта могат да направят това.
error-user-not-claimed = Това лице няма акаунт, затова не може да е админ.
error-project-key-rotated = Ключът на проекта е сменен. Поискай новата връзка от член.
error-project-rotating = Ключът на проекта се сменя. Опитай отново след малко.
error-rotation-expired = Смяната на ключа отне твърде дълго и беше отменена. Започни отначало.
error-rotation-rows-changed = Проектът се промени по време на смяната на ключа. Започни отначало.
project-rotated-title = Вече нямаш достъп до този проект
project-rotated-body = Ключът на този проект е сменен от админа. Поискай новата връзка от админа.
store-locked-title = Запазените ти данни са заключени
store-locked-body = Counted не успя да отвори данните, запазени на този телефон. Отключи телефона и опитай отново.
store-lost-title = Този телефон загуби ключа към данните си
store-lost-body = Counted вече не може да отвори данните, запазени на този телефон. Нулирай го, за да започнеш отначало: проектите, запазени в профила ти, се връщат, когато влезеш.
store-retry = Опитай отново
store-reset = Нулирай този телефон
store-reset-warning = Проектите, които не са запазени в профил, ще бъдат загубени завинаги.
store-reset-confirm = Нулирай и ги загуби
store-memory-title = Този телефон не може да защити данните ти
store-memory-body = Counted не записва нищо на него. Влизай при всяко отваряне на приложението и проектите ти ще са там.
set-aside-title = Намерени липсващи проекти: { $count }
set-aside-delete-title = Да се изтрият ли тези проекти?
set-aside-delete-message = Това устройство ще ги загуби завинаги.
project-rotated-open-link = Отвори връзка
rotation-remove-title = Да се премахне ли { $name } от проекта?
rotation-rotate-title = Да се смени ли ключът на проекта?
rotation-remove-body = Премахването на член означава нов ключ. Новата връзка трябва да се сподели с хората без акаунт.
rotation-rotate-body = Със старата връзка вече няма да има достъп до проекта. Новата връзка трябва да се сподели с хората без акаунт.
rotation-boxed =
    { $count ->
        [0] Никой друг член няма да получи ключа автоматично
        [one] { $count } член ще получи ключа автоматично
       *[other] { $count } члена ще получат ключа автоматично
    }
rotation-by-link-title = Хора, на които трябва да изпратиш новата връзка
rotation-by-link-hint = Тези хора нямат акаунт. Ще им изпратиш връзката веднага след това.
rotation-names-and = { $first } и { $last }
rotation-names-and-others = { $names } и още { $count }
rotation-confirm-remove = Премахни и смени ключа
rotation-confirm-rotate = Смени ключа
claims-reset = Нулирай кой кой е
claims-reset-title = Нулиране на кой кой е?
claims-reset-body = Всеки член потвърждава отново своя участник.
claims-reset-first = Първо нулирай кой кой е
claims-unsynced = Изчаква се синхронизация
claims-readable = Кой кой е отново се чете
rotation-sealed =
    { $count ->
        [one] { $shown } елемент шифриран отново
       *[other] { $shown } елемента шифрирани отново
    }
rotation-done-title = Новият ключ е в сила
rotation-done-removed = { $name } вече не е част от проекта.
rotation-done-rotated = Ключът на проекта е сменен.
rotation-done-boxed =
    { $count ->
        [0] Никой друг член не получи ключа автоматично.
        [one] { $count } член получи ключа автоматично.
       *[other] { $count } члена получиха ключа автоматично.
    }
rotation-new-link =
    { $count ->
        [0] Нова връзка към проекта
        [one] Нова връзка за изпращане · { $count } човек без акаунт
       *[other] Нова връзка за изпращане · { $count } души без акаунт
    }
rotation-link-renewed = Връзката е подновена успешно.
security-securing = Защитаване…
login-securing-finish = Завърши на използваното устройство.
login-securing-recovery = Използвай ключа за възстановяване
login-securing-reset = Нулирай паролата
security-recovery-check = За проверка
fault-title = Проблем със сървъра
fault-waiting = Изчакване
fault-ask-link = Поискай връзка
fault-replace-keys = Смени ключовете
fault-ask-message = Можеш ли пак да ми пратиш връзката към „{ $name }“?
fault-to-redo = За повторение
fault-redo-remove = Премахни: { $name }
manifest-key-change = Ключът се сменя
manifest-member-check = Чака се член
history-key-changed = Ключът на проекта е сменен
history-member-removed = { $name } вече не е част от проекта
history-claim-converted = Обновена връзка с акаунт: { $name }
project-rotated-row-hint = Ключът е сменен. Поискай новата връзка.

## Settings and Friends redesign (docs/plans/friends-settings-redesign.md)
settings-group-sharing = Споделяне
settings-group-help = Помощ и информация
settings-recovery-key-created = Създаден
settings-recovery-key-missing = За създаване
settings-recovery-key-replacing = Предстои замяна
settings-password = Парола
settings-recovery-key-footnote = Без ключ за възстановяване забравената парола изтрива предпочитанията ти, данните за плащане и кодовете на приятелите.
erase-device-row = Изтрий това устройство
erase-device-row-hint = Излиза от акаунта и изтрива данните, запазени на това устройство.
account-delete-hint = Незабавно и окончателно.
settings-open-source = Отворен код, AGPL-3.0
settings-upsell-short = Без акаунт проектите ти остават на това устройство. С акаунт те следват навсякъде, шифровани.
settings-locked-group = С акаунт
settings-locked-payment-short = Виждат го тези, които ти дължат
payment-methods-title = Начини на плащане
payment-methods-row-hint = Споделени с приятелите ти
payment-methods-intro = Споделени с приятелите ти. Шифровани с акаунта ти.
payment-methods-footnote = Начинът на плащане се споделя (макс. 20) с членовете на проектите ти в раздела Уреждане.
payment-method-shared-pill = Споделен
payment-method-share-groups = Сподели в групите си
payment-method-label-optional = Име (по избор)
payment-method-delete-confirm-title = Да се изтрие ли този начин на плащане?
payment-method-delete-confirm-message = { $name } вече няма да се показва в проектите ти.
payment-methods-empty-title = Няма начин на плащане
payment-methods-empty-body = Добави своя IBAN или приложение за плащане: ще го виждат тези, които ти дължат.
payment-method-masked = { $kind }, завършващ на { $last }
friends-to-check = За проверка
friends-code-changed-row = Кодът му е сменен
friends-own-code = Твоят код за сигурност
friends-own-code-hint = Приятелите ти виждат този код, когато отворят страницата ти. Ако и при тях е същият, те наистина канят теб.
friends-received = Получени
friends-received-on = Получена на { $date }
friends-pending = Изчакващи
friends-from-project = От проект
friends-accept-label = Приеми заявката от { $email }
friends-decline-label = Откажи заявката от { $email }
friends-send = Изпрати
friends-sent-hint = Още няма акаунт? Кажи му: съобщението го кани да се регистрира с този адрес.
friends-add-shares = Този човек ще види името и адреса ти: { $name }, { $email }
friends-shared-projects = Общи проекти
friends-shared-count = { $count ->
    [one] { $count } общ проект
   *[other] { $count } общи проекта
}
friends-shared-all = Виж всички
friends-name-pending = Още няма име
settings-name-title = Твоето име
name-shared-hint = Приятелите ти виждат това име
name-not-shown = Това име не може да се покаже. Смени го.
friends-mail-checkbox = Изпрати и покана по имейл
friends-mail-helper = Имейлът не е криптиран от край до край и ще бъде обработен от нашия доставчик. Твоят адрес ще се вижда в изпратения имейл.
friends-mail-learn-more = Научи повече
friends-sent-mail-hint = Counted изпраща имейл на този адрес, освен ако наскоро не е получил покана или не се е отписал.
friends-sent-private-hint = Нищо не е напуснало шифроването.
friends-add-another = Добави още някого
unsubscribe-title = Имейли с покани
unsubscribe-body = Да спрат ли всички имейли с покани от Counted към този адрес? Приятелите ти пак могат да те поканят в приложението.
unsubscribe-kept = За да се спазва този избор, Counted пази отпечатък на адреса, никога самия адрес.
unsubscribe-confirm = Никога не ми изпращай покани по имейл
unsubscribe-done = Готово. Counted няма повече да изпраща имейли с покани до този адрес.
friends-their-code = Неговият код за сигурност
friends-code-compare-hint = Прочетете го заедно. Той трябва да вижда същия код в горната част на своята страница Приятели.
friends-no-key-hint = Още не е готово: ключът му се създава, когато следващия път отвори Counted. Дотогава не можеш да го поканиш.
friends-remove-row = Премахни от приятелите ми
friends-new-code = Нов код
friends-key-changed-hint-short = Проверете този код заедно, извън това приложение. Дотогава поканите с него са блокирани.
friends-kem-changed-title = Ключът му е заменен
friends-kem-changed-body = Постквантовата част от ключа му се смени, но кодът му не. Защитата на акаунт сменя и двете, така че някой може да е подменил този ключ. Поканите с него остават блокирани.
friends-kem-changed-hint = Можеш да го премахнеш и после да изпратиш нова заявка: ключът му ще бъде закрепен отново.
friends-key-unsigned-body = Ключовете му не съвпадат с кода му. Поканите с него остават блокирани.
friends-compare-again = Сравни отново
friends-verified = Потвърдено
friends-verified-hint = Всяка смяна на ключа ще те помоли да сравниш отново.
friends-qr = QR код
friends-qr-scan = Сканирай неговия QR
friends-qr-match = Кодовете съвпадат
friends-qr-mark = Маркирай като потвърдено
friends-qr-mismatch = Кодовете се различават
friends-qr-none = Не е намерен код
friends-pending-sheet = Заявката е изпратена, изчаква.
friends-withdraw-row = Отмени заявката
friends-empty-title = Още няма приятели
friends-empty-body = Добави някого по имейл, после го покани в проект, без да споделяш връзка.
friends-requests-empty-title = Няма заявки
friends-requests-empty-body = Тук се показват получените и изпратените заявки.
friends-code-hidden = Кодът ти е скрит.
friends-code-hidden-body = Ключ, изпратен за акаунта ти, не съвпада с това устройство. Поканите тук са изключени.

### Link preview

share-preview-title = Нашите разходи в Counted
share-preview-description = Отвори линка, за да видиш разходите и кой колко дължи. Без акаунт, шифровано на устройството ти.

### Currency names

currency-EUR = Евро
currency-AED = Дирхам на Обединените арабски емирства
currency-AFN = Афганистански афган
currency-ALL = Албански лек
currency-AMD = Арменски драм
currency-AOA = Анголска кванза
currency-ARS = Аржентинско песо
currency-AUD = Австралийски долар
currency-AWG = Арубски флорин
currency-AZN = Азербайджански манат
currency-BAM = Босненска конвертируема марка
currency-BBD = Барбадоски долар
currency-BDT = Бангладешка така
currency-BHD = Бахрейнски динар
currency-BIF = Бурундийски франк
currency-BMD = Бермудски долар
currency-BND = Брунейски долар
currency-BOB = Боливийско боливиано
currency-BRL = Бразилски реал
currency-BSD = Бахамски долар
currency-BTN = Бутански нгултрум
currency-BWP = Ботсванска пула
currency-BYN = Беларуска рубла
currency-BZD = Белизийски долар
currency-CAD = Канадски долар
currency-CDF = Конгоански франк
currency-CHF = Швейцарски франк
currency-CLP = Чилийско песо
currency-CNY = Китайски юан
currency-COP = Колумбийско песо
currency-CRC = Костарикански колон
currency-CUP = Кубинско песо
currency-CVE = Ескудо на Кабо Верде
currency-CZK = Чешка крона
currency-DJF = Джибутски франк
currency-DKK = Датска крона
currency-DOP = Доминиканско песо
currency-DZD = Алжирски динар
currency-EGP = Египетска лира
currency-ERN = Еритрейска накфа
currency-ETB = Етиопски бир
currency-FJD = Фиджийски долар
currency-FKP = Фолкландска лира
currency-GBP = Британска лира
currency-GEL = Грузински лари
currency-GHS = Ганайско седи
currency-GIP = Гибралтарска лира
currency-GMD = Гамбийско даласи
currency-GNF = Гвинейски франк
currency-GTQ = Гватемалски кетцал
currency-GYD = Гаянски долар
currency-HKD = Хонконгски долар
currency-HNL = Хондураска лемпира
currency-HTG = Хаитски гурд
currency-HUF = Унгарски форинт
currency-IDR = Индонезийска рупия
currency-ILS = Израелски нов шекел
currency-INR = Индийска рупия
currency-IQD = Иракски динар
currency-IRR = Ирански риал
currency-ISK = Исландска крона
currency-JMD = Ямайски долар
currency-JOD = Йордански динар
currency-JPY = Японска йена
currency-KES = Кенийски шилинг
currency-KGS = Киргизстански сом
currency-KHR = Камбоджански риел
currency-KMF = Коморски франк
currency-KPW = Севернокорейски вон
currency-KRW = Южнокорейски вон
currency-KWD = Кувейтски динар
currency-KYD = Кайманов долар
currency-KZT = Казахстанско тенге
currency-LAK = Лаоски кип
currency-LBP = Ливанска лира
currency-LKR = Шриланкска рупия
currency-LRD = Либерийски долар
currency-LSL = Лесотско лоти
currency-LYD = Либийски динар
currency-MAD = Марокански дирхам
currency-MDL = Молдовска лея
currency-MGA = Малгашко ариари
currency-MKD = Македонски денар
currency-MMK = Мианмарски киат
currency-MNT = Монголски тугрик
currency-MOP = Патака на Макао
currency-MRU = Мавританска угия
currency-MUR = Маврицийска рупия
currency-MVR = Малдивска руфия
currency-MWK = Малавийска куача
currency-MXN = Мексиканско песо
currency-MYR = Малайзийски рингит
currency-MZN = Мозамбикски метикал
currency-NAD = Намибийски долар
currency-NGN = Нигерийска найра
currency-NIO = Никарагуанска кордоба
currency-NOK = Норвежка крона
currency-NPR = Непалска рупия
currency-NZD = Новозеландски долар
currency-OMR = Омански риал
currency-PAB = Панамска балбоа
currency-PEN = Перуански сол
currency-PGK = Папуа-новогвинейска кина
currency-PHP = Филипинско песо
currency-PKR = Пакистанска рупия
currency-PLN = Полска злота
currency-PYG = Парагвайско гуарани
currency-QAR = Катарски риал
currency-RON = Румънска лея
currency-RSD = Сръбски динар
currency-RUB = Руска рубла
currency-RWF = Руандски франк
currency-SAR = Саудитски риал
currency-SBD = Долар на Соломоновите острови
currency-SCR = Сейшелска рупия
currency-SDG = Суданска лира
currency-SEK = Шведска крона
currency-SGD = Сингапурски долар
currency-SHP = Лира на Света Елена
currency-SLE = Сиералеонско леоне
currency-SOS = Сомалийски шилинг
currency-SRD = Суринамски долар
currency-SSP = Южносуданска лира
currency-STN = Добра на Сао Томе и Принсипи
currency-SVC = Салвадорски колон
currency-SYP = Сирийска лира
currency-SZL = Свазилендски лилангени
currency-THB = Тайландски бат
currency-TJS = Таджикистански сомони
currency-TMT = Туркменски манат
currency-TND = Тунизийски динар
currency-TOP = Тонганска паанга
currency-TRY = Турска лира
currency-TTD = Долар на Тринидад и Тобаго
currency-TWD = Тайвански долар
currency-TZS = Танзанийски шилинг
currency-UAH = Украинска гривня
currency-UGX = Угандски шилинг
currency-USD = Щатски долар
currency-UYU = Уругвайско песо
currency-UZS = Узбекски сум
currency-VES = Венецуелски боливар (VES)
currency-VND = Виетнамски донг
currency-VUV = Вануатско вату
currency-WST = Самоанска тала
currency-XAF = Централноафрикански франк
currency-XCD = Източнокарибски долар
currency-XCG = Caribbean Guilder
currency-XOF = Западноафрикански франк
currency-XPF = CFP франк
currency-YER = Йеменски риал
currency-ZAR = Южноафрикански ранд
currency-ZMW = Замбийска куача
currency-ZWG = Zimbabwe Gold
badges-title = Моите значки
badges-row-count = { $earned } от { $total }
badges-collection = Моята колекция
badges-family-discovery = Откриване
badges-family-security = Сигурност
badges-family-together = Заедно
badges-family-personal = Моите разходи
badges-show = Показвай значките
badges-show-hint = Колекцията и съобщенията „Получена значка“
badges-private = Никой друг не вижда тези значки. Изчисляват се на устройството ти и не отключват нищо.
badges-earned-toast = Получена значка: { $name }.
badges-earned-on = Получена на { $date }
badges-locked = Още не е получена
badge-premier-ticket = Първа касова бележка
badge-premier-ticket-how = Сканирай касова бележка, за да попълниш разход.
badge-touriste = Пътешествие
badge-touriste-how = Добави разход във валута, различна от тази на проекта, например в Моите разходи.
badge-recurrent = Повтаряне
badge-recurrent-how = Създай повтарящ се разход.
badge-demenagement = Преместване
badge-demenagement-how = Импортирай проект от Tricount.
badge-archiviste = Архив
badge-archiviste-how = Експортирай проект като CSV или JSON.
badge-hors-ligne = Офлайн
badge-hors-ligne-how = Промени проект без връзка: промяната се изпраща веднага щом отново си онлайн.
badge-sur-mesure = По мярка
badge-sur-mesure-how = Създай собствена категория.
badge-cle-de-secours = Резервен ключ
badge-cle-de-secours-how = Запази ключа си за възстановяване: с него си връщаш проектите, ако забравиш паролата.
badge-code-verifie = Проверен код
badge-code-verifie-how = Потвърди кода за сигурност на приятел след смяна на ключа.
badge-cle-changee = Сменен ключ
badge-cle-changee-how = Смени първия ключ на проект.
badge-a-plusieurs = В компания
badge-a-plusieurs-how = Някой се присъединява към твой проект със собствен акаунт.
badge-premier-ami = Първо приятелство
badge-premier-ami-how = Добави някого за приятел.
badge-coordonnees-partagees = Споделени данни
badge-coordonnees-partagees-how = Сподели начин на плащане с приятелите си.
badge-premier-budget = Първи бюджет
badge-premier-budget-how = Задай бюджет в Моите разходи.
badge-budget-tenu = Спазен бюджет
badge-budget-tenu-how = Остани под всичките си бюджети цял месец в Моите разходи.
badges-shown = Показвана значка
badges-shown-none = Няма
badges-shown-hint = Видима за останалите членове на споделените ти проекти. По подразбиране няма.
badge-premiere-heure = От самото начало
badge-premiere-heure-how = Акаунтът е създаден преди 1 януари 2027 г.
badge-anniversaire = Годишнина
badge-anniversaire-how = Години в Counted: { $years }
badge-shown-note = Не казва нищо за надеждността на никого и не дава права в проекта.
members-title = Членове
members-hint = Докосни значка, за да видиш подробности.
members-add = Добави
members-share-link = Сподели линк
members-add-confirm = Добави { $count }
members-added = { $count ->
    [one] Член добавен
   *[other] { $count } члена добавени
}
members-add-friend = Приятел

# First project (docs/plans/onboarding-ux.md)
onboarding-question = Откъде да започнеш?
onboarding-share = Сподели с приятели
onboarding-track = Следи разходите си
personal-signedout-title = Твоите разходи, само за теб
personal-signedout-line = В безплатен, шифрован профил.
personal-signedout-login = Вече имам профил
me-sign-in-title = Влез отново
me-sign-in-line = За да отвориш разходите си на това устройство.
me-restart = Започни отначало
add-project-currency-fixed = Определя се при създаването.
add-project-next = Напред
add-project-people-title = Участници
add-project-me-placeholder = Твоето име
participants-with = С
participants-guest-name = Име
participants-from-friends = От моите приятели
project-invite-title = Покани участниците

santa-title-tag = Безплатен жребий за Таен Дядо Коледа, без имейл · Counted
santa-meta-description = Организирай Таен Дядо Коледа (Secret Santa) за 2 минути: безплатен жребий без акаунт и без имейл, двойки за избягване и линк за всеки.
santa-h1 = Организатор на Таен Дядо Коледа
santa-subtitle = Безплатен жребий с имена за 2 минути.
santa-chip-no-email = Без имейл
santa-chip-no-account = Без акаунт
santa-chip-nothing-stored = Нищо не се пази
santa-app-link = Приложението
santa-step-event = 1 · Събитието
santa-step-people = 2 · Участниците
santa-step-draw = 3 · Жребият
santa-event-name = Име
santa-event-name-placeholder = Семейна Коледа
santa-event-date = Дата
santa-event-budget = Бюджет
santa-event-budget-placeholder = 30 €
santa-rules = Насоки за всички
santa-optional = (по желание)
santa-rule-main = Ръчна изработка
santa-rule-occasion = Може и втора ръка
santa-rule-devine = Познай кой какво подари
santa-rule-emballage = Опаковка за многократна употреба
santa-rule-mot = Добави малка бележка
santa-rule-other = Нещо друго? (напр. тема: ретро)
santa-next = Напред
santa-back = Назад
santa-local-note = Нищо не напуска браузъра ти: жребият става на твоето устройство.
santa-organiser-in = И аз участвам
santa-organiser-name = Твоето име
santa-me = (аз)
santa-add-person = Добави име
santa-add = Добави
santa-remove = Премахни { $name }
santa-pairs = Двойки за избягване
santa-pairs-hint = Тези двама няма да се изтеглят взаимно.
santa-pair = { $a } и { $b }
santa-pair-add = Добави
santa-pair-remove = Премахни тази двойка
santa-min-people = Минимум { $count } души.
santa-problem-event = Дай име на събитието.
santa-problem-name = Липсва име.
santa-problem-few = Нужни са поне 4 души.
santa-problem-many = Най-много 50 души.
santa-problem-same = Двама души имат едно и също име.
santa-problem-no-draw = Жребият е невъзможен: премахни една двойка за избягване.
santa-kind = Какъв жребий?
santa-kind-secret = Таен
santa-kind-revealed = Всичко открито
santa-per-person = Всеки прави подарък на
santa-one-person = 1 човек
santa-two-people = 2 души
santa-summary = { $count } души
santa-draw = Изтегли имената
santa-drawn = Имената са изтеглени
santa-drawn-text = Жребият е готов, вече можеш да изпратиш на всеки неговия линк.
santa-see-mine = Виж моя
santa-share = Сподели
santa-copy = Копирай линка на { $name }
santa-sent = Изпратено
santa-copied = Линкът е копиран.
santa-links-note = Линковете остават в този браузър. Върни се на тази страница, за да ги изпратиш отново.
santa-redraw = Изтегли отново
santa-redraw-warning = Вече изпратените линкове ще показват стария жребий. Докосни отново, за да потвърдиш.
santa-new = Нов жребий
santa-share-message = { $name }, ето твоя линк за Тайния Дядо Коледа „{ $event }“. Ако не се отваря, отвори го в браузъра си.
santa-you-give = { $name }, ти правиш подарък на
santa-and = { $a } и { $b }
santa-keep-secret = Пази тайната! Този линк е твой, не го препращай.
santa-all-pairs = Кой на кого подарява
santa-cta-title = Делите сметката за вечерята?
santa-cta-text = Counted води сметките.
santa-cta = Разгледай
santa-organise-mine = Организирай свой жребий
santa-bad-link = Този линк е непълен. Поискай го отново от организатора.
santa-how = Как работи
santa-how-1-title = Добави имената
santa-how-1 = И двойките за избягване, ако трябва. Минимум 4 души.
santa-how-2-title = Изтегли
santa-how-2 = Таен или всичко открито. Всеки зарадва 1 или 2 души.
santa-how-3-title = Изпрати линковете
santa-how-3 = По WhatsApp, SMS или както искаш. Всеки вижда само своя.
santa-faq = Въпроси
santa-faq-email-q = Трябва ли ми имейл адрес?
santa-faq-email-a = Не. Сам изпращаш линковете през приложение за съобщения по твой избор.
santa-faq-organiser-q = Може ли организаторът да участва?
santa-faq-organiser-a = Да. Екранът му показва само неговия резултат.
santa-faq-seen-q = Какво виждате от нашия жребий?
santa-faq-seen-a = Нищо. Жребият става в браузъра ти и всеки резултат пътува в линка, който сървърът ни никога не получава.
santa-faq-lost-q = Ами ако загубя линковете?
santa-faq-lost-a = Те остават 30 дни в браузъра, в който е направен жребият. Иначе изтегли отново.
santa-pair-start = Двойка за избягване
santa-you = (ти)
santa-intro = Жребият за размяната на подаръци, за 2 минути. Всеки получава свой линк и разбира на кого прави подарък.
santa-tick-free = Безплатно, без акаунт, без имейл адрес
santa-tick-pairs = Двойки за избягване: една двойка никога не се изтегля взаимно
santa-tick-private = Жребият става в браузъра ти: ние не виждаме нищо
santa-banner-title = Коледната вечеря е на общи разноски?
santa-banner-text = Counted разделя сметките между приятели. Шифровано, безплатно.
santa-banner-cta = Открий Counted
santa-nav-features = Функции
santa-nav-guides = Ръководства
santa-nav-help = Помощ
santa-open-app = Отвори приложението
santa-copied-mark = Копирано
santa-copy-short = Копирай
widget-pick = Избери проект
widget-pick-action = Избери
widget-gone = Проектът липсва
widget-new-month = Нов месец
widget-open = Отвори
widget-sheet-title = Приспособление
widget-hide-amounts = Скрий сумите
widget-amounts-hidden = Сумите са скрити
widget-you = Ти
widget-pays-next = плаща
widget-more =
    { $count ->
        [one] +{ $count } друг
       *[other] +{ $count } други
    }
widget-owes-you = { $name } ти дължи
widget-you-owe = Дължиш на { $name }
widget-list-empty = Няма проекти
widget-label-balance = Баланс на проект
widget-label-list = Моите проекти
app-fault-title = Counted спря да отговаря
app-fault-reload = Презареди
boot-old-title = Този браузър е твърде стар за Counted
boot-old-continue = Продължи въпреки това
engine-old-title = Обнови Android System WebView, за да използваш Counted
error-certificate = Не може да се установи защитена връзка. Провери датата и часа на телефона или опитай друга мрежа.
undo = Отмени
category-group-with = Групирай с…
category-group-title = Групирай „{ $name }“
category-group-confirm = Групирай
category-group-joined = „{ $name }“ се брои към „{ $parent }“
category-group-count =
    { $count ->
        [one] { $count } категория
       *[other] { $count } категории
    }
category-group-head = основна
category-group-about = За групирането
category-group-about-body = Категориите се групират само в статистиката. Проектите запазват имената си.
category-group-separate = Отдели
category-group-separate-name = Отдели „{ $name }“
category-group-separate-all = Отдели всички
category-group-separated = „{ $name }“ е отделена
category-group-separated-all =
    { $count ->
        [one] { $count } отделена категория
       *[other] { $count } отделени категории
    }
category-group-counted = брои се към „{ $name }“
category-group-counted-title = Във Всички проекти се брои към
category-group-only-you = Виждаш го само ти
charts-own-projects =
    { $count ->
        [one] { $count } проект
       *[other] { $count } проекта
    }
bulk-select = Избери
bulk-selected =
    { $count ->
        [one] { $count } избран
       *[other] { $count } избрани
    }
bulk-all = Всички
bulk-none = Никои
bulk-category-title = Категория · { $count }
bulk-category-done =
    { $count ->
        [one] { $count } разход · { $category }
       *[other] { $count } разхода · { $category }
    }
