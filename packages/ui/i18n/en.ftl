# English - the fallback locale.
#
# This file must be COMPLETE. Every other locale falls back to it per message, so a key missing
# here is the only kind a user ever sees as a raw key. Keys are kebab-case and page-prefixed.

### Common

loading = Loading…
cancel = Cancel
discard-title = Discard changes?
discard-message = What you entered will be lost.
discard = Discard
confirm = Confirm
retry = Try again
delete = Delete
back = Back
language = Language
theme = Theme
theme-light = Light
theme-dark = Dark
theme-system = System
theme-hint-device = Saved on this device only.
theme-hint-system = Follows this device's appearance.

### Navigation

nav-main = Main navigation
nav-projects = Projects
nav-charts = Statistics
nav-settings = Settings
nav-personal = Personal
nav-friends-requests = { $count ->
    [one] { $count } request
   *[other] { $count } requests
}
nav-friends-codes = { $count ->
    [one] { $count } code to check
   *[other] { $count } codes to check
}
settings-waiting = to finish
dock-notice-title = The bottom bar is changing
dock-notice-personal = Personal tab
dock-notice-friends = Friends tab
dock-notice-charts = At the top of Projects and of each project
dock-notice-settings = At the top right of Projects

### Connectivity

offline-banner = Offline
offline-pending =
    { $count ->
        [one] { $count } pending
       *[other] { $count } pending
    }

# The queued write could not be replayed because what it targets is gone. One message per verb
# rather than an interpolated noun: languages inflect the surrounding words differently.
sync-conflict-edit = Conflict: editing “{ $name }” failed (item deleted). Skipped.
sync-conflict-other = Conflict: the operation on “{ $name }” failed (item deleted). Skipped.
sync-error = Sync error: { $reason }
sync-held = The change to “{ $name }” could not be sent. It stays on this device.
sync-held-unnamed = A change could not be sent. It stays on this device.
sync-storage-full = This device's storage is full: syncing stopped. Your changes stay here and will be sent later.
queue-not-saved = This change could not be saved on this device. Nothing was changed.
unsent-title = Unsent changes
unsent-row-hint = These changes can't be sent from this device for now. They stay here until they can be sent, or until you discard them.
unsent-body = Tap a change to discard it.
unsent-body-choice = Tap a change to see it or discard it.
unsent-unnamed = Unnamed change
unsent-discard-title = Discard this change?
unsent-discard-message = It will be deleted from this device and never sent.
unsent-discard-failed = This change could not be discarded: this device's storage is full.
choice-toast = Your change to “{ $name }” could not be sent: it needs your choice.
choice-toast-unnamed = A change could not be sent: it needs your choice.
choice-badge = Needs your choice
choice-unsent-waiting = Waiting for your choice
choice-unsent-discard-only = Can only be discarded
choice-kind-edit = Expense edit
choice-kind-delete = Expense deletion
choice-kind-add = New expense
choice-kind-project = Project change
choice-conflict-title = What do you want to keep?
choice-conflict-body = The same thing was changed on the project before your change could be sent. For each part, choose what to keep. Until then, your change stays on this device.
choice-part-money = Amount and split
choice-part-project = Name and description
choice-part-newer = This part can’t be shown here. Update the app to choose for it.
choice-theirs = On the project now
choice-theirs-by = Changed by { $name }
choice-mine = Yours
choice-keep-mine = Keep mine
choice-keep-theirs = Keep what’s on the project
choice-keep-theirs-hint = Your change to this part will be discarded.
choice-pick-each = Choose what to keep for each part.
choice-apply = Apply my choices
choice-discard-mine = Discard my change
choice-changed-again = This expense was changed again on the project since your choice. Choose again.
choice-gone-title = This expense was deleted
choice-gone-body = It was deleted before your change could be sent, and it stays deleted. If you still need it, copy what you entered or add a new expense.
choice-gone-new-title = This expense could not be added
choice-gone-new-body = Its project was deleted, or you’re no longer part of it. If you still need it, copy what you entered.
choice-gone-project-title = This project was deleted
choice-gone-project-body = It was deleted before your change could be sent, and it stays deleted. Here is the project as this device saw it, with your change.
choice-entered = What you entered
choice-copy-all = Copy everything
choice-copy-value = Copy this value
choice-discard = Discard this change
choice-remove-title = This expense was changed
choice-remove-body = It was changed on the project before your deletion could be sent. Here is the expense as it is now.
choice-remove-keep = Keep the expense
choice-remove-anyway = Delete anyway
choice-remove-confirm-title = Delete this expense?
choice-remove-confirm-body = This deletion is waiting for your confirmation. Here is the expense as it is now.
choice-move-body = It was changed on the project before your move could be sent. Nothing was moved. Here is the expense as it is now. If you move it anyway, that change will be lost.
choice-move-cancel = Cancel the move
choice-move-anyway = Move anyway
choice-moved-body = It was copied to “{ $project }”, then changed here before it could be removed from this project. For now it is in both projects. Here is this project's one as it is now. If you move it anyway, that change will be lost.
choice-part-status = Status
choice-on-device = On this device
choice-on-device-body = This change is waiting for your confirmation. For each part, choose what to keep. Until then, your change stays on this device.
choice-unreadable-expense = This expense can't be checked right now. Try again once you're connected.
choice-unreadable-project = This project can't be checked right now. Try again once you're connected.
choice-nothing-left = There was nothing left to discard: this change was already sent or discarded.

### Errors
#
# Keyed off the constants in `shared::errors`, which the server returns verbatim. Anything
# unrecognised renders `error-generic`, so raw server text never reaches the DOM.

error-network = Can’t reach the server. Check your internet connection.
error-rate-limited = The server is busy. Try again in a moment.
error-generic = Something went wrong. Please try again.

error-invalid-email = That email address isn’t valid.
error-invalid-password = That password isn’t valid.
error-password-too-short = Your password must be at least 12 characters.
error-client-outdated = This version of the app is outdated. Please update it to sign in.
error-invalid-link = This link isn’t valid.
error-batch-too-large = Too many items at once.
error-payers-required = Select at least one payer.
error-debtors-required = Select at least one person who owes.
error-duplicate-participant = A participant appears twice on the same side.
error-participant-not-in-project = That participant isn’t part of this project.
error-too-many-participants = Too many participants for one expense.
error-invalid-credentials = Incorrect email or password.
error-unauthenticated = Sign in to do that.
error-email-not-verified = Your email address isn’t verified yet.
error-project-not-found = This project no longer exists.
error-expense-not-found = This expense no longer exists.
error-storage-full = Storage is full: this project's key could not be saved on this device. Keep its share link.
error-user-not-found = This participant no longer exists.
error-tricount-not-found = Tricount not found, or its API returned an error.
error-too-many-members = This project has reached its limit of members.
error-identity-taken = Another account has already claimed this participant.
error-claim-proof-invalid = This device does not hold the project key, so it cannot claim a participant. Open the share link again.
error-user-has-payments = This participant has expenses in the project and can’t be removed.
error-resend-cooldown = Wait 60 seconds before asking for another email.
error-self-friend-request = You can’t add yourself as a friend.
error-not-a-friend = You can only invite people from your friends list.
error-friend-has-no-key = This friend hasn’t opened the latest version of the app yet. Ask them to sign in once, then try again.
error-friend-request-not-found = This friend request no longer exists.
error-invitation-not-found = This invitation no longer exists.
error-too-many-friend-requests = Too many friend requests for now. Try again tomorrow.
error-too-many-invitations = Too many pending invitations.
error-invalid-kdf-salt = Your encryption settings aren’t valid. Update the app and try again.
error-mixed-project-batch = Those participants aren’t all in the same project.
error-invalid-payload = This version of the app sent data the server couldn’t accept. Update it and try again.
error-invalid-public-key = Your encryption key isn’t valid. Update the app and try again.
error-display-name-stale = Your name was changed on another device. Try again.
error-payment-methods-stale = Your payment details were changed on another device. Reload and try again.

### Auth

field-email = Email
field-email-placeholder = you@example.com
field-password = Password
field-name = Name
field-name-placeholder = Jane Doe

login-title = Sign in
login-submit = Sign in
login-submitting = Signing in…
login-password-placeholder = Your password
login-no-account = Don’t have an account yet?
login-unverified = Your email address isn’t verified yet. Check your inbox, or send the link again.
login-maybe-unverified = Just signed up? Verify your address first with the link we emailed you, or send it again.
login-resend = Send the verification link again
login-resending = Sending…
login-resend-sent = Email sent - check your inbox.

register-submit = Create an account
register-submitting = Creating…
register-have-account = Already have an account?
register-password-placeholder = At least 12 characters
register-password-warning = Write your password down: we never see it and can’t give it back to you.
register-check-email-title = Check your email
register-email-sent = Email sent
register-email-sent-hint = Click the link in your inbox to activate your account.
# Split around an inline link - Fluent can’t embed a component, so each half is its own message.
register-not-received-prefix = Didn’t get it? Check your spam folder, or
register-sign-in-link = sign in
register-not-received-suffix = to send the link again.
register-terms-prefix = By creating an account you accept our
register-terms-link = terms of use
register-terms-and = and our
register-privacy-link = privacy policy
register-invited-title = A sharing request is waiting for you
register-invited-body = Create your account with the address that got the invitation: the request will show up there.
register-email-from-link = Filled in from the link: check it’s your address.
register-perks-title = With an account
register-perk-friends = Friends add you with your address
register-perk-payment = Share your payment details in one tap
register-continue-without = Continue without an account
register-continue-without-hint = The request waits 30 days: create an account with this address whenever you like.

settings-title = Settings
settings-preferences = Preferences
settings-preferences-local = Stored on this device.
settings-preferences-synced = Synced with your account, encrypted.
settings-anonymous-title = You are not signed in
settings-upsell-title = Your projects, on every device
settings-upsell-free = Free

account-logout = Sign out
account-logging-out = Signing out…
account-delete-title = Delete my account
account-delete-confirm-title = Delete account
account-delete-confirm-message = Your account, your sessions and your list of projects will be permanently deleted. Without your password, the encrypted data of a shared project becomes unreadable to you - this cannot be undone.
erase-device-title = Erase this device?
erase-device-body = The projects, their keys and the cache on this device will be erased, then your session will end. Your projects stay in your account: sign in again to get them back.
erase-device-checking = Checking that your projects are in your account…
erase-device-pending = Changes waiting to be sent: { $count }. Go back online, then try again.
erase-device-pending-unsent = Changes that can't be sent: { $count }. Discard them under Unsent changes, then try again.
erase-device-unreachable = Could not check that your projects are in your account. Check your connection, then try again.
erase-device-at-risk = These projects are not in your account and will be lost. To keep them, cancel and copy their link first:
erase-device-unconfirmed = A project created on this device has not been confirmed by the server. If it exists, only this device holds its key, and erasing loses it for good.
erase-device-unconfirmed-other-account = It was created under another account: to keep it, sign in with that account first.
erase-device-unfinished = Securing is not finished: once erased, this device can no longer finish it.
erase-device-confirm = Erase and sign out
erase-device-confirm-anyway = Erase anyway
erase-device-erasing = Erasing…

settings-payment-methods = Payment details
payment-method-kind = Method
payment-method-kind-other = Other
payment-method-label = Name
payment-method-label-placeholder = Main account
payment-method-value = Details
payment-method-value-placeholder = IBAN, phone number, username…
payment-method-add = Add
payment-method-deleted = Payment method deleted.
payment-method-value-required = Fill in the details of each payment method, or remove it.
payment-method-label-required = Give your custom method a name.
payment-method-too-long = That is too long - shorten it.
payment-method-invalid-characters = Remove any line breaks or invisible characters.
payment-method-limit = You can save up to { $max } payment methods.
payment-methods-saved = Payment details saved.
payment-methods-offline = Offline: you can't save right now.
payment-methods-stale = Your payment details were changed on another device. They have been reloaded - please try again.
payment-methods-key-missing = Sign in again to manage your payment methods.
payment-method-copy = Copy { $name }
payment-method-copied = Copied.
payment-method-copy-failed = Could not copy - select the text and copy it by hand.

verify-email-checking = Verifying your email address…
verify-email-welcome = Email verified - welcome to Counted!
verify-email-request-waiting = Email verified. A sharing request is waiting for you.
verify-email-back-to-login = Back to sign in
verify-email-intro = Enter your password to confirm this address is yours.
verify-email-submit = Verify my address
verify-email-link-damaged = This link looks incomplete. Open it again from the email, or copy it whole into your browser.
verify-email-link-dead = This link no longer works. It may have expired (links last 24 hours) or been replaced by a newer sign-up. Open the most recent email, or get a new link below.
verify-email-new-link = Get a new link

### Project status

project-archive = Archive
project-sheet-invite = Invite
project-sheet-recurring = Recurring
project-sheet-edit = Edit project
project-sheet-close = Close project
project-sheet-archive = Archive project
project-sheet-reopen = Reopen project
project-sheet-unarchive = Unarchive project
project-sheet-leave = Leave project

### Dates
#
# `date-long` owns the field ORDER, so each language can put the month where it belongs.
# fluent-rs ships no CLDR data, so its DATETIME builtin cannot do this.

date-long = { $month } { $day }, { $year }

month-1 = January
month-2 = February
month-3 = March
month-4 = April
month-5 = May
month-6 = June
month-7 = July
month-8 = August
month-9 = September
month-10 = October
month-11 = November
month-12 = December

month-short-1 = Jan
month-short-2 = Feb
month-short-3 = Mar
month-short-4 = Apr
month-short-5 = May
month-short-6 = Jun
month-short-7 = Jul
month-short-8 = Aug
month-short-9 = Sep
month-short-10 = Oct
month-short-11 = Nov
month-short-12 = Dec

### Actions

add = Add
create = Create
creating = Creating…
edit = Edit
duplicate = Duplicate
leave = Leave
close = Close
paste = Paste
join = Join
import = Import
importing = Importing…
field-description = Description
field-date = Date
date-today = Today
date-yesterday = Yesterday
field-optional = Optional

### Projects

projects-filter-active = Active
projects-filter-all = All
projects-count-label = Projects
projects-empty = No projects
projects-offline-banner = Offline data - reconnect to refresh.
demo-banner = Demo project - read-only.
demo-start-own = Start your own project
demo-badge = Demo
demo-bar = Everything is erased when you close this tab.
demo-leave = Exit demo
demo-preparing = Preparing your demo…
demo-failed = The demo could not be prepared.
demo-sign-in-blocked = Signing in is off in the demo. Leave it to sign in or create an account; your own projects are untouched.
projects-no-local-data = No local data
projects-no-local-data-hint = Sign in to load your projects for the first time.
projects-add = Add a project
projects-create = Create a project
projects-personal-expense = Personal expense
personal-expense-banner = Added to My expenses
personal-create-signup = Create an account
personal-default-name = My expenses
personal-start-line = Encrypted on your devices.
personal-start-action = Create My expenses
my-spending-prev-month = Previous month
my-spending-next-month = Next month
my-spending-spent = You spent
my-spending-groups = Groups
my-spending-income = Income
my-spending-balance = Month balance
my-spending-unconverted = Shares in another currency are left out until a rate is known.
my-spending-empty = Nothing this month
my-spending-empty-hint = Add an expense with +. Your shares in groups will show here automatically.
my-spending-share-of = of { $amount }
my-spending-uncounted = not counted
payer-you = you
expense-received-by = received by
counted-switch = Count in My expenses
counted-switch-on = On: your share adds to My expenses
counted-switch-off = Off: your share does not show in My expenses
counted-groups = Counted groups
counted-groups-intro = Your share in these groups adds to My expenses and the budgets.
counted-groups-converted = { $from }, converted to { $to }
counted-groups-encrypted = This choice is encrypted with your account and follows your devices.
counted-groups-empty = No group on this device yet.
counted-save-failed = This choice could not be saved. Try again.
budget-left = { $amount } left
budget-over = Over by { $amount }
budget-empty = No budget
budget-define = Set a budget
budget-sheet-title = Budget
budget-average = Avg. last 3 months: { $amount }
budget-month = Monthly budget
budget-per-day = about { $amount } a day
budget-month-start = Month starts on day
off-budget = Off budget
off-budget-undo = Back in the budget
budget-rollover = Carry what is left to next month
carry-spent = { $amount } counted
month-day = { $month } { $day }
budget-upcoming = Coming up
budget-by-category = By category
budget-ceilings =
    { $count ->
        [0] No ceiling
        [one] { $count } ceiling
       *[other] { $count } ceilings
    }
my-spending-groups-read = { $read } of { $total } groups included
budget-for = Budget for { $category }
budget-alert = Warn me at 80 %
budget-alert-hint = Worked out on this device
budget-invalid = Not an amount for { $category }.
budget-offline = Budgets can only be saved online. Reconnect and try again.
budget-alert-near = { $category }: { $percent } % of this month’s budget
budget-alert-over = { $category }: this month’s budget is exceeded
budget-total-near = { $percent } % of this month’s budget
budget-total-over = This month’s budget is exceeded
my-spending-search-summary =
    { $count ->
        [one] { $count } result
       *[other] { $count } results
    } · { $total } · personal and groups, all months
projects-join = Join a project
projects-import-tricount = Import from Tricount
project-actions = Project actions

status-ongoing = Ongoing
status-closed = Closed
status-archived = Archived

nav-help = Help
nav-privacy = Privacy policy
nav-terms = Terms of use
nav-legal = Legal notice

leave-project-title = Leave the project?
leave-project-message = You will lose access from this device. If no member is left, the project and all its expenses are permanently deleted.
leave-project-unsent = Changes waiting to be sent: { $count }. Leaving the project deletes them from this device.

add-project-title = New project
add-project-name-label = Project name
add-project-name-placeholder = My trip, Flatshare 2024…
add-project-participants = Participants
add-project-offline = You can’t create a project offline. Reconnect and try again.
add-project-name-required = The project needs a name.
add-project-recovered = A project you created earlier, “{ $name }”, has just been recovered. Check it before creating another one.
project-still-confirming = A project you just created is still being confirmed. Try again in two minutes.

join-link-label = Share link
join-link-hint = The link carries the decryption key - copy all of it.
join-invalid-link = That link isn’t valid. Paste the whole share link, including the part after the #.
join-wrong-project = That link is for a different project.

import-tricount-link-label = Tricount link or key
import-tricount-key-required = Enter a Tricount link or key.
import-tricount-unimportable = Nothing was imported: this Tricount has members with a Tricount account, or amounts that don't add up (entries affected: { $count }).
projects-import = Import a project
import-from-tricount = From Tricount
import-from-file = From a .json file
import-paste = Paste from the clipboard
import-privacy = Read on this device. Each expense is encrypted before it is sent: the server cannot read it.
import-no-file = No file yet?
import-copy-prompt = Copy the prompt for an AI assistant
import-guide = Format guide (in English)
import-assistant-hint = Paste the prompt into the conversation, then your expenses. The assistant reads everything: replace names with initials if you prefer.
import-prompt-copied = Prompt copied
import-check-title = Check the import
import-new-project = { $currency } · new project
import-export-copy = { $currency } · copy of a Counted export
import-participants = { $count ->
    [one] 1 participant
   *[other] { $count } participants
}
import-balances = Balances after the import · { $count ->
    [one] 1 participant
   *[other] { $count } participants
}
import-see-all = See the { $count } others
import-count-expense = { $count ->
    [one] 1 expense
   *[other] { $count } expenses
}
import-count-transfer = { $count ->
    [one] 1 transfer
   *[other] { $count } transfers
}
import-count-gain = { $count ->
    [one] 1 gain
   *[other] { $count } gains
}
import-no-entries = No expenses
import-period = { $from } to { $to }
import-converted = Converted from { $currencies }
import-inferred-categories = { $count ->
    [one] 1 expense will get a category from its name.
   *[other] { $count } expenses will get a category from their name.
}
import-cents-adjusted = { $count ->
    [one] 1 split was adjusted by a cent.
   *[other] { $count } splits were adjusted by a cent.
}
import-legacy-negatives = { $count ->
    [one] 1 entry keeps a negative amount, as an older version of Counted wrote it.
   *[other] { $count } entries keep a negative amount, as an older version of Counted wrote them.
}
import-export-lost = Not carried over: recurring expenses (the ones already created are kept), custom or renamed categories, the emoji and budgets, who claimed which participant, who added each expense. The server cannot read the copy, only guess that it repeats an existing project.
import-removed-unknown = This export comes from an older version: removed participants come back as participants.
import-compare = Compare with your own accounts. Counted checks that each expense adds up, but cannot know if an amount was misread.
import-clear-clipboard = Clear the clipboard after the import
import-clear-clipboard-hint = Only the copied item is cleared, not the keyboard's history.
import-clipboard-not-cleared = The clipboard could not be cleared.
import-confirm = Import the project
import-confirm-empty = Create the project
import-sending-title = Importing
import-sent-count = Entries sent: { $sent } / { $total }
import-sending-hint = The expenses are encrypted on this device before they are sent. Keep Counted open until the end.
import-failed-title = The import failed
import-failed-count = { $count ->
    [one] 1 problem.
   *[other] { $count } problems.
} Nothing was created. Fix it, then try again.
import-entry = Entry { $number }
import-entry-named = Entry { $number } "{ $name }"
import-field-line = { $field }: { $message }
import-more-problems = and { $count } more
import-copy-problems = Copy the problems
import-copy-problems-hint = If an AI assistant wrote the file, paste them into the same conversation: it will know how to fix it. Otherwise, send them to whoever gave you the file.
import-problems-copied = Problems copied
import-pick-again = Choose another file
import-paste-again = Paste again
import-pick-file = Choose a file
import-field-project = Project
import-field-participants = Participants
import-field-name = Name
import-field-date = Date
import-field-amount = Amount
import-field-paid-by = Paid by
import-field-split = For whom
import-field-type = Type
import-field-currency = Currency
import-field-rate = Rate
import-field-category = Category
import-field-description = Note
import-problem-unknown-field = unknown field "{ $key }"
import-problem-unknown-field-unnamed = a field name is not part of the format
import-problem-missing-field = missing field "{ $key }"
import-problem-null-field = "{ $key }" is null
import-problem-duplicate-key = "{ $key }" is written twice in the same object
import-problem-wrong-shape = this value has the wrong type
import-problem-shape-paid-by = must be a name or an object of names and amounts
import-problem-shape-split = must be a list of names, {"{"}"amounts": ...{"}"} or {"{"}"parts": ...{"}"}
import-problem-not-a-participant = "{ $name }" is not a participant
import-problem-appears-twice = "{ $name }" appears twice
import-problem-twins = "{ $first }" and "{ $second }" could be taken for one another
import-problem-hidden = holds an invisible character ({ $char })
import-problem-too-many-marks = too many accents on one letter
import-problem-empty = is empty
import-problem-too-long = longer than { $max } characters
import-problem-not-positive = must be a positive number
import-problem-amount-out-of-range = the amount is out of range
import-problem-too-many-decimals = more than two decimals
import-problem-bad-date = "{ $value }" must be written YYYY-MM-DD
import-problem-date-out-of-range = { $value } is out of range
import-problem-sum-mismatch = the total ({ $total }) does not match the amount ({ $expected })
import-problem-bad-parts = parts must be positive numbers
import-problem-transfer-needs-split = a transfer needs a "split"
import-problem-sends-and-receives = "{ $name }" both sends and receives this transfer
import-problem-currency-needs-rate = "currency" needs a "rate"
import-problem-same-currency = "{ $code }" is the project's currency
import-problem-unknown-currency = unknown currency "{ $code }"
import-problem-bad-rate = the rate must be a positive number
import-problem-converted-out-of-range = the converted amount is out of range
import-problem-conversion-mismatch = the amount does not match the source amount times the rate
import-problem-unknown-category = unknown category "{ $id }"
import-problem-unknown-type = unknown type "{ $value }"
import-problem-too-many-entries = too many entries: { $count }, at most 5000
import-problem-too-many-people = { $count } people, at most 100
import-problem-no-people = no participants
import-problem-file-total = the entries add up to more than 10,000,000,000,000
import-problem-row-unreadable = could not be read in the export: export the project again from a device where it opens
import-refused-too-large = The file or the copied text is larger than 5 MB. Split it into two projects.
import-refused-not-text = This is not text. Save it again as a .json file.
import-refused-no-code = The clipboard holds no import code. Copy the assistant's whole answer, then tap "Paste again".
import-refused-prompt = The clipboard holds the prompt, not the assistant's answer. Paste the prompt into the conversation with your assistant, add your expenses, then copy its whole answer and tap "Paste again".
import-refused-problem-list = The clipboard holds the list of problems. Paste it into the assistant's conversation, then copy its corrected answer.
import-refused-tricount = The clipboard holds a Tricount link. Use "From Tricount" instead.
import-refused-cut-off = The answer seems cut off. Ask the assistant for a .json file instead of text.
import-refused-malformed = The text is malformed at line { $line }, column { $column }. Often a missing comma or quote. Ask the assistant for the file again.
import-refused-too-complex = The text is too deeply nested or too long at line { $line }, column { $column }.
import-refused-not-counted = Not a Counted import file.
import-refused-newer-version = This file comes from a newer version: update Counted.
import-refused-unreadable = The file could not be read. Save it again as a .json file.
import-clipboard-empty = The clipboard holds no text. Copy the answer again. A password copied from a password manager is never read.
import-clipboard-denied = Counted could not read the clipboard. Allow pasting when asked, or choose a file.
import-clipboard-denied-ios = Counted could not read the clipboard. Allow it in Settings > Counted > Paste from Other Apps, or choose a file.
import-clipboard-blocked-web = Counted could not read the clipboard. Allow the clipboard in this site's settings, or choose a file.
import-unfinished = Import not finished. The balances will be incomplete until it ends.
import-resume = Resume
import-resume-wrong-file = This is not the file this import started from. Choose the same file, or copy the same text, again.
import-resume-tricount-changed = This Tricount changed since the import started. Leave the project and import it again.
import-elsewhere = Import in progress on another device. The balances will be incomplete until it ends. Open the project again later.
import-finish-anyway = Finish anyway
import-finish-anyway-warning = Some entries may be missing. The project will show the balances of what was imported.

### Expenses

save = Save
saving = Saving…
adding = Adding…
link-copied = Link copied
missing-encryption-key = Missing encryption key.
missing-encryption-key-title = Missing encryption key
missing-encryption-key-hint = The link you used does not carry the key needed to decrypt this project. Use the full link shared by whoever created it.
project-locked-hint = This device doesn’t have this project’s key. Open its share link to unlock it.
expenses-unreadable = Some entries can’t be read on this device and are left out of the totals. Update the app to see them.
project-unlock = Unlock
project-no-local-data-hint = Sign in to load this project's data for the first time.
project-gone-title = This project no longer exists
project-gone-hint = It was deleted when its last member left. The share link no longer works, even if you reopen it.

expense-add = Add an expense
transfer-add = Add a transfer
expense-edit-title = Edit the expense
expense-category = Category
expense-category-auto = Auto · { $emoji }
emoji-picker-label = Emoji
emoji-none = No emoji
expense-currency = Currency of the amount
amount-op-add = Plus
amount-op-subtract = Minus
amount-op-multiply = Multiply
amount-op-divide = Divide
amount-op-equals = Equals
amount-op-done = Done
expense-rate = Exchange rate (optional)
expense-rate-hint = Leave empty to use the European Commission (InforEuro) rate for { $month }: 1 { $from } = { $rate } { $to }.
expense-rate-invalid = Enter an exchange rate greater than 0.
expense-rate-unavailable = No automatic rate available - enter one by hand.
expense-delete-title = Delete the expense
expense-delete-message = “{ $name }” will be permanently deleted. This cannot be undone.
expense-inconsistent-amounts = Amounts don’t add up
expenses-empty = No expenses
expenses-show-more = Show more ({ $count } left)

expense-type-expense = Expense
expense-type-transfer = Transfer
expense-type-gain = Gain
expense-type-group = Type
expense-paid-by = paid by
expense-sent-by = sent by

expense-name-required = A name is required.
expense-amount-not-positive = The amount must be greater than 0.
expense-amount-unclear = Unclear amount. Check the one in red.
expense-no-payer = Select at least one payer.
expense-no-debtor = Select at least one person who owes.
expense-invalid-date = That date isn’t valid.
# One message per side: the surrounding words inflect differently for each in most languages.
expense-payers-mismatch = The payers add up to { $sum }, which doesn’t match the expense amount ({ $total }).
expense-debtors-mismatch = The debtors add up to { $sum }, which doesn’t match the expense amount ({ $total }).

participants-none = Nobody
participants-everyone = Everyone ({ $count })
participants-some = { $count } of { $total }
participants-select-all = Select all
participants-by-shares = By shares
split-amounts = Amounts
participants-remaining = { $amount } left
participants-over-by = { $amount } over
participants-who-paid = Who paid?
participants-who-received = Who received?
participants-who-transfers = Who is transferring?
participants-who-receives = Who receives?
participants-for-whom = For whom?

stats-total-expenses = Total expenses
stats-my-expenses = My expenses

tab-expenses = Expenses
tab-balance = Balance
tab-reimbursements = Settle up
balance-gets-back = Gets back
balance-owes = Owes
balance-settled = Settled up
reimbursements-empty-title = All settled up!
reimbursements-empty-hint = Settlement suggestions appear here when the accounts don’t balance
reimbursement-owes = { $debtor } owes { $creditor }
reimbursement-record = Settle
settlement-recorded = Settlement recorded.
reimbursement-pay-with = Pay
reimbursement-pay-shared-by-title = Shared by { $name }
reimbursement-pay-check-recipient = Check the recipient name your app shows before sending.
reimbursement-pay-title = Pay { $name }
reimbursements-mine-title = You owe
reimbursements-others-title = Other reimbursements
copy = Copy

user-selection-title = Which participant are you?
user-selection-hint = Pick your name from the list.
user-selection-required = Please select a participant.
identity-claimed = Linked to an account
identity-claimed-by = { $name }'s account
identity-taken-repick = Another account has claimed the participant you were using. Please pick another one.
participant-gone-repick = The participant you were using has been removed from this project. Please pick another one.

edit-project-title = Edit the project
edit-project-new-badge = new
edit-project-deferred-new-members = adding new members
edit-project-deferred-removals = removing members
edit-project-offline-deferred = Offline: { $items } will be applied when you reconnect.

export-failed = Export failed: { $reason }

# History entries are encrypted and stored, so they keep the language of whoever wrote them.
history-expense-added = Expense added: { $name }
history-expense-edited = Expense edited: { $name }
history-expense-deleted = Expense deleted: { $name }
move-expense = Move to a project
move-expense-title = Move to…
move-current = Current
move-converted = { $currency }, converted at this month’s rate
move-note-personal = You’ll choose who paid and for whom in the next step. The expense will leave My expenses.
move-note-group = The expense will leave { $project } for all its members, and the group’s balance will be recalculated. You’ll choose who paid and for whom in the next step.
move-banner = From { $from } to { $to }
move-submit = Move
move-done = Expense moved to { $project }
history-expense-moved = Expense moved to another project: { $name }
personal-badge = Personal
move-members =
    { $count ->
        [one] { $count } member
       *[other] { $count } members
    }
history-project-edited = Project edited: { $name }
history-name-changed = Name: “{ $from }” → “{ $to }”
history-description-added = Description added: “{ $value }”
history-description-removed = Description removed: “{ $value }”
history-description-changed = Description: “{ $from }” → “{ $to }”

### Sweep

field-amount = Amount
expense-name-placeholder = Restaurant, groceries…
name-suggestions = Suggestions
expense-actions = Expense actions
expense-your-share = Your share
expense-your-share-value = Your share: { $amount } { $currency }
expense-share-percent = { $percent }%
expense-added-by = Added by { $name } on { $date }
expense-inconsistent-detail = Amounts don’t add up: { $paid } paid, { $owed } owed, for an expense of { $total }. Edit the expense to fix it.
missing-access-key = Access key missing. Open this project through its share link.
filter-all = All
filter-my-payments = My payments
filter-my-debts = What I owe
expense-filter-group = Filter
expenses-search = Search expenses
expenses-no-match = No expense matches.
expenses-search-open = Search
expenses-search-clear = Clear search
expenses-search-summary =
    { $count ->
        [one] { $count } result
       *[other] { $count } results
    } · { $total } · all months
participants-shares-for = Shares for { $name }
participants-amount-for = Amount for { $name }
participants-unfix = Unlock the amount for { $name }
reimbursement-add = Add a settlement
project-forget = Remove from my list
project-history-title = History
history-kind-add = Added
history-kind-delete = Deleted
history-kind-edit = Edited
export = Export
export-json = Export JSON
export-csv = Export CSV
share-link = Share
copy-link = Copy link
in-app-browser = Continue in your browser: this app may lose the project.
copy-link-failed = Could not copy the link
open-in-app = Open in the app
not-found-title = Page not found
not-found-back = Back to projects

### Charts

charts-period = Period
# Keep these short: five equal segments have to fit at 360px.
period-all = All
period-month = Month
period-3months = 3 mo
period-year = Year
period-custom = Custom
charts-tab-categories = Categories
charts-tab-trends = Trends
charts-total-spent = Total spent
charts-avg-per-person = Avg. per person
charts-expense-count =
    { $count ->
        [one] { $count } expense
       *[other] { $count } expenses
    }
charts-nothing-to-show = Nothing to show
charts-my-share-skipped =
    { $count ->
        [one] 1 project isn’t counted - no participant picked, or its data didn’t load.
       *[other] { $count } projects aren’t counted - no participant picked, or their data didn’t load.
    }

### Categories
#
# The ids these label are French strings persisted inside encrypted payloads - see
# `categories::category_label`. Never translate the id, only this label.

category-food = Food
category-transport = Transport
category-accommodation = Accommodation
category-leisure = Leisure
category-shopping = Shopping
category-services = Services
category-parties-gifts = Parties & gifts
category-other = Other
categories-manage = Manage categories
categories-title = Categories
categories-yours = Your categories
categories-builtin = Built-in
categories-add = Add a category
categories-in-parent = in { $parent }
categories-renamed-from = renamed · originally { $name }
categories-hidden-hint = hidden · its expenses go to { $other }
categories-always-shown = always shown
categories-hidden = Hidden
categories-new = New category
categories-edit = Edit category
categories-parent = Counted in
categories-parent-hint = In the stats of all your projects, { $name } counts in { $parent }.
categories-create = Create
categories-hide = Hide this category
categories-hide-hint = Its expenses show in { $other } for every member.
categories-delete-title = Delete “{ $name }”?
categories-delete-body = The expenses filed under it ({ $count }) go back to { $parent }. No expense is deleted.
categories-delete-body-unknown = Its expenses go back to { $parent }. No expense is deleted.
categories-delete-warning = The category disappears for every member of the project.
categories-summary-created = Created: { $count }
categories-summary-renamed = Renamed: { $count }
categories-summary-hidden = Hidden: { $count }
categories-summary-default = No custom categories
categories-offline = Managing categories needs a connection. Reconnect and try again.
categories-error-too-many = A project has at most 20 categories of its own.
categories-error-full = This project has reached its category limit.
categories-error-name = Give the category a name.
categories-error-missing = This category changed in the meantime. Close and try again.
history-category-created = Category created: { $name }
history-category-edited = Category edited: { $name }
history-category-deleted = Category deleted: { $name }
default-shares-title = Default split
default-shares-caption = Default shares when adding an expense
default-shares-less = One share less for { $name }
default-shares-more = One share more for { $name }
default-shares-count =
    { $count ->
        [one] { $count } share
       *[other] { $count } shares
    }
charts-project = Project
charts-all-projects = All projects
charts-date-from = From
charts-date-to = To
charts-total = Total
charts-tab-people = People
charts-tab-projects = Projects
charts-scope = Whose spending
charts-scope-group = Group
charts-scope-me = Me
charts-currency = Currency
charts-my-share = My share
charts-share-of-total = { $pct }% of { $total }
charts-i-paid = I paid
charts-paid-more = { $amount } more than my share
charts-paid-less = { $amount } less than my share
charts-paid-even = Exactly my share
charts-part-title = Your part of each category
charts-part-desc = Grey is what the group spent, colour is what you consumed.
charts-breakdown-title = Breakdown by category
charts-breakdown-desc = Tap a slice or a row to list its expenses.
charts-of-total = { $amount } of { $total }
charts-show-all = Show all ({ $count })
charts-show-less = Show less
charts-spend-title = Spending over time
charts-group-by = Group by
bucket-day = Day
bucket-week = Week
bucket-month = Month
charts-avg = avg
charts-cat-title-day = { $category }, day by day
charts-cat-title-week = { $category }, week by week
charts-cat-title-month = { $category }, month by month
charts-cat-desc = Pick a category to follow it over time.
charts-running-title = Running total
charts-running-desc = Since { $date }.
charts-avg-per-day = { $amount } / day on average
charts-avg-per-week = { $amount } / week on average
charts-avg-per-month = { $amount } / month on average
charts-people-title = Who carried the group
charts-people-desc = What each person paid, next to what they consumed.
charts-paid = Paid
charts-fair-share = Fair share
charts-you = (you)
charts-net-more = paid more
charts-net-less = paid less
charts-balance-title = Your balance over time
charts-balance-desc = Above the line the group owes you. Below it, you owe the group.
charts-owed = You’re owed
charts-owe = You owe
charts-projects-title = Your share, by project
charts-projects-desc = Totals are kept per currency.
history-empty = No events
history-by = By { $name }
not-found-hint = This page doesn’t exist, or it moved.
payers-title-paid-by = Paid by
payers-title-sender = Sender
payers-title-received-by = Received by
gain-rule-notice = From now on, whoever receives a gain owes the others their part. Balances in this group have changed, and a settled group can show money owed again: settle it with a transfer.
gain-rule-notice-dismiss = Got it
debtors-title-debtors = Owes
debtors-title-recipients = Recipients
debtors-title-beneficiaries = Beneficiaries
debtors-title-for = For
debtors-title-recipient = Recipient
expense-split-between = split between { $count }
expense-people =
    { $count ->
        [one] { $count } person
       *[other] { $count } people
    }

### Welcome
#
# Onboarding copy. The EU-stack claims are specific and load-bearing - see docs/welcome-copy.md
# before rewording any of them in any language.

welcome-title = Your books are nobody else’s business.
welcome-subtitle = Split expenses with friends.
welcome-note = Free. No account required. No ads.
welcome-link-title = One link, and everyone joins in.
welcome-link-body = Nobody has to create an account.
welcome-link-account = An account? Never required. It is for finding your projects on another device, inviting friends from the app and sharing your payment details.
welcome-demo-project = Weekend in Lyon
welcome-private-title = Nobody can read your books. Not even us.
welcome-private-body = Names, amounts, projects: everything is encrypted on your device. Only you hold the key.
welcome-private-names = Names
welcome-private-amounts = Amounts
welcome-private-projects = Projects
welcome-scan-title = Take a photo of the receipt.
welcome-scan-body = Amount, date and category fill in on their own. Everything happens on your phone. The photo is not kept.
welcome-eu-title = 100% European
welcome-no-ads = No ads
welcome-no-trackers = No trackers
welcome-step = Step { $current } of { $total }
welcome-next = Next
welcome-skip = Skip
welcome-start = Get started
welcome-how-it-works = How does it work, exactly?

### Help

help-intro = A common question? Tap to expand the answer.
help-create-project-q = How do I create a project?
help-create-project-a = From the home screen, tap the + button at the bottom. Give the project a name, pick its currency, and you’re set.
help-add-participants-q = How do I add participants?
help-add-participants-a = Open the project, then add participants from the member list. Every participant can pay for or owe on an expense.
help-share-project-q = How do I share a project?
help-share-project-a = Share the project URL (the one in your address bar). Anyone with the link can view and edit the project.
help-add-expense-q = How do I add an expense?
help-add-expense-a = Inside a project, tap +, enter the amount, say who paid and who to split it between. You can also pick a date other than today.
help-types-q = What’s the difference between an expense, a transfer and a gain?
help-types-expense = - a purchase made by one person and split between several.
help-types-transfer = - a repayment from one person to another, with no split.
help-types-gain = - money received (a refund, a gift) that belongs to several people: whoever received it owes the others their part.
help-gain-filter-q = Where do I find a gain in the filters?
help-gain-filter-a = A gain you received is under “What I owe”: you owe the others their part. A gain you have a part in is under “My payments”.
help-past-date-q = Can I date an expense in the past?
help-past-date-a = Yes, the date field is free. The record’s creation time is kept separately.
help-who-owes-q = How does Counted work out who owes what?
help-who-owes-a = Counted computes each participant’s net balance (what they fronted minus what they owe), then proposes the shortest series of transfers that settles everyone.
help-minimal-transfers-q = Why is the number of suggested transfers minimal?
help-minimal-transfers-a = The algorithm first pairs balances that cancel out exactly, then works through the rest from the largest creditor to the largest debtor. The result: fewer transfers to settle everything.
help-import-tricount-q = How do I import a project from Tricount?
help-import-tricount-a = From the home screen, tap the “+” button at the bottom, then
help-import-tricount-b = Paste the share link of the Tricount you want to import.
help-import-json-q = How do I import expenses from another app or a spreadsheet?
help-import-json-a = Counted reads a JSON file in its import format, and an AI assistant can write one from almost anything. Tap “+”, then “Import a project” and “Copy the prompt for an AI assistant”, or choose a file you already have.
help-encryption-q = Is my data encrypted?
help-encryption-a = Yes. Counted combines two guarantees:
help-encryption-e2ee-term = End-to-end encryption
help-encryption-e2ee-def = - everything between you and the server travels encrypted.
help-encryption-zero-term = Zero access
help-encryption-zero-def = - you encrypt the data before sending it, and the server stores nothing but ciphertext. We have no way to read it.
help-encryption-see = For the details, see the
help-forgot-password-q = What happens if I forget my password?
help-forgot-password-warning = Nobody can retrieve it for you.
help-forgot-password-a = Your password protects your encryption keys and is never sent to us: nobody - us included - can decrypt your projects for you. Keep it safe, ideally in a password manager.
help-forgot-password-recovery = Your recovery key, made in Settings, lets you choose a new password and get everything back. Without a recovery key, a forgotten password erases your preferences, payment details and friend codes.
help-archive-delete-q = How do I archive or delete a project?
help-archive-delete-a = From the project screen, open the menu and choose
help-archive-delete-b = to hide it while keeping it. A project is deleted for good once its last member leaves it.
help-delete-account-q = How do I delete my account?
help-delete-account-a = Open Settings and use “Delete my account”. It is immediate and cannot be undone.
help-contact = Another question? Write to us at

### Legal
#
# Legal and policy text. Translated into en and fr only, on purpose: every other locale falls back
# to English per message until a translation has actually been reviewed. Do not machine-translate
# this section.

legal-updated = Last updated: 1 December 2026

legal-publisher-title = 1. Publisher
legal-publisher-body = Counted (“the Service”) is published by Jonathan Bosi, sole trader (entrepreneur individuel, EI), registered in the French Registre national des entreprises under SIREN 133 194 951 (SIRET 133 194 951 00017).
legal-contact-label = Contact:
legal-director-title = 2. Publication director
legal-host-title = 3. Host
legal-host-address = Industriestr. 25, 91710 Gunzenhausen, Germany
legal-host-phone = Phone: +49 (0)9831 505-0
legal-host-email-note = Transactional email is delivered by Scaleway SAS (France). The servers and the database are located in the European Union.
legal-ip-title = 4. Intellectual property
legal-ip-body = The structure of the site, its text and its graphics belong to the publisher unless stated otherwise. The data you enter stays yours: it is encrypted on your device, and the publisher can neither read nor use it. The privacy policy names the only data that crosses our server in the clear.
legal-ip-source = The source code of the web and mobile apps is free software, published under the GNU Affero General Public License, version 3 only, at
legal-ip-brand = The name “Counted”, its logo and the counted.fr domain are not covered by that licence.
legal-ip-third-party = The apps include third-party software, each under its own licence:
legal-licenses-title = Third-party licences
legal-licenses-unavailable = The licence list could not be loaded. It is also in the source code, in packages/ui/licenses/third-party.txt.
legal-personal-data-title = 5. Personal data
legal-personal-data-body = The processing of personal data is described in the
legal-terms-title = 6. Terms of use
legal-terms-body = Use of the Service is governed by the
legal-report-title = 7. Reporting
legal-report-body-a = Any content or behaviour that may break the law can be reported to
legal-report-body-b = Project contents are end-to-end encrypted, so the publisher has no access to them and can only act on the accounts involved.

terms-intro = Counted is a free service for splitting expenses among people who know each other. These terms describe what the Service does, what it does not do, and what each side undertakes to do.
terms-purpose-title = 1. Purpose
terms-purpose-body = These terms govern the use of the Counted service, available at counted.fr and through its mobile apps. The publisher of the Service is identified in the
terms-acceptance-title = 2. Acceptance
terms-acceptance-body = Using the Service means accepting these terms. If you do not accept them, do not use the Service.
terms-access-title = 3. Access to the Service
terms-access-body = The Service is free. A project can be created and shared without an account: anyone holding the share link can open it. Creating an account is optional and serves to find your projects again from another device.
terms-account-title = 4. Account and password
terms-account-body = You are responsible for keeping your password confidential and for what is done from your account.
terms-account-key-point = The essential point:
terms-account-warning-a = your encryption keys are protected by your password and never leave your device unencrypted. If you forget it,
terms-account-warning-em = the publisher cannot recover anything for you
terms-account-warning-b = - no procedure gives it access to your data or your password.
terms-acceptable-use-title = 5. Acceptable use
terms-acceptable-use-intro = You undertake not to:
terms-acceptable-use-1 = use the Service for unlawful or fraudulent purposes;
terms-acceptable-use-2 = attempt to reach projects that have not been shared with you;
terms-acceptable-use-3 = interfere with the operation of the Service, in particular through massive automated requests;
terms-acceptable-use-4 = circumvent the technical limits in place (quotas, rate limiting);
terms-acceptable-use-5 = use the Service to send unsolicited messages to third parties, including through friend requests or project invitations.
terms-your-content-title = 6. Your content
terms-your-content-body = You remain the owner of the data you enter. It is encrypted on your device before being transmitted: the publisher hosts a version it cannot read, and therefore performs no moderation of its content. You alone are responsible for what you record there and for your right to include information about other people.
terms-availability-title = 7. Availability
terms-availability-body = The Service is provided “as is”, with no guarantee of availability or of being error-free. It may be interrupted, changed or discontinued at any time, in particular for maintenance. Split and settlement calculations are indicative: they are neither a payment service nor financial or accounting advice, and no money moves through the Service.
terms-deletion-title = 8. Deletion
terms-deletion-account = You can delete your account at any time from the “Settings” page. Deletion is immediate and permanent.
terms-deletion-project = A project lives as long as one member keeps it: when the last member leaves, it is deleted automatically, along with the expenses it contains. Expenses you entered in a shared project do remain visible to the other members after you leave - they are part of their books.
terms-backup-title = 9. Backups
terms-backup-body = Technical backups are taken for the continuity of the Service, but they are not an archiving service for your benefit. Export your projects (CSV or JSON) if you want to keep a copy.
terms-liability-title = 10. Liability
terms-liability-body = As the Service is provided free of charge, the publisher cannot be held liable for indirect damage resulting from its use, in particular loss of data following a forgotten password. Mandatory legal provisions protecting consumers still apply.
terms-liability-suspension = The publisher may suspend or close an account in the event of a clear breach of article 5.
terms-personal-data-title = 11. Personal data
terms-changes-title = 12. Changes to these terms
terms-changes-body = These terms may change. Any substantial change will be announced in the app or by email.
terms-law-title = 13. Governing law
terms-law-body-a = These terms are governed by French law. In the event of a dispute, an amicable solution will be sought first by writing to
terms-law-body-b = Failing that, the French courts have jurisdiction.

privacy-intro-a = Counted is a service for splitting expenses among friends, built around one simple principle:
privacy-intro-em = the server never sees your data in the clear.
privacy-intro-b = This policy describes what information we collect, why, and what rights you have.
privacy-controller-title = 1. Publisher and data controller
privacy-controller-a = Counted is published by Jonathan Bosi - see the
privacy-controller-b = For any question about your personal data, you can write to
privacy-collected-title = 2. Data collected
privacy-collected-email-term = Email address
privacy-collected-email-def = (required to create an account).
privacy-collected-hash-term = Password hash
privacy-collected-hash-def = your device turns the password into a login proof with argon2id and sends only that proof; we store a hash of it. The password itself is never transmitted or stored.
privacy-collected-salt-term = Key derivation salt
privacy-collected-salt-def = used to generate your encryption key on the client.
privacy-collected-content-term = Encrypted project content
privacy-collected-content-def = (names, expenses, participants, amounts). This data is encrypted on your device before being sent to the server, which stores nothing but an unintelligible version of it.
privacy-collected-prefs-term = Your encrypted preferences
privacy-collected-prefs-def = (interface language, groups left out of “My expenses”), so you find them again on your other devices. Encrypted on your device with the same key as the rest: the server cannot read them.
privacy-collected-keys-term = Your project keys, wrapped
privacy-collected-keys-def = so that signing in on a new device gives you back projects you can actually read, instead of a list you cannot open. Each one is encrypted on your device with your account key, itself protected by your password; the server stores them and cannot unwrap them. The trade-off is real and we would rather state it: someone holding both our database and your password could reach your projects. That is why the password is never transmitted and never stored: what we receive at sign-in is a separate proof it cannot be recovered from, and we keep only a hash of that.
privacy-collected-payment-term = Your payment details
privacy-collected-payment-def = (IBAN, payment handles), only if you enter them, so the people you share expenses with know how to pay you back. Encrypted on your device with your account key; a method you choose to share in a project is also encrypted with that project’s key, so that only its members can read it. The server can read neither copy.
privacy-collected-anon-term = Your memberships without an account
privacy-collected-anon-def = when you open a project without signing in: a random identifier, drawn anew for each project, recorded against that project so that it is not deleted while someone still uses it. It does not identify you and does not by itself tie your projects together.
privacy-collected-invite-term = Hash of an invited participant’s email
privacy-collected-invite-def = (SHA-256), written by earlier versions of the app when you invited someone by email. It is no longer collected; the hashes already stored disappear with their participant.
privacy-collected-friends-term = Your friends
privacy-collected-friends-def = when you use the friends list: which accounts you are friends with, a keyed hash (HMAC-SHA256) of an address you sent a request to before it had an account - a request not accepted within 30 days is deleted - and which friend you invited into which project, and as which participant of it. The name you give a request and the project key an invitation carries are encrypted on your device - the key with your friend’s public key, which we store in the clear because it is public by nature - and the server cannot read either. The name you signed up with is sent to the people you ask and to your friends, encrypted on your device for each of them. The server stores only that encrypted form. It does hand out the key a request’s name is encrypted with, so a server altered to cheat could read the name of someone sending a request; names between friends use the keys whose codes you can compare. The private half of your own key pair is stored encrypted with your account key.
privacy-collected-invite-mail-term = Invitation emails:
privacy-collected-invite-mail-def = when you add a friend by email with “Also email them an invitation” ticked, we email that address once, naming you by your account address. Email is not end-to-end encrypted: your address, theirs and the fact that you invited them pass through Scaleway, which keeps the recipient’s address and the subject while our sending domain is active, and through the recipient’s email provider. No expense, project or name is ever in it. We keep no address in the clear, only keyed hashes (HMAC-SHA256): for 6 months for the address, which gets at most one invitation every 6 months whoever sends it; for 3 years paired with your account, so you never email the same person twice; and, if the recipient unsubscribes, for as long as invitations exist. The basis is your request to send it and our legitimate interest in letting the people you invite hear about it; the recipient is told who sent it and can unsubscribe in one click, object or ask for erasure. To keep everything encrypted, untick the box and use “Let them know by message”: it goes from your own apps.
privacy-collected-push-term = Notification token
privacy-collected-push-def = if you allow notifications in the mobile app: the address your phone's push service gives it (on Android, with two public encryption keys), linked to your account. Your phone writes the notification in its own language, so that language is not kept. Deleted when you sign out, when the push service reports it is no longer valid, and with your account.
privacy-collected-logs-term = Technical logs
privacy-collected-logs-def = (IP address, user agent, timestamp) kept for security and abuse prevention.
privacy-purposes-title = 3. Purposes
privacy-purpose-1 = Authenticate your sessions and protect your account.
privacy-purpose-2 = Sync your projects between your devices.
privacy-purpose-3 = Send you a verification email when you sign up.
privacy-purpose-4 = Detect and prevent abuse (brute force, scraping).
privacy-purpose-5 = If you allowed notifications, tell your phone about a friend request or its acceptance, a project invitation or a project being closed.
privacy-purpose-6 = Know how far the service reaches, through daily totals that name no one: sign-ups, and the interface language of sign-ups and logins.
privacy-legal-basis-title = 4. Legal basis
privacy-legal-basis-body = Processing rests on performance of the contract between us (creating and providing the service), on our legitimate interest in securing the platform, and on our legitimate interest in knowing how far it reaches, through counts that name no one.
privacy-e2ee-title = 5. End-to-end encryption
privacy-e2ee-a = Counted applies a
privacy-e2ee-b = model: your encryption keys are protected by your password and never leave your device unencrypted. The server stores only encrypted blobs it is unable to read.
privacy-e2ee-metadata = What the server does see in the clear is what it needs to run the service: your email address, which projects your account belongs to and which participant you are in each, how many expenses a project holds, when each was added and roughly how large it is, and when a project changes. It sees no name, amount, category or note, and not who paid or who owes in an expense. One caveat while the transition lasts: in a project saved by an earlier version of the app that no member has reopened since with an up-to-date version, the server still sees which participants are in each expense, which one entered it and which one made each change in the history - never who paid or who owes, nor the amounts. The first opening with an up-to-date version erases those links, and after 31 January 2027 they are deleted either way; backups keep them for at most 30 more days. One exception on the website: a project you import from Tricount passes through our server unencrypted on its way to your browser, which then encrypts it. It is neither stored nor logged. In up-to-date Android and iOS apps, your phone fetches it itself and our server sees none of it.
privacy-e2ee-consequence-label = An important consequence:
privacy-e2ee-consequence-a = if you forget your password,
privacy-e2ee-consequence-em = nobody
privacy-e2ee-consequence-b = - not even us - can decrypt your data for you.
privacy-processors-title = 6. Processors and hosting
privacy-processor-hetzner = (Germany, EU) - hosting of the servers and the database.
privacy-processor-scaleway = (France, EU) - sending transactional email (email verification) and the invitation emails you choose to send.
privacy-processor-tricount = - contacted only if you trigger an import from Tricount yourself, in order to fetch the project you want to import. On the website, our server makes the request and hands the project to your browser unencrypted, without storing or logging it; your browser then encrypts it like any other. In up-to-date Android and iOS apps, your phone makes the request itself: Tricount then receives your phone's IP address, and our server sees nothing of the import.
privacy-processor-grafana = (EU region) - technical monitoring of the server. Only infrastructure metrics (CPU, memory, disk, service state) and daily aggregate usage counts (numbers of accounts, projects, memberships and sign-ups, and how many sign-ups and logins were made in each interface language) are sent there: no content, no identifier, no visitor IP address.
privacy-processor-proton = (Switzerland) - storage of the off-site copy of our database backups. The copy is encrypted before it leaves our server, with a key Proton does not hold.
privacy-processor-apple = (Apple Push Notification service) - only if you allow notifications on iPhone: receives your phone's token and a generic sentence such as “New friend request”, never a name, an amount or a project.
privacy-processor-android-push-term = Your Android phone's push service
privacy-processor-android-push-def = (Google Firebase Cloud Messaging on most phones, or the UnifiedPush distributor you installed) - only if you allow notifications on Android: receives a message encrypted for your phone alone and padded to a fixed size, so it cannot tell even what kind of notification it is.
privacy-no-transfer-outside-eu = These two push services may process data outside the European Union: Google relies on the EU-US Data Privacy Framework, which the European Commission recognises as adequate, and Apple on the Commission's standard contractual clauses. The UnifiedPush distributor is the one you chose. The backup copy is kept in Switzerland, which the European Commission recognises as providing adequate protection. Apart from them, no personal data is transferred outside the European Union.
privacy-retention-title = 7. Retention
privacy-retention-a = Your data is kept for as long as your account is active. Deleting the account causes an
privacy-retention-em = immediate and permanent
privacy-retention-b = deletion of the corresponding database records (cascading deletion, with no recycle bin).
privacy-sweep-intro = A daily automatic sweep additionally deletes:
privacy-sweep-1 = expired sessions and verification links;
privacy-sweep-2 = accounts created but never verified, after 1 to 3 days;
privacy-sweep-3 = projects no member belongs to any more, within 3 days.
privacy-logs-a = Technical logs are kept for
privacy-logs-duration = 30 days at most
privacy-logs-b = and then deleted automatically. They are neither archived, nor exported, nor analysed for any purpose other than security.
privacy-retention-backups = The database is backed up every day. Backups are kept for 14 days on our server and 30 days in the encrypted off-site copy, so deleted data leaves them at the latest 30 days after its deletion. They are used only to restore the service and to test that restoring works.
privacy-shared-expenses-survive = Expenses you entered in a shared project do not disappear with your account: they are part of the other members’ books, and they alone can still decrypt them.
privacy-cookies-title = 8. Cookies and local storage
privacy-session-cookie-a = A single session cookie
privacy-session-cookie-b = is set after signing in to keep you authenticated. No tracking cookie, no third-party analytics.
privacy-lang-cookie-a = A language cookie
privacy-lang-cookie-b = stores the interface language you picked, so the page is served in it from the first render. It carries a two-letter language code and no identifier.
privacy-local-storage-a = The app also keeps information in your browser’s (or the mobile app’s)
privacy-local-storage-em = local storage.
privacy-local-storage-b = It stays on your device, apart from what the features described in section 2 send to the server:
privacy-ls-keys-term = Your decryption keys
privacy-ls-keys-def = - your account’s and each project’s. Without them, the app can display nothing.
privacy-ls-projects-term = The list of your projects
privacy-ls-projects-def = and the random identifier representing you in a project joined without an account, which the server holds too (see section 2).
privacy-ls-cache-term = A cache of the projects
privacy-ls-cache-def = (expenses, participants) for offline display and to avoid re-downloading what has not changed.
privacy-ls-queue-term = A queue
privacy-ls-queue-def = of the changes made offline, sent to the server when the network comes back.
privacy-ls-prefs-term = Your display preferences
privacy-ls-prefs-def = (archived projects, onboarding already seen, interface language).
privacy-ls-necessary-a = These items are strictly necessary for the service to work and therefore require no consent. You can erase them at any time by clearing the site data -
privacy-ls-warning-label = careful:
privacy-ls-necessary-b = erasing your keys without knowing your password makes your projects unreadable.
privacy-rights-title = 9. Your rights
privacy-rights-intro = Under the GDPR, you have the following rights:
privacy-right-access = right of access and rectification;
privacy-right-erasure = right to erasure: the “Delete my account” button on the “Settings” page removes everything immediately, without going through us;
privacy-right-portability = right to portability: every project exports to decrypted CSV or JSON from its own menu;
privacy-right-object = right to object and to restriction;
privacy-right-post-mortem = right to set instructions on what becomes of your data after your death;
privacy-right-withdraw = right to withdraw the permission you gave for notifications at any time, from your phone’s settings;
privacy-right-complaint = right to lodge a complaint with the French data protection authority, the
privacy-rights-contact = To exercise these rights, write to
privacy-security-title = 10. Security
privacy-security-body = TLS 1.2+ communications, passwords neither transmitted nor stored (we keep only a hash of an argon2id login proof), user data encrypted end to end, rate limiting at the reverse proxy, permanent deletion with no recycle bin.
privacy-changes-title = 12. Changes
privacy-changes-body = This policy may change. Any substantial change will be notified through the app or by email.

# Receipt scanning (mobile only)
expense-scan = Scan a receipt
scan-in-progress = Reading the receipt…
scan-error-capture = Couldn’t take that photo. Try again, or enter the expense by hand.
scan-error-unreadable = Nothing readable on that receipt. Enter the expense by hand.
scan-check-amount = Check the total - it wasn’t clearly printed.
scan-take-photo = Take a photo
scan-choose-photo = Choose a photo
privacy-scan-title = 11. Receipt and QR code scanning
privacy-scan-body = On the mobile app you can photograph a receipt, or pick a photo already on your phone, to pre-fill an expense. The recognition model ships inside the app and runs on your phone: the image is held in memory, read, and discarded. No photograph and no recognised text is ever sent to our servers or to anyone else, and no network request is made to perform it.
privacy-scan-retention = The copy your phone makes of the photo, whether you take it or pick it from your gallery, is deleted as soon as the scan ends - whether it succeeded, failed, or you backed out. Your original photo is never altered or removed. Only the fields you confirm are saved, as an ordinary expense, encrypted on your device like every other.
privacy-scan-qr = In the app or on the web, you can also photograph the QR code on a friend's screen, or pick a photo of it on the web, to check their code. The photo is read and compared on your device, then discarded: it is never sent to our servers or to anyone else.
expense-converted-from = Paid { $amount } { $from } · 1 { $from } = { $rate } { $to }
project-currency = Currency
project-currency-locked = The currency is fixed when the project is created.
currency-search = Search a currency

update-required-title = Update required
update-required-body = This version of Counted is too old to talk to the server. Update it to keep using the app.
update-required-button = Update

# Notification bell on the projects page - today only incoming friend requests.
notifications-label = Notifications
notifications-title = Notifications
notifications-empty = Nothing new
notifications-reminder = You owe { $amount } in { $project }

# Friends and invitations - see docs/plans/friends.md. "Request sent" is shown whether or not the
# address has an account; nothing here may hint at which.
friends-title = Friends
friends-signedout-title = Invite your friends without a link
friends-add-title = Add a friend
friends-add-from-project = Add as friend
friends-status-friend = Friends
friends-status-sent = Requested
friends-request-sent = Request sent
friends-no-account-key = Sign in again to manage your friends on this device.
friends-incoming-title = Requests
friends-accept = Accept
friends-decline = Decline
friends-list-title = My friends
friends-remove = Remove
friends-remove-confirm-title = Remove friend
friends-remove-confirm-message = { $email } will no longer be in your friends, and you will no longer be in theirs. Either of you can send a new request later.
friends-no-key = Not ready yet
friends-key-mismatch = The server sent a public key for your account that doesn't match your private key. Your safety code is hidden and invitations are off on this device: someone may be tampering with the server.
keypair-mismatch = The keys the server sent for your account don't match the ones on this device. Invitations and key changes are off here until they do: someone may be tampering with the server.
friends-outgoing-title = Sent
friends-notify = Let them know by message
friends-notify-message = I’m switching to Counted for our shared expenses. Free sign-up at https://counted.fr with the address { $email }: my friend request is waiting there.
friends-notify-copied = Message copied
friends-notify-copy-failed = Could not copy the message
guests-hint-later = Later
invite-friends-title = Invite friends
invite-friends-hint = The project key is encrypted for each friend on this device. The server never sees it.
invite-friends-empty = No friends to invite yet.
invite-friends-button = Invite
invite-sent = { $count ->
    [one] Invitation sent
   *[other] { $count } invitations sent
}
invitation-badge = Invitation
invitation-to = Join “{ $name }”
invitation-to-unnamed = Join a project
invitation-unreadable = This invitation can’t be opened on this device
invitation-from = From { $email }
invitation-accept = Join
invitation-decline = Decline

# Participants in the create and edit modals, and the "who are you?" picker - see
# docs/plans/friends.md §11.
participants-you-badge = You
participants-others = Other participants
participants-removed = Removed
participant-restore = Restore
participants-duplicate = “{ $name }” is already in the list.
participants-input-label = Add a friend or type a name
participants-input-placeholder = Friend or any name
participants-suggest-friend = Friend · joins as “{ $name }”, gets an invitation
participants-suggest-not-ready = Friend · not ready yet
participants-suggest-guest = Add “{ $text }”
participants-suggest-guest-sub = Guest
participants-friends = Your friends
participants-all-friends = All friends
participants-invite-badge = Invite
participants-guest-badge = Guest
participants-rename = Rename { $name }
participants-remove = Remove { $name }
participants-rename-label = New name
participants-rename-save = Save the name
participants-rename-hint = The name everyone sees in this project. The invitation still goes to { $email }.
participants-invited-badge = Invited
participants-invited-sub = { $email } · not accepted yet
participants-invited-pending = Invitation not accepted yet
participants-unlinked = Not linked to an account
add-project-create-invite = Create and invite { $count }
edit-project-save-invite = Save and invite { $count }
edit-project-you-are = In this project you are { $name }
edit-project-no-identity = You haven’t picked who you are yet
edit-project-switch = Switch
edit-project-choose = Choose
invite-failed = These invitations couldn’t be sent: { $emails }
invite-waiting = These friends need to open Counted once before they can be invited: { $emails }
key-offer-title = Open { $name }?
key-offer-body = You’ve been sent new access to this project. Accept it if it comes from someone you know.
key-offer-use = Open
invite-again = Invite again
friend-picker-title = Add friends
user-selection-invited-hint = { $email } invited you to “{ $project }”.
user-selection-suggested = Suggested
user-selection-suggested-sub = { $email } added you under this name
user-selection-confirm-as = I’m { $name }
user-selection-missing = Your name isn’t here? Ask a participant to add you in the project settings.

## Recurring expenses

repeat-label = Repeat
repeat-none = Doesn’t repeat
repeat-weekly = Every week
repeat-biweekly = Every 2 weeks
repeat-monthly = Every month
repeat-quarterly = Every 3 months
repeat-yearly = Every year
repeat-every-weeks = Every { $count } weeks
repeat-every-months = Every { $count } months
repeat-every-years = Every { $count } years
repeat-custom = Custom…
repeat-every = Every
repeat-unit-weeks = weeks
repeat-unit-months = months
repeat-unit-years = years
repeat-on-weekday = on { $weekday }
repeat-on-day = on day { $day }
repeat-on-day-month = on { $month } { $day }
repeat-month-end = In shorter months it lands on the last day.
repeat-ends = Ends
repeat-ends-never = Never
repeat-ends-on = On a date
repeat-ends-after = After
repeat-fewer = Fewer
repeat-more = More
repeat-last-on = last on { $date }
repeat-variable = Amount changes each time
repeat-variable-hint = Each one is added with the last amount and marked “to confirm”.
repeat-done = Done
repeat-no-end = No end
repeat-until = Until { $date }
repeat-occurrences = Occurrences: { $count }
repeat-offline = Needs a connection. The expense itself can still be added.
repeat-foreign = Repeats as { $amount } { $currency }, converted once at today’s rate. You’ll be warned if the rate moves more than 5%.
repeat-backfill = Starts in the past. Expenses added now: { $count }.
add-and-repeat = Add and repeat
weekday-1 = Monday
weekday-2 = Tuesday
weekday-3 = Wednesday
weekday-4 = Thursday
weekday-5 = Friday
weekday-6 = Saturday
weekday-7 = Sunday
recurring-title = Recurring expenses
recurring-strip = Recurring expenses: { $count }
recurring-next = Next: { $name }, { $date }
recurring-to-confirm = To confirm: { $count }
recurring-per-month = Per month, approx.
recurring-your-share = Your share
recurring-active = Active
recurring-paused = Paused
recurring-finished = Finished
recurring-paid-by = paid by { $name }
recurring-next-on = Next on { $date }
recurring-progress = { $done } of { $total }
recurring-rate-badge = Rate moved { $percent }%
recurring-empty = Nothing repeats yet. Choose Repeat when you add an expense: rent, subscriptions, bills.
recurring-next-ones = Next ones
recurring-added-so-far = Added so far
recurring-set-up-by = Set up by
recurring-pause = Pause
recurring-resume = Resume
recurring-stop = Stop repeating
recurring-stop-title = Stop “{ $name }”?
recurring-stop-message = It stops repeating. Expenses already added stay.
recurring-resume-title = Resume “{ $name }”?
recurring-resume-message = Next on { $date }. Dates missed while it was paused are not added.
recurring-edit-title = Edit recurring expense
recurring-edit-banner = Changes apply from { $date }. Expenses already added stay as they are.
recurring-next-on-label = Next on
recurring-next-too-early = The next date must come after the last expense already added.
recurring-use-stop = To end it, use “Stop repeating” on the recurring expense.
recurring-drift = The { $currency } rate has moved { $percent }% since this was set up. Each one is still added as { $amount } { $project_currency } (1 { $currency } = { $rate }). At today’s rate it would be { $today_amount } { $project_currency }.
recurring-use-rate = Use today’s rate
recurring-keep = Keep { $amount } { $currency }
recurring-added = Recurring expenses added: { $count }
recurring-blocks-removal = { $name } can’t be removed yet: part of { $rules }. Take { $name } out of them or stop them, then save again.
history-recurring-added = Added automatically: { $name } ({ $date })
history-recurring-created = Recurring expense set up: { $name }
history-recurring-edited = Recurring expense edited: { $name }
history-recurring-paused = Recurring expense paused: { $name }
history-recurring-resumed = Recurring expense resumed: { $name }
history-recurring-stopped = Recurring expense stopped: { $name }
occurrence-recurring = Recurring expense
occurrence-auto = Added automatically from a recurring expense.
occurrence-auto-next = Added automatically from a recurring expense. Next on { $date }.
occurrence-auto-stopped = Added automatically from a recurring expense that has since stopped.
occurrence-manage = Manage
estimate-badge = To confirm
planned-badge = Planned
catch-up-add = Add { $day }
evening-reminder-offer = A reminder at { $time }?
evening-reminder-no = No thanks
evening-reminder-yes = Yes
evening-reminder-title = Evening reminder
evening-reminder-time = Reminder time
evening-reminder-text = An expense today?
category-parts-title = Several categories
category-parts-single = Just one
category-parts-add = Category
category-parts-too-much = The categories add up to the whole amount or more.
category-parts-row =
    { $category } · { $count } { $count ->
        [one] category
       *[other] categories
    }
wallets-title = Cards and accounts
wallets-unspecified = Not specified
wallets-groups = Groups
wallets-error-too-many = Eight at most: archive one first.
wallet-sheet-title = Card or account
wallet-deferred = Deferred debit
wallet-debit-day = Taken on day
wallet-debit-on = To be taken on { $month } { $day }
wallet-paid-with = Paid with
wallet-archive = Archive
wallets-offline = Changing cards and accounts needs a connection. Reconnect and try again.
wallets-error-name = Give it a name.
wallets-error-missing = This changed in the meantime. Close and try again.
history-wallet-added = Card or account added: { $name }
history-wallet-edited = Card or account edited: { $name }
history-wallet-archived = Card or account archived: { $name }
expense-pending = Pending
estimate-title = Amount to confirm.
estimate-body = Added with the previous amount. Enter the real one when it arrives.
estimate-confirm = Confirm amount
apply-to = Apply to
apply-this-only = This expense only
apply-and-next = This one and the next ones
apply-and-next-hint = The recurring expense changes from { $date }
apply-rule-failed = The expense was saved, but the recurring expense was not changed.
occurrence-delete-message = “{ $name }” of { $date } will be permanently deleted. It keeps repeating and won’t come back for this date.
occurrence-delete-one = Delete this one
occurrence-delete-stop = Delete and stop repeating
error-recurring-clock = This device’s clock is ahead. Check its date and time settings.
error-recurring-not-found = This recurring expense no longer exists.
error-recurring-stale = Someone changed this recurring expense meanwhile. It has been reloaded: check it and save again.
error-too-many-recurring = This project already has 50 recurring expenses. Stop one you no longer need to add another.
error-user-in-recurring = This participant is part of a recurring expense. Remove them from it or stop it first.

home-owed-to-you = Owed to you
home-you-owe = You owe
home-details-show = Show details
home-details-hide = Hide details
home-all-settled = All settled up
home-pay = Pay
home-remind = Remind
home-remind-message = Friendly reminder: there are still reimbursements to settle in { $project }.
home-remind-sent = Reminder sent
home-row-owed = owed to you
home-row-owe = you owe
home-row-settled = Settled
home-row-quits = You’re settled
home-row-pending =
    { $count ->
        [one] { $count } repayment pending
       *[other] { $count } repayments pending
    }
home-totals-partial = Projects without an exchange rate are not included
error-account-key-changed = Your account key changed on another device. Sign in again to keep going.
settings-security = Security
settings-change-password-hint = Your projects and data stay as they are. Your other devices are signed out.
change-password-title = Change your password
change-password-current = Current password
change-password-new = New password
change-password-confirm = Confirm the new password
change-password-mismatch = The two new passwords do not match.
change-password-submit = Change password
change-password-submitting = Changing…
change-password-done = Password changed. Your other devices were signed out.
error-rotation-incomplete = Your account changed while this was running. Try again.
error-key-lifecycle-unavailable = Not available yet: everyone first needs the latest version of the app.
compromised-title = Change password and keys
compromised-body = Your password and your account keys are replaced, and every other device is signed out. Your friends will see your safety code change: compare it with them again.
compromised-switch = My password may have been compromised
compromised-switch-hint = Also replaces your account keys.
compromised-recovery-note = You will get a new recovery key.
compromised-submit = Replace password and keys
compromised-done = Password and account keys replaced. Ask your friends to compare your new safety code.
friends-code-matches = The code matches
friends-code-trusted = Code confirmed.
settings-recovery-key = Recovery key
settings-recovery-key-pending = A new key replaces it on { $when }. Not you? Cancel it with your current key.
settings-recovery-key-pending-new = Your new key takes effect on { $when }.
recovery-key-cancel-replacement = Cancel the new key
recovery-key-title = Your recovery key
recovery-key-body = Write it down or save it somewhere only you can reach. Counted cannot show it again or recover it for you.
recovery-key-copy = Copy
recovery-key-copied = Copied
recovery-key-save = Save as file
recovery-key-print = Print
recovery-key-next = Continue
recovery-key-confirm-last = To check you copied the key correctly, type its last 4 characters.
recovery-key-confirm-mismatch = The characters don't match. Check them and try again.
recovery-key-password-body = Enter your password to save the key to your account.
recovery-key-submit = Save the key
recovery-key-done = Recovery key saved.
recovery-key-replacement-done = New key saved. It replaces the current one in 72 hours; until then the current one still works.
recovery-key-field = Recovery key
recovery-key-file-intro = Counted recovery key
recovery-key-cancel-done = The new key is cancelled.
recovery-check-body = Type or paste your recovery key once.
recovery-check-open-file = Open file
recovery-check-done = Done
compromised-new-key = Save your new recovery key now: it replaces the old one.
pending-reset-title = Reset requested
pending-reset-body = It takes effect on { $when }. Not you? Cancel it with your password.
pending-reset-cancel = Cancel the reset
pending-reset-cancelled = The reset is cancelled.
undelivered-notice-title = Security email not sent
undelivered-password-changed = Your password was changed
undelivered-recovery-key-set = Recovery key created
undelivered-recovery-key-replacement = New recovery key requested
undelivered-reset-requested = Account reset requested
undelivered-reset-cancelled = Reset cancelled
undelivered-account-recovered = Account recovered
undelivered-reset-undone = Account restored
undelivered-account-disabled = Account disabled
login-forgot = Forgot password?
forgot-title = Forgot your password
forgot-body = Enter your email. If it has an account, we send a link to choose a new password.
forgot-submit = Send the link
forgot-sent = If this address has an account, a link is on its way. It expires in 24 hours.
reset-title = Get your account back
reset-with-key-body = Enter your recovery key and a new password: everything comes back as it was.
reset-submit-key = Recover my account
reset-no-key = I don’t have my recovery key
reset-without-key-title = Reset without the recovery key
reset-without-key-body = Your account starts again with a new password in 72 hours. Your projects come back from your devices and share links; your preferences, payment details and friend codes do not. Until then, your current password still works and can cancel it.
reset-name = Your name
reset-submit-request = Reset my account
reset-requested = Done. Your new password works from { $when }. Until then your current password still works and can cancel it.
reset-pending-already = A reset is already pending until { $when }. A new request starts the 72 hours again.
recovered-done = Your account is back. Your other devices were signed out.
session-ended = You are signed out. Sign in again: your projects are still here.
login-reset-undoable = This password was replaced by a reset in the last 30 days. If you did not ask for it, undo it: your account comes back as it was.
login-undo-reset = Undo the reset
reset-undone = The reset is undone. Your account is back as it was.
error-reset-pending = This new password works once the reset takes effect, 72 hours after it was requested.
error-reset-blocks-key-change = A reset of this account is pending. This change works again once it takes effect or is cancelled.
error-account-disabled = This account was deleted shortly after a reset and is waiting to be erased. The previous password can still undo the reset.
error-deletion-held = A reset or key change is pending. To delete now, enter the recovery key you had before it.
error-recovery-key-invalid = This recovery key does not open this account.
error-recovery-key-held = This new key isn’t active yet.
error-project-key-required = This project needs its key. Open it again from its share link.
names-or = { $first } or { $last }
participants-admin-badge = Admin
edit-project-succession = If the last admin leaves the project, the member with an account who joined earliest becomes admin.
member-sheet-account = Member with an account
member-actions = Actions for { $name }
member-make-admin = Make admin
member-make-admin-hint = Will be able to change the project key and remove someone.
member-made-admin = { $name } is now an admin.
group-security = Project security
group-security-admin = Project security · you’re an admin
group-rotate = Change the project key
group-rotate-hint = If the project link was compromised: former holders of the link lose access to the project.
group-remove = Remove someone from the project
group-remove-hint = Removes their access and changes the key at the same time.
group-admins-only = Admins only.
group-admins-only-account = Only for admins, who have an account.
group-ask-admin = Ask { $names }, the project’s admin.
group-ask-admins = Ask { $names }, the project’s admins.
group-ask-an-admin = Ask one of the project’s admins.
group-with-account = With an account
group-free = Free
group-sign-in-hint = An admin of the project, { $names }, can then give you the role.
group-sign-in-hint-any = An admin of the project can then give you the role.
group-no-admin = This project has no admin, so its key can’t change.
group-hide = Hide someone
group-hide-hint = Hides them from the lists without removing their access: the link and the key still work.
group-recreate-hint = This project has no admin. To remove someone, create a new project.
group-recreate = Create a new project
group-no-admin-yet = This project has no admin yet.
group-creator-hint = Only you can become admin of this project, by creating an account.
group-creator-elsewhere-hint = Only the person who created the project can become its admin, by creating an account. Otherwise, create a new project to remove someone.
member-revoke-admin = Remove admin role
member-revoke-admin-hint = Will no longer be able to change the project key or remove someone.
member-revoked-admin = { $name } is no longer an admin.
member-step-down = Stop being admin
member-step-down-hint = You will no longer be able to change the project key or remove someone.
member-stepped-down = You’re no longer an admin.
member-remove = Remove from the project
member-remove-hint = Changes the project key: { $name } won’t be able to read anything new.
member-hide = Hide from the lists
error-user-not-admin = This member is not an admin.
error-creator-proof-invalid = This device did not create this project.
error-project-has-admin = This project already has an admin.
error-stale-rev = This was changed on another device meanwhile. Try again.
error-rev-required = A newer version of the app is needed to save this change. Update the app.
participants-reloaded = Someone changed the participants meanwhile. They have been reloaded: check them and save again.
participants-reload-unreadable = Some participants can’t be read on this device, so the changes to participants were not saved. Open the project again.
error-not-project-admin = Only the project’s admins can do this.
error-user-not-claimed = This participant has no account, so they can’t be an admin.
error-project-key-rotated = The project key changed. Ask a member for the new link.
error-project-rotating = The project key is being changed. Try again in a moment.
error-rotation-expired = This key change took too long and was cancelled. Start again.
error-rotation-rows-changed = The project changed during the key change. Start again.
project-rotated-title = You no longer have access to this project
project-rotated-body = This project’s key was changed by the admin. Ask them for the new link.
store-locked-title = Your saved data is locked
store-locked-body = Counted could not open the data saved on this phone. Unlock your phone, then try again.
store-lost-title = This phone lost the key to its data
store-lost-body = Counted can no longer open the data saved on this phone. Reset it to start again: projects saved to your account come back when you sign in.
store-retry = Try again
store-reset = Reset this phone
store-reset-warning = Projects that are not saved to an account will be lost for good.
store-reset-confirm = Reset and lose them
store-memory-title = This phone can’t keep your data safe
store-memory-body = Counted saves nothing on it. Sign in each time you open the app, and your projects are there.
set-aside-title = Missing projects found: { $count }
set-aside-delete-title = Delete these projects?
set-aside-delete-message = This device will lose them for good.
project-rotated-open-link = Open a link
rotation-remove-title = Remove { $name } from the project?
rotation-rotate-title = Change the project key?
rotation-remove-body = Removing a member means generating a new key. The new link will need to be shared with the users who don’t have an account.
rotation-rotate-body = Former holders of the link will lose access to the project. The new link will need to be shared with the users who don’t have an account.
rotation-boxed =
    { $count ->
        [0] No other member will get the key automatically
        [one] { $count } member will get the key automatically
       *[other] { $count } members will get the key automatically
    }
rotation-by-link-title = Users you’ll need to send the new link to
rotation-by-link-hint = These users don’t have an account. You’ll send them the link right after.
rotation-names-and = { $first } and { $last }
rotation-names-and-others =
    { $names } and { $count ->
        [one] { $count } other
       *[other] { $count } others
    }
rotation-confirm-remove = Remove and change the key
rotation-confirm-rotate = Change the key
claims-reset = Reset who’s who
claims-reset-title = Reset who’s who?
claims-reset-body = Every member confirms their participant again.
claims-reset-first = Reset who’s who first
claims-unsynced = Waiting for a sync
claims-readable = Who’s who is readable again
rotation-sealed =
    { $count ->
        [one] { $shown } item re-encrypted
       *[other] { $shown } items re-encrypted
    }
rotation-done-title = New key in place
rotation-done-removed = { $name } is no longer part of the project.
rotation-done-rotated = The project key changed.
rotation-done-boxed =
    { $count ->
        [0] No other member got the key automatically.
        [one] { $count } member got the key automatically.
       *[other] { $count } members got the key automatically.
    }
rotation-new-link =
    { $count ->
        [0] New project link
        [one] New link to send · { $count } user without an account
       *[other] New link to send · { $count } users without an account
    }
rotation-link-renewed = The link was renewed successfully.
security-securing = Securing…
login-securing-finish = Finish on the device you used.
login-securing-recovery = Use recovery key
login-securing-reset = Reset password
security-recovery-check = To check
fault-title = Server problem
fault-waiting = Waiting
fault-ask-link = Ask for link
fault-replace-keys = Replace keys
fault-ask-message = Can you send me the link to “{ $name }” again?
fault-to-redo = To redo
fault-redo-remove = Remove { $name }
manifest-key-change = Key changing
manifest-member-check = Waiting for a member
history-key-changed = Project key changed
history-member-removed = { $name } is no longer part of the project
history-claim-converted = Account link updated: { $name }
project-rotated-row-hint = Its key changed. Ask for the new link.

## Settings and Friends redesign (docs/plans/friends-settings-redesign.md)
settings-group-sharing = Sharing
settings-group-help = Help and information
settings-recovery-key-created = Created
settings-recovery-key-missing = To create
settings-recovery-key-replacing = Replacement pending
settings-password = Password
settings-recovery-key-footnote = Without a recovery key, a forgotten password erases your preferences, payment details and friend codes.
erase-device-row = Erase this device
erase-device-row-hint = Signs you out and deletes the data saved on this device.
account-delete-hint = Immediate and permanent.
settings-open-source = Open source, AGPL-3.0
settings-upsell-short = Without an account, your projects stay on this device. With one, they follow you everywhere, encrypted.
settings-locked-group = With an account
settings-locked-payment-short = Seen by those who owe you
payment-methods-title = Payment methods
payment-methods-row-hint = Shared with your friends
payment-methods-intro = Shared with your friends. Encrypted with your account.
payment-methods-footnote = A payment method is shared (max 20) with the members of your projects in the Settle up tab.
payment-method-shared-pill = Shared
payment-method-share-groups = Share in your groups
payment-method-label-optional = Name (optional)
payment-method-delete-confirm-title = Delete this payment method?
payment-method-delete-confirm-message = { $name } will no longer be shown in your projects.
payment-methods-empty-title = No payment method
payment-methods-empty-body = Add your IBAN or payment app: those who owe you will see it.
payment-method-masked = { $kind } ending in { $last }
friends-to-check = To check
friends-code-changed-row = Their code changed
friends-own-code = Your safety code
friends-own-code-hint = Your friends see this code when they open your page. If it is the same on theirs, they are really inviting you.
friends-received = Received
friends-received-on = Received on { $date }
friends-pending = Pending
friends-from-project = From a project
friends-accept-label = Accept { $email }'s request
friends-decline-label = Decline { $email }'s request
friends-send = Send
friends-sent-hint = No account yet? Let them know: the message invites them to sign up with this address.
friends-add-shares = This person will see your name and address: { $name }, { $email }
friends-shared-projects = Shared projects
friends-shared-count = { $count ->
    [one] { $count } shared project
   *[other] { $count } shared projects
}
friends-shared-all = Show all
friends-name-pending = No name yet
settings-name-title = Your name
name-shared-hint = Your friends see this name
name-not-shown = This name can’t be shown. Change it.
friends-mail-checkbox = Also email them an invitation
friends-mail-helper = Email isn’t end-to-end encrypted and will be handled by our provider. Your address will appear in the email sent.
friends-mail-learn-more = Learn more
friends-sent-mail-hint = Counted emails this address, unless it had an invitation recently or opted out.
friends-sent-private-hint = Nothing left the encryption.
friends-add-another = Add another
unsubscribe-title = Invitation emails
unsubscribe-body = Stop every invitation email from Counted to this address? Your friends can still invite you in the app.
unsubscribe-kept = To keep this choice, Counted stores a fingerprint of the address, never the address itself.
unsubscribe-confirm = Never email me invitations
unsubscribe-done = Done. Counted won’t send invitation emails to this address again.
friends-their-code = Their safety code
friends-code-compare-hint = Read it together. They must see this same code at the top of their Friends page.
friends-no-key-hint = Not ready yet: their key is created the next time they open Counted. Until then, you can't invite them.
friends-remove-row = Remove from my friends
friends-new-code = New code
friends-key-changed-hint-short = Check this code together, outside this app. Until then, their invitations are blocked.
friends-kem-changed-title = Their key was replaced
friends-kem-changed-body = The post-quantum part of their key changed, but not their code. Securing an account changes both, so someone may have substituted this key. Invitations with them stay blocked.
friends-kem-changed-hint = You can remove them, then send a new request: their key will be pinned again.
friends-key-unsigned-body = Their keys don’t match their code. Invitations with them stay blocked.
friends-compare-again = Compare again
friends-verified = Verified
friends-verified-hint = Any key change asks you to compare again.
friends-qr = QR code
friends-qr-scan = Scan their QR
friends-qr-match = Codes match
friends-qr-mark = Mark verified
friends-qr-mismatch = Codes differ
friends-qr-none = No code found
friends-pending-sheet = Request sent, pending.
friends-withdraw-row = Cancel the request
friends-empty-title = No friends yet
friends-empty-body = Add someone by email, then invite them to a project without sharing a link.
friends-requests-empty-title = No requests
friends-requests-empty-body = Requests you receive and send show up here.
friends-code-hidden = Your code is hidden.
friends-code-hidden-body = A key served for your account doesn't match this device. Invitations are off here.

### Link preview

share-preview-title = Our expenses on Counted
share-preview-description = Open the link to see the expenses and who owes what. No account needed, encrypted on your device.

### Currency names

currency-EUR = Euro
currency-AED = UAE Dirham
currency-AFN = Afghan Afghani
currency-ALL = Albanian Lek
currency-AMD = Armenian Dram
currency-AOA = Angolan Kwanza
currency-ARS = Argentine Peso
currency-AUD = Australian Dollar
currency-AWG = Aruban Florin
currency-AZN = Azerbaijani Manat
currency-BAM = Bosnia and Herzegovina Convertible Mark
currency-BBD = Barbadian Dollar
currency-BDT = Bangladeshi Taka
currency-BHD = Bahraini Dinar
currency-BIF = Burundian Franc
currency-BMD = Bermudian Dollar
currency-BND = Brunei Dollar
currency-BOB = Bolivian Boliviano
currency-BRL = Brazilian Real
currency-BSD = Bahamian Dollar
currency-BTN = Bhutanese Ngultrum
currency-BWP = Botswana Pula
currency-BYN = Belarusian Ruble
currency-BZD = Belize Dollar
currency-CAD = Canadian Dollar
currency-CDF = Congolese Franc
currency-CHF = Swiss Franc
currency-CLP = Chilean Peso
currency-CNY = Chinese Yuan
currency-COP = Colombian Peso
currency-CRC = Costa Rican Colón
currency-CUP = Cuban Peso
currency-CVE = Cape Verdean Escudo
currency-CZK = Czech Koruna
currency-DJF = Djiboutian Franc
currency-DKK = Danish Krone
currency-DOP = Dominican Peso
currency-DZD = Algerian Dinar
currency-EGP = Egyptian Pound
currency-ERN = Eritrean Nakfa
currency-ETB = Ethiopian Birr
currency-FJD = Fijian Dollar
currency-FKP = Falkland Islands Pound
currency-GBP = Pound Sterling
currency-GEL = Georgian Lari
currency-GHS = Ghanaian Cedi
currency-GIP = Gibraltar Pound
currency-GMD = Gambian Dalasi
currency-GNF = Guinean Franc
currency-GTQ = Guatemalan Quetzal
currency-GYD = Guyanese Dollar
currency-HKD = Hong Kong Dollar
currency-HNL = Honduran Lempira
currency-HTG = Haitian Gourde
currency-HUF = Hungarian Forint
currency-IDR = Indonesian Rupiah
currency-ILS = Israeli New Shekel
currency-INR = Indian Rupee
currency-IQD = Iraqi Dinar
currency-IRR = Iranian Rial
currency-ISK = Icelandic Króna
currency-JMD = Jamaican Dollar
currency-JOD = Jordanian Dinar
currency-JPY = Japanese Yen
currency-KES = Kenyan Shilling
currency-KGS = Kyrgyzstani Som
currency-KHR = Cambodian Riel
currency-KMF = Comorian Franc
currency-KPW = North Korean Won
currency-KRW = South Korean Won
currency-KWD = Kuwaiti Dinar
currency-KYD = Cayman Islands Dollar
currency-KZT = Kazakhstani Tenge
currency-LAK = Lao Kip
currency-LBP = Lebanese Pound
currency-LKR = Sri Lankan Rupee
currency-LRD = Liberian Dollar
currency-LSL = Lesotho Loti
currency-LYD = Libyan Dinar
currency-MAD = Moroccan Dirham
currency-MDL = Moldovan Leu
currency-MGA = Malagasy Ariary
currency-MKD = Macedonian Denar
currency-MMK = Myanmar Kyat
currency-MNT = Mongolian Tögrög
currency-MOP = Macanese Pataca
currency-MRU = Mauritanian Ouguiya
currency-MUR = Mauritian Rupee
currency-MVR = Maldivian Rufiyaa
currency-MWK = Malawian Kwacha
currency-MXN = Mexican Peso
currency-MYR = Malaysian Ringgit
currency-MZN = Mozambican Metical
currency-NAD = Namibian Dollar
currency-NGN = Nigerian Naira
currency-NIO = Nicaraguan Córdoba
currency-NOK = Norwegian Krone
currency-NPR = Nepalese Rupee
currency-NZD = New Zealand Dollar
currency-OMR = Omani Rial
currency-PAB = Panamanian Balboa
currency-PEN = Peruvian Sol
currency-PGK = Papua New Guinean Kina
currency-PHP = Philippine Peso
currency-PKR = Pakistani Rupee
currency-PLN = Polish Złoty
currency-PYG = Paraguayan Guaraní
currency-QAR = Qatari Riyal
currency-RON = Romanian Leu
currency-RSD = Serbian Dinar
currency-RUB = Russian Ruble
currency-RWF = Rwandan Franc
currency-SAR = Saudi Riyal
currency-SBD = Solomon Islands Dollar
currency-SCR = Seychellois Rupee
currency-SDG = Sudanese Pound
currency-SEK = Swedish Krona
currency-SGD = Singapore Dollar
currency-SHP = Saint Helena Pound
currency-SLE = Sierra Leonean Leone
currency-SOS = Somali Shilling
currency-SRD = Surinamese Dollar
currency-SSP = South Sudanese Pound
currency-STN = São Tomé and Príncipe Dobra
currency-SVC = Salvadoran Colón
currency-SYP = Syrian Pound
currency-SZL = Swazi Lilangeni
currency-THB = Thai Baht
currency-TJS = Tajikistani Somoni
currency-TMT = Turkmenistani Manat
currency-TND = Tunisian Dinar
currency-TOP = Tongan Paʻanga
currency-TRY = Turkish Lira
currency-TTD = Trinidad and Tobago Dollar
currency-TWD = New Taiwan Dollar
currency-TZS = Tanzanian Shilling
currency-UAH = Ukrainian Hryvnia
currency-UGX = Ugandan Shilling
currency-USD = US Dollar
currency-UYU = Uruguayan Peso
currency-UZS = Uzbekistani Som
currency-VES = Venezuelan Bolívar
currency-VND = Vietnamese Dong
currency-VUV = Vanuatu Vatu
currency-WST = Samoan Tala
currency-XAF = Central African CFA Franc
currency-XCD = East Caribbean Dollar
currency-XCG = Caribbean Guilder
currency-XOF = West African CFA Franc
currency-XPF = CFP Franc
currency-YER = Yemeni Rial
currency-ZAR = South African Rand
currency-ZMW = Zambian Kwacha
currency-ZWG = Zimbabwe Gold
badges-title = My badges
badges-row-count = { $earned } of { $total }
badges-collection = My collection
badges-family-discovery = Discovery
badges-family-security = Security
badges-family-together = Together
badges-family-personal = My expenses
badges-show = Show badges
badges-show-hint = The collection and "Badge earned" messages
badges-private = Nobody else sees these badges. They are worked out on your device and unlock nothing.
badges-earned-toast = Badge earned: { $name }.
badges-earned-on = Earned on { $date }
badges-locked = Not earned yet
badge-premier-ticket = First receipt
badge-premier-ticket-how = Scan a receipt to fill in an expense.
badge-touriste = Tourist
badge-touriste-how = Add an expense in a currency other than the project’s, for example in My expenses.
badge-recurrent = Recurring
badge-recurrent-how = Create a recurring expense.
badge-demenagement = Moving in
badge-demenagement-how = Import a project from Tricount.
badge-archiviste = Archivist
badge-archiviste-how = Export a project as CSV or JSON.
badge-hors-ligne = Offline
badge-hors-ligne-how = Change a project without a connection: the change is sent as soon as you are back online.
badge-sur-mesure = Made to measure
badge-sur-mesure-how = Create a custom category.
badge-cle-de-secours = Backup key
badge-cle-de-secours-how = Save your recovery key: it gets your projects back if you forget your password.
badge-code-verifie = Code checked
badge-code-verifie-how = Confirm a friend’s security code after a key change.
badge-cle-changee = Key changed
badge-cle-changee-how = Change a project’s first key.
badge-a-plusieurs = In good company
badge-a-plusieurs-how = Someone joins one of your projects with their own account.
badge-premier-ami = First friend
badge-premier-ami-how = Add someone as a friend.
badge-coordonnees-partagees = Details shared
badge-coordonnees-partagees-how = Share a payment method with your friends.
badge-premier-budget = First budget
badge-premier-budget-how = Set a budget in My expenses.
badge-budget-tenu = Budget kept
badge-budget-tenu-how = Stay under all your budgets for a full month in My expenses.
badges-shown = Badge shown
badges-shown-none = None
badges-shown-hint = Visible to the other members of your shared projects. None by default.
badge-premiere-heure = Early bird
badge-premiere-heure-how = Account created before 1 January 2027.
badge-anniversaire = Anniversary
badge-anniversaire-how = Years on Counted: { $years }
badge-shown-note = It says nothing about how reliable someone is and gives no rights in the project.
members-title = Members
members-hint = Tap a badge to see its details.
members-add = Add
members-share-link = Share link
members-add-confirm = Add { $count }
members-added = { $count ->
    [one] Member added
   *[other] { $count } members added
}
members-add-friend = Friend

# First project (docs/plans/onboarding-ux.md)
onboarding-question = Where to start?
onboarding-share = Share with friends
onboarding-track = Track my spending
personal-signedout-title = Your spending, just for you
personal-signedout-line = In a free, encrypted account.
personal-signedout-login = I already have an account
me-sign-in-title = Sign in again
me-sign-in-line = To open your expenses on this device.
me-restart = Start again
add-project-currency-fixed = Set once, at creation.
add-project-next = Next
add-project-people-title = Participants
add-project-me-placeholder = Your first name
participants-with = With
participants-guest-name = First name
participants-from-friends = From my friends
project-invite-title = Invite the participants

## Secret Santa (docs/plans/secret-santa.md)
santa-title-tag = Free Secret Santa generator, no email · Counted
santa-meta-description = Organise your Secret Santa in 2 minutes: a free draw with no account and no email, pairs to avoid and one link per person.
santa-h1 = Secret Santa organiser
santa-subtitle = Free name draw, in 2 minutes.
santa-chip-no-email = No email
santa-chip-no-account = No account
santa-chip-nothing-stored = Nothing stored
santa-app-link = The app
santa-step-event = 1 · The event
santa-step-people = 2 · The people
santa-step-draw = 3 · The draw
santa-event-name = Name
santa-event-name-placeholder = Family Christmas
santa-event-date = Date
santa-event-budget = Budget
santa-event-budget-placeholder = £30
santa-rules = Guidelines for everyone
santa-optional = (optional)
santa-rule-main = Handmade
santa-rule-occasion = Second-hand is fine
santa-rule-devine = Guess who gave what
santa-rule-emballage = Reusable wrapping
santa-rule-mot = Add a little note
santa-rule-other = Anything else? (e.g. theme: retro)
santa-next = Next
santa-back = Back
santa-local-note = Nothing leaves your browser: the draw happens on your device.
santa-organiser-in = I'm taking part too
santa-organiser-name = Your first name
santa-me = (me)
santa-add-person = Add a first name
santa-add = Add
santa-remove = Remove { $name }
santa-pairs = Pairs to avoid
santa-pairs-hint = These two people won't draw each other.
santa-pair = { $a } and { $b }
santa-pair-add = Add
santa-pair-remove = Remove this pair
santa-min-people = { $count } people minimum.
santa-problem-event = Give the event a name.
santa-problem-name = A first name is missing.
santa-problem-few = You need at least 4 people.
santa-problem-many = 50 people at most.
santa-problem-same = Two people have the same name.
santa-problem-no-draw = No draw is possible: remove a pair to avoid.
santa-kind = What kind of draw?
santa-kind-secret = Secret
santa-kind-revealed = Everything revealed
santa-per-person = Everyone gives a gift to
santa-one-person = 1 person
santa-two-people = 2 people
santa-summary = { $count } people
santa-draw = Draw names
santa-drawn = Names drawn
santa-drawn-text = The draw is done, you can now send each person their link.
santa-see-mine = See mine
santa-share = Share
santa-copy = Copy { $name }'s link
santa-sent = Sent
santa-copied = Link copied.
santa-links-note = The links stay in this browser. Come back to this page to send them again.
santa-redraw = Draw again
santa-redraw-warning = Links already sent will show the old draw. Tap again to confirm.
santa-new = New draw
santa-share-message = { $name }, here is your link for the "{ $event }" Secret Santa. If it doesn't open, open it in your browser.
santa-you-give = { $name }, you're giving a gift to
santa-and = { $a } and { $b }
santa-keep-secret = Keep it secret! This link is yours, don't forward it.
santa-all-pairs = Who gives to whom
santa-cta-title = Sharing the dinner bill?
santa-cta-text = Counted keeps the tab.
santa-cta = Discover
santa-organise-mine = Organise my own draw
santa-bad-link = This link is incomplete. Ask the organiser for it again.
santa-how = How it works
santa-how-1-title = Add the names
santa-how-1 = And the pairs to avoid if needed. 4 people minimum.
santa-how-2-title = Draw
santa-how-2 = Secret or everything revealed. Everyone treats 1 or 2 people.
santa-how-3-title = Send the links
santa-how-3 = By WhatsApp, text or anything you like. Everyone only sees their own.
santa-faq = Questions
santa-faq-email-q = Do I need an email address?
santa-faq-email-a = No. You send the links yourself, with the messaging app of your choice.
santa-faq-organiser-q = Can the organiser take part?
santa-faq-organiser-a = Yes. Their screen only shows them their own result.
santa-faq-seen-q = What do you see of our draw?
santa-faq-seen-a = Nothing. The draw happens in your browser and each result travels in the link, which our server never receives.
santa-faq-lost-q = What if I lose the links?
santa-faq-lost-a = They stay for 30 days in the browser that made the draw. Otherwise, draw again.
santa-pair-start = A pair to avoid
santa-you = (you)
santa-intro = Draw names for your gift exchange in 2 minutes. Everyone gets their own link and finds out who they give a gift to.
santa-tick-free = Free, no account, no email address
santa-tick-pairs = Pairs to avoid: a couple never draws each other
santa-tick-private = The draw happens in your browser: we see nothing
santa-banner-title = Sharing the Christmas dinner?
santa-banner-text = Counted splits the bills between friends. Encrypted, free.
santa-banner-cta = Discover Counted
santa-nav-features = Features
santa-nav-guides = Guides
santa-nav-help = Help
santa-open-app = Open the app
santa-copied-mark = Copied
santa-copy-short = Copy

widget-pick = Choose a project
widget-pick-action = Choose
widget-gone = Project unavailable
widget-new-month = New month
widget-open = Open
widget-sheet-title = Widget
widget-hide-amounts = Hide amounts
widget-amounts-hidden = Amounts hidden
widget-you = You
widget-pays-next = pays
widget-more =
    { $count ->
        [one] +{ $count } more
       *[other] +{ $count } more
    }
widget-owes-you = { $name } owes you
widget-you-owe = You owe { $name }
widget-list-empty = No project
widget-label-balance = Project balance
widget-label-list = My projects
app-fault-title = Counted stopped responding
app-fault-reload = Reload
boot-old-title = This browser is too old for Counted
boot-old-continue = Continue anyway
engine-old-title = Update Android System WebView to use Counted
error-certificate = Can’t connect securely. Check your phone’s date and time, or try another network.

undo = Undo
category-group-with = Group with…
category-group-title = Group “{ $name }”
category-group-confirm = Group
category-group-joined = “{ $name }” counted with “{ $parent }”
category-group-count =
    { $count ->
        [one] { $count } category
       *[other] { $count } categories
    }
category-group-head = main
category-group-about = About grouping
category-group-about-body = Categories are grouped in the statistics only. Projects keep their names.
category-group-separate = Separate
category-group-separate-name = Separate “{ $name }”
category-group-separate-all = Separate all
category-group-separated = “{ $name }” separated
category-group-separated-all =
    { $count ->
        [one] { $count } category separated
       *[other] { $count } categories separated
    }
category-group-counted = counted with “{ $name }”
category-group-counted-title = In All projects, counted with
category-group-only-you = Only you see this
charts-own-projects =
    { $count ->
        [one] { $count } project
       *[other] { $count } projects
    }
bulk-select = Select
bulk-selected =
    { $count ->
        [one] { $count } selected
       *[other] { $count } selected
    }
bulk-all = All
bulk-none = None
bulk-category-title = Category · { $count }
bulk-category-done =
    { $count ->
        [one] { $count } expense · { $category }
       *[other] { $count } expenses · { $category }
    }
