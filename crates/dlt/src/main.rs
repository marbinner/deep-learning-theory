//! `dlt`: linter and static-site generator for the deep learning theory wiki.

use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

use anyhow::{Context, Result, bail};
use clap::{Parser, Subcommand};
use serde_json::json;

use dlt_core::analyze::{Analysis, analyze};
use dlt_core::config::Config;
use dlt_core::model::{NoteType, Severity};
use dlt_core::vault::Vault;
use dlt_site::{serve, site};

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
    },
    /// Create a note from its template, for example: dlt new concept "Neural tangent kernel".
    New {
        /// Note type: concept, phenomenon, framework, model, architecture, foundation, open-problem,
        /// definition, assumption, result, conjecture, paper, path, notation.
        kind: String,
        /// File name of the note (for papers, the citation key).
        name: Vec<String>,
    },
    /// Print the note graph as JSON.
    Graph,
    /// List the interactive figures that a note can show, with their controls.
    Figures,
    /// List the experiments that a statement can name.
    Experiments,
    /// Run experiments again and compare what they find with what is expected of them.
    Reproduce {
        /// Names of the experiments to run. Without any, every experiment is run.
        experiments: Vec<String>,
    },
    /// Compare the paper notes with arXiv and the DOI registry. Needs the network and `curl`.
    Verify {
        /// Citation keys of the papers to check. Without any, every paper is checked.
        papers: Vec<String>,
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
    let vault = Vault::load(&cfg.vault_dir(), &cfg.vault)?;
    let an = analyze(&cfg, &vault);
    Ok((cfg, vault, an))
}

fn report(vault: &Vault, an: &Analysis) {
    for d in &an.diagnostics {
        println!("{d}");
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
        Command::Verify { papers } => {
            let cfg = Config::load(&cli.config)?;
            let vault = Vault::load(&cfg.vault_dir(), &cfg.vault)?;
            let found = verify::run(&vault, papers)?;
            for d in &found {
                println!("{d}");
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
                vault.notes.len() + 10 + dlt_figures::all().len(),
                out.display()
            );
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
        Command::Figures => {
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
        Command::Wanted { json, limit } => {
            let (_, vault, an) = load(&cli)?;
            let mut wanted: Vec<_> = an.wanted.values().filter(|w| !w.listed_on.is_empty()).collect();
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
                    println!(
                        "{} [{}; {} links] {}",
                        w.name,
                        hubs.join(", "),
                        w.listed_on.len() + w.linked_from.len(),
                        w.gloss.as_deref().unwrap_or("")
                    );
                }
            }
            Ok(ExitCode::SUCCESS)
        }
        Command::New { kind, name } => {
            let cfg = Config::load(&cli.config)?;
            let vault = Vault::load(&cfg.vault_dir(), &cfg.vault)?;
            let name = name.join(" ");
            let Some(kind) = NoteType::from_key(kind).filter(|k| !matches!(k, NoteType::Home | NoteType::Hub | NoteType::Meta)) else {
                bail!(
                    "unknown note type \"{kind}\"; use concept, phenomenon, framework, model, architecture, foundation, open-problem, definition, assumption, result, conjecture, paper, path or notation"
                );
            };
            if name.trim().is_empty() {
                bail!("give the note a name, for example: dlt new concept \"Neural tangent kernel\"");
            }
            if let Some(existing) = vault.resolve(&name) {
                bail!("\"{name}\" already exists as {}", vault.notes[existing].display_path);
            }
            let template_path = cfg.vault_dir().join("meta/templates").join(format!("{}.md", kind.key()));
            let template =
                fs::read_to_string(&template_path).with_context(|| format!("cannot read the template {}", template_path.display()))?;
            let target = cfg.vault_dir().join(kind.folder()).join(format!("{name}.md"));
            fs::create_dir_all(target.parent().expect("note path has a folder"))?;
            fs::write(&target, template.replace("{{title}}", &name))?;
            println!("created {}; fill it in, then run `dlt check`", target.display());
            Ok(ExitCode::SUCCESS)
        }
        Command::Graph => {
            let (_, vault, an) = load(&cli)?;
            println!("{}", serde_json::to_string_pretty(&site::graph(&vault, &an))?);
            Ok(ExitCode::SUCCESS)
        }
    }
}
