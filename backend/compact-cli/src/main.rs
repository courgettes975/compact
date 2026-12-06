use clap::{Parser, Subcommand};
use compact_core::{detect, ops, Error, Limits, Secret};
use serde_json::Value;
use std::io::Read;
use std::path::PathBuf;
use std::process::ExitCode;

#[derive(Parser)]
#[command(name = "compact-cli", version, about = "Compact — CLI (ZIP, 7z, TAR, GZIP, XZ ; volumes .001)")]
struct Cli {
    /// Sortie JSON (machine).
    #[arg(long, global = true)]
    json: bool,
    /// Nombre maximal d'entrées (défaut 100000).
    #[arg(long, global = true)]
    max_files: Option<u64>,
    /// Taille décompressée totale maximale en octets.
    #[arg(long, global = true)]
    max_bytes: Option<u64>,
    /// Profondeur maximale de chemin.
    #[arg(long, global = true)]
    max_depth: Option<usize>,
    /// Rapport maximal décompressé/comprimé.
    #[arg(long, global = true)]
    max_ratio: Option<u64>,
    /// Mot de passe lu dans cette variable d'environnement (jamais en argument).
    #[arg(long, global = true, value_name = "NOM")]
    password_env: Option<String>,
    /// Mot de passe lu sur la première ligne de ce fichier.
    #[arg(long, global = true, value_name = "FICHIER")]
    password_file: Option<PathBuf>,
    /// Mot de passe lu sur l'entrée standard (première ligne).
    #[arg(long, global = true)]
    password_stdin: bool,
    /// Attend Entrée avant de quitter (lancement depuis l'Explorateur).
    #[arg(long, global = true)]
    pause: bool,
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Détecte le format (lecture seule).
    Detect { file: PathBuf },
    /// Liste le contenu.
    List { file: PathBuf },
    /// Crée une archive (la destination ne doit pas exister).
    Create {
        out: PathBuf,
        #[arg(required = true)]
        inputs: Vec<PathBuf>,
        #[arg(long, default_value = "zip", value_parser = ["zip", "7z", "tar", "tar.gz", "tar.xz", "iso"])]
        format: String,
        /// Profil intégré (max, fast, longterm, universal, secure, quickbackup) ou personnalisé.
        #[arg(long)]
        profile: Option<String>,
        /// Fichier JSON de profils personnalisés.
        #[arg(long, value_name = "FICHIER")]
        profile_file: Option<PathBuf>,
        /// Niveau de compression 0-9.
        #[arg(long)]
        level: Option<u8>,
        /// Ne pas recompresser les fichiers déjà compressés (ZIP).
        #[arg(long)]
        smart: bool,
    },
    /// Liste les profils de compression (intégrés + --profile-file).
    Profiles {
        #[arg(long, value_name = "FICHIER")]
        profile_file: Option<PathBuf>,
    },
    /// Compare les algorithmes sur les éléments donnés (écrit seulement dans un dossier temporaire).
    Bench {
        #[arg(required = true)]
        inputs: Vec<PathBuf>,
        #[arg(long, default_value_t = 3)]
        runs: u32,
    },
    /// Extrait de façon sûre (aucun écrasement, chemins validés, limites).
    Extract {
        file: PathBuf,
        /// Dossier de destination (défaut : à côté de l'archive, nom sans extension).
        dest: Option<PathBuf>,
        /// N'extraire que ces entrées (répétable) ; copie sans écraser.
        #[arg(long = "only")]
        only: Vec<String>,
    },
    /// Aperçu d'une entrée (64 Kio max, rien n'est écrit).
    Preview {
        file: PathBuf,
        entry: String,
        #[arg(long, default_value_t = 4096)]
        bytes: usize,
    },
    /// Teste l'intégrité (CRC) sans rien écrire. Code 1 si défaut.
    Test { file: PathBuf },
    /// Diagnostic sans modification. Code 1 si l'archive n'est pas INTACT.
    Diagnose { file: PathBuf },
    /// Reconstruit une archive saine (ZIP ou 7z) avec les seuls fichiers vérifiés.
    Repair { file: PathBuf, out: PathBuf },
    /// Ajoute (--add) / supprime (--remove) des éléments vers une NOUVELLE archive du même format.
    Modify {
        file: PathBuf,
        out: PathBuf,
        #[arg(long = "add")]
        add: Vec<PathBuf>,
        #[arg(long = "remove")]
        remove: Vec<String>,
    },
    /// Découpe une archive en volumes .001, .002, … (ex. --size 100m).
    Split {
        file: PathBuf,
        #[arg(long)]
        size: String,
    },
}

/// « 4096 », « 64k », « 100m », « 2g » (binaire) → octets.
fn parse_size(s: &str) -> Result<u64, String> {
    let s = s.trim().to_ascii_lowercase();
    let (num, mul) = match s.chars().last() {
        Some('k') => (&s[..s.len() - 1], 1u64 << 10),
        Some('m') => (&s[..s.len() - 1], 1 << 20),
        Some('g') => (&s[..s.len() - 1], 1 << 30),
        _ => (s.as_str(), 1),
    };
    num.parse::<u64>().ok().and_then(|n| n.checked_mul(mul)).filter(|&n| n > 0).ok_or_else(|| format!("taille invalide : {s}"))
}

fn emit(json: bool, v: &Value, human: impl FnOnce()) {
    if json {
        println!("{}", serde_json::to_string_pretty(v).unwrap());
    } else {
        human();
    }
}

fn pairs(v: &Value) -> Vec<(String, String)> {
    v.as_array()
        .map(|a| {
            a.iter()
                .filter_map(|p| Some((p.get(0)?.as_str()?.to_string(), p.get(1)?.as_str()?.to_string())))
                .collect()
        })
        .unwrap_or_default()
}

fn all_profiles(file: Option<&std::path::Path>) -> Result<Vec<compact_core::profile::Profile>, Box<dyn std::error::Error>> {
    let mut all = compact_core::profile::builtin();
    if let Some(f) = file {
        let t = std::fs::read_to_string(f).map_err(|e| format!("lecture du fichier de profils : {e}"))?;
        for p in compact_core::profile::load_custom(&t)? {
            all.retain(|q| q.name != p.name); // un profil personnalisé remplace l'intégré du même nom
            all.push(p);
        }
    }
    Ok(all)
}

/// projet.zip devient projet ; a.tar.gz devient a. Ne vise jamais l'archive elle-même.
fn default_dest(file: &std::path::Path) -> PathBuf {
    let name = file.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let mut stem = name.clone();
    for _ in 0..2 {
        if let Some((s, e)) = stem.rsplit_once('.') {
            if !s.is_empty() && ["zip", "7z", "tar", "gz", "xz", "tgz", "001"].contains(&e.to_ascii_lowercase().as_str()) {
                stem = s.to_string();
            }
        }
    }
    if stem == name || stem.is_empty() {
        stem = format!("{name}.extrait");
    }
    file.with_file_name(stem)
}

fn first_line(t: &str) -> String {
    t.lines().next().unwrap_or("").to_string()
}

/// Lit le mot de passe depuis UNE source (env, fichier, stdin) — jamais depuis argv.
fn read_password(cli: &Cli) -> Result<Option<Secret>, Box<dyn std::error::Error>> {
    let n = cli.password_env.is_some() as u8 + cli.password_file.is_some() as u8 + cli.password_stdin as u8;
    if n > 1 {
        return Err("une seule source de mot de passe à la fois".into());
    }
    let raw = if let Some(name) = &cli.password_env {
        let v = std::env::var(name).map_err(|_| format!("variable d'environnement {name} absente"))?;
        first_line(&v)
    } else if let Some(p) = &cli.password_file {
        let t = std::fs::read_to_string(p).map_err(|e| format!("lecture du fichier de mot de passe : {e}"))?;
        first_line(&t)
    } else if cli.password_stdin {
        let mut t = String::new();
        std::io::stdin().read_to_string(&mut t)?;
        first_line(&t)
    } else {
        return Ok(None);
    };
    if raw.is_empty() {
        return Err("mot de passe vide".into());
    }
    Ok(Some(Secret::new(raw)))
}

fn run(cli: Cli) -> Result<u8, Box<dyn std::error::Error>> {
    let secret = read_password(&cli)?;
    let pw = secret.as_ref();
    let mut lim = Limits::default();
    if let Some(v) = cli.max_files { lim.max_files = v; }
    if let Some(v) = cli.max_bytes { lim.max_total_bytes = v; }
    if let Some(v) = cli.max_depth { lim.max_depth = v; }
    if let Some(v) = cli.max_ratio { lim.max_ratio = v; }
    let j = cli.json;
    Ok(match cli.cmd {
        Cmd::Detect { file } => {
            let f = detect(&file)?;
            emit(j, &serde_json::json!({"format": format!("{f:?}")}), || println!("{f:?}"));
            0
        }
        Cmd::List { file } => {
            let l = ops::list(&file, pw)?;
            emit(j, &l, || {
                for e in l.as_array().into_iter().flatten() {
                    println!("{:>12}  {}", e["size"], e["name"].as_str().unwrap_or(""));
                }
            });
            0
        }
        Cmd::Create { out, inputs, format, profile, profile_file, level, smart } => {
            let r = if let Some(name) = profile {
                let all = all_profiles(profile_file.as_deref())?;
                let p = all.into_iter().find(|p| p.name == name).ok_or_else(|| format!("profil inconnu : {name}"))?;
                ops::create_profile(&out, &inputs, &p, pw)?
            } else {
                ops::create_with(&out, &inputs, &format, &ops::CreateOpts { level, smart }, pw)?
            };
            emit(j, &r, || println!("{} fichier(s) archivé(s) → {}", r["files"], out.display()));
            0
        }
        Cmd::Profiles { profile_file } => {
            let all = all_profiles(profile_file.as_deref())?;
            emit(j, &serde_json::to_value(&all)?, || {
                for p in &all {
                    println!("{:<12} {:<7} niv.{} {}{}  {}", p.name, p.format, p.level.map_or("-".into(), |l| l.to_string()),
                        if p.smart { "smart " } else { "" }, if p.encrypt { "mot de passe" } else { "" }, p.label);
                }
            });
            0
        }
        Cmd::Bench { inputs, runs } => {
            let r = ops::bench(&inputs, runs)?;
            emit(j, &r, || {
                println!("{} octets, {} passe(s), {} CPU ({})", r["input_bytes"], r["runs"], r["cpus"], r["os"]);
                for row in r["results"].as_array().into_iter().flatten() {
                    println!("{:<7} niv.{} {:>12} o  ratio {:.3}  médiane {:>8.1} ms  [{:.1}–{:.1}]  vérifié:{}",
                        row["format"].as_str().unwrap_or("?"), row["level"], row["bytes"],
                        row["ratio"].as_f64().unwrap_or(0.0), row["median_ms"].as_f64().unwrap_or(0.0),
                        row["min_ms"].as_f64().unwrap_or(0.0), row["max_ms"].as_f64().unwrap_or(0.0), row["verified"]);
                }
            });
            0
        }
        Cmd::Preview { file, entry, bytes } => {
            let r = ops::preview(&file, &entry, bytes, pw)?;
            emit(j, &r, || {
                if r["kind"] == "text" {
                    println!("{}", r["text"].as_str().unwrap_or(""));
                } else {
                    for l in r["hex"].as_array().into_iter().flatten() {
                        println!("{}", l.as_str().unwrap_or(""));
                    }
                }
                if r["truncated"] == true {
                    eprintln!("[aperçu tronqué ; taille totale {}]", r["size"]);
                }
            });
            0
        }
        Cmd::Extract { file, dest, only } if !only.is_empty() => {
            let dest = dest.unwrap_or_else(|| default_dest(&file));
            let r = ops::extract_selected(&file, &only, &dest, &lim, pw)?;
            let skipped = pairs(&r["skipped"]);
            emit(j, &r, || {
                println!("{} fichier(s) copié(s)", r["copied"]);
                for (n, why) in &skipped {
                    eprintln!("IGNORÉ {n:?} : {why}");
                }
            });
            if skipped.is_empty() { 0 } else { 3 }
        }
        Cmd::Extract { file, dest, .. } => {
            let dest = dest.unwrap_or_else(|| default_dest(&file));
            let r = ops::extract(&file, &dest, &lim, pw)?;
            let rejected = pairs(&r["rejected"]);
            emit(j, &r, || {
                println!("{} fichier(s), {} octets", r["files"], r["bytes"]);
                for (n, why) in &rejected {
                    eprintln!("REFUSÉ {n:?} : {why}");
                }
            });
            if rejected.is_empty() { 0 } else { 3 }
        }
        Cmd::Test { file } => {
            let t = ops::test(&file, &lim, pw)?;
            let ok = t["ok"].as_bool().unwrap_or(false);
            emit(j, &t, || {
                if ok {
                    println!("OK ({} élément(s))", t["entries"]);
                }
                for (n, e) in pairs(&t["failed"]) {
                    eprintln!("ÉCHEC {n} : {e}");
                }
                if let Some(w) = t["warning"].as_str() {
                    eprintln!("AVERTISSEMENT : {w}");
                }
            });
            (!ok) as u8
        }
        Cmd::Diagnose { file } => {
            let d = ops::diagnose(&file, &lim, pw)?;
            let ok = d["intact"].as_bool().unwrap_or(false);
            emit(j, &d, || {
                println!("{} : {}", d["format"].as_str().unwrap_or("?"), d["overall"].as_str().unwrap_or("?"));
                for i in d["issues"].as_array().into_iter().flatten() {
                    println!(" - {}", i.as_str().unwrap_or(""));
                }
                for f in d["files"].as_array().into_iter().flatten() {
                    println!("   {} {} — {}", f["status"], f["name"].as_str().unwrap_or(""), f["detail"].as_str().unwrap_or(""));
                }
            });
            match d["overall"].as_str() {
                Some("PasswordRequired") | Some("WrongPassword") => 4,
                _ => (!ok) as u8,
            }
        }
        Cmd::Repair { file, out } => {
            let r = ops::repair(&file, &out, &lim, pw)?;
            emit(j, &r, || {
                println!(
                    "{} : {} fichier(s) écrit(s), archive vérifiée : {}",
                    r["overall"].as_str().unwrap_or("?"), r["written"], r["output_verified"]
                );
                for (n, w) in pairs(&r["skipped"]) {
                    eprintln!("NON RÉCUPÉRÉ {n:?} : {w}");
                }
            });
            (r["overall"] != "Intact") as u8
        }
        Cmd::Modify { file, out, add, remove } => {
            let r = ops::modify(&file, &out, &add, &remove, &lim, pw)?;
            emit(j, &r, || {
                println!("+{} / -{} → {} (vérifiée)", r["added"], r["removed"], out.display());
            });
            0
        }
        Cmd::Split { file, size } => {
            let r = ops::split(&file, parse_size(&size)?)?;
            emit(j, &r, || {
                for v in r["volumes"].as_array().into_iter().flatten() {
                    println!("{}", v.as_str().unwrap_or(""));
                }
            });
            0
        }
    })
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let pause = cli.pause;
    // Ctrl-C / Ctrl-Break : annulation coopérative (les moteurs suppriment leurs sorties partielles).
    let token = compact_core::cancel::CancelToken::new();
    let t2 = token.clone();
    let _ = ctrlc::set_handler(move || t2.cancel());
    let code = match compact_core::cancel::scope(&token, || run(cli)) {
        Ok(c) => ExitCode::from(c),
        Err(e) => {
            let cancelled = matches!(e.downcast_ref::<Error>(), Some(Error::Cancelled));
            let pwd = matches!(e.downcast_ref::<Error>(), Some(Error::PasswordRequired | Error::WrongPassword));
            eprintln!("{}", if cancelled { "annulé : aucune sortie partielle conservée".to_string() } else { format!("erreur : {e}") });
            ExitCode::from(if cancelled { 5 } else if pwd { 4 } else { 2 })
        }
    };
    if pause {
        eprintln!("Appuyez sur Entrée pour fermer…");
        let _ = std::io::stdin().read_line(&mut String::new());
    }
    code
}
