//! The declarations in the `css!` sheets of a file, which rules about them read.

use proc_macro2::{Delimiter, TokenStream, TokenTree};
use syn::visit::Visit;

/// One `name: value` of a sheet.
pub struct Declaration {
    pub name: String,
    pub value: TokenStream,
}

/// Every declaration of a file.
#[derive(Default)]
pub struct Sheet(pub Vec<Declaration>);

impl Sheet {
    pub fn of(file: &syn::File) -> Self {
        let mut sheet = Self::default();
        sheet.visit_file(file);
        sheet
    }

    /// Rules, and rules in them, down to the declarations.
    fn block(&mut self, tokens: TokenStream) {
        let mut line = Vec::new();
        for token in tokens {
            match token {
                TokenTree::Group(group) if group.delimiter() == Delimiter::Brace => {
                    let head: String = line.drain(..).map(|token: TokenTree| token.to_string()).collect();
                    // What it says is of the file: the weights that are in it, and how tall its letters are.
                    if head != "@font-face" {
                        self.block(group.stream());
                    }
                }
                TokenTree::Punct(end) if end.as_char() == ';' => self.declaration(std::mem::take(&mut line)),
                token => line.push(token),
            }
        }
        // The last one of a block needs no `;`.
        self.declaration(line);
    }

    fn declaration(&mut self, line: Vec<TokenTree>) {
        let colon = |token: &TokenTree| matches!(token, TokenTree::Punct(mark) if mark.as_char() == ':');
        let mut tokens = line.into_iter();
        let name: String = tokens.by_ref().take_while(|token| !colon(token)).map(|token| token.to_string()).collect();
        self.0.push(Declaration { name, value: tokens.collect() });
    }
}

impl<'ast> Visit<'ast> for Sheet {
    fn visit_macro(&mut self, call: &'ast syn::Macro) {
        if call.path.segments.last().is_some_and(|name| name.ident == "css") {
            self.block(call.tokens.clone());
        }
    }
}
