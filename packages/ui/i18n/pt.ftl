# Português. Completo exceto os textos legais (legal-, terms-, privacy-), que só existem em inglês
# e francês e recorrem a en.ftl mensagem a mensagem.

### Common

loading = A carregar…
cancel = Cancelar
discard-title = Descartar as alterações?
discard-message = O que escreveste vai perder-se.
discard = Descartar
retry = Tentar novamente
delete = Eliminar
back = Voltar
language = Idioma
theme = Tema
theme-light = Claro
theme-dark = Escuro
theme-system = Sistema
theme-hint-device = Guardado apenas neste dispositivo.
theme-hint-system = Segue o aspeto deste dispositivo.

### Navigation

nav-main = Navegação principal
nav-projects = Projetos
nav-charts = Estatísticas
nav-settings = Definições
nav-personal = Pessoal
nav-friends-requests = { $count ->
    [one] { $count } pedido
   *[other] { $count } pedidos
}
nav-friends-codes = { $count ->
    [one] { $count } código por verificar
   *[other] { $count } códigos por verificar
}
settings-waiting = por terminar
dock-notice-title = A barra inferior está a mudar
dock-notice-personal = Separador Pessoal
dock-notice-friends = Separador Amigos
dock-notice-charts = No topo de Projetos e de cada projeto
dock-notice-settings = No canto superior direito de Projetos

### Connectivity

offline-banner = Offline
offline-pending =
    { $count ->
        [one] { $count } pendente
       *[other] { $count } pendentes
    }

sync-conflict-edit = Conflito: não foi possível editar «{ $name }» (elemento eliminado). Ignorado.
sync-conflict-other = Conflito: a operação sobre «{ $name }» falhou (elemento eliminado). Ignorada.
sync-error = Erro de sincronização: { $reason }
sync-held = A alteração a «{ $name }» não pôde ser enviada. Fica neste dispositivo.
sync-held-unnamed = Uma alteração não pôde ser enviada. Fica neste dispositivo.
sync-storage-full = O armazenamento deste dispositivo está cheio: a sincronização parou. As tuas alterações ficam aqui e serão enviadas mais tarde.
queue-not-saved = Não foi possível guardar esta alteração neste dispositivo. Nada foi alterado.
unsent-title = Alterações por enviar
unsent-row-hint = Estas alterações não podem ser enviadas a partir deste dispositivo por agora. Ficam aqui até poderem ser enviadas ou até as descartares.
unsent-body = Toca numa alteração para a descartar.
unsent-body-choice = Toca numa alteração para a ver ou descartar.
unsent-unnamed = Alteração sem nome
unsent-discard-title = Descartar esta alteração?
unsent-discard-message = Será apagada deste dispositivo e nunca será enviada.
unsent-discard-failed = Não foi possível descartar esta alteração: o armazenamento deste dispositivo está cheio.
choice-toast = A tua alteração a «{ $name }» não pôde ser enviada: espera pela tua escolha.
choice-toast-unnamed = Uma alteração não pôde ser enviada: espera pela tua escolha.
choice-badge = Falta a tua escolha
choice-unsent-waiting = À espera da tua escolha
choice-unsent-discard-only = Só pode ser descartada
choice-kind-edit = Alteração de uma despesa
choice-kind-delete = Eliminação de uma despesa
choice-kind-add = Nova despesa
choice-kind-project = Alteração do projeto
choice-conflict-title = O que queres manter?
choice-conflict-body = A mesma coisa foi alterada no projeto antes de a tua alteração poder ser enviada. Para cada parte, escolhe o que manténs. Até lá, a tua alteração fica neste dispositivo.
choice-part-money = Valor e divisão
choice-part-project = Nome e descrição
choice-part-newer = Esta parte não pode ser mostrada aqui. Atualiza a app para escolheres.
choice-theirs = Agora no projeto
choice-theirs-by = Alterado por { $name }
choice-mine = A tua alteração
choice-keep-mine = Manter a minha
choice-keep-theirs = Manter a do projeto
choice-keep-theirs-hint = A tua alteração nesta parte será descartada.
choice-pick-each = Para cada parte, escolhe o que manténs.
choice-apply = Aplicar as minhas escolhas
choice-discard-mine = Descartar a minha alteração
choice-changed-again = Esta despesa voltou a ser alterada no projeto desde a tua escolha. Escolhe de novo.
choice-gone-title = Esta despesa foi eliminada
choice-gone-body = Foi eliminada antes de a tua alteração poder ser enviada, e continua eliminada. Se ainda precisares dela, copia o que tinhas introduzido ou adiciona uma nova despesa.
choice-gone-new-title = Não foi possível adicionar esta despesa
choice-gone-new-body = O projeto foi eliminado, ou já não fazes parte dele. Se ainda precisares da despesa, copia o que tinhas introduzido.
choice-gone-project-title = Este projeto foi eliminado
choice-gone-project-body = Foi eliminado antes de a tua alteração poder ser enviada, e continua eliminado. Eis o projeto tal como este dispositivo o viu, com a tua alteração.
choice-entered = O que tinhas introduzido
choice-copy-all = Copiar tudo
choice-copy-value = Copiar este valor
choice-discard = Descartar esta alteração
choice-remove-title = Esta despesa foi alterada
choice-remove-body = Foi alterada no projeto antes de a tua eliminação poder ser enviada. Eis a despesa tal como está agora.
choice-remove-keep = Manter a despesa
choice-remove-anyway = Eliminar mesmo assim
choice-remove-confirm-title = Eliminar esta despesa?
choice-remove-confirm-body = Esta eliminação espera pela tua confirmação. Eis a despesa tal como está agora.
choice-move-body = Foi alterada no projeto antes de o teu pedido para a mover poder ser enviado. Nada foi movido. Eis a despesa tal como está agora. Se a moveres mesmo assim, essa alteração perde-se.
choice-move-cancel = Não mover
choice-move-anyway = Mover mesmo assim
choice-moved-body = Foi copiada para «{ $project }» e depois alterada aqui antes de ser retirada deste projeto. Por agora está nos dois projetos. Eis a deste projeto tal como está agora. Se a moveres mesmo assim, essa alteração perde-se.
choice-part-status = Estado
choice-on-device = Neste dispositivo
choice-on-device-body = Esta alteração espera pela tua confirmação. Para cada parte, escolhe o que manténs. Até lá, a tua alteração fica neste dispositivo.
choice-unreadable-expense = De momento não é possível verificar esta despesa. Tenta de novo quando estiveres ligado.
choice-unreadable-project = De momento não é possível verificar este projeto. Tenta de novo quando estiveres ligado.
choice-nothing-left = Já não havia nada para descartar: esta alteração já foi enviada ou descartada.

### Errors

error-network = Não foi possível contactar o servidor. Verifica a tua ligação à internet.
error-rate-limited = O servidor está ocupado. Tenta novamente daqui a pouco.
error-generic = Ocorreu um erro. Tenta novamente.

error-invalid-email = Este endereço de e-mail não é válido.
error-invalid-password = Esta palavra-passe não é válida.
error-password-too-short = A palavra-passe tem de ter pelo menos 12 caracteres.
error-client-outdated = Esta versão da aplicação está desatualizada. Atualiza-a para iniciar sessão.
error-invalid-link = Este link não é válido.
error-batch-too-large = Demasiados elementos de uma só vez.
error-payers-required = Seleciona pelo menos uma pessoa que pagou.
error-debtors-required = Seleciona pelo menos uma pessoa que deve.
error-duplicate-participant = Um participante aparece duas vezes do mesmo lado.
error-participant-not-in-project = Este participante não faz parte deste projeto.
error-too-many-participants = Demasiados participantes para uma só despesa.
error-invalid-credentials = E-mail ou palavra-passe incorretos.
error-unauthenticated = Inicia sessão para fazer isso.
error-email-not-verified = O teu endereço de e-mail ainda não foi verificado.
error-claim-proof-invalid = Este dispositivo não tem a chave do projeto, por isso não pode reivindicar um participante. Abre novamente o link de partilha.
error-project-not-found = Este projeto já não existe.
error-expense-not-found = Esta despesa já não existe.
error-storage-full = O armazenamento está cheio: não foi possível guardar a chave deste projeto neste dispositivo. Guarda o link de partilha.
error-user-not-found = Este participante já não existe.
error-tricount-not-found = Tricount não encontrado, ou a sua API devolveu um erro.
error-too-many-members = Este projeto atingiu o limite de participantes.
error-user-has-payments = Este participante tem despesas no projeto e não pode ser removido.
error-resend-cooldown = Aguarda 60 segundos antes de pedir outro e-mail.

### Auth

field-email = E-mail
field-email-placeholder = tu@exemplo.pt
field-password = Palavra-passe
field-name = Nome
field-name-placeholder = João Silva

login-title = Iniciar sessão
login-submit = Iniciar sessão
login-submitting = A iniciar sessão…
login-password-placeholder = A tua palavra-passe
login-no-account = Ainda não tens conta?
login-unverified = O teu e-mail ainda não foi verificado. Consulta a tua caixa de entrada ou pede um novo link.
login-maybe-unverified = Acabaste de te registar? Verifica primeiro o teu endereço com o link que te enviámos, ou envia-o de novo.
login-resend = Enviar novamente o link de verificação
login-resending = A enviar…
login-resend-sent = E-mail enviado - consulta a tua caixa de entrada.

register-submit = Criar uma conta
register-submitting = A criar…
register-have-account = Já tens conta?
register-password-placeholder = Pelo menos 12 caracteres
register-password-warning = Aponta a tua palavra-passe: nunca a vemos e não ta podemos devolver.
register-check-email-title = Consulta o teu e-mail
register-email-sent = E-mail enviado
register-email-sent-hint = Clica no link que recebeste para ativar a tua conta.
register-not-received-prefix = Não chegou? Verifica o spam ou
register-sign-in-link = inicia sessão
register-not-received-suffix = para enviar o link novamente.
register-terms-prefix = Ao criar uma conta aceitas os
register-terms-link = termos de utilização
register-terms-and = e a nossa
register-privacy-link = política de privacidade
register-invited-title = Um pedido de partilha está à tua espera
register-invited-body = Cria a tua conta com o endereço que recebeu o convite: o pedido vai aparecer lá.
register-email-from-link = Preenchido a partir do link: confirma que é o teu endereço.
register-perks-title = Com uma conta
register-perk-friends = Os amigos adicionam-te com o teu endereço
register-perk-payment = Partilha os teus dados de pagamento num toque
register-continue-without = Continuar sem conta
register-continue-without-hint = O pedido espera 30 dias: cria uma conta com este endereço quando quiseres.

settings-title = Definições
settings-preferences = Preferências
settings-preferences-local = Guardadas neste dispositivo.
settings-preferences-synced = Sincronizadas com a tua conta, cifradas.
settings-anonymous-title = Não tens sessão iniciada
settings-upsell-title = Os seus projetos, em todos os dispositivos
settings-upsell-free = Grátis

account-logout = Terminar sessão
account-logging-out = A terminar sessão…
account-delete-title = Eliminar a minha conta
account-delete-confirm-title = Eliminar a conta
account-delete-confirm-message = A tua conta, as tuas sessões e a lista dos teus projetos serão eliminadas definitivamente. Sem a tua palavra-passe, os dados cifrados de um projeto partilhado deixam de ser legíveis para ti - esta ação é irreversível.
erase-device-title = Apagar este dispositivo?
erase-device-body = Os projetos, as suas chaves e a cache deste dispositivo serão apagados e depois a sessão será terminada. Os teus projetos ficam na tua conta: inicia sessão de novo para os recuperares.
erase-device-checking = A verificar se os teus projetos estão na tua conta…
erase-device-pending = Alterações por enviar: { $count }. Volta a ligar-te à internet e tenta de novo.
erase-device-pending-unsent = Alterações que não podem ser enviadas: { $count }. Descarta-as em «Alterações por enviar» e tenta de novo.
erase-device-unreachable = Não foi possível verificar se os teus projetos estão na tua conta. Verifica a ligação à internet e tenta de novo.
erase-device-at-risk = Estes projetos não estão na tua conta e vão perder-se. Para os manter, cancela e copia primeiro o link de cada um:
erase-device-unconfirmed = Um projeto criado neste dispositivo não foi confirmado pelo servidor. Se existir, só este dispositivo tem a sua chave, e ao apagar perde-se para sempre.
erase-device-unconfirmed-other-account = Foi criado com outra conta: para o manteres, inicia sessão primeiro com essa conta.
erase-device-unfinished = A proteção não terminou: depois de apagado, este dispositivo já não a poderá terminar.
erase-device-confirm = Apagar e terminar sessão
erase-device-confirm-anyway = Apagar mesmo assim
erase-device-erasing = A apagar…

settings-payment-methods = Dados de pagamento
payment-method-kind = Método
payment-method-kind-other = Outro
payment-method-label = Nome
payment-method-label-placeholder = Conta principal
payment-method-value = Dados
payment-method-value-placeholder = IBAN, número de telefone, nome de utilizador…
payment-method-add = Adicionar
payment-method-deleted = Método de pagamento eliminado.
payment-method-value-required = Preenche os dados de cada método de pagamento, ou remove-o.
payment-method-label-required = Dá um nome ao teu método personalizado.
payment-method-too-long = É demasiado longo - encurta-o.
payment-method-invalid-characters = Remove as quebras de linha ou os caracteres invisíveis.
payment-method-limit = Podes guardar até { $max } métodos de pagamento.
payment-methods-saved = Dados de pagamento guardados.
payment-methods-offline = Tens de estar online para guardar os teus dados de pagamento.
payment-methods-stale = Os teus dados de pagamento foram alterados noutro dispositivo. Foram recarregados - tenta novamente.
payment-methods-key-missing = Inicia sessão novamente para gerir os teus dados de pagamento.

verify-email-checking = A verificar o teu e-mail…
verify-email-welcome = E-mail verificado - bem-vindo ao Counted!
verify-email-request-waiting = E-mail verificado. Um pedido de partilha está à tua espera.
verify-email-back-to-login = Voltar ao início de sessão
verify-email-intro = Introduz a tua palavra-passe para confirmares que este endereço é teu.
verify-email-submit = Verificar o meu endereço
verify-email-link-damaged = Este link parece incompleto. Abre-o de novo a partir do e-mail ou copia-o inteiro para o teu navegador.
verify-email-link-dead = Este link já não funciona. Pode ter expirado (os links valem 24 horas) ou ter sido substituído por um registo mais recente. Abre o e-mail mais recente ou recebe um novo link abaixo.
verify-email-new-link = Receber um novo link

### Project status

project-archive = Arquivar
project-sheet-invite = Convidar
project-sheet-recurring = Recorrentes
project-sheet-edit = Editar projeto
project-sheet-close = Encerrar projeto
project-sheet-archive = Arquivar projeto
project-sheet-reopen = Reabrir projeto
project-sheet-unarchive = Desarquivar projeto
project-sheet-leave = Sair do projeto

### Dates

date-long = { $day } de { $month } de { $year }

month-1 = janeiro
month-2 = fevereiro
month-3 = março
month-4 = abril
month-5 = maio
month-6 = junho
month-7 = julho
month-8 = agosto
month-9 = setembro
month-10 = outubro
month-11 = novembro
month-12 = dezembro

month-short-1 = Jan
month-short-2 = Fev
month-short-3 = Mar
month-short-4 = Abr
month-short-5 = Mai
month-short-6 = Jun
month-short-7 = Jul
month-short-8 = Ago
month-short-9 = Set
month-short-10 = Out
month-short-11 = Nov
month-short-12 = Dez

### Actions

add = Adicionar
create = Criar
creating = A criar…
edit = Editar
duplicate = Duplicar
leave = Sair
close = Fechar
paste = Colar
join = Entrar
import = Importar
importing = A importar…
field-description = Descrição
field-optional = Opcional

### Projects

projects-filter-active = Ativos
projects-filter-all = Todos
projects-count-label = Projetos
projects-empty = Sem projetos
projects-offline-banner = Dados offline - liga-te novamente para atualizar.
demo-banner = Projeto de demonstração - só de leitura.
demo-start-own = Criar o meu projeto
demo-badge = Demo
demo-bar = As suas alterações desaparecem ao fechar este separador.
demo-leave = Começar a sério
demo-preparing = A preparar a tua demo…
demo-failed = Não foi possível preparar a demo.
demo-sign-in-blocked = O início de sessão está desativado na demo. Sai para iniciar sessão ou criar uma conta; os teus projetos ficam intactos.
projects-no-local-data = Sem dados locais
projects-no-local-data-hint = Inicia sessão para carregar os teus projetos pela primeira vez.
projects-add = Adicionar um projeto
projects-create = Criar um projeto
projects-personal-expense = Despesa pessoal
personal-expense-banner = Adicionada a As minhas despesas
personal-create-signup = Criar uma conta
personal-default-name = As minhas despesas
personal-start-line = Cifradas nos teus dispositivos.
personal-start-action = Criar As minhas despesas
my-spending-prev-month = Mês anterior
my-spending-next-month = Mês seguinte
my-spending-spent = Gastou
my-spending-groups = Grupos
my-spending-income = Receitas
my-spending-balance = Saldo do mês
my-spending-unconverted = As partes noutra moeda ficam de fora até se conhecer uma taxa.
my-spending-empty = Nada este mês
my-spending-empty-hint = Adiciona uma despesa com +. As tuas partes nos grupos aparecerão aqui automaticamente.
my-spending-share-of = de { $amount }
my-spending-uncounted = não contada
payer-you = si
expense-received-by = recebido por
counted-switch = Contar em As minhas despesas
counted-switch-on = Ativado: a tua parte soma-se a As minhas despesas
counted-switch-off = Desativado: a tua parte não aparece em As minhas despesas
counted-groups = Grupos contados
counted-groups-intro = A tua parte nestes grupos soma-se a As minhas despesas e aos orçamentos.
counted-groups-converted = { $from }, convertido em { $to }
counted-groups-encrypted = Esta escolha é cifrada com a tua conta e acompanha os teus dispositivos.
counted-groups-empty = Ainda nenhum grupo neste dispositivo.
counted-save-failed = Não foi possível guardar esta escolha. Tenta novamente.
budget-left = Restam { $amount }
budget-over = Ultrapassado em { $amount }
budget-empty = Nenhum orçamento
budget-define = Definir um orçamento
budget-sheet-title = Orçamento
budget-average = Média últimos 3 meses: { $amount }
budget-month = Orçamento mensal
budget-per-day = cerca de { $amount } por dia
budget-month-start = O mês começa no dia
off-budget = Fora do orçamento
off-budget-undo = Voltar ao orçamento
budget-rollover = Passar o que sobra para o mês seguinte
carry-spent = { $amount } contabilizados
month-day = { $day } { $month }
budget-upcoming = Próximos
budget-by-category = Por categoria
budget-ceilings =
    { $count ->
        [0] Nenhum limite
        [one] { $count } limite
       *[other] { $count } limites
    }
my-spending-groups-read = { $read } de { $total } grupos incluídos
budget-for = Orçamento { $category }
budget-alert = Avisar-me aos 80 %
budget-alert-hint = Calculado neste dispositivo
budget-invalid = Montante inválido para { $category }.
budget-offline = Os orçamentos só se guardam com ligação. Volta a ligar-te e tenta novamente.
budget-alert-near = { $category }: { $percent } % do orçamento do mês
budget-alert-over = { $category }: orçamento do mês ultrapassado
budget-total-near = { $percent } % do orçamento do mês
budget-total-over = Orçamento do mês ultrapassado
my-spending-search-summary =
    { $count ->
        [one] { $count } resultado
       *[other] { $count } resultados
    } · { $total } · pessoais e grupos, todos os meses
projects-join = Entrar num projeto
projects-import-tricount = Importar do Tricount
project-actions = Ações do projeto

status-ongoing = Em curso
status-closed = Encerrado
status-archived = Arquivado

nav-help = Ajuda
nav-privacy = Política de privacidade
nav-terms = Termos de utilização
nav-legal = Aviso legal

leave-project-title = Sair do projeto?
leave-project-message = Vais perder o acesso a partir deste dispositivo. Se não ficar nenhum membro, o projeto e todas as suas despesas são eliminados definitivamente.
leave-project-unsent = Alterações por enviar: { $count }. Sair do projeto apaga-as deste dispositivo.

add-project-title = Novo projeto
add-project-name-label = Nome do projeto
add-project-name-placeholder = A minha viagem, Casa 2024…
add-project-participants = Participantes
add-project-offline = Não podes criar um projeto offline. Liga-te novamente e tenta outra vez.
add-project-name-required = O projeto precisa de um nome.
add-project-recovered = Um projeto que criaste antes, «{ $name }», acabou de ser recuperado. Verifica-o antes de criares outro.
project-still-confirming = Um projeto que acabaste de criar ainda está a ser confirmado. Tenta novamente daqui a dois minutos.

join-link-label = Link de partilha
join-link-hint = O link contém a chave de decifração - copia-o por inteiro.
join-invalid-link = Esse link não é válido. Cola o link de partilha completo, incluindo a parte depois do #.
join-wrong-project = Esse link pertence a outro projeto.

import-tricount-link-label = Link ou chave Tricount
import-tricount-key-required = Introduz um link ou uma chave Tricount.
import-tricount-unimportable = Nada foi importado: este Tricount tem membros com conta Tricount ou montantes que não batem certo (entradas afetadas: { $count }).
projects-import = Importar um projeto
import-from-tricount = Do Tricount
import-from-file = De um ficheiro .json
import-paste = Colar da área de transferência
import-privacy = Lido neste dispositivo. Cada despesa é cifrada antes de ser enviada: o servidor não a consegue ler.
import-no-file = Ainda não tens ficheiro?
import-copy-prompt = Copiar as instruções para um assistente de IA
import-guide = Guia do formato (em inglês)
import-assistant-hint = Cola as instruções na conversa e depois as tuas despesas. O assistente lê tudo: se preferires, substitui os nomes por iniciais.
import-prompt-copied = Instruções copiadas
import-check-title = Verificar a importação
import-new-project = { $currency } · novo projeto
import-export-copy = { $currency } · cópia de uma exportação do Counted
import-participants = { $count ->
    [one] 1 participante
   *[other] { $count } participantes
}
import-balances = Saldos após a importação · { $count ->
    [one] 1 participante
   *[other] { $count } participantes
}
import-see-all = Ver os outros { $count }
import-count-expense = { $count ->
    [one] 1 despesa
   *[other] { $count } despesas
}
import-count-transfer = { $count ->
    [one] 1 transferência
   *[other] { $count } transferências
}
import-count-gain = { $count ->
    [one] 1 receita
   *[other] { $count } receitas
}
import-no-entries = Nenhuma despesa
import-period = De { $from } a { $to }
import-converted = Convertidas de { $currencies }
import-inferred-categories = { $count ->
    [one] 1 despesa vai receber uma categoria a partir do nome.
   *[other] { $count } despesas vão receber uma categoria a partir do nome.
}
import-cents-adjusted = { $count ->
    [one] 1 divisão foi ajustada num cêntimo.
   *[other] { $count } divisões foram ajustadas num cêntimo.
}
import-legacy-negatives = { $count ->
    [one] 1 entrada mantém um montante negativo, tal como uma versão antiga do Counted a escrevia.
   *[other] { $count } entradas mantêm um montante negativo, tal como uma versão antiga do Counted as escrevia.
}
import-export-lost = Não transitam: as despesas recorrentes (as já criadas mantêm-se), as categorias personalizadas ou renomeadas, o emoji e os orçamentos, quem reivindicou cada participante, quem adicionou cada despesa. O servidor não consegue ler a cópia, apenas adivinhar que repete um projeto existente.
import-removed-unknown = Esta exportação vem de uma versão antiga: os participantes removidos voltam como participantes.
import-compare = Compara com as tuas próprias contas. O Counted verifica que cada despesa bate certo, mas não pode saber se um montante foi mal lido.
import-clear-clipboard = Limpar a área de transferência após a importação
import-clear-clipboard-hint = Só o elemento copiado é apagado, não o histórico do teclado.
import-clipboard-not-cleared = Não foi possível limpar a área de transferência.
import-confirm = Importar o projeto
import-confirm-empty = Criar o projeto
import-sending-title = A importar
import-sent-count = Entradas enviadas: { $sent } / { $total }
import-sending-hint = As despesas são cifradas neste dispositivo antes de serem enviadas. Mantém o Counted aberto até ao fim.
import-failed-title = A importação falhou
import-failed-count = { $count ->
    [one] 1 problema.
   *[other] { $count } problemas.
} Nada foi criado. Corrige e tenta outra vez.
import-entry = Entrada { $number }
import-entry-named = Entrada { $number } «{ $name }»
import-field-line = { $field }: { $message }
import-more-problems = e mais { $count }
import-copy-problems = Copiar os problemas
import-copy-problems-hint = Se um assistente de IA escreveu o ficheiro, cola-os na mesma conversa: ele saberá corrigi-lo. Caso contrário, envia-os a quem te deu o ficheiro.
import-problems-copied = Problemas copiados
import-pick-again = Escolher outro ficheiro
import-paste-again = Colar novamente
import-pick-file = Escolher um ficheiro
import-field-project = Projeto
import-field-participants = Participantes
import-field-name = Nome
import-field-date = Data
import-field-amount = Montante
import-field-paid-by = Pago por
import-field-split = Para quem
import-field-type = Tipo
import-field-currency = Moeda
import-field-rate = Taxa de câmbio
import-field-category = Categoria
import-field-description = Nota
import-problem-unknown-field = campo desconhecido «{ $key }»
import-problem-unknown-field-unnamed = um nome de campo não faz parte do formato
import-problem-missing-field = falta o campo «{ $key }»
import-problem-null-field = «{ $key }» é null
import-problem-duplicate-key = «{ $key }» está escrito duas vezes no mesmo objeto
import-problem-wrong-shape = este valor tem o tipo errado
import-problem-shape-paid-by = tem de ser um nome ou um objeto de nomes e montantes
import-problem-shape-split = tem de ser uma lista de nomes, {"{"}"amounts": ...{"}"} ou {"{"}"parts": ...{"}"}
import-problem-not-a-participant = «{ $name }» não é um participante
import-problem-appears-twice = «{ $name }» aparece duas vezes
import-problem-twins = «{ $first }» e «{ $second }» podem ser confundidos
import-problem-hidden = contém um carácter invisível ({ $char })
import-problem-too-many-marks = demasiados acentos numa só letra
import-problem-empty = está vazio
import-problem-too-long = mais de { $max } caracteres
import-problem-not-positive = tem de ser um número positivo
import-problem-amount-out-of-range = o montante está fora dos limites
import-problem-too-many-decimals = mais de duas casas decimais
import-problem-bad-date = «{ $value }» tem de ser escrito AAAA-MM-DD
import-problem-date-out-of-range = { $value } está fora dos limites
import-problem-sum-mismatch = o total ({ $total }) não corresponde ao montante ({ $expected })
import-problem-bad-parts = as partes têm de ser números positivos
import-problem-transfer-needs-split = uma transferência precisa de um «split»
import-problem-sends-and-receives = «{ $name }» envia e recebe esta transferência ao mesmo tempo
import-problem-currency-needs-rate = «currency» precisa de um «rate»
import-problem-same-currency = «{ $code }» é a moeda do projeto
import-problem-unknown-currency = moeda desconhecida «{ $code }»
import-problem-bad-rate = a taxa de câmbio tem de ser um número positivo
import-problem-converted-out-of-range = o montante convertido está fora dos limites
import-problem-conversion-mismatch = o montante não corresponde ao montante de origem multiplicado pela taxa de câmbio
import-problem-unknown-category = categoria desconhecida «{ $id }»
import-problem-unknown-type = tipo desconhecido «{ $value }»
import-problem-too-many-entries = demasiadas entradas: { $count }, no máximo 5000
import-problem-too-many-people = { $count } pessoas, no máximo 100
import-problem-no-people = nenhum participante
import-problem-file-total = as entradas somam mais de 10 000 000 000 000
import-problem-row-unreadable = não foi possível lê-la na exportação: exporta novamente o projeto a partir de um dispositivo onde ele abra
import-refused-too-large = O ficheiro ou o texto copiado tem mais de 5 MB. Divide-o em dois projetos.
import-refused-not-text = Isto não é texto. Guarda-o novamente como ficheiro .json.
import-refused-no-code = A área de transferência não contém nenhum código de importação. Copia a resposta completa do assistente e toca em «Colar novamente».
import-refused-prompt = A área de transferência contém as instruções, não a resposta do assistente. Cola as instruções na conversa com o teu assistente, adiciona as tuas despesas, depois copia a resposta completa e toca em «Colar novamente».
import-refused-problem-list = A área de transferência contém a lista de problemas. Cola-a na conversa do assistente e depois copia a resposta corrigida.
import-refused-tricount = A área de transferência contém um link do Tricount. Usa antes «Do Tricount».
import-refused-cut-off = A resposta parece cortada. Pede ao assistente um ficheiro .json em vez de texto.
import-refused-malformed = O texto está mal formado na linha { $line }, coluna { $column }. Muitas vezes falta uma vírgula ou umas aspas. Pede novamente o ficheiro ao assistente.
import-refused-too-complex = O texto está demasiado aninhado ou é demasiado longo na linha { $line }, coluna { $column }.
import-refused-not-counted = Não é um ficheiro de importação do Counted.
import-refused-newer-version = Este ficheiro vem de uma versão mais recente: atualiza o Counted.
import-refused-unreadable = Não foi possível ler o ficheiro. Guarda-o novamente como ficheiro .json.
import-clipboard-empty = A área de transferência não contém texto. Copia novamente a resposta. Uma palavra-passe copiada de um gestor de palavras-passe nunca é lida.
import-clipboard-denied = O Counted não conseguiu ler a área de transferência. Permite colar quando te for pedido, ou escolhe um ficheiro.
import-clipboard-denied-ios = O Counted não conseguiu ler a área de transferência. Permite-a em Definições > Counted > Colar de outras apps, ou escolhe um ficheiro.
import-clipboard-blocked-web = O Counted não conseguiu ler a área de transferência. Permite a área de transferência nas definições deste site, ou escolhe um ficheiro.
import-unfinished = Importação não terminada. Os saldos vão ficar incompletos até ao fim.
import-resume = Retomar
import-resume-wrong-file = Este não é o ficheiro com que esta importação começou. Escolhe de novo o mesmo ficheiro ou copia o mesmo texto.
import-resume-tricount-changed = Este Tricount mudou desde que a importação começou. Sai do projeto e importa-o de novo.
import-elsewhere = Importação em curso noutro dispositivo. Os saldos vão ficar incompletos até ao fim. Volta a abrir o projeto mais tarde.
import-finish-anyway = Terminar mesmo assim
import-finish-anyway-warning = Podem faltar entradas. O projeto vai mostrar os saldos do que foi importado.

### Expenses

save = Guardar
saving = A guardar…
adding = A adicionar…
link-copied = Link copiado
missing-encryption-key = Falta a chave de cifra.
missing-encryption-key-title = Falta a chave de cifra
missing-encryption-key-hint = O link que usaste não contém a chave necessária para decifrar este projeto. Usa o link completo partilhado por quem o criou.
project-locked-hint = Este dispositivo não tem a chave deste projeto. Abre o link de partilha para o desbloquear.
expenses-unreadable = Algumas entradas não podem ser lidas neste dispositivo e não contam para os totais. Atualiza a app para as veres.
project-unlock = Desbloquear
project-no-local-data-hint = Inicia sessão para carregar os dados deste projeto pela primeira vez.
project-gone-hint = Foi eliminado quando o último membro saiu. O link de partilha já não funciona, mesmo que o voltes a abrir.

expense-add = Adicionar uma despesa
transfer-add = Adicionar uma transferência
expense-edit-title = Editar a despesa
expense-category = Categoria
expense-delete-title = Eliminar a despesa
expense-delete-message = «{ $name }» será eliminada definitivamente. Esta ação é irreversível.
expense-inconsistent-amounts = Valores incoerentes
expenses-empty = Sem despesas

expense-type-expense = Despesa
expense-type-transfer = Transferência
expense-type-gain = Receita
expense-type-group = Tipo
expense-paid-by = paga por
expense-sent-by = enviada por

expense-name-required = O nome é obrigatório.
expense-amount-not-positive = O valor tem de ser maior do que 0.
expense-amount-unclear = Valor pouco claro. Verifica o que está a vermelho.
expense-no-payer = Seleciona pelo menos uma pessoa que pagou.
expense-no-debtor = Seleciona pelo menos uma pessoa que deve.
expense-invalid-date = Esta data não é válida.
expense-payers-mismatch = Quem pagou soma { $sum }, o que não corresponde ao valor da despesa ({ $total }).
expense-debtors-mismatch = Quem deve soma { $sum }, o que não corresponde ao valor da despesa ({ $total }).

participants-none = Ninguém
participants-everyone = Toda a gente ({ $count })
participants-some = { $count } de { $total }
participants-select-all = Selecionar tudo
participants-remaining = Faltam { $amount }
participants-over-by = Excede em { $amount }
participants-who-paid = Quem pagou?
participants-who-received = Quem recebeu?
participants-who-transfers = Quem transfere?
participants-who-receives = Quem recebe?
participants-for-whom = Para quem?

stats-total-expenses = Total de despesas
stats-my-expenses = As minhas despesas

tab-expenses = Despesas
tab-balance = Saldo
tab-reimbursements = Acertar contas
balance-gets-back = Recebe
balance-owes = Deve
balance-settled = Em dia
reimbursements-empty-hint = Aqui aparecem sugestões de reembolso quando as contas não batem certo
reimbursement-owes = { $debtor } deve a { $creditor }

user-selection-title = Qual dos participantes és tu?
user-selection-hint = Escolhe o teu nome na lista.
user-selection-required = Seleciona um participante.

edit-project-deferred-new-members = adicionar novos membros
edit-project-deferred-removals = remover membros
edit-project-offline-deferred = Offline: { $items } será aplicado quando voltares a ligar-te.

export-failed = Falha na exportação: { $reason }

history-expense-added = Despesa adicionada: { $name }
history-expense-edited = Despesa editada: { $name }
history-expense-deleted = Despesa eliminada: { $name }
move-expense = Mover para um projeto
move-expense-title = Mover para…
move-current = Atual
move-converted = { $currency }, convertido à taxa do mês
move-note-personal = Vais escolher quem pagou e para quem no passo seguinte. A despesa sairá de As minhas despesas.
move-note-group = A despesa sairá de { $project } para todos os seus membros e o saldo do grupo será recalculado. Vais escolher quem pagou e para quem no passo seguinte.
move-banner = De { $from } para { $to }
move-submit = Mover
move-done = Despesa movida para { $project }
history-expense-moved = Despesa movida para outro projeto: { $name }
personal-badge = Pessoal
move-members =
    { $count ->
        [one] { $count } membro
       *[other] { $count } membros
    }
history-project-edited = Projeto editado: { $name }
history-name-changed = Nome: «{ $from }» → «{ $to }»
history-description-added = Descrição adicionada: «{ $value }»
history-description-removed = Descrição removida: «{ $value }»
history-description-changed = Descrição: «{ $from }» → «{ $to }»

### Sweep

field-amount = Valor
expense-name-placeholder = Restaurante, compras…
name-suggestions = Sugestões
expense-actions = Ações da despesa
expense-your-share = A tua parte
expense-your-share-value = A tua parte: { $amount } { $currency }
expense-share-percent = { $percent }%
expense-added-by = Adicionado por { $name } em { $date }
expense-inconsistent-detail = Valores incoerentes: { $paid } pago, { $owed } em dívida, para uma despesa de { $total }. Edita a despesa para corrigir.
missing-access-key = Falta a chave de acesso. Abre este projeto pelo link de partilha.
filter-all = Tudo
filter-my-payments = Os meus pagamentos
filter-my-debts = O que devo
expense-filter-group = Filtro
expenses-search = Pesquisar despesas
expenses-no-match = Nenhuma despesa corresponde.
expenses-search-open = Pesquisar
expenses-search-clear = Limpar pesquisa
expenses-search-summary =
    { $count ->
        [one] { $count } resultado
       *[other] { $count } resultados
    } · { $total } · todos os meses
participants-shares-for = Partes de { $name }
participants-amount-for = Valor de { $name }
participants-unfix = Desbloqueia o valor de { $name }
reimbursement-add = Adicionar um acerto
project-forget = Remover da minha lista
project-history-title = Histórico
history-kind-add = Adicionado
history-kind-delete = Eliminado
history-kind-edit = Editado
export = Exportar
export-json = Exportar JSON
export-csv = Exportar CSV
share-link = Partilhar
copy-link = Copiar link
in-app-browser = Continua no teu navegador: esta aplicação pode perder o projeto.
copy-link-failed = Não foi possível copiar o link
open-in-app = Abrir na aplicação
not-found-title = Página não encontrada
not-found-back = Voltar aos projetos

### Charts

charts-period = Período
period-all = Tudo
period-month = Mês
period-3months = 3 meses
period-year = Ano
period-custom = Person.
charts-tab-categories = Categorias
charts-tab-trends = Tendências
charts-total-spent = Total gasto
charts-avg-per-person = Média por pessoa
charts-expense-count =
    { $count ->
        [one] { $count } despesa
       *[other] { $count } despesas
    }
charts-nothing-to-show = Nada a mostrar
charts-my-share-skipped =
    { $count ->
        [one] 1 projeto não é contado - nenhum participante escolhido, ou os dados não foram carregados.
       *[other] { $count } projetos não são contados - nenhum participante escolhido, ou os dados não foram carregados.
    }

### Categories

category-food = Alimentação
category-transport = Transportes
category-accommodation = Alojamento
category-leisure = Lazer
category-shopping = Compras
category-services = Serviços
category-parties-gifts = Festas e prendas
category-other = Outros
categories-manage = Gerir categorias
categories-title = Categorias
categories-yours = As tuas categorias
categories-builtin = Predefinidas
categories-add = Adicionar uma categoria
categories-in-parent = em { $parent }
categories-renamed-from = renomeada · originalmente { $name }
categories-hidden-hint = oculta · as suas despesas vão para { $other }
categories-always-shown = sempre visível
categories-hidden = Oculta
categories-new = Nova categoria
categories-edit = Editar categoria
categories-parent = Contada em
categories-parent-hint = Nas estatísticas de todos os teus projetos, { $name } conta em { $parent }.
categories-create = Criar
categories-hide = Ocultar esta categoria
categories-hide-hint = As suas despesas aparecem em { $other } para todos os membros.
categories-delete-title = Eliminar «{ $name }»?
categories-delete-body = As despesas abrangidas ({ $count }) voltam para { $parent }. Nenhuma despesa é eliminada.
categories-delete-body-unknown = As suas despesas voltam para { $parent }. Nenhuma despesa é eliminada.
categories-delete-warning = A categoria desaparece para todos os membros do projeto.
categories-summary-created = Criadas: { $count }
categories-summary-renamed = Renomeadas: { $count }
categories-summary-hidden = Ocultas: { $count }
categories-summary-default = Sem categorias próprias
categories-offline = Gerir categorias exige ligação. Volta a ligar-te e tenta novamente.
categories-error-too-many = Um projeto tem no máximo 20 categorias próprias.
categories-error-full = Este projeto atingiu o limite de categorias.
categories-error-name = Dá um nome à categoria.
categories-error-missing = Esta categoria mudou entretanto. Fecha e tenta novamente.
history-category-created = Categoria criada: { $name }
history-category-edited = Categoria editada: { $name }
history-category-deleted = Categoria eliminada: { $name }
default-shares-title = Divisão padrão
default-shares-caption = Partes padrão ao adicionares uma despesa
default-shares-less = Menos uma parte para { $name }
default-shares-more = Mais uma parte para { $name }
default-shares-count =
    { $count ->
        [one] { $count } parte
       *[other] { $count } partes
    }
history-empty = Sem eventos
not-found-hint = Esta página não existe ou foi movida.
payers-title-paid-by = Pago por
payers-title-sender = Emissor
payers-title-received-by = Recebido por
gain-rule-notice = A partir de agora, quem recebe uma receita deve aos outros a parte deles. Os saldos deste grupo mudaram e um grupo acertado pode voltar a mostrar dívidas: acerta-as com uma transferência.
gain-rule-notice-dismiss = Percebi
debtors-title-debtors = Deve
debtors-title-recipients = Destinatários
debtors-title-beneficiaries = Beneficiários
debtors-title-for = Para
debtors-title-recipient = Destinatário
expense-split-between = dividido entre { $count }
expense-people =
    { $count ->
        [one] { $count } pessoa
       *[other] { $count } pessoas
    }

### Welcome

welcome-title = As tuas contas só a ti dizem respeito.
welcome-subtitle = Divide despesas entre amigos.
welcome-note = Grátis. Sem necessidade de conta. Sem publicidade.
welcome-link-title = Um link, e todos participam.
welcome-link-body = Ninguém precisa de criar uma conta.
welcome-link-account = Uma conta? Nunca obrigatória. Serve para encontrares os teus projetos noutro dispositivo, convidares amigos a partir da app e partilhares os teus dados de pagamento.
welcome-demo-project = Fim de semana em Lyon
welcome-private-title = Ninguém consegue ler as tuas contas. Nem mesmo nós.
welcome-private-body = Nomes, valores, projetos: tudo é cifrado no teu dispositivo. Só tu tens a chave.
welcome-private-names = Nomes
welcome-private-amounts = Valores
welcome-private-projects = Projetos
welcome-scan-title = Tira uma foto ao recibo.
welcome-scan-body = O valor, a data e a categoria preenchem-se sozinhos. Tudo acontece no teu telemóvel. A foto não é guardada.
welcome-eu-title = 100 % europeu
welcome-no-ads = Zero publicidade
welcome-no-trackers = Zero rastreadores
welcome-step = Passo { $current } de { $total }
welcome-next = Seguinte
welcome-skip = Saltar
welcome-start = Começar
welcome-how-it-works = Como funciona exatamente?

### Help

help-intro = Uma dúvida frequente? Toca para abrir a resposta.
help-create-project-q = Como crio um projeto?
help-create-project-a = No ecrã inicial, toca no botão + em baixo. Dá um nome ao projeto, escolhe a moeda e está feito.
help-add-participants-q = Como adiciono participantes?
help-add-participants-a = Abre o projeto e adiciona participantes a partir da lista de membros. Cada participante pode pagar ou dever numa despesa.
help-share-project-q = Como partilho um projeto?
help-share-project-a = Partilha o URL do projeto (o da barra de endereços). Quem tiver o link pode ver e editar o projeto.
help-add-expense-q = Como adiciono uma despesa?
help-add-expense-a = Dentro de um projeto, toca em +, introduz o valor e indica quem pagou e entre quem dividir. Também podes escolher uma data diferente de hoje.
help-types-q = Qual a diferença entre despesa, transferência e receita?
help-types-expense = - uma compra feita por uma pessoa e dividida por várias.
help-types-transfer = - um reembolso de uma pessoa para outra, sem divisão.
help-types-gain = - dinheiro recebido (reembolso, prenda) que pertence a várias pessoas: quem o recebeu deve aos outros a parte deles.
help-gain-filter-q = Onde encontro uma receita nos filtros?
help-gain-filter-a = Uma receita que recebeste está em «O que devo»: deves aos outros a parte deles. Uma receita em que tens parte está em «Os meus pagamentos».
help-past-date-q = Posso datar uma despesa no passado?
help-past-date-a = Sim, o campo da data é livre. A data de criação do registo é guardada à parte.
help-who-owes-q = Como calcula o Counted quem deve o quê?
help-who-owes-a = O Counted calcula o saldo líquido de cada participante (o que adiantou menos o que deve) e propõe a série de transferências mais curta para acertar todas as contas.
help-minimal-transfers-q = Porque é mínimo o número de transferências sugeridas?
help-minimal-transfers-a = O algoritmo emparelha primeiro os saldos que se anulam exatamente e depois trata os restantes do maior credor para o maior devedor. Resultado: menos transferências para acertar tudo.
help-import-tricount-q = Como importo um projeto do Tricount?
help-import-tricount-a = No ecrã inicial, toca no botão «+» em baixo e depois em
help-import-tricount-b = Cola o link de partilha do Tricount que queres importar.
help-import-json-q = Como importo despesas de outra app ou de uma folha de cálculo?
help-import-json-a = O Counted lê um ficheiro JSON no seu formato de importação, e um assistente de IA consegue escrevê-lo a partir de quase tudo. Toca em «+», depois em «Importar um projeto» e «Copiar as instruções para um assistente de IA», ou escolhe um ficheiro que já tenhas.
help-encryption-q = Os meus dados estão cifrados?
help-encryption-a = Sim. O Counted junta duas garantias:
help-encryption-e2ee-term = Cifra ponta a ponta
help-encryption-e2ee-def = - tudo o que passa entre ti e o servidor viaja cifrado.
help-encryption-zero-term = Zero acesso
help-encryption-zero-def = - cifras os dados antes de os enviar e o servidor só guarda texto cifrado. Não temos forma de o ler.
help-encryption-see = Para os detalhes, consulta a
help-forgot-password-q = O que acontece se esquecer a minha palavra-passe?
help-forgot-password-warning = Ninguém a pode recuperar por ti.
help-forgot-password-a = A tua palavra-passe protege as tuas chaves de cifra e nunca nos é enviada: ninguém - nós incluídos - consegue decifrar os teus projetos por ti. Guarda-a bem, de preferência num gestor de palavras-passe.
help-forgot-password-recovery = A tua chave de recuperação, criada nas Definições, permite-te escolher uma nova palavra-passe e recuperar tudo. Sem chave de recuperação, esquecer a palavra-passe apaga as tuas preferências, dados de pagamento e códigos dos amigos.
help-archive-delete-q = Como arquivo ou elimino um projeto?
help-archive-delete-a = No ecrã do projeto, abre o menu e escolhe
help-archive-delete-b = para o ocultar mantendo-o. Um projeto só é eliminado definitivamente quando o último membro sai.
help-delete-account-q = Como elimino a minha conta?
help-delete-account-a = Abre as Definições e usa «Eliminar a minha conta». É imediato e irreversível.
help-contact = Outra dúvida? Escreve-nos para

# Receipt scanning (mobile only)
expense-scan = Digitalizar um recibo
scan-in-progress = A ler o recibo…
scan-error-capture = Não foi possível tirar essa fotografia. Tenta de novo, ou introduz a despesa à mão.
scan-error-unreadable = Nada legível nesse recibo. Introduz a despesa à mão.
scan-check-amount = Verifica o total - não estava impresso com clareza.
scan-take-photo = Tirar uma fotografia
scan-choose-photo = Escolher uma fotografia

update-required-title = Atualização necessária
update-required-body = Esta versão do Counted é demasiado antiga para comunicar com o servidor. Atualiza-a para continuar a usar a aplicação.
update-required-button = Atualizar

### Common (adições)

confirm = Confirmar
copy = Copiar
field-date = Data
date-today = Hoje
date-yesterday = Ontem

### Errors (amigos)

error-identity-taken = Outra conta já reivindicou este participante.
error-self-friend-request = Não podes adicionar-te a ti próprio como amigo.
error-not-a-friend = Só podes convidar pessoas da tua lista de amigos.
error-friend-has-no-key = Este amigo ainda não abriu a versão mais recente da aplicação. Pede-lhe que inicie sessão uma vez e tenta novamente.
error-friend-request-not-found = Este pedido de amizade já não existe.
error-invitation-not-found = Este convite já não existe.
error-too-many-friend-requests = Demasiados pedidos de amizade por agora. Tenta novamente amanhã.
error-too-many-invitations = Demasiados convites pendentes.
error-invalid-kdf-salt = As definições de cifra não são válidas. Atualiza a aplicação e tenta novamente.
error-mixed-project-batch = Esses participantes não estão todos no mesmo projeto.
error-invalid-payload = Esta versão da aplicação enviou dados que o servidor não aceita. Atualiza-a e tenta novamente.
error-invalid-public-key = A tua chave de cifra não é válida. Atualiza a aplicação e tenta novamente.
error-display-name-stale = O teu nome foi alterado noutro dispositivo. Tenta novamente.
error-payment-methods-stale = Os teus dados de pagamento foram alterados noutro dispositivo. Recarrega e tenta novamente.

### Payment methods (partilha)

payment-method-copy = Copiar { $name }
payment-method-copied = Copiado.
payment-method-copy-failed = Não foi possível copiar - seleciona o texto e copia-o à mão.

### Expenses (moeda, montante)

expense-category-auto = Auto · { $emoji }
emoji-picker-label = Emoji
emoji-none = Sem emoji
expense-currency = Moeda do montante
amount-op-add = Mais
amount-op-subtract = Menos
amount-op-multiply = Multiplicar
amount-op-divide = Dividir
amount-op-equals = Igual
amount-op-done = Concluído
expense-rate = Taxa de câmbio (opcional)
expense-rate-hint = Deixa em branco para usar a taxa da Comissão Europeia (InforEuro) de { $month }: 1 { $from } = { $rate } { $to }.
expense-rate-invalid = Introduz uma taxa de câmbio superior a 0.
expense-rate-unavailable = Nenhuma taxa automática disponível - introduz uma à mão.
expenses-show-more = Mostrar mais ({ $count } restantes)
expense-converted-from = Pago { $amount } { $from } · 1 { $from } = { $rate } { $to }
project-currency = Moeda
project-currency-locked = A moeda é fixada na criação do projeto.
currency-search = Pesquisar uma moeda
project-gone-title = Este projeto já não existe
participants-by-shares = Por partes
split-amounts = Valores

### Reimbursements

reimbursements-empty-title = Contas acertadas!
reimbursement-record = Acertar
settlement-recorded = Acerto registado.
reimbursement-pay-with = Pagar
reimbursement-pay-shared-by-title = Partilhado por { $name }
reimbursement-pay-check-recipient = Confirma o nome do destinatário que a tua aplicação mostra antes de enviar.
reimbursement-pay-title = Pagar a { $name }
reimbursements-mine-title = Deves
reimbursements-others-title = Outros reembolsos

### Identity

identity-claimed = Associado a uma conta
identity-claimed-by = Conta de { $name }
identity-taken-repick = Outra conta reivindicou o participante que estavas a usar. Escolhe outro.
participant-gone-repick = O participante que estavas a usar foi removido deste projeto. Escolhe outro.

### Edit project

edit-project-title = Editar o projeto
edit-project-new-badge = novo

### Charts (adições)

charts-project = Projeto
charts-all-projects = Todos os projetos
charts-date-from = De
charts-date-to = Até
charts-total = Total
charts-tab-people = Pessoas
charts-tab-projects = Projetos
charts-scope = Gastos de quem
charts-scope-group = Grupo
charts-scope-me = Eu
charts-currency = Moeda
charts-my-share = A minha parte
charts-share-of-total = { $pct }% de { $total }
charts-i-paid = Paguei
charts-paid-more = { $amount } a mais do que a minha parte
charts-paid-less = { $amount } a menos do que a minha parte
charts-paid-even = Exatamente a minha parte
charts-part-title = A tua parte em cada categoria
charts-part-desc = A cinzento o que o grupo gastou, a cor o que tu consumiste.
charts-breakdown-title = Repartição por categoria
charts-breakdown-desc = Toca numa fatia ou numa linha para ver as despesas.
charts-of-total = { $amount } de { $total }
charts-show-all = Mostrar tudo ({ $count })
charts-show-less = Mostrar menos
charts-spend-title = Gastos ao longo do tempo
charts-group-by = Agrupar por
bucket-day = Dia
bucket-week = Semana
bucket-month = Mês
charts-avg = média
charts-cat-title-day = { $category }, dia a dia
charts-cat-title-week = { $category }, semana a semana
charts-cat-title-month = { $category }, mês a mês
charts-cat-desc = Escolhe uma categoria para a seguir ao longo do tempo.
charts-running-title = Total acumulado
charts-running-desc = Desde { $date }.
charts-avg-per-day = { $amount } / dia em média
charts-avg-per-week = { $amount } / semana em média
charts-avg-per-month = { $amount } / mês em média
charts-people-title = Quem suportou o grupo
charts-people-desc = O que cada pessoa pagou, ao lado do que consumiu.
charts-paid = Pago
charts-fair-share = Parte justa
charts-you = (tu)
charts-net-more = pagou mais
charts-net-less = pagou menos
charts-balance-title = O teu saldo ao longo do tempo
charts-balance-desc = Acima da linha o grupo deve-te. Abaixo, deves tu ao grupo.
charts-owed = Devem-te
charts-owe = Deves
charts-projects-title = A tua parte, por projeto
charts-projects-desc = Os totais ficam por moeda.
history-by = Por { $name }

### Notifications

notifications-label = Notificações
notifications-title = Notificações
notifications-empty = Nada de novo
notifications-reminder = Deves { $amount } em { $project }

### Friends

friends-title = Amigos
friends-signedout-title = Convida os teus amigos sem link
friends-add-title = Adicionar um amigo
friends-add-from-project = Adicionar como amigo
friends-status-friend = Amigos
friends-status-sent = Enviado
friends-request-sent = Pedido enviado
friends-no-account-key = Inicia sessão novamente para gerir os teus amigos neste dispositivo.
friends-incoming-title = Pedidos
friends-accept = Aceitar
friends-decline = Recusar
friends-list-title = Os meus amigos
friends-remove = Remover
friends-remove-confirm-title = Remover amigo
friends-remove-confirm-message = { $email } deixará de estar nos teus amigos, e tu deixarás de estar nos dele. Qualquer um dos dois pode enviar um novo pedido mais tarde.
friends-no-key = Ainda não está pronto
friends-key-mismatch = O servidor enviou para a tua conta uma chave pública que não corresponde à tua chave privada. O teu código de segurança está oculto e os convites estão desativados neste dispositivo: alguém pode estar a adulterar o servidor.
keypair-mismatch = As chaves que o servidor enviou para a tua conta não correspondem às deste dispositivo. Convites e mudanças de chave estão desligados aqui até corresponderem: alguém pode estar a manipular o servidor.
friends-outgoing-title = Enviados
friends-notify = Avisar por mensagem
friends-notify-message = Vou passar a usar o Counted para as nossas despesas partilhadas. Registo gratuito em https://counted.fr com o endereço { $email }: o meu pedido de amizade está lá à espera.
friends-notify-copied = Mensagem copiada
friends-notify-copy-failed = Não foi possível copiar a mensagem
guests-hint-later = Mais tarde
invite-friends-title = Convidar amigos
invite-friends-hint = A chave do projeto é cifrada para cada amigo neste dispositivo. O servidor nunca a vê.
invite-friends-empty = Ainda não há amigos para convidar.
invite-friends-button = Convidar
invite-sent = { $count ->
    [one] Convite enviado
   *[other] { $count } convites enviados
}
invitation-badge = Convite
invitation-to = Entrar em «{ $name }»
invitation-to-unnamed = Entrar num projeto
invitation-unreadable = Este convite não pode ser aberto neste dispositivo
invitation-from = De { $email }
invitation-accept = Entrar
invitation-decline = Recusar

# Participants in the create and edit modals, and the "who are you?" picker - see
# docs/plans/friends.md §11.
participants-you-badge = Tu
participants-others = Outros participantes
participants-removed = Removidos
participant-restore = Restaurar
participants-duplicate = «{ $name }» já está na lista.
participants-input-label = Adicionar um amigo ou escrever um nome
participants-input-placeholder = Um amigo ou qualquer nome
participants-suggest-friend = Amigo · entra como «{ $name }», recebe um convite
participants-suggest-not-ready = Amigo · ainda não está pronto
participants-suggest-guest = Adicionar «{ $text }»
participants-suggest-guest-sub = Convidado
participants-friends = Os teus amigos
participants-all-friends = Todos os amigos
participants-invite-badge = Convidar
participants-guest-badge = Convidado
participants-rename = Mudar o nome de { $name }
participants-remove = Remover { $name }
participants-rename-label = Novo nome
participants-rename-save = Guardar o nome
participants-rename-hint = O nome que todos veem neste projeto. O convite continua a ir para { $email }.
participants-invited-badge = Convidado
participants-invited-sub = { $email } · ainda não aceite
participants-invited-pending = Convite ainda não aceite
participants-unlinked = Não ligado a nenhuma conta
add-project-create-invite = Criar e convidar { $count }
edit-project-save-invite = Guardar e convidar { $count }
edit-project-you-are = Neste projeto és { $name }
edit-project-no-identity = Ainda não escolheste quem és
edit-project-switch = Mudar
edit-project-choose = Escolher
invite-failed = Não foi possível enviar estes convites: { $emails }
invite-waiting = Estes amigos têm de abrir o Counted uma vez antes de poderem ser convidados: { $emails }
key-offer-title = Abrir { $name }?
key-offer-body = Recebeste um novo acesso a este projeto. Aceita-o se vier de alguém que conheces.
key-offer-use = Abrir
invite-again = Convidar de novo
friend-picker-title = Adicionar amigos
user-selection-invited-hint = { $email } convidou-te para «{ $project }».
user-selection-suggested = Sugerido
user-selection-suggested-sub = { $email } adicionou-te com este nome
user-selection-confirm-as = Sou { $name }
user-selection-missing = O teu nome não está aqui? Pede a um participante que te adicione nas definições do projeto.

## Despesas recorrentes

repeat-label = Repetir
repeat-none = Não se repete
repeat-weekly = Todas as semanas
repeat-biweekly = A cada 2 semanas
repeat-monthly = Todos os meses
repeat-quarterly = A cada 3 meses
repeat-yearly = Todos os anos
repeat-every-weeks = A cada { $count } semanas
repeat-every-months = A cada { $count } meses
repeat-every-years = A cada { $count } anos
repeat-custom = Personalizado…
repeat-every = A cada
repeat-unit-weeks = semanas
repeat-unit-months = meses
repeat-unit-years = anos
repeat-on-weekday = à { $weekday }
repeat-on-day = no dia { $day }
repeat-on-day-month = a { $day } de { $month }
repeat-month-end = Nos meses mais curtos, calha no último dia.
repeat-ends = Termina
repeat-ends-never = Nunca
repeat-ends-on = Numa data
repeat-ends-after = Após
repeat-fewer = Menos
repeat-more = Mais
repeat-last-on = a última a { $date }
repeat-variable = O valor muda de cada vez
repeat-variable-hint = Cada uma é adicionada com o último valor e marcada «a confirmar».
repeat-done = Concluído
repeat-no-end = Sem fim
repeat-until = Até { $date }
repeat-occurrences = Ocorrências: { $count }
repeat-offline = Precisa de ligação. A despesa pode ser adicionada na mesma.
repeat-foreign = Repete-se por { $amount } { $currency }, convertido uma vez à taxa de hoje. Serás avisado se a taxa variar mais de 5%.
repeat-backfill = Começa no passado. Despesas adicionadas agora: { $count }.
add-and-repeat = Adicionar e repetir
weekday-1 = segunda-feira
weekday-2 = terça-feira
weekday-3 = quarta-feira
weekday-4 = quinta-feira
weekday-5 = sexta-feira
weekday-6 = sábado
weekday-7 = domingo
recurring-title = Despesas recorrentes
recurring-strip = Despesas recorrentes: { $count }
recurring-next = Próxima: { $name }, { $date }
recurring-to-confirm = A confirmar: { $count }
recurring-per-month = Por mês, aprox.
recurring-your-share = A tua parte
recurring-active = Ativas
recurring-paused = Em pausa
recurring-finished = Terminadas
recurring-paid-by = paga por { $name }
recurring-next-on = Próxima a { $date }
recurring-progress = { $done } de { $total }
recurring-rate-badge = Taxa variou { $percent }%
recurring-empty = Nada se repete ainda. Escolhe «Repetir» ao adicionar uma despesa: renda, subscrições, faturas.
recurring-next-ones = Próximas
recurring-added-so-far = Adicionadas até agora
recurring-set-up-by = Criada por
recurring-pause = Pausar
recurring-resume = Retomar
recurring-stop = Parar de repetir
recurring-stop-title = Parar «{ $name }»?
recurring-stop-message = Deixa de se repetir. As despesas já adicionadas ficam.
recurring-resume-title = Retomar «{ $name }»?
recurring-resume-message = Próxima a { $date }. As datas perdidas durante a pausa não são adicionadas.
recurring-edit-title = Editar despesa recorrente
recurring-edit-banner = As alterações aplicam-se a partir de { $date }. As despesas já adicionadas ficam como estão.
recurring-next-on-label = Próxima a
recurring-next-too-early = A próxima data tem de ser depois da última despesa já adicionada.
recurring-use-stop = Para a terminar, usa «Parar de repetir» na despesa recorrente.
recurring-drift = A taxa de { $currency } variou { $percent }% desde a criação. Cada uma continua a ser adicionada por { $amount } { $project_currency } (1 { $currency } = { $rate }). À taxa de hoje seriam { $today_amount } { $project_currency }.
recurring-use-rate = Usar a taxa de hoje
recurring-keep = Manter { $amount } { $currency }
recurring-added = Despesas recorrentes adicionadas: { $count }
recurring-blocks-removal = { $name } ainda não pode ser removido: faz parte de { $rules }. Retira { $name } dessas despesas ou para-as e volta a guardar.
history-recurring-added = Adicionada automaticamente: { $name } ({ $date })
history-recurring-created = Despesa recorrente criada: { $name }
history-recurring-edited = Despesa recorrente editada: { $name }
history-recurring-paused = Despesa recorrente pausada: { $name }
history-recurring-resumed = Despesa recorrente retomada: { $name }
history-recurring-stopped = Despesa recorrente parada: { $name }
occurrence-recurring = Despesa recorrente
occurrence-auto = Adicionada automaticamente por uma despesa recorrente.
occurrence-auto-next = Adicionada automaticamente por uma despesa recorrente. Próxima a { $date }.
occurrence-auto-stopped = Adicionada automaticamente por uma despesa recorrente entretanto parada.
occurrence-manage = Gerir
estimate-badge = A confirmar
planned-badge = Previsto
catch-up-add = Adicionar { $day }
evening-reminder-offer = Um lembrete às { $time }?
evening-reminder-no = Não, obrigado
evening-reminder-yes = Sim
evening-reminder-title = Lembrete noturno
evening-reminder-time = Hora do lembrete
evening-reminder-text = Alguma despesa hoje?
category-parts-title = Várias categorias
category-parts-single = Só uma
category-parts-add = Categoria
category-parts-too-much = As categorias somam o valor total ou mais.
category-parts-row = { $category } · { $count } categorias
wallets-title = Cartões e contas
wallets-unspecified = Não indicado
wallets-groups = Grupos
wallets-error-too-many = Oito no máximo: arquiva um primeiro.
wallet-sheet-title = Cartão ou conta
wallet-deferred = Débito diferido
wallet-debit-day = Debitado no dia
wallet-debit-on = A debitar a { $day } de { $month }
wallet-paid-with = Pago com
wallet-archive = Arquivar
wallets-offline = Gerir cartões e contas exige ligação. Volta a ligar-te e tenta novamente.
wallets-error-name = Dá-lhe um nome.
wallets-error-missing = Isto mudou entretanto. Fecha e tenta novamente.
history-wallet-added = Cartão ou conta adicionado: { $name }
history-wallet-edited = Cartão ou conta editado: { $name }
history-wallet-archived = Cartão ou conta arquivado: { $name }
expense-pending = Pendente
estimate-title = Valor a confirmar.
estimate-body = Adicionada com o valor anterior. Introduz o valor real quando chegar.
estimate-confirm = Confirmar valor
apply-to = Aplicar a
apply-this-only = Só esta despesa
apply-and-next = Esta e as seguintes
apply-and-next-hint = A despesa recorrente muda a partir de { $date }
apply-rule-failed = A despesa foi guardada, mas a despesa recorrente não foi alterada.
occurrence-delete-message = «{ $name }» de { $date } será eliminada definitivamente. Continua a repetir-se e esta data não volta.
occurrence-delete-one = Eliminar só esta
occurrence-delete-stop = Eliminar e parar de repetir
error-recurring-clock = O relógio deste dispositivo está adiantado. Verifica a data e a hora.
error-recurring-not-found = Esta despesa recorrente já não existe.
error-recurring-stale = Alguém alterou esta despesa recorrente entretanto. Foi recarregada: verifica-a e volta a guardar.
error-too-many-recurring = Este projeto já tem 50 despesas recorrentes. Para uma de que já não precises para adicionar outra.
error-user-in-recurring = Este participante faz parte de uma despesa recorrente. Retira-o dela ou para-a primeiro.

home-owed-to-you = Devem-te
home-you-owe = Deves
home-details-show = Ver detalhe
home-details-hide = Ocultar detalhe
home-all-settled = Tudo acertado
home-pay = Pagar
home-remind = Lembrar
home-remind-message = Pequeno lembrete: ainda há reembolsos por acertar em { $project }.
home-remind-sent = Lembrete enviado
home-row-owed = devem-te
home-row-owe = deves
home-row-settled = Em dia
home-row-quits = Estás em dia
home-row-pending =
    { $count ->
        [one] { $count } reembolso pendente
       *[other] { $count } reembolsos pendentes
    }
home-totals-partial = Sem os projetos sem taxa de câmbio
error-account-key-changed = A chave da tua conta mudou noutro dispositivo. Inicia sessão novamente para continuar.
settings-security = Segurança
settings-change-password-hint = Os teus projetos e dados ficam como estão. A sessão termina nos teus outros dispositivos.
change-password-title = Altera a tua palavra-passe
change-password-current = Palavra-passe atual
change-password-new = Nova palavra-passe
change-password-confirm = Confirma a nova palavra-passe
change-password-mismatch = As duas novas palavras-passe não coincidem.
change-password-submit = Alterar palavra-passe
change-password-submitting = A alterar…
change-password-done = Palavra-passe alterada. A sessão terminou nos teus outros dispositivos.
error-rotation-incomplete = A tua conta mudou entretanto. Tenta novamente.
error-key-lifecycle-unavailable = Ainda não está disponível: primeiro todos precisam da versão mais recente da app.
compromised-title = Alterar palavra-passe e chaves
compromised-body = A tua palavra-passe e as chaves da tua conta são substituídas, e a sessão termina em todos os outros dispositivos. Os teus amigos vão ver o teu código de segurança mudar: compara-o de novo com eles.
compromised-switch = A minha palavra-passe pode ter sido comprometida
compromised-switch-hint = Substitui também as chaves da tua conta.
compromised-recovery-note = Vais receber uma nova chave de recuperação.
compromised-submit = Substituir palavra-passe e chaves
compromised-done = Palavra-passe e chaves da conta substituídas. Pede aos teus amigos que comparem o teu novo código de segurança.
friends-code-matches = O código coincide
friends-code-trusted = Código confirmado.
settings-recovery-key = Chave de recuperação
settings-recovery-key-pending = Uma nova chave substitui-a em { $when }. Não foste tu? Cancela-a com a tua chave atual.
settings-recovery-key-pending-new = A tua nova chave entra em vigor em { $when }.
recovery-key-cancel-replacement = Cancelar a nova chave
recovery-key-title = A tua chave de recuperação
recovery-key-body = Escreve-a ou guarda-a num sítio a que só tu tenhas acesso. A Counted não a pode mostrar de novo nem recuperá-la por ti.
recovery-key-copy = Copiar
recovery-key-copied = Copiada
recovery-key-save = Guardar como ficheiro
recovery-key-print = Imprimir
recovery-key-next = Continuar
recovery-key-confirm-last = Para verificares se copiaste bem a chave, escreve os seus últimos 4 caracteres.
recovery-key-confirm-mismatch = Os caracteres não coincidem. Verifica-os e tenta de novo.
recovery-key-password-body = Escreve a tua palavra-passe para guardar a chave na conta.
recovery-key-submit = Guardar a chave
recovery-key-done = Chave de recuperação guardada.
recovery-key-replacement-done = Nova chave guardada. Substitui a atual dentro de 72 horas; até lá a atual continua a funcionar.
recovery-key-field = Chave de recuperação
recovery-key-file-intro = Chave de recuperação da Counted
recovery-key-cancel-done = A nova chave foi cancelada.
recovery-check-body = Escreve ou cola a tua chave de recuperação uma vez.
recovery-check-open-file = Abrir ficheiro
recovery-check-done = Feito
compromised-new-key = Guarda já a tua nova chave de recuperação: substitui a antiga.
pending-reset-title = Reposição pedida
pending-reset-body = Entra em vigor em { $when }. Não foste tu? Cancela com a tua palavra-passe.
pending-reset-cancel = Cancelar a reposição
pending-reset-cancelled = A reposição foi cancelada.
undelivered-notice-title = E-mail de segurança não enviado
undelivered-password-changed = A tua palavra-passe foi alterada
undelivered-recovery-key-set = Chave de recuperação criada
undelivered-recovery-key-replacement = Nova chave de recuperação pedida
undelivered-reset-requested = Reposição da conta pedida
undelivered-reset-cancelled = Reposição cancelada
undelivered-account-recovered = Conta recuperada
undelivered-reset-undone = Conta restaurada
undelivered-account-disabled = Conta desativada
login-forgot = Esqueceste a palavra-passe?
forgot-title = Esqueceste a palavra-passe
forgot-body = Escreve o teu e-mail. Se tiver uma conta, enviamos um link para escolheres uma nova palavra-passe.
forgot-submit = Enviar o link
forgot-sent = Se este endereço tiver uma conta, o link vai a caminho. Expira dentro de 24 horas.
reset-title = Recupera a tua conta
reset-with-key-body = Escreve a tua chave de recuperação e uma nova palavra-passe: tudo volta como estava.
reset-submit-key = Recuperar a minha conta
reset-no-key = Não tenho a minha chave de recuperação
reset-without-key-title = Repor sem a chave de recuperação
reset-without-key-body = A tua conta recomeça com uma nova palavra-passe dentro de 72 horas. Os projetos voltam dos teus dispositivos e dos links de partilha; as preferências, os dados de pagamento e os códigos dos amigos não. Até lá, a palavra-passe atual continua a funcionar e pode cancelar o reinício.
reset-name = O teu nome
reset-submit-request = Repor a minha conta
reset-requested = Feito. A nova palavra-passe funciona a partir de { $when }. Até lá a atual continua a funcionar e pode cancelar.
reset-pending-already = Já há uma reposição pendente até { $when }. Um novo pedido recomeça as 72 horas.
recovered-done = A tua conta está de volta. A sessão terminou nos teus outros dispositivos.
session-ended = A tua sessão terminou. Inicia sessão de novo: os teus projetos continuam aqui.
login-reset-undoable = Esta palavra-passe foi substituída por uma reposição nos últimos 30 dias. Se não a pediste, anula-a: a tua conta volta como estava.
login-undo-reset = Anular a reposição
reset-undone = A reposição foi anulada. A tua conta voltou ao que era.
error-reset-pending = Esta nova palavra-passe funciona quando a reposição entrar em vigor, 72 horas depois do pedido.
error-reset-blocks-key-change = Há uma reposição pendente nesta conta. Esta alteração volta a funcionar quando a reposição tiver efeito ou for cancelada.
error-account-disabled = Esta conta foi eliminada pouco depois de uma reposição e aguarda ser apagada. A palavra-passe anterior ainda pode anular a reposição.
error-deletion-held = Há uma redefinição ou mudança de chave pendente. Para eliminar agora, insere a chave de recuperação que tinhas antes.
error-recovery-key-invalid = Esta chave de recuperação não abre esta conta.
error-recovery-key-held = Esta nova chave ainda não está ativa.
error-project-key-required = Este projeto precisa da sua chave. Abre-o de novo a partir do link de partilha.
names-or = { $first } ou { $last }
participants-admin-badge = Admin
edit-project-succession = Se o projeto ficar sem admin, passa a sê-lo o membro com conta que está no projeto há mais tempo.
member-sheet-account = Membro com conta
member-actions = Ações para { $name }
member-make-admin = Tornar admin
member-make-admin-hint = Poderá mudar a chave do projeto e remover alguém.
member-made-admin = { $name } é agora admin.
group-security = Segurança do projeto
group-security-admin = Segurança do projeto · és admin
group-rotate = Mudar a chave do projeto
group-rotate-hint = Se o link do projeto foi comprometido: quem tiver o link antigo perde o acesso ao projeto.
group-remove = Remover alguém do projeto
group-remove-hint = Retira-lhe o acesso e muda a chave ao mesmo tempo.
group-admins-only = Só para admins.
group-admins-only-account = Só para admins, que têm conta.
group-ask-admin = Pede a { $names }, admin do projeto.
group-ask-admins = Pede a { $names }, que administram o projeto.
group-ask-an-admin = Pede a uma das pessoas que administram o projeto.
group-with-account = Com conta
group-free = Grátis
group-sign-in-hint = { $names }, que administra o projeto, poderá depois dar-te o papel.
group-sign-in-hint-any = Quem administra o projeto poderá depois dar-te o papel.
group-no-admin = Este projeto não tem admin, por isso a sua chave não pode mudar.
group-hide = Ocultar alguém
group-hide-hint = Oculta a pessoa das listas sem lhe retirar o acesso: o link e a chave continuam válidos.
group-recreate-hint = Este projeto não tem admin. Para remover alguém, cria um projeto novo.
group-recreate = Criar um projeto novo
group-no-admin-yet = Este projeto ainda não tem admin.
group-creator-hint = Só tu podes tornar-te admin deste projeto, criando uma conta.
group-creator-elsewhere-hint = Só a pessoa que criou o projeto pode tornar-se admin dele, criando uma conta. Caso contrário, cria um projeto novo para remover alguém.
member-revoke-admin = Retirar o papel de admin
member-revoke-admin-hint = Deixará de poder mudar a chave do projeto ou remover alguém.
member-revoked-admin = { $name } deixou de ser admin.
member-step-down = Deixar de ser admin
member-step-down-hint = Deixarás de poder mudar a chave do projeto ou remover alguém.
member-stepped-down = Deixaste de ser admin.
member-remove = Remover do projeto
member-remove-hint = Muda a chave do projeto: { $name } não vai poder ler nada de novo.
member-hide = Ocultar das listas
error-user-not-admin = Este membro não é admin.
error-creator-proof-invalid = Este dispositivo não criou este projeto.
error-project-has-admin = Este projeto já tem admin.
error-stale-rev = Isto foi alterado noutro dispositivo entretanto. Tenta de novo.
error-rev-required = Para guardar esta alteração precisas de uma versão mais recente da aplicação. Atualiza a aplicação.
participants-reloaded = Alguém alterou os participantes entretanto. Foram recarregados: verifica-os e volta a guardar.
participants-reload-unreadable = Alguns participantes não podem ser lidos neste dispositivo, por isso as alterações aos participantes não foram guardadas. Volta a abrir o projeto.
error-not-project-admin = Só quem administra o projeto pode fazer isto.
error-user-not-claimed = Esta pessoa não tem conta, por isso não pode ser admin.
error-project-key-rotated = A chave do projeto mudou. Pede o novo link a um membro.
error-project-rotating = A chave do projeto está a ser mudada. Tenta de novo daqui a pouco.
error-rotation-expired = Esta mudança de chave demorou demasiado e foi cancelada. Começa de novo.
error-rotation-rows-changed = O projeto mudou durante a mudança de chave. Começa de novo.
project-rotated-title = Já não tens acesso a este projeto
project-rotated-body = A chave deste projeto foi mudada. Pede o novo link a quem o administra.
store-locked-title = Os teus dados guardados estão bloqueados
store-locked-body = O Counted não conseguiu abrir os dados guardados neste telemóvel. Desbloqueia o telemóvel e tenta de novo.
store-lost-title = Este telemóvel perdeu a chave dos seus dados
store-lost-body = O Counted já não consegue abrir os dados guardados neste telemóvel. Repõe-no para recomeçar: os projetos guardados na tua conta voltam quando iniciares sessão.
store-retry = Tentar de novo
store-reset = Repor este telemóvel
store-reset-warning = Os projetos que não estão guardados numa conta perdem-se para sempre.
store-reset-confirm = Repor e perdê-los
store-memory-title = Este telemóvel não consegue proteger os teus dados
store-memory-body = O Counted não guarda nada nele. Inicia sessão sempre que abrires a aplicação e tens lá os teus projetos.
set-aside-title = Projetos em falta encontrados: { $count }
set-aside-delete-title = Eliminar estes projetos?
set-aside-delete-message = Este dispositivo vai perdê-los para sempre.
project-rotated-open-link = Abrir um link
rotation-remove-title = Remover { $name } do projeto?
rotation-rotate-title = Mudar a chave do projeto?
rotation-remove-body = Remover um membro implica gerar uma chave nova. Vais ter de partilhar o novo link com as pessoas sem conta.
rotation-rotate-body = Com o link antigo, deixa de ser possível aceder ao projeto. Vais ter de partilhar o novo link com as pessoas sem conta.
rotation-boxed =
    { $count ->
        [0] Nenhum outro membro vai receber a chave automaticamente
        [one] { $count } membro vai receber a chave automaticamente
       *[other] { $count } membros vão receber a chave automaticamente
    }
rotation-by-link-title = Pessoas a quem vais ter de enviar o novo link
rotation-by-link-hint = Estas pessoas não têm conta. Envias-lhes o link logo a seguir.
rotation-names-and = { $first } e { $last }
rotation-names-and-others = { $names } e mais { $count }
rotation-confirm-remove = Remover e mudar a chave
rotation-confirm-rotate = Mudar a chave
claims-reset = Repor quem é quem
claims-reset-title = Repor quem é quem?
claims-reset-body = Cada membro confirma de novo o seu participante.
claims-reset-first = Repõe primeiro quem é quem
claims-unsynced = À espera de uma sincronização
claims-readable = Quem é quem voltou a ser legível
rotation-sealed =
    { $count ->
        [one] { $shown } item cifrado de novo
       *[other] { $shown } itens cifrados de novo
    }
rotation-done-title = Nova chave ativa
rotation-done-removed = { $name } já não faz parte do projeto.
rotation-done-rotated = A chave do projeto mudou.
rotation-done-boxed =
    { $count ->
        [0] Nenhum outro membro recebeu a chave automaticamente.
        [one] { $count } membro recebeu a chave automaticamente.
       *[other] { $count } membros receberam a chave automaticamente.
    }
rotation-new-link =
    { $count ->
        [0] Novo link do projeto
        [one] Novo link para enviar · { $count } pessoa sem conta
       *[other] Novo link para enviar · { $count } pessoas sem conta
    }
rotation-link-renewed = O link foi renovado com sucesso.
security-securing = A proteger…
login-securing-finish = Termina no dispositivo que usaste.
login-securing-recovery = Usar chave de recuperação
login-securing-reset = Repor palavra-passe
security-recovery-check = Por verificar
fault-title = Problema no servidor
fault-waiting = À espera
fault-ask-link = Pedir link
fault-replace-keys = Substituir chaves
fault-ask-message = Podes reenviar-me o link de «{ $name }»?
fault-to-redo = Por refazer
fault-redo-remove = Remover { $name }
manifest-key-change = A mudar a chave
manifest-member-check = À espera de um membro
history-key-changed = Chave do projeto mudada
history-member-removed = { $name } já não faz parte do projeto
history-claim-converted = Associação à conta atualizada: { $name }
project-rotated-row-hint = A chave mudou. Pede o novo link.

## Settings and Friends redesign (docs/plans/friends-settings-redesign.md)
settings-group-sharing = Partilha
settings-group-help = Ajuda e informações
settings-recovery-key-created = Criada
settings-recovery-key-missing = Por criar
settings-recovery-key-replacing = Substituição pendente
settings-password = Palavra-passe
settings-recovery-key-footnote = Sem chave de recuperação, esquecer a palavra-passe apaga as tuas preferências, dados de pagamento e códigos dos amigos.
erase-device-row = Apagar este dispositivo
erase-device-row-hint = Termina a tua sessão e apaga os dados guardados neste dispositivo.
account-delete-hint = Imediato e definitivo.
settings-open-source = Código aberto, AGPL-3.0
settings-upsell-short = Sem conta, os teus projetos ficam neste dispositivo. Com uma, seguem-te para todo o lado, cifrados.
settings-locked-group = Com uma conta
settings-locked-payment-short = Visto por quem te deve dinheiro
payment-methods-title = Métodos de pagamento
payment-methods-row-hint = Partilhados com os teus amigos
payment-methods-intro = Partilhados com os teus amigos. Cifrados com a tua conta.
payment-methods-footnote = Um método de pagamento é partilhado (máx. 20) com os membros dos teus projetos no separador Acertar contas.
payment-method-shared-pill = Partilhado
payment-method-share-groups = Partilhar nos teus grupos
payment-method-label-optional = Nome (opcional)
payment-method-delete-confirm-title = Eliminar este método de pagamento?
payment-method-delete-confirm-message = { $name } deixará de aparecer nos teus projetos.
payment-methods-empty-title = Nenhum método de pagamento
payment-methods-empty-body = Adiciona o teu IBAN ou a tua app de pagamento: quem te deve dinheiro vai vê-lo.
payment-method-masked = { $kind } terminado em { $last }
friends-to-check = Por verificar
friends-code-changed-row = O código dele mudou
friends-own-code = O teu código de segurança
friends-own-code-hint = Os teus amigos veem este código quando abrem a tua página. Se for igual no deles, estão mesmo a convidar-te a ti.
friends-received = Recebidos
friends-received-on = Recebido a { $date }
friends-pending = Pendente
friends-from-project = De um projeto
friends-accept-label = Aceitar o pedido de { $email }
friends-decline-label = Recusar o pedido de { $email }
friends-send = Enviar
friends-sent-hint = Ainda sem conta? Avisa-a: a mensagem convida-a a registar-se com este endereço.
friends-add-shares = Esta pessoa vai ver o teu nome e endereço: { $name }, { $email }
friends-shared-projects = Projetos em comum
friends-shared-count = { $count ->
    [one] { $count } projeto em comum
   *[other] { $count } projetos em comum
}
friends-shared-all = Ver tudo
friends-name-pending = Ainda sem nome
settings-name-title = O teu nome
name-shared-hint = Os teus amigos veem este nome
name-not-shown = Não é possível mostrar este nome. Altera-o.
friends-mail-checkbox = Enviar também um convite por e-mail
friends-mail-helper = O e-mail não é cifrado de ponta a ponta e será tratado pelo nosso fornecedor. O teu endereço aparecerá no e-mail enviado.
friends-mail-learn-more = Saber mais
friends-sent-mail-hint = O Counted envia um e-mail para este endereço, exceto se tiver recebido um convite recentemente ou cancelado a subscrição.
friends-sent-private-hint = Nada saiu da cifra.
friends-add-another = Adicionar outra pessoa
unsubscribe-title = E-mails de convite
unsubscribe-body = Deixar de receber todos os e-mails de convite do Counted neste endereço? Os teus amigos continuam a poder convidar-te na aplicação.
unsubscribe-kept = Para respeitar esta escolha, o Counted guarda uma impressão digital do endereço, nunca o próprio endereço.
unsubscribe-confirm = Nunca me enviar convites por e-mail
unsubscribe-done = Feito. O Counted não voltará a enviar e-mails de convite para este endereço.
friends-their-code = O código de segurança dele
friends-code-compare-hint = Leiam-no juntos. Ele deve ver este mesmo código no topo da página Amigos.
friends-no-key-hint = Ainda não está pronto: a chave dele é criada da próxima vez que abrir o Counted. Até lá, não o podes convidar.
friends-remove-row = Remover dos meus amigos
friends-new-code = Novo código
friends-key-changed-hint-short = Verifiquem este código juntos, fora desta aplicação. Até lá, os convites com ele ficam bloqueados.
friends-kem-changed-title = A chave dele foi substituída
friends-kem-changed-body = A parte pós-quântica da chave dele mudou, mas o código não. Proteger uma conta muda os dois, por isso alguém pode ter substituído esta chave. Os convites com ele continuam bloqueados.
friends-kem-changed-hint = Podes removê-lo e depois enviar um novo pedido: a chave dele será fixada de novo.
friends-key-unsigned-body = As chaves dele não correspondem ao código dele. Os convites com ele continuam bloqueados.
friends-compare-again = Compara de novo
friends-verified = Verificado
friends-verified-hint = Qualquer mudança de chave pede-te para comparar de novo.
friends-qr = Código QR
friends-qr-scan = Ler o QR dele
friends-qr-match = Os códigos coincidem
friends-qr-mark = Marcar verificado
friends-qr-mismatch = Os códigos diferem
friends-qr-none = Nenhum código encontrado
friends-pending-sheet = Pedido enviado, pendente.
friends-withdraw-row = Cancelar o pedido
friends-empty-title = Ainda sem amigos
friends-empty-body = Adiciona alguém por e-mail e depois convida-o para um projeto sem partilhar um link.
friends-requests-empty-title = Nenhum pedido
friends-requests-empty-body = Os pedidos que recebes e envias aparecem aqui.
friends-code-hidden = O teu código está oculto.
friends-code-hidden-body = Uma chave servida para a tua conta não corresponde a este dispositivo. Convites desativados aqui.

### Link preview

share-preview-title = As nossas despesas no Counted
share-preview-description = Abre o link para veres as despesas e quem deve o quê. Sem conta, cifrado no teu dispositivo.

### Currency names

currency-EUR = Euro
currency-AED = Dirham dos Emirados Árabes Unidos
currency-AFN = Afegane afegão
currency-ALL = Lek albanês
currency-AMD = Dram armênio
currency-AOA = Kwanza angolano
currency-ARS = Peso argentino
currency-AUD = Dólar australiano
currency-AWG = Florim arubano
currency-AZN = Manat azeri
currency-BAM = Marco conversível da Bósnia e Herzegovina
currency-BBD = Dólar barbadense
currency-BDT = Taka bengali
currency-BHD = Dinar bareinita
currency-BIF = Franco burundiano
currency-BMD = Dólar bermudense
currency-BND = Dólar bruneano
currency-BOB = Boliviano da Bolívia
currency-BRL = Real brasileiro
currency-BSD = Dólar bahamense
currency-BTN = Ngultrum butanês
currency-BWP = Pula botsuanesa
currency-BYN = Rublo bielorrusso
currency-BZD = Dólar belizenho
currency-CAD = Dólar canadense
currency-CDF = Franco congolês
currency-CHF = Franco suíço
currency-CLP = Peso chileno
currency-CNY = Yuan chinês
currency-COP = Peso colombiano
currency-CRC = Colón costarriquenho
currency-CUP = Peso cubano
currency-CVE = Escudo cabo-verdiano
currency-CZK = Coroa tcheca
currency-DJF = Franco djiboutiano
currency-DKK = Coroa dinamarquesa
currency-DOP = Peso dominicano
currency-DZD = Dinar argelino
currency-EGP = Libra egípcia
currency-ERN = Nakfa da Eritreia
currency-ETB = Birr etíope
currency-FJD = Dólar fijiano
currency-FKP = Libra malvinense
currency-GBP = Libra esterlina
currency-GEL = Lari georgiano
currency-GHS = Cedi ganês
currency-GIP = Libra de Gibraltar
currency-GMD = Dalasi gambiano
currency-GNF = Franco guineano
currency-GTQ = Quetzal guatemalteco
currency-GYD = Dólar guianense
currency-HKD = Dólar de Hong Kong
currency-HNL = Lempira hondurenha
currency-HTG = Gourde haitiano
currency-HUF = Florim húngaro
currency-IDR = Rupia indonésia
currency-ILS = Novo shekel israelense
currency-INR = Rupia indiana
currency-IQD = Dinar iraquiano
currency-IRR = Rial iraniano
currency-ISK = Coroa islandesa
currency-JMD = Dólar jamaicano
currency-JOD = Dinar jordaniano
currency-JPY = Iene japonês
currency-KES = Xelim queniano
currency-KGS = Som quirguiz
currency-KHR = Riel cambojano
currency-KMF = Franco comoriano
currency-KPW = Won norte-coreano
currency-KRW = Won sul-coreano
currency-KWD = Dinar kuwaitiano
currency-KYD = Dólar das Ilhas Cayman
currency-KZT = Tenge cazaque
currency-LAK = Kip laosiano
currency-LBP = Libra libanesa
currency-LKR = Rupia cingalesa
currency-LRD = Dólar liberiano
currency-LSL = Loti lesotiano
currency-LYD = Dinar líbio
currency-MAD = Dirham marroquino
currency-MDL = Leu moldávio
currency-MGA = Ariary malgaxe
currency-MKD = Dinar macedônio
currency-MMK = Quiate mianmarense
currency-MNT = Tugrik mongol
currency-MOP = Pataca macaense
currency-MRU = Ouguiya mauritana
currency-MUR = Rupia mauriciana
currency-MVR = Rupia maldivana
currency-MWK = Kwacha malauiana
currency-MXN = Peso mexicano
currency-MYR = Ringgit malaio
currency-MZN = Metical moçambicano
currency-NAD = Dólar namibiano
currency-NGN = Naira nigeriana
currency-NIO = Córdoba nicaraguense
currency-NOK = Coroa norueguesa
currency-NPR = Rupia nepalesa
currency-NZD = Dólar neozelandês
currency-OMR = Rial omanense
currency-PAB = Balboa panamenho
currency-PEN = Novo sol peruano
currency-PGK = Kina papuásia
currency-PHP = Peso filipino
currency-PKR = Rupia paquistanesa
currency-PLN = Zloty polonês
currency-PYG = Guarani paraguaio
currency-QAR = Rial catariano
currency-RON = Leu romeno
currency-RSD = Dinar sérvio
currency-RUB = Rublo russo
currency-RWF = Franco ruandês
currency-SAR = Riyal saudita
currency-SBD = Dólar das Ilhas Salomão
currency-SCR = Rupia seichelense
currency-SDG = Libra sudanesa
currency-SEK = Coroa sueca
currency-SGD = Dólar singapuriano
currency-SHP = Libra de Santa Helena
currency-SLE = Leone de Serra Leoa
currency-SOS = Xelim somali
currency-SRD = Dólar surinamês
currency-SSP = Libra sul-sudanesa
currency-STN = Dobra de São Tomé e Príncipe
currency-SVC = Colom salvadorenho
currency-SYP = Libra síria
currency-SZL = Lilangeni suazi
currency-THB = Baht tailandês
currency-TJS = Somoni tadjique
currency-TMT = Manat turcomeno
currency-TND = Dinar tunisiano
currency-TOP = Paʻanga tonganesa
currency-TRY = Lira turca
currency-TTD = Dólar de Trinidad e Tobago
currency-TWD = Novo dólar taiwanês
currency-TZS = Xelim tanzaniano
currency-UAH = Hryvnia ucraniano
currency-UGX = Xelim ugandense
currency-USD = Dólar americano
currency-UYU = Peso uruguaio
currency-UZS = Som uzbeque
currency-VES = Bolívar venezuelano
currency-VND = Dong vietnamita
currency-VUV = Vatu de Vanuatu
currency-WST = Tala samoano
currency-XAF = Franco CFA de BEAC
currency-XCD = Dólar do Caribe Oriental
currency-XCG = Caribbean Guilder
currency-XOF = Franco CFA de BCEAO
currency-XPF = Franco CFP
currency-YER = Rial iemenita
currency-ZAR = Rand sul-africano
currency-ZMW = Kwacha zambiano
currency-ZWG = Zimbabwe Gold
badges-title = Os meus emblemas
badges-row-count = { $earned } de { $total }
badges-collection = A minha coleção
badges-family-discovery = Descoberta
badges-family-security = Segurança
badges-family-together = Juntos
badges-family-personal = As minhas despesas
badges-show = Mostrar emblemas
badges-show-hint = A coleção e as mensagens «Emblema obtido»
badges-private = Mais ninguém vê estes emblemas. São calculados no teu dispositivo e não desbloqueiam nada.
badges-earned-toast = Emblema obtido: { $name }.
badges-earned-on = Obtido a { $date }
badges-locked = Ainda não obtido
badge-premier-ticket = Primeiro recibo
badge-premier-ticket-how = Digitaliza um recibo para preencher uma despesa.
badge-touriste = Turista
badge-touriste-how = Adiciona uma despesa numa moeda diferente da do projeto, por exemplo em As minhas despesas.
badge-recurrent = Recorrente
badge-recurrent-how = Cria uma despesa recorrente.
badge-demenagement = Mudança
badge-demenagement-how = Importa um projeto do Tricount.
badge-archiviste = Arquivo
badge-archiviste-how = Exporta um projeto em CSV ou JSON.
badge-hors-ligne = Offline
badge-hors-ligne-how = Altera um projeto sem ligação: a alteração é enviada assim que voltares a estar online.
badge-sur-mesure = À medida
badge-sur-mesure-how = Cria uma categoria personalizada.
badge-cle-de-secours = Chave de reserva
badge-cle-de-secours-how = Guarda a tua chave de recuperação: devolve-te os teus projetos se esqueceres a palavra-passe.
badge-code-verifie = Código verificado
badge-code-verifie-how = Confirma o código de segurança de um amigo depois de uma mudança de chave.
badge-cle-changee = Chave alterada
badge-cle-changee-how = Altera a primeira chave de um projeto.
badge-a-plusieurs = Em companhia
badge-a-plusieurs-how = Alguém entra num dos teus projetos com a própria conta.
badge-premier-ami = Primeira amizade
badge-premier-ami-how = Adiciona alguém aos teus amigos.
badge-coordonnees-partagees = Dados partilhados
badge-coordonnees-partagees-how = Partilha um método de pagamento com os teus amigos.
badge-premier-budget = Primeiro orçamento
badge-premier-budget-how = Define um orçamento em As minhas despesas.
badge-budget-tenu = Orçamento cumprido
badge-budget-tenu-how = Fica abaixo de todos os teus orçamentos durante um mês inteiro em As minhas despesas.
badges-shown = Emblema mostrado
badges-shown-none = Nenhum
badges-shown-hint = Visível para os outros membros dos teus projetos partilhados. Nenhum por predefinição.
badge-premiere-heure = Desde o início
badge-premiere-heure-how = Conta criada antes de 1 de janeiro de 2027.
badge-anniversaire = Aniversário
badge-anniversaire-how = Anos no Counted: { $years }
badge-shown-note = Não diz nada sobre a fiabilidade de ninguém e não dá nenhum direito no projeto.
members-title = Membros
members-hint = Toca num emblema para ver os detalhes.
members-add = Adicionar
members-share-link = Partilhar link
members-add-confirm = Adicionar { $count }
members-added = { $count ->
    [one] Membro adicionado
   *[other] { $count } membros adicionados
}
members-add-friend = Amigo

# First project (docs/plans/onboarding-ux.md)
onboarding-question = Por onde começar?
onboarding-share = Partilhar com amigos
onboarding-track = Acompanhar as minhas despesas
personal-signedout-title = As tuas despesas, só para ti
personal-signedout-line = Numa conta gratuita e cifrada.
personal-signedout-login = Já tenho uma conta
me-sign-in-title = Inicia sessão novamente
me-sign-in-line = Para abrir as tuas despesas neste dispositivo.
me-restart = Recomeçar
add-project-currency-fixed = Fixada na criação.
add-project-next = Seguinte
add-project-people-title = Participantes
add-project-me-placeholder = O teu nome
participants-with = Com
participants-guest-name = Nome
participants-from-friends = Dos meus amigos
project-invite-title = Convida os participantes

santa-title-tag = Amigo secreto online grátis, sem e-mail · Counted
santa-meta-description = Organiza o teu amigo secreto em 2 minutos: sorteio grátis sem conta nem e-mail, com pares a evitar e um link por pessoa.
santa-h1 = Sorteio de amigo secreto
santa-subtitle = Sorteio grátis, em 2 minutos.
santa-chip-no-email = Sem e-mail
santa-chip-no-account = Sem conta
santa-chip-nothing-stored = Nada é guardado
santa-app-link = A app
santa-step-event = 1 · O evento
santa-step-people = 2 · Os participantes
santa-step-draw = 3 · O sorteio
santa-event-name = Nome
santa-event-name-placeholder = Natal em família
santa-event-date = Data
santa-event-budget = Orçamento
santa-event-budget-placeholder = 20 €
santa-rules = Regras para todos
santa-optional = (opcional)
santa-rule-main = Feito à mão
santa-rule-occasion = Em segunda mão, tudo bem
santa-rule-devine = Adivinha quem deu o quê
santa-rule-emballage = Embrulho reutilizável
santa-rule-mot = Com um bilhetinho
santa-rule-other = Mais alguma coisa? (ex.: tema retro)
santa-next = Seguinte
santa-back = Voltar
santa-local-note = Nada sai do teu navegador: o sorteio é feito no teu dispositivo.
santa-organiser-in = Também participo
santa-organiser-name = O teu nome
santa-me = (eu)
santa-add-person = Adicionar um nome
santa-add = Adicionar
santa-remove = Remover { $name }
santa-pairs = Pares a evitar
santa-pairs-hint = Estas duas pessoas não se tiram uma à outra.
santa-pair = { $a } e { $b }
santa-pair-add = Adicionar
santa-pair-remove = Remover este par
santa-min-people = Mínimo de { $count } pessoas.
santa-problem-event = Dá um nome ao evento.
santa-problem-name = Falta um nome.
santa-problem-few = São precisas pelo menos 4 pessoas.
santa-problem-many = No máximo 50 pessoas.
santa-problem-same = Duas pessoas têm o mesmo nome.
santa-problem-no-draw = Não é possível sortear: remove um par a evitar.
santa-kind = Que tipo de sorteio?
santa-kind-secret = Secreto
santa-kind-revealed = Tudo revelado
santa-per-person = Cada um dá um presente a
santa-one-person = 1 pessoa
santa-two-people = 2 pessoas
santa-summary = { $count } pessoas
santa-draw = Sortear
santa-drawn = Sorteio feito
santa-drawn-text = O sorteio está feito, agora podes enviar a cada pessoa o seu link.
santa-see-mine = Ver o meu
santa-share = Partilhar
santa-copy = Copiar o link de { $name }
santa-sent = Enviado
santa-copied = Link copiado.
santa-links-note = Os links ficam neste navegador. Volta a esta página para os enviares de novo.
santa-redraw = Sortear de novo
santa-redraw-warning = Os links já enviados vão mostrar o sorteio antigo. Toca outra vez para confirmar.
santa-new = Novo sorteio
santa-share-message = { $name }, aqui está o teu link para o amigo secreto “{ $event }”. Se não abrir, abre-o no teu navegador.
santa-you-give = { $name }, vais dar um presente a
santa-and = { $a } e { $b }
santa-keep-secret = Guarda segredo! Este link é teu, não o reencaminhes.
santa-all-pairs = Quem dá a quem
santa-cta-title = Vão dividir a conta do jantar?
santa-cta-text = O Counted faz as contas.
santa-cta = Descobrir
santa-organise-mine = Organizar o meu sorteio
santa-bad-link = Este link está incompleto. Pede-o de novo ao organizador.
santa-how = Como funciona
santa-how-1-title = Adiciona os nomes
santa-how-1 = E os pares a evitar, se for preciso. Mínimo de 4 pessoas.
santa-how-2-title = Sorteia
santa-how-2 = Secreto ou tudo revelado. Cada um mima 1 ou 2 pessoas.
santa-how-3-title = Envia os links
santa-how-3 = Por WhatsApp, SMS ou como quiseres. Cada um só vê o seu.
santa-faq = Perguntas
santa-faq-email-q = Preciso de um endereço de e-mail?
santa-faq-email-a = Não. Envias tu os links, pela app de mensagens que preferires.
santa-faq-organiser-q = O organizador pode participar?
santa-faq-organiser-a = Sim. O ecrã dele só lhe mostra o seu próprio resultado.
santa-faq-seen-q = O que veem do nosso sorteio?
santa-faq-seen-a = Nada. O sorteio é feito no teu navegador e cada resultado viaja no link, que o nosso servidor nunca recebe.
santa-faq-lost-q = E se eu perder os links?
santa-faq-lost-a = Ficam 30 dias no navegador que fez o sorteio. Senão, sorteia de novo.
santa-pair-start = Um par a evitar
santa-you = (tu)
santa-intro = O sorteio da tua troca de presentes, em 2 minutos. Cada um recebe o seu link e descobre a quem dá um presente.
santa-tick-free = Grátis, sem conta, sem endereço de e-mail
santa-tick-pairs = Pares a evitar: um casal nunca se tira um ao outro
santa-tick-private = O sorteio é feito no teu navegador: não vemos nada
santa-banner-title = Vão dividir a ceia de Natal?
santa-banner-text = O Counted divide as contas entre amigos. Cifrado, grátis.
santa-banner-cta = Descobrir o Counted
santa-nav-features = Funcionalidades
santa-nav-guides = Guias
santa-nav-help = Ajuda
santa-open-app = Abrir a app
santa-copied-mark = Copiado
santa-copy-short = Copiar
widget-pick = Escolhe um projeto
widget-pick-action = Escolher
widget-gone = Projeto indisponível
widget-new-month = Novo mês
widget-open = Abrir
widget-sheet-title = Widget
widget-hide-amounts = Ocultar montantes
widget-amounts-hidden = Montantes ocultos
widget-you = Tu
widget-pays-next = paga
widget-more =
    { $count ->
        [one] +{ $count } outro
       *[other] +{ $count } outros
    }
widget-owes-you = { $name } deve-te
widget-you-owe = Deves a { $name }
widget-list-empty = Sem projetos
widget-label-balance = Saldo de um projeto
widget-label-list = Os meus projetos
app-fault-title = O Counted deixou de responder
app-fault-reload = Recarregar
boot-old-title = Este navegador é demasiado antigo para o Counted
boot-old-continue = Continuar mesmo assim
engine-old-title = Atualiza o Android System WebView para usar o Counted
error-certificate = Não é possível ligar em segurança. Verifica a data e a hora do telemóvel ou tenta outra rede.
undo = Anular
category-group-with = Agrupar com…
category-group-title = Agrupar «{ $name }»
category-group-confirm = Agrupar
category-group-joined = «{ $name }» contada com «{ $parent }»
category-group-count =
    { $count ->
        [one] { $count } categoria
       *[other] { $count } categorias
    }
category-group-head = principal
category-group-about = Sobre o agrupamento
category-group-about-body = As categorias são agrupadas apenas nas estatísticas. Os projetos mantêm os nomes.
category-group-separate = Separar
category-group-separate-name = Separar «{ $name }»
category-group-separate-all = Separar tudo
category-group-separated = «{ $name }» separada
category-group-separated-all =
    { $count ->
        [one] { $count } categoria separada
       *[other] { $count } categorias separadas
    }
category-group-counted = contada com «{ $name }»
category-group-counted-title = Em Todos os projetos, contada com
category-group-only-you = Só tu vês isto
charts-own-projects =
    { $count ->
        [one] { $count } projeto
       *[other] { $count } projetos
    }
bulk-select = Selecionar
bulk-selected =
    { $count ->
        [one] { $count } selecionada
       *[other] { $count } selecionadas
    }
bulk-all = Tudo
bulk-none = Nenhuma
bulk-category-title = Categoria · { $count }
bulk-category-done =
    { $count ->
        [one] { $count } despesa · { $category }
       *[other] { $count } despesas · { $category }
    }
