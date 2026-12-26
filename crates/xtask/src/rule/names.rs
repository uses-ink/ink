use heck::ToSnakeCase as _;
use syn::visit::Visit;

use super::Rule;
use crate::repo::Repo;

/// Nothing is called by a word that says nothing of what it does.
pub struct Names;

impl Names {
    const BANNED: [&str; 13] = [
        "util", "helper", "common", "misc", "manager", "service", "handler", "data", "info", "types", "base", "core",
        "shared",
    ];
}

/// The names a file gives to what it declares.
#[derive(Default)]
struct Declared(Vec<String>);

impl Declared {
    fn add(&mut self, name: &syn::Ident) {
        self.0.push(name.to_string());
    }
}

impl<'ast> Visit<'ast> for Declared {
    fn visit_item(&mut self, item: &'ast syn::Item) {
        match item {
            syn::Item::Const(item) => self.add(&item.ident),
            syn::Item::Enum(item) => self.add(&item.ident),
            syn::Item::Mod(item) => self.add(&item.ident),
            syn::Item::Static(item) => self.add(&item.ident),
            syn::Item::Struct(item) => self.add(&item.ident),
            syn::Item::Trait(item) => self.add(&item.ident),
            syn::Item::Type(item) => self.add(&item.ident),
            _ => {}
        }
        syn::visit::visit_item(self, item);
    }

    fn visit_item_fn(&mut self, function: &'ast syn::ItemFn) {
        // The name of a test is a sentence.
        let test =
            |attribute: &syn::Attribute| attribute.path().segments.last().is_some_and(|last| last.ident == "test");
        if !function.attrs.iter().any(test) {
            self.add(&function.sig.ident);
        }
        syn::visit::visit_item_fn(self, function);
    }

    fn visit_item_impl(&mut self, item: &'ast syn::ItemImpl) {
        // What a trait asks for was named by the trait.
        if item.trait_.is_none() {
            let functions = item.items.iter().filter_map(|item| match item {
                syn::ImplItem::Fn(function) => Some(&function.sig.ident),
                _ => None,
            });
            functions.for_each(|name| self.add(name));
        }
        syn::visit::visit_item_impl(self, item);
    }

    fn visit_trait_item_fn(&mut self, function: &'ast syn::TraitItemFn) {
        self.add(&function.sig.ident);
        syn::visit::visit_trait_item_fn(self, function);
    }

    fn visit_variant(&mut self, variant: &'ast syn::Variant) {
        self.add(&variant.ident);
        syn::visit::visit_variant(self, variant);
    }

    fn visit_field(&mut self, field: &'ast syn::Field) {
        field.ident.iter().for_each(|name| self.add(name));
        syn::visit::visit_field(self, field);
    }

    fn visit_pat_ident(&mut self, bound: &'ast syn::PatIdent) {
        self.add(&bound.ident);
        syn::visit::visit_pat_ident(self, bound);
    }
}

impl Rule for Names {
    const NAME: &'static str = "names";

    fn breaches(repo: &Repo) -> Vec<(String, String)> {
        let mut breaches = Vec::new();
        for (place, source) in repo.sources() {
            let mut declared = Declared::default();
            match source {
                Ok(file) => declared.visit_file(file),
                Err(error) => breaches.push((place.to_owned(), error.to_string())),
            }
            for name in declared.0 {
                if let Some(word) = name.to_snake_case().split('_').find(|word| Self::BANNED.contains(word)) {
                    breaches.push((place.to_owned(), format!("{name}: {word} says nothing of what it does")));
                }
            }
        }
        breaches
    }
}
