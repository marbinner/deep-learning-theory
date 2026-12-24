//! The catalogue: the entries of each family in a table that sorts by any column and puts the
//! entries that a reader ticks side by side, the page that lists the families, and what the
//! page of an entry shows of its family. An entry is a definition with a `family`; the
//! families and their properties are the table `FAMILIES` in `dlt-core`.

use maud::{Markup, PreEscaped, html};

use dlt_core::catalogue::{Datum, entries, entry_name, year};
use dlt_core::config::site_page;
use dlt_core::model::{FAMILIES, Family, FamilyProp, Form, NoteType};

use crate::page::{Ctx, Page, counted, layout};

/// The address of the table of a family, from the root of the site.
pub fn family_path(family: &Family) -> String {
    format!("catalogue/{}/", family.key)
}

/// The value of one property of an entry, as a page shows it: a formula set as maths, an
/// address as a link, an entry as a link to its page.
fn value(ctx: &Ctx, prop: &FamilyProp, datum: &Datum) -> Markup {
    match datum {
        Datum::Formula(tex) => match dlt_core::math::render(tex, false) {
            Ok(set) => html! { (PreEscaped(set)) },
            Err(_) => html! { code { (tex) } },
        },
        Datum::Address(address) => {
            let shown = address.split("://").nth(1).unwrap_or(address).split('/').next().unwrap_or(address);
            html! { a.external href=(address) { (shown) } }
        }
        Datum::Links(links) => html! {
            @for (k, link) in links.iter().enumerate() {
                @if k > 0 { ", " }
                (ctx.target_link(&link.target))
            }
        },
        other => html! { (other.words(prop, ctx.vault)) },
    }
}

/// The statements that name an entry: those that hold for it, rest on it or are about it.
/// What other entries say of it, as being built from it, is in the box of its page.
pub fn statements_about(ctx: &Ctx, i: usize) -> Vec<usize> {
    let skip = [dlt_core::model::link_prop("built-from"), dlt_core::model::link_prop("variant-of")];
    let mut found: Vec<usize> = ctx
        .an
        .relations
        .iter()
        .filter(|r| r.to == i && !skip.contains(&r.prop))
        .map(|r| r.from)
        .filter(|&from| {
            let note = &ctx.vault.notes[from];
            note.kind.is_statement() && note.family.is_none()
        })
        .collect();
    found.extend(
        ctx.an.embedded_in[i]
            .iter()
            .copied()
            .filter(|&s| ctx.vault.notes[s].kind.is_statement()),
    );
    found.sort_unstable();
    found.dedup();
    found
}

/// What the box at the margin of an entry's page shows of its family: every property, in its
/// groups, with its value or a dash where the entry does not give one.
pub fn infobox_rows(ctx: &Ctx, i: usize) -> Markup {
    let note = &ctx.vault.notes[i];
    let Some(family) = note.family else { return html! {} };
    // The values of the entry, in the order of the properties of its family.
    let given: Vec<Option<&Datum>> = note.values.iter().map(Option::as_ref).collect();
    let mut starts = Vec::new();
    let mut at = 0;
    for group in family.groups {
        starts.push(at);
        at += group.props.len();
    }
    html! {
        div.infobox-family {
            @for (group, start) in family.groups.iter().zip(starts) {
                @if family.is_grouped() { h3 { (group.label) } }
                dl {
                    @for (k, prop) in group.props.iter().enumerate() {
                        @let given = given.get(start + k).copied().flatten();
                        dt title=(prop.meaning) { (prop.label) }
                        @match given {
                            Some(datum) => dd { (value(ctx, prop, datum)) },
                            None => dd.missing title="Not given" { "—" },
                        }
                    }
                }
            }
        }
    }
}

/// The section of an entry's page with the statements that name it.
pub fn statements_section(ctx: &Ctx, i: usize) -> Markup {
    let note = &ctx.vault.notes[i];
    let Some(family) = note.family else { return html! {} };
    let found = statements_about(ctx, i);
    html! {
        section.listing.catalogue-statements {
            h2 #about-it { "Statements about it" }
            @if found.is_empty() {
                p { "No statement of the wiki names it yet." }
            } @else {
                p {
                    "The statements of the wiki that name " (entry_name(note))
                    ": those that hold for it or under it, rest on it, or are about it."
                }
                (ctx.described_list(&found))
            }
            p.known-words {
                "It is an entry of the catalogue of "
                a href={ (ctx.prefix) (family_path(family)) } { (family.label.to_lowercase()) }
                ", where it can be compared with the others."
            }
        }
    }
}

/// The text of a cell by which its column is sorted: a number for a number, words otherwise,
/// and nothing where the entry gives no value.
fn sort_key(ctx: &Ctx, prop: &FamilyProp, datum: Option<&Datum>) -> String {
    match datum {
        None => String::new(),
        Some(datum) => match datum.number() {
            Some(number) => number.to_string(),
            None => datum.words(prop, ctx.vault).to_lowercase(),
        },
    }
}

fn is_numeric(form: Form) -> bool {
    matches!(form, Form::Count | Form::Amount)
}

/// The table of a family: a row for each entry, a column for each property.
fn table(ctx: &Ctx, family: &Family, found: &[usize]) -> Markup {
    let grouped = family.is_grouped();
    html! {
        div.table-wrap {
            table.sortable.catalogue-table #catalogue-table data-family=(family.key) {
                caption.sr-only { (family.label) ", one row for each entry" }
                thead {
                    @if grouped {
                        tr.group-head {
                            td colspan="2" {}
                            @for group in family.groups {
                                th scope="colgroup" colspan=(group.props.len()) { (group.label) }
                            }
                            td {}
                        }
                    }
                    tr {
                        th scope="col" data-type="text" { "Name" }
                        th scope="col" data-type="number" data-key="year" data-group="" { "Year" }
                        @for group in family.groups {
                            @for prop in group.props {
                                th scope="col"
                                    title=(prop.meaning)
                                    data-type=(if is_numeric(prop.form) { "number" } else { "text" })
                                    data-key=(prop.key)
                                    data-group=(if grouped { group.label } else { "" })
                                { (prop.label) }
                            }
                        }
                        th scope="col" data-type="number" title="How many statements of the wiki name the entry" { "Statements" }
                    }
                }
                tbody {
                    @for &i in found {
                        @let note = &ctx.vault.notes[i];
                        @let year = year(ctx.vault, note);
                        @let statements = statements_about(ctx, i).len();
                        tr data-slug=(dlt_core::vault::slugify(entry_name(note))) data-name=(entry_name(note)) {
                            th scope="row" data-sort=(entry_name(note).to_lowercase()) {
                                a.wikilink href=(ctx.href(i)) title=(note.summary) { (entry_name(note)) }
                            }
                            td.num data-sort=(year.map(|y| y.to_string()).unwrap_or_default()) data-value=(year.map(|y| y.to_string()).unwrap_or_default()) {
                                @if let Some(year) = year { (year) } @else { span.missing { "—" } }
                            }
                            @for (prop, given) in family.props().zip(note.values.iter()) {
                                @let given = given.as_ref();
                                td class=(if is_numeric(prop.form) { "num" } else { "" })
                                    data-sort=(sort_key(ctx, prop, given))
                                    data-value=(given.map(|datum| datum.key(ctx.vault)).unwrap_or_default())
                                {
                                    @match given {
                                        Some(datum) => (value(ctx, prop, datum)),
                                        None => span.missing title="Not given" { "—" },
                                    }
                                }
                            }
                            td.num data-sort=(statements) { (statements) }
                        }
                    }
                }
            }
        }
    }
}

/// The page of one family: its entries in a table, the entries that are planned, and how to
/// add one.
pub fn family_page(ctx: &Ctx, family: &Family) -> String {
    let found = entries(ctx.vault, family);
    let mut planned: Vec<_> = ctx
        .an
        .wanted
        .values()
        .filter(|w| w.family == Some(family.key) && !w.listed_on.is_empty())
        .collect();
    planned.sort_by_key(|w| w.name.to_lowercase());
    let path = family_path(family);
    let main = html! {
        article {
            header.page-head {
                nav.crumbs { a href={ (ctx.prefix) "catalogue/" } { "Methods, models and data" } }
                h1.page-title { (family.label) }
                p.page-summary { (family.about) }
            }
            div.body {
                @if found.is_empty() {
                    p { "The catalogue has no entry of this family yet." }
                } @else {
                    p {
                        (counted(found.len(), "entry", "entries")) ". Each is a definition of the wiki with the properties below; a dash is a property that its sources do not give. "
                        "Press the heading of a column to sort by it. "
                        span.compare-hint hidden { "Tick two or more entries and press Compare to see them side by side, property by property." }
                    }
                    div.catalogue-tools #catalogue-tools hidden {
                        button.compare-button type="button" #compare-button disabled { "Compare" }
                        " "
                        button type="button" #compare-clear disabled { "Clear" }
                        " "
                        span #compare-count aria-live="polite" {}
                    }
                    (table(ctx, family, &found))
                    section.catalogue-compare #catalogue-compare hidden aria-labelledby="compare-title" {
                        h2 #compare-title tabindex="-1" { "Side by side" }
                        p {
                            label {
                                input type="checkbox" #compare-differ;
                                " Only the properties in which they differ"
                            }
                            " · "
                            a #compare-link href="" { "Link to this comparison" }
                        }
                        div.table-wrap #compare-table {}
                    }
                }
                @if !planned.is_empty() {
                    h2 #planned { "Planned" }
                    p {
                        "Entries that a hub plans and nobody has written: "
                        @for (k, w) in planned.iter().enumerate() {
                            @if k > 0 { ", " }
                            (ctx.target_link(&w.name))
                        }
                        "."
                    }
                }
                h2 #properties { "The properties" }
                @for group in family.groups {
                    @if family.is_grouped() { h3 { (group.label) } }
                    dl.family-props {
                        @for prop in group.props {
                            dt { (prop.label) " " code { (prop.key) } }
                            dd { (prop.meaning) ". " span.gloss { "Takes " (dlt_core::schema::form(prop.form)) "." } }
                        }
                    }
                }
                p.known-words {
                    "To add an entry: " code { "dlt new definition \"<Name>\" --family " (family.key) }
                    ", or plan it on a hub with " code { "- [[<Name>]] (" (family.key) ") — one sentence." }
                    " New entries get " code { "kind: " (family.kind) }
                    @if !family.axis.is_empty() {
                        " and " code { "axis: " (dlt_core::model::Axis::keys(family.axis)) }
                    }
                    ". " (ctx.target_link("Note types and properties")) " says what each property holds."
                }
            }
        }
    };
    // A page of the wiki can have the same name, as "Activation functions" does: this one is
    // the table.
    let title = format!("{}, compared", family.label);
    layout(ctx, &Page::of(&title, family.about, &path), main)
}

/// The page that lists the families, with what each holds and how many entries it has.
pub fn index_page(ctx: &Ctx) -> String {
    let page = site_page("catalogue").expect("a page of the site");
    let counts: Vec<(usize, usize)> = FAMILIES
        .iter()
        .map(|family| {
            let planned = ctx
                .an
                .wanted
                .values()
                .filter(|w| w.family == Some(family.key) && !w.listed_on.is_empty())
                .count();
            (entries(ctx.vault, family).len(), planned)
        })
        .collect();
    let total: usize = counts.iter().map(|(written, _)| written).sum();
    let main = html! {
        article {
            header.page-head {
                h1.page-title { (page.title) }
                p.page-summary { (page.about) }
            }
            div.body {
                p {
                    "Every entry is a definition of the wiki, from its source, that belongs to a family. "
                    "The family gives it properties, such as whether an activation function is smooth or how many layers a trained model has, "
                    "so that the entries of a family can be sorted and compared. Results that hold for an entry name it, and its page lists them. "
                    (counted(total, "entry", "entries")) " so far."
                }
                table.known-matrix.catalogue-families {
                    thead {
                        tr {
                            th scope="col" { "Family" }
                            th scope="col" { "What it holds" }
                            th.num scope="col" { "Entries" }
                            th.num scope="col" { "Planned" }
                        }
                    }
                    tbody {
                        @for (family, (written, planned)) in FAMILIES.iter().zip(&counts) {
                            tr {
                                th scope="row" { a href={ (ctx.prefix) (family_path(family)) } { (family.label) } }
                                td { (family.about) }
                                td.num { (written) }
                                td.num { (planned) }
                            }
                        }
                    }
                }
                p.known-words {
                    "To add an entry: " code { "dlt new definition \"<Name>\" --family <family>" }
                    ". " code { "dlt schema" } " lists the families with their properties, and "
                    code { "dlt compare \"<Name>\" \"<Name>\"" } " puts entries of one family side by side."
                }
            }
        }
    };
    layout(ctx, &Page::of(page.title, page.about, page.path), main)
}

/// Whether a note is an entry of the catalogue.
pub fn is_entry(note: &dlt_core::vault::Note) -> bool {
    note.kind == NoteType::Definition && note.family.is_some()
}
