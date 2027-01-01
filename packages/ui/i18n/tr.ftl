# Türkçe. Yalnızca İngilizce ve Fransızca olan ve her ileti için ayrı ayrı en.ftl'ye dönen yasal
# metinler (legal-, terms-, privacy-) dışında eksiksizdir.

### Common

loading = Yükleniyor…
cancel = İptal
discard-title = Değişiklikler silinsin mi?
discard-message = Girdiklerin kaybolacak.
discard = Sil
confirm = Onayla
retry = Tekrar dene
delete = Sil
back = Geri
language = Dil
theme = Tema
theme-light = Açık
theme-dark = Koyu
theme-system = Sistem
theme-hint-device = Yalnızca bu cihazda kaydedilir.
theme-hint-system = Bu cihazın görünümünü izler.

### Navigation

nav-main = Ana gezinme
nav-projects = Projeler
nav-charts = İstatistikler
nav-settings = Ayarlar
nav-personal = Kişisel
nav-friends-requests = { $count ->
    [one] { $count } istek
   *[other] { $count } istek
}
nav-friends-codes = { $count ->
    [one] { $count } kontrol edilecek kod
   *[other] { $count } kontrol edilecek kod
}
settings-waiting = tamamlanacak
dock-notice-title = Alt çubuk değişiyor
dock-notice-personal = Kişisel sekmesi
dock-notice-friends = Arkadaşlar sekmesi
dock-notice-charts = Projeler sayfasının ve her projenin üstünde
dock-notice-settings = Projeler sayfasının sağ üstünde

### Connectivity

offline-banner = Çevrimdışı
offline-pending =
    { $count ->
        [one] { $count } bekliyor
       *[other] { $count } bekliyor
    }

sync-conflict-edit = Çakışma: “{ $name }” düzenlenemedi (öğe silinmiş). Atlandı.
sync-conflict-other = Çakışma: “{ $name }” üzerindeki işlem başarısız oldu (öğe silinmiş). Atlandı.
sync-error = Eşitleme hatası: { $reason }
sync-held = “{ $name }” üzerindeki değişiklik gönderilemedi. Bu cihazda kalıyor.
sync-held-unnamed = Bir değişiklik gönderilemedi. Bu cihazda kalıyor.
sync-storage-full = Bu cihazın depolama alanı dolu: eşitleme durdu. Değişikliklerin burada kalır ve daha sonra gönderilir.
queue-not-saved = Bu değişiklik bu cihaza kaydedilemedi. Hiçbir şey değişmedi.
unsent-title = Gönderilmemiş değişiklikler
unsent-row-hint = Bu değişiklikler şu an bu cihazdan gönderilemiyor. Gönderilebilecekleri zamana ya da sen silene kadar burada kalırlar.
unsent-body = Silmek için bir değişikliğe dokun.
unsent-body-choice = Görmek ya da silmek için bir değişikliğe dokun.
unsent-unnamed = Adsız değişiklik
unsent-discard-title = Bu değişiklik silinsin mi?
unsent-discard-message = Bu cihazdan silinecek ve hiç gönderilmeyecek.
unsent-discard-failed = Bu değişiklik silinemedi: bu cihazın depolama alanı dolu.
choice-toast = “{ $name }” üzerindeki değişikliğin gönderilemedi: senin seçimini bekliyor.
choice-toast-unnamed = Bir değişiklik gönderilemedi: senin seçimini bekliyor.
choice-badge = Seçim gerekli
choice-unsent-waiting = Seçimini bekliyor
choice-unsent-discard-only = Yalnızca silinebilir
choice-kind-edit = Harcama değişikliği
choice-kind-delete = Harcama silme
choice-kind-add = Yeni harcama
choice-kind-project = Proje değişikliği
choice-conflict-title = Neyi tutmak istiyorsun?
choice-conflict-body = Değişikliğin gönderilmeden önce aynı şey projede değiştirildi. Her bölüm için neyi tutacağını seç. O zamana kadar değişikliğin bu cihazda kalır.
choice-part-money = Tutar ve paylaşım
choice-part-project = Ad ve açıklama
choice-part-newer = Bu bölüm burada gösterilemiyor. Seçmek için uygulamayı güncelle.
choice-theirs = Şu an projede
choice-theirs-by = Değiştiren: { $name }
choice-mine = Senin değişikliğin
choice-keep-mine = Benimkini tut
choice-keep-theirs = Projedekini tut
choice-keep-theirs-hint = Bu bölümdeki değişikliğin silinecek.
choice-pick-each = Her bölüm için neyi tutacağını seç.
choice-apply = Seçimlerimi uygula
choice-discard-mine = Değişikliğimi sil
choice-changed-again = Bu harcama, seçiminden sonra projede yeniden değiştirildi. Yeniden seç.
choice-gone-title = Bu harcama silindi
choice-gone-body = Değişikliğin gönderilmeden önce silindi ve silinmiş olarak kalacak. Hâlâ ihtiyacın varsa girdiklerini kopyala ya da yeni bir harcama ekle.
choice-gone-new-title = Bu harcama eklenemedi
choice-gone-new-body = Proje silindi ya da artık projenin parçası değilsin. Harcamaya hâlâ ihtiyacın varsa girdiklerini kopyala.
choice-gone-project-title = Bu proje silindi
choice-gone-project-body = Değişikliğin gönderilmeden önce silindi ve silinmiş olarak kalacak. İşte bu cihazın gördüğü haliyle proje, senin değişikliğinle.
choice-entered = Girdiklerin
choice-copy-all = Tümünü kopyala
choice-copy-value = Bu değeri kopyala
choice-discard = Bu değişikliği sil
choice-remove-title = Bu harcama değiştirildi
choice-remove-body = Silme isteğin gönderilmeden önce projede değiştirildi. İşte harcamanın şu anki hali.
choice-remove-keep = Harcamayı tut
choice-remove-anyway = Yine de sil
choice-remove-confirm-title = Bu harcama silinsin mi?
choice-remove-confirm-body = Bu silme işlemi onayını bekliyor. İşte harcamanın şu anki hali.
choice-move-body = Taşıma isteğin gönderilmeden önce projede değiştirildi. Hiçbir şey taşınmadı. İşte harcamanın şu anki hali. Yine de taşırsan o değişiklik kaybolur.
choice-move-cancel = Taşımayı iptal et
choice-move-anyway = Yine de taşı
choice-moved-body = “{ $project }” projesine kopyalandı, sonra bu projeden çıkarılamadan burada değiştirildi. Şimdilik iki projede de duruyor. İşte bu projedekinin şu anki hali. Yine de taşırsan o değişiklik kaybolur.
choice-part-status = Durum
choice-on-device = Bu cihazda
choice-on-device-body = Bu değişiklik onayını bekliyor. Her bölüm için neyi tutacağını seç. O zamana kadar değişikliğin bu cihazda kalır.
choice-unreadable-expense = Bu harcama şu an kontrol edilemiyor. Bağlandığında yeniden dene.
choice-unreadable-project = Bu proje şu an kontrol edilemiyor. Bağlandığında yeniden dene.
choice-nothing-left = Silinecek bir şey kalmamıştı: bu değişiklik zaten gönderilmiş ya da silinmişti.

### Errors

error-network = Sunucuya ulaşılamıyor. İnternet bağlantını kontrol et.
error-rate-limited = Sunucu şu anda meşgul. Birazdan tekrar dene.
error-generic = Bir şeyler ters gitti. Lütfen tekrar dene.

error-invalid-email = Bu e-posta adresi geçerli değil.
error-invalid-password = Bu şifre geçerli değil.
error-password-too-short = Şifren en az 12 karakter olmalı.
error-client-outdated = Uygulamanın bu sürümü güncel değil. Giriş yapmak için güncelle.
error-invalid-link = Bu bağlantı geçerli değil.
error-batch-too-large = Bir seferde çok fazla öğe.
error-payers-required = En az bir ödeyen seç.
error-debtors-required = Borçlu en az bir kişi seç.
error-duplicate-participant = Bir katılımcı aynı tarafta iki kez görünüyor.
error-participant-not-in-project = Bu katılımcı bu projenin parçası değil.
error-too-many-participants = Tek bir harcama için çok fazla katılımcı.
error-invalid-credentials = Yanlış e-posta veya şifre.
error-unauthenticated = Bunu yapmak için giriş yap.
error-email-not-verified = E-posta adresin henüz doğrulanmadı.
error-project-not-found = Bu proje artık yok.
error-expense-not-found = Bu harcama artık yok.
error-storage-full = Depolama alanı dolu: bu projenin anahtarı bu cihaza kaydedilemedi. Paylaşım bağlantısını sakla.
error-user-not-found = Bu katılımcı artık yok.
error-tricount-not-found = Tricount bulunamadı veya API'si hata döndürdü.
error-too-many-members = Bu proje üye sınırına ulaştı.
error-identity-taken = Başka bir hesap bu katılımcıyı zaten üstlendi.
error-claim-proof-invalid = Bu cihazda proje anahtarı yok, bu yüzden bir katılımcı üstlenemez. Paylaşım bağlantısını yeniden aç.
error-user-has-payments = Bu katılımcının projede harcamaları var ve kaldırılamaz.
error-resend-cooldown = Yeni bir e-posta istemeden önce 60 saniye bekle.
error-self-friend-request = Kendini arkadaş olarak ekleyemezsin.
error-not-a-friend = Yalnızca arkadaş listendekileri davet edebilirsin.
error-friend-has-no-key = Bu arkadaşın uygulamanın en son sürümünü henüz açmadı. Bir kez giriş yapmasını iste, sonra tekrar dene.
error-friend-request-not-found = Bu arkadaşlık isteği artık yok.
error-invitation-not-found = Bu davet artık yok.
error-too-many-friend-requests = Şimdilik çok fazla arkadaşlık isteği. Yarın tekrar dene.
error-too-many-invitations = Çok fazla bekleyen davet.
error-invalid-kdf-salt = Şifreleme ayarları geçerli değil. Uygulamayı güncelle ve tekrar dene.
error-mixed-project-batch = Bu katılımcıların hepsi aynı projede değil.
error-invalid-payload = Uygulamanın bu sürümü sunucunun kabul etmediği veri gönderdi. Güncelle ve tekrar dene.
error-invalid-public-key = Şifreleme anahtarın geçerli değil. Uygulamayı güncelle ve tekrar dene.
error-display-name-stale = Adın başka bir cihazda değiştirildi. Tekrar dene.
error-payment-methods-stale = Ödeme bilgilerin başka bir cihazda değiştirildi. Yeniden yükle ve tekrar dene.

### Auth

field-email = E-posta
field-email-placeholder = sen@ornek.com
field-password = Şifre
field-name = Ad
field-name-placeholder = Ayşe Yılmaz

login-title = Giriş yap
login-submit = Giriş yap
login-submitting = Giriş yapılıyor…
login-password-placeholder = Şifren
login-no-account = Henüz hesabın yok mu?
login-unverified = E-posta adresin henüz doğrulanmadı. Gelen kutunu kontrol et veya bağlantıyı yeniden gönder.
login-maybe-unverified = Yeni mi kaydoldun? Önce sana gönderdiğimiz bağlantıyla adresini doğrula ya da yeniden gönder.
login-resend = Doğrulama bağlantısını yeniden gönder
login-resending = Gönderiliyor…
login-resend-sent = E-posta gönderildi - gelen kutunu kontrol et.

register-submit = Hesap oluştur
register-submitting = Oluşturuluyor…
register-have-account = Zaten hesabın var mı?
register-password-placeholder = En az 12 karakter
register-password-warning = Şifreni bir yere not et: onu hiçbir zaman görmüyoruz ve sana geri veremeyiz.
register-check-email-title = E-postanı kontrol et
register-email-sent = E-posta gönderildi
register-email-sent-hint = Hesabını etkinleştirmek için gelen kutundaki bağlantıya tıkla.
register-not-received-prefix = Gelmedi mi? Spam klasörünü kontrol et veya
register-sign-in-link = giriş yap
register-not-received-suffix = ve bağlantıyı yeniden gönder.
register-terms-prefix = Hesap oluşturarak
register-terms-link = kullanım koşullarımızı
register-terms-and = ve
register-privacy-link = gizlilik politikamızı kabul etmiş olursun
register-invited-title = Seni bir paylaşım isteği bekliyor
register-invited-body = Daveti alan adresle hesabını oluştur: istek orada görünecek.
register-email-from-link = Bağlantıdan dolduruldu: bunun senin adresin olduğunu kontrol et.
register-perks-title = Bir hesapla
register-perk-friends = Arkadaşların seni adresinle ekler
register-perk-payment = Ödeme bilgilerini tek dokunuşla paylaş
register-continue-without = Hesap olmadan devam et
register-continue-without-hint = İstek 30 gün bekler: istediğin zaman bu adresle bir hesap oluştur.

settings-title = Ayarlar
settings-preferences = Tercihler
settings-preferences-local = Bu cihazda saklanır.
settings-preferences-synced = Hesabınla eşitlenir, şifrelenir.
settings-anonymous-title = Giriş yapmadın
settings-upsell-title = Projelerin, her cihazda
settings-upsell-free = Ücretsiz

account-logout = Çıkış yap
account-logging-out = Çıkış yapılıyor…
account-delete-title = Hesabımı sil
account-delete-confirm-title = Hesabı sil
account-delete-confirm-message = Hesabın, oturumların ve proje listen kalıcı olarak silinecek. Şifren olmadan paylaşılan bir projenin şifreli verileri senin için okunamaz hale gelir - bu geri alınamaz.
erase-device-title = Bu cihaz temizlensin mi?
erase-device-body = Bu cihazdaki projeler, anahtarları ve önbellek silinecek, ardından oturum kapatılacak. Projelerin hesabında kalır: geri almak için yeniden giriş yap.
erase-device-checking = Projelerinin hesabında olup olmadığı kontrol ediliyor…
erase-device-pending = Gönderilmeyi bekleyen değişiklikler: { $count }. Yeniden internete bağlan, sonra tekrar dene.
erase-device-pending-unsent = Gönderilemeyen değişiklikler: { $count }. Onları "Gönderilmemiş değişiklikler" altında sil, sonra tekrar dene.
erase-device-unreachable = Projelerinin hesabında olup olmadığı kontrol edilemedi. Bağlantını kontrol et, sonra tekrar dene.
erase-device-at-risk = Bu projeler hesabında değil ve kaybolacak. Bunları saklamak için iptal et ve önce bağlantılarını kopyala:
erase-device-unconfirmed = Bu cihazda oluşturulan bir proje sunucu tarafından onaylanmadı. Varsa anahtarı yalnızca bu cihazda ve temizlersen sonsuza dek kaybolur.
erase-device-unconfirmed-other-account = Başka bir hesapla oluşturuldu: saklamak için önce o hesapla giriş yap.
erase-device-unfinished = Güvenceye alma bitmedi: temizlendikten sonra bu cihaz artık bunu tamamlayamaz.
erase-device-confirm = Temizle ve çıkış yap
erase-device-confirm-anyway = Yine de temizle
erase-device-erasing = Temizleniyor…

settings-payment-methods = Ödeme bilgileri
payment-method-kind = Yöntem
payment-method-kind-other = Diğer
payment-method-label = Ad
payment-method-label-placeholder = Ana hesap
payment-method-value = Bilgiler
payment-method-value-placeholder = IBAN, telefon numarası, kullanıcı adı…
payment-method-add = Ekle
payment-method-deleted = Ödeme yöntemi silindi.
payment-method-value-required = Her ödeme yönteminin bilgilerini doldur veya yöntemi kaldır.
payment-method-label-required = Özel yöntemine bir ad ver.
payment-method-too-long = Bu çok uzun - kısalt.
payment-method-invalid-characters = Satır sonlarını veya görünmez karakterleri kaldır.
payment-method-limit = En fazla { $max } ödeme yöntemi kaydedebilirsin.
payment-methods-saved = Ödeme bilgileri kaydedildi.
payment-methods-offline = Ödeme bilgilerini kaydetmek için çevrimiçi olmalısın.
payment-methods-stale = Ödeme bilgilerin başka bir cihazda değiştirildi. Yeniden yüklendi - lütfen tekrar dene.
payment-methods-key-missing = Ödeme bilgilerini yönetmek için yeniden giriş yap.
payment-method-copy = { $name } kopyala
payment-method-copied = Kopyalandı.
payment-method-copy-failed = Kopyalanamadı - metni seç ve elle kopyala.

verify-email-checking = E-posta adresin doğrulanıyor…
verify-email-welcome = E-posta doğrulandı - Counted'a hoş geldin!
verify-email-request-waiting = E-posta doğrulandı. Seni bir paylaşım isteği bekliyor.
verify-email-back-to-login = Girişe dön
verify-email-intro = Bu adresin sana ait olduğunu onaylamak için şifreni gir.
verify-email-submit = Adresimi doğrula
verify-email-link-damaged = Bu bağlantı eksik görünüyor. E-postadan yeniden aç veya tamamını tarayıcına kopyala.
verify-email-link-dead = Bu bağlantı artık çalışmıyor. Süresi dolmuş olabilir (bağlantılar 24 saat geçerlidir) ya da yerini daha yeni bir kayıt almış olabilir. En son e-postayı aç veya aşağıdan yeni bir bağlantı al.
verify-email-new-link = Yeni bağlantı al

### Project status

project-archive = Arşivle
project-sheet-invite = Davet et
project-sheet-recurring = Tekrarlanan
project-sheet-edit = Projeyi düzenle
project-sheet-close = Projeyi kapat
project-sheet-archive = Projeyi arşivle
project-sheet-reopen = Projeyi yeniden aç
project-sheet-unarchive = Projeyi arşivden çıkar
project-sheet-leave = Projeden ayrıl

### Dates

date-long = { $day } { $month } { $year }

month-1 = Ocak
month-2 = Şubat
month-3 = Mart
month-4 = Nisan
month-5 = Mayıs
month-6 = Haziran
month-7 = Temmuz
month-8 = Ağustos
month-9 = Eylül
month-10 = Ekim
month-11 = Kasım
month-12 = Aralık

month-short-1 = Oca
month-short-2 = Şub
month-short-3 = Mar
month-short-4 = Nis
month-short-5 = May
month-short-6 = Haz
month-short-7 = Tem
month-short-8 = Ağu
month-short-9 = Eyl
month-short-10 = Eki
month-short-11 = Kas
month-short-12 = Ara

### Actions

add = Ekle
create = Oluştur
creating = Oluşturuluyor…
edit = Düzenle
duplicate = Çoğalt
leave = Ayrıl
close = Kapat
paste = Yapıştır
join = Katıl
import = İçe aktar
importing = İçe aktarılıyor…
field-description = Açıklama
field-date = Tarih
date-today = Bugün
date-yesterday = Dün
field-optional = İsteğe bağlı

### Projects

projects-filter-active = Etkin
projects-filter-all = Tümü
projects-count-label = Projeler
projects-empty = Proje yok
projects-offline-banner = Çevrimdışı veriler - yenilemek için yeniden bağlan.
demo-banner = Demo proje - salt okunur.
demo-start-own = Kendi projeni oluştur
demo-badge = Demo
demo-bar = Bu sekmeyi kapattığında değişikliklerin kaybolur.
demo-leave = Gerçekten başla
demo-preparing = Demo hazırlanıyor…
demo-failed = Demo hazırlanamadı.
demo-sign-in-blocked = Demoda oturum açma kapalıdır. Oturum açmak veya hesap oluşturmak için demodan çık; kendi projelerine dokunulmaz.
projects-no-local-data = Yerel veri yok
projects-no-local-data-hint = Projelerini ilk kez yüklemek için giriş yap.
projects-add = Proje ekle
projects-create = Proje oluştur
projects-personal-expense = Kişisel harcama
personal-expense-banner = Harcamalarım'a eklendi
personal-create-signup = Hesap oluştur
personal-default-name = Harcamalarım
personal-start-line = Cihazlarında şifrelenir.
personal-start-action = “Harcamalarım” oluştur
my-spending-prev-month = Önceki ay
my-spending-next-month = Sonraki ay
my-spending-spent = Harcadığın
my-spending-groups = Gruplar
my-spending-income = Gelir
my-spending-balance = Ay bakiyesi
my-spending-unconverted = Başka para birimindeki paylar, bir kur bilinene kadar dışarıda kalır.
my-spending-empty = Bu ay hiçbir şey yok
my-spending-empty-hint = + ile bir harcama ekle. Gruplardaki payların burada otomatik olarak görünür.
my-spending-share-of = { $amount } içinden
my-spending-uncounted = sayılmıyor
payer-you = sen
expense-received-by = alan:
counted-switch = Harcamalarım içinde say
counted-switch-on = Açık: payın Harcamalarım içine eklenir
counted-switch-off = Kapalı: payın Harcamalarım içinde görünmez
counted-groups = Sayılan gruplar
counted-groups-intro = Bu gruplardaki payın Harcamalarım içine ve bütçelere eklenir.
counted-groups-converted = { $from }, { $to } birimine çevrildi
counted-groups-encrypted = Bu seçim hesabınla şifrelenir ve cihazlarında seni izler.
counted-groups-empty = Bu cihazda henüz grup yok.
counted-save-failed = Bu seçim kaydedilemedi. Tekrar dene.
budget-left = { $amount } kaldı
budget-over = { $amount } aşıldı
budget-empty = Bütçe yok
budget-define = Bütçe belirle
budget-sheet-title = Bütçe
budget-average = Son 3 ay ort.: { $amount }
budget-month = Aylık bütçe
budget-per-day = günde yaklaşık { $amount }
budget-month-start = Ayın başlangıç günü
off-budget = Bütçe dışı
off-budget-undo = Bütçeye geri al
budget-rollover = Kalanı sonraki aya aktar
carry-spent = { $amount } sayıldı
month-day = { $day } { $month }
budget-upcoming = Yaklaşanlar
budget-by-category = Kategoriye göre
budget-ceilings =
    { $count ->
        [0] Üst sınır yok
        [one] { $count } üst sınır
       *[other] { $count } üst sınır
    }
my-spending-groups-read = { $read }/{ $total } grup dahil
budget-for = { $category } bütçesi
budget-alert = %80’de beni uyar
budget-alert-hint = Bu cihazda hesaplanır
budget-invalid = { $category } için geçersiz tutar.
budget-offline = Bütçeler yalnızca çevrimiçi kaydedilir. Yeniden bağlanıp tekrar dene.
budget-alert-near = { $category }: ay bütçesinin %{ $percent } kadarı
budget-alert-over = { $category }: ay bütçesi aşıldı
budget-total-near = Ay bütçesinin %{ $percent } kadarı
budget-total-over = Ay bütçesi aşıldı
my-spending-search-summary =
    { $count ->
        [one] { $count } sonuç
       *[other] { $count } sonuç
    } · { $total } · kişisel ve gruplar, tüm aylar
projects-join = Bir projeye katıl
projects-import-tricount = Tricount'tan içe aktar
project-actions = Proje işlemleri

status-ongoing = Devam ediyor
status-closed = Kapalı
status-archived = Arşivlendi

nav-help = Yardım
nav-privacy = Gizlilik politikası
nav-terms = Kullanım koşulları
nav-legal = Yasal bildirim

leave-project-title = Projeden ayrılınsın mı?
leave-project-message = Bu cihazdan erişimini kaybedeceksin. Hiç üye kalmazsa proje ve tüm harcamaları kalıcı olarak silinir.
leave-project-unsent = Gönderilmeyi bekleyen değişiklikler: { $count }. Projeden ayrılmak bunları bu cihazdan siler.

add-project-title = Yeni proje
add-project-name-label = Proje adı
add-project-name-placeholder = Seyahatim, Ev arkadaşları 2024…
add-project-participants = Katılımcılar
add-project-offline = Çevrimdışıyken proje oluşturamazsın. Yeniden bağlan ve tekrar dene.
add-project-name-required = Projenin bir adı olmalı.
add-project-recovered = Daha önce oluşturduğun “{ $name }” projesi az önce kurtarıldı. Başka bir proje oluşturmadan önce ona bir göz at.
project-still-confirming = Az önce oluşturduğun bir proje hâlâ onaylanıyor. İki dakika sonra yeniden dene.

join-link-label = Paylaşım bağlantısı
join-link-hint = Bağlantı, şifre çözme anahtarını taşır - tamamını kopyala.
join-invalid-link = Bu bağlantı geçerli değil. # sonrası dahil paylaşım bağlantısının tamamını yapıştır.
join-wrong-project = Bu bağlantı başka bir projeye ait.

import-tricount-link-label = Tricount bağlantısı veya anahtarı
import-tricount-key-required = Bir Tricount bağlantısı veya anahtarı gir.
import-tricount-unimportable = Hiçbir şey içe aktarılmadı: bu Tricount'ta Tricount hesabı olan üyeler ya da tutmayan tutarlar var (etkilenen kayıtlar: { $count }).
projects-import = Proje içe aktar
import-from-tricount = Tricount'tan
import-from-file = .json dosyasından
import-paste = Panodan yapıştır
import-privacy = Bu cihazda okunur. Her harcama gönderilmeden önce şifrelenir: sunucu onu okuyamaz.
import-no-file = Henüz dosyan yok mu?
import-copy-prompt = Yapay zekâ asistanı için istemi kopyala
import-guide = Biçim kılavuzu (İngilizce)
import-assistant-hint = İstemi sohbete yapıştır, ardından harcamalarını. Asistan her şeyi okur: istersen adların yerine baş harfleri yaz.
import-prompt-copied = İstem kopyalandı
import-check-title = İçe aktarmayı kontrol et
import-new-project = { $currency } · yeni proje
import-export-copy = { $currency } · Counted dışa aktarımının kopyası
import-participants = { $count ->
    [one] { $count } katılımcı
   *[other] { $count } katılımcı
}
import-balances = İçe aktarma sonrası bakiyeler · { $count ->
    [one] { $count } katılımcı
   *[other] { $count } katılımcı
}
import-see-all = Diğer { $count } kişiyi gör
import-count-expense = { $count ->
    [one] { $count } harcama
   *[other] { $count } harcama
}
import-count-transfer = { $count ->
    [one] { $count } transfer
   *[other] { $count } transfer
}
import-count-gain = { $count ->
    [one] { $count } gelir
   *[other] { $count } gelir
}
import-no-entries = Harcama yok
import-period = { $from } - { $to }
import-converted = Çevrilen para birimleri: { $currencies }
import-inferred-categories = { $count ->
    [one] { $count } harcama adına göre bir kategori alacak.
   *[other] { $count } harcama adlarına göre bir kategori alacak.
}
import-cents-adjusted = { $count ->
    [one] { $count } paylaşım bir sent düzeltildi.
   *[other] { $count } paylaşım bir sent düzeltildi.
}
import-legacy-negatives = { $count ->
    [one] { $count } kayıt, Counted'ın eski bir sürümünün yazdığı gibi negatif tutarını koruyor.
   *[other] { $count } kayıt, Counted'ın eski bir sürümünün yazdığı gibi negatif tutarlarını koruyor.
}
import-export-lost = Aktarılmayanlar: tekrarlanan harcamalar (zaten oluşturulanlar korunur), özel veya yeniden adlandırılmış kategoriler, emoji ve bütçeler, hangi katılımcıyı kimin üstlendiği, her harcamayı kimin eklediği. Sunucu kopyayı okuyamaz, yalnızca mevcut bir projeyi tekrarladığını tahmin edebilir.
import-removed-unknown = Bu dışa aktarım eski bir sürümden: kaldırılan katılımcılar katılımcı olarak geri gelir.
import-compare = Kendi hesaplarınla karşılaştır. Counted her harcamanın tuttuğunu kontrol eder, ama bir tutarın yanlış okunup okunmadığını bilemez.
import-clear-clipboard = İçe aktarmadan sonra panoyu temizle
import-clear-clipboard-hint = Yalnızca kopyalanan öğe temizlenir, klavye geçmişi değil.
import-clipboard-not-cleared = Pano temizlenemedi.
import-confirm = Projeyi içe aktar
import-confirm-empty = Projeyi oluştur
import-sending-title = İçe aktarılıyor
import-sent-count = Gönderilen kayıtlar: { $sent } / { $total }
import-sending-hint = Harcamalar gönderilmeden önce bu cihazda şifrelenir. Sonuna kadar Counted'ı açık tut.
import-failed-title = İçe aktarma başarısız oldu
import-failed-count = { $count ->
    [one] { $count } sorun.
   *[other] { $count } sorun.
} Hiçbir şey oluşturulmadı. Düzelt, sonra tekrar dene.
import-entry = Kayıt { $number }
import-entry-named = Kayıt { $number } “{ $name }”
import-field-line = { $field }: { $message }
import-more-problems = ve { $count } tane daha
import-copy-problems = Sorunları kopyala
import-copy-problems-hint = Dosyayı bir yapay zekâ asistanı yazdıysa, sorunları aynı sohbete yapıştır: nasıl düzelteceğini bilir. Aksi halde, onları dosyayı sana veren kişiye gönder.
import-problems-copied = Sorunlar kopyalandı
import-pick-again = Başka bir dosya seç
import-paste-again = Yeniden yapıştır
import-pick-file = Dosya seç
import-field-project = Proje
import-field-participants = Katılımcılar
import-field-name = Ad
import-field-date = Tarih
import-field-amount = Tutar
import-field-paid-by = Ödeyen
import-field-split = Kimin için
import-field-type = Tür
import-field-currency = Para birimi
import-field-rate = Kur
import-field-category = Kategori
import-field-description = Not
import-problem-unknown-field = bilinmeyen alan “{ $key }”
import-problem-unknown-field-unnamed = bir alan adı biçimin parçası değil
import-problem-missing-field = eksik alan “{ $key }”
import-problem-null-field = “{ $key }” null
import-problem-duplicate-key = “{ $key }” aynı nesnede iki kez yazılmış
import-problem-wrong-shape = bu değerin türü yanlış
import-problem-shape-paid-by = bir ad ya da adlar ve tutarlardan oluşan bir nesne olmalı
import-problem-shape-split = bir ad listesi, {"{"}"amounts": ...{"}"} veya {"{"}"parts": ...{"}"} olmalı
import-problem-not-a-participant = “{ $name }” bir katılımcı değil
import-problem-appears-twice = “{ $name }” iki kez geçiyor
import-problem-twins = “{ $first }” ve “{ $second }” birbirine karıştırılabilir
import-problem-hidden = görünmez bir karakter içeriyor ({ $char })
import-problem-too-many-marks = bir harfte çok fazla aksan işareti
import-problem-empty = boş
import-problem-too-long = { $max } karakterden uzun
import-problem-not-positive = pozitif bir sayı olmalı
import-problem-amount-out-of-range = tutar izin verilen aralığın dışında
import-problem-too-many-decimals = ikiden fazla ondalık basamak
import-problem-bad-date = “{ $value }” YYYY-AA-GG biçiminde yazılmalı
import-problem-date-out-of-range = { $value } izin verilen aralığın dışında
import-problem-sum-mismatch = toplam ({ $total }) tutarla ({ $expected }) eşleşmiyor
import-problem-bad-parts = paylar pozitif sayılar olmalı
import-problem-transfer-needs-split = bir transfer için “split” gerekli
import-problem-sends-and-receives = “{ $name }” bu transferi hem gönderiyor hem alıyor
import-problem-currency-needs-rate = “currency” için “rate” gerekli
import-problem-same-currency = “{ $code }” projenin para birimi
import-problem-unknown-currency = bilinmeyen para birimi “{ $code }”
import-problem-bad-rate = kur pozitif bir sayı olmalı
import-problem-converted-out-of-range = çevrilen tutar izin verilen aralığın dışında
import-problem-conversion-mismatch = tutar, kaynak tutarın kurla çarpımıyla eşleşmiyor
import-problem-unknown-category = bilinmeyen kategori “{ $id }”
import-problem-unknown-type = bilinmeyen tür “{ $value }”
import-problem-too-many-entries = çok fazla kayıt: { $count }, en fazla 5000
import-problem-too-many-people = { $count } kişi, en fazla 100
import-problem-no-people = katılımcı yok
import-problem-file-total = kayıtların toplamı 10.000.000.000.000'u aşıyor
import-problem-row-unreadable = dışa aktarımda okunamadı: projeyi açıldığı bir cihazdan yeniden dışa aktar
import-refused-too-large = Dosya veya kopyalanan metin 5 MB'tan büyük. İki projeye böl.
import-refused-not-text = Bu metin değil. .json dosyası olarak yeniden kaydet.
import-refused-no-code = Panoda içe aktarma kodu yok. Asistanın tüm yanıtını kopyala, sonra “Yeniden yapıştır”a dokun.
import-refused-prompt = Panoda asistanın yanıtı değil, istem var. İstemi asistanınla olan sohbete yapıştır, harcamalarını ekle, sonra asistanın tüm yanıtını kopyala ve “Yeniden yapıştır”a dokun.
import-refused-problem-list = Panoda sorun listesi var. Onu asistanın sohbetine yapıştır, sonra düzeltilmiş yanıtını kopyala.
import-refused-tricount = Panoda bir Tricount bağlantısı var. Bunun yerine “Tricount'tan” seçeneğini kullan.
import-refused-cut-off = Yanıt yarıda kesilmiş görünüyor. Asistandan metin yerine bir .json dosyası iste.
import-refused-malformed = Metin { $line }. satır, { $column }. sütunda hatalı. Genellikle eksik bir virgül veya tırnaktır. Dosyayı asistandan yeniden iste.
import-refused-too-complex = Metin { $line }. satır, { $column }. sütunda çok derin iç içe ya da çok uzun.
import-refused-not-counted = Bu bir Counted içe aktarma dosyası değil.
import-refused-newer-version = Bu dosya daha yeni bir sürümden: Counted'ı güncelle.
import-refused-unreadable = Dosya okunamadı. .json dosyası olarak yeniden kaydet.
import-clipboard-empty = Panoda metin yok. Yanıtı yeniden kopyala. Bir şifre yöneticisinden kopyalanan şifre asla okunmaz.
import-clipboard-denied = Counted panoyu okuyamadı. Sorulduğunda yapıştırmaya izin ver ya da bir dosya seç.
import-clipboard-denied-ios = Counted panoyu okuyamadı. Ayarlar > Counted > Diğer Uygulamalardan Yapıştır bölümünden izin ver ya da bir dosya seç.
import-clipboard-blocked-web = Counted panoyu okuyamadı. Bu sitenin ayarlarında panoya izin ver ya da bir dosya seç.
import-unfinished = İçe aktarma bitmedi. Bitene kadar bakiyeler eksik olacak.
import-resume = Devam et
import-resume-wrong-file = Bu, içe aktarmanın başladığı dosya değil. Aynı dosyayı yeniden seç ya da aynı metni kopyala.
import-resume-tricount-changed = Bu Tricount, içe aktarma başladığından beri değişti. Projeden ayrıl ve yeniden içe aktar.
import-elsewhere = Başka bir cihazda içe aktarma sürüyor. Bitene kadar bakiyeler eksik olacak. Projeyi daha sonra yeniden aç.
import-finish-anyway = Yine de bitir
import-finish-anyway-warning = Bazı kayıtlar eksik olabilir. Proje, içe aktarılanların bakiyelerini gösterecek.

### Expenses

save = Kaydet
saving = Kaydediliyor…
adding = Ekleniyor…
link-copied = Bağlantı kopyalandı
missing-encryption-key = Şifreleme anahtarı eksik.
missing-encryption-key-title = Şifreleme anahtarı eksik
missing-encryption-key-hint = Kullandığın bağlantı, bu projenin şifresini çözmek için gereken anahtarı taşımıyor. Projeyi oluşturan kişinin paylaştığı tam bağlantıyı kullan.
project-locked-hint = Bu cihazda bu projenin anahtarı yok. Kilidini açmak için paylaşım bağlantısını aç.
expenses-unreadable = Bazı kayıtlar bu cihazda okunamıyor ve toplamlara dahil edilmedi. Görmek için uygulamayı güncelle.
project-unlock = Kilidi aç
project-no-local-data-hint = Bu projenin verilerini ilk kez yüklemek için giriş yap.
project-gone-title = Bu proje artık yok
project-gone-hint = Son üyesi ayrıldığında silindi. Paylaşım bağlantısı, yeniden açsan bile artık çalışmıyor.

expense-add = Harcama ekle
transfer-add = Transfer ekle
expense-edit-title = Harcamayı düzenle
expense-category = Kategori
expense-category-auto = Otomatik · { $emoji }
emoji-picker-label = Emoji
emoji-none = Emoji yok
expense-currency = Tutarın para birimi
amount-op-add = Artı
amount-op-subtract = Eksi
amount-op-multiply = Çarp
amount-op-divide = Böl
amount-op-equals = Eşittir
amount-op-done = Tamam
expense-rate = Döviz kuru (isteğe bağlı)
expense-rate-hint = { $month } için Avrupa Komisyonu (InforEuro) kurunu kullanmak üzere boş bırak: 1 { $from } = { $rate } { $to }.
expense-rate-invalid = 0'dan büyük bir döviz kuru gir.
expense-rate-unavailable = Otomatik kur yok - elle gir.
expense-delete-title = Harcamayı sil
expense-delete-message = “{ $name }” kalıcı olarak silinecek. Bu geri alınamaz.
expense-inconsistent-amounts = Tutarlar tutmuyor
expenses-empty = Harcama yok
expenses-show-more = Daha fazla göster ({ $count } kaldı)

expense-type-expense = Harcama
expense-type-transfer = Transfer
expense-type-gain = Gelir
expense-type-group = Tür
expense-paid-by = ödeyen:
expense-sent-by = gönderen:

expense-name-required = Bir ad gerekli.
expense-amount-not-positive = Tutar 0'dan büyük olmalı.
expense-amount-unclear = Tutar anlaşılmadı. Kırmızı olanı kontrol et.
expense-no-payer = En az bir ödeyen seç.
expense-no-debtor = Borçlu en az bir kişi seç.
expense-invalid-date = Bu tarih geçerli değil.
expense-payers-mismatch = Ödeyenlerin toplamı { $sum }, bu harcama tutarıyla ({ $total }) uyuşmuyor.
expense-debtors-mismatch = Borçluların toplamı { $sum }, bu harcama tutarıyla ({ $total }) uyuşmuyor.

participants-none = Hiç kimse
participants-everyone = Herkes ({ $count })
participants-some = { $count } / { $total }
participants-select-all = Tümünü seç
participants-by-shares = Paylara göre
split-amounts = Tutarlar
participants-remaining = { $amount } kaldı
participants-over-by = { $amount } fazla
participants-who-paid = Kim ödedi?
participants-who-received = Kim aldı?
participants-who-transfers = Kim gönderiyor?
participants-who-receives = Kim alıyor?
participants-for-whom = Kimin için?

stats-total-expenses = Toplam harcama
stats-my-expenses = Harcamalarım

tab-expenses = Harcamalar
tab-balance = Bakiye
tab-reimbursements = Hesaplaşma
balance-gets-back = Geri alacak
balance-owes = Borçlu
balance-settled = Ödeşildi
reimbursements-empty-title = Hesaplar kapandı!
reimbursements-empty-hint = Hesaplar denk olmadığında hesaplaşma önerileri burada görünür
reimbursement-owes = { $debtor }, { $creditor } kişisine borçlu
reimbursement-record = Hesaplaş
settlement-recorded = Hesaplaşma kaydedildi.
reimbursement-pay-with = Öde
reimbursement-pay-shared-by-title = { $name } tarafından paylaşıldı
reimbursement-pay-check-recipient = Göndermeden önce uygulamanın gösterdiği alıcı adını kontrol et.
reimbursement-pay-title = { $name } kişisine öde
reimbursements-mine-title = Borcun
reimbursements-others-title = Diğer geri ödemeler
copy = Kopyala

user-selection-title = Hangi katılımcısın?
user-selection-hint = Listeden adını seç.
user-selection-required = Lütfen bir katılımcı seç.
identity-claimed = Bir hesaba bağlı
identity-claimed-by = { $name } hesabı
identity-taken-repick = Başka bir hesap kullandığın katılımcıyı üstlendi. Lütfen başka birini seç.
participant-gone-repick = Kullandığın katılımcı bu projeden kaldırıldı. Lütfen başka birini seç.

edit-project-title = Projeyi düzenle
edit-project-new-badge = yeni
edit-project-deferred-new-members = yeni üye ekleme
edit-project-deferred-removals = üye kaldırma
edit-project-offline-deferred = Çevrimdışı: { $items } yeniden bağlandığında uygulanacak.

export-failed = Dışa aktarma başarısız: { $reason }

history-expense-added = Harcama eklendi: { $name }
history-expense-edited = Harcama düzenlendi: { $name }
history-expense-deleted = Harcama silindi: { $name }
move-expense = Bir projeye taşı
move-expense-title = Şuraya taşı…
move-current = Mevcut
move-converted = { $currency }, ayın kuruyla çevrildi
move-note-personal = Bir sonraki adımda kimin ödediğini ve kimin için olduğunu seçeceksin. Harcama Harcamalarım’dan çıkacak.
move-note-group = Harcama tüm üyeler için { $project } projesinden çıkacak ve grubun bakiyesi yeniden hesaplanacak. Bir sonraki adımda kimin ödediğini ve kimin için olduğunu seçeceksin.
move-banner = { $from } → { $to }
move-submit = Taşı
move-done = Harcama { $project } projesine taşındı
history-expense-moved = Harcama başka bir projeye taşındı: { $name }
personal-badge = Kişisel
move-members =
    { $count ->
        [one] { $count } üye
       *[other] { $count } üye
    }
history-project-edited = Proje düzenlendi: { $name }
history-name-changed = Ad: “{ $from }” → “{ $to }”
history-description-added = Açıklama eklendi: “{ $value }”
history-description-removed = Açıklama kaldırıldı: “{ $value }”
history-description-changed = Açıklama: “{ $from }” → “{ $to }”

### Sweep

field-amount = Tutar
expense-name-placeholder = Restoran, market…
name-suggestions = Öneriler
expense-actions = Harcama işlemleri
expense-your-share = Senin payın
expense-your-share-value = Senin payın: { $amount } { $currency }
expense-share-percent = %{ $percent }
expense-added-by = { $name } tarafından { $date } tarihinde eklendi
expense-inconsistent-detail = Tutarlar tutmuyor: { $total } tutarındaki harcama için { $paid } ödendi, { $owed } borçlanıldı. Düzeltmek için harcamayı düzenle.
missing-access-key = Erişim anahtarı eksik. Bu projeyi paylaşım bağlantısından aç.
filter-all = Tümü
filter-my-payments = Ödemelerim
filter-my-debts = Borçlarım
expense-filter-group = Filtre
expenses-search = Harcama ara
expenses-no-match = Eşleşen harcama yok.
expenses-search-open = Ara
expenses-search-clear = Aramayı temizle
expenses-search-summary =
    { $count ->
        [one] { $count } sonuç
       *[other] { $count } sonuç
    } · { $total } · tüm aylar
participants-shares-for = { $name } payları
participants-amount-for = { $name } tutarı
participants-unfix = { $name } için tutarın kilidini aç
reimbursement-add = Hesaplaşma ekle
project-forget = Listemden kaldır
project-history-title = Geçmiş
history-kind-add = Eklendi
history-kind-delete = Silindi
history-kind-edit = Düzenlendi
export = Dışa aktar
export-json = JSON olarak dışa aktar
export-csv = CSV olarak dışa aktar
share-link = Paylaş
copy-link = Bağlantıyı kopyala
in-app-browser = Tarayıcında devam et: bu uygulama projeyi kaybedebilir.
copy-link-failed = Bağlantı kopyalanamadı
open-in-app = Uygulamada aç
not-found-title = Sayfa bulunamadı
not-found-back = Projelere dön

### Charts

charts-period = Dönem
period-all = Tümü
period-month = Ay
period-3months = 3 ay
period-year = Yıl
period-custom = Özel
charts-tab-categories = Kategoriler
charts-tab-trends = Eğilimler
charts-total-spent = Toplam harcanan
charts-avg-per-person = Kişi başı ort.
charts-expense-count =
    { $count ->
        [one] { $count } harcama
       *[other] { $count } harcama
    }
charts-nothing-to-show = Gösterilecek bir şey yok
charts-my-share-skipped =
    { $count ->
        [one] { $count } proje sayılmadı - katılımcı seçilmemiş veya verileri yüklenmemiş.
       *[other] { $count } proje sayılmadı - katılımcı seçilmemiş veya verileri yüklenmemiş.
    }

### Categories

category-food = Yemek
category-transport = Ulaşım
category-accommodation = Konaklama
category-leisure = Eğlence
category-shopping = Alışveriş
category-services = Hizmetler
category-parties-gifts = Partiler ve hediyeler
category-other = Diğer
categories-manage = Kategorileri yönet
categories-title = Kategoriler
categories-yours = Senin kategorilerin
categories-builtin = Varsayılan
categories-add = Kategori ekle
categories-in-parent = { $parent } kategorisinde
categories-renamed-from = yeniden adlandırıldı · ilk adı { $name }
categories-hidden-hint = gizli · harcamaları { $other } kategorisine gider
categories-always-shown = her zaman görünür
categories-hidden = Gizli
categories-new = Yeni kategori
categories-edit = Kategoriyi düzenle
categories-parent = Sayıldığı kategori
categories-parent-hint = Tüm projelerinin istatistiklerinde { $name }, { $parent } kategorisinde sayılır.
categories-create = Oluştur
categories-hide = Bu kategoriyi gizle
categories-hide-hint = Harcamaları tüm üyeler için { $other } kategorisinde görünür.
categories-delete-title = “{ $name }” silinsin mi?
categories-delete-body = İlgili harcamalar ({ $count }) { $parent } kategorisine döner. Hiçbir harcama silinmez.
categories-delete-body-unknown = Harcamaları { $parent } kategorisine döner. Hiçbir harcama silinmez.
categories-delete-warning = Kategori projenin tüm üyeleri için kaybolur.
categories-summary-created = Oluşturulan: { $count }
categories-summary-renamed = Yeniden adlandırılan: { $count }
categories-summary-hidden = Gizlenen: { $count }
categories-summary-default = Kendi kategorin yok
categories-offline = Kategoriler yalnızca çevrimiçi yönetilebilir. Yeniden bağlanıp tekrar dene.
categories-error-too-many = Bir projede en fazla 20 özel kategori olabilir.
categories-error-full = Bu proje kategori sınırına ulaştı.
categories-error-name = Kategoriye bir ad ver.
categories-error-missing = Bu kategori bu arada değişti. Kapat ve tekrar dene.
history-category-created = Kategori oluşturuldu: { $name }
history-category-edited = Kategori düzenlendi: { $name }
history-category-deleted = Kategori silindi: { $name }
default-shares-title = Varsayılan bölüşüm
default-shares-caption = Harcama eklerken varsayılan paylar
default-shares-less = { $name } için bir pay az
default-shares-more = { $name } için bir pay fazla
default-shares-count =
    { $count ->
        [one] { $count } pay
       *[other] { $count } pay
    }
charts-project = Proje
charts-all-projects = Tüm projeler
charts-date-from = Başlangıç
charts-date-to = Bitiş
charts-total = Toplam
charts-tab-people = Kişiler
charts-tab-projects = Projeler
charts-scope = Kimin harcaması
charts-scope-group = Grup
charts-scope-me = Ben
charts-currency = Para birimi
charts-my-share = Payım
charts-share-of-total = { $total } içinde %{ $pct }
charts-i-paid = Ödediğim
charts-paid-more = Payımdan { $amount } fazla
charts-paid-less = Payımdan { $amount } az
charts-paid-even = Tam payım kadar
charts-part-title = Her kategorideki payın
charts-part-desc = Gri grubun harcadığı, renkli senin tükettiğin.
charts-breakdown-title = Kategoriye göre dağılım
charts-breakdown-desc = Harcamaları görmek için bir dilime veya satıra dokun.
charts-of-total = { $amount } / { $total }
charts-show-all = Tümünü göster ({ $count })
charts-show-less = Daha az göster
charts-spend-title = Zaman içinde harcama
charts-group-by = Gruplandır
bucket-day = Gün
bucket-week = Hafta
bucket-month = Ay
charts-avg = ort.
charts-cat-title-day = { $category }, gün gün
charts-cat-title-week = { $category }, hafta hafta
charts-cat-title-month = { $category }, ay ay
charts-cat-desc = Zaman içinde izlemek için bir kategori seç.
charts-running-title = Birikimli toplam
charts-running-desc = { $date } tarihinden beri.
charts-avg-per-day = Günde ortalama { $amount }
charts-avg-per-week = Haftada ortalama { $amount }
charts-avg-per-month = Ayda ortalama { $amount }
charts-people-title = Grubu kim taşıdı
charts-people-desc = Herkesin ödediği, tükettiğinin yanında.
charts-paid = Ödenen
charts-fair-share = Adil pay
charts-you = (sen)
charts-net-more = fazla ödedi
charts-net-less = az ödedi
charts-balance-title = Zaman içinde bakiyen
charts-balance-desc = Çizginin üstünde grup sana borçlu. Altında sen gruba borçlusun.
charts-owed = Alacaklısın
charts-owe = Borçlusun
charts-projects-title = Proje bazında payın
charts-projects-desc = Toplamlar para birimine göre tutulur.
history-empty = Olay yok
history-by = { $name }
not-found-hint = Bu sayfa yok veya taşınmış.
payers-title-paid-by = Ödeyen
payers-title-sender = Gönderen
payers-title-received-by = Alan
gain-rule-notice = Bundan sonra gelir alan kişi, diğerlerine kendi paylarını borçludur. Bu gruptaki bakiyeler değişti ve hesaplaşılmış bir grup yeniden borç gösterebilir: bunları bir transferle kapat.
gain-rule-notice-dismiss = Anladım
debtors-title-debtors = Borçlular
debtors-title-recipients = Alıcılar
debtors-title-beneficiaries = Yararlananlar
debtors-title-for = Kimin için
debtors-title-recipient = Alıcı
expense-split-between = { $count } kişi arasında bölündü
expense-people =
    { $count ->
        [one] { $count } kişi
       *[other] { $count } kişi
    }

### Welcome

welcome-title = Hesapların kimseyi ilgilendirmez.
welcome-subtitle = Arkadaşlarınla harcamaları paylaş.
welcome-note = Ücretsiz. Hesap gerekmez. Reklam yok.
welcome-link-title = Tek bir bağlantı, herkes katılır.
welcome-link-body = Kimsenin hesap oluşturması gerekmez.
welcome-link-account = Hesap mı? Asla zorunlu değil. Projelerini başka bir cihazda bulmana, arkadaşlarını uygulamadan davet etmene ve ödeme bilgilerini paylaşmana yarar.
welcome-demo-project = Lyon'da hafta sonu
welcome-private-title = Hesaplarını kimse okuyamaz. Biz bile.
welcome-private-body = Adlar, tutarlar, projeler: hepsi cihazında şifrelenir. Anahtar yalnızca sende.
welcome-private-names = Adlar
welcome-private-amounts = Tutarlar
welcome-private-projects = Projeler
welcome-scan-title = Fişin fotoğrafını çek.
welcome-scan-body = Tutar, tarih ve kategori kendiliğinden dolar. Her şey telefonunda gerçekleşir. Fotoğraf saklanmaz.
welcome-eu-title = %100 Avrupa
welcome-no-ads = Reklam yok
welcome-no-trackers = İzleyici yok
welcome-step = Adım { $current } / { $total }
welcome-next = İleri
welcome-skip = Atla
welcome-start = Başla
welcome-how-it-works = Tam olarak nasıl çalışıyor?

### Help

help-intro = Sık sorulan bir soru mu? Yanıtı açmak için dokun.
help-create-project-q = Nasıl proje oluştururum?
help-create-project-a = Ana ekranda alttaki + düğmesine dokun. Projeye bir ad ver, para birimini seç, hazırsın.
help-add-participants-q = Nasıl katılımcı eklerim?
help-add-participants-a = Projeyi aç, sonra üye listesinden katılımcı ekle. Her katılımcı bir harcamayı ödeyebilir veya ona borçlanabilir.
help-share-project-q = Bir projeyi nasıl paylaşırım?
help-share-project-a = Projenin URL'sini (adres çubuğundakini) paylaş. Bağlantıya sahip herkes projeyi görüntüleyebilir ve düzenleyebilir.
help-add-expense-q = Nasıl harcama eklerim?
help-add-expense-a = Bir projede + düğmesine dokun, tutarı gir, kimin ödediğini ve kimler arasında bölüneceğini belirt. Bugünden farklı bir tarih de seçebilirsin.
help-types-q = Harcama, transfer ve gelir arasındaki fark nedir?
help-types-expense = - bir kişinin yaptığı ve birkaç kişi arasında bölünen bir alışveriş.
help-types-transfer = - bir kişiden diğerine geri ödeme, bölünme yok.
help-types-gain = - birkaç kişiye ait alınan para (iade, hediye): parayı alan kişi diğerlerine paylarını borçludur.
help-gain-filter-q = Filtrelerde bir geliri nerede bulurum?
help-gain-filter-a = Senin aldığın bir gelir “Borçlarım” altındadır: diğerlerine paylarını borçlusun. Payın olan bir gelir “Ödemelerim” altındadır.
help-past-date-q = Bir harcamaya geçmiş tarih verebilir miyim?
help-past-date-a = Evet, tarih alanı serbesttir. Kaydın oluşturulma zamanı ayrıca tutulur.
help-who-owes-q = Counted kimin ne borçlu olduğunu nasıl hesaplar?
help-who-owes-a = Counted her katılımcının net bakiyesini (ödediği eksi borçlandığı) hesaplar, sonra herkesi hesaplaştıran en kısa transfer dizisini önerir.
help-minimal-transfers-q = Önerilen transfer sayısı neden en az?
help-minimal-transfers-a = Algoritma önce birbirini tam olarak götüren bakiyeleri eşleştirir, sonra kalanları en büyük alacaklıdan en büyük borçluya doğru işler. Sonuç: her şeyi kapatmak için daha az transfer.
help-import-tricount-q = Tricount'tan bir projeyi nasıl içe aktarırım?
help-import-tricount-a = Ana ekranda alttaki “+” düğmesine dokun, ardından
help-import-tricount-b = İçe aktarmak istediğin Tricount'un paylaşım bağlantısını yapıştır.
help-import-json-q = Başka bir uygulamadan veya bir elektronik tablodan harcamaları nasıl içe aktarırım?
help-import-json-a = Counted, kendi içe aktarma biçimindeki bir JSON dosyasını okur ve bir yapay zekâ asistanı neredeyse her şeyden böyle bir dosya yazabilir. “+” düğmesine dokun, ardından “Proje içe aktar” ve “Yapay zekâ asistanı için istemi kopyala” seçeneklerine dokun ya da elindeki bir dosyayı seç.
help-encryption-q = Verilerim şifreli mi?
help-encryption-a = Evet. Counted iki güvenceyi birleştirir:
help-encryption-e2ee-term = Uçtan uca şifreleme
help-encryption-e2ee-def = - seninle sunucu arasındaki her şey şifreli yolculuk eder.
help-encryption-zero-term = Sıfır erişim
help-encryption-zero-def = - verileri göndermeden önce şifrelersin ve sunucu yalnızca şifreli metin saklar. Onu okumanın hiçbir yolu yok.
help-encryption-see = Ayrıntılar için bkz.
help-forgot-password-q = Şifremi unutursam ne olur?
help-forgot-password-warning = Kimse onu senin yerine kurtaramaz.
help-forgot-password-a = Şifren şifreleme anahtarlarını korur ve bize hiçbir zaman gönderilmez: kimse - biz dahil - projelerinin şifresini senin yerine çözemez. Güvende tut, tercihen bir şifre yöneticisinde.
help-forgot-password-recovery = Ayarlar’da oluşturduğun kurtarma anahtarıyla yeni bir şifre seçer ve her şeyi geri alırsın. Kurtarma anahtarı olmadan, unutulan bir şifre tercihlerini, ödeme bilgilerini ve arkadaş kodlarını siler.
help-archive-delete-q = Bir projeyi nasıl arşivler veya silerim?
help-archive-delete-a = Proje ekranından menüyü aç ve
help-archive-delete-b = seçeneğini seçerek projeyi saklayarak gizle. Bir proje, son üyesi ayrıldığında kalıcı olarak silinir.
help-delete-account-q = Hesabımı nasıl silerim?
help-delete-account-a = Ayarlar'ı aç ve “Hesabımı sil”i kullan. Anında olur ve geri alınamaz.
help-contact = Başka bir soru mu? Bize yaz:

# Receipt scanning (mobile only)
expense-scan = Fiş tara
scan-in-progress = Fiş okunuyor…
scan-error-capture = Fotoğraf çekilemedi. Tekrar dene veya harcamayı elle gir.
scan-error-unreadable = Bu fişte okunabilir bir şey yok. Harcamayı elle gir.
scan-check-amount = Toplamı kontrol et - net basılmamıştı.
scan-take-photo = Fotoğraf çek
scan-choose-photo = Fotoğraf seç
expense-converted-from = { $amount } { $from } ödendi · 1 { $from } = { $rate } { $to }
project-currency = Para birimi
project-currency-locked = Para birimi proje oluşturulurken sabitlenir.
currency-search = Para birimi ara

update-required-title = Güncelleme gerekli
update-required-body = Counted'ın bu sürümü sunucuyla konuşamayacak kadar eski. Uygulamayı kullanmaya devam etmek için güncelle.
update-required-button = Güncelle

notifications-label = Bildirimler
notifications-title = Bildirimler
notifications-empty = Yeni bir şey yok
notifications-reminder = { $project } içinde { $amount } borcun var

friends-title = Arkadaşlar
friends-signedout-title = Arkadaşlarını bağlantısız davet et
friends-add-title = Arkadaş ekle
friends-add-from-project = Arkadaş olarak ekle
friends-status-friend = Arkadaş
friends-status-sent = Gönderildi
friends-request-sent = İstek gönderildi
friends-no-account-key = Bu cihazda arkadaşlarını yönetmek için yeniden giriş yap.
friends-incoming-title = İstekler
friends-accept = Kabul et
friends-decline = Reddet
friends-list-title = Arkadaşlarım
friends-remove = Kaldır
friends-remove-confirm-title = Arkadaşı kaldır
friends-remove-confirm-message = { $email } artık arkadaşların arasında olmayacak, sen de onunkiler arasında. İkinizden biri daha sonra yeni bir istek gönderebilir.
friends-no-key = Henüz hazır değil
friends-key-mismatch = Sunucu hesabın için özel anahtarınla eşleşmeyen bir açık anahtar gönderdi. Güvenlik kodun gizlendi ve bu cihazda davetler kapalı: biri sunucuyla oynuyor olabilir.
keypair-mismatch = Sunucunun hesabın için gönderdiği anahtarlar bu cihazdakilerle eşleşmiyor. Eşleşene kadar davetler ve anahtar değişiklikleri burada kapalı: biri sunucuyu kurcalıyor olabilir.
friends-outgoing-title = Gönderilen
friends-notify = Mesajla haber ver
friends-notify-message = Ortak harcamalarımız için Counted'a geçiyorum. https://counted.fr adresinde { $email } ile ücretsiz kayıt: arkadaşlık isteğim orada bekliyor.
friends-notify-copied = Mesaj kopyalandı
friends-notify-copy-failed = Mesaj kopyalanamadı
guests-hint-later = Sonra
invite-friends-title = Arkadaş davet et
invite-friends-hint = Proje anahtarı bu cihazda her arkadaş için şifrelenir. Sunucu onu asla görmez.
invite-friends-empty = Henüz davet edilecek arkadaş yok.
invite-friends-button = Davet et
invite-sent = { $count ->
    [one] Davet gönderildi
   *[other] { $count } davet gönderildi
}
invitation-badge = Davet
invitation-to = “{ $name }” projesine katıl
invitation-to-unnamed = Bir projeye katıl
invitation-unreadable = Bu davet bu cihazda açılamıyor
invitation-from = Gönderen: { $email }
invitation-accept = Katıl
invitation-decline = Reddet

# Participants in the create and edit modals, and the "who are you?" picker - see
# docs/plans/friends.md §11.
participants-you-badge = Sen
participants-others = Diğer katılımcılar
participants-removed = Kaldırılanlar
participant-restore = Geri getir
participants-duplicate = “{ $name }” zaten listede.
participants-input-label = Arkadaş ekle ya da ad yaz
participants-input-placeholder = Arkadaş ya da herhangi bir ad
participants-suggest-friend = Arkadaş · “{ $name }” olarak katılır, davet alır
participants-suggest-not-ready = Arkadaş · henüz hazır değil
participants-suggest-guest = “{ $text }” ekle
participants-suggest-guest-sub = Misafir
participants-friends = Arkadaşların
participants-all-friends = Tüm arkadaşlar
participants-invite-badge = Davet et
participants-guest-badge = Misafir
participants-rename = Yeniden adlandır: { $name }
participants-remove = Kaldır: { $name }
participants-rename-label = Yeni ad
participants-rename-save = Adı kaydet
participants-rename-hint = Bu projede herkesin gördüğü ad. Davet yine { $email } adresine gider.
participants-invited-badge = Davet edildi
participants-invited-sub = { $email } · henüz kabul edilmedi
participants-invited-pending = Davet henüz kabul edilmedi
participants-unlinked = Bir hesaba bağlı değil
add-project-create-invite = Oluştur ve davet et: { $count }
edit-project-save-invite = Kaydet ve davet et: { $count }
edit-project-you-are = Bu projede sen { $name } olarak görünüyorsun
edit-project-no-identity = Henüz kim olduğunu seçmedin
edit-project-switch = Değiştir
edit-project-choose = Seç
invite-failed = Bu davetler gönderilemedi: { $emails }
invite-waiting = Bu arkadaşların davet edilebilmesi için Counted'ı bir kez açmaları gerekiyor: { $emails }
key-offer-title = { $name } açılsın mı?
key-offer-body = Bu proje için yeni bir erişim aldın. Tanıdığın birinden geliyorsa kabul et.
key-offer-use = Aç
invite-again = Yeniden davet et
friend-picker-title = Arkadaş ekle
user-selection-invited-hint = { $email } seni “{ $project }” projesine davet etti.
user-selection-suggested = Önerilen
user-selection-suggested-sub = { $email } seni bu adla ekledi
user-selection-confirm-as = Ben { $name }
user-selection-missing = Adın burada yok mu? Bir katılımcıdan seni proje ayarlarından eklemesini iste.

## Tekrarlanan harcamalar

repeat-label = Tekrarla
repeat-none = Tekrarlanmaz
repeat-weekly = Her hafta
repeat-biweekly = 2 haftada bir
repeat-monthly = Her ay
repeat-quarterly = 3 ayda bir
repeat-yearly = Her yıl
repeat-every-weeks = { $count } haftada bir
repeat-every-months = { $count } ayda bir
repeat-every-years = { $count } yılda bir
repeat-custom = Özel…
repeat-every = Sıklık:
repeat-unit-weeks = haftada bir
repeat-unit-months = ayda bir
repeat-unit-years = yılda bir
repeat-on-weekday = gün: { $weekday }
repeat-on-day = ayın { $day }. günü
repeat-on-day-month = { $day } { $month }
repeat-month-end = Daha kısa aylarda son güne denk gelir.
repeat-ends = Bitiş
repeat-ends-never = Asla
repeat-ends-on = Bir tarihte
repeat-ends-after = Şu kadar sonra
repeat-fewer = Daha az
repeat-more = Daha fazla
repeat-last-on = sonuncusu { $date }
repeat-variable = Tutar her seferinde değişir
repeat-variable-hint = Her biri son tutarla eklenir ve “onaylanacak” olarak işaretlenir.
repeat-done = Tamam
repeat-no-end = Bitiş yok
repeat-until = { $date } tarihine kadar
repeat-occurrences = Tekrar sayısı: { $count }
repeat-offline = Bağlantı gerekir. Harcamanın kendisi yine de eklenebilir.
repeat-foreign = { $amount } { $currency } olarak tekrarlanır, bugünkü kurla bir kez çevrildi. Kur %5’ten fazla değişirse uyarılırsın.
repeat-backfill = Geçmişte başlıyor. Şimdi eklenen harcamalar: { $count }.
add-and-repeat = Ekle ve tekrarla
weekday-1 = Pazartesi
weekday-2 = Salı
weekday-3 = Çarşamba
weekday-4 = Perşembe
weekday-5 = Cuma
weekday-6 = Cumartesi
weekday-7 = Pazar
recurring-title = Tekrarlanan harcamalar
recurring-strip = Tekrarlanan harcamalar: { $count }
recurring-next = Sıradaki: { $name }, { $date }
recurring-to-confirm = Onaylanacak: { $count }
recurring-per-month = Aylık, yaklaşık
recurring-your-share = Senin payın
recurring-active = Etkin
recurring-paused = Duraklatıldı
recurring-finished = Bitti
recurring-paid-by = ödeyen { $name }
recurring-next-on = Sıradaki { $date }
recurring-progress = { $done } / { $total }
recurring-rate-badge = Kur %{ $percent } değişti
recurring-empty = Henüz tekrarlanan bir şey yok. Harcama eklerken “Tekrarla”yı seç: kira, abonelikler, faturalar.
recurring-next-ones = Sıradakiler
recurring-added-so-far = Şimdiye kadar eklenen
recurring-set-up-by = Oluşturan
recurring-pause = Duraklat
recurring-resume = Devam et
recurring-stop = Tekrarı durdur
recurring-stop-title = “{ $name }” durdurulsun mu?
recurring-stop-message = Artık tekrarlanmayacak. Önceden eklenen harcamalar kalır.
recurring-resume-title = “{ $name }” devam etsin mi?
recurring-resume-message = Sıradaki { $date }. Duraklatma sırasında kaçırılan tarihler eklenmez.
recurring-edit-title = Tekrarlanan harcamayı düzenle
recurring-edit-banner = Değişiklikler { $date } tarihinden itibaren geçerli. Önceden eklenen harcamalar olduğu gibi kalır.
recurring-next-on-label = Sıradaki
recurring-next-too-early = Sıradaki tarih, en son eklenen harcamadan sonra olmalı.
recurring-use-stop = Sonlandırmak için tekrarlanan harcamada “Tekrarı durdur”u kullan.
recurring-drift = { $currency } kuru oluşturulduğundan beri %{ $percent } değişti. Her biri hâlâ { $amount } { $project_currency } olarak ekleniyor (1 { $currency } = { $rate }). Bugünkü kurla { $today_amount } { $project_currency } olurdu.
recurring-use-rate = Bugünkü kuru kullan
recurring-keep = { $amount } { $currency } olarak koru
recurring-added = Eklenen tekrarlanan harcamalar: { $count }
recurring-blocks-removal = { $name } henüz kaldırılamaz: şunların parçası: { $rules }. { $name } kişisini bunlardan çıkar ya da onları durdur, sonra yeniden kaydet.
history-recurring-added = Otomatik eklendi: { $name } ({ $date })
history-recurring-created = Tekrarlanan harcama oluşturuldu: { $name }
history-recurring-edited = Tekrarlanan harcama düzenlendi: { $name }
history-recurring-paused = Tekrarlanan harcama duraklatıldı: { $name }
history-recurring-resumed = Tekrarlanan harcama devam ettirildi: { $name }
history-recurring-stopped = Tekrarlanan harcama durduruldu: { $name }
occurrence-recurring = Tekrarlanan harcama
occurrence-auto = Tekrarlanan bir harcamadan otomatik eklendi.
occurrence-auto-next = Tekrarlanan bir harcamadan otomatik eklendi. Sıradaki { $date }.
occurrence-auto-stopped = O zamandan beri durdurulmuş tekrarlanan bir harcamadan otomatik eklendi.
occurrence-manage = Yönet
estimate-badge = Onaylanacak
planned-badge = Planlanan
catch-up-add = Ekle: { $day }
evening-reminder-offer = Saat { $time } için hatırlatma ister misin?
evening-reminder-no = Hayır, sağ ol
evening-reminder-yes = Evet
evening-reminder-title = Akşam hatırlatıcısı
evening-reminder-time = Hatırlatma saati
evening-reminder-text = Bugün harcama yaptın mı?
category-parts-title = Birden fazla kategori
category-parts-single = Yalnızca bir
category-parts-add = Kategori
category-parts-too-much = Kategorilerin toplamı tutarın tamamına eşit veya daha fazla.
category-parts-row = { $category } · { $count } kategori
wallets-title = Kartlar ve hesaplar
wallets-unspecified = Belirtilmedi
wallets-groups = Gruplar
wallets-error-too-many = En fazla sekiz: önce birini arşivle.
wallet-sheet-title = Kart veya hesap
wallet-deferred = Ertelenmiş tahsilat
wallet-debit-day = Tahsil günü
wallet-debit-on = Tahsil tarihi: { $day } { $month }
wallet-paid-with = Ödeme aracı
wallet-archive = Arşivle
wallets-offline = Kartlar ve hesaplar yalnızca çevrimiçi yönetilebilir. Yeniden bağlanıp tekrar dene.
wallets-error-name = Bir ad ver.
wallets-error-missing = Bu arada değişti. Kapat ve tekrar dene.
history-wallet-added = Kart veya hesap eklendi: { $name }
history-wallet-edited = Kart veya hesap düzenlendi: { $name }
history-wallet-archived = Kart veya hesap arşivlendi: { $name }
expense-pending = Beklemede
estimate-title = Tutar onaylanacak.
estimate-body = Önceki tutarla eklendi. Gerçek tutarı öğrenince gir.
estimate-confirm = Tutarı onayla
apply-to = Uygula
apply-this-only = Yalnızca bu harcamaya
apply-and-next = Buna ve sonrakilere
apply-and-next-hint = Tekrarlanan harcama { $date } tarihinden itibaren değişir
apply-rule-failed = Harcama kaydedildi, ancak tekrarlanan harcama değiştirilmedi.
occurrence-delete-message = { $date } tarihli “{ $name }” kalıcı olarak silinecek. Tekrar sürer ve bu tarih geri gelmez.
occurrence-delete-one = Yalnızca bunu sil
occurrence-delete-stop = Sil ve tekrarı durdur
error-recurring-clock = Bu cihazın saati ileride. Tarih ve saati kontrol et.
error-recurring-not-found = Bu tekrarlanan harcama artık yok.
error-recurring-stale = Biri bu arada bu tekrarlanan harcamayı değiştirdi. Yeniden yüklendi: kontrol et ve yeniden kaydet.
error-too-many-recurring = Bu projede zaten 50 tekrarlanan harcama var. Yenisini eklemek için gerekmeyen birini durdur.
error-user-in-recurring = Bu katılımcı tekrarlanan bir harcamanın parçası. Önce onu oradan çıkar ya da harcamayı durdur.

home-owed-to-you = Sana borçlu olunan
home-you-owe = Borcun
home-details-show = Ayrıntıları göster
home-details-hide = Ayrıntıları gizle
home-all-settled = Her şey ödendi
home-pay = Öde
home-remind = Hatırlat
home-remind-message = Küçük bir hatırlatma: { $project } içinde hâlâ ödenmemiş geri ödemeler var.
home-remind-sent = Hatırlatma gönderildi
home-row-owed = sana borçlu
home-row-owe = borcun
home-row-settled = Güncel
home-row-quits = Senin hesabın kapalı
home-row-pending =
    { $count ->
        [one] { $count } geri ödeme bekliyor
       *[other] { $count } geri ödeme bekliyor
    }
home-totals-partial = Döviz kuru olmayan projeler hariç
error-account-key-changed = Hesabının anahtarı başka bir cihazda değişti. Devam etmek için yeniden giriş yap.
settings-security = Güvenlik
settings-change-password-hint = Projelerin ve verilerin olduğu gibi kalır. Diğer cihazlarında oturum kapatılır.
change-password-title = Şifreni değiştir
change-password-current = Mevcut şifre
change-password-new = Yeni şifre
change-password-confirm = Yeni şifreyi onayla
change-password-mismatch = İki yeni şifre eşleşmiyor.
change-password-submit = Şifreyi değiştir
change-password-submitting = Değiştiriliyor…
change-password-done = Şifre değiştirildi. Diğer cihazlarında oturum kapatıldı.
error-rotation-incomplete = Hesabın bu sırada değişti. Tekrar dene.
error-key-lifecycle-unavailable = Henüz kullanılamıyor: önce herkesin uygulamanın en yeni sürümüne ihtiyacı var.
compromised-title = Şifreyi ve anahtarları değiştir
compromised-body = Şifren ve hesabının anahtarları değiştirilir, diğer tüm cihazlarda oturum kapatılır. Arkadaşların güvenlik kodunun değiştiğini görecek: onu onlarla yeniden karşılaştır.
compromised-switch = Şifrem ele geçirilmiş olabilir
compromised-switch-hint = Hesabının anahtarlarını da değiştirir.
compromised-recovery-note = Yeni bir kurtarma anahtarı alacaksın.
compromised-submit = Şifreyi ve anahtarları değiştir
compromised-done = Şifre ve hesap anahtarları değiştirildi. Arkadaşlarından yeni güvenlik kodunu karşılaştırmalarını iste.
friends-code-matches = Kod eşleşiyor
friends-code-trusted = Kod onaylandı.
settings-recovery-key = Kurtarma anahtarı
settings-recovery-key-pending = Yeni bir anahtar { $when } tarihinde onun yerini alıyor. Sen değil miydin? Mevcut anahtarınla iptal et.
settings-recovery-key-pending-new = Yeni anahtarın { $when } tarihinde geçerli olur.
recovery-key-cancel-replacement = Yeni anahtarı iptal et
recovery-key-title = Kurtarma anahtarın
recovery-key-body = Bir yere yaz ya da yalnızca senin ulaşabileceğin bir yere kaydet. Counted onu tekrar gösteremez veya senin yerine kurtaramaz.
recovery-key-copy = Kopyala
recovery-key-copied = Kopyalandı
recovery-key-save = Dosya olarak kaydet
recovery-key-print = Yazdır
recovery-key-next = Devam
recovery-key-confirm-last = Anahtarı doğru kopyaladığını kontrol etmek için son 4 karakterini yaz.
recovery-key-confirm-mismatch = Karakterler eşleşmiyor. Kontrol edip tekrar dene.
recovery-key-password-body = Anahtarı hesabına kaydetmek için şifreni gir.
recovery-key-submit = Anahtarı kaydet
recovery-key-done = Kurtarma anahtarı kaydedildi.
recovery-key-replacement-done = Yeni anahtar kaydedildi. 72 saat sonra mevcut anahtarın yerini alır; o zamana kadar mevcut anahtar çalışır.
recovery-key-field = Kurtarma anahtarı
recovery-key-file-intro = Counted kurtarma anahtarı
recovery-key-cancel-done = Yeni anahtar iptal edildi.
recovery-check-body = Kurtarma anahtarını bir kez yaz veya yapıştır.
recovery-check-open-file = Dosya aç
recovery-check-done = Tamam
compromised-new-key = Yeni kurtarma anahtarını şimdi kaydet: eskisinin yerini alır.
pending-reset-title = Sıfırlama istendi
pending-reset-body = { $when } tarihinde geçerli olur. Sen değil miydin? Şifrenle iptal et.
pending-reset-cancel = Sıfırlamayı iptal et
pending-reset-cancelled = Sıfırlama iptal edildi.
undelivered-notice-title = Güvenlik e-postası gönderilmedi
undelivered-password-changed = Şifren değiştirildi
undelivered-recovery-key-set = Kurtarma anahtarı oluşturuldu
undelivered-recovery-key-replacement = Yeni kurtarma anahtarı istendi
undelivered-reset-requested = Hesap sıfırlama istendi
undelivered-reset-cancelled = Sıfırlama iptal edildi
undelivered-account-recovered = Hesap kurtarıldı
undelivered-reset-undone = Hesap eski haline döndü
undelivered-account-disabled = Hesap devre dışı bırakıldı
login-forgot = Şifreni mi unuttun?
forgot-title = Şifreni unuttun
forgot-body = E-postanı gir. Bir hesabı varsa yeni şifre seçmen için bir bağlantı göndeririz.
forgot-submit = Bağlantıyı gönder
forgot-sent = Bu adresin bir hesabı varsa bağlantı yolda. 24 saat içinde süresi dolar.
reset-title = Hesabını geri al
reset-with-key-body = Kurtarma anahtarını ve yeni bir şifre gir: her şey eskisi gibi geri gelir.
reset-submit-key = Hesabımı kurtar
reset-no-key = Kurtarma anahtarım yok
reset-without-key-title = Kurtarma anahtarı olmadan sıfırla
reset-without-key-body = Hesabın 72 saat sonra yeni bir şifreyle baştan başlar. Projelerin cihazlarından ve paylaşım bağlantılarından geri gelir; tercihlerin, ödeme bilgilerin ve arkadaş kodların gelmez. O zamana kadar mevcut şifren çalışmaya devam eder ve sıfırlamayı iptal edebilir.
reset-name = Adın
reset-submit-request = Hesabımı sıfırla
reset-requested = Tamam. Yeni şifren { $when } tarihinden itibaren çalışır. O zamana kadar mevcut şifren çalışır ve iptal edebilir.
reset-pending-already = Bir sıfırlama zaten { $when } tarihine kadar bekliyor. Yeni bir istek 72 saati yeniden başlatır.
recovered-done = Hesabın geri geldi. Diğer cihazlarında oturum kapatıldı.
session-ended = Oturumun sona erdi. Tekrar giriş yap: projelerin hâlâ burada.
login-reset-undoable = Bu şifre son 30 gün içinde bir sıfırlamayla değiştirildi. Sen istemediysen geri al: hesabın eskisi gibi geri gelir.
login-undo-reset = Sıfırlamayı geri al
reset-undone = Sıfırlama geri alındı. Hesabın eskisi gibi.
error-reset-pending = Bu yeni şifre, sıfırlama istekten 72 saat sonra geçerli olduğunda çalışır.
error-reset-blocks-key-change = Bu hesap için bekleyen bir sıfırlama var. Bu değişiklik, sıfırlama geçerli olunca ya da iptal edilince yeniden çalışır.
error-account-disabled = Bu hesap bir sıfırlamadan kısa süre sonra silindi ve silinmeyi bekliyor. Önceki şifre sıfırlamayı hâlâ geri alabilir.
error-deletion-held = Bekleyen bir sıfırlama veya anahtar değişikliği var. Şimdi silmek için, öncesinde sahip olduğun kurtarma anahtarını gir.
error-recovery-key-invalid = Bu kurtarma anahtarı bu hesabı açmıyor.
error-recovery-key-held = Bu yeni anahtar henüz etkin değil.
error-project-key-required = Bu projenin anahtarı gerekiyor. Paylaşım bağlantısından yeniden aç.
names-or = { $first } veya { $last }
participants-admin-badge = Yönetici
edit-project-succession = Son yönetici projeden ayrılırsa, projede en uzun süredir bulunan hesaplı üye yönetici olur.
member-sheet-account = Hesabı olan üye
member-actions = İşlemler: { $name }
member-make-admin = Yönetici yap
member-make-admin-hint = Proje anahtarını değiştirebilecek ve birini çıkarabilecek.
member-made-admin = { $name } artık yönetici.
group-security = Proje güvenliği
group-security-admin = Proje güvenliği · yöneticisin
group-rotate = Proje anahtarını değiştir
group-rotate-hint = Proje bağlantısı ele geçirildiyse: eski bağlantıya sahip olanlar projeye erişimini kaybeder.
group-remove = Birini projeden çıkar
group-remove-hint = Erişimini kaldırır ve aynı anda anahtarı değiştirir.
group-admins-only = Yalnızca yöneticiler için.
group-admins-only-account = Yalnızca yöneticiler için; yöneticilerin hesabı vardır.
group-ask-admin = Projenin yöneticisine sor: { $names }.
group-ask-admins = Projenin yöneticilerine sor: { $names }.
group-ask-an-admin = Projenin yöneticilerinden birine sor.
group-with-account = Hesap ile
group-free = Ücretsiz
group-sign-in-hint = Projenin bir yöneticisi ({ $names }) sonra sana bu rolü verebilir.
group-sign-in-hint-any = Projenin bir yöneticisi sonra sana bu rolü verebilir.
group-no-admin = Bu projenin yöneticisi yok, bu yüzden anahtarı değiştirilemez.
group-hide = Birini gizle
group-hide-hint = Erişimini kaldırmadan listelerden gizler: bağlantı ve anahtar çalışmaya devam eder.
group-recreate-hint = Bu projenin yöneticisi yok. Birini çıkarmak için yeni bir proje oluştur.
group-recreate = Yeni bir proje oluştur
group-no-admin-yet = Bu projenin henüz yöneticisi yok.
group-creator-hint = Bir hesap oluşturarak bu projenin yöneticisi yalnızca sen olabilirsin.
group-creator-elsewhere-hint = Bir hesap oluşturarak projenin yöneticisi yalnızca projeyi oluşturan kişi olabilir. Yoksa birini çıkarmak için yeni bir proje oluştur.
member-revoke-admin = Yönetici rolünü kaldır
member-revoke-admin-hint = Artık proje anahtarını değiştiremeyecek ve kimseyi çıkaramayacak.
member-revoked-admin = { $name } artık yönetici değil.
member-step-down = Yöneticilikten ayrıl
member-step-down-hint = Artık proje anahtarını değiştiremeyecek ve kimseyi çıkaramayacaksın.
member-stepped-down = Artık yönetici değilsin.
member-remove = Projeden çıkar
member-remove-hint = Proje anahtarını değiştirir: { $name } artık yeni hiçbir şey okuyamaz.
member-hide = Listelerden gizle
error-user-not-admin = Bu üye yönetici değil.
error-creator-proof-invalid = Bu projeyi bu cihaz oluşturmadı.
error-project-has-admin = Bu projenin zaten bir yöneticisi var.
error-stale-rev = Bu, bu arada başka bir cihazda değiştirildi. Tekrar dene.
error-rev-required = Bu değişikliği kaydetmek için uygulamanın daha yeni bir sürümü gerekiyor. Uygulamayı güncelle.
participants-reloaded = Biri bu arada katılımcıları değiştirdi. Yeniden yüklendiler: kontrol et ve yeniden kaydet.
participants-reload-unreadable = Bazı katılımcılar bu cihazda okunamıyor, bu yüzden katılımcılardaki değişiklikler kaydedilmedi. Projeyi yeniden aç.
error-not-project-admin = Bunu yalnızca projenin yöneticileri yapabilir.
error-user-not-claimed = Bu katılımcının hesabı yok, bu yüzden yönetici olamaz.
error-project-key-rotated = Proje anahtarı değişti. Yeni bağlantıyı bir üyeden iste.
error-project-rotating = Proje anahtarı şu an değiştiriliyor. Birazdan yeniden dene.
error-rotation-expired = Bu anahtar değişikliği çok uzun sürdü ve iptal edildi. Baştan başla.
error-rotation-rows-changed = Anahtar değişikliği sırasında proje değişti. Baştan başla.
project-rotated-title = Artık bu projeye erişimin yok
project-rotated-body = Bu projenin anahtarı yönetici tarafından değiştirildi. Yeni bağlantıyı ondan iste.
store-locked-title = Kayıtlı verilerin kilitli
store-locked-body = Counted bu telefonda kayıtlı verileri açamadı. Telefonunun kilidini aç, sonra yeniden dene.
store-lost-title = Bu telefon verilerinin anahtarını kaybetti
store-lost-body = Counted bu telefonda kayıtlı verileri artık açamıyor. Baştan başlamak için sıfırla: hesabına kayıtlı projeler giriş yaptığında geri gelir.
store-retry = Yeniden dene
store-reset = Bu telefonu sıfırla
store-reset-warning = Bir hesaba kaydedilmemiş projeler kalıcı olarak kaybolur.
store-reset-confirm = Sıfırla ve onları kaybet
store-memory-title = Bu telefon verilerini koruyamıyor
store-memory-body = Counted bu telefona hiçbir şey kaydetmez. Uygulamayı her açtığında oturum aç, projelerin orada olur.
set-aside-title = Bulunan eksik projeler: { $count }
set-aside-delete-title = Bu projeler silinsin mi?
set-aside-delete-message = Bu cihaz onları kalıcı olarak kaybeder.
project-rotated-open-link = Bir bağlantı aç
rotation-remove-title = { $name } projeden çıkarılsın mı?
rotation-rotate-title = Proje anahtarı değiştirilsin mi?
rotation-remove-body = Bir üyeyi çıkarmak yeni bir anahtar oluşturmak demektir. Yeni bağlantıyı hesabı olmayan kişilerle paylaşman gerekecek.
rotation-rotate-body = Eski bağlantıya sahip olanlar projeye erişimini kaybeder. Yeni bağlantıyı hesabı olmayan kişilerle paylaşman gerekecek.
rotation-boxed =
    { $count ->
        [0] Anahtarı otomatik olarak alacak başka üye yok
       *[other] { $count } üye anahtarı otomatik olarak alacak
    }
rotation-by-link-title = Yeni bağlantıyı göndermen gereken kişiler
rotation-by-link-hint = Bu kişilerin hesabı yok. Bağlantıyı onlara hemen ardından göndereceksin.
rotation-names-and = { $first } ve { $last }
rotation-names-and-others = { $names } ve { $count } kişi daha
rotation-confirm-remove = Çıkar ve anahtarı değiştir
rotation-confirm-rotate = Anahtarı değiştir
claims-reset = Kim kimdir sıfırla
claims-reset-title = Kim kimdir sıfırlansın mı?
claims-reset-body = Her üye katılımcısını yeniden onaylar.
claims-reset-first = Önce kim kimdir sıfırla
claims-unsynced = Senkronizasyon bekleniyor
claims-readable = Kim kimdir yeniden okunabiliyor
rotation-sealed =
    { $count ->
        [one] { $shown } öğe yeniden şifrelendi
       *[other] { $shown } öğe yeniden şifrelendi
    }
rotation-done-title = Yeni anahtar hazır
rotation-done-removed = { $name } artık projenin parçası değil.
rotation-done-rotated = Proje anahtarı değişti.
rotation-done-boxed =
    { $count ->
        [0] Anahtarı otomatik olarak alan başka üye olmadı.
       *[other] { $count } üye anahtarı otomatik olarak aldı.
    }
rotation-new-link =
    { $count ->
        [0] Projenin yeni bağlantısı
       *[other] Gönderilecek yeni bağlantı · hesabı olmayan { $count } kişi
    }
rotation-link-renewed = Bağlantı başarıyla yenilendi.
security-securing = Güvenceye alınıyor…
login-securing-finish = Kullandığın cihazda tamamla.
login-securing-recovery = Kurtarma anahtarını kullan
login-securing-reset = Şifreyi sıfırla
security-recovery-check = Kontrol edilecek
fault-title = Sunucu sorunu
fault-waiting = Bekleniyor
fault-ask-link = Bağlantı iste
fault-replace-keys = Anahtarları değiştir
fault-ask-message = “{ $name }” bağlantısını bana tekrar gönderir misin?
fault-to-redo = Yeniden yapılacak
fault-redo-remove = Kaldır: { $name }
manifest-key-change = Anahtar değişiyor
manifest-member-check = Bir üye bekleniyor
history-key-changed = Proje anahtarı değiştirildi
history-member-removed = { $name } artık projenin parçası değil
history-claim-converted = Hesap bağlantısı güncellendi: { $name }
project-rotated-row-hint = Anahtar değişti. Yeni bağlantıyı iste.

## Settings and Friends redesign (docs/plans/friends-settings-redesign.md)
settings-group-sharing = Paylaşım
settings-group-help = Yardım ve bilgi
settings-recovery-key-created = Oluşturuldu
settings-recovery-key-missing = Oluşturulacak
settings-recovery-key-replacing = Değiştirme bekliyor
settings-password = Şifre
settings-recovery-key-footnote = Kurtarma anahtarı olmadan, unutulan bir şifre tercihlerini, ödeme bilgilerini ve arkadaş kodlarını siler.
erase-device-row = Bu cihazı temizle
erase-device-row-hint = Oturumunu kapatır ve bu cihazda kayıtlı verileri siler.
account-delete-hint = Anında ve kalıcı.
settings-open-source = Açık kaynak, AGPL-3.0
settings-upsell-short = Hesap olmadan projelerin bu cihazda kalır. Hesapla her yerde seninle olur, şifreli.
settings-locked-group = Hesapla
settings-locked-payment-short = Sana borçlu olanlar görür
payment-methods-title = Ödeme yöntemleri
payment-methods-row-hint = Arkadaşlarınla paylaşılır
payment-methods-intro = Arkadaşlarınla paylaşılır. Hesabınla şifrelenir.
payment-methods-footnote = Bir ödeme yöntemi (en fazla 20) projelerinin üyeleriyle Hesaplaşma sekmesinde paylaşılır.
payment-method-shared-pill = Paylaşılıyor
payment-method-share-groups = Gruplarında paylaş
payment-method-label-optional = Ad (isteğe bağlı)
payment-method-delete-confirm-title = Bu ödeme yöntemi silinsin mi?
payment-method-delete-confirm-message = { $name } artık projelerinde gösterilmeyecek.
payment-methods-empty-title = Ödeme yöntemi yok
payment-methods-empty-body = IBAN'ını veya ödeme uygulamanı ekle: sana borçlu olanlar görür.
payment-method-masked = { $last } ile biten { $kind }
friends-to-check = Kontrol edilecek
friends-code-changed-row = Kodu değişti
friends-own-code = Güvenlik kodun
friends-own-code-hint = Arkadaşların sayfanı açınca bu kodu görür. Onlardaki kodla aynıysa gerçekten seni davet ediyorlar.
friends-received = Gelen
friends-received-on = { $date } tarihinde geldi
friends-pending = Beklemede
friends-from-project = Bir projeden
friends-accept-label = { $email } isteğini kabul et
friends-decline-label = { $email } isteğini reddet
friends-send = Gönder
friends-sent-hint = Henüz hesabı yok mu? Haber ver: mesaj onu bu adresle kaydolmaya davet eder.
friends-add-shares = Bu kişi adını ve adresini görecek: { $name }, { $email }
friends-shared-projects = Ortak projeler
friends-shared-count = { $count ->
    [one] { $count } ortak proje
   *[other] { $count } ortak proje
}
friends-shared-all = Tümünü göster
friends-name-pending = Henüz ad yok
settings-name-title = Adın
name-shared-hint = Arkadaşların bu adı görür
name-not-shown = Bu ad gösterilemiyor. Değiştir.
friends-mail-checkbox = Ayrıca e-postayla davet gönder
friends-mail-helper = E-posta uçtan uca şifreli değildir ve hizmet sağlayıcımız tarafından işlenir. Adresin gönderilen e-postada görünür.
friends-mail-learn-more = Daha fazla bilgi
friends-sent-mail-hint = Bu adres yakın zamanda davet almadıysa veya davetleri reddetmediyse Counted ona bir e-posta gönderir.
friends-sent-private-hint = Hiçbir şey şifrelemenin dışına çıkmadı.
friends-add-another = Başka birini ekle
unsubscribe-title = Davet e-postaları
unsubscribe-body = Counted'ın bu adrese gönderdiği tüm davet e-postaları durdurulsun mu? Arkadaşların seni yine uygulamada davet edebilir.
unsubscribe-kept = Bu tercihe uyulması için Counted adresin yalnızca bir parmak izini saklar, adresin kendisini asla.
unsubscribe-confirm = Bana asla davet e-postası gönderilmesin
unsubscribe-done = Tamam. Counted bu adrese bir daha davet e-postası göndermeyecek.
friends-their-code = Onun güvenlik kodu
friends-code-compare-hint = Birlikte okuyun. O da Arkadaşlar sayfasının en üstünde aynı kodu görmeli.
friends-no-key-hint = Henüz hazır değil: anahtarı, Counted'ı bir sonraki açışında oluşturulur. O zamana kadar onu davet edemezsin.
friends-remove-row = Arkadaşlarımdan çıkar
friends-new-code = Yeni kod
friends-key-changed-hint-short = Bu kodu birlikte, bu uygulamanın dışında kontrol edin. O zamana kadar onunla davetler engellidir.
friends-kem-changed-title = Anahtarı değiştirildi
friends-kem-changed-body = Anahtarının kuantum sonrası kısmı değişti, ama kodu değişmedi. Bir hesabı güvenceye almak ikisini de değiştirir, yani biri bu anahtarı değiştirmiş olabilir. Onunla davetler engelli kalır.
friends-kem-changed-hint = Onu çıkarıp yeni bir istek gönderebilirsin: anahtarı yeniden sabitlenir.
friends-key-unsigned-body = Anahtarları koduyla eşleşmiyor. Onunla davetler engelli kalır.
friends-compare-again = Yeniden karşılaştır
friends-verified = Doğrulandı
friends-verified-hint = Her anahtar değişikliğinde yeniden karşılaştırman istenir.
friends-qr = QR kodu
friends-qr-scan = QR kodunu tara
friends-qr-match = Kodlar eşleşiyor
friends-qr-mark = Doğrulandı olarak işaretle
friends-qr-mismatch = Kodlar farklı
friends-qr-none = Kod bulunamadı
friends-pending-sheet = İstek gönderildi, beklemede.
friends-withdraw-row = İsteği iptal et
friends-empty-title = Henüz arkadaş yok
friends-empty-body = E-postayla birini ekle, sonra bağlantı paylaşmadan onu bir projeye davet et.
friends-requests-empty-title = İstek yok
friends-requests-empty-body = Aldığın ve gönderdiğin istekler burada görünür.
friends-code-hidden = Kodun gizli.
friends-code-hidden-body = Hesabın için gönderilen bir anahtar bu cihazla eşleşmiyor. Davetler burada kapalı.

### Link preview

share-preview-title = Counted'daki harcamalarımız
share-preview-description = Harcamaları ve kimin kime ne borçlu olduğunu görmek için bağlantıyı aç. Hesap gerekmez, cihazında şifrelenir.

### Currency names

currency-EUR = Euro
currency-AED = Birleşik Arap Emirlikleri dirhemi
currency-AFN = Afganistan afganisi
currency-ALL = Arnavutluk leki
currency-AMD = Ermenistan dramı
currency-AOA = Angola kvanzası
currency-ARS = Arjantin pesosu
currency-AUD = Avustralya doları
currency-AWG = Aruba florini
currency-AZN = Azerbaycan manatı
currency-BAM = Konvertibl Bosna Hersek markı
currency-BBD = Barbados doları
currency-BDT = Bangladeş takası
currency-BHD = Bahreyn dinarı
currency-BIF = Burundi frangı
currency-BMD = Bermuda doları
currency-BND = Brunei doları
currency-BOB = Bolivya bolivyanosu
currency-BRL = Brezilya reali
currency-BSD = Bahama doları
currency-BTN = Butan ngultrumu
currency-BWP = Botsvana pulası
currency-BYN = Belarus rublesi
currency-BZD = Belize doları
currency-CAD = Kanada doları
currency-CDF = Kongo frangı
currency-CHF = İsviçre frangı
currency-CLP = Şili pesosu
currency-CNY = Çin yuanı
currency-COP = Kolombiya pesosu
currency-CRC = Kosta Rika kolonu
currency-CUP = Küba pesosu
currency-CVE = Cape Verde esküdosu
currency-CZK = Çek korunası
currency-DJF = Cibuti frangı
currency-DKK = Danimarka kronu
currency-DOP = Dominik pesosu
currency-DZD = Cezayir dinarı
currency-EGP = Mısır lirası
currency-ERN = Eritre nakfası
currency-ETB = Etiyopya birri
currency-FJD = Fiji doları
currency-FKP = Falkland Adaları lirası
currency-GBP = İngiliz sterlini
currency-GEL = Gürcistan larisi
currency-GHS = Gana sedisi
currency-GIP = Cebelitarık lirası
currency-GMD = Gambiya dalasisi
currency-GNF = Gine frangı
currency-GTQ = Guatemala quetzalı
currency-GYD = Guyana doları
currency-HKD = Hong Kong doları
currency-HNL = Honduras lempirası
currency-HTG = Haiti gurdu
currency-HUF = Macar forinti
currency-IDR = Endonezya rupisi
currency-ILS = Yeni İsrail şekeli
currency-INR = Hindistan rupisi
currency-IQD = Irak dinarı
currency-IRR = İran riyali
currency-ISK = İzlanda kronu
currency-JMD = Jamaika doları
currency-JOD = Ürdün dinarı
currency-JPY = Japon yeni
currency-KES = Kenya şilini
currency-KGS = Kırgızistan somu
currency-KHR = Kamboçya rieli
currency-KMF = Komorlar frangı
currency-KPW = Kuzey Kore wonu
currency-KRW = Güney Kore wonu
currency-KWD = Kuveyt dinarı
currency-KYD = Cayman Adaları doları
currency-KZT = Kazakistan tengesi
currency-LAK = Laos kipi
currency-LBP = Lübnan lirası
currency-LKR = Sri Lanka rupisi
currency-LRD = Liberya doları
currency-LSL = Lesotho lotisi
currency-LYD = Libya dinarı
currency-MAD = Fas dirhemi
currency-MDL = Moldova leyi
currency-MGA = Madagaskar ariarisi
currency-MKD = Makedonya dinarı
currency-MMK = Myanmar kyatı
currency-MNT = Moğolistan tugriki
currency-MOP = Makao patakası
currency-MRU = Moritanya ugiyası
currency-MUR = Mauritius rupisi
currency-MVR = Maldiv rufiyaası
currency-MWK = Malavi kvaçası
currency-MXN = Meksika pesosu
currency-MYR = Malezya ringgiti
currency-MZN = Mozambik metikali
currency-NAD = Namibya doları
currency-NGN = Nijerya nairası
currency-NIO = Nikaragua kordobası
currency-NOK = Norveç kronu
currency-NPR = Nepal rupisi
currency-NZD = Yeni Zelanda doları
currency-OMR = Umman riyali
currency-PAB = Panama balboası
currency-PEN = Peru solü
currency-PGK = Papua Yeni Gine kinası
currency-PHP = Filipinler pesosu
currency-PKR = Pakistan rupisi
currency-PLN = Polonya zlotisi
currency-PYG = Paraguay guaranisi
currency-QAR = Katar riyali
currency-RON = Romen leyi
currency-RSD = Sırp dinarı
currency-RUB = Rus rublesi
currency-RWF = Ruanda frangı
currency-SAR = Suudi Arabistan riyali
currency-SBD = Solomon Adaları doları
currency-SCR = Seyşeller rupisi
currency-SDG = Sudan lirası
currency-SEK = İsveç kronu
currency-SGD = Singapur doları
currency-SHP = Saint Helena lirası
currency-SLE = Sierra Leone leonesi
currency-SOS = Somali şilini
currency-SRD = Surinam doları
currency-SSP = Güney Sudan lirası
currency-STN = Sao Tome ve Principe dobrası
currency-SVC = El Salvador Kolonu
currency-SYP = Suriye lirası
currency-SZL = Svaziland lilangenisi
currency-THB = Tayland bahtı
currency-TJS = Tacikistan somonisi
currency-TMT = Türkmenistan manatı
currency-TND = Tunus dinarı
currency-TOP = Tonga paʻangası
currency-TRY = Türk lirası
currency-TTD = Trinidad ve Tobago doları
currency-TWD = Yeni Tayvan doları
currency-TZS = Tanzanya şilini
currency-UAH = Ukrayna grivnası
currency-UGX = Uganda şilini
currency-USD = ABD doları
currency-UYU = Uruguay pesosu
currency-UZS = Özbekistan somu
currency-VES = Venezuela bolivarı
currency-VND = Vietnam dongu
currency-VUV = Vanuatu vatusu
currency-WST = Samoa talası
currency-XAF = Orta Afrika CFA frangı
currency-XCD = Doğu Karayip doları
currency-XCG = Caribbean Guilder
currency-XOF = Batı Afrika CFA frangı
currency-XPF = CFP frangı
currency-YER = Yemen riyali
currency-ZAR = Güney Afrika randı
currency-ZMW = Zambiya kvaçası
currency-ZWG = Zimbabwe Gold
badges-title = Rozetlerim
badges-row-count = { $earned } / { $total }
badges-collection = Koleksiyonum
badges-family-discovery = Keşif
badges-family-security = Güvenlik
badges-family-together = Birlikte
badges-family-personal = Harcamalarım
badges-show = Rozetleri göster
badges-show-hint = Koleksiyon ve "Rozet kazanıldı" mesajları
badges-private = Bu rozetleri senden başka kimse görmez. Cihazında hesaplanır ve hiçbir şeyin kilidini açmaz.
badges-earned-toast = Rozet kazanıldı: { $name }.
badges-earned-on = { $date } tarihinde kazanıldı
badges-locked = Henüz kazanılmadı
badge-premier-ticket = İlk fiş
badge-premier-ticket-how = Bir harcamayı doldurmak için fiş tara.
badge-touriste = Turist
badge-touriste-how = Projenin para biriminden farklı bir para biriminde harcama ekle, örneğin Harcamalarım içinde.
badge-recurrent = Tekrarlayan
badge-recurrent-how = Tekrarlayan bir harcama oluştur.
badge-demenagement = Taşınma
badge-demenagement-how = Tricount'tan bir proje içe aktar.
badge-archiviste = Arşiv
badge-archiviste-how = Bir projeyi CSV ya da JSON olarak dışa aktar.
badge-hors-ligne = Çevrimdışı
badge-hors-ligne-how = Bir projeyi bağlantı olmadan değiştir: değişiklik tekrar çevrimiçi olduğunda gönderilir.
badge-sur-mesure = Sana özel
badge-sur-mesure-how = Kendi kategorini oluştur.
badge-cle-de-secours = Yedek anahtar
badge-cle-de-secours-how = Kurtarma anahtarını kaydet: şifreni unutursan projelerini geri getirir.
badge-code-verifie = Kod doğrulandı
badge-code-verifie-how = Anahtar değişikliğinden sonra bir arkadaşının güvenlik kodunu onayla.
badge-cle-changee = Anahtar değişti
badge-cle-changee-how = Bir projenin ilk anahtarını değiştir.
badge-a-plusieurs = Kalabalık
badge-a-plusieurs-how = Biri kendi hesabıyla projelerinden birine katılır.
badge-premier-ami = İlk arkadaş
badge-premier-ami-how = Birini arkadaş olarak ekle.
badge-coordonnees-partagees = Bilgiler paylaşıldı
badge-coordonnees-partagees-how = Arkadaşlarınla bir ödeme yöntemi paylaş.
badge-premier-budget = İlk bütçe
badge-premier-budget-how = Harcamalarım içinde bir bütçe belirle.
badge-budget-tenu = Bütçeye uyuldu
badge-budget-tenu-how = Harcamalarım içinde tam bir ay boyunca tüm bütçelerinin altında kal.
badges-shown = Gösterilen rozet
badges-shown-none = Yok
badges-shown-hint = Paylaşılan projelerindeki diğer üyeler görür. Varsayılan olarak yok.
badge-premiere-heure = İlk günden
badge-premiere-heure-how = Hesap 1 Ocak 2027'den önce oluşturuldu.
badge-anniversaire = Yıl dönümü
badge-anniversaire-how = Counted'daki yıllar: { $years }
badge-shown-note = Birinin ne kadar güvenilir olduğu hakkında hiçbir şey söylemez ve projede hiçbir hak vermez.
members-title = Üyeler
members-hint = Ayrıntıları görmek için bir rozete dokun.
members-add = Ekle
members-share-link = Bağlantıyı paylaş
members-add-confirm = { $count } ekle
members-added = { $count ->
    [one] Üye eklendi
   *[other] { $count } üye eklendi
}
members-add-friend = Arkadaş

# First project (docs/plans/onboarding-ux.md)
onboarding-question = Nereden başlayalım?
onboarding-share = Arkadaşlarla paylaş
onboarding-track = Harcamalarımı takip et
personal-signedout-title = Harcamaların, sadece sana özel
personal-signedout-line = Ücretsiz, şifreli bir hesapta.
personal-signedout-login = Zaten hesabım var
me-sign-in-title = Yeniden giriş yap
me-sign-in-line = Harcamalarını bu cihazda açmak için.
me-restart = Baştan başla
add-project-currency-fixed = Oluştururken sabitlenir.
add-project-next = İleri
add-project-people-title = Katılımcılar
add-project-me-placeholder = Adın
participants-with = Birlikte
participants-guest-name = Ad
participants-from-friends = Arkadaşlarımdan
project-invite-title = Katılımcıları davet et

santa-title-tag = Ücretsiz Secret Santa yılbaşı çekilişi, e-postasız · Counted
santa-meta-description = Yılbaşı hediyeleşmeni 2 dakikada düzenle: hesapsız ve e-postasız ücretsiz Secret Santa çekilişi, kaçınılacak ikililer ve kişi başı bir bağlantı.
santa-h1 = Secret Santa organizatörü
santa-subtitle = Ücretsiz isim çekilişi, 2 dakikada.
santa-chip-no-email = E-posta yok
santa-chip-no-account = Hesap yok
santa-chip-nothing-stored = Hiçbir şey saklanmaz
santa-app-link = Uygulama
santa-step-event = 1 · Etkinlik
santa-step-people = 2 · Katılımcılar
santa-step-draw = 3 · Çekiliş
santa-event-name = Ad
santa-event-name-placeholder = Aileyle yılbaşı
santa-event-date = Tarih
santa-event-budget = Bütçe
santa-event-budget-placeholder = 500 ₺
santa-rules = Herkes için kurallar
santa-optional = (isteğe bağlı)
santa-rule-main = El yapımı
santa-rule-occasion = İkinci el de olur
santa-rule-devine = Kimin ne verdiğini tahmin et
santa-rule-emballage = Yeniden kullanılabilir ambalaj
santa-rule-mot = Küçük bir not ekle
santa-rule-other = Başka bir şey? (ör. tema: retro)
santa-next = İleri
santa-back = Geri
santa-local-note = Hiçbir şey tarayıcından çıkmaz: çekiliş senin cihazında yapılır.
santa-organiser-in = Ben de katılıyorum
santa-organiser-name = Adın
santa-me = (ben)
santa-add-person = Bir ad ekle
santa-add = Ekle
santa-remove = Kaldır: { $name }
santa-pairs = Kaçınılacak ikililer
santa-pairs-hint = Bu iki kişi birbirini çekmez.
santa-pair = { $a } ve { $b }
santa-pair-add = Ekle
santa-pair-remove = Bu ikiliyi kaldır
santa-min-people = En az { $count } kişi.
santa-problem-event = Etkinliğe bir ad ver.
santa-problem-name = Bir ad eksik.
santa-problem-few = En az 4 kişi gerekli.
santa-problem-many = En fazla 50 kişi.
santa-problem-same = İki kişinin adı aynı.
santa-problem-no-draw = Çekiliş mümkün değil: kaçınılacak bir ikiliyi kaldır.
santa-kind = Ne tür bir çekiliş?
santa-kind-secret = Gizli
santa-kind-revealed = Her şey açık
santa-per-person = Herkesin hediye vereceği kişi sayısı
santa-one-person = 1 kişi
santa-two-people = 2 kişi
santa-summary = { $count } kişi
santa-draw = Çekilişi yap
santa-drawn = Çekiliş yapıldı
santa-drawn-text = Çekiliş tamamlandı, şimdi herkese kendi bağlantısını gönderebilirsin.
santa-see-mine = Benimkini gör
santa-share = Paylaş
santa-copy = Bağlantıyı kopyala: { $name }
santa-sent = Gönderildi
santa-copied = Bağlantı kopyalandı.
santa-links-note = Bağlantılar bu tarayıcıda kalır. Tekrar göndermek için bu sayfaya geri dön.
santa-redraw = Yeniden çek
santa-redraw-warning = Önceden gönderilen bağlantılar eski çekilişi gösterir. Onaylamak için tekrar dokun.
santa-new = Yeni çekiliş
santa-share-message = { $name }, “{ $event }” Secret Santa için bağlantın burada. Açılmazsa tarayıcında aç.
santa-you-give = { $name }, hediye vereceğin kişi
santa-and = { $a } ve { $b }
santa-keep-secret = Sır olarak sakla! Bu bağlantı senin, kimseye iletme.
santa-all-pairs = Kim kime hediye veriyor
santa-cta-title = Yemek hesabını mı bölüşüyorsunuz?
santa-cta-text = Hesabı Counted tutar.
santa-cta = Keşfet
santa-organise-mine = Kendi çekilişimi düzenle
santa-bad-link = Bu bağlantı eksik. Organizatörden tekrar iste.
santa-how = Nasıl çalışır
santa-how-1-title = İsimleri ekle
santa-how-1 = Gerekirse kaçınılacak ikilileri de. En az 4 kişi.
santa-how-2-title = Çekilişi yap
santa-how-2 = Gizli ya da her şey açık. Herkes 1 veya 2 kişiye hediye alır.
santa-how-3-title = Bağlantıları gönder
santa-how-3 = WhatsApp, SMS ya da istediğin başka bir yolla. Herkes yalnızca kendininkini görür.
santa-faq = Sorular
santa-faq-email-q = E-posta adresi gerekiyor mu?
santa-faq-email-a = Hayır. Bağlantıları istediğin mesajlaşma uygulamasıyla kendin gönderirsin.
santa-faq-organiser-q = Organizatör de katılabilir mi?
santa-faq-organiser-a = Evet. Ekranı ona yalnızca kendi sonucunu gösterir.
santa-faq-seen-q = Çekilişimizden ne görüyorsunuz?
santa-faq-seen-a = Hiçbir şey. Çekiliş tarayıcında yapılır ve her sonuç bağlantının içinde taşınır, sunucumuz bu bağlantıyı hiçbir zaman almaz.
santa-faq-lost-q = Bağlantıları kaybedersem ne olur?
santa-faq-lost-a = Çekilişi yapan tarayıcıda 30 gün kalırlar. Aksi halde çekilişi yeniden yap.
santa-pair-start = Kaçınılacak bir ikili
santa-you = (sen)
santa-intro = Hediyeleşmenin çekilişini 2 dakikada yap. Herkes kendi bağlantısını alır ve kime hediye vereceğini öğrenir.
santa-tick-free = Ücretsiz, hesap yok, e-posta adresi yok
santa-tick-pairs = Kaçınılacak ikililer: bir çift birbirini asla çekmez
santa-tick-private = Çekiliş tarayıcında yapılır: hiçbir şey görmeyiz
santa-banner-title = Yılbaşı yemeğinde hesap bölünecek mi?
santa-banner-text = Counted arkadaşlar arasındaki hesapları böler. Şifreli, ücretsiz.
santa-banner-cta = Counted'ı keşfet
santa-nav-features = Özellikler
santa-nav-guides = Rehberler
santa-nav-help = Yardım
santa-open-app = Uygulamayı aç
santa-copied-mark = Kopyalandı
santa-copy-short = Kopyala
widget-pick = Bir proje seç
widget-pick-action = Seç
widget-gone = Proje yok
widget-new-month = Yeni ay
widget-open = Aç
widget-sheet-title = Widget
widget-hide-amounts = Tutarları gizle
widget-amounts-hidden = Tutarlar gizli
widget-you = Sen
widget-pays-next = öder
widget-more =
    { $count ->
        [one] +{ $count } kişi daha
       *[other] +{ $count } kişi daha
    }
widget-owes-you = { $name } sana borçlu
widget-you-owe = Borçlusun: { $name }
widget-list-empty = Proje yok
widget-label-balance = Proje bakiyesi
widget-label-list = Projelerim
app-fault-title = Counted artık yanıt vermiyor
app-fault-reload = Yeniden yükle
boot-old-title = Bu tarayıcı Counted için çok eski
boot-old-continue = Yine de devam et
engine-old-title = Counted’ı kullanmak için Android System WebView’u güncelle
error-certificate = Güvenli bağlantı kurulamıyor. Telefonunun tarih ve saatini kontrol et veya başka bir ağ dene.
undo = Geri al
category-group-with = Şununla grupla…
category-group-title = “{ $name }” kategorisini grupla
category-group-confirm = Grupla
category-group-joined = “{ $name }”, “{ $parent }” ile sayılıyor
category-group-count =
    { $count ->
        [one] { $count } kategori
       *[other] { $count } kategori
    }
category-group-head = ana
category-group-about = Gruplama hakkında
category-group-about-body = Kategoriler yalnızca istatistiklerde gruplanır. Projeler adlarını korur.
category-group-separate = Ayır
category-group-separate-name = “{ $name }” kategorisini ayır
category-group-separate-all = Tümünü ayır
category-group-separated = “{ $name }” ayrıldı
category-group-separated-all =
    { $count ->
        [one] { $count } kategori ayrıldı
       *[other] { $count } kategori ayrıldı
    }
category-group-counted = “{ $name }” ile sayılıyor
category-group-counted-title = Tüm projeler’de şununla sayılır
category-group-only-you = Bunu yalnızca sen görürsün
charts-own-projects =
    { $count ->
        [one] { $count } proje
       *[other] { $count } proje
    }
bulk-select = Seç
bulk-selected = { $count } seçildi
bulk-all = Tümü
bulk-none = Hiçbiri
bulk-category-title = Kategori · { $count }
bulk-category-done =
    { $count ->
        [one] { $count } harcama · { $category }
       *[other] { $count } harcama · { $category }
    }
