# Ελληνικά. Πλήρες, εκτός από τα νομικά κείμενα (legal-, terms-, privacy-), που υπάρχουν μόνο στα
# αγγλικά και τα γαλλικά και για κάθε μήνυμα ξεχωριστά επιστρέφουν στο en.ftl.

### Common

loading = Φόρτωση…
cancel = Ακύρωση
discard-title = Απόρριψη αλλαγών;
discard-message = Ό,τι έγραψες θα χαθεί.
discard = Απόρριψη
confirm = Επιβεβαίωση
retry = Δοκίμασε ξανά
delete = Διαγραφή
back = Πίσω
language = Γλώσσα
theme = Θέμα
theme-light = Φωτεινό
theme-dark = Σκοτεινό
theme-system = Συστήματος
theme-hint-device = Αποθηκεύεται μόνο σε αυτή τη συσκευή.
theme-hint-system = Ακολουθεί την εμφάνιση αυτής της συσκευής.

### Navigation

nav-main = Κύρια πλοήγηση
nav-projects = Έργα
nav-charts = Στατιστικά
nav-settings = Ρυθμίσεις
nav-personal = Προσωπικά
nav-friends-requests = { $count ->
    [one] { $count } αίτημα
   *[other] { $count } αιτήματα
}
nav-friends-codes = { $count ->
    [one] { $count } κωδικός προς έλεγχο
   *[other] { $count } κωδικοί προς έλεγχο
}
settings-waiting = προς ολοκλήρωση
dock-notice-title = Η κάτω μπάρα αλλάζει
dock-notice-personal = Καρτέλα Προσωπικά
dock-notice-friends = Καρτέλα Φίλοι
dock-notice-charts = Στην κορυφή της σελίδας Έργα και κάθε έργου
dock-notice-settings = Πάνω δεξιά στη σελίδα Έργα

### Connectivity

offline-banner = Εκτός σύνδεσης
offline-pending =
    { $count ->
        [one] { $count } σε εκκρεμότητα
       *[other] { $count } σε εκκρεμότητα
    }

sync-conflict-edit = Σύγκρουση: η επεξεργασία του «{ $name }» απέτυχε (το στοιχείο διαγράφηκε). Παραλείφθηκε.
sync-conflict-other = Σύγκρουση: η ενέργεια στο «{ $name }» απέτυχε (το στοιχείο διαγράφηκε). Παραλείφθηκε.
sync-error = Σφάλμα συγχρονισμού: { $reason }
sync-held = Η αλλαγή στο «{ $name }» δεν στάλθηκε. Παραμένει σε αυτή τη συσκευή.
sync-held-unnamed = Μια αλλαγή δεν στάλθηκε. Παραμένει σε αυτή τη συσκευή.
sync-storage-full = Ο χώρος αποθήκευσης αυτής της συσκευής είναι πλήρης: ο συγχρονισμός σταμάτησε. Οι αλλαγές σου μένουν εδώ και θα σταλούν αργότερα.
queue-not-saved = Αυτή η αλλαγή δεν αποθηκεύτηκε σε αυτή τη συσκευή. Δεν άλλαξε τίποτα.
unsent-title = Αλλαγές που δεν στάλθηκαν
unsent-row-hint = Αυτές οι αλλαγές δεν μπορούν να σταλούν από αυτή τη συσκευή προς το παρόν. Μένουν εδώ μέχρι να μπορούν να σταλούν ή μέχρι να τις απορρίψεις.
unsent-body = Πάτησε μια αλλαγή για να την απορρίψεις.
unsent-body-choice = Πάτησε μια αλλαγή για να τη δεις ή να την απορρίψεις.
unsent-unnamed = Αλλαγή χωρίς όνομα
unsent-discard-title = Απόρριψη αυτής της αλλαγής;
unsent-discard-message = Θα διαγραφεί από αυτή τη συσκευή και δεν θα σταλεί ποτέ.
unsent-discard-failed = Αυτή η αλλαγή δεν μπόρεσε να απορριφθεί: ο χώρος αποθήκευσης αυτής της συσκευής είναι πλήρης.
choice-toast = Η αλλαγή σου στο «{ $name }» δεν στάλθηκε: περιμένει την επιλογή σου.
choice-toast-unnamed = Μια αλλαγή δεν στάλθηκε: περιμένει την επιλογή σου.
choice-badge = Χρειάζεται επιλογή
choice-unsent-waiting = Περιμένει την επιλογή σου
choice-unsent-discard-only = Μπορεί μόνο να απορριφθεί
choice-kind-edit = Αλλαγή δαπάνης
choice-kind-delete = Διαγραφή δαπάνης
choice-kind-add = Νέα δαπάνη
choice-kind-project = Αλλαγή έργου
choice-conflict-title = Τι θέλεις να κρατήσεις;
choice-conflict-body = Το ίδιο άλλαξε στο έργο πριν σταλεί η αλλαγή σου. Για κάθε μέρος, διάλεξε τι κρατάς. Μέχρι τότε, η αλλαγή σου μένει σε αυτή τη συσκευή.
choice-part-money = Ποσό και κατανομή
choice-part-project = Όνομα και περιγραφή
choice-part-newer = Αυτό το μέρος δεν μπορεί να εμφανιστεί εδώ. Ενημέρωσε την εφαρμογή για να διαλέξεις.
choice-theirs = Τώρα στο έργο
choice-theirs-by = Αλλαγή από { $name }
choice-mine = Η αλλαγή σου
choice-keep-mine = Κράτα τη δική μου
choice-keep-theirs = Κράτα αυτό του έργου
choice-keep-theirs-hint = Η αλλαγή σου σε αυτό το μέρος θα απορριφθεί.
choice-pick-each = Για κάθε μέρος, διάλεξε τι κρατάς.
choice-apply = Αποθήκευση επιλογών
choice-discard-mine = Απόρριψη της αλλαγής μου
choice-changed-again = Αυτή η δαπάνη άλλαξε ξανά στο έργο μετά την επιλογή σου. Διάλεξε ξανά.
choice-gone-title = Αυτή η δαπάνη διαγράφηκε
choice-gone-body = Διαγράφηκε πριν σταλεί η αλλαγή σου και θα μείνει διαγραμμένη. Αν τη χρειάζεσαι ακόμα, αντέγραψε ό,τι είχες καταχωρίσει ή πρόσθεσε μια νέα δαπάνη.
choice-gone-new-title = Δεν ήταν δυνατή η προσθήκη αυτής της δαπάνης
choice-gone-new-body = Το έργο διαγράφηκε ή δεν συμμετέχεις πια σε αυτό. Αν χρειάζεσαι ακόμα τη δαπάνη, αντέγραψε ό,τι είχες καταχωρίσει.
choice-gone-project-title = Αυτό το έργο διαγράφηκε
choice-gone-project-body = Διαγράφηκε πριν σταλεί η αλλαγή σου και θα μείνει διαγραμμένο. Να το έργο όπως το είδε αυτή η συσκευή, με την αλλαγή σου.
choice-entered = Ό,τι είχες καταχωρίσει
choice-copy-all = Αντιγραφή όλων
choice-copy-value = Αντιγραφή αυτής της τιμής
choice-discard = Απόρριψη αυτής της αλλαγής
choice-remove-title = Αυτή η δαπάνη άλλαξε
choice-remove-body = Άλλαξε στο έργο πριν σταλεί η διαγραφή σου. Να η δαπάνη όπως είναι τώρα.
choice-remove-keep = Κράτα τη δαπάνη
choice-remove-anyway = Διαγραφή ούτως ή άλλως
choice-remove-confirm-title = Διαγραφή αυτής της δαπάνης;
choice-remove-confirm-body = Αυτή η διαγραφή περιμένει την επιβεβαίωσή σου. Να η δαπάνη όπως είναι τώρα.
choice-move-body = Άλλαξε στο έργο πριν σταλεί η μετακίνησή σου. Δεν μετακινήθηκε τίποτα. Να η δαπάνη όπως είναι τώρα. Αν τη μετακινήσεις ούτως ή άλλως, αυτή η αλλαγή θα χαθεί.
choice-move-cancel = Ακύρωση μετακίνησης
choice-move-anyway = Μετακίνηση ούτως ή άλλως
choice-moved-body = Αντιγράφηκε στο «{ $project }» και μετά άλλαξε εδώ, πριν αφαιρεθεί από αυτό το έργο. Προς το παρόν βρίσκεται και στα δύο έργα. Να αυτή του έργου αυτού όπως είναι τώρα. Αν τη μετακινήσεις ούτως ή άλλως, αυτή η αλλαγή θα χαθεί.
choice-part-status = Κατάσταση
choice-on-device = Σε αυτή τη συσκευή
choice-on-device-body = Αυτή η αλλαγή περιμένει την επιβεβαίωσή σου. Για κάθε μέρος, διάλεξε τι κρατάς. Μέχρι τότε, η αλλαγή σου μένει σε αυτή τη συσκευή.
choice-unreadable-expense = Αυτή η δαπάνη δεν μπορεί να ελεγχθεί αυτή τη στιγμή. Δοκίμασε ξανά όταν συνδεθείς.
choice-unreadable-project = Αυτό το έργο δεν μπορεί να ελεγχθεί αυτή τη στιγμή. Δοκίμασε ξανά όταν συνδεθείς.
choice-nothing-left = Δεν είχε μείνει τίποτα για απόρριψη: αυτή η αλλαγή είχε ήδη σταλεί ή απορριφθεί.

### Errors

error-network = Δεν είναι δυνατή η σύνδεση με τον διακομιστή. Έλεγξε τη σύνδεσή σου στο διαδίκτυο.
error-rate-limited = Ο διακομιστής είναι απασχολημένος. Δοκίμασε ξανά σε λίγο.
error-generic = Κάτι πήγε στραβά. Δοκίμασε ξανά.

error-invalid-email = Αυτή η διεύθυνση email δεν είναι έγκυρη.
error-invalid-password = Αυτός ο κωδικός δεν είναι έγκυρος.
error-password-too-short = Ο κωδικός πρέπει να έχει τουλάχιστον 12 χαρακτήρες.
error-client-outdated = Αυτή η έκδοση της εφαρμογής είναι παλιά. Ενημέρωσέ την για να συνδεθείς.
error-invalid-link = Αυτός ο σύνδεσμος δεν είναι έγκυρος.
error-batch-too-large = Πάρα πολλά στοιχεία ταυτόχρονα.
error-payers-required = Επίλεξε τουλάχιστον έναν πληρωτή.
error-debtors-required = Επίλεξε τουλάχιστον ένα άτομο που χρωστάει.
error-duplicate-participant = Ένας συμμετέχων εμφανίζεται δύο φορές στην ίδια πλευρά.
error-participant-not-in-project = Αυτός ο συμμετέχων δεν ανήκει σε αυτό το έργο.
error-too-many-participants = Πάρα πολλοί συμμετέχοντες για μία δαπάνη.
error-invalid-credentials = Λάθος email ή κωδικός.
error-unauthenticated = Συνδέσου για να το κάνεις αυτό.
error-email-not-verified = Η διεύθυνση email σου δεν έχει επαληθευτεί ακόμα.
error-project-not-found = Αυτό το έργο δεν υπάρχει πια.
error-expense-not-found = Αυτή η δαπάνη δεν υπάρχει πια.
error-storage-full = Ο χώρος αποθήκευσης είναι γεμάτος: το κλειδί αυτού του έργου δεν αποθηκεύτηκε σε αυτή τη συσκευή. Κράτα τον σύνδεσμο κοινοποίησης.
error-user-not-found = Αυτός ο συμμετέχων δεν υπάρχει πια.
error-tricount-not-found = Το Tricount δεν βρέθηκε ή το API του επέστρεψε σφάλμα.
error-too-many-members = Αυτό το έργο έφτασε το όριο μελών.
error-identity-taken = Ένας άλλος λογαριασμός έχει ήδη διεκδικήσει αυτόν τον συμμετέχοντα.
error-claim-proof-invalid = Αυτή η συσκευή δεν έχει το κλειδί του έργου, οπότε δεν μπορεί να διεκδικήσει συμμετέχοντα. Άνοιξε ξανά τον σύνδεσμο κοινής χρήσης.
error-user-has-payments = Αυτός ο συμμετέχων έχει δαπάνες στο έργο και δεν μπορεί να αφαιρεθεί.
error-resend-cooldown = Περίμενε 60 δευτερόλεπτα πριν ζητήσεις νέο email.
error-self-friend-request = Δεν μπορείς να προσθέσεις τον εαυτό σου ως φίλο.
error-not-a-friend = Μπορείς να προσκαλέσεις μόνο άτομα από τη λίστα φίλων σου.
error-friend-has-no-key = Αυτός ο φίλος δεν έχει ανοίξει ακόμα την τελευταία έκδοση της εφαρμογής. Ζήτησέ του να συνδεθεί μία φορά και δοκίμασε ξανά.
error-friend-request-not-found = Αυτό το αίτημα φιλίας δεν υπάρχει πια.
error-invitation-not-found = Αυτή η πρόσκληση δεν υπάρχει πια.
error-too-many-friend-requests = Πάρα πολλά αιτήματα φιλίας προς το παρόν. Δοκίμασε αύριο.
error-too-many-invitations = Πάρα πολλές προσκλήσεις σε εκκρεμότητα.
error-invalid-kdf-salt = Οι ρυθμίσεις κρυπτογράφησης δεν είναι έγκυρες. Ενημέρωσε την εφαρμογή και δοκίμασε ξανά.
error-mixed-project-batch = Αυτά τα άτομα δεν ανήκουν όλα στο ίδιο έργο.
error-invalid-payload = Αυτή η έκδοση της εφαρμογής έστειλε δεδομένα που ο διακομιστής δεν δέχεται. Ενημέρωσέ την και δοκίμασε ξανά.
error-invalid-public-key = Το κλειδί κρυπτογράφησής σου δεν είναι έγκυρο. Ενημέρωσε την εφαρμογή και δοκίμασε ξανά.
error-display-name-stale = Το όνομά σου άλλαξε σε άλλη συσκευή. Δοκίμασε ξανά.
error-payment-methods-stale = Τα στοιχεία πληρωμής σου άλλαξαν σε άλλη συσκευή. Κάνε ανανέωση και δοκίμασε ξανά.

### Auth

field-email = Email
field-email-placeholder = esy@paradeigma.gr
field-password = Κωδικός
field-name = Όνομα
field-name-placeholder = Μαρία Παπαδοπούλου

login-title = Σύνδεση
login-submit = Σύνδεση
login-submitting = Σύνδεση…
login-password-placeholder = Ο κωδικός σου
login-no-account = Δεν έχεις λογαριασμό ακόμα;
login-unverified = Η διεύθυνση email σου δεν έχει επαληθευτεί ακόμα. Έλεγξε τα εισερχόμενά σου ή στείλε ξανά τον σύνδεσμο.
login-maybe-unverified = Μόλις έκανες εγγραφή; Επιβεβαίωσε πρώτα τη διεύθυνσή σου με τον σύνδεσμο που σου στείλαμε ή στείλ' τον ξανά.
login-resend = Αποστολή του συνδέσμου επαλήθευσης ξανά
login-resending = Αποστολή…
login-resend-sent = Το email στάλθηκε - έλεγξε τα εισερχόμενά σου.

register-submit = Δημιουργία λογαριασμού
register-submitting = Δημιουργία…
register-have-account = Έχεις ήδη λογαριασμό;
register-password-placeholder = Τουλάχιστον 12 χαρακτήρες
register-password-warning = Σημείωσε τον κωδικό σου: δεν τον βλέπουμε ποτέ και δεν μπορούμε να σου τον επιστρέψουμε.
register-check-email-title = Έλεγξε το email σου
register-email-sent = Το email στάλθηκε
register-email-sent-hint = Πάτησε τον σύνδεσμο στα εισερχόμενά σου για να ενεργοποιήσεις τον λογαριασμό σου.
register-not-received-prefix = Δεν το έλαβες; Έλεγξε τον φάκελο ανεπιθύμητων ή
register-sign-in-link = συνδέσου
register-not-received-suffix = για να σταλεί ξανά ο σύνδεσμος.
register-terms-prefix = Δημιουργώντας λογαριασμό αποδέχεσαι τους
register-terms-link = όρους χρήσης
register-terms-and = και την
register-privacy-link = πολιτική απορρήτου μας
register-invited-title = Ένα αίτημα κοινής χρήσης σε περιμένει
register-invited-body = Δημιούργησε τον λογαριασμό σου με τη διεύθυνση που έλαβε την πρόσκληση: το αίτημα θα εμφανιστεί εκεί.
register-email-from-link = Συμπληρώθηκε από τον σύνδεσμο: έλεγξε ότι είναι η διεύθυνσή σου.
register-perks-title = Με λογαριασμό
register-perk-friends = Οι φίλοι σε προσθέτουν με τη διεύθυνσή σου
register-perk-payment = Μοιράσου τα στοιχεία πληρωμής σου με ένα πάτημα
register-continue-without = Συνέχεια χωρίς λογαριασμό
register-continue-without-hint = Το αίτημα περιμένει 30 ημέρες: δημιούργησε λογαριασμό με αυτή τη διεύθυνση όποτε θέλεις.

settings-title = Ρυθμίσεις
settings-preferences = Προτιμήσεις
settings-preferences-local = Αποθηκεύονται σε αυτήν τη συσκευή.
settings-preferences-synced = Συγχρονισμένες με τον λογαριασμό σου, κρυπτογραφημένες.
settings-anonymous-title = Δεν είσαι συνδεδεμένος
settings-upsell-title = Τα έργα σου, σε κάθε συσκευή
settings-upsell-free = Δωρεάν

account-logout = Αποσύνδεση
account-logging-out = Αποσύνδεση…
account-delete-title = Διαγραφή του λογαριασμού μου
account-delete-confirm-title = Διαγραφή λογαριασμού
account-delete-confirm-message = Ο λογαριασμός σου, οι συνεδρίες σου και η λίστα έργων σου θα διαγραφούν οριστικά. Χωρίς τον κωδικό σου, τα κρυπτογραφημένα δεδομένα ενός κοινού έργου γίνονται αδιάβαστα για σένα - αυτό δεν αναιρείται.
erase-device-title = Διαγραφή αυτής της συσκευής;
erase-device-body = Τα έργα, τα κλειδιά τους και η προσωρινή μνήμη αυτής της συσκευής θα διαγραφούν και μετά η συνεδρία θα τερματιστεί. Τα έργα σου παραμένουν στον λογαριασμό σου: συνδέσου ξανά για να τα πάρεις πίσω.
erase-device-checking = Ελέγχω αν τα έργα σου είναι στον λογαριασμό σου…
erase-device-pending = Αλλαγές που περιμένουν αποστολή: { $count }. Συνδέσου ξανά στο διαδίκτυο και δοκίμασε πάλι.
erase-device-pending-unsent = Αλλαγές που δεν μπορούν να σταλούν: { $count }. Απόρριψέ τες στις «Αλλαγές που δεν στάλθηκαν» και δοκίμασε πάλι.
erase-device-unreachable = Δεν ήταν δυνατό να ελεγχθεί αν τα έργα σου είναι στον λογαριασμό σου. Έλεγξε τη σύνδεσή σου και δοκίμασε πάλι.
erase-device-at-risk = Αυτά τα έργα δεν είναι στον λογαριασμό σου και θα χαθούν. Για να τα κρατήσεις, ακύρωσε και αντίγραψε πρώτα τον σύνδεσμό τους:
erase-device-unconfirmed = Ένα έργο που δημιουργήθηκε σε αυτή τη συσκευή δεν έχει επιβεβαιωθεί από τον διακομιστή. Αν υπάρχει, μόνο αυτή η συσκευή έχει το κλειδί του, και με τη διαγραφή χάνεται οριστικά.
erase-device-unconfirmed-other-account = Δημιουργήθηκε με άλλο λογαριασμό: για να το κρατήσεις, συνδέσου πρώτα με αυτόν τον λογαριασμό.
erase-device-unfinished = Η ασφάλιση δεν ολοκληρώθηκε: μετά τη διαγραφή, αυτή η συσκευή δεν θα μπορεί πια να την ολοκληρώσει.
erase-device-confirm = Διαγραφή και αποσύνδεση
erase-device-confirm-anyway = Διαγραφή ούτως ή άλλως
erase-device-erasing = Διαγραφή…

settings-payment-methods = Στοιχεία πληρωμής
payment-method-kind = Μέθοδος
payment-method-kind-other = Άλλο
payment-method-label = Όνομα
payment-method-label-placeholder = Κύριος λογαριασμός
payment-method-value = Στοιχεία
payment-method-value-placeholder = IBAN, αριθμός τηλεφώνου, όνομα χρήστη…
payment-method-add = Προσθήκη
payment-method-deleted = Η μέθοδος πληρωμής διαγράφηκε.
payment-method-value-required = Συμπλήρωσε τα στοιχεία κάθε μεθόδου πληρωμής ή αφαίρεσέ την.
payment-method-label-required = Δώσε όνομα στην προσαρμοσμένη μέθοδό σου.
payment-method-too-long = Είναι πολύ μεγάλο - συντόμευσέ το.
payment-method-invalid-characters = Αφαίρεσε αλλαγές γραμμής ή αόρατους χαρακτήρες.
payment-method-limit = Μπορείς να αποθηκεύσεις έως { $max } μεθόδους πληρωμής.
payment-methods-saved = Τα στοιχεία πληρωμής αποθηκεύτηκαν.
payment-methods-offline = Πρέπει να είσαι συνδεδεμένος για να αποθηκεύσεις τα στοιχεία πληρωμής.
payment-methods-stale = Τα στοιχεία πληρωμής σου άλλαξαν σε άλλη συσκευή. Φορτώθηκαν ξανά - δοκίμασε ξανά.
payment-methods-key-missing = Συνδέσου ξανά για να διαχειριστείς τα στοιχεία πληρωμής σου.
payment-method-copy = Αντιγραφή { $name }
payment-method-copied = Αντιγράφηκε.
payment-method-copy-failed = Δεν ήταν δυνατή η αντιγραφή - επίλεξε το κείμενο και αντέγραψέ το με το χέρι.

verify-email-checking = Επαλήθευση της διεύθυνσης email σου…
verify-email-welcome = Το email επαληθεύτηκε - καλώς ήρθες στο Counted!
verify-email-request-waiting = Το email επαληθεύτηκε. Ένα αίτημα κοινής χρήσης σε περιμένει.
verify-email-back-to-login = Πίσω στη σύνδεση
verify-email-intro = Πληκτρολόγησε τον κωδικό σου για να επιβεβαιώσεις ότι αυτή η διεύθυνση είναι δική σου.
verify-email-submit = Επαλήθευση της διεύθυνσής μου
verify-email-link-damaged = Αυτός ο σύνδεσμος φαίνεται ελλιπής. Άνοιξέ τον ξανά από το email ή αντίγραψέ τον ολόκληρο στο πρόγραμμα περιήγησής σου.
verify-email-link-dead = Αυτός ο σύνδεσμος δεν λειτουργεί πια. Ίσως έληξε (οι σύνδεσμοι ισχύουν 24 ώρες) ή αντικαταστάθηκε από νεότερη εγγραφή. Άνοιξε το πιο πρόσφατο email ή πάρε νέο σύνδεσμο παρακάτω.
verify-email-new-link = Πάρε νέο σύνδεσμο

### Project status

project-archive = Αρχειοθέτηση
project-sheet-invite = Πρόσκληση
project-sheet-recurring = Επαναλαμβανόμενες
project-sheet-edit = Επεξεργασία έργου
project-sheet-close = Κλείσιμο έργου
project-sheet-archive = Αρχειοθέτηση έργου
project-sheet-reopen = Άνοιγμα έργου ξανά
project-sheet-unarchive = Επαναφορά έργου από αρχείο
project-sheet-leave = Αποχώρηση από το έργο

### Dates

date-long = { $day } { $month } { $year }

month-1 = Ιανουαρίου
month-2 = Φεβρουαρίου
month-3 = Μαρτίου
month-4 = Απριλίου
month-5 = Μαΐου
month-6 = Ιουνίου
month-7 = Ιουλίου
month-8 = Αυγούστου
month-9 = Σεπτεμβρίου
month-10 = Οκτωβρίου
month-11 = Νοεμβρίου
month-12 = Δεκεμβρίου

month-short-1 = Ιαν
month-short-2 = Φεβ
month-short-3 = Μαρ
month-short-4 = Απρ
month-short-5 = Μάι
month-short-6 = Ιουν
month-short-7 = Ιουλ
month-short-8 = Αυγ
month-short-9 = Σεπ
month-short-10 = Οκτ
month-short-11 = Νοε
month-short-12 = Δεκ

### Actions

add = Προσθήκη
create = Δημιουργία
creating = Δημιουργία…
edit = Επεξεργασία
duplicate = Διπλότυπο
leave = Αποχώρηση
close = Κλείσιμο
paste = Επικόλληση
join = Συμμετοχή
import = Εισαγωγή
importing = Εισαγωγή…
field-description = Περιγραφή
field-date = Ημερομηνία
date-today = Σήμερα
date-yesterday = Χθες
field-optional = Προαιρετικό

### Projects

projects-filter-active = Ενεργά
projects-filter-all = Όλα
projects-count-label = Έργα
projects-empty = Δεν υπάρχουν έργα
projects-offline-banner = Δεδομένα εκτός σύνδεσης - συνδέσου ξανά για ανανέωση.
demo-banner = Έργο επίδειξης - μόνο για ανάγνωση.
demo-start-own = Δημιούργησε το δικό σου έργο
demo-badge = Επίδειξη
demo-bar = Οι αλλαγές σου χάνονται όταν κλείσεις αυτή την καρτέλα.
demo-leave = Ξεκίνα κανονικά
demo-preparing = Προετοιμασία της επίδειξης…
demo-failed = Δεν ήταν δυνατή η προετοιμασία της επίδειξης.
demo-sign-in-blocked = Η σύνδεση είναι απενεργοποιημένη στην επίδειξη. Βγες για να συνδεθείς ή να δημιουργήσεις λογαριασμό· τα δικά σου έργα μένουν ανέπαφα.
projects-no-local-data = Δεν υπάρχουν τοπικά δεδομένα
projects-no-local-data-hint = Συνδέσου για να φορτώσεις τα έργα σου για πρώτη φορά.
projects-add = Προσθήκη έργου
projects-create = Δημιουργία έργου
projects-personal-expense = Προσωπικό έξοδο
personal-expense-banner = Προστέθηκε στα Έξοδά μου
personal-create-signup = Δημιουργία λογαριασμού
personal-default-name = Τα έξοδά μου
personal-start-line = Κρυπτογραφημένα στις συσκευές σου.
personal-start-action = Δημιουργία Τα έξοδά μου
my-spending-prev-month = Προηγούμενος μήνας
my-spending-next-month = Επόμενος μήνας
my-spending-spent = Ξόδεψες
my-spending-groups = Ομάδες
my-spending-income = Έσοδα
my-spending-balance = Υπόλοιπο μήνα
my-spending-unconverted = Τα μερίδια σε άλλο νόμισμα μένουν εκτός μέχρι να είναι γνωστή μια ισοτιμία.
my-spending-empty = Τίποτα αυτόν τον μήνα
my-spending-empty-hint = Πρόσθεσε ένα έξοδο με +. Τα μερίδιά σου στις ομάδες θα εμφανίζονται εδώ αυτόματα.
my-spending-share-of = από { $amount }
my-spending-uncounted = δεν υπολογίζεται
payer-you = εσένα
expense-received-by = ελήφθη από
counted-switch = Υπολογισμός στα Τα έξοδά μου
counted-switch-on = Ενεργό: το μερίδιό σου προστίθεται στα Τα έξοδά μου
counted-switch-off = Ανενεργό: το μερίδιό σου δεν εμφανίζεται στα Τα έξοδά μου
counted-groups = Ομάδες που υπολογίζονται
counted-groups-intro = Το μερίδιό σου σε αυτές τις ομάδες προστίθεται στα Τα έξοδά μου και στους προϋπολογισμούς.
counted-groups-converted = { $from }, μετατροπή σε { $to }
counted-groups-encrypted = Αυτή η επιλογή κρυπτογραφείται με τον λογαριασμό σου και σε ακολουθεί στις συσκευές σου.
counted-groups-empty = Δεν υπάρχει ακόμη ομάδα σε αυτή τη συσκευή.
counted-save-failed = Δεν ήταν δυνατή η αποθήκευση αυτής της επιλογής. Δοκίμασε ξανά.
budget-left = Απομένουν { $amount }
budget-over = Υπέρβαση κατά { $amount }
budget-empty = Κανένας προϋπολογισμός
budget-define = Ορισμός προϋπολογισμού
budget-sheet-title = Προϋπολογισμός
budget-average = Μ.ό. τελευταίων 3 μηνών: { $amount }
budget-month = Μηνιαίος προϋπολογισμός
budget-per-day = περίπου { $amount } τη μέρα
budget-month-start = Ο μήνας ξεκινά στις
off-budget = Εκτός προϋπολογισμού
off-budget-undo = Επιστροφή στον προϋπολογισμό
budget-rollover = Μεταφορά υπολοίπου στον επόμενο μήνα
carry-spent = { $amount } υπολογίστηκαν
month-day = { $day } { $month }
budget-upcoming = Επερχόμενα
budget-by-category = Ανά κατηγορία
budget-ceilings =
    { $count ->
        [0] Κανένα όριο
        [one] { $count } όριο
       *[other] { $count } όρια
    }
my-spending-groups-read = Υπολογίζονται { $read } από { $total } ομάδες
budget-for = Προϋπολογισμός { $category }
budget-alert = Ειδοποίησέ με στο 80 %
budget-alert-hint = Υπολογίζεται σε αυτή τη συσκευή
budget-invalid = Μη έγκυρο ποσό για { $category }.
budget-offline = Οι προϋπολογισμοί αποθηκεύονται μόνο online. Συνδέσου ξανά και δοκίμασε πάλι.
budget-alert-near = { $category }: { $percent } % του προϋπολογισμού του μήνα
budget-alert-over = { $category }: υπέρβαση προϋπολογισμού του μήνα
budget-total-near = { $percent } % του προϋπολογισμού του μήνα
budget-total-over = Υπέρβαση προϋπολογισμού του μήνα
my-spending-search-summary =
    { $count ->
        [one] { $count } αποτέλεσμα
       *[other] { $count } αποτελέσματα
    } · { $total } · προσωπικά και ομάδες, όλοι οι μήνες
projects-join = Συμμετοχή σε έργο
projects-import-tricount = Εισαγωγή από Tricount
project-actions = Ενέργειες έργου

status-ongoing = Σε εξέλιξη
status-closed = Κλειστό
status-archived = Αρχειοθετημένο

nav-help = Βοήθεια
nav-privacy = Πολιτική απορρήτου
nav-terms = Όροι χρήσης
nav-legal = Νομική σημείωση

leave-project-title = Αποχώρηση από το έργο;
leave-project-message = Θα χάσεις την πρόσβαση από αυτήν τη συσκευή. Αν δεν μείνει κανένα μέλος, το έργο και όλες οι δαπάνες του διαγράφονται οριστικά.
leave-project-unsent = Αλλαγές που περιμένουν αποστολή: { $count }. Η αποχώρηση από το έργο τις διαγράφει από αυτή τη συσκευή.

add-project-title = Νέο έργο
add-project-name-label = Όνομα έργου
add-project-name-placeholder = Το ταξίδι μου, Συγκάτοικοι 2024…
add-project-participants = Συμμετέχοντες
add-project-offline = Δεν μπορείς να δημιουργήσεις έργο εκτός σύνδεσης. Συνδέσου ξανά και δοκίμασε πάλι.
add-project-name-required = Το έργο χρειάζεται όνομα.
add-project-recovered = Ένα έργο που δημιούργησες νωρίτερα, το «{ $name }», μόλις ανακτήθηκε. Έλεγξέ το πριν δημιουργήσεις άλλο.
project-still-confirming = Ένα έργο που μόλις δημιούργησες επιβεβαιώνεται ακόμη. Δοκίμασε ξανά σε δύο λεπτά.

join-link-label = Σύνδεσμος κοινής χρήσης
join-link-hint = Ο σύνδεσμος περιέχει το κλειδί αποκρυπτογράφησης - αντέγραψέ τον ολόκληρο.
join-invalid-link = Αυτός ο σύνδεσμος δεν είναι έγκυρος. Επικόλλησε ολόκληρο τον σύνδεσμο κοινής χρήσης, μαζί με το τμήμα μετά το #.
join-wrong-project = Αυτός ο σύνδεσμος αφορά άλλο έργο.

import-tricount-link-label = Σύνδεσμος ή κλειδί Tricount
import-tricount-key-required = Εισήγαγε έναν σύνδεσμο ή κλειδί Tricount.
import-tricount-unimportable = Δεν εισήχθη τίποτα: αυτό το Tricount έχει μέλη με λογαριασμό Tricount ή ποσά που δεν συμφωνούν (επηρεαζόμενες εγγραφές: { $count }).
projects-import = Εισαγωγή έργου
import-from-tricount = Από Tricount
import-from-file = Από αρχείο .json
import-paste = Επικόλληση από το πρόχειρο
import-privacy = Διαβάζεται σε αυτή τη συσκευή. Κάθε δαπάνη κρυπτογραφείται πριν σταλεί: ο διακομιστής δεν μπορεί να τη διαβάσει.
import-no-file = Δεν έχεις ακόμη αρχείο;
import-copy-prompt = Αντιγραφή οδηγιών για βοηθό ΤΝ
import-guide = Οδηγός μορφής (στα αγγλικά)
import-assistant-hint = Επικόλλησε τις οδηγίες στη συζήτηση και μετά τις δαπάνες σου. Ο βοηθός διαβάζει τα πάντα: αντικατάστησε τα ονόματα με αρχικά, αν προτιμάς.
import-prompt-copied = Οι οδηγίες αντιγράφηκαν
import-check-title = Έλεγχος εισαγωγής
import-new-project = { $currency } · νέο έργο
import-export-copy = { $currency } · αντίγραφο εξαγωγής του Counted
import-participants = { $count ->
    [one] { $count } συμμετέχων
   *[other] { $count } συμμετέχοντες
}
import-balances = Υπόλοιπα μετά την εισαγωγή · { $count ->
    [one] { $count } συμμετέχων
   *[other] { $count } συμμετέχοντες
}
import-see-all = Δες τους υπόλοιπους { $count }
import-count-expense = { $count ->
    [one] { $count } δαπάνη
   *[other] { $count } δαπάνες
}
import-count-transfer = { $count ->
    [one] { $count } μεταφορά
   *[other] { $count } μεταφορές
}
import-count-gain = { $count ->
    [one] { $count } έσοδο
   *[other] { $count } έσοδα
}
import-no-entries = Καμία δαπάνη
import-period = Από { $from } έως { $to }
import-converted = Μετατράπηκαν από { $currencies }
import-inferred-categories = { $count ->
    [one] { $count } δαπάνη θα πάρει κατηγορία από το όνομά της.
   *[other] { $count } δαπάνες θα πάρουν κατηγορία από το όνομά τους.
}
import-cents-adjusted = { $count ->
    [one] { $count } κατανομή προσαρμόστηκε κατά ένα λεπτό.
   *[other] { $count } κατανομές προσαρμόστηκαν κατά ένα λεπτό.
}
import-legacy-negatives = { $count ->
    [one] { $count } εγγραφή κρατά αρνητικό ποσό, όπως την έγραψε μια παλαιότερη έκδοση του Counted.
   *[other] { $count } εγγραφές κρατούν αρνητικό ποσό, όπως τις έγραψε μια παλαιότερη έκδοση του Counted.
}
import-export-lost = Δεν μεταφέρονται: οι επαναλαμβανόμενες δαπάνες (όσες έχουν ήδη δημιουργηθεί διατηρούνται), οι προσαρμοσμένες ή μετονομασμένες κατηγορίες, το emoji και οι προϋπολογισμοί, ποιος διεκδίκησε ποιον συμμετέχοντα, ποιος πρόσθεσε κάθε δαπάνη. Ο διακομιστής δεν μπορεί να διαβάσει το αντίγραφο, μόνο να μαντέψει ότι επαναλαμβάνει ένα υπάρχον έργο.
import-removed-unknown = Αυτή η εξαγωγή προέρχεται από παλαιότερη έκδοση: οι συμμετέχοντες που αφαιρέθηκαν επιστρέφουν ως συμμετέχοντες.
import-compare = Σύγκρινε με τους δικούς σου λογαριασμούς. Το Counted ελέγχει ότι κάθε δαπάνη βγαίνει σωστά, αλλά δεν μπορεί να ξέρει αν κάποιο ποσό διαβάστηκε λάθος.
import-clear-clipboard = Εκκαθάριση προχείρου μετά την εισαγωγή
import-clear-clipboard-hint = Διαγράφεται μόνο το στοιχείο που αντιγράφηκε, όχι το ιστορικό του πληκτρολογίου.
import-clipboard-not-cleared = Δεν ήταν δυνατή η εκκαθάριση του προχείρου.
import-confirm = Εισαγωγή έργου
import-confirm-empty = Δημιουργία έργου
import-sending-title = Εισαγωγή σε εξέλιξη
import-sent-count = Εγγραφές που στάλθηκαν: { $sent } / { $total }
import-sending-hint = Οι δαπάνες κρυπτογραφούνται σε αυτή τη συσκευή πριν σταλούν. Κράτα το Counted ανοιχτό μέχρι το τέλος.
import-failed-title = Η εισαγωγή απέτυχε
import-failed-count = { $count ->
    [one] { $count } πρόβλημα.
   *[other] { $count } προβλήματα.
} Δεν δημιουργήθηκε τίποτα. Διόρθωσέ το και δοκίμασε ξανά.
import-entry = Εγγραφή { $number }
import-entry-named = Εγγραφή { $number } «{ $name }»
import-field-line = { $field }: { $message }
import-more-problems = και άλλα { $count }
import-copy-problems = Αντιγραφή προβλημάτων
import-copy-problems-hint = Αν το αρχείο το έγραψε βοηθός ΤΝ, επικόλλησέ τα στην ίδια συζήτηση: θα ξέρει πώς να το διορθώσει. Αλλιώς, στείλε τα σε όποιον σου έδωσε το αρχείο.
import-problems-copied = Τα προβλήματα αντιγράφηκαν
import-pick-again = Επιλογή άλλου αρχείου
import-paste-again = Νέα επικόλληση
import-pick-file = Επιλογή αρχείου
import-field-project = Έργο
import-field-participants = Συμμετέχοντες
import-field-name = Όνομα
import-field-date = Ημερομηνία
import-field-amount = Ποσό
import-field-paid-by = Πληρώθηκε από
import-field-split = Για ποιον
import-field-type = Τύπος
import-field-currency = Νόμισμα
import-field-rate = Ισοτιμία
import-field-category = Κατηγορία
import-field-description = Σημείωση
import-problem-unknown-field = άγνωστο πεδίο «{ $key }»
import-problem-unknown-field-unnamed = ένα όνομα πεδίου δεν ανήκει στη μορφή
import-problem-missing-field = λείπει το πεδίο «{ $key }»
import-problem-null-field = το «{ $key }» είναι null
import-problem-duplicate-key = το «{ $key }» γράφεται δύο φορές στο ίδιο αντικείμενο
import-problem-wrong-shape = αυτή η τιμή έχει λάθος τύπο
import-problem-shape-paid-by = πρέπει να είναι όνομα ή αντικείμενο με ονόματα και ποσά
import-problem-shape-split = πρέπει να είναι λίστα ονομάτων, {"{"}"amounts": ...{"}"} ή {"{"}"parts": ...{"}"}
import-problem-not-a-participant = «{ $name }» δεν ανήκει στους συμμετέχοντες
import-problem-appears-twice = «{ $name }» εμφανίζεται δύο φορές
import-problem-twins = «{ $first }» και «{ $second }» μπορεί να μπερδευτούν
import-problem-hidden = περιέχει αόρατο χαρακτήρα ({ $char })
import-problem-too-many-marks = πάρα πολλά διακριτικά σε ένα γράμμα
import-problem-empty = είναι κενό
import-problem-too-long = πάνω από { $max } χαρακτήρες
import-problem-not-positive = πρέπει να είναι θετικός αριθμός
import-problem-amount-out-of-range = το ποσό είναι εκτός ορίων
import-problem-too-many-decimals = πάνω από δύο δεκαδικά ψηφία
import-problem-bad-date = «{ $value }» πρέπει να γράφεται ΕΕΕΕ-ΜΜ-ΗΗ
import-problem-date-out-of-range = { $value } είναι εκτός ορίων
import-problem-sum-mismatch = το σύνολο ({ $total }) δεν ταιριάζει με το ποσό ({ $expected })
import-problem-bad-parts = τα μερίδια πρέπει να είναι θετικοί αριθμοί
import-problem-transfer-needs-split = μια μεταφορά χρειάζεται «split»
import-problem-sends-and-receives = «{ $name }» και στέλνει και λαμβάνει αυτή τη μεταφορά
import-problem-currency-needs-rate = το «currency» χρειάζεται «rate»
import-problem-same-currency = «{ $code }» είναι το νόμισμα του έργου
import-problem-unknown-currency = άγνωστο νόμισμα «{ $code }»
import-problem-bad-rate = η ισοτιμία πρέπει να είναι θετικός αριθμός
import-problem-converted-out-of-range = το ποσό μετά τη μετατροπή είναι εκτός ορίων
import-problem-conversion-mismatch = το ποσό δεν ταιριάζει με το αρχικό ποσό επί την ισοτιμία
import-problem-unknown-category = άγνωστη κατηγορία «{ $id }»
import-problem-unknown-type = άγνωστος τύπος «{ $value }»
import-problem-too-many-entries = πάρα πολλές εγγραφές: { $count }, το πολύ 5000
import-problem-too-many-people = { $count } άτομα, το πολύ 100
import-problem-no-people = κανένας συμμετέχων
import-problem-file-total = οι εγγραφές ξεπερνούν συνολικά τα 10.000.000.000.000
import-problem-row-unreadable = δεν ήταν δυνατή η ανάγνωση στην εξαγωγή: κάνε ξανά εξαγωγή του έργου από μια συσκευή όπου ανοίγει
import-refused-too-large = Το αρχείο ή το κείμενο που αντιγράφηκε ξεπερνά τα 5 MB. Χώρισέ το σε δύο έργα.
import-refused-not-text = Αυτό δεν είναι κείμενο. Αποθήκευσέ το ξανά ως αρχείο .json.
import-refused-no-code = Το πρόχειρο δεν περιέχει κωδικό εισαγωγής. Αντίγραψε ολόκληρη την απάντηση του βοηθού και μετά πάτησε «Νέα επικόλληση».
import-refused-prompt = Το πρόχειρο περιέχει τις οδηγίες, όχι την απάντηση του βοηθού. Επικόλλησε τις οδηγίες στη συζήτηση με τον βοηθό σου, πρόσθεσε τις δαπάνες σου, μετά αντίγραψε ολόκληρη την απάντησή του και πάτησε «Νέα επικόλληση».
import-refused-problem-list = Το πρόχειρο περιέχει τη λίστα προβλημάτων. Επικόλλησέ τη στη συζήτηση με τον βοηθό και μετά αντίγραψε τη διορθωμένη απάντησή του.
import-refused-tricount = Το πρόχειρο περιέχει έναν σύνδεσμο Tricount. Χρησιμοποίησε καλύτερα το «Από Tricount».
import-refused-cut-off = Η απάντηση φαίνεται κομμένη. Ζήτα από τον βοηθό ένα αρχείο .json αντί για κείμενο.
import-refused-malformed = Το κείμενο είναι κακοσχηματισμένο στη γραμμή { $line }, στήλη { $column }. Συνήθως λείπει ένα κόμμα ή ένα εισαγωγικό. Ζήτα ξανά το αρχείο από τον βοηθό.
import-refused-too-complex = Το κείμενο έχει υπερβολικά βαθιά ένθεση ή είναι πολύ μεγάλο στη γραμμή { $line }, στήλη { $column }.
import-refused-not-counted = Δεν είναι αρχείο εισαγωγής του Counted.
import-refused-newer-version = Αυτό το αρχείο προέρχεται από νεότερη έκδοση: ενημέρωσε το Counted.
import-refused-unreadable = Δεν ήταν δυνατή η ανάγνωση του αρχείου. Αποθήκευσέ το ξανά ως αρχείο .json.
import-clipboard-empty = Το πρόχειρο δεν περιέχει κείμενο. Αντίγραψε ξανά την απάντηση. Ένας κωδικός που αντιγράφηκε από διαχειριστή κωδικών δεν διαβάζεται ποτέ.
import-clipboard-denied = Το Counted δεν μπόρεσε να διαβάσει το πρόχειρο. Επίτρεψε την επικόλληση όταν σου ζητηθεί ή επίλεξε ένα αρχείο.
import-clipboard-denied-ios = Το Counted δεν μπόρεσε να διαβάσει το πρόχειρο. Επίτρεψέ το στις Ρυθμίσεις > Counted > Επικόλληση από άλλες εφαρμογές ή επίλεξε ένα αρχείο.
import-clipboard-blocked-web = Το Counted δεν μπόρεσε να διαβάσει το πρόχειρο. Επίτρεψε το πρόχειρο στις ρυθμίσεις αυτού του ιστότοπου ή επίλεξε ένα αρχείο.
import-unfinished = Η εισαγωγή δεν ολοκληρώθηκε. Τα υπόλοιπα θα είναι ελλιπή μέχρι να τελειώσει.
import-resume = Συνέχεια
import-resume-wrong-file = Αυτό δεν είναι το αρχείο με το οποίο ξεκίνησε αυτή η εισαγωγή. Διάλεξε ξανά το ίδιο αρχείο ή αντίγραψε το ίδιο κείμενο.
import-resume-tricount-changed = Αυτό το Tricount άλλαξε από την έναρξη της εισαγωγής. Αποχώρησε από το έργο και εισήγαγέ το ξανά.
import-elsewhere = Εισαγωγή σε εξέλιξη σε άλλη συσκευή. Τα υπόλοιπα θα είναι ελλιπή μέχρι να τελειώσει. Άνοιξε ξανά το έργο αργότερα.
import-finish-anyway = Ολοκλήρωση ούτως ή άλλως
import-finish-anyway-warning = Μπορεί να λείπουν κάποιες εγγραφές. Το έργο θα δείχνει τα υπόλοιπα όσων εισήχθησαν.

### Expenses

save = Αποθήκευση
saving = Αποθήκευση…
adding = Προσθήκη…
link-copied = Ο σύνδεσμος αντιγράφηκε
missing-encryption-key = Λείπει το κλειδί κρυπτογράφησης.
missing-encryption-key-title = Λείπει το κλειδί κρυπτογράφησης
missing-encryption-key-hint = Ο σύνδεσμος που χρησιμοποίησες δεν περιέχει το κλειδί που χρειάζεται για την αποκρυπτογράφηση αυτού του έργου. Χρησιμοποίησε τον πλήρη σύνδεσμο που μοιράστηκε όποιος το δημιούργησε.
project-locked-hint = Αυτή η συσκευή δεν έχει το κλειδί αυτού του έργου. Άνοιξε τον σύνδεσμο κοινής χρήσης του για να το ξεκλειδώσεις.
expenses-unreadable = Ορισμένες καταχωρίσεις δεν μπορούν να διαβαστούν σε αυτή τη συσκευή και δεν μετράνε στα σύνολα. Ενημέρωσε την εφαρμογή για να τις δεις.
project-unlock = Ξεκλείδωμα
project-no-local-data-hint = Συνδέσου για να φορτώσεις τα δεδομένα αυτού του έργου για πρώτη φορά.
project-gone-title = Αυτό το έργο δεν υπάρχει πια
project-gone-hint = Διαγράφηκε όταν αποχώρησε το τελευταίο του μέλος. Ο σύνδεσμος κοινής χρήσης δεν λειτουργεί πια, ακόμα κι αν τον ανοίξεις ξανά.

expense-add = Προσθήκη δαπάνης
transfer-add = Προσθήκη μεταφοράς
expense-edit-title = Επεξεργασία δαπάνης
expense-category = Κατηγορία
expense-category-auto = Αυτόματα · { $emoji }
emoji-picker-label = Emoji
emoji-none = Χωρίς emoji
expense-currency = Νόμισμα του ποσού
amount-op-add = Συν
amount-op-subtract = Πλην
amount-op-multiply = Επί
amount-op-divide = Διά
amount-op-equals = Ίσον
amount-op-done = Τέλος
expense-rate = Ισοτιμία (προαιρετικό)
expense-rate-hint = Άφησέ το κενό για την ισοτιμία της Ευρωπαϊκής Επιτροπής (InforEuro) για { $month }: 1 { $from } = { $rate } { $to }.
expense-rate-invalid = Εισήγαγε ισοτιμία μεγαλύτερη από 0.
expense-rate-unavailable = Δεν υπάρχει αυτόματη ισοτιμία - εισήγαγέ την με το χέρι.
expense-delete-title = Διαγραφή δαπάνης
expense-delete-message = Το «{ $name }» θα διαγραφεί οριστικά. Αυτό δεν αναιρείται.
expense-inconsistent-amounts = Τα ποσά δεν συμφωνούν
expenses-empty = Δεν υπάρχουν δαπάνες
expenses-show-more = Εμφάνιση περισσότερων ({ $count } ακόμα)

expense-type-expense = Δαπάνη
expense-type-transfer = Μεταφορά
expense-type-gain = Έσοδο
expense-type-group = Τύπος
expense-paid-by = πληρώθηκε από
expense-sent-by = στάλθηκε από

expense-name-required = Το όνομα είναι υποχρεωτικό.
expense-amount-not-positive = Το ποσό πρέπει να είναι μεγαλύτερο από 0.
expense-amount-unclear = Ασαφές ποσό. Έλεγξε αυτό με κόκκινο.
expense-no-payer = Επίλεξε τουλάχιστον έναν πληρωτή.
expense-no-debtor = Επίλεξε τουλάχιστον ένα άτομο που χρωστάει.
expense-invalid-date = Αυτή η ημερομηνία δεν είναι έγκυρη.
expense-payers-mismatch = Το σύνολο των πληρωτών είναι { $sum }, που δεν συμφωνεί με το ποσό της δαπάνης ({ $total }).
expense-debtors-mismatch = Το σύνολο των οφειλετών είναι { $sum }, που δεν συμφωνεί με το ποσό της δαπάνης ({ $total }).

participants-none = Κανείς
participants-everyone = Όλοι ({ $count })
participants-some = { $count } από { $total }
participants-select-all = Επιλογή όλων
participants-by-shares = Ανά μερίδια
split-amounts = Ποσά
participants-remaining = Απομένουν { $amount }
participants-over-by = { $amount } επιπλέον
participants-who-paid = Ποιος πλήρωσε;
participants-who-received = Ποιος έλαβε;
participants-who-transfers = Ποιος μεταφέρει;
participants-who-receives = Ποιος λαμβάνει;
participants-for-whom = Για ποιον;

stats-total-expenses = Σύνολο δαπανών
stats-my-expenses = Οι δαπάνες μου

tab-expenses = Δαπάνες
tab-balance = Υπόλοιπο
tab-reimbursements = Εξόφληση
balance-gets-back = Παίρνει πίσω
balance-owes = Χρωστάει
balance-settled = Εξοφλημένοι
reimbursements-empty-title = Όλα εξοφλημένα!
reimbursements-empty-hint = Οι προτάσεις εξόφλησης εμφανίζονται εδώ όταν οι λογαριασμοί δεν ισορροπούν
reimbursement-owes = { $debtor } χρωστάει σε { $creditor }
reimbursement-record = Εξόφληση
settlement-recorded = Η εξόφληση καταγράφηκε.
reimbursement-pay-with = Πληρωμή
reimbursement-pay-shared-by-title = Κοινοποιήθηκε από { $name }
reimbursement-pay-check-recipient = Έλεγξε το όνομα παραλήπτη που δείχνει η εφαρμογή σου πριν στείλεις.
reimbursement-pay-title = Πληρωμή σε { $name }
reimbursements-mine-title = Χρωστάς
reimbursements-others-title = Άλλες αποπληρωμές
copy = Αντιγραφή

user-selection-title = Ποιος συμμετέχων είσαι;
user-selection-hint = Διάλεξε το όνομά σου από τη λίστα.
user-selection-required = Επίλεξε έναν συμμετέχοντα.
identity-claimed = Συνδεδεμένο με λογαριασμό
identity-claimed-by = Λογαριασμός του { $name }
identity-taken-repick = Ένας άλλος λογαριασμός διεκδίκησε τον συμμετέχοντα που χρησιμοποιούσες. Διάλεξε άλλον.
participant-gone-repick = Ο συμμετέχων που χρησιμοποιούσες αφαιρέθηκε από αυτό το έργο. Διάλεξε άλλον.

edit-project-title = Επεξεργασία έργου
edit-project-new-badge = νέο
edit-project-deferred-new-members = η προσθήκη νέων μελών
edit-project-deferred-removals = η αφαίρεση μελών
edit-project-offline-deferred = Εκτός σύνδεσης: { $items } θα εφαρμοστεί όταν συνδεθείς ξανά.

export-failed = Η εξαγωγή απέτυχε: { $reason }

history-expense-added = Προστέθηκε δαπάνη: { $name }
history-expense-edited = Επεξεργάστηκε δαπάνη: { $name }
history-expense-deleted = Διαγράφηκε δαπάνη: { $name }
move-expense = Μετακίνηση σε έργο
move-expense-title = Μετακίνηση σε…
move-current = Τρέχον
move-converted = { $currency }, με την ισοτιμία του μήνα
move-note-personal = Στο επόμενο βήμα θα επιλέξεις ποιος πλήρωσε και για ποιον. Το έξοδο θα φύγει από τα Έξοδά μου.
move-note-group = Το έξοδο θα φύγει από το { $project } για όλα τα μέλη του και το υπόλοιπο της ομάδας θα υπολογιστεί ξανά. Στο επόμενο βήμα θα επιλέξεις ποιος πλήρωσε και για ποιον.
move-banner = Από { $from } σε { $to }
move-submit = Μετακίνηση
move-done = Το έξοδο μετακινήθηκε στο { $project }
history-expense-moved = Το έξοδο μετακινήθηκε σε άλλο έργο: { $name }
personal-badge = Προσωπικό
move-members =
    { $count ->
        [one] { $count } μέλος
       *[other] { $count } μέλη
    }
history-project-edited = Επεξεργάστηκε έργο: { $name }
history-name-changed = Όνομα: «{ $from }» → «{ $to }»
history-description-added = Προστέθηκε περιγραφή: «{ $value }»
history-description-removed = Αφαιρέθηκε περιγραφή: «{ $value }»
history-description-changed = Περιγραφή: «{ $from }» → «{ $to }»

### Sweep

field-amount = Ποσό
expense-name-placeholder = Εστιατόριο, ψώνια…
name-suggestions = Προτάσεις
expense-actions = Ενέργειες δαπάνης
expense-your-share = Το μερίδιό σου
expense-your-share-value = Το μερίδιό σου: { $amount } { $currency }
expense-share-percent = { $percent }%
expense-added-by = Προστέθηκε από { $name } στις { $date }
expense-inconsistent-detail = Τα ποσά δεν συμφωνούν: { $paid } πληρώθηκαν, { $owed } οφείλονται, για δαπάνη { $total }. Επεξεργάσου τη δαπάνη για να το διορθώσεις.
missing-access-key = Λείπει το κλειδί πρόσβασης. Άνοιξε αυτό το έργο μέσω του συνδέσμου κοινής χρήσης του.
filter-all = Όλα
filter-my-payments = Οι πληρωμές μου
filter-my-debts = Τι χρωστάω
expense-filter-group = Φίλτρο
expenses-search = Αναζήτηση εξόδων
expenses-no-match = Κανένα έξοδο δεν ταιριάζει.
expenses-search-open = Αναζήτηση
expenses-search-clear = Καθαρισμός αναζήτησης
expenses-search-summary =
    { $count ->
        [one] { $count } αποτέλεσμα
       *[other] { $count } αποτελέσματα
    } · { $total } · όλοι οι μήνες
participants-shares-for = Μερίδια για { $name }
participants-amount-for = Ποσό για { $name }
participants-unfix = Ξεκλείδωσε το ποσό για { $name }
reimbursement-add = Προσθήκη εξόφλησης
project-forget = Αφαίρεση από τη λίστα μου
project-history-title = Ιστορικό
history-kind-add = Προσθήκη
history-kind-delete = Διαγραφή
history-kind-edit = Επεξεργασία
export = Εξαγωγή
export-json = Εξαγωγή JSON
export-csv = Εξαγωγή CSV
share-link = Κοινοποίηση
copy-link = Αντιγραφή συνδέσμου
in-app-browser = Συνέχισε στο πρόγραμμα περιήγησής σου: αυτή η εφαρμογή μπορεί να χάσει το έργο.
copy-link-failed = Δεν ήταν δυνατή η αντιγραφή του συνδέσμου
open-in-app = Άνοιγμα στην εφαρμογή
not-found-title = Η σελίδα δεν βρέθηκε
not-found-back = Πίσω στα έργα

### Charts

charts-period = Περίοδος
period-all = Όλα
period-month = Μήνας
period-3months = 3 μήνες
period-year = Έτος
period-custom = Προσαρμογή
charts-tab-categories = Κατηγορίες
charts-tab-trends = Τάσεις
charts-total-spent = Συνολικά έξοδα
charts-avg-per-person = Μ.Ο. ανά άτομο
charts-expense-count =
    { $count ->
        [one] { $count } δαπάνη
       *[other] { $count } δαπάνες
    }
charts-nothing-to-show = Τίποτα προς εμφάνιση
charts-my-share-skipped =
    { $count ->
        [one] 1 έργο δεν υπολογίζεται - δεν επιλέχθηκε συμμετέχων ή τα δεδομένα του δεν φορτώθηκαν.
       *[other] { $count } έργα δεν υπολογίζονται - δεν επιλέχθηκε συμμετέχων ή τα δεδομένα τους δεν φορτώθηκαν.
    }

### Categories

category-food = Φαγητό
category-transport = Μεταφορές
category-accommodation = Διαμονή
category-leisure = Ψυχαγωγία
category-shopping = Ψώνια
category-services = Υπηρεσίες
category-parties-gifts = Πάρτι & δώρα
category-other = Άλλο
categories-manage = Διαχείριση κατηγοριών
categories-title = Κατηγορίες
categories-yours = Οι κατηγορίες σου
categories-builtin = Προεπιλεγμένες
categories-add = Πρόσθεσε κατηγορία
categories-in-parent = στην κατηγορία { $parent }
categories-renamed-from = μετονομάστηκε · αρχικά { $name }
categories-hidden-hint = κρυφή · τα έξοδά της πάνε στην κατηγορία { $other }
categories-always-shown = εμφανίζεται πάντα
categories-hidden = Κρυφή
categories-new = Νέα κατηγορία
categories-edit = Επεξεργασία κατηγορίας
categories-parent = Μετράει στην κατηγορία
categories-parent-hint = Στα στατιστικά όλων των έργων σου, το «{ $name }» μετράει στην κατηγορία { $parent }.
categories-create = Δημιουργία
categories-hide = Απόκρυψη αυτής της κατηγορίας
categories-hide-hint = Τα έξοδά της εμφανίζονται στην κατηγορία { $other } για όλα τα μέλη.
categories-delete-title = Διαγραφή «{ $name }»;
categories-delete-body = Τα σχετικά έξοδα ({ $count }) επιστρέφουν στην κατηγορία { $parent }. Κανένα έξοδο δεν διαγράφεται.
categories-delete-body-unknown = Τα έξοδά της επιστρέφουν στην κατηγορία { $parent }. Κανένα έξοδο δεν διαγράφεται.
categories-delete-warning = Η κατηγορία εξαφανίζεται για όλα τα μέλη του έργου.
categories-summary-created = Δημιουργήθηκαν: { $count }
categories-summary-renamed = Μετονομάστηκαν: { $count }
categories-summary-hidden = Κρυφές: { $count }
categories-summary-default = Καμία δική σου κατηγορία
categories-offline = Η διαχείριση κατηγοριών γίνεται μόνο online. Συνδέσου ξανά και δοκίμασε πάλι.
categories-error-too-many = Ένα έργο έχει το πολύ 20 δικές του κατηγορίες.
categories-error-full = Αυτό το έργο έφτασε το όριο κατηγοριών.
categories-error-name = Δώσε ένα όνομα στην κατηγορία.
categories-error-missing = Αυτή η κατηγορία άλλαξε στο μεταξύ. Κλείσε και δοκίμασε ξανά.
history-category-created = Δημιουργήθηκε κατηγορία: { $name }
history-category-edited = Επεξεργάστηκε κατηγορία: { $name }
history-category-deleted = Διαγράφηκε κατηγορία: { $name }
default-shares-title = Προεπιλεγμένη κατανομή
default-shares-caption = Προεπιλεγμένα μερίδια κατά την προσθήκη δαπάνης
default-shares-less = Ένα μερίδιο λιγότερο για { $name }
default-shares-more = Ένα μερίδιο περισσότερο για { $name }
default-shares-count =
    { $count ->
        [one] { $count } μερίδιο
       *[other] { $count } μερίδια
    }
charts-project = Έργο
charts-all-projects = Όλα τα έργα
charts-date-from = Από
charts-date-to = Έως
charts-total = Σύνολο
charts-tab-people = Άτομα
charts-tab-projects = Έργα
charts-scope = Ποιανού έξοδα
charts-scope-group = Ομάδα
charts-scope-me = Εγώ
charts-currency = Νόμισμα
charts-my-share = Το μερίδιό μου
charts-share-of-total = { $pct }% του { $total }
charts-i-paid = Πλήρωσα
charts-paid-more = { $amount } περισσότερα από το μερίδιό μου
charts-paid-less = { $amount } λιγότερα από το μερίδιό μου
charts-paid-even = Ακριβώς το μερίδιό μου
charts-part-title = Το μερίδιό σου σε κάθε κατηγορία
charts-part-desc = Γκρι όσα ξόδεψε η ομάδα, χρώμα όσα κατανάλωσες εσύ.
charts-breakdown-title = Ανάλυση ανά κατηγορία
charts-breakdown-desc = Πάτησε ένα κομμάτι ή μια γραμμή για να δεις τα έξοδα.
charts-of-total = { $amount } από { $total }
charts-show-all = Εμφάνιση όλων ({ $count })
charts-show-less = Εμφάνιση λιγότερων
charts-spend-title = Έξοδα στον χρόνο
charts-group-by = Ομαδοποίηση ανά
bucket-day = Ημέρα
bucket-week = Εβδομάδα
bucket-month = Μήνας
charts-avg = μ.ό.
charts-cat-title-day = { $category }, μέρα με τη μέρα
charts-cat-title-week = { $category }, εβδομάδα με την εβδομάδα
charts-cat-title-month = { $category }, μήνα με τον μήνα
charts-cat-desc = Διάλεξε μια κατηγορία για να την παρακολουθείς στον χρόνο.
charts-running-title = Σωρευτικό σύνολο
charts-running-desc = Από { $date }.
charts-avg-per-day = { $amount } / ημέρα κατά μέσο όρο
charts-avg-per-week = { $amount } / εβδομάδα κατά μέσο όρο
charts-avg-per-month = { $amount } / μήνα κατά μέσο όρο
charts-people-title = Ποιος σήκωσε την ομάδα
charts-people-desc = Τι πλήρωσε ο καθένας, δίπλα σε ό,τι κατανάλωσε.
charts-paid = Πληρωμένα
charts-fair-share = Δίκαιο μερίδιο
charts-you = (εσύ)
charts-net-more = πλήρωσε περισσότερα
charts-net-less = πλήρωσε λιγότερα
charts-balance-title = Το υπόλοιπό σου στον χρόνο
charts-balance-desc = Πάνω από τη γραμμή η ομάδα σού χρωστά. Κάτω από αυτήν χρωστάς εσύ στην ομάδα.
charts-owed = Σου χρωστούν
charts-owe = Χρωστάς
charts-projects-title = Το μερίδιό σου ανά έργο
charts-projects-desc = Τα σύνολα κρατιούνται ανά νόμισμα.
history-empty = Δεν υπάρχουν συμβάντα
history-by = Από { $name }
not-found-hint = Αυτή η σελίδα δεν υπάρχει ή μετακινήθηκε.
payers-title-paid-by = Πληρώθηκε από
payers-title-sender = Αποστολέας
payers-title-received-by = Παραλήπτης
gain-rule-notice = Από εδώ και πέρα, όποιος λαμβάνει ένα έσοδο χρωστά στους άλλους το μερίδιό τους. Τα υπόλοιπα σε αυτή την ομάδα άλλαξαν και μια εξοφλημένη ομάδα μπορεί να δείχνει ξανά οφειλές: εξόφλησέ τες με μια μεταφορά.
gain-rule-notice-dismiss = Κατάλαβα
debtors-title-debtors = Χρωστούν
debtors-title-recipients = Παραλήπτες
debtors-title-beneficiaries = Δικαιούχοι
debtors-title-for = Για
debtors-title-recipient = Παραλήπτης
expense-split-between = μοιράστηκε σε { $count }
expense-people =
    { $count ->
        [one] { $count } άτομο
       *[other] { $count } άτομα
    }

### Welcome

welcome-title = Οι λογαριασμοί σου δεν αφορούν κανέναν άλλο.
welcome-subtitle = Μοιράσου έξοδα με φίλους.
welcome-note = Δωρεάν. Χωρίς λογαριασμό. Χωρίς διαφημίσεις.
welcome-link-title = Ένας σύνδεσμος, και συμμετέχουν όλοι.
welcome-link-body = Κανείς δεν χρειάζεται να δημιουργήσει λογαριασμό.
welcome-link-account = Λογαριασμός; Ποτέ υποχρεωτικός. Χρησιμεύει για να βρίσκεις τα έργα σου σε άλλη συσκευή, να προσκαλείς φίλους από την εφαρμογή και να μοιράζεσαι τα στοιχεία πληρωμής σου.
welcome-demo-project = Σαββατοκύριακο στη Λιόν
welcome-private-title = Κανείς δεν μπορεί να διαβάσει τους λογαριασμούς σου. Ούτε εμείς.
welcome-private-body = Ονόματα, ποσά, έργα: όλα κρυπτογραφούνται στη συσκευή σου. Μόνο εσύ έχεις το κλειδί.
welcome-private-names = Ονόματα
welcome-private-amounts = Ποσά
welcome-private-projects = Έργα
welcome-scan-title = Φωτογράφισε την απόδειξη.
welcome-scan-body = Το ποσό, η ημερομηνία και η κατηγορία συμπληρώνονται μόνα τους. Όλα γίνονται στο τηλέφωνό σου. Η φωτογραφία δεν αποθηκεύεται.
welcome-eu-title = 100% ευρωπαϊκό
welcome-no-ads = Χωρίς διαφημίσεις
welcome-no-trackers = Χωρίς ιχνηλάτες
welcome-step = Βήμα { $current } από { $total }
welcome-next = Επόμενο
welcome-skip = Παράλειψη
welcome-start = Ξεκίνα
welcome-how-it-works = Πώς ακριβώς λειτουργεί;

### Help

help-intro = Συχνή ερώτηση; Πάτησε για να δεις την απάντηση.
help-create-project-q = Πώς δημιουργώ ένα έργο;
help-create-project-a = Από την αρχική οθόνη, πάτησε το κουμπί + στο κάτω μέρος. Δώσε όνομα στο έργο, διάλεξε νόμισμα και είσαι έτοιμος.
help-add-participants-q = Πώς προσθέτω συμμετέχοντες;
help-add-participants-a = Άνοιξε το έργο και πρόσθεσε συμμετέχοντες από τη λίστα μελών. Κάθε συμμετέχων μπορεί να πληρώσει ή να χρωστάει σε μια δαπάνη.
help-share-project-q = Πώς μοιράζομαι ένα έργο;
help-share-project-a = Μοιράσου το URL του έργου (αυτό στη γραμμή διευθύνσεων). Όποιος έχει τον σύνδεσμο μπορεί να δει και να επεξεργαστεί το έργο.
help-add-expense-q = Πώς προσθέτω μια δαπάνη;
help-add-expense-a = Μέσα σε ένα έργο, πάτησε +, βάλε το ποσό, πες ποιος πλήρωσε και μεταξύ ποιων μοιράζεται. Μπορείς επίσης να διαλέξεις άλλη ημερομηνία από τη σημερινή.
help-types-q = Ποια είναι η διαφορά μεταξύ δαπάνης, μεταφοράς και εσόδου;
help-types-expense = - μια αγορά από ένα άτομο που μοιράζεται σε πολλά.
help-types-transfer = - μια αποπληρωμή από ένα άτομο σε άλλο, χωρίς μοιρασιά.
help-types-gain = - χρήματα που ελήφθησαν (επιστροφή, δώρο) και ανήκουν σε πολλά άτομα: όποιος τα έλαβε χρωστάει στους άλλους το μερίδιό τους.
help-gain-filter-q = Πού βρίσκω ένα έσοδο στα φίλτρα;
help-gain-filter-a = Ένα έσοδο που έλαβες είναι στο «Τι χρωστάω»: χρωστάς στους άλλους το μερίδιό τους. Ένα έσοδο στο οποίο έχεις μερίδιο είναι στο «Οι πληρωμές μου».
help-past-date-q = Μπορώ να βάλω παλαιότερη ημερομηνία σε μια δαπάνη;
help-past-date-a = Ναι, το πεδίο ημερομηνίας είναι ελεύθερο. Η ώρα δημιουργίας της εγγραφής κρατιέται ξεχωριστά.
help-who-owes-q = Πώς υπολογίζει το Counted ποιος χρωστάει τι;
help-who-owes-a = Το Counted υπολογίζει το καθαρό υπόλοιπο κάθε συμμετέχοντα (όσα προκατέβαλε μείον όσα χρωστάει) και προτείνει τη συντομότερη σειρά μεταφορών που εξοφλεί τους πάντες.
help-minimal-transfers-q = Γιατί ο αριθμός των προτεινόμενων μεταφορών είναι ελάχιστος;
help-minimal-transfers-a = Ο αλγόριθμος ταιριάζει πρώτα υπόλοιπα που αλληλοεξουδετερώνονται ακριβώς και μετά επεξεργάζεται τα υπόλοιπα από τον μεγαλύτερο πιστωτή προς τον μεγαλύτερο οφειλέτη. Αποτέλεσμα: λιγότερες μεταφορές για να εξοφληθούν όλα.
help-import-tricount-q = Πώς εισάγω ένα έργο από το Tricount;
help-import-tricount-a = Από την αρχική οθόνη, πάτησε το κουμπί «+» στο κάτω μέρος και μετά
help-import-tricount-b = Επικόλλησε τον σύνδεσμο κοινής χρήσης του Tricount που θέλεις να εισάγεις.
help-import-json-q = Πώς εισάγω δαπάνες από άλλη εφαρμογή ή υπολογιστικό φύλλο;
help-import-json-a = Το Counted διαβάζει ένα αρχείο JSON στη δική του μορφή εισαγωγής, και ένας βοηθός ΤΝ μπορεί να το γράψει σχεδόν από οτιδήποτε. Πάτησε «+», μετά «Εισαγωγή έργου» και «Αντιγραφή οδηγιών για βοηθό ΤΝ», ή επίλεξε ένα αρχείο που ήδη έχεις.
help-encryption-q = Είναι κρυπτογραφημένα τα δεδομένα μου;
help-encryption-a = Ναι. Το Counted συνδυάζει δύο εγγυήσεις:
help-encryption-e2ee-term = Κρυπτογράφηση από άκρο σε άκρο
help-encryption-e2ee-def = - όλα ανάμεσα σε σένα και τον διακομιστή ταξιδεύουν κρυπτογραφημένα.
help-encryption-zero-term = Μηδενική πρόσβαση
help-encryption-zero-def = - κρυπτογραφείς τα δεδομένα πριν τα στείλεις και ο διακομιστής αποθηκεύει μόνο κρυπτογραφημένο κείμενο. Δεν έχουμε τρόπο να το διαβάσουμε.
help-encryption-see = Για λεπτομέρειες, δες την
help-forgot-password-q = Τι γίνεται αν ξεχάσω τον κωδικό μου;
help-forgot-password-warning = Κανείς δεν μπορεί να τον ανακτήσει για σένα.
help-forgot-password-a = Ο κωδικός σου προστατεύει τα κλειδιά κρυπτογράφησής σου και δεν μας αποστέλλεται ποτέ: κανείς - ούτε εμείς - δεν μπορεί να αποκρυπτογραφήσει τα έργα σου στη θέση σου. Φύλαξέ τον με ασφάλεια, ιδανικά σε διαχειριστή κωδικών.
help-forgot-password-recovery = Με το κλειδί ανάκτησης από τις Ρυθμίσεις διαλέγεις νέο κωδικό και παίρνεις τα πάντα πίσω. Χωρίς κλειδί ανάκτησης, ένας ξεχασμένος κωδικός σβήνει τις προτιμήσεις σου, τα στοιχεία πληρωμής και τους κωδικούς των φίλων.
help-archive-delete-q = Πώς αρχειοθετώ ή διαγράφω ένα έργο;
help-archive-delete-a = Από την οθόνη του έργου, άνοιξε το μενού και διάλεξε
help-archive-delete-b = για να το κρύψεις χωρίς να το χάσεις. Ένα έργο διαγράφεται οριστικά όταν αποχωρήσει το τελευταίο μέλος του.
help-delete-account-q = Πώς διαγράφω τον λογαριασμό μου;
help-delete-account-a = Άνοιξε τις Ρυθμίσεις και χρησιμοποίησε το «Διαγραφή του λογαριασμού μου». Είναι άμεσο και δεν αναιρείται.
help-contact = Άλλη ερώτηση; Γράψε μας στο

# Receipt scanning (mobile only)
expense-scan = Σάρωση απόδειξης
scan-in-progress = Ανάγνωση της απόδειξης…
scan-error-capture = Δεν ήταν δυνατή η λήψη της φωτογραφίας. Δοκίμασε ξανά ή καταχώρισε τη δαπάνη με το χέρι.
scan-error-unreadable = Τίποτα αναγνώσιμο σε αυτήν την απόδειξη. Καταχώρισε τη δαπάνη με το χέρι.
scan-check-amount = Έλεγξε το σύνολο - δεν ήταν καθαρά τυπωμένο.
scan-take-photo = Λήψη φωτογραφίας
scan-choose-photo = Επιλογή φωτογραφίας
expense-converted-from = Πληρώθηκαν { $amount } { $from } · 1 { $from } = { $rate } { $to }
project-currency = Νόμισμα
project-currency-locked = Το νόμισμα ορίζεται κατά τη δημιουργία του έργου.
currency-search = Αναζήτηση νομίσματος

update-required-title = Απαιτείται ενημέρωση
update-required-body = Αυτή η έκδοση του Counted είναι πολύ παλιά για να επικοινωνήσει με τον διακομιστή. Ενημέρωσέ την για να συνεχίσεις να χρησιμοποιείς την εφαρμογή.
update-required-button = Ενημέρωση

notifications-label = Ειδοποιήσεις
notifications-title = Ειδοποιήσεις
notifications-empty = Τίποτα νέο
notifications-reminder = Οφείλεις { $amount } στο { $project }

friends-title = Φίλοι
friends-signedout-title = Προσκάλεσε τους φίλους σου χωρίς σύνδεσμο
friends-add-title = Προσθήκη φίλου
friends-add-from-project = Προσθήκη ως φίλου
friends-status-friend = Φίλοι
friends-status-sent = Στάλθηκε
friends-request-sent = Το αίτημα στάλθηκε
friends-no-account-key = Συνδέσου ξανά για να διαχειριστείς τους φίλους σου σε αυτήν τη συσκευή.
friends-incoming-title = Αιτήματα
friends-accept = Αποδοχή
friends-decline = Απόρριψη
friends-list-title = Οι φίλοι μου
friends-remove = Αφαίρεση
friends-remove-confirm-title = Αφαίρεση φίλου
friends-remove-confirm-message = Ο/Η { $email } δεν θα είναι πια στους φίλους σου, ούτε εσύ στους δικούς του. Οποιοσδήποτε από τους δύο μπορεί να στείλει νέο αίτημα αργότερα.
friends-no-key = Δεν είναι έτοιμο ακόμα
friends-key-mismatch = Ο διακομιστής έστειλε για τον λογαριασμό σου δημόσιο κλειδί που δεν ταιριάζει με το ιδιωτικό σου κλειδί. Ο κωδικός ασφαλείας σου κρύφτηκε και οι προσκλήσεις είναι απενεργοποιημένες σε αυτή τη συσκευή: ίσως κάποιος παραποιεί τον διακομιστή.
keypair-mismatch = Τα κλειδιά που έστειλε ο διακομιστής για τον λογαριασμό σου δεν ταιριάζουν με αυτά της συσκευής. Οι προσκλήσεις και οι αλλαγές κλειδιού είναι απενεργοποιημένες εδώ μέχρι να ταιριάξουν: κάποιος ίσως παραποιεί τον διακομιστή.
friends-outgoing-title = Απεσταλμένα
friends-notify = Ενημέρωση με μήνυμα
friends-notify-message = Περνάω στο Counted για τα κοινά μας έξοδα. Δωρεάν εγγραφή στο https://counted.fr με τη διεύθυνση { $email }: εκεί περιμένει το αίτημα φιλίας μου.
friends-notify-copied = Το μήνυμα αντιγράφηκε
friends-notify-copy-failed = Δεν ήταν δυνατή η αντιγραφή του μηνύματος
guests-hint-later = Αργότερα
invite-friends-title = Πρόσκληση φίλων
invite-friends-hint = Το κλειδί του έργου κρυπτογραφείται για κάθε φίλο σε αυτήν τη συσκευή. Ο διακομιστής δεν το βλέπει ποτέ.
invite-friends-empty = Δεν υπάρχουν φίλοι για πρόσκληση ακόμα.
invite-friends-button = Πρόσκληση
invite-sent = { $count ->
    [one] Η πρόσκληση στάλθηκε
   *[other] Στάλθηκαν { $count } προσκλήσεις
}
invitation-badge = Πρόσκληση
invitation-to = Συμμετοχή στο «{ $name }»
invitation-to-unnamed = Συμμετοχή σε έργο
invitation-unreadable = Αυτή η πρόσκληση δεν μπορεί να ανοίξει σε αυτήν τη συσκευή
invitation-from = Από { $email }
invitation-accept = Συμμετοχή
invitation-decline = Απόρριψη

# Participants in the create and edit modals, and the "who are you?" picker - see
# docs/plans/friends.md §11.
participants-you-badge = Εσύ
participants-others = Άλλοι συμμετέχοντες
participants-removed = Αφαιρέθηκαν
participant-restore = Επαναφορά
participants-duplicate = Το «{ $name }» υπάρχει ήδη στη λίστα.
participants-input-label = Πρόσθεσε φίλο ή γράψε όνομα
participants-input-placeholder = Φίλος ή οποιοδήποτε όνομα
participants-suggest-friend = Φίλος · μπαίνει ως «{ $name }», παίρνει πρόσκληση
participants-suggest-not-ready = Φίλος · δεν είναι ακόμα έτοιμος
participants-suggest-guest = Προσθήκη «{ $text }»
participants-suggest-guest-sub = Επισκέπτης
participants-friends = Οι φίλοι σου
participants-all-friends = Όλοι οι φίλοι
participants-invite-badge = Πρόσκληση
participants-guest-badge = Επισκέπτης
participants-rename = Μετονομασία: { $name }
participants-remove = Αφαίρεση: { $name }
participants-rename-label = Νέο όνομα
participants-rename-save = Αποθήκευση ονόματος
participants-rename-hint = Το όνομα που βλέπουν όλοι σε αυτό το έργο. Η πρόσκληση πηγαίνει ακόμα στο { $email }.
participants-invited-badge = Προσκλήθηκε
participants-invited-sub = { $email } · δεν έγινε ακόμα αποδεκτή
participants-invited-pending = Η πρόσκληση δεν έγινε ακόμα αποδεκτή
participants-unlinked = Δεν συνδέεται με λογαριασμό
add-project-create-invite = Δημιουργία και πρόσκληση: { $count }
edit-project-save-invite = Αποθήκευση και πρόσκληση: { $count }
edit-project-you-are = Σε αυτό το έργο είσαι ο/η { $name }
edit-project-no-identity = Δεν έχεις διαλέξει ακόμα ποιος είσαι
edit-project-switch = Αλλαγή
edit-project-choose = Επιλογή
invite-failed = Δεν ήταν δυνατή η αποστολή αυτών των προσκλήσεων: { $emails }
invite-waiting = Αυτοί οι φίλοι πρέπει να ανοίξουν το Counted μία φορά πριν μπορέσουν να προσκληθούν: { $emails }
key-offer-title = Άνοιγμα { $name };
key-offer-body = Έλαβες νέα πρόσβαση σε αυτό το έργο. Αποδέξου την αν προέρχεται από κάποιον που γνωρίζεις.
key-offer-use = Άνοιγμα
invite-again = Νέα πρόσκληση
friend-picker-title = Προσθήκη φίλων
user-selection-invited-hint = Ο/Η { $email } σε προσκάλεσε στο «{ $project }».
user-selection-suggested = Προτείνεται
user-selection-suggested-sub = Ο/Η { $email } σε πρόσθεσε με αυτό το όνομα
user-selection-confirm-as = Είμαι ο/η { $name }
user-selection-missing = Δεν βρίσκεις το όνομά σου; Ζήτα από έναν συμμετέχοντα να σε προσθέσει στις ρυθμίσεις του έργου.

## Επαναλαμβανόμενες δαπάνες

repeat-label = Επανάληψη
repeat-none = Δεν επαναλαμβάνεται
repeat-weekly = Κάθε εβδομάδα
repeat-biweekly = Κάθε 2 εβδομάδες
repeat-monthly = Κάθε μήνα
repeat-quarterly = Κάθε 3 μήνες
repeat-yearly = Κάθε χρόνο
repeat-every-weeks = Κάθε { $count } εβδ.
repeat-every-months = Κάθε { $count } μήνες
repeat-every-years = Κάθε { $count } έτη
repeat-custom = Προσαρμογή…
repeat-every = Κάθε
repeat-unit-weeks = εβδ.
repeat-unit-months = μήνες
repeat-unit-years = έτη
repeat-on-weekday = ημέρα: { $weekday }
repeat-on-day = στις { $day } του μήνα
repeat-on-day-month = στις { $day } { $month }
repeat-month-end = Στους μικρότερους μήνες πέφτει την τελευταία ημέρα.
repeat-ends = Λήγει
repeat-ends-never = Ποτέ
repeat-ends-on = Σε ημερομηνία
repeat-ends-after = Μετά από
repeat-fewer = Λιγότερες
repeat-more = Περισσότερες
repeat-last-on = τελευταία στις { $date }
repeat-variable = Το ποσό αλλάζει κάθε φορά
repeat-variable-hint = Κάθε μία προστίθεται με το τελευταίο ποσό και σημειώνεται «προς επιβεβαίωση».
repeat-done = Τέλος
repeat-no-end = Χωρίς λήξη
repeat-until = Έως { $date }
repeat-occurrences = Επαναλήψεις: { $count }
repeat-offline = Χρειάζεται σύνδεση. Η ίδια η δαπάνη μπορεί να προστεθεί κανονικά.
repeat-foreign = Επαναλαμβάνεται ως { $amount } { $currency }, μετατρεμμένο μία φορά με τη σημερινή ισοτιμία. Θα ειδοποιηθείς αν η ισοτιμία αλλάξει πάνω από 5 %.
repeat-backfill = Ξεκινά στο παρελθόν. Δαπάνες που προστίθενται τώρα: { $count }.
add-and-repeat = Προσθήκη και επανάληψη
weekday-1 = Δευτέρα
weekday-2 = Τρίτη
weekday-3 = Τετάρτη
weekday-4 = Πέμπτη
weekday-5 = Παρασκευή
weekday-6 = Σάββατο
weekday-7 = Κυριακή
recurring-title = Επαναλαμβανόμενες δαπάνες
recurring-strip = Επαναλαμβανόμενες δαπάνες: { $count }
recurring-next = Επόμενη: { $name }, { $date }
recurring-to-confirm = Προς επιβεβαίωση: { $count }
recurring-per-month = Ανά μήνα, περίπου
recurring-your-share = Το μερίδιό σου
recurring-active = Ενεργές
recurring-paused = Σε παύση
recurring-finished = Ολοκληρωμένες
recurring-paid-by = πληρώνει { $name }
recurring-next-on = Επόμενη στις { $date }
recurring-progress = { $done } από { $total }
recurring-rate-badge = Η ισοτιμία άλλαξε { $percent } %
recurring-empty = Τίποτα δεν επαναλαμβάνεται ακόμα. Επίλεξε «Επανάληψη» όταν προσθέτεις δαπάνη: ενοίκιο, συνδρομές, λογαριασμοί.
recurring-next-ones = Επόμενες
recurring-added-so-far = Προστέθηκαν μέχρι τώρα
recurring-set-up-by = Δημιουργήθηκε από
recurring-pause = Παύση
recurring-resume = Συνέχιση
recurring-stop = Διακοπή επανάληψης
recurring-stop-title = Διακοπή του «{ $name }»;
recurring-stop-message = Δεν θα επαναλαμβάνεται πια. Οι δαπάνες που έχουν ήδη προστεθεί μένουν.
recurring-resume-title = Συνέχιση του «{ $name }»;
recurring-resume-message = Επόμενη στις { $date }. Οι ημερομηνίες που χάθηκαν κατά την παύση δεν προστίθενται.
recurring-edit-title = Επεξεργασία επαναλαμβανόμενης δαπάνης
recurring-edit-banner = Οι αλλαγές ισχύουν από { $date }. Οι δαπάνες που έχουν ήδη προστεθεί μένουν ως έχουν.
recurring-next-on-label = Επόμενη στις
recurring-next-too-early = Η επόμενη ημερομηνία πρέπει να είναι μετά την τελευταία δαπάνη που προστέθηκε.
recurring-use-stop = Για να τη σταματήσεις, χρησιμοποίησε «Διακοπή επανάληψης» στην επαναλαμβανόμενη δαπάνη.
recurring-drift = Η ισοτιμία του { $currency } άλλαξε { $percent } % από τη δημιουργία. Κάθε μία προστίθεται ακόμα ως { $amount } { $project_currency } (1 { $currency } = { $rate }). Με τη σημερινή ισοτιμία θα ήταν { $today_amount } { $project_currency }.
recurring-use-rate = Χρήση σημερινής ισοτιμίας
recurring-keep = Διατήρηση { $amount } { $currency }
recurring-added = Προστέθηκαν επαναλαμβανόμενες δαπάνες: { $count }
recurring-blocks-removal = Ο/Η { $name } δεν μπορεί ακόμα να αφαιρεθεί: συμμετέχει σε { $rules }. Αφαίρεσε { $name } από αυτές ή σταμάτησέ τες και αποθήκευσε ξανά.
history-recurring-added = Προστέθηκε αυτόματα: { $name } ({ $date })
history-recurring-created = Δημιουργήθηκε επαναλαμβανόμενη δαπάνη: { $name }
history-recurring-edited = Επεξεργάστηκε επαναλαμβανόμενη δαπάνη: { $name }
history-recurring-paused = Τέθηκε σε παύση επαναλαμβανόμενη δαπάνη: { $name }
history-recurring-resumed = Συνεχίστηκε επαναλαμβανόμενη δαπάνη: { $name }
history-recurring-stopped = Διακόπηκε επαναλαμβανόμενη δαπάνη: { $name }
occurrence-recurring = Επαναλαμβανόμενη δαπάνη
occurrence-auto = Προστέθηκε αυτόματα από επαναλαμβανόμενη δαπάνη.
occurrence-auto-next = Προστέθηκε αυτόματα από επαναλαμβανόμενη δαπάνη. Επόμενη στις { $date }.
occurrence-auto-stopped = Προστέθηκε αυτόματα από επαναλαμβανόμενη δαπάνη που έχει πλέον σταματήσει.
occurrence-manage = Διαχείριση
estimate-badge = Προς επιβεβαίωση
planned-badge = Προγραμματισμένο
catch-up-add = Προσθήκη: { $day }
evening-reminder-offer = Υπενθύμιση στις { $time };
evening-reminder-no = Όχι, ευχαριστώ
evening-reminder-yes = Ναι
evening-reminder-title = Βραδινή υπενθύμιση
evening-reminder-time = Ώρα υπενθύμισης
evening-reminder-text = Κάποιο έξοδο σήμερα;
category-parts-title = Πολλές κατηγορίες
category-parts-single = Μόνο μία
category-parts-add = Κατηγορία
category-parts-too-much = Οι κατηγορίες φτάνουν ή ξεπερνούν το συνολικό ποσό.
category-parts-row = { $category } · { $count } κατηγορίες
wallets-title = Κάρτες και λογαριασμοί
wallets-unspecified = Δεν ορίστηκε
wallets-groups = Ομάδες
wallets-error-too-many = Έως οκτώ: αρχειοθέτησε πρώτα ένα.
wallet-sheet-title = Κάρτα ή λογαριασμός
wallet-deferred = Αναβαλλόμενη χρέωση
wallet-debit-day = Χρέωση στις
wallet-debit-on = Χρέωση στις { $day } { $month }
wallet-paid-with = Πληρώθηκε με
wallet-archive = Αρχειοθέτηση
wallets-offline = Η διαχείριση καρτών και λογαριασμών γίνεται μόνο online. Συνδέσου ξανά και δοκίμασε πάλι.
wallets-error-name = Δώσε ένα όνομα.
wallets-error-missing = Αυτό άλλαξε στο μεταξύ. Κλείσε και δοκίμασε ξανά.
history-wallet-added = Προστέθηκε κάρτα ή λογαριασμός: { $name }
history-wallet-edited = Επεξεργάστηκε κάρτα ή λογαριασμός: { $name }
history-wallet-archived = Αρχειοθετήθηκε κάρτα ή λογαριασμός: { $name }
expense-pending = Σε αναμονή
estimate-title = Ποσό προς επιβεβαίωση.
estimate-body = Προστέθηκε με το προηγούμενο ποσό. Βάλε το πραγματικό όταν το μάθεις.
estimate-confirm = Επιβεβαίωση ποσού
apply-to = Εφαρμογή σε
apply-this-only = Μόνο αυτή τη δαπάνη
apply-and-next = Αυτή και τις επόμενες
apply-and-next-hint = Η επαναλαμβανόμενη δαπάνη αλλάζει από { $date }
apply-rule-failed = Η δαπάνη αποθηκεύτηκε, αλλά η επαναλαμβανόμενη δαπάνη δεν άλλαξε.
occurrence-delete-message = Η «{ $name }» της { $date } θα διαγραφεί οριστικά. Η επανάληψη συνεχίζεται και αυτή η ημερομηνία δεν θα επιστρέψει.
occurrence-delete-one = Διαγραφή μόνο αυτής
occurrence-delete-stop = Διαγραφή και διακοπή επανάληψης
error-recurring-clock = Το ρολόι αυτής της συσκευής πάει μπροστά. Έλεγξε την ημερομηνία και την ώρα.
error-recurring-not-found = Αυτή η επαναλαμβανόμενη δαπάνη δεν υπάρχει πια.
error-recurring-stale = Κάποιος άλλαξε στο μεταξύ αυτή την επαναλαμβανόμενη δαπάνη. Φορτώθηκε ξανά: έλεγξέ την και αποθήκευσε ξανά.
error-too-many-recurring = Αυτό το έργο έχει ήδη 50 επαναλαμβανόμενες δαπάνες. Σταμάτησε μία που δεν χρειάζεσαι για να προσθέσεις νέα.
error-user-in-recurring = Αυτός ο συμμετέχων ανήκει σε επαναλαμβανόμενη δαπάνη. Αφαίρεσέ τον πρώτα από αυτή ή σταμάτησέ την.

home-owed-to-you = Σου χρωστούν
home-you-owe = Χρωστάς
home-details-show = Λεπτομέρειες
home-details-hide = Απόκρυψη λεπτομερειών
home-all-settled = Όλα έχουν εξοφληθεί
home-pay = Πληρωμή
home-remind = Υπενθύμιση
home-remind-message = Μικρή υπενθύμιση: στο { $project } εκκρεμούν ακόμη αποπληρωμές.
home-remind-sent = Η υπενθύμιση στάλθηκε
home-row-owed = σου χρωστούν
home-row-owe = χρωστάς
home-row-settled = Εξοφλημένο
home-row-quits = Είσαι εντάξει
home-row-pending =
    { $count ->
        [one] { $count } εκκρεμής αποπληρωμή
       *[other] { $count } εκκρεμείς αποπληρωμές
    }
home-totals-partial = Χωρίς τα έργα χωρίς συναλλαγματική ισοτιμία
error-account-key-changed = Το κλειδί του λογαριασμού σου άλλαξε σε άλλη συσκευή. Συνδέσου ξανά για να συνεχίσεις.
settings-security = Ασφάλεια
settings-change-password-hint = Τα έργα και τα δεδομένα σου μένουν ως έχουν. Οι άλλες συσκευές σου αποσυνδέονται.
change-password-title = Άλλαξε τον κωδικό σου
change-password-current = Τρέχων κωδικός
change-password-new = Νέος κωδικός
change-password-confirm = Επιβεβαίωσε τον νέο κωδικό
change-password-mismatch = Οι δύο νέοι κωδικοί δεν ταιριάζουν.
change-password-submit = Αλλαγή κωδικού
change-password-submitting = Αλλαγή…
change-password-done = Ο κωδικός άλλαξε. Οι άλλες συσκευές σου αποσυνδέθηκαν.
error-rotation-incomplete = Ο λογαριασμός σου άλλαξε στο μεταξύ. Δοκίμασε ξανά.
error-key-lifecycle-unavailable = Δεν είναι ακόμη διαθέσιμο: πρώτα όλοι χρειάζονται την πιο πρόσφατη έκδοση της εφαρμογής.
compromised-title = Αλλαγή κωδικού και κλειδιών
compromised-body = Ο κωδικός σου και τα κλειδιά του λογαριασμού σου αντικαθίστανται και όλες οι άλλες συσκευές αποσυνδέονται. Οι φίλοι σου θα δουν τον κωδικό ασφαλείας σου να αλλάζει: συγκρίνετέ τον ξανά.
compromised-switch = Ο κωδικός μου ίσως έχει διαρρεύσει
compromised-switch-hint = Αντικαθιστά επίσης τα κλειδιά του λογαριασμού σου.
compromised-recovery-note = Θα λάβεις νέο κλειδί ανάκτησης.
compromised-submit = Αντικατάσταση κωδικού και κλειδιών
compromised-done = Ο κωδικός και τα κλειδιά του λογαριασμού αντικαταστάθηκαν. Ζήτα από τους φίλους σου να συγκρίνουν τον νέο κωδικό ασφαλείας σου.
friends-code-matches = Ο κωδικός ταιριάζει
friends-code-trusted = Ο κωδικός επιβεβαιώθηκε.
settings-recovery-key = Κλειδί ανάκτησης
settings-recovery-key-pending = Ένα νέο κλειδί το αντικαθιστά στις { $when }. Δεν ήσουν εσύ; Ακύρωσέ το με το τρέχον κλειδί σου.
settings-recovery-key-pending-new = Το νέο σου κλειδί ισχύει από { $when }.
recovery-key-cancel-replacement = Ακύρωση του νέου κλειδιού
recovery-key-title = Το κλειδί ανάκτησής σου
recovery-key-body = Γράψ’ το ή αποθήκευσέ το κάπου που μόνο εσύ έχεις πρόσβαση. Το Counted δεν μπορεί να το ξαναδείξει ούτε να το ανακτήσει για σένα.
recovery-key-copy = Αντιγραφή
recovery-key-copied = Αντιγράφηκε
recovery-key-save = Αποθήκευση ως αρχείο
recovery-key-print = Εκτύπωση
recovery-key-next = Συνέχεια
recovery-key-confirm-last = Για να ελέγξεις ότι αντέγραψες σωστά το κλειδί, πληκτρολόγησε τους 4 τελευταίους χαρακτήρες του.
recovery-key-confirm-mismatch = Οι χαρακτήρες δεν ταιριάζουν. Έλεγξέ τους και δοκίμασε ξανά.
recovery-key-password-body = Πληκτρολόγησε τον κωδικό σου για να αποθηκεύσεις το κλειδί στον λογαριασμό.
recovery-key-submit = Αποθήκευση κλειδιού
recovery-key-done = Το κλειδί ανάκτησης αποθηκεύτηκε.
recovery-key-replacement-done = Το νέο κλειδί αποθηκεύτηκε. Αντικαθιστά το τρέχον σε 72 ώρες· μέχρι τότε το τρέχον λειτουργεί ακόμα.
recovery-key-field = Κλειδί ανάκτησης
recovery-key-file-intro = Κλειδί ανάκτησης Counted
recovery-key-cancel-done = Το νέο κλειδί ακυρώθηκε.
recovery-check-body = Πληκτρολόγησε ή επικόλλησε το κλειδί ανάκτησής σου μία φορά.
recovery-check-open-file = Άνοιγμα αρχείου
recovery-check-done = Έγινε
compromised-new-key = Αποθήκευσε τώρα το νέο κλειδί ανάκτησης: αντικαθιστά το παλιό.
pending-reset-title = Ζητήθηκε επαναφορά
pending-reset-body = Ισχύει από { $when }. Δεν ήσουν εσύ; Ακύρωσέ το με τον κωδικό πρόσβασής σου.
pending-reset-cancel = Ακύρωση επαναφοράς
pending-reset-cancelled = Η επαναφορά ακυρώθηκε.
undelivered-notice-title = Το email ασφαλείας δεν στάλθηκε
undelivered-password-changed = Ο κωδικός σου άλλαξε
undelivered-recovery-key-set = Δημιουργήθηκε κλειδί ανάκτησης
undelivered-recovery-key-replacement = Ζητήθηκε νέο κλειδί ανάκτησης
undelivered-reset-requested = Ζητήθηκε επαναφορά λογαριασμού
undelivered-reset-cancelled = Η επαναφορά ακυρώθηκε
undelivered-account-recovered = Ο λογαριασμός ανακτήθηκε
undelivered-reset-undone = Ο λογαριασμός είναι όπως πριν
undelivered-account-disabled = Ο λογαριασμός απενεργοποιήθηκε
login-forgot = Ξέχασες τον κωδικό;
forgot-title = Ξέχασες τον κωδικό
forgot-body = Πληκτρολόγησε το email σου. Αν έχει λογαριασμό, στέλνουμε σύνδεσμο για νέο κωδικό.
forgot-submit = Αποστολή συνδέσμου
forgot-sent = Αν η διεύθυνση έχει λογαριασμό, ο σύνδεσμος είναι καθ’ οδόν. Λήγει σε 24 ώρες.
reset-title = Ανάκτησε τον λογαριασμό σου
reset-with-key-body = Πληκτρολόγησε το κλειδί ανάκτησης και νέο κωδικό: όλα επιστρέφουν όπως ήταν.
reset-submit-key = Ανάκτηση του λογαριασμού μου
reset-no-key = Δεν έχω το κλειδί ανάκτησης
reset-without-key-title = Επαναφορά χωρίς κλειδί ανάκτησης
reset-without-key-body = Ο λογαριασμός σου ξεκινά από την αρχή με νέο κωδικό σε 72 ώρες. Τα έργα επιστρέφουν από τις συσκευές σου και τους συνδέσμους κοινοποίησης· οι προτιμήσεις, τα στοιχεία πληρωμής και οι κωδικοί των φίλων όχι. Μέχρι τότε ο τρέχων κωδικός λειτουργεί και μπορεί να ακυρώσει την επαναφορά.
reset-name = Το όνομά σου
reset-submit-request = Επαναφορά του λογαριασμού μου
reset-requested = Έγινε. Ο νέος κωδικός λειτουργεί από { $when }. Μέχρι τότε ο τρέχων λειτουργεί και μπορεί να το ακυρώσει.
reset-pending-already = Μια επαναφορά εκκρεμεί ήδη έως { $when }. Ένα νέο αίτημα ξεκινά ξανά τις 72 ώρες.
recovered-done = Ο λογαριασμός σου επέστρεψε. Οι άλλες συσκευές αποσυνδέθηκαν.
session-ended = Η σύνδεσή σου έληξε. Συνδέσου ξανά: τα έργα σου είναι ακόμα εδώ.
login-reset-undoable = Αυτός ο κωδικός αντικαταστάθηκε από επαναφορά τις τελευταίες 30 ημέρες. Αν δεν τη ζήτησες, αναίρεσέ τη: ο λογαριασμός επιστρέφει όπως ήταν.
login-undo-reset = Αναίρεση επαναφοράς
reset-undone = Η επαναφορά αναιρέθηκε. Ο λογαριασμός σου είναι όπως πριν.
error-reset-pending = Ο νέος κωδικός λειτουργεί όταν η επαναφορά τεθεί σε ισχύ, 72 ώρες μετά το αίτημα.
error-reset-blocks-key-change = Μια επαναφορά αυτού του λογαριασμού εκκρεμεί. Αυτή η αλλαγή θα λειτουργεί ξανά μόλις η επαναφορά ισχύσει ή ακυρωθεί.
error-account-disabled = Ο λογαριασμός διαγράφηκε λίγο μετά από επαναφορά και περιμένει να σβηστεί. Ο προηγούμενος κωδικός μπορεί ακόμη να αναιρέσει την επαναφορά.
error-deletion-held = Εκκρεμεί επαναφορά ή αλλαγή κλειδιού. Για να διαγράψεις τώρα, πληκτρολόγησε το κλειδί ανάκτησης που είχες πριν.
error-recovery-key-invalid = Αυτό το κλειδί ανάκτησης δεν ανοίγει αυτόν τον λογαριασμό.
error-recovery-key-held = Αυτό το νέο κλειδί δεν είναι ακόμη ενεργό.
error-project-key-required = Αυτό το έργο χρειάζεται το κλειδί του. Άνοιξέ το ξανά από τον σύνδεσμο κοινοποίησης.
names-or = { $first } ή { $last }
participants-admin-badge = Διαχειριστής
edit-project-succession = Αν το έργο μείνει χωρίς διαχείριση, τον ρόλο αναλαμβάνει το μέλος με λογαριασμό που είναι στο έργο περισσότερο καιρό.
member-sheet-account = Μέλος με λογαριασμό
member-actions = Ενέργειες: { $name }
member-make-admin = Ανάθεση ρόλου διαχειριστή
member-make-admin-hint = Θα μπορεί να αλλάζει το κλειδί του έργου και να αφαιρεί μέλη.
member-made-admin = { $name }: έχει πλέον τον ρόλο διαχειριστή.
group-security = Ασφάλεια έργου
group-security-admin = Ασφάλεια έργου · έχεις τον ρόλο διαχειριστή
group-rotate = Αλλαγή κλειδιού έργου
group-rotate-hint = Αν ο σύνδεσμος του έργου διέρρευσε: όσοι έχουν τον παλιό σύνδεσμο χάνουν την πρόσβαση στο έργο.
group-remove = Αφαίρεση κάποιου από το έργο
group-remove-hint = Αφαιρεί την πρόσβαση και αλλάζει ταυτόχρονα το κλειδί.
group-admins-only = Μόνο για διαχειριστές.
group-admins-only-account = Μόνο για διαχειριστές, που έχουν λογαριασμό.
group-ask-admin = Ρώτα το άτομο που διαχειρίζεται το έργο: { $names }.
group-ask-admins = Ρώτα τα άτομα που διαχειρίζονται το έργο: { $names }.
group-ask-an-admin = Ρώτα ένα από τα άτομα που διαχειρίζονται το έργο.
group-with-account = Με λογαριασμό
group-free = Δωρεάν
group-sign-in-hint = Ένα άτομο που διαχειρίζεται το έργο ({ $names }) μπορεί μετά να σου δώσει τον ρόλο.
group-sign-in-hint-any = Ένα άτομο που διαχειρίζεται το έργο μπορεί μετά να σου δώσει τον ρόλο.
group-no-admin = Αυτό το έργο δεν έχει διαχειριστή, οπότε το κλειδί του δεν μπορεί να αλλάξει.
group-hide = Απόκρυψη κάποιου
group-hide-hint = Κρύβει το άτομο από τις λίστες χωρίς να αφαιρεί την πρόσβαση: ο σύνδεσμος και το κλειδί εξακολουθούν να λειτουργούν.
group-recreate-hint = Αυτό το έργο δεν έχει διαχειριστή. Για να αφαιρέσεις ένα μέλος, δημιούργησε νέο έργο.
group-recreate = Δημιουργία νέου έργου
group-no-admin-yet = Αυτό το έργο δεν έχει ακόμη διαχειριστή.
group-creator-hint = Μόνο εσύ μπορείς να αναλάβεις τη διαχείριση αυτού του έργου, δημιουργώντας λογαριασμό.
group-creator-elsewhere-hint = Μόνο το άτομο που δημιούργησε το έργο μπορεί να αναλάβει τη διαχείρισή του, δημιουργώντας λογαριασμό. Αλλιώς, δημιούργησε νέο έργο για να αφαιρέσεις ένα μέλος.
member-revoke-admin = Αφαίρεση ρόλου διαχειριστή
member-revoke-admin-hint = Δεν θα μπορεί πλέον να αλλάζει το κλειδί του έργου ούτε να αφαιρεί μέλη.
member-revoked-admin = { $name }: δεν έχει πλέον τον ρόλο διαχειριστή.
member-step-down = Παραίτηση από τον ρόλο διαχειριστή
member-step-down-hint = Δεν θα μπορείς πλέον να αλλάζεις το κλειδί του έργου ούτε να αφαιρείς μέλη.
member-stepped-down = Δεν έχεις πλέον τον ρόλο διαχειριστή.
member-remove = Αφαίρεση από το έργο
member-remove-hint = Αλλάζει το κλειδί του έργου. { $name }: δεν θα διαβάζει πια τίποτα νέο.
member-hide = Απόκρυψη από τις λίστες
error-user-not-admin = Αυτό το μέλος δεν έχει τον ρόλο διαχειριστή.
error-creator-proof-invalid = Αυτή η συσκευή δεν δημιούργησε αυτό το έργο.
error-project-has-admin = Αυτό το έργο έχει ήδη διαχειριστή.
error-stale-rev = Αυτό άλλαξε στο μεταξύ σε άλλη συσκευή. Δοκίμασε ξανά.
error-rev-required = Για να αποθηκεύσεις αυτή την αλλαγή χρειάζεται νεότερη έκδοση της εφαρμογής. Ενημέρωσε την εφαρμογή.
participants-reloaded = Κάποιος άλλαξε στο μεταξύ τους συμμετέχοντες. Φορτώθηκαν ξανά: έλεγξέ τους και αποθήκευσε ξανά.
participants-reload-unreadable = Κάποιοι συμμετέχοντες δεν μπορούν να διαβαστούν σε αυτή τη συσκευή, οπότε οι αλλαγές στους συμμετέχοντες δεν αποθηκεύτηκαν. Άνοιξε ξανά το έργο.
error-not-project-admin = Μόνο η διαχείριση του έργου μπορεί να το κάνει αυτό.
error-user-not-claimed = Αυτό το άτομο δεν έχει λογαριασμό, οπότε δεν μπορεί να έχει τον ρόλο διαχειριστή.
error-project-key-rotated = Το κλειδί του έργου άλλαξε. Ζήτα τον νέο σύνδεσμο από ένα μέλος.
error-project-rotating = Το κλειδί του έργου αλλάζει. Δοκίμασε ξανά σε λίγο.
error-rotation-expired = Η αλλαγή κλειδιού κράτησε πολύ και ακυρώθηκε. Ξεκίνα από την αρχή.
error-rotation-rows-changed = Το έργο άλλαξε κατά την αλλαγή κλειδιού. Ξεκίνα από την αρχή.
project-rotated-title = Δεν έχεις πια πρόσβαση σε αυτό το έργο
project-rotated-body = Το κλειδί αυτού του έργου άλλαξε. Ζήτα τον νέο σύνδεσμο από τη διαχείριση του έργου.
store-locked-title = Τα αποθηκευμένα δεδομένα σου είναι κλειδωμένα
store-locked-body = Το Counted δεν μπόρεσε να ανοίξει τα δεδομένα που είναι αποθηκευμένα σε αυτό το τηλέφωνο. Ξεκλείδωσε το τηλέφωνο και δοκίμασε ξανά.
store-lost-title = Αυτό το τηλέφωνο έχασε το κλειδί των δεδομένων του
store-lost-body = Το Counted δεν μπορεί πια να ανοίξει τα δεδομένα που είναι αποθηκευμένα σε αυτό το τηλέφωνο. Κάνε επαναφορά για να ξεκινήσεις από την αρχή: τα έργα που είναι αποθηκευμένα στον λογαριασμό σου επιστρέφουν όταν συνδεθείς.
store-retry = Δοκίμασε ξανά
store-reset = Επαναφορά αυτού του τηλεφώνου
store-reset-warning = Τα έργα που δεν είναι αποθηκευμένα σε λογαριασμό θα χαθούν οριστικά.
store-reset-confirm = Επαναφορά και απώλειά τους
store-memory-title = Αυτό το τηλέφωνο δεν μπορεί να προστατεύσει τα δεδομένα σου
store-memory-body = Το Counted δεν αποθηκεύει τίποτα σε αυτό. Συνδέσου κάθε φορά που ανοίγεις την εφαρμογή και θα βρεις τα έργα σου.
set-aside-title = Βρέθηκαν έργα που έλειπαν: { $count }
set-aside-delete-title = Διαγραφή αυτών των έργων;
set-aside-delete-message = Αυτή η συσκευή θα τα χάσει οριστικά.
project-rotated-open-link = Άνοιγμα συνδέσμου
rotation-remove-title = Αφαίρεση από το έργο: { $name };
rotation-rotate-title = Αλλαγή κλειδιού του έργου;
rotation-remove-body = Η αφαίρεση μέλους σημαίνει δημιουργία νέου κλειδιού. Θα πρέπει να μοιραστείς τον νέο σύνδεσμο με τα άτομα χωρίς λογαριασμό.
rotation-rotate-body = Με τον παλιό σύνδεσμο δεν θα υπάρχει πια πρόσβαση στο έργο. Θα πρέπει να μοιραστείς τον νέο σύνδεσμο με τα άτομα χωρίς λογαριασμό.
rotation-boxed =
    { $count ->
        [0] Κανένα άλλο μέλος δεν θα πάρει το κλειδί αυτόματα
        [one] { $count } μέλος θα πάρει το κλειδί αυτόματα
       *[other] { $count } μέλη θα πάρουν το κλειδί αυτόματα
    }
rotation-by-link-title = Άτομα στα οποία θα πρέπει να στείλεις τον νέο σύνδεσμο
rotation-by-link-hint = Αυτά τα άτομα δεν έχουν λογαριασμό. Θα τους στείλεις τον σύνδεσμο αμέσως μετά.
rotation-names-and = { $first } και { $last }
rotation-names-and-others = { $names } και { $count } ακόμη
rotation-confirm-remove = Αφαίρεση και αλλαγή κλειδιού
rotation-confirm-rotate = Αλλαγή κλειδιού
claims-reset = Επαναφορά του ποιος είναι ποιος
claims-reset-title = Επαναφορά του ποιος είναι ποιος;
claims-reset-body = Κάθε μέλος επιβεβαιώνει ξανά τον συμμετέχοντά του.
claims-reset-first = Κάνε πρώτα επαναφορά του ποιος είναι ποιος
claims-unsynced = Αναμονή συγχρονισμού
claims-readable = Το ποιος είναι ποιος διαβάζεται ξανά
rotation-sealed =
    { $count ->
        [one] { $shown } στοιχείο κρυπτογραφήθηκε ξανά
       *[other] { $shown } στοιχεία κρυπτογραφήθηκαν ξανά
    }
rotation-done-title = Το νέο κλειδί ισχύει
rotation-done-removed = { $name } δεν συμμετέχει πια στο έργο.
rotation-done-rotated = Το κλειδί του έργου άλλαξε.
rotation-done-boxed =
    { $count ->
        [0] Κανένα άλλο μέλος δεν πήρε το κλειδί αυτόματα.
        [one] { $count } μέλος πήρε το κλειδί αυτόματα.
       *[other] { $count } μέλη πήραν το κλειδί αυτόματα.
    }
rotation-new-link =
    { $count ->
        [0] Νέος σύνδεσμος του έργου
        [one] Νέος σύνδεσμος για αποστολή · { $count } άτομο χωρίς λογαριασμό
       *[other] Νέος σύνδεσμος για αποστολή · { $count } άτομα χωρίς λογαριασμό
    }
rotation-link-renewed = Ο σύνδεσμος ανανεώθηκε με επιτυχία.
security-securing = Ασφάλιση…
login-securing-finish = Ολοκλήρωσέ την στη συσκευή που χρησιμοποίησες.
login-securing-recovery = Χρήση κλειδιού ανάκτησης
login-securing-reset = Επαναφορά κωδικού
security-recovery-check = Προς έλεγχο
fault-title = Πρόβλημα διακομιστή
fault-waiting = Αναμονή
fault-ask-link = Ζήτα σύνδεσμο
fault-replace-keys = Αντικατάσταση κλειδιών
fault-ask-message = Μπορείς να μου ξαναστείλεις τον σύνδεσμο για «{ $name }»;
fault-to-redo = Για επανάληψη
fault-redo-remove = Αφαίρεση: { $name }
manifest-key-change = Το κλειδί αλλάζει
manifest-member-check = Αναμονή για ένα μέλος
history-key-changed = Το κλειδί του έργου άλλαξε
history-member-removed = { $name } δεν συμμετέχει πια στο έργο
history-claim-converted = Ενημερώθηκε η σύνδεση με λογαριασμό: { $name }
project-rotated-row-hint = Το κλειδί άλλαξε. Ζήτα τον νέο σύνδεσμο.

## Settings and Friends redesign (docs/plans/friends-settings-redesign.md)
settings-group-sharing = Κοινή χρήση
settings-group-help = Βοήθεια και πληροφορίες
settings-recovery-key-created = Δημιουργήθηκε
settings-recovery-key-missing = Προς δημιουργία
settings-recovery-key-replacing = Αντικατάσταση σε αναμονή
settings-password = Κωδικός
settings-recovery-key-footnote = Χωρίς κλειδί ανάκτησης, ένας ξεχασμένος κωδικός σβήνει τις προτιμήσεις σου, τα στοιχεία πληρωμής και τους κωδικούς των φίλων.
erase-device-row = Διαγραφή αυτής της συσκευής
erase-device-row-hint = Σε αποσυνδέει και διαγράφει τα δεδομένα που είναι αποθηκευμένα σε αυτή τη συσκευή.
account-delete-hint = Άμεσα και οριστικά.
settings-open-source = Ανοιχτός κώδικας, AGPL-3.0
settings-upsell-short = Χωρίς λογαριασμό, τα έργα σου μένουν σε αυτή τη συσκευή. Με λογαριασμό σε ακολουθούν παντού, κρυπτογραφημένα.
settings-locked-group = Με λογαριασμό
settings-locked-payment-short = Το βλέπουν όσοι σου χρωστούν
payment-methods-title = Μέθοδοι πληρωμής
payment-methods-row-hint = Κοινές με τους φίλους σου
payment-methods-intro = Κοινές με τους φίλους σου. Κρυπτογραφημένες με τον λογαριασμό σου.
payment-methods-footnote = Μια μέθοδος πληρωμής κοινοποιείται (έως 20) στα μέλη των έργων σου, στην καρτέλα Εξόφληση.
payment-method-shared-pill = Κοινή
payment-method-share-groups = Κοινή χρήση στις ομάδες σου
payment-method-label-optional = Όνομα (προαιρετικό)
payment-method-delete-confirm-title = Διαγραφή αυτής της μεθόδου πληρωμής;
payment-method-delete-confirm-message = Η μέθοδος { $name } δεν θα εμφανίζεται πια στα έργα σου.
payment-methods-empty-title = Καμία μέθοδος πληρωμής
payment-methods-empty-body = Πρόσθεσε το IBAN σου ή την εφαρμογή πληρωμών σου: θα το βλέπουν όσοι σου χρωστούν.
payment-method-masked = { $kind } που λήγει σε { $last }
friends-to-check = Προς έλεγχο
friends-code-changed-row = Ο κωδικός του άλλαξε
friends-own-code = Ο κωδικός ασφαλείας σου
friends-own-code-hint = Οι φίλοι σου βλέπουν αυτόν τον κωδικό όταν ανοίγουν τη σελίδα σου. Αν είναι ο ίδιος και σε εκείνους, προσκαλούν πράγματι εσένα.
friends-received = Ληφθέντα
friends-received-on = Λήφθηκε στις { $date }
friends-pending = Σε αναμονή
friends-from-project = Από ένα έργο
friends-accept-label = Αποδοχή του αιτήματος από { $email }
friends-decline-label = Απόρριψη του αιτήματος από { $email }
friends-send = Αποστολή
friends-sent-hint = Δεν έχει λογαριασμό ακόμα; Ενημέρωσέ το: το μήνυμα το προσκαλεί να εγγραφεί με αυτή τη διεύθυνση.
friends-add-shares = Αυτό το άτομο θα δει το όνομα και τη διεύθυνσή σου: { $name }, { $email }
friends-shared-projects = Κοινά έργα
friends-shared-count = { $count ->
    [one] { $count } κοινό έργο
   *[other] { $count } κοινά έργα
}
friends-shared-all = Εμφάνιση όλων
friends-name-pending = Χωρίς όνομα ακόμα
settings-name-title = Το όνομά σου
name-shared-hint = Οι φίλοι σου βλέπουν αυτό το όνομα
name-not-shown = Αυτό το όνομα δεν μπορεί να εμφανιστεί. Άλλαξέ το.
friends-mail-checkbox = Στείλε και πρόσκληση με email
friends-mail-helper = Το email δεν είναι κρυπτογραφημένο από άκρο σε άκρο και θα το επεξεργαστεί ο πάροχός μας. Η διεύθυνσή σου θα εμφανίζεται στο email που στέλνεται.
friends-mail-learn-more = Μάθε περισσότερα
friends-sent-mail-hint = Το Counted στέλνει email σε αυτή τη διεύθυνση, εκτός αν έλαβε πρόσφατα πρόσκληση ή έχει καταργήσει την εγγραφή της.
friends-sent-private-hint = Τίποτα δεν βγήκε από την κρυπτογράφηση.
friends-add-another = Πρόσθεσε κι άλλο άτομο
unsubscribe-title = Email πρόσκλησης
unsubscribe-body = Διακοπή όλων των email πρόσκλησης από το Counted σε αυτή τη διεύθυνση; Οι φίλοι σου μπορούν ακόμα να σε προσκαλέσουν στην εφαρμογή.
unsubscribe-kept = Για να τηρείται αυτή η επιλογή, το Counted κρατά ένα αποτύπωμα της διεύθυνσης, ποτέ την ίδια τη διεύθυνση.
unsubscribe-confirm = Να μη μου στέλνονται ποτέ προσκλήσεις με email
unsubscribe-done = Έγινε. Το Counted δεν θα στείλει ξανά email πρόσκλησης σε αυτή τη διεύθυνση.
friends-their-code = Ο κωδικός ασφαλείας του
friends-code-compare-hint = Διαβάστε τον μαζί. Πρέπει να βλέπει τον ίδιο κωδικό στην κορυφή της σελίδας Φίλοι.
friends-no-key-hint = Δεν είναι έτοιμο ακόμα: το κλειδί του δημιουργείται την επόμενη φορά που θα ανοίξει το Counted. Μέχρι τότε, δεν μπορείς να τον προσκαλέσεις.
friends-remove-row = Αφαίρεση από τους φίλους μου
friends-new-code = Νέος κωδικός
friends-key-changed-hint-short = Ελέγξτε αυτόν τον κωδικό μαζί, εκτός αυτής της εφαρμογής. Μέχρι τότε, οι προσκλήσεις μαζί του είναι μπλοκαρισμένες.
friends-kem-changed-title = Το κλειδί του αντικαταστάθηκε
friends-kem-changed-body = Το μετακβαντικό μέρος του κλειδιού του άλλαξε, αλλά όχι ο κωδικός του. Η ασφάλιση ενός λογαριασμού αλλάζει και τα δύο, οπότε ίσως κάποιος αντικατέστησε αυτό το κλειδί. Οι προσκλήσεις μαζί του παραμένουν μπλοκαρισμένες.
friends-kem-changed-hint = Μπορείς να τον αφαιρέσεις και μετά να στείλεις νέο αίτημα: το κλειδί του θα καρφιτσωθεί ξανά.
friends-key-unsigned-body = Τα κλειδιά του δεν ταιριάζουν με τον κωδικό του. Οι προσκλήσεις μαζί του παραμένουν μπλοκαρισμένες.
friends-compare-again = Σύγκρινε ξανά
friends-verified = Επαληθευμένο
friends-verified-hint = Κάθε αλλαγή κλειδιού θα σου ζητήσει να συγκρίνεις ξανά.
friends-qr = Κωδικός QR
friends-qr-scan = Σάρωσε το QR του
friends-qr-match = Οι κωδικοί ταιριάζουν
friends-qr-mark = Επισήμανση ως επαληθευμένο
friends-qr-mismatch = Οι κωδικοί διαφέρουν
friends-qr-none = Δεν βρέθηκε κωδικός
friends-pending-sheet = Το αίτημα στάλθηκε, σε αναμονή.
friends-withdraw-row = Ακύρωση του αιτήματος
friends-empty-title = Δεν έχεις φίλους ακόμα
friends-empty-body = Πρόσθεσε κάποιον με email και μετά προσκάλεσέ τον σε ένα έργο χωρίς να μοιραστείς σύνδεσμο.
friends-requests-empty-title = Κανένα αίτημα
friends-requests-empty-body = Τα αιτήματα που λαμβάνεις και στέλνεις εμφανίζονται εδώ.
friends-code-hidden = Ο κωδικός σου είναι κρυφός.
friends-code-hidden-body = Ένα κλειδί που στάλθηκε για τον λογαριασμό σου δεν ταιριάζει με αυτή τη συσκευή. Οι προσκλήσεις είναι απενεργοποιημένες εδώ.

### Link preview

share-preview-title = Τα έξοδά μας στο Counted
share-preview-description = Άνοιξε τον σύνδεσμο για να δεις τα έξοδα και ποιος χρωστάει τι. Χωρίς λογαριασμό, κρυπτογραφημένα στη συσκευή σου.

### Currency names

currency-EUR = Ευρώ
currency-AED = Ντιράμ Ηνωμένων Αραβικών Εμιράτων
currency-AFN = Αφγάνι Αφγανιστάν
currency-ALL = Λεκ Αλβανίας
currency-AMD = Ντραμ Αρμενίας
currency-AOA = Κουάνζα Ανγκόλας
currency-ARS = Πέσο Αργεντινής
currency-AUD = Δολάριο Αυστραλίας
currency-AWG = Φλορίνι Αρούμπας
currency-AZN = Μανάτ Αζερμπαϊτζάν
currency-BAM = Μετατρέψιμο Μάρκο Βοσνίας-Ερζεγοβίνης
currency-BBD = Δολάριο Μπαρμπέιντος
currency-BDT = Τάκα Μπαγκλαντές
currency-BHD = Δηνάριο Μπαχρέιν
currency-BIF = Φράγκο Μπουρούντι
currency-BMD = Δολάριο Βερμούδων
currency-BND = Δολάριο Μπρουνέι
currency-BOB = Μπολιβιάνο Βολιβίας
currency-BRL = Ρεάλ Βραζιλίας
currency-BSD = Δολάριο Μπαχαμών
currency-BTN = Νγκούλτρουμ Μπουτάν
currency-BWP = Πούλα Μποτσουάνας
currency-BYN = Ρούβλι Λευκορωσίας
currency-BZD = Δολάριο Μπελίζ
currency-CAD = Δολάριο Καναδά
currency-CDF = Φράγκο Κονγκό
currency-CHF = Φράγκο Ελβετίας
currency-CLP = Πέσο Χιλής
currency-CNY = Γουάν Κίνας
currency-COP = Πέσο Κολομβίας
currency-CRC = Κολόν Κόστα Ρίκα
currency-CUP = Πέσο Κούβας
currency-CVE = Εσκούδο Πράσινου Ακρωτηρίου
currency-CZK = Κορόνα Τσεχίας
currency-DJF = Φράγκο Τζιμπουτί
currency-DKK = Κορόνα Δανίας
currency-DOP = Πέσο Δομινικανής Δημοκρατίας
currency-DZD = Δηνάριο Αλγερίας
currency-EGP = Λίρα Αιγύπτου
currency-ERN = Νάκφα Ερυθραίας
currency-ETB = Μπιρ Αιθιοπίας
currency-FJD = Δολάριο Φίτζι
currency-FKP = Λίρα Νήσων Φόκλαντ
currency-GBP = Λίρα Στερλίνα Βρετανίας
currency-GEL = Λάρι Γεωργίας
currency-GHS = Σέντι Γκάνας
currency-GIP = Λίρα Γιβραλτάρ
currency-GMD = Νταλάσι Γκάμπιας
currency-GNF = Φράγκο Γουινέας
currency-GTQ = Κουετσάλ Γουατεμάλας
currency-GYD = Δολάριο Γουιάνας
currency-HKD = Δολάριο Χονγκ Κονγκ
currency-HNL = Λεμπίρα Ονδούρας
currency-HTG = Γκουρντ Αϊτής
currency-HUF = Φιορίνι Ουγγαρίας
currency-IDR = Ρουπία Ινδονησίας
currency-ILS = Νέο Σέκελ Ισραήλ
currency-INR = Ρουπία Ινδίας
currency-IQD = Δηνάριο Ιράκ
currency-IRR = Ριάλ Ιράν
currency-ISK = Κορόνα Ισλανδίας
currency-JMD = Δολάριο Τζαμάικας
currency-JOD = Δηνάριο Ιορδανίας
currency-JPY = Γιεν Ιαπωνίας
currency-KES = Σελίνι Κένυας
currency-KGS = Σομ Κιργιζίας
currency-KHR = Ρίελ Καμπότζης
currency-KMF = Φράγκο Κομορών
currency-KPW = Γουόν Βόρειας Κορέας
currency-KRW = Γουόν Νότιας Κορέας
currency-KWD = Δηνάριο Κουβέιτ
currency-KYD = Δολάριο Νήσων Κέιμαν
currency-KZT = Τένγκε Καζακστάν
currency-LAK = Κιπ Λάος
currency-LBP = Λίρα Λιβάνου
currency-LKR = Ρουπία Σρι Λάνκα
currency-LRD = Δολάριο Λιβερίας
currency-LSL = Λότι Λεσότο
currency-LYD = Δηνάριο Λιβύης
currency-MAD = Ντιράμ Μαρόκου
currency-MDL = Λέου Μολδαβίας
currency-MGA = Αριάρι Μαδαγασκάρης
currency-MKD = Δηνάριο ΠΓΔΜ
currency-MMK = Κιάτ Μιανμάρ
currency-MNT = Τουγκρίκ Μογγολίας
currency-MOP = Πατάκα Μακάο
currency-MRU = Ουγκίγια Μαυριτανίας
currency-MUR = Ρουπία Μαυρικίου
currency-MVR = Ρουφίγια Μαλδίβων
currency-MWK = Κουάτσα Μαλάουι
currency-MXN = Πέσο Μεξικού
currency-MYR = Ρινγκίτ Μαλαισίας
currency-MZN = Μετικάλ Μοζαμβίκης
currency-NAD = Δολάριο Ναμίμπιας
currency-NGN = Νάιρα Νιγηρίας
currency-NIO = Χρυσή Κόρδοβα Νικαράγουας
currency-NOK = Κορόνα Νορβηγίας
currency-NPR = Ρουπία Νεπάλ
currency-NZD = Δολάριο Νέας Ζηλανδίας
currency-OMR = Ριάλ Ομάν
currency-PAB = Μπαλμπόα Παναμά
currency-PEN = Σολ Περού
currency-PGK = Κίνα Παπούας Νέας Γουινέας
currency-PHP = Πέσο Φιλιππίνων
currency-PKR = Ρουπία Πακιστάν
currency-PLN = Ζλότι Πολωνίας
currency-PYG = Γκουαρανί Παραγουάης
currency-QAR = Ριάλ Κατάρ
currency-RON = Λέου Ρουμανίας
currency-RSD = Δηνάριο Σερβίας
currency-RUB = Ρούβλι Ρωσίας
currency-RWF = Φράγκο Ρουάντας
currency-SAR = Ριάλ Σαουδικής Αραβίας
currency-SBD = Δολάριο Νήσων Σολομώντος
currency-SCR = Ρουπία Σεϋχελλών
currency-SDG = Λίρα Σουδάν
currency-SEK = Κορόνα Σουηδίας
currency-SGD = Δολάριο Σιγκαπούρης
currency-SHP = Λίρα Αγίας Ελένης
currency-SLE = Λεόνε Σιέρα Λεόνε
currency-SOS = Σελίνι Σομαλίας
currency-SRD = Δολάριο Σουρινάμ
currency-SSP = Λίρα Νότιου Σουδάν
currency-STN = Ντόμπρα Σάο Τομέ και Πρίνσιπε
currency-SVC = Κολόν Ελ Σαλβαδόρ
currency-SYP = Λίρα Συρίας
currency-SZL = Λιλανγκένι Σουαζιλάνδης
currency-THB = Μπατ Ταϊλάνδης
currency-TJS = Σομόνι Τατζικιστάν
currency-TMT = Μάνατ Τουρκμενιστάν
currency-TND = Δηνάριο Τυνησίας
currency-TOP = Παάγκα Τόνγκα
currency-TRY = Λίρα Τουρκίας
currency-TTD = Δολάριο Τρινιντάντ και Τομπάγκο
currency-TWD = Νέο δολάριο Ταϊβάν
currency-TZS = Σελίνι Τανζανίας
currency-UAH = Γρίβνα Ουκρανίας
currency-UGX = Σελίνι Ουγκάντας
currency-USD = Δολάριο ΗΠΑ
currency-UYU = Πέσο Ουρουγουάης
currency-UZS = Σομ Ουζμπεκιστάν
currency-VES = Μπολιβάρ Βενεζουέλας
currency-VND = Ντονγκ Βιετνάμ
currency-VUV = Βατού Βανουάτου
currency-WST = Τάλα Σαμόα
currency-XAF = Φράγκο CFA Κεντρικής Αφρικής
currency-XCD = Δολάριο Ανατολικής Καραϊβικής
currency-XCG = Caribbean Guilder
currency-XOF = Φράγκο CFA Δυτικής Αφρικής
currency-XPF = Φράγκο CFP
currency-YER = Ριάλ Υεμένης
currency-ZAR = Ραντ Νότιας Αφρικής
currency-ZMW = Κουάτσα Ζάμπιας
currency-ZWG = Zimbabwe Gold
badges-title = Τα σήματά μου
badges-row-count = { $earned } από { $total }
badges-collection = Η συλλογή μου
badges-family-discovery = Ανακάλυψη
badges-family-security = Ασφάλεια
badges-family-together = Μαζί
badges-family-personal = Τα έξοδά μου
badges-show = Εμφάνιση σημάτων
badges-show-hint = Η συλλογή και τα μηνύματα «Κέρδισες σήμα»
badges-private = Κανείς άλλος δεν βλέπει αυτά τα σήματα. Υπολογίζονται στη συσκευή σου και δεν ξεκλειδώνουν τίποτα.
badges-earned-toast = Κέρδισες σήμα: { $name }.
badges-earned-on = Κερδήθηκε στις { $date }
badges-locked = Δεν το έχεις κερδίσει ακόμη
badge-premier-ticket = Πρώτη απόδειξη
badge-premier-ticket-how = Σάρωσε μια απόδειξη για να συμπληρώσεις ένα έξοδο.
badge-touriste = Ταξίδι
badge-touriste-how = Πρόσθεσε ένα έξοδο σε νόμισμα διαφορετικό από του έργου, για παράδειγμα στο «Τα έξοδά μου».
badge-recurrent = Επανάληψη
badge-recurrent-how = Δημιούργησε ένα επαναλαμβανόμενο έξοδο.
badge-demenagement = Μετακόμιση
badge-demenagement-how = Εισήγαγε ένα έργο από το Tricount.
badge-archiviste = Αρχείο
badge-archiviste-how = Εξήγαγε ένα έργο σε CSV ή JSON.
badge-hors-ligne = Εκτός σύνδεσης
badge-hors-ligne-how = Άλλαξε ένα έργο χωρίς σύνδεση: η αλλαγή στέλνεται μόλις συνδεθείς ξανά.
badge-sur-mesure = Κατά παραγγελία
badge-sur-mesure-how = Δημιούργησε μια δική σου κατηγορία.
badge-cle-de-secours = Εφεδρικό κλειδί
badge-cle-de-secours-how = Αποθήκευσε το κλειδί ανάκτησης: με αυτό παίρνεις πίσω τα έργα σου αν ξεχάσεις τον κωδικό.
badge-code-verifie = Επαληθευμένος κωδικός
badge-code-verifie-how = Επιβεβαίωσε τον κωδικό ασφαλείας ενός φίλου μετά από αλλαγή κλειδιού.
badge-cle-changee = Νέο κλειδί
badge-cle-changee-how = Άλλαξε το πρώτο κλειδί ενός έργου.
badge-a-plusieurs = Με παρέα
badge-a-plusieurs-how = Κάποιος μπαίνει σε ένα από τα έργα σου με δικό του λογαριασμό.
badge-premier-ami = Πρώτη φιλία
badge-premier-ami-how = Πρόσθεσε κάποιον στους φίλους σου.
badge-coordonnees-partagees = Κοινά στοιχεία
badge-coordonnees-partagees-how = Μοιράσου έναν τρόπο πληρωμής με τους φίλους σου.
badge-premier-budget = Πρώτος προϋπολογισμός
badge-premier-budget-how = Όρισε προϋπολογισμό στο «Τα έξοδά μου».
badge-budget-tenu = Τηρήθηκε ο προϋπολογισμός
badge-budget-tenu-how = Μείνε κάτω από όλους τους προϋπολογισμούς σου για έναν ολόκληρο μήνα στο «Τα έξοδά μου».
badges-shown = Εμφανιζόμενο σήμα
badges-shown-none = Κανένα
badges-shown-hint = Ορατό στα άλλα μέλη των κοινών σου έργων. Κανένα από προεπιλογή.
badge-premiere-heure = Από την αρχή
badge-premiere-heure-how = Ο λογαριασμός δημιουργήθηκε πριν από την 1η Ιανουαρίου 2027.
badge-anniversaire = Επέτειος
badge-anniversaire-how = Χρόνια στο Counted: { $years }
badge-shown-note = Δεν λέει τίποτα για την αξιοπιστία κάποιου και δεν δίνει κανένα δικαίωμα στο έργο.
members-title = Μέλη
members-hint = Πάτησε ένα σήμα για λεπτομέρειες.
members-add = Προσθήκη
members-share-link = Κοινοποίηση συνδέσμου
members-add-confirm = Προσθήκη { $count }
members-added = { $count ->
    [one] Μέλος προστέθηκε
   *[other] { $count } μέλη προστέθηκαν
}
members-add-friend = Φίλος

# First project (docs/plans/onboarding-ux.md)
onboarding-question = Από πού να ξεκινήσεις;
onboarding-share = Μοιράσου με φίλους
onboarding-track = Παρακολουθώ τα έξοδά μου
personal-signedout-title = Τα έξοδά σου, μόνο για σένα
personal-signedout-line = Σε δωρεάν, κρυπτογραφημένο λογαριασμό.
personal-signedout-login = Έχω ήδη λογαριασμό
me-sign-in-title = Συνδέσου ξανά
me-sign-in-line = Για να ανοίξεις τα έξοδά σου σε αυτή τη συσκευή.
me-restart = Ξεκίνα από την αρχή
add-project-currency-fixed = Ορίζεται κατά τη δημιουργία.
add-project-next = Επόμενο
add-project-people-title = Συμμετέχοντες
add-project-me-placeholder = Το μικρό σου όνομα
participants-with = Με
participants-guest-name = Μικρό όνομα
participants-from-friends = Από τους φίλους μου
project-invite-title = Προσκάλεσε τους συμμετέχοντες

santa-title-tag = Δωρεάν κλήρωση για Μυστικό Άγιο Βασίλη, χωρίς email · Counted
santa-meta-description = Οργάνωσε τον Μυστικό Άγιο Βασίλη σε 2 λεπτά: δωρεάν κλήρωση χωρίς λογαριασμό και email, ζευγάρια προς αποφυγή και ένας σύνδεσμος ανά άτομο.
santa-h1 = Οργάνωση Μυστικού Άγιου Βασίλη
santa-subtitle = Δωρεάν κλήρωση ονομάτων, σε 2 λεπτά.
santa-chip-no-email = Χωρίς email
santa-chip-no-account = Χωρίς λογαριασμό
santa-chip-nothing-stored = Τίποτα δεν αποθηκεύεται
santa-app-link = Η εφαρμογή
santa-step-event = 1 · Η εκδήλωση
santa-step-people = 2 · Οι συμμετέχοντες
santa-step-draw = 3 · Η κλήρωση
santa-event-name = Όνομα
santa-event-name-placeholder = Οικογενειακά Χριστούγεννα
santa-event-date = Ημερομηνία
santa-event-budget = Προϋπολογισμός
santa-event-budget-placeholder = 30 €
santa-rules = Οδηγίες για όλους
santa-optional = (προαιρετικό)
santa-rule-main = Χειροποίητο
santa-rule-occasion = Και μεταχειρισμένο, μια χαρά
santa-rule-devine = Μάντεψε ποιος έδωσε τι
santa-rule-emballage = Επαναχρησιμοποιήσιμο περιτύλιγμα
santa-rule-mot = Πρόσθεσε ένα σημείωμα
santa-rule-other = Κάτι άλλο; (π.χ. θέμα: ρετρό)
santa-next = Επόμενο
santa-back = Πίσω
santa-local-note = Τίποτα δεν φεύγει από τον browser σου: η κλήρωση γίνεται στη συσκευή σου.
santa-organiser-in = Συμμετέχω κι εγώ
santa-organiser-name = Το όνομά σου
santa-me = (εγώ)
santa-add-person = Πρόσθεσε ένα όνομα
santa-add = Προσθήκη
santa-remove = Αφαίρεση { $name }
santa-pairs = Ζευγάρια προς αποφυγή
santa-pairs-hint = Αυτά τα δύο άτομα δεν θα τραβήξουν το ένα το άλλο.
santa-pair = { $a } και { $b }
santa-pair-add = Προσθήκη
santa-pair-remove = Αφαίρεση ζευγαριού
santa-min-people = Τουλάχιστον { $count } άτομα.
santa-problem-event = Δώσε ένα όνομα στην εκδήλωση.
santa-problem-name = Λείπει ένα όνομα.
santa-problem-few = Χρειάζονται τουλάχιστον 4 άτομα.
santa-problem-many = Έως 50 άτομα.
santa-problem-same = Δύο άτομα έχουν το ίδιο όνομα.
santa-problem-no-draw = Η κλήρωση δεν είναι δυνατή: αφαίρεσε ένα ζευγάρι προς αποφυγή.
santa-kind = Τι είδους κλήρωση;
santa-kind-secret = Μυστική
santa-kind-revealed = Όλα φανερά
santa-per-person = Ο καθένας κάνει δώρο σε
santa-one-person = 1 άτομο
santa-two-people = 2 άτομα
santa-summary = { $count } άτομα
santa-draw = Κλήρωση
santa-drawn = Η κλήρωση έγινε
santa-drawn-text = Η κλήρωση ολοκληρώθηκε, τώρα μπορείς να στείλεις σε κάθε άτομο τον σύνδεσμό του.
santa-see-mine = Δες το δικό μου
santa-share = Κοινοποίηση
santa-copy = Αντιγραφή συνδέσμου για { $name }
santa-sent = Στάλθηκε
santa-copied = Ο σύνδεσμος αντιγράφηκε.
santa-links-note = Οι σύνδεσμοι μένουν σε αυτόν τον browser. Γύρνα σε αυτή τη σελίδα για να τους ξαναστείλεις.
santa-redraw = Επανάληψη κλήρωσης
santa-redraw-warning = Οι σύνδεσμοι που έχουν ήδη σταλεί θα δείχνουν την παλιά κλήρωση. Πάτα ξανά για επιβεβαίωση.
santa-new = Νέα κλήρωση
santa-share-message = { $name }, να ο σύνδεσμός σου για τον Μυστικό Άγιο Βασίλη «{ $event }». Αν δεν ανοίγει, άνοιξέ τον στον browser σου.
santa-you-give = { $name }, κάνεις δώρο σε
santa-and = { $a } και { $b }
santa-keep-secret = Κράτα το μυστικό! Ο σύνδεσμος είναι δικός σου, μην τον προωθήσεις.
santa-all-pairs = Ποιος κάνει δώρο σε ποιον
santa-cta-title = Μοιράζεστε τον λογαριασμό του δείπνου;
santa-cta-text = Το Counted κρατάει τους λογαριασμούς.
santa-cta = Ανακάλυψε
santa-organise-mine = Οργάνωσε τη δική σου κλήρωση
santa-bad-link = Ο σύνδεσμος είναι ελλιπής. Ζήτα τον ξανά από τον διοργανωτή.
santa-how = Πώς λειτουργεί
santa-how-1-title = Πρόσθεσε τα ονόματα
santa-how-1 = Και τα ζευγάρια προς αποφυγή, αν χρειάζεται. Τουλάχιστον 4 άτομα.
santa-how-2-title = Κάνε την κλήρωση
santa-how-2 = Μυστική ή όλα φανερά. Ο καθένας κάνει δώρο σε 1 ή 2 άτομα.
santa-how-3-title = Στείλε τους συνδέσμους
santa-how-3 = Με WhatsApp, SMS ή ό,τι θέλεις. Ο καθένας βλέπει μόνο τον δικό του.
santa-faq = Ερωτήσεις
santa-faq-email-q = Χρειάζομαι διεύθυνση email;
santa-faq-email-a = Όχι. Στέλνεις μόνος σου τους συνδέσμους, με την εφαρμογή μηνυμάτων που προτιμάς.
santa-faq-organiser-q = Μπορεί να συμμετέχει ο διοργανωτής;
santa-faq-organiser-a = Ναι. Η οθόνη του του δείχνει μόνο το δικό του αποτέλεσμα.
santa-faq-seen-q = Τι βλέπετε από την κλήρωσή μας;
santa-faq-seen-a = Τίποτα. Η κλήρωση γίνεται στον browser σου και κάθε αποτέλεσμα ταξιδεύει μέσα στον σύνδεσμο, που ο διακομιστής μας δεν λαμβάνει ποτέ.
santa-faq-lost-q = Κι αν χάσω τους συνδέσμους;
santa-faq-lost-a = Μένουν 30 ημέρες στον browser που έκανε την κλήρωση. Αλλιώς, κάνε νέα κλήρωση.
santa-pair-start = Ζευγάρι προς αποφυγή
santa-you = (εσύ)
santa-intro = Η κλήρωση για την ανταλλαγή δώρων σου, σε 2 λεπτά. Ο καθένας παίρνει τον δικό του σύνδεσμο και μαθαίνει σε ποιον κάνει δώρο.
santa-tick-free = Δωρεάν, χωρίς λογαριασμό, χωρίς διεύθυνση email
santa-tick-pairs = Ζευγάρια προς αποφυγή: ένα ζευγάρι δεν τραβάει ποτέ ο ένας τον άλλον
santa-tick-private = Η κλήρωση γίνεται στον browser σου: δεν βλέπουμε τίποτα
santa-banner-title = Μοιράζεστε το χριστουγεννιάτικο τραπέζι;
santa-banner-text = Το Counted μοιράζει τους λογαριασμούς μεταξύ φίλων. Κρυπτογραφημένο, δωρεάν.
santa-banner-cta = Γνώρισε το Counted
santa-nav-features = Λειτουργίες
santa-nav-guides = Οδηγοί
santa-nav-help = Βοήθεια
santa-open-app = Άνοιγμα εφαρμογής
santa-copied-mark = Αντιγράφηκε
santa-copy-short = Αντιγραφή
widget-pick = Επίλεξε έργο
widget-pick-action = Επιλογή
widget-gone = Το έργο δεν είναι διαθέσιμο
widget-new-month = Νέος μήνας
widget-open = Άνοιγμα
widget-sheet-title = Widget
widget-hide-amounts = Απόκρυψη ποσών
widget-amounts-hidden = Ποσά κρυμμένα
widget-you = Εσύ
widget-pays-next = πληρώνει
widget-more =
    { $count ->
        [one] +{ $count } ακόμη
       *[other] +{ $count } ακόμη
    }
widget-owes-you = { $name } σου χρωστάει
widget-you-owe = Χρωστάς: { $name }
widget-list-empty = Δεν υπάρχουν έργα
widget-label-balance = Υπόλοιπο έργου
widget-label-list = Τα έργα μου
app-fault-title = Το Counted σταμάτησε να αποκρίνεται
app-fault-reload = Επαναφόρτωση
boot-old-title = Αυτό το πρόγραμμα περιήγησης είναι πολύ παλιό για το Counted
boot-old-continue = Συνέχεια ούτως ή άλλως
engine-old-title = Ενημέρωσε το Android System WebView για να χρησιμοποιήσεις το Counted
error-certificate = Δεν είναι δυνατή η ασφαλής σύνδεση. Έλεγξε την ημερομηνία και την ώρα του τηλεφώνου ή δοκίμασε άλλο δίκτυο.
undo = Αναίρεση
category-group-with = Ομαδοποίηση με…
category-group-title = Ομαδοποίηση «{ $name }»
category-group-confirm = Ομαδοποίηση
category-group-joined = Το «{ $name }» μετράει μαζί με το «{ $parent }»
category-group-count =
    { $count ->
        [one] { $count } κατηγορία
       *[other] { $count } κατηγορίες
    }
category-group-head = κύρια
category-group-about = Σχετικά με την ομαδοποίηση
category-group-about-body = Οι κατηγορίες ομαδοποιούνται μόνο στα στατιστικά. Τα έργα κρατούν τα ονόματά τους.
category-group-separate = Διαχωρισμός
category-group-separate-name = Διαχωρισμός «{ $name }»
category-group-separate-all = Διαχωρισμός όλων
category-group-separated = Το «{ $name }» διαχωρίστηκε
category-group-separated-all =
    { $count ->
        [one] { $count } κατηγορία διαχωρίστηκε
       *[other] { $count } κατηγορίες διαχωρίστηκαν
    }
category-group-counted = μετράει μαζί με «{ $name }»
category-group-counted-title = Στα Όλα τα έργα, μετράει μαζί με
category-group-only-you = Το βλέπεις μόνο εσύ
charts-own-projects =
    { $count ->
        [one] { $count } έργο
       *[other] { $count } έργα
    }
bulk-select = Επιλογή
bulk-selected =
    { $count ->
        [one] { $count } επιλεγμένη
       *[other] { $count } επιλεγμένες
    }
bulk-all = Όλες
bulk-none = Καμία
bulk-category-title = Κατηγορία · { $count }
bulk-category-done =
    { $count ->
        [one] { $count } δαπάνη · { $category }
       *[other] { $count } δαπάνες · { $category }
    }
