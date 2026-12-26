//! Portuguese as Brazil writes it, where that differs.

use super::{Tongue, Words, portuguese};

pub const WORDS: Words = Words {
    tongue: Tongue::Brazilian,
    next_part: "Próxima parte",
    leap: "ir para o texto",
    anchor: "link para esta parte",
    nearby: "Continue lendo",
    years: "Anos",
    sections: "Seções",
    by_mail: "publicações por e-mail",
    reply: "responder por e-mail",
    busy: "Muitas buscas ao mesmo tempo. Tente de novo em alguns segundos.",
    search: "Buscar",
    first: |n, all| format!("As primeiras {n} de {all}. Adicione uma palavra."),
    looked: |n, all| format!("Só as páginas mais recentes foram pesquisadas, {n} de {all}."),
    feed: "Isto é um feed. Coloque o endereço num leitor de feeds para saber das novas publicações, ou num serviço que envie feeds por e-mail.",
    ..portuguese::WORDS
};
