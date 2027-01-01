# Українська. Повна, за винятком юридичних текстів (legal-, terms-, privacy-), які існують лише
# англійською та французькою і для кожного повідомлення окремо повертаються до en.ftl.

### Common

loading = Завантаження…
cancel = Скасувати
discard-title = Відкинути зміни?
discard-message = Введене буде втрачено.
discard = Відкинути
confirm = Підтвердити
retry = Спробувати ще раз
delete = Видалити
back = Назад
language = Мова
theme = Тема
theme-light = Світла
theme-dark = Темна
theme-system = Системна
theme-hint-device = Зберігається лише на цьому пристрої.
theme-hint-system = Відповідає вигляду цього пристрою.

### Navigation

nav-main = Головна навігація
nav-projects = Проєкти
nav-charts = Статистика
nav-settings = Налаштування
nav-personal = Особисте
nav-friends-requests = { $count ->
    [one] { $count } запит
    [few] { $count } запити
    [many] { $count } запитів
   *[other] { $count } запиту
}
nav-friends-codes = { $count ->
    [one] { $count } код для перевірки
    [few] { $count } коди для перевірки
    [many] { $count } кодів для перевірки
   *[other] { $count } коду для перевірки
}
settings-waiting = потрібно завершити
dock-notice-title = Нижня панель змінюється
dock-notice-personal = Вкладка Особисте
dock-notice-friends = Вкладка Друзі
dock-notice-charts = Угорі сторінки Проєкти та кожного проєкту
dock-notice-settings = Угорі праворуч на сторінці Проєкти

### Connectivity

offline-banner = Офлайн
offline-pending =
    { $count ->
        [one] { $count } в очікуванні
        [few] { $count } в очікуванні
        [many] { $count } в очікуванні
       *[other] { $count } в очікуванні
    }

sync-conflict-edit = Конфлікт: не вдалося змінити «{ $name }» (елемент видалено). Пропущено.
sync-conflict-other = Конфлікт: операція з «{ $name }» не вдалася (елемент видалено). Пропущено.
sync-error = Помилка синхронізації: { $reason }
sync-held = Зміну «{ $name }» не вдалося надіслати. Вона залишається на цьому пристрої.
sync-held-unnamed = Одну зміну не вдалося надіслати. Вона залишається на цьому пристрої.
sync-storage-full = Сховище цього пристрою заповнене: синхронізацію зупинено. Твої зміни залишаються тут і будуть надіслані пізніше.
queue-not-saved = Цю зміну не вдалося зберегти на цьому пристрої. Нічого не змінено.
unsent-title = Ненадіслані зміни
unsent-row-hint = Ці зміни поки що не можна надіслати з цього пристрою. Вони залишаються тут, доки їх не вдасться надіслати або доки ти їх не відкинеш.
unsent-body = Торкнися зміни, щоб відкинути її.
unsent-body-choice = Торкнися зміни, щоб переглянути або відкинути її.
unsent-unnamed = Зміна без назви
unsent-discard-title = Відкинути цю зміну?
unsent-discard-message = Її буде видалено з цього пристрою, і вона ніколи не буде надіслана.
unsent-discard-failed = Цю зміну не вдалося відкинути: сховище цього пристрою заповнене.
choice-toast = Твою зміну «{ $name }» не вдалося надіслати: вона чекає на твій вибір.
choice-toast-unnamed = Одну зміну не вдалося надіслати: вона чекає на твій вибір.
choice-badge = Чекає вибору
choice-unsent-waiting = Чекає на твій вибір
choice-unsent-discard-only = Можна лише відкинути
choice-kind-edit = Зміна витрати
choice-kind-delete = Видалення витрати
choice-kind-add = Нова витрата
choice-kind-project = Зміна проєкту
choice-conflict-title = Що ти хочеш залишити?
choice-conflict-body = Те саме змінили в проєкті ще до того, як твою зміну вдалося надіслати. Для кожної частини вибери, що залишаєш. Доти твоя зміна залишається на цьому пристрої.
choice-part-money = Сума й розподіл
choice-part-project = Назва й опис
choice-part-newer = Цю частину тут не можна показати. Онови застосунок, щоб вибрати.
choice-theirs = Зараз у проєкті
choice-theirs-by = Автор зміни: { $name }
choice-mine = Твоя зміна
choice-keep-mine = Залишити мою
choice-keep-theirs = Залишити те, що в проєкті
choice-keep-theirs-hint = Твою зміну в цій частині буде відкинуто.
choice-pick-each = Для кожної частини вибери, що залишаєш.
choice-apply = Застосувати мій вибір
choice-discard-mine = Відкинути мою зміну
choice-changed-again = Цю витрату знову змінили в проєкті після твого вибору. Вибери ще раз.
choice-gone-title = Цю витрату видалено
choice-gone-body = Її видалили ще до того, як твою зміну вдалося надіслати, і вона залишиться видаленою. Якщо вона тобі ще потрібна, скопіюй введені дані або додай нову витрату.
choice-gone-new-title = Не вдалося додати цю витрату
choice-gone-new-body = Проєкт видалено, або ти більше не входиш до нього. Якщо витрата тобі ще потрібна, скопіюй введені дані.
choice-gone-project-title = Цей проєкт видалено
choice-gone-project-body = Його видалили ще до того, як твою зміну вдалося надіслати, і він залишиться видаленим. Ось проєкт, яким його бачив цей пристрій, із твоєю зміною.
choice-entered = Введені дані
choice-copy-all = Копіювати все
choice-copy-value = Копіювати це значення
choice-discard = Відкинути цю зміну
choice-remove-title = Цю витрату змінено
choice-remove-body = Її змінили в проєкті ще до того, як твоє видалення вдалося надіслати. Ось витрата, якою вона є зараз.
choice-remove-keep = Залишити витрату
choice-remove-anyway = Усе одно видалити
choice-remove-confirm-title = Видалити цю витрату?
choice-remove-confirm-body = Це видалення чекає на твоє підтвердження. Ось витрата, якою вона є зараз.
choice-move-body = Її змінили в проєкті ще до того, як твоє переміщення вдалося надіслати. Нічого не переміщено. Ось витрата, якою вона є зараз. Якщо ти все одно її перемістиш, цю зміну буде втрачено.
choice-move-cancel = Скасувати переміщення
choice-move-anyway = Усе одно перемістити
choice-moved-body = Її скопіювали до «{ $project }», а потім змінили тут, перш ніж вдалося прибрати її з цього проєкту. Поки що вона є в обох проєктах. Ось витрата цього проєкту, якою вона є зараз. Якщо ти все одно її перемістиш, цю зміну буде втрачено.
choice-part-status = Статус
choice-on-device = На цьому пристрої
choice-on-device-body = Ця зміна чекає на твоє підтвердження. Для кожної частини вибери, що залишаєш. Доти твоя зміна залишається на цьому пристрої.
choice-unreadable-expense = Цю витрату зараз неможливо перевірити. Спробуй ще раз, коли будеш у мережі.
choice-unreadable-project = Цей проєкт зараз неможливо перевірити. Спробуй ще раз, коли будеш у мережі.
choice-nothing-left = Уже не було чого відкидати: цю зміну вже надіслано або відкинуто.

### Errors

error-network = Не вдається з’єднатися із сервером. Перевір з’єднання з інтернетом.
error-rate-limited = Сервер перевантажений. Спробуй ще раз за мить.
error-generic = Щось пішло не так. Спробуй ще раз.

error-invalid-email = Ця електронна адреса недійсна.
error-invalid-password = Цей пароль недійсний.
error-password-too-short = Пароль має містити щонайменше 12 символів.
error-client-outdated = Ця версія застосунку застаріла. Онови її, щоб увійти.
error-invalid-link = Це посилання недійсне.
error-batch-too-large = Забагато елементів за раз.
error-payers-required = Вибери принаймні одного платника.
error-debtors-required = Вибери принаймні одну особу, яка винна.
error-duplicate-participant = Учасник двічі з’являється з одного боку.
error-participant-not-in-project = Цей учасник не належить до цього проєкту.
error-too-many-participants = Забагато учасників для однієї витрати.
error-invalid-credentials = Неправильна електронна адреса або пароль.
error-unauthenticated = Увійди, щоб зробити це.
error-email-not-verified = Твою електронну адресу ще не підтверджено.
error-project-not-found = Цього проєкту більше не існує.
error-expense-not-found = Цієї витрати більше не існує.
error-storage-full = Сховище заповнене: ключ цього проєкту не вдалося зберегти на цьому пристрої. Збережи посилання для спільного доступу.
error-user-not-found = Цього учасника більше не існує.
error-tricount-not-found = Tricount не знайдено, або його API повернув помилку.
error-too-many-members = Цей проєкт досяг ліміту учасників.
error-identity-taken = Інший обліковий запис уже закріпив за собою цього учасника.
error-claim-proof-invalid = На цьому пристрої немає ключа проєкту, тому він не може закріпити учасника. Відкрий посилання для спільного доступу ще раз.
error-user-has-payments = У цього учасника є витрати в проєкті, тому його не можна видалити.
error-resend-cooldown = Зачекай 60 секунд, перш ніж запитувати новий лист.
error-self-friend-request = Не можна додати себе в друзі.
error-not-a-friend = Запрошувати можна лише людей зі списку друзів.
error-friend-has-no-key = Цей друг ще не відкривав останню версію застосунку. Попроси його один раз увійти, а потім спробуй ще раз.
error-friend-request-not-found = Цього запиту в друзі більше не існує.
error-invitation-not-found = Цього запрошення більше не існує.
error-too-many-friend-requests = Наразі забагато запитів у друзі. Спробуй завтра.
error-too-many-invitations = Забагато запрошень в очікуванні.
error-invalid-kdf-salt = Налаштування шифрування недійсні. Онови застосунок і спробуй ще раз.
error-mixed-project-batch = Ці учасники не всі в одному проєкті.
error-invalid-payload = Ця версія застосунку надіслала дані, які сервер не приймає. Онови її і спробуй ще раз.
error-invalid-public-key = Твій ключ шифрування недійсний. Онови застосунок і спробуй ще раз.
error-display-name-stale = Твоє ім’я змінено на іншому пристрої. Спробуй ще раз.
error-payment-methods-stale = Твої платіжні дані змінено на іншому пристрої. Перезавантаж і спробуй ще раз.

### Auth

field-email = Електронна пошта
field-email-placeholder = ти@приклад.ua
field-password = Пароль
field-name = Ім’я
field-name-placeholder = Олена Шевченко

login-title = Увійти
login-submit = Увійти
login-submitting = Вхід…
login-password-placeholder = Твій пароль
login-no-account = Ще немає облікового запису?
login-unverified = Твою електронну адресу ще не підтверджено. Перевір скриньку або надішли посилання ще раз.
login-maybe-unverified = Новий акаунт? Спершу підтверди адресу посиланням, яке ми тобі надіслали, або надішли його ще раз.
login-resend = Надіслати посилання для підтвердження ще раз
login-resending = Надсилання…
login-resend-sent = Лист надіслано - перевір скриньку.

register-submit = Створити обліковий запис
register-submitting = Створення…
register-have-account = Уже є обліковий запис?
register-password-placeholder = Щонайменше 12 символів
register-password-warning = Запиши свій пароль: ми ніколи його не бачимо й не можемо його тобі повернути.
register-check-email-title = Перевір пошту
register-email-sent = Лист надіслано
register-email-sent-hint = Натисни посилання в листі, щоб активувати обліковий запис.
register-not-received-prefix = Не отримав? Перевір папку зі спамом або
register-sign-in-link = увійди
register-not-received-suffix = щоб надіслати посилання ще раз.
register-terms-prefix = Створюючи обліковий запис, ти приймаєш наші
register-terms-link = умови використання
register-terms-and = та нашу
register-privacy-link = політику конфіденційності
register-invited-title = На тебе чекає запит на спільний доступ
register-invited-body = Створи обліковий запис з адресою, на яку прийшло запрошення: запит з’явиться там.
register-email-from-link = Заповнено з посилання: перевір, що це твоя адреса.
register-perks-title = З обліковим записом
register-perk-friends = Друзі додають тебе за твоєю адресою
register-perk-payment = Ділись платіжними реквізитами одним дотиком
register-continue-without = Продовжити без облікового запису
register-continue-without-hint = Запит чекає 30 днів: створи обліковий запис з цією адресою, коли захочеш.

settings-title = Налаштування
settings-preferences = Уподобання
settings-preferences-local = Збережено на цьому пристрої.
settings-preferences-synced = Синхронізовано з твоїм обліковим записом, зашифровано.
settings-anonymous-title = Ти не ввійшов
settings-upsell-title = Твої проєкти на кожному пристрої
settings-upsell-free = Безкоштовно

account-logout = Вийти
account-logging-out = Вихід…
account-delete-title = Видалити мій обліковий запис
account-delete-confirm-title = Видалити обліковий запис
account-delete-confirm-message = Твій обліковий запис, сеанси та список проєктів буде видалено назавжди. Без пароля зашифровані дані спільного проєкту стануть для тебе нечитабельними - це неможливо скасувати.
erase-device-title = Очистити цей пристрій?
erase-device-body = Проєкти, їхні ключі та кеш на цьому пристрої буде видалено, після чого сеанс завершиться. Твої проєкти залишаються у твоєму обліковому записі: увійди знову, щоб їх повернути.
erase-device-checking = Перевіряю, чи твої проєкти є у твоєму обліковому записі…
erase-device-pending = Зміни, що чекають на надсилання: { $count }. Підключися до інтернету й спробуй ще раз.
erase-device-pending-unsent = Зміни, які не можна надіслати: { $count }. Відкинь їх у розділі «Ненадіслані зміни» й спробуй ще раз.
erase-device-unreachable = Не вдалося перевірити, чи твої проєкти є у твоєму обліковому записі. Перевір з'єднання й спробуй ще раз.
erase-device-at-risk = Цих проєктів немає у твоєму обліковому записі, і їх буде втрачено. Щоб їх зберегти, скасуй і спершу скопіюй їхні посилання:
erase-device-unconfirmed = Проєкт, створений на цьому пристрої, не підтверджено сервером. Якщо він існує, ключ від нього є лише на цьому пристрої, і після очищення його буде втрачено назавжди.
erase-device-unconfirmed-other-account = Його створено в іншому обліковому записі: щоб зберегти його, спершу увійди в цей обліковий запис.
erase-device-unfinished = Захист не завершено: після очищення цей пристрій більше не зможе його завершити.
erase-device-confirm = Очистити й вийти
erase-device-confirm-anyway = Усе одно очистити
erase-device-erasing = Очищення…

settings-payment-methods = Платіжні реквізити
payment-method-kind = Спосіб
payment-method-kind-other = Інший
payment-method-label = Назва
payment-method-label-placeholder = Основний рахунок
payment-method-value = Реквізити
payment-method-value-placeholder = IBAN, номер телефону, ім’я користувача…
payment-method-add = Додати
payment-method-deleted = Спосіб оплати видалено.
payment-method-value-required = Заповни реквізити кожного способу оплати або видали його.
payment-method-label-required = Дай назву своєму власному способу.
payment-method-too-long = Це задовго - скороти.
payment-method-invalid-characters = Прибери розриви рядків або невидимі символи.
payment-method-limit = Можна зберегти до { $max } способів оплати.
payment-methods-saved = Платіжні реквізити збережено.
payment-methods-offline = Щоб зберегти платіжні реквізити, потрібне з’єднання з інтернетом.
payment-methods-stale = Твої платіжні реквізити було змінено на іншому пристрої. Їх перезавантажено - спробуй ще раз.
payment-methods-key-missing = Увійди ще раз, щоб керувати платіжними реквізитами.
payment-method-copy = Копіювати { $name }
payment-method-copied = Скопійовано.
payment-method-copy-failed = Не вдалося скопіювати - виділи текст і скопіюй його вручну.

verify-email-checking = Підтвердження електронної адреси…
verify-email-welcome = Адресу підтверджено - ласкаво просимо до Counted!
verify-email-request-waiting = Адресу підтверджено. На тебе чекає запит на спільний доступ.
verify-email-back-to-login = Назад до входу
verify-email-intro = Введи свій пароль, щоб підтвердити, що ця адреса твоя.
verify-email-submit = Підтвердити мою адресу
verify-email-link-damaged = Це посилання виглядає неповним. Відкрий його знову з листа або скопіюй його повністю у браузер.
verify-email-link-dead = Це посилання більше не працює. Можливо, воно застаріло (посилання діють 24 години) або його замінила новіша реєстрація. Відкрий найновіший лист або отримай нове посилання нижче.
verify-email-new-link = Отримати нове посилання

### Project status

project-archive = Архівувати
project-sheet-invite = Запросити
project-sheet-recurring = Регулярні
project-sheet-edit = Змінити проєкт
project-sheet-close = Закрити проєкт
project-sheet-archive = Архівувати проєкт
project-sheet-reopen = Відкрити проєкт знову
project-sheet-unarchive = Розархівувати проєкт
project-sheet-leave = Вийти з проєкту

### Dates

date-long = { $day } { $month } { $year }

month-1 = січня
month-2 = лютого
month-3 = березня
month-4 = квітня
month-5 = травня
month-6 = червня
month-7 = липня
month-8 = серпня
month-9 = вересня
month-10 = жовтня
month-11 = листопада
month-12 = грудня

month-short-1 = січ
month-short-2 = лют
month-short-3 = бер
month-short-4 = кві
month-short-5 = тра
month-short-6 = чер
month-short-7 = лип
month-short-8 = сер
month-short-9 = вер
month-short-10 = жов
month-short-11 = лис
month-short-12 = гру

### Actions

add = Додати
create = Створити
creating = Створення…
edit = Змінити
duplicate = Дублювати
leave = Вийти
close = Закрити
paste = Вставити
join = Приєднатися
import = Імпортувати
importing = Імпортування…
field-description = Опис
field-date = Дата
date-today = Сьогодні
date-yesterday = Вчора
field-optional = Необов’язково

### Projects

projects-filter-active = Активні
projects-filter-all = Усі
projects-count-label = Проєкти
projects-empty = Немає проєктів
projects-offline-banner = Дані офлайн - під’єднайся, щоб оновити.
demo-banner = Демонстраційний проєкт - лише для читання.
demo-start-own = Створити власний проєкт
demo-badge = Демо
demo-bar = Твої зміни зникнуть, коли ти закриєш цю вкладку.
demo-leave = Почати по-справжньому
demo-preparing = Готуємо твою демоверсію…
demo-failed = Не вдалося підготувати демоверсію.
demo-sign-in-blocked = У демоверсії вхід вимкнено. Вийди з неї, щоб увійти або створити обліковий запис; твої власні проєкти не змінено.
projects-no-local-data = Немає локальних даних
projects-no-local-data-hint = Увійди, щоб уперше завантажити свої проєкти.
projects-add = Додати проєкт
projects-create = Створити проєкт
projects-personal-expense = Особиста витрата
personal-expense-banner = Додано до Моїх витрат
personal-create-signup = Створити обліковий запис
personal-default-name = Мої витрати
personal-start-line = Зашифровані на твоїх пристроях.
personal-start-action = Створити Мої витрати
my-spending-prev-month = Попередній місяць
my-spending-next-month = Наступний місяць
my-spending-spent = Ти витратив
my-spending-groups = Групи
my-spending-income = Доходи
my-spending-balance = Баланс місяця
my-spending-unconverted = Частки в іншій валюті не враховуються, доки курс невідомий.
my-spending-empty = Цього місяця нічого
my-spending-empty-hint = Додай витрату кнопкою +. Твої частки в групах з’являтимуться тут автоматично.
my-spending-share-of = з { $amount }
my-spending-uncounted = не враховано
payer-you = ти
expense-received-by = отримав(ла)
counted-switch = Враховувати в Мої витрати
counted-switch-on = Увімкнено: твоя частка додається до Мої витрати
counted-switch-off = Вимкнено: твоя частка не показується в Мої витрати
counted-groups = Враховані групи
counted-groups-intro = Твоя частка в цих групах додається до Мої витрати і до бюджетів.
counted-groups-converted = { $from }, переведено в { $to }
counted-groups-encrypted = Цей вибір зашифровано твоїм обліковим записом, і він супроводжує тебе на твоїх пристроях.
counted-groups-empty = На цьому пристрої ще немає груп.
counted-save-failed = Не вдалося зберегти цей вибір. Спробуй ще раз.
budget-left = Залишилось { $amount }
budget-over = Перевищено на { $amount }
budget-empty = Немає бюджету
budget-define = Встановити бюджет
budget-sheet-title = Бюджет
budget-average = Сер. за останні 3 місяці: { $amount }
budget-month = Бюджет на місяць
budget-per-day = близько { $amount } на день
budget-month-start = Місяць починається з
off-budget = Поза бюджетом
off-budget-undo = Повернути в бюджет
budget-rollover = Переносити залишок на наступний місяць
carry-spent = { $amount } враховано
month-day = { $day } { $month }
budget-upcoming = Попереду
budget-by-category = За категоріями
budget-ceilings =
    { $count ->
        [0] Без лімітів
        [one] { $count } ліміт
        [few] { $count } ліміти
        [many] { $count } лімітів
       *[other] { $count } ліміту
    }
my-spending-groups-read = Враховано груп: { $read } з { $total }
budget-for = Бюджет { $category }
budget-alert = Попередити мене на 80 %
budget-alert-hint = Обчислюється на цьому пристрої
budget-invalid = Неправильна сума для { $category }.
budget-offline = Бюджети зберігаються лише онлайн. Підключись та спробуй ще раз.
budget-alert-near = { $category }: { $percent } % бюджету місяця
budget-alert-over = { $category }: бюджет місяця перевищено
budget-total-near = { $percent } % бюджету місяця
budget-total-over = Бюджет місяця перевищено
my-spending-search-summary =
    { $count ->
        [one] { $count } результат
        [few] { $count } результати
        [many] { $count } результатів
       *[other] { $count } результату
    } · { $total } · особисті та групи, усі місяці
projects-join = Приєднатися до проєкту
projects-import-tricount = Імпортувати з Tricount
project-actions = Дії з проєктом

status-ongoing = Триває
status-closed = Закрито
status-archived = В архіві

nav-help = Довідка
nav-privacy = Політика конфіденційності
nav-terms = Умови використання
nav-legal = Юридична інформація

leave-project-title = Вийти з проєкту?
leave-project-message = Ти втратиш доступ із цього пристрою. Якщо не залишиться жодного учасника, проєкт і всі його витрати буде видалено назавжди.
leave-project-unsent = Зміни, що чекають на надсилання: { $count }. Вихід із проєкту видаляє їх із цього пристрою.

add-project-title = Новий проєкт
add-project-name-label = Назва проєкту
add-project-name-placeholder = Моя подорож, Квартира 2024…
add-project-participants = Учасники
add-project-offline = Офлайн не можна створити проєкт. Під’єднайся і спробуй ще раз.
add-project-name-required = Проєкту потрібна назва.
add-project-recovered = Проєкт «{ $name }», створений раніше, щойно відновлено. Перевір його, перш ніж створювати інший.
project-still-confirming = Щойно створений проєкт ще підтверджується. Спробуй ще раз за дві хвилини.

join-link-label = Посилання для спільного доступу
join-link-hint = Посилання містить ключ розшифрування - скопіюй його повністю.
join-invalid-link = Це посилання недійсне. Встав повне посилання, включно з частиною після #.
join-wrong-project = Це посилання від іншого проєкту.

import-tricount-link-label = Посилання або ключ Tricount
import-tricount-key-required = Введи посилання або ключ Tricount.
import-tricount-unimportable = Нічого не імпортовано: цей Tricount має учасників з обліковим записом Tricount або суми, що не сходяться (зачеплені записи: { $count }).
projects-import = Імпортувати проєкт
import-from-tricount = З Tricount
import-from-file = З файлу .json
import-paste = Вставити з буфера обміну
import-privacy = Читається на цьому пристрої. Кожна витрата шифрується перед надсиланням: сервер не може її прочитати.
import-no-file = Ще немає файлу?
import-copy-prompt = Скопіювати промпт для ШІ-асистента
import-guide = Довідник формату (англійською)
import-assistant-hint = Встав промпт у розмову, а потім свої витрати. Асистент читає все: заміни імена ініціалами, якщо хочеш.
import-prompt-copied = Промпт скопійовано
import-check-title = Перевірити імпорт
import-new-project = { $currency } · новий проєкт
import-export-copy = { $currency } · копія експорту з Counted
import-participants = { $count ->
    [one] { $count } учасник
    [few] { $count } учасники
    [many] { $count } учасників
   *[other] { $count } учасника
}
import-balances = Баланси після імпорту · { $count ->
    [one] { $count } учасник
    [few] { $count } учасники
    [many] { $count } учасників
   *[other] { $count } учасника
}
import-see-all = Показати решту ({ $count })
import-count-expense = { $count ->
    [one] { $count } витрата
    [few] { $count } витрати
    [many] { $count } витрат
   *[other] { $count } витрати
}
import-count-transfer = { $count ->
    [one] { $count } переказ
    [few] { $count } перекази
    [many] { $count } переказів
   *[other] { $count } переказу
}
import-count-gain = { $count ->
    [one] { $count } надходження
    [few] { $count } надходження
    [many] { $count } надходжень
   *[other] { $count } надходження
}
import-no-entries = Немає витрат
import-period = Від { $from } до { $to }
import-converted = Конвертовано з { $currencies }
import-inferred-categories = { $count ->
    [one] { $count } витрата отримає категорію за своєю назвою.
    [few] { $count } витрати отримають категорію за своєю назвою.
    [many] { $count } витрат отримають категорію за своєю назвою.
   *[other] { $count } витрати отримають категорію за своєю назвою.
}
import-cents-adjusted = { $count ->
    [one] { $count } розподіл скориговано на один цент.
    [few] { $count } розподіли скориговано на один цент.
    [many] { $count } розподілів скориговано на один цент.
   *[other] { $count } розподілу скориговано на один цент.
}
import-legacy-negatives = { $count ->
    [one] { $count } запис зберігає від’ємну суму, як її записала старіша версія Counted.
    [few] { $count } записи зберігають від’ємну суму, як їх записала старіша версія Counted.
    [many] { $count } записів зберігають від’ємну суму, як їх записала старіша версія Counted.
   *[other] { $count } запису зберігають від’ємну суму, як їх записала старіша версія Counted.
}
import-export-lost = Не переноситься: регулярні витрати (уже створені зберігаються), власні або перейменовані категорії, емодзі та бюджети, хто якого учасника обрав собі, хто додав кожну витрату. Сервер не може прочитати копію, лише здогадатися, що вона повторює наявний проєкт.
import-removed-unknown = Цей експорт зі старішої версії: вилучені учасники повертаються як учасники.
import-compare = Порівняй зі своїми підрахунками. Counted перевіряє, що кожна витрата сходиться, але не може знати, чи якусь суму прочитано неправильно.
import-clear-clipboard = Очистити буфер обміну після імпорту
import-clear-clipboard-hint = Очищується лише скопійований елемент, а не історія клавіатури.
import-clipboard-not-cleared = Не вдалося очистити буфер обміну.
import-confirm = Імпортувати проєкт
import-confirm-empty = Створити проєкт
import-sending-title = Імпортування
import-sent-count = Надіслано записів: { $sent } / { $total }
import-sending-hint = Витрати шифруються на цьому пристрої перед надсиланням. Тримай Counted відкритим до кінця.
import-failed-title = Імпорт не вдався
import-failed-count = { $count ->
    [one] { $count } проблема.
    [few] { $count } проблеми.
    [many] { $count } проблем.
   *[other] { $count } проблеми.
} Нічого не створено. Виправ і спробуй ще раз.
import-entry = Запис { $number }
import-entry-named = Запис { $number } «{ $name }»
import-field-line = { $field }: { $message }
import-more-problems = і ще { $count }
import-copy-problems = Скопіювати проблеми
import-copy-problems-hint = Якщо файл написав ШІ-асистент, встав їх у ту саму розмову: він знатиме, як його виправити. Інакше надішли їх тому, хто дав тобі файл.
import-problems-copied = Проблеми скопійовано
import-pick-again = Вибрати інший файл
import-paste-again = Вставити ще раз
import-pick-file = Вибрати файл
import-field-project = Проєкт
import-field-participants = Учасники
import-field-name = Назва
import-field-date = Дата
import-field-amount = Сума
import-field-paid-by = Заплатив(ла)
import-field-split = Для кого
import-field-type = Тип
import-field-currency = Валюта
import-field-rate = Курс
import-field-category = Категорія
import-field-description = Нотатка
import-problem-unknown-field = невідоме поле «{ $key }»
import-problem-unknown-field-unnamed = назва поля не входить до формату
import-problem-missing-field = бракує поля «{ $key }»
import-problem-null-field = «{ $key }» має значення null
import-problem-duplicate-key = «{ $key }» записано двічі в одному об’єкті
import-problem-wrong-shape = це значення має неправильний тип
import-problem-shape-paid-by = має бути ім’ям або об’єктом з іменами та сумами
import-problem-shape-split = має бути списком імен, {"{"}"amounts": ...{"}"} або {"{"}"parts": ...{"}"}
import-problem-not-a-participant = «{ $name }» не є учасником
import-problem-appears-twice = «{ $name }» трапляється двічі
import-problem-twins = «{ $first }» і «{ $second }» можна сплутати
import-problem-hidden = містить невидимий символ ({ $char })
import-problem-too-many-marks = забагато діакритичних знаків на одній літері
import-problem-empty = порожнє
import-problem-too-long = довше за { $max } символів
import-problem-not-positive = має бути додатним числом
import-problem-amount-out-of-range = сума поза допустимими межами
import-problem-too-many-decimals = більше двох знаків після коми
import-problem-bad-date = «{ $value }» має бути у форматі РРРР-ММ-ДД
import-problem-date-out-of-range = { $value } поза допустимими межами
import-problem-sum-mismatch = загальна сума ({ $total }) не збігається із сумою ({ $expected })
import-problem-bad-parts = частки мають бути додатними числами
import-problem-transfer-needs-split = для переказу потрібне «split»
import-problem-sends-and-receives = «{ $name }» і надсилає, і отримує цей переказ
import-problem-currency-needs-rate = для «currency» потрібне «rate»
import-problem-same-currency = «{ $code }» - валюта проєкту
import-problem-unknown-currency = невідома валюта «{ $code }»
import-problem-bad-rate = курс має бути додатним числом
import-problem-converted-out-of-range = конвертована сума поза допустимими межами
import-problem-conversion-mismatch = сума не збігається з початковою сумою, помноженою на курс
import-problem-unknown-category = невідома категорія «{ $id }»
import-problem-unknown-type = невідомий тип «{ $value }»
import-problem-too-many-entries = забагато записів: { $count }, щонайбільше 5000
import-problem-too-many-people = осіб: { $count }, щонайбільше 100
import-problem-no-people = немає учасників
import-problem-file-total = загальна сума записів перевищує 10 000 000 000 000
import-problem-row-unreadable = не вдалося прочитати в експорті: експортуй проєкт ще раз із пристрою, на якому він відкривається
import-refused-too-large = Файл або скопійований текст більший за 5 МБ. Розділи його на два проєкти.
import-refused-not-text = Це не текст. Збережи його ще раз як файл .json.
import-refused-no-code = У буфері обміну немає коду імпорту. Скопіюй усю відповідь асистента, а потім торкнись «Вставити ще раз».
import-refused-prompt = У буфері обміну промпт, а не відповідь асистента. Встав промпт у розмову зі своїм асистентом, додай свої витрати, потім скопіюй усю його відповідь і торкнись «Вставити ще раз».
import-refused-problem-list = У буфері обміну список проблем. Встав його в розмову з асистентом, потім скопіюй його виправлену відповідь.
import-refused-tricount = У буфері обміну посилання на Tricount. Натомість скористайся «З Tricount».
import-refused-cut-off = Відповідь, схоже, обірвана. Попроси в асистента файл .json замість тексту.
import-refused-malformed = Текст має помилку в рядку { $line }, стовпці { $column }. Часто бракує коми або лапки. Попроси асистента надіслати файл ще раз.
import-refused-too-complex = Текст має забагато рівнів вкладення або задовгий у рядку { $line }, стовпці { $column }.
import-refused-not-counted = Це не файл імпорту Counted.
import-refused-newer-version = Цей файл із новішої версії: онови Counted.
import-refused-unreadable = Не вдалося прочитати файл. Збережи його ще раз як файл .json.
import-clipboard-empty = У буфері обміну немає тексту. Скопіюй відповідь ще раз. Пароль, скопійований із менеджера паролів, ніколи не читається.
import-clipboard-denied = Counted не зміг прочитати буфер обміну. Дозволь вставлення, коли з’явиться запит, або вибери файл.
import-clipboard-denied-ios = Counted не зміг прочитати буфер обміну. Дозволь це в Параметри > Counted > Вставлення з інших програм або вибери файл.
import-clipboard-blocked-web = Counted не зміг прочитати буфер обміну. Дозволь буфер обміну в налаштуваннях цього сайту або вибери файл.
import-unfinished = Імпорт не завершено. Баланси будуть неповними, доки він не закінчиться.
import-resume = Продовжити
import-resume-wrong-file = Це не той файл, з якого почався цей імпорт. Вибери той самий файл ще раз або скопіюй той самий текст.
import-resume-tricount-changed = Цей Tricount змінився з початку імпорту. Вийди з проєкту та імпортуй його знову.
import-elsewhere = Імпорт триває на іншому пристрої. Баланси будуть неповними, доки він не закінчиться. Відкрий проєкт пізніше.
import-finish-anyway = Усе одно завершити
import-finish-anyway-warning = Деяких записів може бракувати. Проєкт показуватиме баланси того, що імпортовано.

### Expenses

save = Зберегти
saving = Збереження…
adding = Додавання…
link-copied = Посилання скопійовано
missing-encryption-key = Відсутній ключ шифрування.
missing-encryption-key-title = Відсутній ключ шифрування
missing-encryption-key-hint = Використане посилання не містить ключа, потрібного для розшифрування цього проєкту. Скористайся повним посиланням від того, хто його створив.
project-locked-hint = На цьому пристрої немає ключа цього проєкту. Відкрий його посилання для спільного доступу, щоб розблокувати.
expenses-unreadable = Деякі записи неможливо прочитати на цьому пристрої, і вони не враховані в сумах. Онови застосунок, щоб їх побачити.
project-unlock = Розблокувати
project-no-local-data-hint = Увійди, щоб уперше завантажити дані цього проєкту.
project-gone-title = Цього проєкту більше не існує
project-gone-hint = Його було видалено, коли вийшов останній учасник. Посилання більше не працює, навіть якщо відкрити його знову.

expense-add = Додати витрату
transfer-add = Додати переказ
expense-edit-title = Змінити витрату
expense-category = Категорія
expense-category-auto = Авто · { $emoji }
emoji-picker-label = Емодзі
emoji-none = Без емодзі
expense-currency = Валюта суми
amount-op-add = Плюс
amount-op-subtract = Мінус
amount-op-multiply = Помножити
amount-op-divide = Поділити
amount-op-equals = Дорівнює
amount-op-done = Готово
expense-rate = Курс обміну (необов’язково)
expense-rate-hint = Залиш порожнім, щоб застосувати курс Європейської комісії (InforEuro) за { $month }: 1 { $from } = { $rate } { $to }.
expense-rate-invalid = Введи курс обміну, більший за 0.
expense-rate-unavailable = Автоматичний курс недоступний - введи його вручну.
expense-delete-title = Видалити витрату
expense-delete-message = «{ $name }» буде видалено назавжди. Це неможливо скасувати.
expense-inconsistent-amounts = Суми не сходяться
expenses-empty = Немає витрат
expenses-show-more = Показати більше (ще { $count })

expense-type-expense = Витрата
expense-type-transfer = Переказ
expense-type-gain = Надходження
expense-type-group = Тип
expense-paid-by = заплатив(ла)
expense-sent-by = надіслав(ла)

expense-name-required = Потрібна назва.
expense-amount-not-positive = Сума має бути більшою за 0.
expense-amount-unclear = Незрозуміла сума. Перевір ту, що червона.
expense-no-payer = Вибери принаймні одного платника.
expense-no-debtor = Вибери принаймні одну особу, яка винна.
expense-invalid-date = Ця дата недійсна.
expense-payers-mismatch = Сума платників становить { $sum }, що не збігається із сумою витрати ({ $total }).
expense-debtors-mismatch = Сума боржників становить { $sum }, що не збігається із сумою витрати ({ $total }).

participants-none = Ніхто
participants-everyone = Усі ({ $count })
participants-some = { $count } з { $total }
participants-select-all = Вибрати всіх
participants-by-shares = За частками
split-amounts = Суми
participants-remaining = Залишилось { $amount }
participants-over-by = На { $amount } більше
participants-who-paid = Хто заплатив?
participants-who-received = Хто отримав?
participants-who-transfers = Хто переказує?
participants-who-receives = Хто отримує?
participants-for-whom = Для кого?

stats-total-expenses = Загальні витрати
stats-my-expenses = Мої витрати

tab-expenses = Витрати
tab-balance = Баланс
tab-reimbursements = Розрахунок
balance-gets-back = Має отримати
balance-owes = Має віддати
balance-settled = Розраховано
reimbursements-empty-title = Усе розраховано!
reimbursements-empty-hint = Пропозиції розрахунку з’являться тут, коли рахунки не зійдуться
reimbursement-owes = { $debtor } винен { $creditor }
reimbursement-record = Розрахуватися
settlement-recorded = Розрахунок записано.
reimbursement-pay-with = Заплатити
reimbursement-pay-shared-by-title = Поділився { $name }
reimbursement-pay-check-recipient = Перед надсиланням перевір ім’я отримувача, яке показує твій застосунок.
reimbursement-pay-title = Заплатити { $name }
reimbursements-mine-title = Ти винен
reimbursements-others-title = Інші повернення
copy = Копіювати

user-selection-title = Який учасник - ти?
user-selection-hint = Вибери своє ім’я зі списку.
user-selection-required = Вибери учасника.
identity-claimed = Пов’язано з обліковим записом
identity-claimed-by = Обліковий запис { $name }
identity-taken-repick = Інший обліковий запис закріпив за собою учасника, якого ти використовував. Вибери іншого.
participant-gone-repick = Учасника, якого ти використовував, видалено з цього проєкту. Вибери іншого.

edit-project-title = Змінити проєкт
edit-project-new-badge = новий
edit-project-deferred-new-members = додавання нових учасників
edit-project-deferred-removals = видалення учасників
edit-project-offline-deferred = Офлайн: { $items } буде застосовано після під’єднання.

export-failed = Експорт не вдався: { $reason }

history-expense-added = Витрату додано: { $name }
history-expense-edited = Витрату змінено: { $name }
history-expense-deleted = Витрату видалено: { $name }
move-expense = Перемістити до проєкту
move-expense-title = Перемістити до…
move-current = Поточний
move-converted = { $currency }, за курсом місяця
move-note-personal = На наступному кроці ти обереш, хто платив і за кого. Витрата покине Мої витрати.
move-note-group = Витрата покине { $project } для всіх учасників, а баланс групи буде перераховано. На наступному кроці ти обереш, хто платив і за кого.
move-banner = З { $from } до { $to }
move-submit = Перемістити
move-done = Витрату переміщено до { $project }
history-expense-moved = Витрату переміщено до іншого проєкту: { $name }
personal-badge = Особисте
move-members =
    { $count ->
        [one] { $count } учасник
        [few] { $count } учасники
        [many] { $count } учасників
       *[other] { $count } учасника
    }
history-project-edited = Проєкт змінено: { $name }
history-name-changed = Назва: «{ $from }» → «{ $to }»
history-description-added = Опис додано: «{ $value }»
history-description-removed = Опис видалено: «{ $value }»
history-description-changed = Опис: «{ $from }» → «{ $to }»

### Sweep

field-amount = Сума
expense-name-placeholder = Ресторан, продукти…
name-suggestions = Пропозиції
expense-actions = Дії з витратою
expense-your-share = Твоя частка
expense-your-share-value = Твоя частка: { $amount } { $currency }
expense-share-percent = { $percent }%
expense-added-by = Додано: { $name }, { $date }
expense-inconsistent-detail = Суми не сходяться: заплачено { $paid }, винні { $owed }, для витрати { $total }. Зміни витрату, щоб виправити.
missing-access-key = Відсутній ключ доступу. Відкрий цей проєкт через його посилання для спільного доступу.
filter-all = Усі
filter-my-payments = Мої платежі
filter-my-debts = Що я винен
expense-filter-group = Фільтр
expenses-search = Пошук витрат
expenses-no-match = Жодна витрата не відповідає.
expenses-search-open = Пошук
expenses-search-clear = Очистити пошук
expenses-search-summary =
    { $count ->
        [one] { $count } результат
        [few] { $count } результати
        [many] { $count } результатів
       *[other] { $count } результату
    } · { $total } · усі місяці
participants-shares-for = Частки для { $name }
participants-amount-for = Сума для { $name }
participants-unfix = Розблокуй суму для { $name }
reimbursement-add = Додати розрахунок
project-forget = Видалити з мого списку
project-history-title = Історія
history-kind-add = Додано
history-kind-delete = Видалено
history-kind-edit = Змінено
export = Експортувати
export-json = Експортувати JSON
export-csv = Експортувати CSV
share-link = Поділитися
copy-link = Скопіювати посилання
in-app-browser = Продовж у своєму браузері: цей застосунок може втратити проєкт.
copy-link-failed = Не вдалося скопіювати посилання
open-in-app = Відкрити в застосунку
not-found-title = Сторінку не знайдено
not-found-back = Назад до проєктів

### Charts

charts-period = Період
period-all = Усе
period-month = Місяць
period-3months = 3 міс.
period-year = Рік
period-custom = Свій
charts-tab-categories = Категорії
charts-tab-trends = Тренди
charts-total-spent = Витрачено загалом
charts-avg-per-person = Сер. на особу
charts-expense-count =
    { $count ->
        [one] { $count } витрата
        [few] { $count } витрати
        [many] { $count } витрат
       *[other] { $count } витрати
    }
charts-nothing-to-show = Нічого показувати
charts-my-share-skipped =
    { $count ->
        [one] { $count } проєкт не враховано - не вибрано учасника, або його дані не завантажилися.
        [few] { $count } проєкти не враховано - не вибрано учасника, або їхні дані не завантажилися.
        [many] { $count } проєктів не враховано - не вибрано учасника, або їхні дані не завантажилися.
       *[other] { $count } проєкту не враховано - не вибрано учасника, або їхні дані не завантажилися.
    }

### Categories

category-food = Їжа
category-transport = Транспорт
category-accommodation = Житло
category-leisure = Дозвілля
category-shopping = Покупки
category-services = Послуги
category-parties-gifts = Свята та подарунки
category-other = Інше
categories-manage = Керувати категоріями
categories-title = Категорії
categories-yours = Твої категорії
categories-builtin = Стандартні
categories-add = Додати категорію
categories-in-parent = у категорії { $parent }
categories-renamed-from = перейменовано · спочатку { $name }
categories-hidden-hint = приховано · її витрати йдуть до категорії { $other }
categories-always-shown = завжди видима
categories-hidden = Прихована
categories-new = Нова категорія
categories-edit = Змінити категорію
categories-parent = Зараховується до категорії
categories-parent-hint = У статистиці всіх твоїх проєктів { $name } зараховується до категорії { $parent }.
categories-create = Створити
categories-hide = Приховати цю категорію
categories-hide-hint = Її витрати показуються всім учасникам у категорії { $other }.
categories-delete-title = Видалити «{ $name }»?
categories-delete-body = Відповідні витрати ({ $count }) повертаються до категорії { $parent }. Жодну витрату не буде видалено.
categories-delete-body-unknown = Її витрати повертаються до категорії { $parent }. Жодну витрату не буде видалено.
categories-delete-warning = Категорія зникне для всіх учасників проєкту.
categories-summary-created = Створені: { $count }
categories-summary-renamed = Перейменовані: { $count }
categories-summary-hidden = Приховані: { $count }
categories-summary-default = Немає власних категорій
categories-offline = Керувати категоріями можна лише онлайн. Підключись та спробуй ще раз.
categories-error-too-many = Проєкт має щонайбільше 20 власних категорій.
categories-error-full = Цей проєкт досяг ліміту категорій.
categories-error-name = Дай категорії назву.
categories-error-missing = Ця категорія тим часом змінилася. Закрий і спробуй ще раз.
history-category-created = Категорію створено: { $name }
history-category-edited = Категорію змінено: { $name }
history-category-deleted = Категорію видалено: { $name }
default-shares-title = Розподіл за замовчуванням
default-shares-caption = Частки за замовчуванням під час додавання витрати
default-shares-less = На одну частку менше для { $name }
default-shares-more = На одну частку більше для { $name }
default-shares-count =
    { $count ->
        [one] { $count } частка
        [few] { $count } частки
        [many] { $count } часток
       *[other] { $count } частки
    }
charts-project = Проєкт
charts-all-projects = Усі проєкти
charts-date-from = З
charts-date-to = По
charts-total = Разом
charts-tab-people = Люди
charts-tab-projects = Проєкти
charts-scope = Чиї витрати
charts-scope-group = Група
charts-scope-me = Я
charts-currency = Валюта
charts-my-share = Моя частка
charts-share-of-total = { $pct }% від { $total }
charts-i-paid = Я заплатив
charts-paid-more = На { $amount } більше за мою частку
charts-paid-less = На { $amount } менше за мою частку
charts-paid-even = Рівно моя частка
charts-part-title = Твоя частка в кожній категорії
charts-part-desc = Сірим - що витратила група, кольором - що спожив ти.
charts-breakdown-title = Розподіл за категоріями
charts-breakdown-desc = Торкнися сектора чи рядка, щоб побачити витрати.
charts-of-total = { $amount } з { $total }
charts-show-all = Показати все ({ $count })
charts-show-less = Показати менше
charts-spend-title = Витрати в часі
charts-group-by = Групувати за
bucket-day = День
bucket-week = Тиждень
bucket-month = Місяць
charts-avg = сер.
charts-cat-title-day = { $category }, день за днем
charts-cat-title-week = { $category }, тиждень за тижнем
charts-cat-title-month = { $category }, місяць за місяцем
charts-cat-desc = Обери категорію, щоб стежити за нею в часі.
charts-running-title = Наростаючий підсумок
charts-running-desc = Від { $date }.
charts-avg-per-day = { $amount } / день у середньому
charts-avg-per-week = { $amount } / тиждень у середньому
charts-avg-per-month = { $amount } / місяць у середньому
charts-people-title = Хто тягнув групу
charts-people-desc = Скільки кожен заплатив, поруч із тим, скільки спожив.
charts-paid = Заплачено
charts-fair-share = Справедлива частка
charts-you = (ти)
charts-net-more = заплатив більше
charts-net-less = заплатив менше
charts-balance-title = Твій баланс у часі
charts-balance-desc = Над лінією група винна тобі. Під нею ти винен групі.
charts-owed = Тобі винні
charts-owe = Ти винен
charts-projects-title = Твоя частка за проєктами
charts-projects-desc = Суми ведуться за валютами.
history-empty = Немає подій
history-by = { $name }
not-found-hint = Цієї сторінки не існує, або її перемістили.
payers-title-paid-by = Заплатив(ла)
payers-title-sender = Відправник
payers-title-received-by = Отримав(ла)
gain-rule-notice = Відтепер той, хто отримує надходження, винен іншим їхню частку. Баланси в цій групі змінилися, і розрахована група може знову показувати борги: розрахуйся переказом.
gain-rule-notice-dismiss = Зрозуміло
debtors-title-debtors = Винні
debtors-title-recipients = Отримувачі
debtors-title-beneficiaries = Бенефіціари
debtors-title-for = Для
debtors-title-recipient = Отримувач
expense-split-between = розділено між { $count }
expense-people =
    { $count ->
        [one] { $count } особа
        [few] { $count } особи
        [many] { $count } осіб
       *[other] { $count } особи
    }

### Welcome

welcome-title = Твої рахунки - нікого не стосуються.
welcome-subtitle = Діліть витрати з друзями.
welcome-note = Безкоштовно. Без облікового запису. Без реклами.
welcome-link-title = Одне посилання - і всі долучаються.
welcome-link-body = Нікому не потрібно створювати обліковий запис.
welcome-link-account = Обліковий запис? Ніколи не обов'язковий. Він потрібен, щоб знаходити свої проєкти на іншому пристрої, запрошувати друзів із застосунку й ділитися своїми платіжними реквізитами.
welcome-demo-project = Вихідні в Ліоні
welcome-private-title = Ніхто не може прочитати твої рахунки. Навіть ми.
welcome-private-body = Імена, суми, проєкти: усе шифрується на твоєму пристрої. Ключ є лише в тебе.
welcome-private-names = Імена
welcome-private-amounts = Суми
welcome-private-projects = Проєкти
welcome-scan-title = Сфотографуй чек.
welcome-scan-body = Сума, дата й категорія заповнюються самі. Усе відбувається на твоєму телефоні. Фото не зберігається.
welcome-eu-title = 100% європейський
welcome-no-ads = Без реклами
welcome-no-trackers = Без трекерів
welcome-step = Крок { $current } з { $total }
welcome-next = Далі
welcome-skip = Пропустити
welcome-start = Почати
welcome-how-it-works = Як саме це працює?

### Help

help-intro = Поширене запитання? Торкнись, щоб розгорнути відповідь.
help-create-project-q = Як створити проєкт?
help-create-project-a = На головному екрані торкнись кнопки + внизу. Дай проєкту назву, вибери валюту - і готово.
help-add-participants-q = Як додати учасників?
help-add-participants-a = Відкрий проєкт і додай учасників зі списку. Кожен учасник може платити за витрату або бути винним за неї.
help-share-project-q = Як поділитися проєктом?
help-share-project-a = Поділися URL-адресою проєкту (тією, що в адресному рядку). Будь-хто з посиланням може переглядати й змінювати проєкт.
help-add-expense-q = Як додати витрату?
help-add-expense-a = У проєкті торкнись +, введи суму, вкажи, хто заплатив і між ким розділити. Можна також вибрати дату, відмінну від сьогоднішньої.
help-types-q = Чим відрізняються витрата, переказ і надходження?
help-types-expense = - покупка однієї особи, розділена між кількома.
help-types-transfer = - повернення від однієї особи іншій, без розподілу.
help-types-gain = - отримані гроші (повернення, подарунок), що належать кільком особам: хто їх отримав, винен іншим їхню частку.
help-gain-filter-q = Де знайти надходження у фільтрах?
help-gain-filter-a = Надходження, яке отримав ти, є в «Що я винен»: ти винен іншим їхню частку. Надходження, у якому маєш частку, є в «Мої платежі».
help-past-date-q = Чи можна датувати витрату минулим?
help-past-date-a = Так, поле дати вільне. Час створення запису зберігається окремо.
help-who-owes-q = Як Counted визначає, хто кому винен?
help-who-owes-a = Counted обчислює чистий баланс кожного учасника (скільки він заплатив мінус скільки винен), а потім пропонує найкоротшу серію переказів, яка розраховує всіх.
help-minimal-transfers-q = Чому кількість запропонованих переказів мінімальна?
help-minimal-transfers-a = Алгоритм спочатку поєднує баланси, які точно взаємно знищуються, а потім проходить решту від найбільшого кредитора до найбільшого боржника. Результат: менше переказів, щоб усе розрахувати.
help-import-tricount-q = Як імпортувати проєкт із Tricount?
help-import-tricount-a = На головному екрані торкнись кнопки «+» внизу, а потім
help-import-tricount-b = Встав посилання для спільного доступу до Tricount, який хочеш імпортувати.
help-import-json-q = Як імпортувати витрати з іншого застосунку чи таблиці?
help-import-json-a = Counted читає JSON-файл у своєму форматі імпорту, а ШІ-асистент може створити його майже з будь-чого. Торкнись «+», потім «Імпортувати проєкт» і «Скопіювати промпт для ШІ-асистента» або вибери файл, який уже маєш.
help-encryption-q = Чи зашифровані мої дані?
help-encryption-a = Так. Counted поєднує дві гарантії:
help-encryption-e2ee-term = Наскрізне шифрування
help-encryption-e2ee-def = - усе між тобою та сервером передається зашифрованим.
help-encryption-zero-term = Нульовий доступ
help-encryption-zero-def = - ти шифруєш дані перед надсиланням, а сервер зберігає лише шифротекст. Ми не маємо способу його прочитати.
help-encryption-see = Подробиці дивись у
help-forgot-password-q = Що буде, якщо я забуду пароль?
help-forgot-password-warning = Ніхто не зможе відновити його замість тебе.
help-forgot-password-a = Твій пароль захищає твої ключі шифрування й ніколи не надсилається нам: ніхто - і ми теж - не зможе розшифрувати твої проєкти замість тебе. Зберігай його надійно, найкраще в менеджері паролів.
help-forgot-password-recovery = Ключ відновлення з Налаштувань дає змогу вибрати новий пароль і повернути все. Без ключа відновлення забутий пароль стирає твої уподобання, платіжні реквізити й коди друзів.
help-archive-delete-q = Як архівувати або видалити проєкт?
help-archive-delete-a = На екрані проєкту відкрий меню й вибери
help-archive-delete-b = щоб сховати його, зберігши. Проєкт видаляється назавжди, коли з нього виходить останній учасник.
help-delete-account-q = Як видалити обліковий запис?
help-delete-account-a = Відкрий Налаштування і скористайся «Видалити мій обліковий запис». Це відбувається негайно і не скасовується.
help-contact = Інше запитання? Напиши нам на

# Receipt scanning (mobile only)
expense-scan = Сканувати чек
scan-in-progress = Читання чека…
scan-error-capture = Не вдалося зробити фото. Спробуй ще раз або введи витрату вручну.
scan-error-unreadable = На цьому чеку нічого не читається. Введи витрату вручну.
scan-check-amount = Перевір підсумок - його надруковано нечітко.
scan-take-photo = Зробити фото
scan-choose-photo = Вибрати фото
expense-converted-from = Сплачено { $amount } { $from } · 1 { $from } = { $rate } { $to }
project-currency = Валюта
project-currency-locked = Валюта фіксується під час створення проєкту.
currency-search = Пошук валюти

update-required-title = Потрібне оновлення
update-required-body = Ця версія Counted застара для зв’язку із сервером. Онови її, щоб продовжити користуватися застосунком.
update-required-button = Оновити

notifications-label = Сповіщення
notifications-title = Сповіщення
notifications-empty = Нічого нового
notifications-reminder = Ти маєш сплатити { $amount } у { $project }

friends-title = Друзі
friends-signedout-title = Запроси друзів без посилання
friends-add-title = Додати друга
friends-add-from-project = Додати в друзі
friends-status-friend = Друзі
friends-status-sent = Надіслано
friends-request-sent = Запит надіслано
friends-no-account-key = Увійди ще раз, щоб керувати друзями на цьому пристрої.
friends-incoming-title = Запити
friends-accept = Прийняти
friends-decline = Відхилити
friends-list-title = Мої друзі
friends-remove = Видалити
friends-remove-confirm-title = Видалити друга
friends-remove-confirm-message = { $email } більше не буде у твоїх друзях, а ти - у його. Будь-хто з вас зможе надіслати новий запит пізніше.
friends-no-key = Ще не готово
friends-key-mismatch = Сервер надіслав для твого акаунта публічний ключ, який не збігається з твоїм приватним ключем. Твій код безпеки приховано, а запрошення на цьому пристрої вимкнено: можливо, хтось втручається в сервер.
keypair-mismatch = Ключі, які сервер надіслав для твого облікового запису, не збігаються з тими, що на цьому пристрої. Запрошення та зміни ключа тут вимкнено, доки вони не збіжаться: хтось, можливо, втручається в сервер.
friends-outgoing-title = Надіслані
friends-notify = Написати повідомлення
friends-notify-message = Переходжу на Counted для наших спільних витрат. Безкоштовна реєстрація на https://counted.fr з адресою { $email }: там чекає мій запит у друзі.
friends-notify-copied = Повідомлення скопійовано
friends-notify-copy-failed = Не вдалося скопіювати повідомлення
guests-hint-later = Пізніше
invite-friends-title = Запросити друзів
invite-friends-hint = Ключ проєкту шифрується для кожного друга на цьому пристрої. Сервер ніколи його не бачить.
invite-friends-empty = Ще немає друзів, яких можна запросити.
invite-friends-button = Запросити
invite-sent = { $count ->
    [one] Запрошення надіслано
    [few] Надіслано { $count } запрошення
    [many] Надіслано { $count } запрошень
   *[other] Надіслано { $count } запрошення
}
invitation-badge = Запрошення
invitation-to = Приєднатися до «{ $name }»
invitation-to-unnamed = Приєднатися до проєкту
invitation-unreadable = Це запрошення не можна відкрити на цьому пристрої
invitation-from = Від { $email }
invitation-accept = Приєднатися
invitation-decline = Відхилити

# Participants in the create and edit modals, and the "who are you?" picker - see
# docs/plans/friends.md §11.
participants-you-badge = Ти
participants-others = Інші учасники
participants-removed = Вилучені
participant-restore = Відновити
participants-duplicate = «{ $name }» уже є в списку.
participants-input-label = Додати друга або ввести ім’я
participants-input-placeholder = Друг або будь-яке ім’я
participants-suggest-friend = Друг · приєднається як «{ $name }», отримає запрошення
participants-suggest-not-ready = Друг · ще не готовий
participants-suggest-guest = Додати «{ $text }»
participants-suggest-guest-sub = Гість
participants-friends = Твої друзі
participants-all-friends = Усі друзі
participants-invite-badge = Запросити
participants-guest-badge = Гість
participants-rename = Перейменувати: { $name }
participants-remove = Прибрати: { $name }
participants-rename-label = Нове ім’я
participants-rename-save = Зберегти ім’я
participants-rename-hint = Ім’я, яке всі бачать у цьому проєкті. Запрошення все одно піде на { $email }.
participants-invited-badge = Запрошено
participants-invited-sub = { $email } · ще не прийнято
participants-invited-pending = Запрошення ще не прийнято
participants-unlinked = Не пов’язано з обліковим записом
add-project-create-invite = Створити й запросити: { $count }
edit-project-save-invite = Зберегти й запросити: { $count }
edit-project-you-are = У цьому проєкті ти { $name }
edit-project-no-identity = Ти ще не вибрав(-ла), хто ти
edit-project-switch = Змінити
edit-project-choose = Вибрати
invite-failed = Не вдалося надіслати ці запрошення: { $emails }
invite-waiting = Ці друзі мають один раз відкрити Counted, перш ніж їх можна буде запросити: { $emails }
key-offer-title = Відкрити { $name }?
key-offer-body = Тобі надійшов новий доступ до цього проєкту. Прийми його, якщо він від людини, яку ти знаєш.
key-offer-use = Відкрити
invite-again = Запросити знову
friend-picker-title = Додати друзів
user-selection-invited-hint = { $email } запрошує тебе до «{ $project }».
user-selection-suggested = Запропоновано
user-selection-suggested-sub = { $email } додав(-ла) тебе під цим ім’ям
user-selection-confirm-as = Я { $name }
user-selection-missing = Твого імені немає? Попроси учасника додати тебе в налаштуваннях проєкту.

## Регулярні витрати

repeat-label = Повторювати
repeat-none = Не повторюється
repeat-weekly = Щотижня
repeat-biweekly = Кожні 2 тижні
repeat-monthly = Щомісяця
repeat-quarterly = Кожні 3 місяці
repeat-yearly = Щороку
repeat-every-weeks = Кожні { $count } тиж.
repeat-every-months = Кожні { $count } міс.
repeat-every-years = Кожні { $count } р.
repeat-custom = Власний варіант…
repeat-every = Кожні
repeat-unit-weeks = тиж.
repeat-unit-months = міс.
repeat-unit-years = р.
repeat-on-weekday = день: { $weekday }
repeat-on-day = { $day }-го числа
repeat-on-day-month = { $day } { $month }
repeat-month-end = У коротших місяцях припадає на останній день.
repeat-ends = Закінчується
repeat-ends-never = Ніколи
repeat-ends-on = У дату
repeat-ends-after = Після
repeat-fewer = Менше
repeat-more = Більше
repeat-last-on = остання { $date }
repeat-variable = Сума щоразу змінюється
repeat-variable-hint = Кожна додається з останньою сумою й позначкою «підтвердити».
repeat-done = Готово
repeat-no-end = Без кінця
repeat-until = До { $date }
repeat-occurrences = Кількість повторів: { $count }
repeat-offline = Потрібне з’єднання. Саму витрату все одно можна додати.
repeat-foreign = Повторюється як { $amount } { $currency }, перераховано один раз за сьогоднішнім курсом. Ти отримаєш попередження, якщо курс зміниться більш ніж на 5 %.
repeat-backfill = Починається в минулому. Витрат додано зараз: { $count }.
add-and-repeat = Додати й повторювати
weekday-1 = понеділок
weekday-2 = вівторок
weekday-3 = середа
weekday-4 = четвер
weekday-5 = пʼятниця
weekday-6 = субота
weekday-7 = неділя
recurring-title = Регулярні витрати
recurring-strip = Регулярні витрати: { $count }
recurring-next = Наступна: { $name }, { $date }
recurring-to-confirm = Підтвердити: { $count }
recurring-per-month = На місяць, приблизно
recurring-your-share = Твоя частка
recurring-active = Активні
recurring-paused = Призупинені
recurring-finished = Завершені
recurring-paid-by = платить { $name }
recurring-next-on = Наступна { $date }
recurring-progress = { $done } з { $total }
recurring-rate-badge = Курс змінився на { $percent } %
recurring-empty = Поки нічого не повторюється. Обери «Повторювати», коли додаєш витрату: оренда, підписки, рахунки.
recurring-next-ones = Наступні
recurring-added-so-far = Додано досі
recurring-set-up-by = Створено
recurring-pause = Призупинити
recurring-resume = Відновити
recurring-stop = Припинити повторення
recurring-stop-title = Припинити «{ $name }»?
recurring-stop-message = Вона більше не повторюватиметься. Уже додані витрати залишаться.
recurring-resume-title = Відновити «{ $name }»?
recurring-resume-message = Наступна { $date }. Дати, пропущені під час паузи, не додаються.
recurring-edit-title = Редагувати регулярну витрату
recurring-edit-banner = Зміни діють з { $date }. Уже додані витрати залишаються без змін.
recurring-next-on-label = Наступна
recurring-next-too-early = Наступна дата має бути після останньої вже доданої витрати.
recurring-use-stop = Щоб завершити її, скористайся «Припинити повторення» в регулярній витраті.
recurring-drift = Курс { $currency } змінився на { $percent } % від створення. Кожна досі додається як { $amount } { $project_currency } (1 { $currency } = { $rate }). За сьогоднішнім курсом було б { $today_amount } { $project_currency }.
recurring-use-rate = Використати сьогоднішній курс
recurring-keep = Залишити { $amount } { $currency }
recurring-added = Додано регулярних витрат: { $count }
recurring-blocks-removal = { $name } поки не можна вилучити: учасник { $rules }. Вилучи { $name } з них або припини їх, потім збережи знову.
history-recurring-added = Додано автоматично: { $name } ({ $date })
history-recurring-created = Повторювану витрату створено: { $name }
history-recurring-edited = Повторювану витрату змінено: { $name }
history-recurring-paused = Повторювану витрату призупинено: { $name }
history-recurring-resumed = Повторювану витрату відновлено: { $name }
history-recurring-stopped = Повторювану витрату припинено: { $name }
occurrence-recurring = Регулярна витрата
occurrence-auto = Додано автоматично з регулярної витрати.
occurrence-auto-next = Додано автоматично з регулярної витрати. Наступна { $date }.
occurrence-auto-stopped = Додано автоматично з регулярної витрати, яку відтоді припинено.
occurrence-manage = Керувати
estimate-badge = Підтвердити
planned-badge = Заплановано
catch-up-add = Додати: { $day }
evening-reminder-offer = Нагадати о { $time }?
evening-reminder-no = Ні, дякую
evening-reminder-yes = Так
evening-reminder-title = Вечірнє нагадування
evening-reminder-time = Час нагадування
evening-reminder-text = Були сьогодні витрати?
category-parts-title = Кілька категорій
category-parts-single = Лише одна
category-parts-add = Категорія
category-parts-too-much = Категорії разом досягають усієї суми або перевищують її.
category-parts-row =
    { $category } · { $count } { $count ->
        [few] категорії
       *[other] категорій
    }
wallets-title = Картки й рахунки
wallets-unspecified = Не вказано
wallets-groups = Групи
wallets-error-too-many = Щонайбільше вісім: спершу заархівуй щось.
wallet-sheet-title = Картка або рахунок
wallet-deferred = Відкладене списання
wallet-debit-day = Списання числа
wallet-debit-on = Списання { $day } { $month }
wallet-paid-with = Оплачено з
wallet-archive = Архівувати
wallets-offline = Керувати картками й рахунками можна лише онлайн. Підключись та спробуй ще раз.
wallets-error-name = Дай назву.
wallets-error-missing = Це тим часом змінилося. Закрий і спробуй ще раз.
history-wallet-added = Додано картку або рахунок: { $name }
history-wallet-edited = Змінено картку або рахунок: { $name }
history-wallet-archived = Заархівовано картку або рахунок: { $name }
expense-pending = Очікує
estimate-title = Суму треба підтвердити.
estimate-body = Додано з попередньою сумою. Введи справжню, коли дізнаєшся.
estimate-confirm = Підтвердити суму
apply-to = Застосувати до
apply-this-only = Лише цієї витрати
apply-and-next = Цієї та наступних
apply-and-next-hint = Регулярна витрата змінюється з { $date }
apply-rule-failed = Витрату збережено, але регулярну витрату не змінено.
occurrence-delete-message = «{ $name }» від { $date } буде видалено назавжди. Повторення триває, і ця дата не повернеться.
occurrence-delete-one = Видалити лише цю
occurrence-delete-stop = Видалити й припинити повторення
error-recurring-clock = Годинник цього пристрою поспішає. Перевір дату й час.
error-recurring-not-found = Цієї регулярної витрати більше не існує.
error-recurring-stale = Хтось тим часом змінив цю регулярну витрату. Її перезавантажено: перевір і збережи знову.
error-too-many-recurring = У проєкті вже 50 регулярних витрат. Припини непотрібну, щоб додати нову.
error-user-in-recurring = Цей учасник входить до регулярної витрати. Спершу вилучи його з неї або припини її.

home-owed-to-you = Тобі винні
home-you-owe = Ти винен
home-details-show = Докладніше
home-details-hide = Сховати подробиці
home-all-settled = Усе розраховано
home-pay = Сплатити
home-remind = Нагадати
home-remind-message = Невелике нагадування: у { $project } ще залишилися невирівняні повернення.
home-remind-sent = Нагадування надіслано
home-row-owed = тобі винні
home-row-owe = ти винен
home-row-settled = Розраховано
home-row-quits = У тебе розраховано
home-row-pending =
    { $count ->
        [one] { $count } очікуване повернення
        [few] { $count } очікувані повернення
        [many] { $count } очікуваних повернень
       *[other] { $count } очікуваного повернення
    }
home-totals-partial = Без проєктів без обмінного курсу
error-account-key-changed = Ключ твого облікового запису змінено на іншому пристрої. Увійди знову, щоб продовжити.
settings-security = Безпека
settings-change-password-hint = Твої проєкти й дані залишаються як є. На інших твоїх пристроях буде виконано вихід.
change-password-title = Зміни свій пароль
change-password-current = Поточний пароль
change-password-new = Новий пароль
change-password-confirm = Підтверди новий пароль
change-password-mismatch = Два нові паролі не збігаються.
change-password-submit = Змінити пароль
change-password-submitting = Змінюю…
change-password-done = Пароль змінено. На інших твоїх пристроях виконано вихід.
error-rotation-incomplete = Твій обліковий запис тим часом змінився. Спробуй ще раз.
error-key-lifecycle-unavailable = Ще недоступно: спершу всім потрібна найновіша версія застосунку.
compromised-title = Змінити пароль і ключі
compromised-body = Твій пароль і ключі облікового запису замінюються, а на всіх інших пристроях виконується вихід. Твої друзі побачать, що твій код безпеки змінився: порівняйте його знову.
compromised-switch = Мій пароль, можливо, скомпрометовано
compromised-switch-hint = Також замінює ключі твого облікового запису.
compromised-recovery-note = Ти отримаєш новий ключ відновлення.
compromised-submit = Замінити пароль і ключі
compromised-done = Пароль і ключі облікового запису замінено. Попроси друзів порівняти твій новий код безпеки.
friends-code-matches = Код збігається
friends-code-trusted = Код підтверджено.
settings-recovery-key = Ключ відновлення
settings-recovery-key-pending = Новий ключ замінить його { $when }. Це не ти? Скасуй поточним ключем.
settings-recovery-key-pending-new = Твій новий ключ діє з { $when }.
recovery-key-cancel-replacement = Скасувати новий ключ
recovery-key-title = Твій ключ відновлення
recovery-key-body = Запиши його або збережи там, куди маєш доступ лише ти. Counted не може показати його знову чи відновити замість тебе.
recovery-key-copy = Копіювати
recovery-key-copied = Скопійовано
recovery-key-save = Зберегти як файл
recovery-key-print = Друкувати
recovery-key-next = Продовжити
recovery-key-confirm-last = Щоб перевірити, чи правильно скопійовано ключ, введи його останні 4 символи.
recovery-key-confirm-mismatch = Символи не збігаються. Перевір їх і спробуй ще раз.
recovery-key-password-body = Введи пароль, щоб зберегти ключ в обліковому записі.
recovery-key-submit = Зберегти ключ
recovery-key-done = Ключ відновлення збережено.
recovery-key-replacement-done = Новий ключ збережено. Він замінить поточний за 72 години; доти поточний ще працює.
recovery-key-field = Ключ відновлення
recovery-key-file-intro = Ключ відновлення Counted
recovery-key-cancel-done = Новий ключ скасовано.
recovery-check-body = Введи або встав свій ключ відновлення один раз.
recovery-check-open-file = Відкрити файл
recovery-check-done = Готово
compromised-new-key = Збережи новий ключ відновлення зараз: він замінює старий.
pending-reset-title = Запит на скидання
pending-reset-body = Набуде чинності { $when }. Це не ти? Скасуй своїм паролем.
pending-reset-cancel = Скасувати скидання
pending-reset-cancelled = Скидання скасовано.
undelivered-notice-title = Лист безпеки не надіслано
undelivered-password-changed = Твій пароль змінено
undelivered-recovery-key-set = Ключ відновлення створено
undelivered-recovery-key-replacement = Запитано новий ключ відновлення
undelivered-reset-requested = Запитано скидання облікового запису
undelivered-reset-cancelled = Скидання скасовано
undelivered-account-recovered = Обліковий запис відновлено
undelivered-reset-undone = Обліковий запис повернуто до попереднього стану
undelivered-account-disabled = Обліковий запис вимкнено
login-forgot = Забув пароль?
forgot-title = Забутий пароль
forgot-body = Введи свою пошту. Якщо до неї прив’язано обліковий запис, ми надішлемо посилання для вибору нового пароля.
forgot-submit = Надіслати посилання
forgot-sent = Якщо ця адреса має обліковий запис, посилання вже в дорозі. Воно дійсне 24 години.
reset-title = Поверни свій обліковий запис
reset-with-key-body = Введи ключ відновлення й новий пароль: усе повернеться як було.
reset-submit-key = Відновити мій обліковий запис
reset-no-key = У мене немає ключа відновлення
reset-without-key-title = Скинути без ключа відновлення
reset-without-key-body = Твій обліковий запис почнеться заново з новим паролем за 72 години. Проєкти повернуться з твоїх пристроїв і посилань для спільного доступу; налаштування, платіжні дані й коди друзів ні. Доти поточний пароль працює й може скасувати скидання.
reset-name = Твоє ім’я
reset-submit-request = Скинути мій обліковий запис
reset-requested = Готово. Новий пароль працюватиме з { $when }. Доти поточний пароль працює й може це скасувати.
reset-pending-already = Скидання вже очікує до { $when }. Новий запит почне 72 години заново.
recovered-done = Обліковий запис повернуто. На інших пристроях виконано вихід.
session-ended = Сеанс завершено. Увійди знову: твої проєкти досі тут.
login-reset-undoable = Цей пароль замінили скиданням за останні 30 днів. Якщо ти цього не просив, скасуй: обліковий запис повернеться як був.
login-undo-reset = Скасувати скидання
reset-undone = Скидання скасовано. Обліковий запис такий, як був.
error-reset-pending = Новий пароль працюватиме, коли скидання набуде чинності, через 72 години після запиту.
error-reset-blocks-key-change = Скидання цього облікового запису очікує. Ця зміна знову спрацює, коли скидання набуде чинності або буде скасоване.
error-account-disabled = Цей обліковий запис видалили невдовзі після скидання, і він чекає на стирання. Попередній пароль ще може скасувати скидання.
error-deletion-held = Очікує скидання або зміна ключа. Щоб видалити зараз, введи ключ відновлення, який був у тебе раніше.
error-recovery-key-invalid = Цей ключ відновлення не відкриває цей обліковий запис.
error-recovery-key-held = Цей новий ключ ще не активний.
error-project-key-required = Цьому проєкту потрібен його ключ. Відкрий його знову за посиланням для спільного доступу.
names-or = { $first } або { $last }
participants-admin-badge = Адмін
edit-project-succession = Якщо в проєкті не залишиться адміна, цю роль отримає людина з обліковим записом, яка перебуває в ньому найдовше.
member-sheet-account = Учасник з обліковим записом
member-actions = Дії: { $name }
member-make-admin = Надати роль адміна
member-make-admin-hint = Зможе змінювати ключ проєкту й видаляти учасників.
member-made-admin = { $name } тепер має роль адміна.
group-security = Безпека проєкту
group-security-admin = Безпека проєкту · ти маєш роль адміна
group-rotate = Змінити ключ проєкту
group-rotate-hint = Якщо посилання на проєкт витекло: власники старого посилання втратять доступ до проєкту.
group-remove = Видалити когось із проєкту
group-remove-hint = Забирає доступ і водночас змінює ключ.
group-admins-only = Лише для адмінів.
group-admins-only-account = Лише для адмінів, які мають обліковий запис.
group-ask-admin = Попроси адміна проєкту: { $names }.
group-ask-admins = Попроси адмінів проєкту: { $names }.
group-ask-an-admin = Попроси когось з адмінів проєкту.
group-with-account = З обліковим записом
group-free = Безкоштовно
group-sign-in-hint = Адмін проєкту ({ $names }) потім зможе надати тобі цю роль.
group-sign-in-hint-any = Адмін проєкту потім зможе надати тобі цю роль.
group-no-admin = У цього проєкту немає адміна, тому його ключ не можна змінити.
group-hide = Приховати когось
group-hide-hint = Приховує людину в списках, не забираючи доступу: посилання й ключ і далі працюють.
group-recreate-hint = У цього проєкту немає адміна. Щоб видалити когось, створи новий проєкт.
group-recreate = Створити новий проєкт
group-no-admin-yet = У цього проєкту ще немає адміна.
group-creator-hint = Лише ти можеш стати адміном цього проєкту, створивши обліковий запис.
group-creator-elsewhere-hint = Адміном може стати лише особа, яка створила проєкт, створивши обліковий запис. Інакше створи новий проєкт, щоб видалити когось.
member-revoke-admin = Забрати роль адміна
member-revoke-admin-hint = Більше не зможе змінювати ключ проєкту чи видаляти учасників.
member-revoked-admin = { $name } більше не має ролі адміна.
member-step-down = Перестати бути адміном
member-step-down-hint = Ти більше не зможеш змінювати ключ проєкту чи видаляти учасників.
member-stepped-down = Ти більше не маєш ролі адміна.
member-remove = Видалити з проєкту
member-remove-hint = Змінює ключ проєкту: { $name } більше не зможе читати нічого нового.
member-hide = Приховати в списках
error-user-not-admin = Цей учасник не адмін.
error-creator-proof-invalid = Цей пристрій не створював цей проєкт.
error-project-has-admin = Цей проєкт уже має адміна.
error-stale-rev = Це тим часом змінили на іншому пристрої. Спробуй ще раз.
error-rev-required = Щоб зберегти цю зміну, потрібна новіша версія застосунку. Онови застосунок.
participants-reloaded = Хтось тим часом змінив учасників. Їх перезавантажено: перевір їх і збережи знову.
participants-reload-unreadable = Деяких учасників не вдається прочитати на цьому пристрої, тож зміни учасників не збережено. Відкрий проєкт знову.
error-not-project-admin = Це можуть зробити лише адміни проєкту.
error-user-not-claimed = Ця людина не має облікового запису, тож не може бути адміном.
error-project-key-rotated = Ключ проєкту змінився. Попроси нове посилання в учасника.
error-project-rotating = Ключ проєкту зараз змінюється. Спробуй ще раз за мить.
error-rotation-expired = Зміна ключа тривала задовго й була скасована. Почни спочатку.
error-rotation-rows-changed = Проєкт змінився під час зміни ключа. Почни спочатку.
project-rotated-title = Ти більше не маєш доступу до цього проєкту
project-rotated-body = Ключ цього проєкту змінено адміном. Попроси в адміна нове посилання.
store-locked-title = Твої збережені дані заблоковано
store-locked-body = Counted не зміг відкрити дані, збережені на цьому телефоні. Розблокуй телефон і спробуй ще раз.
store-lost-title = Цей телефон втратив ключ до своїх даних
store-lost-body = Counted більше не може відкрити дані, збережені на цьому телефоні. Скинь його, щоб почати спочатку: проєкти, збережені у твоєму обліковому записі, повернуться, коли ти увійдеш.
store-retry = Спробувати ще раз
store-reset = Скинути цей телефон
store-reset-warning = Проєкти, не збережені в обліковому записі, буде втрачено назавжди.
store-reset-confirm = Скинути й утратити їх
store-memory-title = Цей телефон не може захистити твої дані
store-memory-body = Counted нічого на ньому не зберігає. Входи щоразу, коли відкриваєш застосунок, і твої проєкти будуть на місці.
set-aside-title = Знайдено відсутні проєкти: { $count }
set-aside-delete-title = Видалити ці проєкти?
set-aside-delete-message = Цей пристрій втратить їх назавжди.
project-rotated-open-link = Відкрити посилання
rotation-remove-title = Видалити { $name } із проєкту?
rotation-rotate-title = Змінити ключ проєкту?
rotation-remove-body = Видалення учасника означає створення нового ключа. Нове посилання доведеться надіслати людям без облікового запису.
rotation-rotate-body = Ті, хто має старе посилання, втратять доступ до проєкту. Нове посилання доведеться надіслати людям без облікового запису.
rotation-boxed =
    { $count ->
        [0] Ключ не буде автоматично надіслано жодному іншому учаснику
        [one] Ключ буде автоматично надіслано { $count } учаснику
        [few] Ключ буде автоматично надіслано { $count } учасникам
        [many] Ключ буде автоматично надіслано { $count } учасникам
       *[other] Ключ буде автоматично надіслано { $count } учасникам
    }
rotation-by-link-title = Люди, яким треба надіслати нове посилання
rotation-by-link-hint = Ці люди не мають облікового запису. Ти надішлеш їм посилання одразу після цього.
rotation-names-and = { $first } і { $last }
rotation-names-and-others = { $names } і ще { $count }
rotation-confirm-remove = Видалити й змінити ключ
rotation-confirm-rotate = Змінити ключ
claims-reset = Скинути, хто є хто
claims-reset-title = Скинути, хто є хто?
claims-reset-body = Кожен учасник знову підтверджує, хто він.
claims-reset-first = Спершу скинь, хто є хто
claims-unsynced = Очікування синхронізації
claims-readable = Хто є хто знову можна прочитати
rotation-sealed =
    { $count ->
        [one] { $shown } запис зашифровано наново
        [few] { $shown } записи зашифровано наново
        [many] { $shown } записів зашифровано наново
       *[other] { $shown } запису зашифровано наново
    }
rotation-done-title = Новий ключ діє
rotation-done-removed = { $name } більше не входить до проєкту.
rotation-done-rotated = Ключ проєкту змінено.
rotation-done-boxed =
    { $count ->
        [0] Ключ не надіслано автоматично жодному іншому учаснику.
        [one] Ключ автоматично надіслано { $count } учаснику.
        [few] Ключ автоматично надіслано { $count } учасникам.
        [many] Ключ автоматично надіслано { $count } учасникам.
       *[other] Ключ автоматично надіслано { $count } учасникам.
    }
rotation-new-link =
    { $count ->
        [0] Нове посилання на проєкт
        [one] Нове посилання для надсилання · { $count } людина без облікового запису
        [few] Нове посилання для надсилання · { $count } людини без облікового запису
        [many] Нове посилання для надсилання · { $count } людей без облікового запису
       *[other] Нове посилання для надсилання · { $count } людини без облікового запису
    }
rotation-link-renewed = Посилання успішно оновлено.
security-securing = Захищаємо…
login-securing-finish = Заверши на використаному пристрої.
login-securing-recovery = Використати ключ відновлення
login-securing-reset = Скинути пароль
security-recovery-check = Перевірити
fault-title = Проблема із сервером
fault-waiting = Очікування
fault-ask-link = Попросити посилання
fault-replace-keys = Замінити ключі
fault-ask-message = Можеш ще раз надіслати посилання на «{ $name }»?
fault-to-redo = Повторити
fault-redo-remove = Прибрати: { $name }
manifest-key-change = Ключ змінюється
manifest-member-check = Очікуємо учасника
history-key-changed = Ключ проєкту змінено
history-member-removed = { $name } більше не входить до проєкту
history-claim-converted = Зв’язок з обліковим записом оновлено: { $name }
project-rotated-row-hint = Ключ змінено. Попроси нове посилання.

## Settings and Friends redesign (docs/plans/friends-settings-redesign.md)
settings-group-sharing = Спільний доступ
settings-group-help = Довідка та інформація
settings-recovery-key-created = Створено
settings-recovery-key-missing = Треба створити
settings-recovery-key-replacing = Заміна очікує
settings-password = Пароль
settings-recovery-key-footnote = Без ключа відновлення забутий пароль стирає твої уподобання, платіжні реквізити й коди друзів.
erase-device-row = Очистити цей пристрій
erase-device-row-hint = Виходить із облікового запису й видаляє дані, збережені на цьому пристрої.
account-delete-hint = Негайно й остаточно.
settings-open-source = Відкритий код, AGPL-3.0
settings-upsell-short = Без облікового запису твої проєкти залишаються на цьому пристрої. З ним вони всюди з тобою, зашифровані.
settings-locked-group = З обліковим записом
settings-locked-payment-short = Бачать ті, хто тобі винен
payment-methods-title = Способи оплати
payment-methods-row-hint = Спільні з друзями
payment-methods-intro = Спільні з друзями. Зашифровано твоїм обліковим записом.
payment-methods-footnote = Спосіб оплати доступний (макс. 20) учасникам твоїх проєктів на вкладці Розрахунок.
payment-method-shared-pill = Спільний
payment-method-share-groups = Поділитися у своїх групах
payment-method-label-optional = Назва (необов’язково)
payment-method-delete-confirm-title = Видалити цей спосіб оплати?
payment-method-delete-confirm-message = { $name } більше не показуватиметься у твоїх проєктах.
payment-methods-empty-title = Немає способу оплати
payment-methods-empty-body = Додай свій IBAN або платіжний застосунок: його побачать ті, хто тобі винен.
payment-method-masked = { $kind }, що закінчується на { $last }
friends-to-check = Перевірити
friends-code-changed-row = Його код змінився
friends-own-code = Твій код безпеки
friends-own-code-hint = Друзі бачать цей код, коли відкривають твою сторінку. Якщо в них він такий самий, вони справді запрошують тебе.
friends-received = Отримані
friends-received-on = Отримано { $date }
friends-pending = Очікує
friends-from-project = З проєкту
friends-accept-label = Прийняти запит від { $email }
friends-decline-label = Відхилити запит від { $email }
friends-send = Надіслати
friends-sent-hint = Ще немає облікового запису? Повідом: повідомлення запрошує зареєструватися з цією адресою.
friends-add-shares = Ця людина побачить твоє ім’я та адресу: { $name }, { $email }
friends-shared-projects = Спільні проєкти
friends-shared-count = { $count ->
    [one] { $count } спільний проєкт
    [few] { $count } спільні проєкти
    [many] { $count } спільних проєктів
   *[other] { $count } спільного проєкту
}
friends-shared-all = Показати всі
friends-name-pending = Ще немає імені
settings-name-title = Твоє ім’я
name-shared-hint = Друзі бачать це ім’я
name-not-shown = Це ім’я неможливо показати. Зміни його.
friends-mail-checkbox = Також надіслати запрошення електронною поштою
friends-mail-helper = Електронний лист не має наскрізного шифрування і буде оброблений нашим провайдером. Твоя адреса з’явиться в надісланому листі.
friends-mail-learn-more = Докладніше
friends-sent-mail-hint = Counted надішле лист на цю адресу, якщо вона нещодавно не отримувала запрошення і не відмовилася від них.
friends-sent-private-hint = Ніщо не вийшло за межі шифрування.
friends-add-another = Додати ще когось
unsubscribe-title = Листи із запрошеннями
unsubscribe-body = Зупинити всі листи із запрошеннями від Counted на цю адресу? Друзі все одно зможуть запросити тебе в застосунку.
unsubscribe-kept = Щоб цей вибір діяв, Counted зберігає відбиток адреси, ніколи саму адресу.
unsubscribe-confirm = Ніколи не надсилати мені запрошень поштою
unsubscribe-done = Готово. Counted більше не надсилатиме листів із запрошеннями на цю адресу.
friends-their-code = Його код безпеки
friends-code-compare-hint = Прочитайте його разом. Він має бачити той самий код угорі своєї сторінки Друзі.
friends-no-key-hint = Ще не готово: його ключ створиться, коли він наступного разу відкриє Counted. Доти ти не можеш його запросити.
friends-remove-row = Видалити з моїх друзів
friends-new-code = Новий код
friends-key-changed-hint-short = Перевірте цей код разом, поза цим застосунком. Доти запрошення з ним заблоковані.
friends-kem-changed-title = Його ключ замінено
friends-kem-changed-body = Постквантова частина його ключа змінилася, а код ні. Захист облікового запису змінює обидва, тож хтось міг підмінити цей ключ. Запрошення з ним залишаються заблокованими.
friends-kem-changed-hint = Можеш видалити його, а потім надіслати новий запит: його ключ буде закріплено знову.
friends-key-unsigned-body = Його ключі не відповідають його коду. Запрошення з ним залишаються заблокованими.
friends-compare-again = Порівняй ще раз
friends-verified = Перевірено
friends-verified-hint = Кожна зміна ключа попросить тебе порівняти ще раз.
friends-qr = QR-код
friends-qr-scan = Скануй його QR
friends-qr-match = Коди збігаються
friends-qr-mark = Позначити перевіреним
friends-qr-mismatch = Коди різні
friends-qr-none = Код не знайдено
friends-pending-sheet = Запит надіслано, очікує.
friends-withdraw-row = Скасувати запит
friends-empty-title = Друзів ще немає
friends-empty-body = Додай когось за електронною поштою, а потім запроси в проєкт без посилання.
friends-requests-empty-title = Запитів немає
friends-requests-empty-body = Тут з’являються отримані й надіслані запити.
friends-code-hidden = Твій код приховано.
friends-code-hidden-body = Ключ, наданий для твого облікового запису, не відповідає цьому пристрою. Запрошення тут вимкнено.

### Link preview

share-preview-title = Наші витрати в Counted
share-preview-description = Відкрий посилання, щоб побачити витрати й хто кому скільки винен. Без облікового запису, зашифровано на твоєму пристрої.

### Currency names

currency-EUR = Євро
currency-AED = Дирхам ОАЕ
currency-AFN = Афганський афгані
currency-ALL = Албанський лек
currency-AMD = Вірменський драм
currency-AOA = Ангольська кванза
currency-ARS = Аргентинський песо
currency-AUD = Австралійський долар
currency-AWG = Арубський флорин
currency-AZN = Азербайджанський манат
currency-BAM = Конвертована марка Боснії і Герцеговини
currency-BBD = Барбадоський долар
currency-BDT = Бангладеська така
currency-BHD = Бахрейнський динар
currency-BIF = Бурундійський франк
currency-BMD = Бермудський долар
currency-BND = Брунейський долар
currency-BOB = Болівійський болівіано
currency-BRL = Бразильський реал
currency-BSD = Багамський долар
currency-BTN = Бутанський нгултрум
currency-BWP = Ботсванська пула
currency-BYN = Білоруський рубль
currency-BZD = Белізький долар
currency-CAD = Канадський долар
currency-CDF = Конголезький франк
currency-CHF = Швейцарський франк
currency-CLP = Чилійський песо
currency-CNY = Китайський юань
currency-COP = Колумбійський песо
currency-CRC = Костариканський колон
currency-CUP = Кубинський песо
currency-CVE = Ескудо Кабо-Верде
currency-CZK = Чеська крона
currency-DJF = Джибутійський франк
currency-DKK = Данська крона
currency-DOP = Домініканський песо
currency-DZD = Алжирський динар
currency-EGP = Єгипетський фунт
currency-ERN = Еритрейська накфа
currency-ETB = Ефіопський бир
currency-FJD = Фіджійський долар
currency-FKP = Фунт Фолклендських островів
currency-GBP = Англійський фунт
currency-GEL = Грузинський ларі
currency-GHS = Ганський седі
currency-GIP = Гібралтарський фунт
currency-GMD = Гамбійський даласі
currency-GNF = Гвінейський франк
currency-GTQ = Гватемальський кетсаль
currency-GYD = Гаянський долар
currency-HKD = Гонконгський долар
currency-HNL = Гондураська лемпіра
currency-HTG = Гаїтянський гурд
currency-HUF = Угорський форинт
currency-IDR = Індонезійська рупія
currency-ILS = Ізраїльський новий шекель
currency-INR = Індійська рупія
currency-IQD = Іракський динар
currency-IRR = Іранський ріал
currency-ISK = Ісландська крона
currency-JMD = Ямайський долар
currency-JOD = Йорданський динар
currency-JPY = Японська єна
currency-KES = Кенійський шилінг
currency-KGS = Киргизький сом
currency-KHR = Камбоджійський рієль
currency-KMF = Коморський франк
currency-KPW = Північнокорейський вон
currency-KRW = Південнокорейський вон
currency-KWD = Кувейтський динар
currency-KYD = Долар Кайманових островів
currency-KZT = Казахстанський тенге
currency-LAK = Лаоський кіп
currency-LBP = Ліванський фунт
currency-LKR = Шрі-ланкійська рупія
currency-LRD = Ліберійський долар
currency-LSL = Лесотський лоті
currency-LYD = Лівійський динар
currency-MAD = Марокканський дирхам
currency-MDL = Молдовський лей
currency-MGA = Малагасійський аріарі
currency-MKD = Македонський денар
currency-MMK = Кʼят Мʼянми
currency-MNT = Монгольський тугрик
currency-MOP = Патака Макао
currency-MRU = Мавританська угія
currency-MUR = Маврикійська рупія
currency-MVR = Мальдівська руфія
currency-MWK = Малавійська квача
currency-MXN = Мексиканський песо
currency-MYR = Малайзійський рингіт
currency-MZN = Мозамбіцький метикал
currency-NAD = Намібійський долар
currency-NGN = Нігерійська найра
currency-NIO = Нікарагуанська кордоба
currency-NOK = Норвезька крона
currency-NPR = Непальська рупія
currency-NZD = Новозеландський долар
currency-OMR = Оманський ріал
currency-PAB = Панамське бальбоа
currency-PEN = Перуанський новий сол
currency-PGK = Кіна Папуа-Нової Ґвінеї
currency-PHP = Філіппінський песо
currency-PKR = Пакистанська рупія
currency-PLN = Польський злотий
currency-PYG = Парагвайський гуарані
currency-QAR = Катарський ріал
currency-RON = Румунський лей
currency-RSD = Сербський динар
currency-RUB = Російський рубль
currency-RWF = Руандійський франк
currency-SAR = Саудівський ріал
currency-SBD = Долар Соломонових Островів
currency-SCR = Сейшельська рупія
currency-SDG = Суданський фунт
currency-SEK = Шведська крона
currency-SGD = Сінгапурський долар
currency-SHP = Фунт острова Святої Єлени
currency-SLE = Леоне Сьєрра-Леоне
currency-SOS = Сомалійський шилінг
currency-SRD = Суринамський долар
currency-SSP = Південносуданський фунт
currency-STN = Добра Сан-Томе і Прінсіпі
currency-SVC = Сальвадорський колон
currency-SYP = Сирійський фунт
currency-SZL = Свазілендський лілангені
currency-THB = Таїландський бат
currency-TJS = Таджицький сомоні
currency-TMT = Туркменський манат
currency-TND = Туніський динар
currency-TOP = Тонганська паанга
currency-TRY = Турецька ліра
currency-TTD = Долар Тринідаду і Тобаго
currency-TWD = Новий тайванський долар
currency-TZS = Танзанійський шилінг
currency-UAH = Українська гривня
currency-UGX = Угандійський шилінг
currency-USD = Долар США
currency-UYU = Уругвайський песо
currency-UZS = Узбецький сум
currency-VES = Венесуельський болівар
currency-VND = Вʼєтнамський донг
currency-VUV = Вануатський вату
currency-WST = Самоанська тала
currency-XAF = Центральноафриканський франк
currency-XCD = Східнокарибський долар
currency-XCG = Caribbean Guilder
currency-XOF = Західноафриканський франк
currency-XPF = Французький тихоокеанський франк
currency-YER = Єменський ріал
currency-ZAR = Південноафриканський ранд
currency-ZMW = Замбійська квача
currency-ZWG = Zimbabwe Gold
badges-title = Мої значки
badges-row-count = { $earned } з { $total }
badges-collection = Моя колекція
badges-family-discovery = Відкриття
badges-family-security = Безпека
badges-family-together = Разом
badges-family-personal = Мої витрати
badges-show = Показувати значки
badges-show-hint = Колекція та повідомлення «Значок отримано»
badges-private = Ніхто інший не бачить цих значків. Вони обчислюються на твоєму пристрої й нічого не відкривають.
badges-earned-toast = Значок отримано: { $name }.
badges-earned-on = Отримано { $date }
badges-locked = Ще не отримано
badge-premier-ticket = Перший чек
badge-premier-ticket-how = Відскануй чек, щоб заповнити витрату.
badge-touriste = Подорож
badge-touriste-how = Додай витрату у валюті, відмінній від валюти проєкту, наприклад у Мої витрати.
badge-recurrent = Повторення
badge-recurrent-how = Створи регулярну витрату.
badge-demenagement = Переїзд
badge-demenagement-how = Імпортуй проєкт із Tricount.
badge-archiviste = Архів
badge-archiviste-how = Експортуй проєкт у CSV або JSON.
badge-hors-ligne = Офлайн
badge-hors-ligne-how = Зміни проєкт без з’єднання: зміну буде надіслано, щойно ти знову будеш онлайн.
badge-sur-mesure = На замовлення
badge-sur-mesure-how = Створи власну категорію.
badge-cle-de-secours = Резервний ключ
badge-cle-de-secours-how = Збережи ключ відновлення: з ним ти повернеш проєкти, якщо забудеш пароль.
badge-code-verifie = Код перевірено
badge-code-verifie-how = Підтвердь код безпеки друга після зміни ключа.
badge-cle-changee = Ключ змінено
badge-cle-changee-how = Зміни перший ключ проєкту.
badge-a-plusieurs = У компанії
badge-a-plusieurs-how = Хтось приєднується до одного з твоїх проєктів із власного облікового запису.
badge-premier-ami = Перша дружба
badge-premier-ami-how = Додай когось у друзі.
badge-coordonnees-partagees = Дані поширено
badge-coordonnees-partagees-how = Поділися способом оплати з друзями.
badge-premier-budget = Перший бюджет
badge-premier-budget-how = Встанови бюджет у Мої витрати.
badge-budget-tenu = Бюджет дотримано
badge-budget-tenu-how = Цілий місяць тримайся в межах усіх бюджетів у Мої витрати.
badges-shown = Показаний значок
badges-shown-none = Немає
badges-shown-hint = Видно іншим учасникам твоїх спільних проєктів. Типово немає.
badge-premiere-heure = З перших днів
badge-premiere-heure-how = Обліковий запис створено до 1 січня 2027 р.
badge-anniversaire = Річниця
badge-anniversaire-how = Років у Counted: { $years }
badge-shown-note = Він нічого не каже про надійність людини й не дає жодних прав у проєкті.
members-title = Учасники
members-hint = Торкнися значка, щоб побачити подробиці.
members-add = Додати
members-share-link = Поділитися посиланням
members-add-confirm = Додати { $count }
members-added = { $count ->
    [one] Учасника додано
    [few] { $count } учасники додано
    [many] { $count } учасників додано
   *[other] { $count } учасника додано
}
members-add-friend = Друг

# First project (docs/plans/onboarding-ux.md)
onboarding-question = З чого почати?
onboarding-share = Ділитися з друзями
onboarding-track = Стежити за своїми витратами
personal-signedout-title = Твої витрати, лише для тебе
personal-signedout-line = У безкоштовному зашифрованому обліковому записі.
personal-signedout-login = У мене вже є обліковий запис
me-sign-in-title = Увійди ще раз
me-sign-in-line = Щоб відкрити свої витрати на цьому пристрої.
me-restart = Почати заново
add-project-currency-fixed = Фіксується під час створення.
add-project-next = Далі
add-project-people-title = Учасники
add-project-me-placeholder = Твоє ім’я
participants-with = З
participants-guest-name = Ім’я
participants-from-friends = З моїх друзів
project-invite-title = Запроси учасників

santa-title-tag = Таємний Санта: безкоштовне жеребкування без email · Counted
santa-meta-description = Організуй Таємного Санту за 2 хвилини: безкоштовне жеребкування без акаунта й email, пари, яких уникати, і окреме посилання для кожного.
santa-h1 = Організатор Таємного Санти
santa-subtitle = Безкоштовне жеребкування імен за 2 хвилини.
santa-chip-no-email = Без email
santa-chip-no-account = Без акаунта
santa-chip-nothing-stored = Нічого не зберігається
santa-app-link = Застосунок
santa-step-event = 1 · Подія
santa-step-people = 2 · Учасники
santa-step-draw = 3 · Жеребкування
santa-event-name = Назва
santa-event-name-placeholder = Сімейне Різдво
santa-event-date = Дата
santa-event-budget = Бюджет
santa-event-budget-placeholder = 1000 ₴
santa-rules = Правила для всіх
santa-optional = (необов’язково)
santa-rule-main = Своїми руками
santa-rule-occasion = Можна вживане
santa-rule-devine = Вгадай, хто що подарував
santa-rule-emballage = Багаторазове пакування
santa-rule-mot = Додай коротку записку
santa-rule-other = Ще щось? (напр. тема: ретро)
santa-next = Далі
santa-back = Назад
santa-local-note = Ніщо не залишає твій браузер: жеребкування відбувається на твоєму пристрої.
santa-organiser-in = Я теж беру участь
santa-organiser-name = Твоє ім’я
santa-me = (я)
santa-add-person = Додай ім’я
santa-add = Додати
santa-remove = Видалити { $name }
santa-pairs = Пари, яких уникати
santa-pairs-hint = Ці двоє не витягнуть одне одного.
santa-pair = { $a } і { $b }
santa-pair-add = Додати
santa-pair-remove = Видалити цю пару
santa-min-people = Мінімум учасників: { $count }.
santa-problem-event = Дай події назву.
santa-problem-name = Бракує імені.
santa-problem-few = Потрібно щонайменше 4 людини.
santa-problem-many = Не більше 50 людей.
santa-problem-same = Двоє людей мають однакове ім’я.
santa-problem-no-draw = Жеребкування неможливе: прибери одну з пар, яких уникати.
santa-kind = Яке жеребкування?
santa-kind-secret = Таємне
santa-kind-revealed = Усе відкрито
santa-per-person = Скільки людей обдаровує кожен
santa-one-person = 1 людина
santa-two-people = 2 людини
santa-summary = Учасників: { $count }
santa-draw = Витягнути імена
santa-drawn = Імена витягнуто
santa-drawn-text = Жеребкування завершено, тепер можеш надіслати кожному його посилання.
santa-see-mine = Побачити своє
santa-share = Поділитися
santa-copy = Копіювати посилання для { $name }
santa-sent = Надіслано
santa-copied = Посилання скопійовано.
santa-links-note = Посилання залишаються в цьому браузері. Повернися на цю сторінку, щоб надіслати їх знову.
santa-redraw = Провести знову
santa-redraw-warning = Уже надіслані посилання показуватимуть старе жеребкування. Торкнися ще раз, щоб підтвердити.
santa-new = Нове жеребкування
santa-share-message = { $name }, ось твоє посилання на Таємного Санту «{ $event }». Якщо не відкривається, відкрий його в браузері.
santa-you-give = { $name }, ти обдаровуєш
santa-and = { $a } і { $b }
santa-keep-secret = Тримай у секреті! Це посилання твоє, не пересилай його.
santa-all-pairs = Хто кому дарує
santa-cta-title = Ділите рахунок за вечерю?
santa-cta-text = Counted веде рахунки.
santa-cta = Дізнатися
santa-organise-mine = Організувати своє жеребкування
santa-bad-link = Це посилання неповне. Попроси його ще раз в організатора.
santa-how = Як це працює
santa-how-1-title = Додай імена
santa-how-1 = І пари, яких уникати, якщо треба. Щонайменше 4 людини.
santa-how-2-title = Проведи жеребкування
santa-how-2 = Таємне або все відкрито. Кожен обдаровує 1 або 2 людей.
santa-how-3-title = Надішли посилання
santa-how-3 = Через WhatsApp, SMS чи як завгодно. Кожен бачить лише своє.
santa-faq = Питання
santa-faq-email-q = Чи потрібна електронна адреса?
santa-faq-email-a = Ні. Ти сам надсилаєш посилання через будь-який месенджер.
santa-faq-organiser-q = Чи може організатор брати участь?
santa-faq-organiser-a = Так. Його екран показує йому лише його результат.
santa-faq-seen-q = Що ви бачите з нашого жеребкування?
santa-faq-seen-a = Нічого. Жеребкування відбувається у твоєму браузері, а кожен результат передається в посиланні, яке наш сервер ніколи не отримує.
santa-faq-lost-q = А якщо я загублю посилання?
santa-faq-lost-a = Вони зберігаються 30 днів у браузері, де провели жеребкування. Інакше проведи його знову.
santa-pair-start = Пара, яку уникати
santa-you = (ти)
santa-intro = Жеребкування для твого обміну подарунками за 2 хвилини. Кожен отримує своє посилання й дізнається, кого обдаровує.
santa-tick-free = Безкоштовно, без акаунта, без email-адреси
santa-tick-pairs = Пари, яких уникати: пара ніколи не витягне одне одного
santa-tick-private = Жеребкування відбувається у твоєму браузері: ми нічого не бачимо
santa-banner-title = Різдвяну вечерю ділите на всіх?
santa-banner-text = Counted ділить рахунки між друзями. Зашифровано, безкоштовно.
santa-banner-cta = Познайомся з Counted
santa-nav-features = Можливості
santa-nav-guides = Посібники
santa-nav-help = Довідка
santa-open-app = Відкрити застосунок
santa-copied-mark = Скопійовано
santa-copy-short = Копіювати
widget-pick = Обери проєкт
widget-pick-action = Обрати
widget-gone = Проєкт недоступний
widget-new-month = Новий місяць
widget-open = Відкрити
widget-sheet-title = Віджет
widget-hide-amounts = Сховати суми
widget-amounts-hidden = Суми приховано
widget-you = Ти
widget-pays-next = платить
widget-more =
    { $count ->
        [one] +{ $count } учасник
        [few] +{ $count } учасники
        [many] +{ $count } учасників
       *[other] +{ $count } учасника
    }
widget-owes-you = { $name } має тобі віддати
widget-you-owe = Маєш віддати: { $name }
widget-list-empty = Немає проєктів
widget-label-balance = Баланс проєкту
widget-label-list = Мої проєкти
app-fault-title = Counted більше не відповідає
app-fault-reload = Перезавантажити
boot-old-title = Цей браузер застарий для Counted
boot-old-continue = Усе одно продовжити
engine-old-title = Онови Android System WebView, щоб користуватися Counted
error-certificate = Не вдається встановити безпечне з’єднання. Перевір дату й час на телефоні або спробуй іншу мережу.
undo = Відмінити
category-group-with = Згрупувати з…
category-group-title = Згрупувати «{ $name }»
category-group-confirm = Згрупувати
category-group-joined = «{ $name }» рахується разом із «{ $parent }»
category-group-count =
    { $count ->
        [one] { $count } категорія
        [few] { $count } категорії
        [many] { $count } категорій
       *[other] { $count } категорії
    }
category-group-head = головна
category-group-about = Про групування
category-group-about-body = Категорії групуються лише в статистиці. Проєкти зберігають свої назви.
category-group-separate = Відокремити
category-group-separate-name = Відокремити «{ $name }»
category-group-separate-all = Відокремити всі
category-group-separated = «{ $name }» відокремлено
category-group-separated-all =
    { $count ->
        [one] { $count } категорію відокремлено
        [few] { $count } категорії відокремлено
        [many] { $count } категорій відокремлено
       *[other] { $count } категорії відокремлено
    }
category-group-counted = рахується разом із «{ $name }»
category-group-counted-title = В «Усі проєкти» рахується разом із
category-group-only-you = Це бачиш тільки ти
charts-own-projects =
    { $count ->
        [one] { $count } проєкт
        [few] { $count } проєкти
        [many] { $count } проєктів
       *[other] { $count } проєкти
    }
bulk-select = Вибрати
bulk-selected = Вибрано: { $count }
bulk-all = Усі
bulk-none = Жодної
bulk-category-title = Категорія · { $count }
bulk-category-done =
    { $count ->
        [one] { $count } витрата · { $category }
        [few] { $count } витрати · { $category }
        [many] { $count } витрат · { $category }
       *[other] { $count } витрати · { $category }
    }
