//! `dlt`: linter and static-site generator for the deep learning theory wiki.

use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

use anyhow::{Context, Result, bail};
use clap::{Parser, Subcommand};
use serde_json::json;

use dlt_core::analyze::{Analysis, analyze};
use dlt_core::config::Config;
use dlt_core::model::{Axis, DEFINITION_KIND_VALUES, Diagnostic, NoteType, Severity};
use dlt_core::vault::{Vault, norm};
use dlt_site::{serve, site};

mod change;
mod discover;
mod inbox;
mod search;
mod verify;
mod wasm;

#[derive(Parser)]
#[command(
    name = "dlt",
    version,
    about = "Linter and static-site generator for the deep learning theory wiki"
)]
struct Cli {
    /// Site configuration file.
    #[arg(long, global = true, default_value = "site.yaml")]
    config: PathBuf,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Validate the vault: schema, links, citations, maths. Exits non-zero on errors.
    Check,
    /// Build the static site.
    Build {
        /// Output directory. It is deleted and recreated.
        #[arg(long, default_value = "dist")]
        out: PathBuf,
        /// Build even if the vault has errors.
        #[arg(long)]
        allow_errors: bool,
        /// Leave out the WebAssembly module. The figures are then shown without their controls.
        #[arg(long)]
        no_wasm: bool,
    },
    /// Build, serve locally, and rebuild when the vault changes.
    Serve {
        #[arg(long, default_value = "dist")]
        out: PathBuf,
        #[arg(long, default_value = "127.0.0.1")]
        host: String,
        #[arg(long, default_value_t = 8000)]
        port: u16,
    },
    /// List pages that hubs plan but nobody has written, most linked first.
    Wanted {
        #[arg(long)]
        json: bool,
        /// Show at most this many.
        #[arg(long)]
        limit: Option<usize>,
        /// Show only the pages of this type, for example: phenomenon, or definition for the
        /// planned entries of the catalogue.
        #[arg(long = "type")]
        kind: Option<String>,
        /// Show only the planned entries of this family of the catalogue, for example: activation.
        #[arg(long)]
        family: Option<String>,
    },
    /// List the statements that nobody but their writers has checked, those that the most
    /// pages show first, each with its source, whether it keeps the words of its source, and
    /// who wrote it.
    Unchecked {
        #[arg(long)]
        json: bool,
        /// Show at most this many.
        #[arg(long)]
        limit: Option<usize>,
        /// Show only the statements of this type: result, definition, assumption or conjecture.
        #[arg(long = "type")]
        kind: Option<String>,
        /// Leave out what this contributor wrote: a person's name, or a model and its version.
        /// A note is checked by somebody other than its writers.
        #[arg(long = "not-by")]
        not_by: Option<String>,
    },
    /// Show what is known on a topic, and in which setting: the results and open conjectures on
    /// the subject of an article, by the model system or architecture they are stated for and
    /// by how they are known. Without a name: every topic in numbers, and the settings in
    /// which something is observed or conjectured and nothing is proved.
    Known {
        /// The article. Without it, every article that has results.
        name: Option<String>,
        #[arg(long)]
        json: bool,
        /// List the results and conjectures that name no setting, with the articles they are on.
        #[arg(long)]
        unplaced: bool,
    },
    /// Show where a statement holds, part by part of the setup, or put two statements side by
    /// side: on which parts the two hold under the same conditions, on which the one is within
    /// the other, on which they differ and on which a note does not say. Entries of the
    /// catalogue of one family are put side by side property by property instead, with the
    /// properties in which they differ marked.
    Compare {
        /// A result or a conjecture, and another one to compare it with; or one or more
        /// entries of the catalogue of one family. By name.
        #[arg(required = true)]
        names: Vec<String>,
        #[arg(long)]
        json: bool,
    },
    /// List the conditions that statements hold under, by the part of the setup they restrict
    /// (data, target, architecture, initialization, objective, algorithm, regime, and
    /// trajectory for what is assumed about the run), the weaker above the stronger, each
    /// with the number of statements that hold under it.
    Conditions {
        /// One part of the setup. Without it, all of them.
        part: Option<String>,
        /// List instead the results and conjectures that do not say how they stand to every
        /// part of the setup, each with the parts it leaves out.
        #[arg(long)]
        unrecorded: bool,
        /// List instead the pairs of conditions on one part of the setup that read alike, by
        /// the words of their names and summaries, and between which the wiki records no
        /// order: the most alike first. A pair is one condition under two names, a condition
        /// and a weaker one, or two that only sound alike.
        #[arg(long, conflicts_with = "unrecorded")]
        alike: bool,
        /// With `--alike`, how many pairs to print. `--json` gives all of them.
        #[arg(long, default_value_t = 40)]
        limit: usize,
        #[arg(long)]
        json: bool,
    },
    /// Show what is open: the open problems, written and planned, and the conjectures that
    /// nobody has proved or refuted, each with what states it precisely, what is known so far,
    /// what speaks for it and against it, and the experiment that runs again.
    Open {
        #[arg(long)]
        json: bool,
    },
    /// Show why a phenomenon occurs, as far as the wiki can tell: each explanation that a
    /// statement gives, with the results that support it and those that contradict it, and the
    /// results on the phenomenon that bear on none. Without a name: every phenomenon in numbers.
    Explanations {
        /// The phenomenon. Without it, all of them.
        name: Option<String>,
        #[arg(long)]
        json: bool,
    },
    /// List what would connect the notes that exist: explanations with evidence on both sides
    /// or on neither, results that say opposite things of one setting, phenomena that no
    /// statement explains, original work that others rest on and nobody has checked, and open
    /// problems without a precise conjecture. `wanted` lists the pages that are missing.
    Next {
        /// Only the tasks on this article or about this statement.
        #[arg(long)]
        about: Option<String>,
        /// Show at most this many of each kind. `--json` gives all of them.
        #[arg(long, default_value_t = 5)]
        limit: usize,
        #[arg(long)]
        json: bool,
    },
    /// Find notes, planned pages, papers and figures by what you remember of them: a few words
    /// of the name, an alias, the first letters, an author, or words of the text. Typing errors,
    /// other endings and another order of the words are forgiven.
    Search {
        /// What to look for.
        #[arg(required = true)]
        words: Vec<String>,
        /// Show only one type: a note type such as phenomenon, result or paper, or one of
        /// page, statement, planned, figure and site.
        #[arg(long = "type")]
        kind: Option<String>,
        /// Show at most this many.
        #[arg(long, default_value_t = 10)]
        limit: usize,
        /// Print the matches as JSON.
        #[arg(long)]
        json: bool,
    },
    /// Create a note from its template: dlt new result "Name of the result". For a page that a
    /// hub plans, the name is enough: dlt new "Grokking".
    New {
        /// Note type: concept, phenomenon, framework, model, architecture, foundation, open-problem,
        /// definition, assumption, result, conjecture, paper, path, notation. A planned page has
        /// its type from the hub that plans it, and the type can be left out.
        kind: String,
        /// File name of the note (for papers, the citation key).
        name: Vec<String>,
        /// For an assumption, or a definition of something a setup is built from: the part of
        /// the setup that it restricts, as `dlt schema` lists them. Two are joined by a comma.
        #[arg(long)]
        axis: Option<String>,
        /// For a definition: what it defines. One of object, quantity, property, procedure.
        #[arg(long = "kind")]
        defines: Option<String>,
        /// For a definition that is an entry of the catalogue: its family, as `dlt schema`
        /// lists them. The note then lists the properties of the family, to fill in.
        #[arg(long)]
        family: Option<String>,
    },
    /// Compare the work with the branch it is meant for: what a pull request of it adds, and
    /// whether it keeps the rules for a change. With `--description`, the text of the pull
    /// request is checked as well.
    Change {
        /// The branch or commit to compare with. By default the main branch as the remote has it.
        #[arg(long)]
        base: Option<String>,
        /// A file that holds the description of the pull request.
        #[arg(long)]
        description: Option<PathBuf>,
    },
    /// Print the note graph as JSON.
    Graph,
    /// Print the type system of the wiki: every type of note, every property with the notes
    /// that may have it and the values it takes, every relation with where it starts and where
    /// it leads, and the parts of a setup. The checks use the same tables.
    Schema {
        /// Print it as JSON.
        #[arg(long)]
        json: bool,
    },
    /// Print a page with everything it depends on, as one Markdown file: the statements it
    /// shows written out, the definitions, assumptions and results that those rest on, the
    /// symbols, what is known on the subject and the references. Read it before changing the
    /// page, or give it to a language model to ask about the page.
    Pack {
        /// The article or statement, by name.
        name: String,
    },
    /// List the interactive figures that a note can show, with their controls.
    Figures,
    /// List the experiments that a statement can name.
    Experiments,
    /// Run experiments again and compare what they find with what is expected of them.
    Reproduce {
        /// Names of the experiments to run. Without any, every experiment is run.
        experiments: Vec<String>,
    },
    /// Compare the paper notes with arXiv and the DOI registry, and look for the quote of each
    /// statement in the text of the paper it comes from. Needs the network and `curl`.
    Verify {
        /// Citation keys of the papers and names of the statements to check. Without any,
        /// every paper and every quote is checked.
        papers: Vec<String>,
    },
    /// Ask OpenRouter for possible links between notes. Sends note text and spends API
    /// credits. Requires OPENROUTER_API_KEY in the environment or the repository's .env.
    Discover(discover::Options),
    /// List the papers that are new on arXiv and may belong on a page of the wiki: those with
    /// the name of an article that a hub lists, written or planned, in their title or their
    /// abstract, and no note in the wiki. Nobody has judged them. Needs the network and `curl`.
    Inbox {
        /// A hub. Without it, every hub: a few minutes, since arXiv is asked slowly.
        hub: Option<String>,
        /// How many days back to look.
        #[arg(long, default_value_t = 7)]
        days: u32,
        /// How many candidates to show for a page.
        #[arg(long, default_value_t = 5)]
        limit: usize,
        #[arg(long, conflicts_with = "markdown")]
        json: bool,
        /// Print the list as Markdown, as the weekly issue has it.
        #[arg(long)]
        markdown: bool,
        /// Write the list of each hub as Markdown into a file of its own in this folder,
        /// named after the hub: what the weekly job puts into the issue of each hub.
        #[arg(long, conflicts_with_all = ["json", "markdown"])]
        out: Option<PathBuf>,
    },
    /// Print the text of a cited paper as arXiv renders it, with its formulas as LaTeX, or of an
    /// article as its research site shows it: what a quote is copied from and compared with.
    /// Needs the network and `curl`.
    Source {
        /// The citation key of the paper.
        paper: String,
    },
}

fn main() -> ExitCode {
    match run(Cli::parse()) {
        Ok(code) => code,
        Err(e) => {
            eprintln!("error: {e:#}");
            ExitCode::from(2)
        }
    }
}

fn load(cli: &Cli) -> Result<(Config, Vault, Analysis)> {
    let cfg = Config::load(&cli.config)?;
    // Only the site shows formulas typeset. Every other command needs to know of each formula
    // whether it can be typeset, and keeps what it found for the next run.
    if !matches!(cli.command, Command::Build { .. } | Command::Serve { .. }) {
        dlt_core::math::judge_only(&cfg.root.join(".dlt"));
    }
    let vault = Vault::load(&cfg.vault_dir(), &cfg.vault)?;
    let an = analyze(&cfg, &vault);
    Ok((cfg, vault, an))
}

/// Says what the built site weighs and which kind of file takes the room, and warns when the
/// site nears the most that its host publishes. Where GitHub runs the tool, the warning is
/// marked for it, so that it stands on the run that deployed the site.
fn weigh(out: &std::path::Path, notes: usize) -> Result<()> {
    let weight = site::weigh(out)?;
    let megabytes = |bytes: u64| bytes as f64 / (1u64 << 20) as f64;
    println!(
        "the site weighs {:.0} MB in {} files, {:.0} kB for each note, and its host publishes {:.0} MB at most:",
        megabytes(weight.bytes),
        weight.files,
        weight.bytes as f64 / 1024.0 / notes.max(1) as f64,
        megabytes(site::SITE_MOST)
    );
    for (kind, files, bytes) in &weight.parts {
        println!("  {:>6.0} MB  {files:>6} files  {kind}", megabytes(*bytes));
    }
    let share = weight.bytes as f64 / site::SITE_MOST as f64;
    if share > 0.8 {
        let message = format!(
            "the site is at {:.0}% of the {:.0} MB that its host publishes, and grows with every note: make the pages lighter or move the site before it reaches the limit",
            100.0 * share,
            megabytes(site::SITE_MOST)
        );
        println!("warning[site-weight]: {message}");
        if std::env::var("GITHUB_ACTIONS").is_ok_and(|value| value == "true") {
            println!("::warning title=site-weight::{message}");
        }
    }
    Ok(())
}

/// Prints a finding. Where GitHub runs the tool, the finding is marked for it as well, and
/// GitHub shows it beside the line of the file in the pull request.
fn show(d: &Diagnostic) {
    println!("{d}");
    if std::env::var("GITHUB_ACTIONS").is_ok_and(|value| value == "true") {
        let data = |text: &str| text.replace('%', "%25").replace('\r', "%0D").replace('\n', "%0A");
        let property = |text: &str| data(text).replace(':', "%3A").replace(',', "%2C");
        let level = match d.severity {
            Severity::Error => "error",
            Severity::Warning => "warning",
        };
        let place = if std::path::Path::new(&d.path).is_file() {
            format!("file={},line={},", property(&d.path), d.line.unwrap_or(1))
        } else {
            String::new()
        };
        println!("::{level} {place}title={}::{}", property(d.code), data(&d.message));
    }
}

fn report(vault: &Vault, an: &Analysis) {
    for d in &an.diagnostics {
        show(d);
    }
    let planned = an.wanted.values().filter(|w| !w.listed_on.is_empty()).count();
    println!(
        "{} notes, {} planned pages: {} errors, {} warnings",
        vault.notes.len(),
        planned,
        an.errors(),
        an.warnings()
    );
}

fn run(cli: Cli) -> Result<ExitCode> {
    match &cli.command {
        Command::Check => {
            let (_, vault, an) = load(&cli)?;
            report(&vault, &an);
            Ok(if an.errors() > 0 { ExitCode::FAILURE } else { ExitCode::SUCCESS })
        }
        Command::Search { words, kind, limit, json } => {
            // A search shows no formula, and typesetting them all would take seconds.
            dlt_core::math::leave_untypeset();
            let (cfg, vault, an) = load(&cli)?;
            search::run(&cfg, &vault, &an, &words.join(" "), kind.as_deref(), *limit, *json)?;
            Ok(ExitCode::SUCCESS)
        }
        Command::Discover(options) => {
            dlt_core::math::leave_untypeset();
            let (cfg, vault, an) = load(&cli)?;
            discover::run(&cfg, &vault, &an, options)?;
            Ok(ExitCode::SUCCESS)
        }
        Command::Inbox {
            hub,
            days,
            limit,
            json,
            markdown,
            out,
        } => {
            use dlt_site::history::Moment;
            let (_, vault, an) = load(&cli)?;
            let only = match hub {
                Some(name) => {
                    let found = vault.resolve(name).with_context(|| format!("no note is called \"{name}\""))?;
                    if vault.notes[found].kind != NoteType::Hub {
                        bail!(
                            "{} is {}: name a hub",
                            vault.notes[found].title,
                            vault.notes[found].kind.with_article()
                        );
                    }
                    Some(found)
                }
                None => None,
            };
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |since| since.as_secs() as i64);
            let (from, to) = (Moment::of(now - i64::from(*days) * 86_400).iso_date(), Moment::of(now).iso_date());
            let terms = inbox::terms(&vault, &an, only);
            let pages: BTreeSet<&str> = terms.iter().map(|term| term.page.as_str()).collect();
            eprintln!(
                "asking arXiv for the papers of {from} to {to} that name one of {} pages: about {} seconds",
                pages.len(),
                terms.len().div_ceil(6) * 3
            );
            let (papers, cut_off) = inbox::fetch_papers(&terms, &from.replace('-', ""), &to.replace('-', ""))?;
            let found = inbox::sort(&terms, &papers, &inbox::known(&vault));
            if let Some(out) = out {
                fs::create_dir_all(out).with_context(|| format!("cannot create {}", out.display()))?;
                let mut hubs: Vec<&str> = terms.iter().map(|term| term.hub.as_str()).collect();
                hubs.dedup();
                for hub in hubs {
                    let here: Vec<inbox::Page> = found.iter().filter(|page| page.hub == hub).cloned().collect();
                    let file = out.join(format!("{hub}.md"));
                    fs::write(&file, inbox::markdown(&here, &from, &to, *limit, cut_off))
                        .with_context(|| format!("cannot write {}", file.display()))?;
                    eprintln!("{}: {} pages with candidates", file.display(), here.len());
                }
            } else if *json {
                let list: Vec<_> = found
                    .iter()
                    .map(|page| {
                        json!({
                            "hub": page.hub,
                            "page": page.page,
                            "written": page.written,
                            "candidates": page.candidates.iter().map(|candidate| json!({
                                "arxiv": candidate.paper.id,
                                "title": candidate.paper.title,
                                "authors": candidate.paper.authors,
                                "published": candidate.paper.published,
                                "in_title": candidate.in_title,
                            })).collect::<Vec<_>>(),
                        })
                    })
                    .collect();
                println!(
                    "{}",
                    serde_json::to_string_pretty(&json!({ "from": from, "to": to, "pages": list, "requests_cut_off": cut_off }))?
                );
            } else if *markdown {
                print!("{}", inbox::markdown(&found, &from, &to, *limit, cut_off));
            } else {
                let mut hub = "";
                for page in &found {
                    if page.hub != hub {
                        hub = &page.hub;
                        println!("{hub}");
                    }
                    println!("  {}{}", page.page, if page.written { "" } else { " [planned]" });
                    for candidate in page.candidates.iter().take(*limit) {
                        let paper = &candidate.paper;
                        println!(
                            "      {}  {} ({}, {}){}",
                            paper.id,
                            paper.title,
                            inbox::authors(paper),
                            paper.published,
                            if candidate.in_title { " [in the title]" } else { "" }
                        );
                    }
                    if page.candidates.len() > *limit {
                        println!("      and {} more (--limit shows them)", page.candidates.len() - limit);
                    }
                }
                let papers: BTreeSet<&str> = found
                    .iter()
                    .flat_map(|page| &page.candidates)
                    .map(|candidate| candidate.paper.id.as_str())
                    .collect();
                eprintln!(
                    "{} new papers for {} pages; found by name, and nobody has judged them{}",
                    papers.len(),
                    found.len(),
                    if cut_off > 0 {
                        format!(" ({cut_off} requests were cut off at 100 papers)")
                    } else {
                        String::new()
                    }
                );
            }
            Ok(ExitCode::SUCCESS)
        }
        Command::Source { paper } => {
            let cfg = Config::load(&cli.config)?;
            let vault = Vault::load(&cfg.vault_dir(), &cfg.vault)?;
            print!("{}", verify::source(&cfg.root, &vault, paper)?);
            Ok(ExitCode::SUCCESS)
        }
        Command::Verify { papers } => {
            let cfg = Config::load(&cli.config)?;
            let vault = Vault::load(&cfg.vault_dir(), &cfg.vault)?;
            let mut found = verify::run(&vault, papers)?;
            found.extend(verify::quotes(&cfg.root, &vault, papers)?);
            for d in &found {
                show(d);
            }
            let errors = found.iter().filter(|d| d.severity == Severity::Error).count();
            println!("citations: {errors} errors, {} warnings", found.len() - errors);
            Ok(if errors > 0 { ExitCode::FAILURE } else { ExitCode::SUCCESS })
        }
        Command::Build {
            out,
            allow_errors,
            no_wasm,
        } => {
            let (cfg, vault, an) = load(&cli)?;
            if an.errors() > 0 && !allow_errors {
                for d in an.diagnostics.iter().filter(|d| d.severity == Severity::Error) {
                    println!("{d}");
                }
                bail!("the vault has {} errors; fix them or pass --allow-errors", an.errors());
            }
            let module = if *no_wasm { None } else { Some(wasm::build()?) };
            site::build(&cfg, &vault, &an, out, module.as_deref())?;
            println!(
                "wrote {} pages to {}",
                vault.notes.len() + 15 + dlt_core::model::FAMILIES.len() + dlt_figures::all().len(),
                out.display()
            );
            weigh(out, vault.notes.len())?;
            Ok(ExitCode::SUCCESS)
        }
        Command::Serve { out, host, port } => {
            let module = match wasm::build() {
                Ok(module) => Some(module),
                Err(e) => {
                    eprintln!("warning: the figures are shown without their controls: {e:#}");
                    None
                }
            };
            serve::serve(&cli.config, out, host, *port, module.as_deref())?;
            Ok(ExitCode::SUCCESS)
        }
        Command::Pack { name } => {
            let (cfg, vault, an) = load(&cli)?;
            let note = vault.resolve(name).with_context(|| format!("no note is called \"{name}\""))?;
            if !dlt_site::pack::has_pack(&vault.notes[note]) {
                bail!(
                    "{} is {}: an article or a statement has a pack",
                    vault.notes[note].title,
                    vault.notes[note].kind.with_article()
                );
            }
            let topics = dlt_site::known::topics(&vault, &an);
            print!("{}", dlt_site::pack::pack(&cfg, &vault, &an, &topics, note));
            Ok(ExitCode::SUCCESS)
        }
        Command::Figures => {
            // The figures that `figure` blocks in notes define are known once the vault is read.
            if let Ok(cfg) = Config::load(&cli.config) {
                let _ = Vault::load(&cfg.vault_dir(), &cfg.vault);
            }
            for figure in dlt_figures::all() {
                println!("{}: {}", figure.id, figure.title_text());
                println!("  {}", figure.about_text());
                println!("  in {}", figure.file);
                for control in figure.controls {
                    let choice = match control.kind {
                        dlt_figures::Kind::Range { min, max, step } => format!("from {min} to {max} in steps of {step}"),
                        dlt_figures::Kind::Steps(steps) => steps.iter().map(|step| step.0).collect::<Vec<_>>().join(", "),
                    };
                    println!("  {}: {} ({choice})", control.name, control.label.replace('*', ""));
                }
            }
            Ok(ExitCode::SUCCESS)
        }
        Command::Experiments => {
            for experiment in dlt_experiments::all() {
                println!("{}: {}", experiment.id, dlt_experiments::plain(experiment.title));
                println!("  {}", dlt_experiments::plain(experiment.method));
                println!("  in {}", experiment.file);
            }
            Ok(ExitCode::SUCCESS)
        }
        Command::Reproduce { experiments } => {
            let mut chosen = Vec::new();
            for id in experiments {
                chosen.push(
                    dlt_experiments::find(id).with_context(|| format!("there is no experiment `{id}`; `dlt experiments` lists them"))?,
                );
            }
            if chosen.is_empty() {
                chosen.extend(dlt_experiments::all());
            }
            let mut failed = 0;
            for experiment in &chosen {
                println!("{}: {}", experiment.id, dlt_experiments::plain(experiment.title));
                for finding in experiment.findings().iter() {
                    let holds = finding.holds();
                    failed += usize::from(!holds);
                    println!(
                        "  {} {}: {} (expected {})",
                        if holds { "ok  " } else { "FAIL" },
                        dlt_experiments::plain(&finding.name),
                        dlt_experiments::number(finding.value),
                        finding.expected_text()
                    );
                }
            }
            println!("experiments run: {}; findings not as expected: {failed}", chosen.len());
            Ok(if failed == 0 { ExitCode::SUCCESS } else { ExitCode::FAILURE })
        }
        Command::Open { json } => {
            use dlt_site::front::{self, Conjecture};
            let (cfg, vault, an) = load(&cli)?;
            let notes = &vault.notes;
            let front = front::front(&vault, &an);
            if *json {
                println!("{}", serde_json::to_string_pretty(&front.json(&cfg, &vault))?);
                return Ok(ExitCode::SUCCESS);
            }
            let names = |list: &[usize]| list.iter().map(|&n| notes[n].name.clone()).collect::<Vec<_>>();
            println!("Open problems");
            for problem in &front.problems {
                if !problem.written() {
                    println!("  {} [planned]", problem.name);
                    if !problem.says.is_empty() {
                        println!("      {}", problem.says);
                    }
                    continue;
                }
                println!("  {}", problem.name);
                println!("      {}", problem.says);
                let or = |words: String, none: &str| if words.is_empty() { none.to_string() } else { words };
                println!(
                    "      stated precisely by: {}",
                    or(names(&problem.conjectures).join("; "), "no conjecture yet")
                );
                println!(
                    "      known so far: {}",
                    or(front::known_words(&problem.known), "no literature statement indexed")
                );
                let ids: Vec<_> = problem.experiments.iter().map(|&(id, _)| id).collect();
                println!("      runs again: {}", or(ids.join(", "), "no experiment yet"));
                if !problem.research.is_empty() {
                    println!("      work in this wiki: {}", names(&problem.research).join("; "));
                }
            }
            let print = |entry: &Conjecture| {
                println!("  {} [{}]", notes[entry.note].name, front::source(&vault, entry.note));
                let settings: Vec<&str> = entry.settings.iter().map(|setting| setting.name.as_str()).collect();
                if !settings.is_empty() {
                    println!("      stated for: {}", settings.join(", "));
                }
                if !entry.topics.is_empty() {
                    println!("      on: {}", names(&entry.topics).join(", "));
                }
                if !entry.supported_by.is_empty() {
                    println!("      supported by: {}", names(&entry.supported_by).join("; "));
                }
                if !entry.contradicted_by.is_empty() {
                    println!("      contradicted by: {}", names(&entry.contradicted_by).join("; "));
                }
                if let Some(experiment) = entry.experiment {
                    println!("      runs again: {experiment}");
                }
            };
            println!("\nOpen conjectures");
            front.conjectures.iter().for_each(print);
            if !front.own.is_empty() {
                println!("\nConjectures made in this wiki (original, not peer reviewed)");
                front.own.iter().for_each(print);
            }
            if !front.settled.is_empty() {
                println!("\nSettled");
                for entry in &front.settled {
                    let by = names(&entry.by);
                    println!(
                        "  {}: {}{}",
                        notes[entry.note].name,
                        if entry.proved { "proved" } else { "refuted" },
                        if by.is_empty() {
                            String::new()
                        } else {
                            format!(" by {}", by.join("; "))
                        }
                    );
                }
            }
            let written = front.problems.iter().filter(|problem| problem.written()).count();
            eprintln!(
                "{} open problems, {} written; {} open conjectures (`dlt pack \"<name>\"` prints one with everything it depends on)",
                front.problems.len(),
                written,
                front.conjectures.len() + front.own.len()
            );
            Ok(ExitCode::SUCCESS)
        }
        Command::Compare { names, json } => {
            use dlt_site::conditions;
            let (_, vault, an) = load(&cli)?;
            // Entries of the catalogue are compared by the properties of their family.
            let found: Vec<Option<usize>> = names.iter().map(|name| vault.resolve(name)).collect();
            if found.iter().flatten().any(|&i| vault.notes[i].family.is_some()) {
                let mut entries = Vec::new();
                for (name, i) in names.iter().zip(&found) {
                    let i = i.with_context(|| format!("no note is called \"{name}\""))?;
                    if vault.notes[i].family.is_none() {
                        bail!(
                            "{} is no entry of the catalogue, and entries are compared with entries; `dlt compare` puts two results side by side as well",
                            vault.notes[i].title
                        );
                    }
                    entries.push(i);
                }
                let family = vault.notes[entries[0]].family.expect("an entry has a family");
                if let Some(&other) = entries
                    .iter()
                    .find(|&&i| vault.notes[i].family.is_some_and(|f| f.key != family.key))
                {
                    bail!(
                        "{} is an entry of the family {} and {} of the family {}: entries are compared within one family, which gives them the same properties",
                        vault.notes[entries[0]].title,
                        family.key,
                        vault.notes[other].title,
                        vault.notes[other].family.map_or("", |f| f.key)
                    );
                }
                if *json {
                    println!(
                        "{}",
                        serde_json::to_string_pretty(&dlt_core::catalogue::compare_json(&vault, family, &entries))?
                    );
                } else {
                    print!("{}", dlt_core::catalogue::compare_text(&vault, family, &entries));
                }
                return Ok(ExitCode::SUCCESS);
            }
            let (first, second) = match names.as_slice() {
                [first] => (first, None),
                [first, second] => (first, Some(second)),
                _ => bail!("give one result or conjecture, or two to put side by side; entries of the catalogue can be more"),
            };
            let statement = |name: &str| -> Result<usize> {
                let note = vault.resolve(name).with_context(|| format!("no note is called \"{name}\""))?;
                if !conditions::has_setting(&vault.notes[note]) {
                    bail!(
                        "{} is {}: a result or a conjecture says where it holds",
                        vault.notes[note].title,
                        vault.notes[note].kind.with_article()
                    );
                }
                Ok(note)
            };
            let first = statement(first)?;
            match second {
                Some(second) => {
                    let second = statement(second)?;
                    if *json {
                        println!(
                            "{}",
                            serde_json::to_string_pretty(&conditions::compare_json(&vault, &an, first, second))?
                        );
                    } else {
                        print!("{}", conditions::compare_text(&vault, &an, first, second));
                    }
                }
                None if *json => println!("{}", serde_json::to_string_pretty(&conditions::setting_json(&vault, &an, first))?),
                None => print!("{}", conditions::setting_text(&vault, &an, first)),
            }
            Ok(ExitCode::SUCCESS)
        }
        Command::Conditions {
            part,
            unrecorded,
            alike,
            limit,
            json,
        } => {
            use dlt_core::model::Axis;
            use dlt_site::conditions::{self, Node, Statements};
            let (_, vault, an) = load(&cli)?;
            let notes = &vault.notes;
            let axes: Vec<Axis> = match part {
                Some(part) => {
                    vec![Axis::from_key(part).with_context(|| format!("\"{part}\" is no part of a setup: {}", Axis::keys(&Axis::ALL)))?]
                }
                None => Axis::ALL.to_vec(),
            };
            let statements = Statements::new(&vault, &an);
            if *unrecorded {
                let listed: Vec<(usize, Vec<Axis>)> = statements
                    .unrecorded()
                    .into_iter()
                    .map(|(statement, missing)| {
                        (
                            statement,
                            missing.into_iter().filter(|axis| axes.contains(axis)).collect::<Vec<_>>(),
                        )
                    })
                    .filter(|(_, missing)| !missing.is_empty())
                    .collect();
                if *json {
                    let list: Vec<_> = listed
                        .iter()
                        .map(|(statement, missing)| {
                            json!({
                                "name": notes[*statement].name,
                                "type": notes[*statement].kind.key(),
                                "path": notes[*statement].display_path,
                                "unrecorded": missing.iter().map(|axis| axis.key()).collect::<Vec<_>>(),
                            })
                        })
                        .collect();
                    println!("{}", serde_json::to_string_pretty(&list)?);
                } else {
                    for (statement, missing) in &listed {
                        println!("{}\n  does not record: {}", notes[*statement].title, Axis::keys(missing));
                    }
                    println!(
                        "{} of {} results and conjectures leave a part of the setup unrecorded. For each part, name a condition in `assumes`, or list the part under `independent-of` if the statement holds whatever is chosen there, or under `unreported` if it is an observation whose source does not say.",
                        listed.len(),
                        statements.notes.len()
                    );
                }
                return Ok(ExitCode::SUCCESS);
            }
            if *alike {
                let likeness = dlt_site::alike::Likeness::new(&vault, &an);
                // Every part is asked for by naming none: a pair is listed once, under the
                // first part that both conditions restrict.
                let asked: &[Axis] = if part.is_some() { &axes } else { &[] };
                let pairs = likeness.pairs(&vault, asked, dlt_site::alike::LISTED);
                let used = |condition: usize| statements.under(condition).len();
                if *json {
                    let side = |condition: usize| {
                        json!({
                            "name": notes[condition].name,
                            "type": notes[condition].kind.key(),
                            "path": notes[condition].display_path,
                            "summary": notes[condition].summary,
                            "statements": used(condition),
                        })
                    };
                    let list: Vec<_> = pairs
                        .iter()
                        .map(|pair| {
                            json!({
                                "part": pair.axis.key(),
                                "likeness": (f64::from(pair.likeness) * 100.0).round() / 100.0,
                                "first": side(pair.first),
                                "second": side(pair.second),
                            })
                        })
                        .collect();
                    println!("{}", serde_json::to_string_pretty(&list)?);
                } else {
                    let line = |condition: usize| {
                        let under = used(condition);
                        format!(
                            "{} ({}; {under} {})",
                            notes[condition].title,
                            notes[condition].kind.key(),
                            if under == 1 { "statement" } else { "statements" }
                        )
                    };
                    for pair in pairs.iter().take(*limit) {
                        println!("{:.2}  {}: {}", pair.likeness, pair.axis.key(), line(pair.first));
                        println!("      {}{}", " ".repeat(pair.axis.key().len() + 2), line(pair.second));
                    }
                    println!(
                        "{} pairs of conditions read alike and have no order between them{}. Read both notes of a pair. If every setup that meets one meets the other, name the weaker one in `implies` of the stronger. If the two are one condition, keep the one that more statements hold under: add the other name to its `aliases`, name it in the statements of the other, and delete the other. If they only sound alike, leave them",
                        pairs.len(),
                        if pairs.len() > *limit {
                            format!("; the {limit} most alike are shown (`--limit` shows more)")
                        } else {
                            String::new()
                        }
                    );
                }
                return Ok(ExitCode::SUCCESS);
            }
            if *json {
                fn data(vault: &dlt_core::vault::Vault, statements: &Statements, node: &Node) -> serde_json::Value {
                    let note = &vault.notes[node.note];
                    json!({
                        "name": note.name,
                        "type": note.kind.key(),
                        "axis": note.axes.iter().map(|axis| axis.key()).collect::<Vec<_>>(),
                        "summary": note.summary,
                        "statements": statements.under(node.note).iter().map(|u| vault.notes[u.statement].name.clone()).collect::<Vec<_>>(),
                        "stronger": node.stronger.iter().map(|stronger| data(vault, statements, stronger)).collect::<Vec<_>>(),
                    })
                }
                let parts: serde_json::Map<String, serde_json::Value> = axes
                    .iter()
                    .map(|&axis| {
                        let trees = conditions::tree(&vault, &an, axis);
                        (
                            axis.key().to_string(),
                            json!({
                                "fixes": axis.fixes(),
                                "conditions": trees.iter().map(|node| data(&vault, &statements, node)).collect::<Vec<_>>(),
                            }),
                        )
                    })
                    .collect();
                println!("{}", serde_json::to_string_pretty(&parts)?);
                return Ok(ExitCode::SUCCESS);
            }
            fn lines(vault: &dlt_core::vault::Vault, statements: &Statements, axis: Axis, node: &Node, depth: usize) {
                let note = &vault.notes[node.note];
                let others: Vec<Axis> = note.axes.iter().copied().filter(|other| *other != axis).collect();
                let also = if others.is_empty() {
                    String::new()
                } else {
                    format!(", also on the {}", Axis::keys(&others))
                };
                let under = statements.under(node.note).len();
                println!(
                    "{}{} ({}{also}; {under} {})",
                    "  ".repeat(depth + 1),
                    note.title,
                    note.kind.key(),
                    if under == 1 { "statement" } else { "statements" }
                );
                for stronger in &node.stronger {
                    lines(vault, statements, axis, stronger, depth + 1);
                }
            }
            for &axis in &axes {
                let trees = conditions::tree(&vault, &an, axis);
                println!("{}: {}", axis.key(), axis.fixes());
                if trees.is_empty() {
                    println!("  no condition yet");
                }
                for node in &trees {
                    lines(&vault, &statements, axis, node, 0);
                }
            }
            println!(
                "A condition stands under each condition that it implies. `dlt compare \"<A>\" \"<B>\"` puts two statements side by side, and `dlt conditions --unrecorded` lists the statements that leave a part out."
            );
            Ok(ExitCode::SUCCESS)
        }
        Command::Explanations { name, json } => {
            use dlt_core::model::NoteType;
            use dlt_site::explanations::{self, Standing};
            let (_, vault, an) = load(&cli)?;
            let topics = dlt_site::known::topics(&vault, &an);
            if let Some(name) = name {
                let i = vault.resolve(name).with_context(|| format!("no note is called \"{name}\""))?;
                if vault.notes[i].kind != NoteType::Phenomenon {
                    bail!(
                        "{} is {}: `explains` names a phenomenon",
                        vault.notes[i].title,
                        vault.notes[i].kind.with_article()
                    );
                }
                let account = explanations::account(&vault, &an, &topics, i);
                if *json {
                    println!("{}", serde_json::to_string_pretty(&account.json(&vault))?);
                } else {
                    print!("{}", account.text(&vault));
                }
                return Ok(ExitCode::SUCCESS);
            }
            let accounts = explanations::accounts(&vault, &an, &topics);
            if *json {
                println!("{}", serde_json::to_string_pretty(&explanations::json_of(&vault, &accounts))?);
                return Ok(ExitCode::SUCCESS);
            }
            let (written, none): (Vec<_>, Vec<_>) = accounts.iter().partition(|account| !account.explanations.is_empty());
            for account in &written {
                let untested = account.standing(Standing::Untested);
                let contested = account.standing(Standing::Contested);
                println!(
                    "{}: {} written, {untested} untested, {contested} with evidence on both sides",
                    vault.notes[account.phenomenon].title,
                    account.explanations.len()
                );
            }
            println!(
                "{} of {} phenomena have an explanation written as a statement (`dlt explanations \"<name>\"` prints one with its evidence, `dlt next` what is missing)",
                written.len(),
                written.len() + none.len()
            );
            Ok(ExitCode::SUCCESS)
        }
        Command::Next { about, limit, json } => {
            use dlt_site::next;
            let (_, vault, an) = load(&cli)?;
            let topics = dlt_site::known::topics(&vault, &an);
            let mut tasks = next::tasks(&vault, &an, &topics);
            if let Some(name) = about {
                let i = vault.resolve(name).with_context(|| format!("no note is called \"{name}\""))?;
                tasks = next::about(tasks, i);
            }
            if *json {
                println!("{}", serde_json::to_string_pretty(&next::json(&vault, &tasks))?);
            } else if tasks.is_empty() {
                println!(
                    "The notes show nothing of the kind that this command looks for. `dlt open` lists what the field has not answered."
                );
            } else {
                print!("{}", next::text(&vault, &tasks, *limit));
            }
            Ok(ExitCode::SUCCESS)
        }
        Command::Known { name, json, unplaced } => {
            use dlt_site::known::{self, How, Topic};
            let (_, vault, an) = load(&cli)?;
            let notes = &vault.notes;
            let topics = known::topics(&vault, &an);
            let count = known::count(&vault, &an);
            let chosen: Vec<&Topic> = match name {
                Some(name) => {
                    let article = vault.resolve(name).with_context(|| format!("no note is called \"{name}\""))?;
                    let topic = topics.iter().find(|topic| topic.note == article).with_context(|| {
                        format!(
                            "{} shows no result or open conjecture, and none names it in `about` or `explains`",
                            notes[article].title
                        )
                    })?;
                    vec![topic]
                }
                None => topics.iter().collect(),
            };
            let source = |statement: usize| {
                let note = &notes[statement];
                let paper = note.linked("source").first().and_then(|link| vault.resolve(&link.target));
                match (paper, &note.locator) {
                    (Some(paper), Some(locator)) => format!("{}, {locator}", notes[paper].name),
                    (Some(paper), None) => notes[paper].name.clone(),
                    _ => "no source".to_string(),
                }
            };
            if *unplaced {
                let mut listed = Vec::new();
                for topic in &chosen {
                    for claim in topic.claims.iter().filter(|claim| claim.settings.is_empty()) {
                        match listed.iter_mut().find(|(note, _): &&mut (usize, Vec<usize>)| *note == claim.note) {
                            Some((_, on)) => on.push(topic.note),
                            None => listed.push((claim.note, vec![topic.note])),
                        }
                    }
                }
                listed.sort_by_key(|(note, _)| notes[*note].title.to_lowercase());
                if *json {
                    let list: Vec<_> = listed
                        .iter()
                        .map(|(note, on)| {
                            json!({
                                "name": notes[*note].name,
                                "type": notes[*note].kind.key(),
                                "known": How::of(&notes[*note]).map(How::key),
                                "file": notes[*note].display_path,
                                "on": on.iter().map(|&article| notes[article].name.as_str()).collect::<Vec<_>>(),
                            })
                        })
                        .collect();
                    println!("{}", serde_json::to_string_pretty(&list)?);
                } else {
                    for (note, on) in &listed {
                        let on: Vec<&str> = on.iter().map(|&article| notes[article].title.as_str()).collect();
                        println!(
                            "{} ({}) [{}; on {}]",
                            notes[*note].name,
                            notes[*note].statement_label().to_lowercase(),
                            source(*note),
                            on.join(", ")
                        );
                    }
                    eprintln!(
                        "{} of {} results and open conjectures name no model system and no architecture",
                        count.claims - count.placed,
                        count.claims
                    );
                }
                return Ok(ExitCode::SUCCESS);
            }
            if *json {
                let table = |topic: &Topic| {
                    let rows: Vec<_> = topic
                        .rows()
                        .iter()
                        .map(|row| {
                            let mut cells = serde_json::Map::new();
                            cells.insert("setting".into(), json!(row.setting.as_ref().map(|setting| setting.name.as_str())));
                            cells.insert("kind".into(), json!(row.setting.as_ref().map(|setting| setting.kind.key())));
                            cells.insert(
                                "written".into(),
                                json!(row.setting.as_ref().is_some_and(|setting| setting.note.is_some())),
                            );
                            for how in How::ALL {
                                let names: Vec<&str> = row.cell(how).iter().map(|&statement| notes[statement].name.as_str()).collect();
                                cells.insert(how.key().into(), json!(names));
                            }
                            serde_json::Value::Object(cells)
                        })
                        .collect();
                    json!({
                        "name": notes[topic.note].name,
                        "type": notes[topic.note].kind.key(),
                        "file": notes[topic.note].display_path,
                        "settings": rows,
                        "by_part": dlt_site::conditions::topic_json(&vault, &an, topic),
                    })
                };
                let data = match name {
                    Some(_) => table(chosen[0]),
                    None => {
                        let gaps: Vec<_> = known::gaps(&topics)
                            .iter()
                            .map(|(topic, setting, statements)| {
                                json!({
                                    "topic": notes[*topic].name,
                                    "setting": setting.name,
                                    "statements": statements.iter().map(|&statement| notes[statement].name.as_str()).collect::<Vec<_>>(),
                                })
                            })
                            .collect();
                        json!({
                            "statements": count.claims,
                            "name_a_setting": count.placed,
                            "topics": chosen.iter().map(|topic| table(topic)).collect::<Vec<_>>(),
                            "observed_or_conjectured_and_not_proved": gaps,
                        })
                    }
                };
                println!("{}", serde_json::to_string_pretty(&data)?);
                return Ok(ExitCode::SUCCESS);
            }
            for topic in &chosen {
                println!("{} ({})", notes[topic.note].title, notes[topic.note].kind.label().to_lowercase());
                for row in topic.rows() {
                    let place = match &row.setting {
                        Some(setting) => format!(
                            "{} ({}{})",
                            setting.name,
                            setting.kind.label().to_lowercase(),
                            if setting.note.is_some() { "" } else { ", planned" }
                        ),
                        None => "no setting named".to_string(),
                    };
                    if name.is_some() {
                        println!("  {place}");
                        for how in How::ALL {
                            for &statement in row.cell(how) {
                                // A proof that the subject does not occur is not one of it.
                                let says = dlt_site::conditions::stance(&vault, statement, topic.note);
                                let excludes = if says.excludes { ", excludes it" } else { "" };
                                println!("    {:<11} {} [{}{excludes}]", how.key(), notes[statement].name, source(statement));
                            }
                        }
                    } else {
                        let numbers: Vec<String> = How::ALL
                            .into_iter()
                            .filter(|&how| !row.cell(how).is_empty())
                            .map(|how| format!("{} {}", row.cell(how).len(), how.key()))
                            .collect();
                        println!("  {place}: {}", numbers.join(", "));
                    }
                }
                if name.is_some() {
                    print!("{}", dlt_site::conditions::topic_text(&vault, &an, topic));
                }
            }
            if name.is_none() {
                let gaps = known::gaps(&topics);
                if !gaps.is_empty() {
                    println!("\nobserved or conjectured, and neither proved nor derived:");
                    for (topic, setting, statements) in &gaps {
                        let names: Vec<&str> = statements.iter().map(|&statement| notes[statement].name.as_str()).collect();
                        println!("  {} in {}: {}", notes[*topic].title, setting.name, names.join("; "));
                    }
                }
                eprintln!(
                    "{} results and open conjectures on {} topics; {} name a model system or an architecture (`dlt known --unplaced` lists the others)",
                    count.claims,
                    topics.len(),
                    count.placed
                );
            }
            Ok(ExitCode::SUCCESS)
        }
        Command::Unchecked { json, limit, kind, not_by } => {
            let (cfg, vault, an) = load(&cli)?;
            let only = match kind {
                Some(key) => Some(NoteType::from_key(key).filter(|kind| kind.is_statement()).with_context(|| {
                    format!("\"{key}\" is no type of statement; the types are result, definition, assumption and conjecture")
                })?),
                None => None,
            };
            let history = dlt_site::history::History::read(&cfg);
            let count = dlt_site::checking::count(&vault);
            let mut waiting: Vec<_> = dlt_site::checking::statements(&vault, &an, &history)
                .into_iter()
                .filter(|entry| !vault.notes[entry.note].is_checked())
                .filter(|entry| only.is_none_or(|kind| kind == vault.notes[entry.note].kind))
                .filter(|entry| not_by.as_deref().is_none_or(|name| !entry.written_by(name)))
                .collect();
            waiting.truncate(limit.unwrap_or(usize::MAX));
            if *json {
                let list: Vec<_> = waiting
                    .iter()
                    .map(|entry| {
                        let note = &vault.notes[entry.note];
                        json!({
                            "name": note.name,
                            "type": note.kind.key(),
                            "file": note.display_path,
                            "source": entry.source.map(|paper| vault.notes[paper].name.as_str()),
                            "arxiv": entry.source.and_then(|paper| vault.notes[paper].arxiv.as_deref()),
                            "locator": note.locator,
                            "keeps_the_words_of_its_source": entry.quoted,
                            "shown_on": entry.shown_on,
                            "linked_from": entry.linked,
                            "written_by": entry.writers,
                        })
                    })
                    .collect();
                println!("{}", serde_json::to_string_pretty(&list)?);
            } else {
                for entry in &waiting {
                    let note = &vault.notes[entry.note];
                    let source = match entry.source {
                        Some(paper) => format!(
                            "{}{}",
                            vault.notes[paper].name,
                            note.locator.as_deref().map(|locator| format!(", {locator}")).unwrap_or_default()
                        ),
                        None if note.is_original() => "original".to_string(),
                        None => "no source".to_string(),
                    };
                    println!(
                        "{} ({}) [{source}; {}; shown on {}; written by {}]",
                        note.name,
                        note.statement_label().to_lowercase(),
                        if entry.quoted { "keeps its words" } else { "no quote" },
                        match entry.shown_on {
                            1 => "1 page".to_string(),
                            pages => format!("{pages} pages"),
                        },
                        if entry.writers.is_empty() {
                            "nobody the history names".to_string()
                        } else {
                            entry.writers.join(", ")
                        }
                    );
                }
                eprintln!(
                    "{} of {} statements have been checked by somebody other than their writers; {} keep the words of their source",
                    count.checked, count.statements, count.quoted
                );
            }
            Ok(ExitCode::SUCCESS)
        }
        Command::Wanted { json, limit, kind, family } => {
            let (cfg, vault, an) = load(&cli)?;
            let only = match kind {
                Some(key) => Some(
                    NoteType::from_key(key)
                        .filter(|kind| kind.is_plannable() || *kind == NoteType::Definition)
                        .with_context(|| {
                            format!(
                                "\"{key}\" is no type of article, and no definition or path; the types are {}",
                                dlt_core::model::article_keys()
                            )
                        })?,
                ),
                None => None,
            };
            let family = match family {
                Some(key) => Some(dlt_core::model::family(key).with_context(|| {
                    format!(
                        "\"{key}\" is no family of the catalogue; the families are {}",
                        dlt_core::model::family_keys()
                    )
                })?),
                None => None,
            };
            let mut wanted: Vec<_> = an
                .wanted
                .values()
                .filter(|w| {
                    !w.listed_on.is_empty()
                        && only.is_none_or(|kind| kind == w.kind)
                        && family.is_none_or(|family| w.family == Some(family.key))
                })
                .collect();
            wanted.sort_by(|a, b| {
                (b.listed_on.len() + b.linked_from.len())
                    .cmp(&(a.listed_on.len() + a.linked_from.len()))
                    .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
            });
            wanted.truncate(limit.unwrap_or(usize::MAX));
            if *json {
                let list: Vec<_> = wanted
                    .iter()
                    .map(|w| {
                        json!({
                            "name": w.name,
                            "type": w.kind.key(),
                            "family": w.family,
                            "file": format!("{}/{}/{}.md", cfg.vault, w.kind.folder(), w.name),
                            "sections": vault.outline(w.kind),
                            "description": w.gloss,
                            "listed_on": w.listed_on.iter().map(|&i| vault.notes[i].name.as_str()).collect::<Vec<_>>(),
                            "linked_from": w.linked_from.iter().map(|&i| vault.notes[i].name.as_str()).collect::<Vec<_>>(),
                        })
                    })
                    .collect();
                println!("{}", serde_json::to_string_pretty(&list)?);
            } else {
                for w in wanted {
                    let hubs: Vec<&str> = w.listed_on.iter().map(|&i| vault.notes[i].name.as_str()).collect();
                    let kind = match w.family {
                        Some(family) => format!("{}, family {family}", w.kind.key()),
                        None => w.kind.key().to_string(),
                    };
                    println!(
                        "{} ({kind}) [{}; {} links] {}",
                        w.name,
                        hubs.join(", "),
                        w.listed_on.len() + w.linked_from.len(),
                        w.gloss.as_deref().unwrap_or("")
                    );
                }
            }
            Ok(ExitCode::SUCCESS)
        }
        Command::Schema { json } => {
            if *json {
                println!("{}", serde_json::to_string_pretty(&dlt_core::schema::json())?);
            } else {
                print!("{}", dlt_core::schema::text());
            }
            Ok(ExitCode::SUCCESS)
        }
        Command::New {
            kind,
            name,
            axis,
            defines,
            family,
        } => {
            let (cfg, vault, an) = load(&cli)?;
            let creatable = |k: &NoteType| !matches!(k, NoteType::Home | NoteType::Hub | NoteType::Meta);
            // The type may be left out for a page that a hub plans: the hub says what it is.
            let stated = NoteType::from_key(kind).filter(creatable);
            let mut words = name.clone();
            if stated.is_none() {
                words.insert(0, kind.clone());
            }
            let name = words.join(" ").trim().to_string();
            if name.is_empty() {
                bail!("give the note a name, for example: dlt new concept \"Neural tangent kernel\"");
            }
            if let Some(existing) = vault.resolve(&name) {
                bail!("\"{name}\" already exists as {}", vault.notes[existing].display_path);
            }
            let planned = an.wanted.get(&norm(&name)).filter(|w| !w.listed_on.is_empty());
            let kind = match (stated, planned) {
                (Some(kind), Some(w)) if kind != w.kind => bail!(
                    "\"{}\" is planned as {}, not as {}; create it with: dlt new \"{}\"",
                    w.name,
                    w.kind.with_article(),
                    kind.with_article(),
                    w.name
                ),
                (Some(kind), _) => kind,
                (None, Some(w)) => w.kind,
                (None, None) => bail!(
                    "\"{kind}\" is neither a note type nor the first word of a page that a hub plans. The types are concept, phenomenon, framework, model, architecture, foundation, open-problem, definition, assumption, result, conjecture, paper, path and notation; `dlt wanted` lists the planned pages"
                ),
            };
            // The family of an entry of the catalogue: from the command, or from the hub that
            // plans it.
            let families = || {
                dlt_core::model::FAMILIES
                    .iter()
                    .map(|family| format!("  {:<20} {}", family.key, family.about))
                    .collect::<Vec<_>>()
                    .join("\n")
            };
            let family = match (family.as_deref(), planned.and_then(|w| w.family)) {
                (Some(key), plan) => {
                    let Some(found) = dlt_core::model::family(key) else {
                        bail!("\"{key}\" is no family of the catalogue. The families are:\n{}", families());
                    };
                    if kind != NoteType::Definition {
                        bail!("`--family` is for a definition: an entry of the catalogue is a definition with a family");
                    }
                    if let Some(plan) = plan
                        && plan != found.key
                    {
                        bail!("\"{name}\" is planned as an entry of the family {plan}, not {key}");
                    }
                    Some(found)
                }
                (None, Some(plan)) => dlt_core::model::family(plan),
                (None, None) => None,
            };
            // A planned page keeps the spelling of the hub that plans it.
            let name = planned.map_or(name, |w| w.name.clone());
            let template_path = cfg.vault_dir().join("meta/templates").join(format!("{}.md", kind.key()));
            let template =
                fs::read_to_string(&template_path).with_context(|| format!("cannot read the template {}", template_path.display()))?;
            let mut text = template.replace("{{title}}", &name);
            if let Some(w) = planned {
                text = planned_properties(&text, w, &vault);
            }
            if let Some(family) = family {
                text = family_properties(&text, family);
            }
            // What a condition restricts and what a definition defines, if the command says so.
            let mut axes: Vec<Axis> = Vec::new();
            if let Some(list) = axis {
                if !matches!(kind, NoteType::Assumption | NoteType::Definition) {
                    bail!("`--axis` is for an assumption, or for a definition of something a setup is built from");
                }
                for key in list.split(',').map(str::trim).filter(|key| !key.is_empty()) {
                    match Axis::from_key(key) {
                        Some(axis) if !axes.contains(&axis) => axes.push(axis),
                        Some(_) => {}
                        None => bail!("\"{key}\" is no part of a setup; the parts are {}", Axis::keys(&Axis::ALL)),
                    }
                }
                let line = match axes.as_slice() {
                    [one] => format!("axis: {}", one.key()),
                    several => format!("axis: [{}]", Axis::keys(several)),
                };
                text = set_property(&text, "axis", &line, "summary");
            }
            if let Some(defines) = defines {
                if kind != NoteType::Definition {
                    bail!("`--kind` says what a definition defines; the kind of a result is set in its file");
                }
                if dlt_core::model::value_label(&DEFINITION_KIND_VALUES, defines).is_none() {
                    let known: Vec<&str> = DEFINITION_KIND_VALUES.iter().map(|(key, _)| *key).collect();
                    bail!("\"{defines}\" is no kind of definition; the kinds are {}", known.join(", "));
                }
                text = set_property(&text, "kind", &format!("kind: {defines}"), "type");
            }
            let target = cfg.vault_dir().join(kind.folder()).join(format!("{name}.md"));
            fs::create_dir_all(target.parent().expect("note path has a folder"))?;
            fs::write(&target, text)?;
            println!("created {} ({})", target.display(), kind.with_article());
            if let Some(w) = planned {
                let names = |notes: &[usize]| notes.iter().map(|&i| vault.notes[i].name.as_str()).collect::<Vec<_>>().join(", ");
                println!("  planned on: {}", names(&w.listed_on));
                if !w.linked_from.is_empty() {
                    println!("  linked from: {}", names(&w.linked_from));
                }
            } else if kind.is_knowledge() {
                println!(
                    "  no hub plans this page: add `- [[{name}]] — one sentence.` to the right hub in {}/hubs/",
                    cfg.vault
                );
            }
            if !vault.outline(kind).is_empty() {
                println!("  sections to write: {}", vault.outline(kind).join(", "));
            }
            // A condition is written once: the ones on the same part of the setup whose
            // names and summaries have the words of this name.
            if !axes.is_empty() {
                let likeness = dlt_site::alike::Likeness::new(&vault, &an);
                let mut near = likeness.nearest(&vault, &name, "", &axes, 8);
                near.retain(|&(_, alike)| alike >= dlt_site::alike::WORTH_READING);
                if !near.is_empty() {
                    println!(
                        "  conditions on the {} that read most like it. If yours is one of them, delete the file and name that one; if one of them is weaker than yours, name it in `implies`:",
                        Axis::keys(&axes)
                    );
                    for (condition, _) in near {
                        let note = &vault.notes[condition];
                        println!("    {} ({}): {}", note.title, note.kind.key(), note.summary);
                    }
                    println!(
                        "    `dlt conditions <part>` lists all of them in their order, and `dlt search <words> --type assumption` finds one by other words"
                    );
                }
            }
            if kind == NoteType::Assumption && axes.is_empty() {
                println!(
                    "  an assumption says which part of the setup it restricts: set `axis` to one of {} (`dlt schema` says what each is)",
                    Axis::keys(&Axis::ALL)
                );
            }
            if let Some(family) = family {
                println!(
                    "  an entry of the catalogue of {}: the note lists the properties of the family, empty. Fill in what the source gives and leave the rest empty; `dlt schema` says what each takes",
                    family.label.to_lowercase()
                );
                println!("  an entry names its `source`, and keeps the passage that defines it in a `quote` block");
            } else if kind == NoteType::Definition && defines.is_none() {
                println!("  a definition says what it defines: set `kind` to one of object, quantity, property, procedure");
            }
            // The same thing under another name would be a duplicate.
            let alike = search::alike(&vault, &an, &name);
            if !alike.is_empty() {
                println!("  closest to it by name; if it is one of these, delete the file and add an alias there:");
                for line in alike {
                    println!("    {line}");
                }
            }
            println!("fill it in, then run `dlt check`");
            Ok(ExitCode::SUCCESS)
        }
        Command::Change { base, description } => {
            let (cfg, vault, an) = load(&cli)?;
            let change = change::read(&cfg, base.as_deref())?;
            let description = match description {
                Some(path) => Some(fs::read_to_string(path).with_context(|| format!("cannot read the description {}", path.display()))?),
                None => None,
            };
            let found = change::examine(&cfg, &vault, &an, &change, description.as_deref());
            for line in &found.summary {
                println!("{line}");
            }
            if !found.sources.is_empty() {
                println!(
                    "papers to list under \"Sources opened and read\" once you have opened and read them (those that the change cites for the first time, and the sources of what it marks as checked):"
                );
                for source in &found.sources {
                    println!("  - {source}");
                }
            }
            for d in &found.diagnostics {
                show(d);
            }
            let errors = found.diagnostics.iter().filter(|d| d.severity == Severity::Error).count();
            println!(
                "change: {errors} errors, {} warnings. The vault: {} errors, {} warnings (`dlt check` lists them)",
                found.diagnostics.len() - errors,
                an.errors(),
                an.warnings()
            );
            Ok(if errors > 0 { ExitCode::FAILURE } else { ExitCode::SUCCESS })
        }
        Command::Graph => {
            let (_, vault, an) = load(&cli)?;
            println!("{}", serde_json::to_string_pretty(&site::graph(&vault, &an))?);
            Ok(ExitCode::SUCCESS)
        }
    }
}

/// Fills the properties of a template with what the hubs already say about a planned page:
/// its description as the summary, and the hubs that list it as its home.
/// A template with one property set: the line of `key` replaced, or the new line put after the
/// line of the property `after` where the template has no line for `key`.
fn set_property(template: &str, key: &str, line: &str, after: &str) -> String {
    let mut dashes = 0;
    let has = {
        let mut dashes = 0;
        template.lines().any(|text| {
            dashes += usize::from(text == "---");
            dashes == 1 && text.starts_with(&format!("{key}:"))
        })
    };
    let mut out: Vec<String> = Vec::new();
    for text in template.lines() {
        dashes += usize::from(text == "---");
        if dashes == 1 && has && text.starts_with(&format!("{key}:")) {
            out.push(line.to_string());
        } else {
            out.push(text.to_string());
            if dashes == 1 && !has && text.starts_with(&format!("{after}:")) {
                out.push(line.to_string());
            }
        }
    }
    out.join("\n") + "\n"
}

/// A definition that is an entry of the catalogue: its family, the kind and the axis that the
/// family gives a new entry, and the properties of the family, empty, after its `locator`.
fn family_properties(template: &str, family: &dlt_core::model::Family) -> String {
    let mut text = set_property(template, "kind", &format!("kind: {}", family.kind), "type");
    text = set_property(&text, "family", &format!("family: {}", family.key), "kind");
    match family.axis {
        [] => {}
        [one] => text = set_property(&text, "axis", &format!("axis: {}", one.key()), "summary"),
        several => text = set_property(&text, "axis", &format!("axis: [{}]", Axis::keys(several)), "summary"),
    }
    let mut lines: Vec<String> = Vec::new();
    for group in family.groups {
        if family.is_grouped() {
            lines.push(format!("# {}", group.label));
        }
        lines.extend(group.props.iter().map(|prop| format!("{}:", prop.key)));
    }
    let after = if text.lines().any(|line| line.starts_with("locator:")) {
        "locator"
    } else {
        "source"
    };
    set_property(&text, "family-properties", &lines.join("\n"), after)
}

fn planned_properties(template: &str, wanted: &dlt_core::analyze::Wanted, vault: &Vault) -> String {
    let quoted = |text: &str| format!("\"{}\"", text.replace('\\', "\\\\").replace('"', "\\\""));
    let summary = wanted.gloss.as_deref().map(|gloss| {
        let mut letters = gloss.chars();
        let first = letters.next().map(|c| c.to_uppercase().collect::<String>()).unwrap_or_default();
        format!("summary: {}", quoted(&format!("{first}{}", letters.as_str())))
    });
    let home = match wanted.listed_on.as_slice() {
        [one] => format!("home: {}", quoted(&format!("[[{}]]", vault.notes[*one].name))),
        hubs => {
            let lines: Vec<String> = hubs
                .iter()
                .map(|&hub| format!("  - {}", quoted(&format!("[[{}]]", vault.notes[hub].name))))
                .collect();
            format!("home:\n{}", lines.join("\n"))
        }
    };
    // Only the properties, which stand between the first two lines of dashes.
    let mut dashes = 0;
    let lines: Vec<String> = template
        .lines()
        .map(|line| {
            if line == "---" {
                dashes += 1;
                return line.to_string();
            }
            match (dashes, line.trim_end()) {
                (1, "summary:") => summary.clone().unwrap_or_else(|| line.to_string()),
                (1, text) if text.starts_with("home:") => home.clone(),
                _ => line.to_string(),
            }
        })
        .collect();
    lines.join("\n") + "\n"
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A repository in a temporary folder with the template of a definition, a hub that plans
    /// an entry of the catalogue, and a paper. Removed when the test ends.
    struct Repo {
        dir: PathBuf,
    }

    impl Repo {
        fn new(name: &str) -> Repo {
            let dir = std::env::temp_dir().join(format!("dlt-cli-{}-{name}", std::process::id()));
            let _ = fs::remove_dir_all(&dir);
            let repo = Repo { dir };
            repo.write("site.yaml", "title: Test\n");
            repo.write(
                "wiki/meta/templates/definition.md",
                include_str!("../../../wiki/meta/templates/definition.md"),
            );
            repo.write("wiki/Home.md", "---\ntype: home\nsummary: Home.\n---\nSee [[Topic]].\n");
            repo.write(
                "wiki/hubs/Topic.md",
                "---\ntype: hub\nsummary: A hub.\nsymbol: '\\tau'\n---\n- [[Ramp]] (activation) — the ramp function.\n- [[Batch scaling (definition)]] (normalization) — a layer.\n",
            );
            repo.write(
                "wiki/papers/smith2020result.md",
                "---\ntype: paper\ntitle: \"A result\"\nauthors: [Ann Smith]\nyear: 2020\narxiv: \"2001.00001\"\nsummary: A paper.\nreview: draft\n---\nText.\n",
            );
            repo
        }

        fn write(&self, rel: &str, content: &str) {
            let path = self.dir.join(rel);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, content).unwrap();
        }

        fn read(&self, rel: &str) -> String {
            fs::read_to_string(self.dir.join(rel)).unwrap_or_else(|_| panic!("no file {rel}"))
        }

        fn run(&self, words: &[&str]) -> Result<ExitCode> {
            let config = self.dir.join("site.yaml");
            let mut arguments = vec!["dlt", "--config", config.to_str().unwrap()];
            arguments.extend(words);
            run(Cli::parse_from(arguments))
        }
    }

    impl Drop for Repo {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.dir);
        }
    }

    #[test]
    fn new_creates_a_planned_entry_of_the_catalogue_with_its_family() {
        let repo = Repo::new("new");
        repo.run(&["new", "Ramp"]).unwrap();
        let text = repo.read("wiki/definitions/Ramp.md");
        let front = text.split("---").nth(1).unwrap();
        for line in [
            "type: definition",
            "kind: object",
            "family: activation",
            "summary: \"The ramp function.\"",
            "axis: architecture",
            "formula:",
            "smooth:",
            "gated:",
        ] {
            assert!(front.lines().any(|l| l == line), "{line}: {text}");
        }
        // The kind and the axis that the family gives come right after where they belong.
        assert!(front.find("kind:").unwrap() < front.find("family:").unwrap());
        // A planned name with "(definition)" keeps it in the file name and gets no title.
        repo.run(&["new", "Batch scaling (definition)"]).unwrap();
        let text = repo.read("wiki/definitions/Batch scaling (definition).md");
        assert!(text.contains("family: normalization\n") && text.contains("normalizes-over:\n") && !text.contains("title:"));
        // A family that the command names: a trained model has its properties in groups.
        repo.run(&["new", "definition", "Model A", "--family", "trained-model"]).unwrap();
        let text = repo.read("wiki/definitions/Model A.md");
        assert!(text.contains("# Size\nparameters:\nactive-parameters:\n"), "{text}");
        assert!(text.contains("axis: architecture\n"), "{text}");
        // An evaluation is no part of a setup: a benchmark gets no axis.
        repo.run(&["new", "definition", "Test set", "--family", "benchmark"]).unwrap();
        let text = repo.read("wiki/definitions/Test set.md");
        assert!(text.contains("family: benchmark\n") && !text.contains("axis:"), "{text}");
        // A family that does not exist is answered with the list of them.
        let wrong = repo.run(&["new", "definition", "Other", "--family", "activations"]).unwrap_err();
        assert!(wrong.to_string().contains("trained-model"), "{wrong}");
        let wrong = repo.run(&["new", "result", "Other", "--family", "activation"]).unwrap_err();
        assert!(wrong.to_string().contains("for a definition"), "{wrong}");
    }

    #[test]
    fn compare_puts_entries_of_one_family_side_by_side() {
        let repo = Repo::new("compare");
        for (name, family, rest) in [
            ("Model A", "trained-model", "layers: 61\n"),
            ("Model B", "trained-model", "layers: 32\n"),
            ("Ramp", "activation", "axis: architecture\nsmooth: no\n"),
        ] {
            repo.write(
                &format!("wiki/definitions/{name}.md"),
                &format!(
                    "---\ntype: definition\nkind: object\nfamily: {family}\nsummary: An entry.\nsource: \"[[smith2020result]]\"\nreview: draft\n{rest}---\nThe **entry**.\n"
                ),
            );
        }
        assert_eq!(repo.run(&["compare", "Model A", "Model B"]).unwrap(), ExitCode::SUCCESS);
        assert_eq!(repo.run(&["compare", "Model A", "Model B", "--json"]).unwrap(), ExitCode::SUCCESS);
        let mixed = repo.run(&["compare", "Model A", "Ramp"]).unwrap_err();
        assert!(mixed.to_string().contains("within one family"), "{mixed}");
    }
}
