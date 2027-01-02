//! Every word the user reads, in one place and in three languages.
use money::{Cents, Day, Group, Kind, Unit, Use};
use std::cell::Cell;

/// Arabic, French, English.
pub const LANGS: [(&str, &str); 3] = [("ar", "العربية"), ("fr", "Français"), ("en", "English")];

thread_local! {
    static LANG: Cell<usize> = const { Cell::new(2) };
    static CURRENCY: Cell<usize> = const { Cell::new(0) };
}
/// The app draws everything again after this.
pub fn set(lang: usize, currency: usize) {
    LANG.set(lang);
    CURRENCY.set(currency.min(2));
}
fn lang() -> usize {
    LANG.get()
}

/// name: "Arabic", "French", "English";
macro_rules! words {
    ($($name:ident: $ar:literal, $fr:literal, $en:literal;)*) => { $(pub fn $name() -> &'static str { [$ar, $fr, $en][lang()] })* };
}
/// The same, with {x} and {y} to fill.
macro_rules! phrases {
    ($($name:ident: $ar:literal, $fr:literal, $en:literal;)*) => { $(fn $name(x: &str, y: &str) -> String { [$ar, $fr, $en][lang()].replace("{x}", x).replace("{y}", y) })* };
}

// ---- amounts ----

pub fn currency(i: usize) -> &'static str {
    [["درهم", "€", "$"], ["MAD", "€", "$"], ["MAD", "€", "$"]][lang()][i.min(2)]
}
pub fn cur() -> &'static str {
    currency(CURRENCY.get())
}
/// 1,240.50, or 1 240,50 in French.
pub fn num(c: Cents) -> String {
    let s = money::money(c);
    if lang() == 1 { s.chars().map(|c| match c { ',' => '\u{a0}', '.' => ',', c => c }).collect() } else { s }
}
/// With centimes even when they are 0, if asked.
pub fn num_as(c: Cents, centimes: bool) -> String {
    let zeros = if !centimes || c % 100 != 0 { "" } else if lang() == 1 { ",00" } else { ".00" };
    num(c) + zeros
}
/// An amount inside a sentence. Stays in one piece in Arabic too.
pub fn amount(c: Cents) -> String {
    format!("\u{2066}{}\u{2069}\u{a0}{}", num(c), cur())
}
/// Keeps an Arabic name from mixing with the words and numbers around it.
fn name(s: &str) -> String {
    format!("\u{2068}{s}\u{2069}")
}

// ---- dates ----

const MONTHS: [[&str; 12]; 3] = [
    ["يناير", "فبراير", "مارس", "أبريل", "ماي", "يونيو", "يوليوز", "غشت", "شتنبر", "أكتوبر", "نونبر", "دجنبر"],
    ["janvier", "février", "mars", "avril", "mai", "juin", "juillet", "août", "septembre", "octobre", "novembre", "décembre"],
    ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"],
];
const SHORT_MONTHS: [[&str; 12]; 3] = [
    MONTHS[0],
    ["Jan", "Fév", "Mars", "Avr", "Mai", "Juin", "Juil", "Août", "Sept", "Oct", "Nov", "Déc"],
    ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"],
];
const DAYS: [[&str; 7]; 3] = [
    ["الأحد", "الاثنين", "الثلاثاء", "الأربعاء", "الخميس", "الجمعة", "السبت"],
    ["Dimanche", "Lundi", "Mardi", "Mercredi", "Jeudi", "Vendredi", "Samedi"],
    ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"],
];
const SHORT_DAYS: [[&str; 7]; 3] = [
    ["أحد", "اثنين", "ثلاثاء", "أربعاء", "خميس", "جمعة", "سبت"],
    ["dim.", "lun.", "mar.", "mer.", "jeu.", "ven.", "sam."],
    ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"],
];

fn capital(s: &str) -> String {
    let mut c = s.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().chain(c).collect())
}
pub fn month_name(m: u32) -> String {
    capital(MONTHS[lang()][m as usize - 1])
}
pub fn short_month(m: u32) -> &'static str {
    SHORT_MONTHS[lang()][m as usize - 1]
}
pub fn short_day(d: Day) -> &'static str {
    SHORT_DAYS[lang()][d.weekday()]
}
pub fn day_month(d: Day) -> String {
    let (_, m, day) = d.ymd();
    format!("{day}{} {}", if lang() == 1 && day == 1 { "er" } else { "" }, MONTHS[lang()][m as usize - 1])
}
pub fn full_day(d: Day) -> String {
    format!("{} {}", DAYS[lang()][d.weekday()], day_month(d))
}
/// The name of a month, or its two ends when it does not start on the 1st.
pub fn month(p: money::Period) -> String {
    let (y, m, d) = p.from.ymd();
    if d == 1 { format!("{} {y}", month_name(m)) } else { format!("{} – {}", day_month(p.from), day_month(p.to)) }
}
/// With the year, when it is not this one.
pub fn past_day(d: Day, today: Day) -> String {
    let y = d.ymd().0;
    match today.0 - d.0 {
        0 => today_().into(),
        1 => yesterday().into(),
        _ if y == today.ymd().0 => full_day(d),
        _ => format!("{} {y}", day_month(d)),
    }
}
fn days(n: i32) -> String {
    match (lang(), n) {
        (0, 1) => "يوم واحد".into(),
        (0, 2) => "يومين".into(),
        (0, 3..=10) => format!("{n} أيام"),
        (0, _) => format!("{n} يوما"),
        (1, _) => format!("{n} jour{}", if n == 1 { "" } else { "s" }),
        _ => format!("{n} day{}", if n == 1 { "" } else { "s" }),
    }
}
phrases! {
    in_: "بعد {x}", "Dans {x}", "In {x}";
    was_due_: "كان يوم {x}", "C’était le {x}", "Was due on {x}";
    paid_on_: "يوم {x}", "Le {x}", "On {x}";
}
/// When a bill comes: in 6 days, tomorrow, or its date when it is far.
pub fn due(d: Day, today: Day) -> String {
    match d.0 - today.0 {
        n if n < 0 => was_due_(&day_month(d), ""),
        0 => today_().into(),
        1 => tomorrow().into(),
        n if n > 31 => past_day(d, today),
        n => in_(&days(n), ""),
    }
}
pub fn paid_on(d: Day) -> String {
    paid_on_(&day_month(d), "")
}

// ---- names the app gives ----

/// The names of a new user, and of the examples. Written in English in the file, until the user changes them.
pub fn known(s: &str) -> Option<&'static str> {
    const NAMES: [[&str; 3]; 34] = [
        ["كاش", "Espèces", "Cash"], ["البنك", "Banque", "Bank"], ["المدخرات", "Épargne", "Savings"], ["صندوق الاستثمار", "Fonds", "Fund"],
        ["الأكل", "Alimentation", "Food"], ["النقل", "Transport", "Transport"], ["التسوق", "Achats", "Shopping"], ["الفواتير", "Factures", "Bills"],
        ["الصحة", "Santé", "Health"], ["الترفيه", "Loisirs", "Fun"], ["الدراسة", "Études", "Education"], ["السفر", "Voyages", "Travel"],
        ["الهدايا", "Cadeaux", "Gifts"], ["الراتب", "Salaire", "Salary"], ["أخرى", "Divers", "Other"],
        ["قهوة", "Café", "Coffee"], ["الغداء", "Déjeuner", "Lunch"], ["طاكسي", "Taxi", "Taxi"], ["التقدية", "Courses", "Groceries"],
        ["الإنترنت", "Internet", "Internet"], ["الرياضة", "Sport", "Gym"], ["الكراء", "Loyer", "Rent"], ["حاسوب", "Ordinateur", "Laptop"],
        ["الصيدلية", "Pharmacie", "Pharmacy"], ["العشاء", "Dîner", "Dinner"], ["حذاء", "Chaussures", "Shoes"], ["سينما", "Cinéma", "Cinema"],
        ["هدية", "Cadeau", "Gift"], ["حافلة", "Bus", "Bus"], ["ملابس", "Vêtements", "Clothes"], ["سفر", "Voyage", "Trip"],
        ["حفلة", "Concert", "Concert"], ["بيع كتاب قديم", "Vieux livre vendu", "Old book sold"], ["هدية عيد الميلاد", "Cadeau d’anniversaire", "Birthday gift"],
    ];
    NAMES.iter().find(|n| n[2] == s).map(|n| n[lang()])
}

// ---- pages ----

words! {
    today_: "اليوم", "Aujourd’hui", "Today";
    yesterday: "أمس", "Hier", "Yesterday";
    tomorrow: "غدا", "Demain", "Tomorrow";
    home: "الرئيسية", "Accueil", "Home";
    all: "المعاملات", "Opérations", "Transactions";
    bills: "الفواتير", "Factures", "Bills";
    accounts: "الحسابات", "Comptes", "Accounts";
    more: "المزيد", "Plus", "More";
    settings: "الإعدادات", "Réglages", "Settings";
    system: "إعدادات النظام", "Système", "System settings";
    features: "إعدادات الخصائص", "Fonctions", "Feature settings";
    system_sub: "اللغة والعملة وبداية الشهر", "Langue, devise, début du mois", "Language, currency, start of the month";
    appearance: "إعدادات الشكل", "Apparence", "Appearance settings";
    appearance_sub: "الألوان والأزرار والقوائم", "Couleurs, boutons, listes", "Colours, buttons, lists";
    features_sub: "اختر ما يظهر في التطبيق", "Choisissez ce que l’app montre", "Choose what the app shows";
    examples: "أمثلة (في هذه التجربة فقط)", "Exemples (dans cet aperçu)", "Examples (only in this preview)";
    examples_are: "هذه أرقام للمثال. ما تضيفه هنا لا يبقى محفوظا.", "Ce sont des exemples. Ce que vous ajoutez ici n’est pas gardé.", "These numbers are examples. What you add here is not kept.";
    menu: "القائمة", "Menu", "Menu";
}

// ---- buttons ----

words! {
    add: "إضافة", "Ajouter", "Add";
    save: "حفظ", "Enregistrer", "Save";
    delete: "حذف", "Supprimer", "Delete";
    cancel: "إلغاء", "Annuler", "Cancel";
    close: "إغلاق", "Fermer", "Close";
    back: "رجوع", "Retour", "Back";
    next: "التالي", "Suivant", "Next";
    prev: "السابق", "Précédent", "Previous";
    undo: "تراجع", "Annuler", "Undo";
    edit: "تعديل", "Modifier", "Edit";
    see_all: "عرض الكل", "Tout voir", "See all";
    not_this_time: "ليس هذه المرة", "Pas cette fois", "Not this time";
    not_now: "ليس الآن", "Pas maintenant", "Not now";
    change_amount: "تغيير المبلغ", "Changer le montant", "Change amount";
    move_money: "نقل فلوس", "Déplacer de l’argent", "Move money";
    move_: "نقل", "Déplacer", "Move";
}

// ---- first opening ----

words! {
    before: "قبل أن تبدأ", "Avant de commencer", "Before you start";
    agree: "قرأت هذا وأنا موافق", "J’ai lu et j’accepte", "I have read this and I agree";
    continue_: "متابعة", "Continuer", "Continue";
    the_agreement: "الاتفاق", "L’accord", "The agreement";
    agreement_1: "‏T tracker يحسب ويعرض ما تكتبه فقط. أنت من يقرر كل شيء في فلوسك.", "T tracker calcule et montre seulement ce que vous écrivez. Vous décidez de tout pour votre argent.", "T tracker only calculates and shows what you type. You decide everything about your money.";
    agreement_2: "التطبيق لا يعطي نصائح مالية، وليس مسؤولا عن قراراتك، ولا عن الأخطاء أو ضياع البيانات.", "L’app ne donne aucun conseil financier. Elle n’est pas responsable de vos décisions, ni des erreurs ou des données perdues.", "The app gives no financial advice and takes no responsibility for your decisions, or for mistakes or lost data.";
    agreement_3: "بياناتك تبقى في أجهزتك، لذلك احتفظ بنسخة احتياطية.", "Vos données restent sur vos appareils, gardez donc une copie de sauvegarde.", "Your data stays on your devices, so keep a backup.";
}
phrases! { agreed_on_: "وافقت يوم {x}", "Accepté le {x}", "You agreed on {x}"; }
pub fn agreed_on(d: Day) -> String {
    agreed_on_(&day_month(d), "")
}

// ---- home ----

words! {
    have: "عندك الآن", "Vous avez maintenant", "You have now";
    income_month: "دخل لك هذا الشهر", "Reçu ce mois-ci", "Income this month";
    spent_month: "صرفت هذا الشهر", "Dépensé ce mois-ci", "Spent this month";
    by_month: "ما صرفت كل شهر", "Dépensé par mois", "Spent each month";
    by_category: "على ماذا صرفت", "Dépensé pour quoi", "What you spent on";
    latest: "آخر المعاملات", "Dernières opérations", "Latest transactions";
    upcoming: "فواتير قادمة", "Factures à venir", "Upcoming bills";
    add_expense: "أضف مصروفا", "Ajouter une dépense", "Add expense";
    first_expense: "أضف أول مصروف", "Ajouter la première dépense", "Add your first expense";
    type_cash: "اكتب كم عندك كاش", "Écrire combien j’ai en espèces", "Type how much cash you have";
    start_here: "ابدأ من هنا", "Commencez ici", "Start here";
    nothing_day: "لا شيء في هذا اليوم.", "Rien ce jour-là.", "Nothing on this day.";
    day_future: "هذا اليوم لم يأت بعد.", "Ce jour n’est pas encore venu.", "This day has not come yet.";
    nothing_spent: "لم تصرف شيئا بعد هذا الشهر.", "Rien dépensé pour le moment ce mois-ci.", "Nothing spent yet this month.";
    after_bills: "بعد كل فواتير الشهر", "après toutes les factures du mois", "after all the bills of the month";
    paid_all: "دفعتها كلها", "Tout est payé", "I paid all of them";
    days_left: "أيام باقية في الشهر", "Jours restants ce mois", "Days left in the month";
    a_day: "تصرف عادة في اليوم", "Vous dépensez d’habitude par jour", "You usually spend per day";
    left_for_you: "الباقي لك", "Il vous reste", "Left for you";
    unusual: "هل تنتظر هذا الشهر مصروفا غير معتاد؟ مثلا سفر أو عيد ميلاد أو العيد.", "Attendez-vous ce mois-ci une dépense inhabituelle ? Par exemple un voyage, un anniversaire, l’Aïd.", "Do you expect an expense this month that you do not usually have? For example a trip, a birthday, Eid.";
    yes_add: "نعم، أضفه", "Oui, l’ajouter", "Yes, add it";
    no: "لا", "Non", "No";
}
phrases! {
    so_far_: "{x} حتى اليوم", "{x} en cours", "{x} so far";
    left_until_: "يبقى لك حتى {x}", "Il vous reste jusqu’au {x}", "Left for you until {x}";
    over_have_: "صرفت {x} أكثر مما عندك.", "Vous avez dépensé {x} de plus que ce que vous avez.", "You spent {x} more than you have.";
    short_: "ينقصك {x} للفواتير حتى {y}.", "Il vous manque {x} pour les factures jusqu’au {y}.", "You are {x} short for the bills until {y}.";
    ask_: "{x}، {y}. هل دفعتها؟", "{x}, {y}. C’est payé ?", "{x}, {y}. Did you pay it?";
    ask_income_: "{x}، {y}. هل وصلك؟", "{x}, {y}. C’est arrivé ?", "{x}, {y}. Did it come in?";
    title_: "{x}، {y}", "{x}, {y}", "{x}, {y}";
    on_day_: "يوم {x}.", "Le {x}.", "On {x}.";
    as_settings_: "مثل الإعدادات: {x}", "Comme les réglages : {x}", "Like the settings: {x}";
    wait_: "{x} تنتظر جوابك", "{x} attendent votre réponse", "{x} wait for your answer";
    aside_: "هل تضع {x} جانبا في {y}؟", "Mettre {x} de côté dans {y} ?", "Set aside {x} in {y}?";
    aside_part_: "يمكنك الآن وضع {x} جانبا، من أصل {y}.", "Vous pouvez mettre {x} de côté maintenant, sur {y}.", "You can set aside {x} now, of {y}.";
}
pub fn so_far(m: u32) -> String {
    capital(&so_far_(MONTHS[lang()][m as usize - 1], ""))
}
pub fn left_until(to: Day) -> String {
    left_until_(&day_month(to), "")
}
pub fn over_have(c: Cents) -> String {
    over_have_(&amount(c), "")
}
pub fn short_bills(c: Cents, to: Day) -> String {
    short_(&amount(c), &day_month(to))
}
pub fn ask(what: &str, c: Cents, income: bool) -> String {
    if income { ask_income_(&name(what), &amount(c)) } else { ask_(&name(what), &amount(c)) }
}
/// Name and amount over what to do. Hidden, it says only what kind of thing it is.
pub fn notice(n: &money::Notice, hide: bool) -> (String, String) {
    let o = &n.item;
    let title = if hide { if o.income { income() } else { bill() }.into() } else { title_(&name(&o.name), &amount(o.amount)) };
    let text = match (n.early, o.income) {
        (false, false) => did_you_pay().into(),
        (false, true) => did_it_come().into(),
        (true, _) if o.due.0 - n.on.0 == 1 => is_tomorrow().into(),
        _ => on_day_(&day_month(o.due), ""),
    };
    (title, text)
}
pub fn as_settings(days: u32) -> String {
    as_settings_(days_before(days), "")
}
pub fn days_before(n: u32) -> &'static str {
    match n { 0 => off(), 1 => day_1(), _ => day_2() }
}
/// How many wait: 2, or 3 and more.
pub fn wait_for_you(n: usize) -> String {
    let n = match (lang(), n) { (0, 2) => "فاتورتان".into(), (0, 3..=10) => format!("{n} فواتير"), (0, _) => format!("{n} فاتورة"), (1, _) => format!("{n} éléments"), _ => format!("{n} items") };
    wait_(&n, "")
}
pub fn set_aside(c: Cents, all: Cents, place: Option<&str>, usage: Use) -> String {
    let place = place.map_or_else(|| if usage == Use::Save { savings_word() } else { investment() }.to_string(), name);
    if c < all { aside_part_(&amount(c), &amount(all)) } else { aside_(&amount(c), &place) }
}

// ---- why this number ----

words! {
    why: "كيف حسبنا هذا؟", "Comment c’est calculé ?", "How is this calculated?";
    money_to_use: "في الحسابات التي تصرف منها", "Sur les comptes pour dépenser", "In the accounts you spend from";
    bills_to_come: "فواتير لم تدفعها بعد", "Factures pas encore payées", "Bills not paid yet";
    debts_to_pay: "ديون ترجعها هذا الشهر", "Dettes à rendre ce mois-ci", "Debts to pay back this month";
    to_set_aside: "ما ستضعه جانبا", "À mettre de côté", "To set aside";
}
phrases! { borrowed_part_: "من هذه الفلوس {x} سلف.", "{x} de cet argent est emprunté.", "{x} of this money is borrowed."; }
pub fn borrowed_part(c: Cents) -> String {
    borrowed_part_(&amount(c), "")
}

// ---- entries ----

words! {
    expense: "مصروف", "Dépense", "Expense";
    income: "دخل", "Revenu", "Income";
    debt: "سلف", "Dette", "Debt";
    other: "أخرى", "Divers", "Other";
    correction: "تصحيح", "Correction", "Correction";
    new_value: "قيمة جديدة", "Nouvelle valeur", "New value";
    i_lent: "سلفت", "J’ai prêté", "I lent";
    i_borrowed: "تسلفت", "J’ai emprunté", "I borrowed";
    they_paid: "رجعوها لي", "On m’a remboursé", "They paid me back";
    i_paid: "رجعتها", "J’ai remboursé", "I paid back";
    lent_more: "سلفت أكثر", "J’ai prêté plus", "I lent more";
    borrowed_more: "تسلفت أكثر", "J’ai emprunté plus", "I borrowed more";
    started_with: "ما كان عندك في البداية", "Ce que vous aviez au début", "What you had at the start";
}
phrases! {
    between_: "من {x} إلى {y}", "De {x} à {y}", "{x} to {y}";
    move_for_: "نقل، من أجل {x}", "Déplacement, pour {x}", "Move, for {x}";
}
pub fn move_between(a: &str, b: &str) -> String {
    between_(&name(a), &name(b))
}
pub fn move_for(goal: &str) -> String {
    move_for_(&name(goal), "")
}
pub fn kind(k: Kind) -> &'static str {
    match k {
        Kind::Expense => expense(),
        Kind::Income => income(),
        Kind::Move => move_(),
        Kind::Borrowed => i_borrowed(),
        Kind::Lent => i_lent(),
        Kind::PaidBack => i_paid(),
        Kind::GotBack => they_paid(),
        Kind::FixUp | Kind::FixDown => correction(),
        Kind::ValueUp | Kind::ValueDown => new_value(),
    }
}

// ---- the add sheet ----

words! {
    amount_: "المبلغ", "Montant", "Amount";
    name_: "الاسم", "Nom", "Name";
    name_optional: "الاسم (اختياري)", "Nom (facultatif)", "Name (optional)";
    account: "الحساب", "Compte", "Account";
    category: "النوع", "Type", "Category";
    date: "التاريخ", "Date", "Date";
    note: "ملاحظة", "Note", "Note";
    from: "من", "De", "From";
    to: "إلى", "À", "To";
    paid_from: "دفعت من", "Payé avec", "Paid from";
    into: "دخل إلى", "Reçu sur", "Into";
    who: "الشخص", "Qui", "Who";
    more_details: "يوم آخر أو ملاحظة", "Un autre jour, une note", "Another day, a note";
    counts: "يحسب للادخار", "Compte pour l’épargne", "Counts for saving";
    pay_back_by_optional: "الرجوع قبل يوم (اختياري)", "À rendre avant le (facultatif)", "Pay back by (optional)";
    for_goal: "من أجل هدف", "Pour un objectif", "For a goal";
    none: "لا شيء", "Aucun", "None";
    quick: "أزرار سريعة", "Boutons rapides", "Quick buttons";
    day: "اليوم", "Jour", "Day";

    added: "تمت الإضافة", "Ajouté", "Added";
    not_added: "لم تتم الإضافة", "Pas ajouté", "Not added";
    saved: "تم الحفظ", "Enregistré", "Saved";
    deleted: "تم الحذف", "Supprimé", "Deleted";
    will_ask: "سنسألك في ذلك اليوم.", "On vous demandera ce jour-là.", "We will ask you on that day.";
    the_same: "لم يتغير شيء.", "C’est pareil.", "It is the same.";

    need_amount: "اكتب مبلغا، مثل 20 أو 12.50.", "Écrivez un montant, comme 20 ou 12,50.", "Type an amount, like 20 or 12.50.";
    need_name: "اكتب الاسم.", "Écrivez un nom.", "Type a name.";
    need_date: "اختر التاريخ.", "Choisissez une date.", "Choose a date.";
    need_late_date: "اختر تاريخا بعد سنة 2000.", "Choisissez une date après l’an 2000.", "Choose a date after the year 2000.";
    need_past_date: "اختر اليوم أو يوما قبله.", "Choisissez aujourd’hui ou un jour avant.", "Choose today or a day before.";
    need_two_accounts: "اختر حسابين مختلفين.", "Choisissez deux comptes différents.", "Choose two different accounts.";
    need_1_99: "اختر رقما من 1 إلى 99.", "Choisissez un nombre de 1 à 99.", "Choose a number from 1 to 99.";
    need_0_100: "اكتب رقما من 0 إلى 100.", "Écrivez un nombre entier de 0 à 100.", "Type a whole number from 0 to 100.";
    at_most_100: "الادخار والاستثمار معا لا يتجاوزان 100.", "Épargne et investissement ensemble : 100 au maximum.", "Saving and investing together can be 100 at most.";
    goal_elsewhere: "هذا الهدف في حساب آخر.", "Cet objectif est sur un autre compte.", "This goal is in another account.";
    goals_hold_more: "أهدافك فيها أكثر مما سيبقى في هذا الحساب. اختر الهدف الذي تأخذ منه.", "Vos objectifs contiennent plus que ce que ce compte aurait. Choisissez l’objectif d’où vient l’argent.", "Your goals hold more than that account would have. Choose the goal this money comes from.";
}

// ---- the file ----

words! {
    not_open: "لم تفتح بياناتك", "Vos données ne se sont pas ouvertes", "Your data did not open";
    not_open_more: "لم يتغير شيء ولم يحذف شيء. أغلق التطبيق وافتحه من جديد.", "Rien n’a été changé ni supprimé. Fermez l’app et ouvrez-la à nouveau.", "Nothing was changed or deleted. Close the app and open it again.";
}
phrases! { not_saved_: "لم يتم الحفظ. {x}", "Ceci n’a pas été enregistré. {x}", "This was not saved. {x}"; }
pub fn not_saved(why: &str) -> String {
    not_saved_(&name(why), "")
}

// ---- bills ----

words! {
    add_bill: "أضف فاتورة", "Ajouter une facture", "Add a bill";
    bill: "فاتورة", "Facture", "Bill";
    no_bills: "أضف فاتورة أو اشتراكا، مثل الكراء أو الإنترنت. التطبيق يسألك في يومها.", "Ajoutez une facture ou un abonnement, comme le loyer ou internet. L’app vous demande le jour venu.", "Add a bill or a subscription, like rent or internet. The app asks you on its day.";
    none_left: "لا توجد فواتير باقية هذا الشهر.", "Plus aucune facture ce mois-ci.", "No bills left this month.";
    not_paid: "لم تدفعها بعد", "Pas encore payées", "Not paid yet";
    paid: "دفعتها", "Payées", "Paid";
    later: "بعد هذا الشهر", "Après ce mois-ci", "After this month";
    paid_it: "دفعتها", "Payée", "I paid it";
    got_it: "وصلتني", "Reçu", "It came in";
    its_day: "اليوم", "Jour", "Day";
    repeats: "تتكرر", "Se répète", "Repeats";
    every_n: "كل (عدد)", "Tous les (nombre)", "Every (number)";
    every_month: "كل شهر", "Chaque mois", "Every month";
    once: "مرة واحدة", "Une seule fois", "Only once";
    every_week: "كل أسبوع", "Chaque semaine", "Every week";
    every_year: "كل سنة", "Chaque année", "Every year";
    every_day: "كل يوم", "Chaque jour", "Every day";
}
pub fn repeat() -> [(&'static str, &'static str); 5] {
    [("month", every_month()), ("", once()), ("week", every_week()), ("year", every_year()), ("day", every_day())]
}
pub fn unit(u: Option<Unit>) -> &'static str {
    match u {
        None => "",
        Some(Unit::Day) => "day",
        Some(Unit::Week) => "week",
        Some(Unit::Month) => "month",
        Some(Unit::Year) => "year",
    }
}

// ---- accounts and people ----

words! {
    new_account: "حساب جديد", "Nouveau compte", "New account";
    not_counted: "خارج المجموع", "Hors du total", "Not in the total";
    below_zero: "تحت الصفر. افتحه لتصححه.", "Sous zéro. Ouvrez-le pour corriger.", "Below zero. Open it to correct it.";
    entries: "المعاملات", "Opérations", "Transactions";
    no_entries: "لا يوجد شيء هنا بعد.", "Rien ici pour le moment.", "Nothing here yet.";
    no_account: "هذا الحساب لم يعد هنا.", "Ce compte n’est plus ici.", "This account is not here any more.";
    no_person: "هذا الشخص لم يعد هنا.", "Cette personne n’est plus ici.", "This person is not here any more.";
    count_cash: "عد الكاش", "Compter les espèces", "Count your cash";
    correct: "تصحيح المبلغ", "Corriger le montant", "Correct the amount";
    type_value: "اكتب قيمته اليوم", "Écrire la valeur du jour", "Type the value today";
    how_much_now: "كم يوجد فيه الآن؟", "Combien y a-t-il maintenant ?", "How much is there now?";
    use_: "لأجل", "Pour", "Use";
    to_spend: "للصرف", "Dépenser", "To spend";
    savings_word: "المدخرات", "Épargne", "Savings";
    investment: "الاستثمار", "Placement", "Investment";
    in_it_now: "ما يوجد فيه الآن", "Ce qu’il contient", "What is in it now";
    put_in: "ما وضعت فيه", "Vous avez mis", "You put in";
    worth: "يساوي الآن", "Vaut maintenant", "Worth now";
    difference: "الفرق منذ البداية", "Différence depuis le début", "Difference since the start";
    not_assigned: "غير مخصصة لهدف", "Sans objectif", "Not for a goal yet";
    edit_account: "الاسم والنوع", "Nom et usage", "Name and use";
    hide_account: "إخفاء الحساب", "Masquer ce compte", "Hide this account";
    hidden: "مخفية", "Masqués", "Hidden";
    show_again: "إظهار من جديد", "Afficher à nouveau", "Show again";
    is_hidden: "هذا الحساب مخفي. معاملاته محفوظة.", "Il est masqué. Ses opérations sont gardées.", "It is hidden. Its transactions are kept.";
    account_has_plans: "فاتورة أو هدف يستعمل هذا الحساب. غيره أولا.", "Une facture ou un objectif utilise ce compte. Changez-le d’abord.", "A bill or a goal uses this account. Change that first.";
    account_is_last: "هذا هو الحساب الوحيد الذي تصرف منه.", "C’est votre seul compte pour dépenser.", "This is your only account to spend from.";
    people_owe: "لك عند الناس", "On vous doit", "People owe you";
    you_owe_all: "عليك للناس", "Vous devez", "You owe";
    no_debts: "لا توجد ديون الآن.", "Aucune dette pour le moment.", "No debts right now.";
    add_debt: "أضف سلفا", "Ajouter une dette", "Add a debt";
    settled: "لا دين بينكما", "Vous êtes quittes", "You are even";
    they_owe: "لك عنده", "Il vous est dû", "They owe you";
    you_owe_one: "عليك له", "Vous lui devez", "You owe them";
    history: "السجل", "Historique", "History";
    net_worth: "كل ما تملك", "Tout ce que vous avez", "Net worth";
    net_worth_is: "كل الحسابات، زائد ما لك عند الناس، ناقص ما عليك.", "Vos comptes, plus ce qu’on vous doit, moins ce que vous devez.", "Your accounts, plus what people owe you, minus what you owe.";
}
pub fn uses() -> [(&'static str, &'static str); 3] {
    [("spend", to_spend()), ("save", savings_word()), ("invest", investment())]
}
phrases! {
    typed_on_: "كتبتها يوم {x}", "Écrite le {x}", "You typed it on {x}";
    owes_you_: "لك عند {x}", "{x} vous doit", "{x} owes you";
    you_owe_: "عليك لـ {x}", "Vous devez à {x}", "You owe {x}";
    pay_back_by_: "قبل يوم {x}", "Avant le {x}", "Pay back by {x}";
    app_has_: "في التطبيق {x}. الفرق يحفظ كتصحيح.", "L’app a {x}. La différence est gardée comme correction.", "The app has {x}. The difference is saved as a correction.";
    app_has_value_: "في التطبيق {x}. الفرق يحفظ كتغير في القيمة.", "L’app a {x}. La différence est gardée comme changement de valeur.", "The app has {x}. The difference is saved as a change of value.";
    still_: "ما زال فيه {x}. انقلها أولا.", "Il contient encore {x}. Déplacez-les d’abord.", "There is still {x} in it. Move it first.";
}
pub fn typed_on(d: Day) -> String {
    typed_on_(&day_month(d), "")
}
pub fn percent(p: f64) -> String {
    format!("\u{2066}{p:+.1}%\u{2069}")
}
pub fn owes(who: &str, c: Cents) -> String {
    if c >= 0 { owes_you_(&name(who), "") } else { you_owe_(&name(who), "") }
}
pub fn owed(c: Cents) -> &'static str {
    match c { 0 => settled(), c if c > 0 => they_owe(), _ => you_owe_one() }
}
pub fn pay_back_by(d: Day) -> String {
    pay_back_by_(&day_month(d), "")
}
pub fn app_has(c: Cents, invest: bool) -> String {
    if invest { app_has_value_(&amount(c), "") } else { app_has_(&amount(c), "") }
}
pub fn account_has_money(c: Cents) -> String {
    still_(&amount(c), "")
}

// ---- transactions ----

words! {
    search: "ابحث في المعاملات", "Chercher une opération", "Search transactions";
    filters: "تصفية", "Filtres", "Filters";
    clear: "إزالة التصفية", "Effacer les filtres", "Clear the filters";
    filter_all: "الكل", "Tout", "All";
    not_found: "لم نجد شيئا.", "Rien trouvé.", "Nothing found.";
    show_more: "عرض المزيد", "Afficher plus", "Show more";
    all_days: "كل الأيام", "Tous les jours", "All days";
    spent: "صرفت", "Dépensé", "Spent";
    came: "دخل لك", "Reçu", "Income";
    expenses: "المصاريف", "Dépenses", "Spending";
    moves: "النقل", "Déplacements", "Moves";
    corrections: "التصحيحات", "Corrections", "Corrections";
}
pub fn groups() -> [(Group, &'static str); 5] {
    [(Group::Expense, expenses()), (Group::Income, income()), (Group::Move, moves()), (Group::Debt, debts()), (Group::Correction, corrections())]
}
phrases! {
    spent_of_: "صرفت {x} من {y} دخلت لك هذا الشهر", "Vous avez dépensé {x} sur {y} reçus ce mois-ci", "You spent {x} of your {y} income this month";
    left_pct_: "{x}% بقي", "{x} % restant", "{x}% left";
}
pub fn spent_of(c: Cents, of: Cents) -> String {
    spent_of_(&amount(c), &amount(of))
}
pub fn left_pct(n: i64) -> String {
    left_pct_(&n.to_string(), "")
}
pub fn found(n: usize) -> String {
    match (lang(), n) {
        (0, 1) => "معاملة واحدة".into(),
        (0, 2) => "معاملتان".into(),
        (0, 3..=10) => format!("{n} معاملات"),
        (0, _) => format!("{n} معاملة"),
        (1, _) => format!("{n} opération{}", if n == 1 { "" } else { "s" }),
        _ => format!("{n} transaction{}", if n == 1 { "" } else { "s" }),
    }
}

// ---- categories ----

words! {
    categories: "أنواع المصاريف والدخل", "Types de dépenses et revenus", "Categories";
    new_category: "نوع جديد", "Nouveau type", "New category";
    hide: "إخفاء", "Masquer", "Hide";
    name_taken: "هذا الاسم موجود من قبل.", "Ce nom existe déjà.", "There is already one with this name.";
}

// ---- features ----

words! {
    debts: "الديون", "Dettes", "Debts";
    saving: "الادخار", "Épargne", "Saving";
    investing: "الاستثمار", "Investissement", "Investing";
    goals: "الأهداف", "Objectifs", "Goals";
    budgets: "الميزانيات", "Budgets", "Budgets";
    forecast: "توقع آخر الشهر", "Prévision du mois", "End of month";
    reports: "التقارير", "Rapports", "Reports";
    bills_sub: "يسألك في يوم الدفع ويحسب ما بقي لك بعدها.", "Vous demande le jour venu et calcule ce qui reste après.", "Asks you on the day and shows what is left after.";
    debts_sub: "من عليه لك فلوس، ولمن عليك.", "Qui vous doit de l’argent, et à qui vous en devez.", "Who owes you money, and who you owe.";
    saving_sub: "تختار نسبة من الدخل، ويقول لك كم تضع جانبا.", "Vous choisissez un % du revenu, l’app dit combien garder.", "You pick a % of your income, it says how much to keep.";
    investing_sub: "كم وضعت، وكم تساوي الآن.", "Ce que vous avez mis, et ce que ça vaut.", "What you put in, and what it is worth now.";
    goals_sub: "تجمع لشيء معين، مثل حاسوب.", "Vous gardez pour une chose précise, comme un ordinateur.", "You save for one thing, like a laptop.";
    budgets_sub: "تحدد مبلغا للشهر لنوع من المصاريف.", "Vous fixez un montant par mois pour un type de dépense.", "You set a monthly amount for one kind of expense.";
    forecast_sub: "كم سيبقى لك تقريبا في آخر الشهر.", "Ce qu’il restera à peu près à la fin du mois.", "About how much will be left at the end of the month.";
    reports_sub: "أين ذهبت فلوسك في كل شهر.", "Où est parti l’argent, mois par mois.", "Where the money went, month by month.";
    feature_note: "ما توقفه يختفي من التطبيق، وبياناته تبقى محفوظة.", "Ce que vous coupez disparaît, ses données restent.", "What you turn off disappears, its data stays.";

    left_to_aside: "ضع جانبا هذا الشهر", "À mettre de côté ce mois-ci", "Set aside this month";
    next_income: "يبدأ مع الدخل القادم. سنقول لك كم تضع جانبا.", "Cela commence avec votre prochain revenu. On vous dira combien mettre de côté.", "It starts with your next income. We will tell you how much to set aside.";
    how_much_aside: "كم من كل دخل؟", "Combien de chaque revenu ?", "How much of each income?";
    another: "رقم آخر، %", "Un autre nombre, %", "Another number, %";
    off: "لا", "Non", "Off";
    need_account: "تحتاج أولا إلى حساب له.", "Il faut d’abord un compte pour cela.", "You need an account for it first.";
    add_goal: "أضف هدفا", "Ajouter un objectif", "Add a goal";
    no_goals: "لماذا تجمع؟ أضف أول هدف.", "Vous gardez pour quoi ? Ajoutez un objectif.", "What are you saving for? Add a goal.";
    goal: "هدف", "Objectif", "Goal";
    target: "المبلغ الذي تريد جمعه", "Montant à atteindre", "Amount to reach";
    by: "قبل يوم (اختياري)", "Avant le (facultatif)", "By (optional)";
    add_budget: "أضف ميزانية", "Ajouter un budget", "Add a budget";
    no_budgets: "حدد مبلغا للشهر لنوع من المصاريف.", "Fixez un montant par mois pour un type de dépense.", "Set a monthly amount for one kind of expense.";
    budget: "ميزانية", "Budget", "Budget";
    limit: "المبلغ في الشهر", "Montant par mois", "Amount for a month";
    few_budgets: "ميزانية واحدة إلى ثلاث تكفي غالبا.", "Un à trois budgets suffisent d’habitude.", "One to three budgets usually work better.";
}
phrases! {
    done_of_: "وضعت {x} من {y}", "{x} sur {y} déjà fait", "{x} of {y} done";
    of_: "{x} من {y}", "{x} sur {y}", "{x} of {y}";
    left_of_: "باقي {x} من {y}", "reste {x} sur {y}", "{x} left of {y}";
    over_of_: "زدت {x} على {y}", "{x} de plus que {y}", "{x} over {y}";
    each_month_: "{x} كل شهر حتى {y}", "{x} par mois jusqu’au {y}", "{x} a month until {y}";
    guess_for_: "يوم {x} سيبقى لك تقريبا", "Le {x}, il vous restera environ", "On {x} you will have about";
    between_amounts_: "بين {x} و {y}", "entre {x} et {y}", "between {x} and {y}";
    run_out_: "قد تنتهي فلوسك حوالي {x}.", "Vous pourriez manquer d’argent vers le {x}.", "You may run out around {x}.";
    more_days_: "بعد {x} من التسجيل يمكننا أن نتوقع.", "Encore {x} et on pourra estimer.", "{x} more and we can guess.";
    spent_in_: "صرفت في {x}", "Dépensé en {x}", "Spent in {x}";
    less_: "{x} أقل من {y}", "{x} de moins qu’en {y}", "{x} less than in {y}";
    more_: "{x} أكثر من {y}", "{x} de plus qu’en {y}", "{x} more than in {y}";
    same_: "مثل {x}", "Comme en {x}", "The same as in {x}";
}
pub fn done_of(done: Cents, target: Cents) -> String {
    done_of_(&amount(done), &amount(target))
}
pub fn of(a: Cents, b: Cents) -> String {
    of_(&num(a), &amount(b))
}
pub fn left_of(left: Cents, all: Cents) -> String {
    if left < 0 { over_of_(&num(-left), &amount(all)) } else { left_of_(&num(left), &amount(all)) }
}
pub fn each_month(c: Cents, until: Day) -> String {
    each_month_(&amount(c), &day_month(until))
}
pub fn guess_for(to: Day) -> String {
    guess_for_(&day_month(to), "")
}
/// Two whole amounts.
pub fn between(a: Cents, b: Cents) -> String {
    between_amounts_(&format!("\u{2066}{}\u{2069}", num(a)), &format!("\u{2066}{}\u{2069}", num(b)))
}
pub fn run_out(d: Day) -> String {
    run_out_(&day_month(d), "")
}
pub fn more_days(n: i32) -> String {
    more_days_(&days(n), "")
}
pub fn spent_in(m: u32) -> String {
    spent_in_(MONTHS[lang()][m as usize - 1], "")
}
pub fn less_than(now: Cents, before: Cents, m: u32) -> String {
    let month = MONTHS[lang()][m as usize - 1];
    match before - now {
        0 => same_(month, ""),
        d if d > 0 => less_(&amount(d), month),
        d => more_(&amount(-d), month),
    }
}

// ---- reports ----

words! {
    not_recorded: "غير مسجل", "Non noté", "Not recorded";
    in_and_out: "الدخل والمصاريف", "Revenus et dépenses", "Income and spending";
    kept: "بقي من دخل الشهر", "Gardé du mois", "Kept from the month";
    later_reports: "ملفات PDF و Excel تأتي في الخطوات القادمة.", "Les fichiers PDF et Excel arrivent dans les prochaines étapes.", "PDF and Excel files come in the next steps.";
}

// ---- system settings ----

words! {
    language: "اللغة", "Langue", "Language";
    currency_: "العملة", "Devise", "Currency";
    theme: "الألوان", "Couleurs", "Colours";
    usual_look: "ارجع إلى الشكل الأصلي", "Revenir à l’apparence d’origine", "Back to the default";
    purple: "بنفسجي", "Violet", "Purple";
    navy: "أزرق ليلي", "Bleu nuit", "Navy";
    green: "أخضر", "Vert", "Green";
    brightness: "الإضاءة", "Luminosité", "Light or dark";
    auto: "مثل الجهاز", "Comme l’appareil", "Like the device";
    light: "فاتح", "Clair", "Light";
    dark: "داكن", "Sombre", "Dark";
    month_start: "يبدأ الشهر يوم", "Le mois commence le", "Month starts on day";
    notifications: "الإشعارات", "Notifications", "Notifications";
    on: "نعم", "Oui", "On";
    hide_names: "أخف الاسم والمبلغ في الإشعارات", "Cacher le nom et le montant dans les notifications", "Hide the name and amount in notifications";
    did_you_pay: "هل دفعتها؟", "C’est payé ?", "Did you pay it?";
    did_it_come: "هل وصلك؟", "C’est arrivé ?", "Did it come in?";
    is_tomorrow: "غدا.", "C’est demain.", "It is tomorrow.";
    why_allow: "ليذكرك التطبيق بفواتيرك وهو مغلق، يجب أن يسمح له الهاتف بالإشعارات.", "Pour vous rappeler vos factures même fermée, l’app a besoin des notifications du téléphone.", "To remind you of your bills while it is closed, the app needs notifications from the phone.";
    allow: "اسمح بالإشعارات", "Autoriser", "Allow notifications";
    no_notices: "لا أريدها", "Non merci", "No thanks";
    until: "آخر يوم (اختياري)", "Dernier jour (facultatif)", "Last day (optional)";
    need_end: "آخر يوم يجب أن يكون بعد البداية وبعد ما أجبت عنه.", "Le dernier jour doit être après le début et après ce qui a déjà une réponse.", "The last day must be after the start and after what you already answered.";
    remind_one: "ذكرني قبل", "Me rappeler avant", "Remind me before";
    change_bill: "تغيير الفاتورة", "Modifier la facture", "Change the bill";
    remind: "ذكرني بالفاتورة قبل", "Rappel avant une facture", "Remind me before a bill";
    day_1: "يوم", "1 jour", "1 day";
    day_2: "يومين", "2 jours", "2 days";
    usual_amount: "المبلغ المعتاد", "Montant habituel", "Usual amount";
    add_button: "أضف زرا", "Ajouter un bouton", "Add a button";
    later_settings: "المزامنة والنسخة الاحتياطية وكلمة السر تأتي في الخطوات القادمة.", "Synchro, sauvegarde et mot de passe arrivent dans les prochaines étapes.", "Sync, backup and password come in the next steps.";
}
phrases! { delete_this_: "حذف {x}", "Supprimer {x}", "Delete {x}"; }
pub fn delete_this(s: &str) -> String {
    delete_this_(s, "")
}

/// What can be shaped, in the order of `SHAPES`, and the name of each choice.
pub fn shapes() -> [(&'static str, &'static [&'static str]); 7] {
    match lang() {
        0 => [
            ("الأزرار", &["مدورة قليلا", "مربعة", "مدورة"]), ("البطاقات", &["مدورة", "مدورة قليلا", "مربعة"]),
            ("القوائم", &["سطور", "بطاقات منفصلة"]), ("حجم السطور", &["مريح", "مضغوط"]), ("شريط التنقل", &["ثابت", "عائم"]),
            ("المبيان", &["دائرة", "حلقة"]), ("بطاقة الرصيد", &["أمواج", "خط رصيدك"]),
        ],
        1 => [
            ("Boutons", &["Un peu ronds", "Carrés", "Ronds"]), ("Cartes", &["Rondes", "Un peu rondes", "Carrées"]),
            ("Listes", &["Lignes", "Cartes séparées"]), ("Taille des lignes", &["Confortable", "Compacte"]), ("Menu", &["Fixe", "Flottant"]),
            ("Graphique", &["Camembert", "Anneau"]), ("Carte du solde", &["Vagues", "Courbe du solde"]),
        ],
        _ => [
            ("Buttons", &["A little round", "Square", "Round"]), ("Cards", &["Round", "A little round", "Square"]),
            ("Lists", &["Lines", "Separate cards"]), ("Size of the rows", &["Comfortable", "Compact"]), ("Menu", &["Fixed", "Floating"]),
            ("Chart", &["Pie", "Ring"]), ("Balance card", &["Waves", "Line of your balance"]),
        ],
    }
}
