use std::collections::BTreeMap;
use std::io::{Error, Result};

use heck::{ToShoutySnakeCase as _, ToUpperCamelCase as _};
use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use serde::Deserialize;

/// One drawing, as `piece.js` tells it.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Piece {
    /// Its left, top, width and height.
    #[serde(rename = "box")]
    view: [f64; 4],
    /// Whether it is crayon, with the paper showing through.
    grain: bool,
    strokes: Vec<Stroke>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Stroke {
    d: String,
    tone: String,
    /// How wide the line is; none for a filled shape.
    width: Option<f64>,
    #[serde(default)]
    part: Part,
}

/// What of the little guy a stroke is.
#[derive(Deserialize, Default, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
enum Part {
    #[default]
    Body,
    Head,
    Ground,
}

impl Piece {
    /// The Rust file that holds these drawings, a constant for each.
    pub fn source(pieces: &BTreeMap<String, Self>) -> Result<String> {
        let consts = pieces.iter().map(|(name, piece)| {
            let ident = format_ident!("{}", name.to_shouty_snake_case());
            let doc = format!(" `{name}` of `art/piece.js`.");
            let drawing = piece.tokens();
            quote! { #[doc = #doc] pub const #ident: Drawing = #drawing; }
        });
        let file = quote! {
            //! Written by `cargo xtask draw`.

            use unspliced::css::Num;
            use unspliced::svg::ViewBox;

            use crate::drawing::{Drawing, Stroke, Tone};

            #(#consts)*
        };
        Ok(prettyplease::unparse(&syn::parse2(file).map_err(Error::other)?))
    }

    fn tokens(&self) -> TokenStream {
        let Self { view: [left, top, width, height], grain, strokes } = self;
        let strokes = strokes.iter().map(|Stroke { d, tone, width, part }| {
            let tone = format_ident!("{}", tone.to_upper_camel_case());
            let width = width.map_or_else(|| quote!(None), |width| quote!(Some(Num::rounded(#width))));
            let ground = *part == Part::Ground;
            quote! { Stroke { path: #d, tone: Tone::#tone, width: #width, ground: #ground } }
        });
        quote! {
            Drawing { view: ViewBox::new(Num::rounded(#width), Num::rounded(#height)).at(Num::rounded(#left), Num::rounded(#top)), grain: #grain, strokes: &[#(#strokes),*] }
        }
    }
}
