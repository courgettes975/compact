use clap::{Parser, Subcommand, ValueEnum};
use rle_core::zip_repair::Status;
use rle_core::{detect, sevenz, zip_engine, zip_repair, Format, Limits};
use std::path::PathBuf;
use std::process::ExitCode;

#[derive(Parser)]
#[command(name = "rle", version, about = "RLE Archive — CLI (Phase 03 : ZIP et 7z)")]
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
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Clone, ValueEnum)]
enum Fmt {
    Zip,
    #[value(name = "7z")]
    SevenZ,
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
        #[arg(long, value_enum, default_value = "zip")]
        format: Fmt,
    },
    /// Extrait de façon sûre (aucun écrasement, chemins validés, limites).
    Extract { file: PathBuf, dest: PathBuf },
    /// Teste l'intégrité (CRC) sans rien écrire. Code 1 si défaut.
    Test { file: PathBuf },
    /// Diagnostic sans modification. Code 1 si l'archive n'est pas INTACT.
    Diagnose { file: PathBuf },
    /// Reconstruit une archive saine (ZIP) avec les seuls fichiers vérifiés.
    Repair { file: PathBuf, out: PathBuf },
}

fn emit<T: serde::Serialize>(json: bool, v: &T, human: impl FnOnce()) {
    if json {
        println!("{}", serde_json::to_string_pretty(v).unwrap());
    } else {
        human();
    }
}

fn run(cli: Cli) -> Result<u8, Box<dyn std::error::Error>> {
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
            match detect(&file)? {
                Format::Zip => {
                    let l = zip_engine::list(&file)?;
                    emit(j, &l, || l.iter().for_each(|e| println!("{:>12}  {}", e.size, e.name)));
                }
                Format::SevenZ => {
                    let l = sevenz::list(&file)?;
                    emit(j, &l, || l.iter().for_each(|e| println!("{:>12}  {}", e.size, e.name)));
                }
                f => return Err(format!("format {f:?} non géré (Phase 03 : ZIP et 7z)").into()),
            }
            0
        }
        Cmd::Create { out, inputs, format } => {
            let n = match format {
                Fmt::Zip => zip_engine::create(&out, &inputs)?,
                Fmt::SevenZ => sevenz::create(&out, &inputs)?,
            };
            emit(j, &serde_json::json!({"files": n, "out": out}), || println!("{n} fichier(s) archivé(s) → {}", out.display()));
            0
        }
        Cmd::Extract { file, dest } => {
            let (files, bytes, rejected) = match detect(&file)? {
                Format::Zip => {
                    let r = zip_engine::extract(&file, &dest, &lim)?;
                    (r.files, r.bytes, r.rejected)
                }
                Format::SevenZ => {
                    let r = sevenz::extract(&file, &dest, &lim)?;
                    (r.files, r.bytes, r.rejected)
                }
                f => return Err(format!("format {f:?} non géré (Phase 03 : ZIP et 7z)").into()),
            };
            emit(j, &serde_json::json!({"files": files, "bytes": bytes, "rejected": rejected}), || {
                println!("{files} fichier(s), {bytes} octets");
                for (n, why) in &rejected {
                    eprintln!("REFUSÉ {n:?} : {why}");
                }
            });
            if rejected.is_empty() { 0 } else { 3 }
        }
        Cmd::Test { file } => match detect(&file)? {
            Format::Zip => {
                let t = zip_engine::test(&file, &lim)?;
                let bad = !t.failed.is_empty();
                emit(j, &t, || {
                    println!("{}/{} OK", t.ok, t.entries);
                    t.failed.iter().for_each(|(n, e)| eprintln!("ÉCHEC {n} : {e}"));
                });
                bad as u8
            }
            Format::SevenZ => {
                let t = sevenz::test(&file, &lim)?;
                emit(j, &t, || match &t.error {
                    None => println!("OK ({} fichier(s))", t.files_read),
                    Some(e) => eprintln!("ÉCHEC : {e}"),
                });
                (!t.ok) as u8
            }
            f => return Err(format!("format {f:?} non géré").into()),
        },
        Cmd::Diagnose { file } => match detect(&file) {
            Ok(Format::SevenZ) => {
                let d = sevenz::diagnose(&file, &lim)?;
                let ok = d.overall == Status::Intact;
                emit(j, &d, || {
                    println!("7z : {:?}", d.overall);
                    d.issues.iter().for_each(|i| println!(" - {i}"));
                });
                (!ok) as u8
            }
            // détection ZIP ou signature absente : le diagnostic ZIP sait reconstruire sans signature de tête
            Ok(Format::Zip) | Err(_) => {
                let d = zip_repair::diagnose(&file, &lim)?;
                let ok = d.overall == Status::Intact;
                emit(j, &d, || {
                    println!("ZIP : {:?} (structure {})", d.overall, if d.structure_ok { "OK" } else { "endommagée" });
                    d.issues.iter().for_each(|i| println!(" - {i}"));
                    d.files.iter().for_each(|f| println!("   {:?} {} — {}", f.status, f.name, f.detail));
                });
                (!ok) as u8
            }
            Ok(f) => return Err(format!("diagnostic {f:?} non géré (Phase 03 : ZIP et 7z)").into()),
        },
        Cmd::Repair { file, out } => {
            let r = zip_repair::repair(&file, &out, &lim)?;
            emit(j, &r, || {
                println!(
                    "{:?} : {} fichier(s) écrit(s), archive vérifiée : {}",
                    r.overall, r.written, r.output_verified
                );
                r.skipped.iter().for_each(|(n, w)| eprintln!("NON RÉCUPÉRÉ {n:?} : {w}"));
            });
            match r.overall {
                Status::Intact => 0,
                _ => 1,
            }
        }
    })
}

fn main() -> ExitCode {
    match run(Cli::parse()) {
        Ok(c) => ExitCode::from(c),
        Err(e) => {
            eprintln!("erreur : {e}");
            ExitCode::from(2)
        }
    }
}
