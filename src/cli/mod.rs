pub mod args;

use args::Args;
use clap::Parser;
use lib_geo::GeoProcessor;
use lib_geo::modele::Konfiguracja;
use std::fs;

#[allow(clippy::too_many_lines)]
pub fn run_cli() -> anyhow::Result<()> {
    let args = Args::parse();
    let folder_wyjsciowy = args.output.unwrap_or_else(|| args.dir_maps.clone());

    // 1. Rozpakowujemy flagi kombajny
    let mut sel_shp = args.select_shp_shx_dbf;
    let mut sel_prj = args.select_prj;
    let mut sel_cpg = args.select_cpg;
    let mut sel_ver = args.select_versiontxt;

    if args.select_shp_shx_dbf_prj_cpg {
        sel_shp = true;
        sel_prj = true;
        sel_cpg = true;
    }
    if args.select_shp_shx_dbf_prj_cpg_versiontxt {
        sel_shp = true;
        sel_prj = true;
        sel_cpg = true;
        sel_ver = true;
    }

    // 2. Weryfikujemy, czy cokolwiek wybrano
    let any_select = sel_shp || sel_prj || sel_cpg || sel_ver;
    let any_make = args.make_geojson || args.make_topojson || args.make_svg_2 || args.make_rkyv;

    println!("[*] Uruchamiam nowoczesny konwerter GIS...\n");

    // --- NOWA LOGIKA: Puste Select (Wyświetlamy pomoc i kończymy) ---
    if !any_select {
        println!("[!] Nie podano żadnych flag wejściowych (--select-*).");
        println!("    Określ, które pliki źródłowe mają zostać załadowane.");
        println!("    Dostępne opcje (pojedyncze):");
        println!("      --select-shp-shx-dbf");
        println!("      --select-prj");
        println!("      --select-cpg");
        println!("      --select-versiontxt");
        println!("    Lub wygodne kombajny:");
        println!("      --select-shp-shx-dbf-prj-cpg");
        println!("      --select-shp-shx-dbf-prj-cpg-versiontxt");
        println!("    (W przyszłości również --select-geojson)\n");
        println!("    Aby wygenerować pliki użyj również flag --make-* (np. --make-geojson).");
        return Ok(());
    }

    // --- NOWA LOGIKA: Puste Make (Dry-Run) ---
    if !any_make {
        println!("  [!] TRYB DRY-RUN: Nie podano flag wyjściowych (--make-*).");
        println!(
            "  [!] Dane zostaną wczytane i przetworzone, ale NIE ZOSTANĄ zapisane na dysku.\n"
        );
    }

    // Skoro wymuszamy explicit, rezygnujemy z `|| !any_select` i `|| !any_make`
    let konf = Konfiguracja {
        select_shp_shx_dbf: sel_shp,
        select_prj: sel_prj,
        select_cpg: sel_cpg,
        select_versiontxt: sel_ver,

        make_geojson: args.make_geojson,
        make_topojson: args.make_topojson,
        make_svg: args.make_svg_2,
        make_rkyv: args.make_rkyv,

        out_proj: args.out_proj.into(),
        in_proj_fallback: args.in_proj.into(),
        in_encoding_fallback: args.in_encoding,
        in_version_fallback: args.in_version,
    };

    let pelny_folder_we =
        fs::canonicalize(&args.dir_maps).unwrap_or_else(|_| args.dir_maps.clone());
    println!("[*] Folder wejściowy: {}", pelny_folder_we.display());
    println!("[*] Folder wyjściowy: {}\n", folder_wyjsciowy.display());

    if !folder_wyjsciowy.exists() {
        fs::create_dir_all(&folder_wyjsciowy)?;
    }

    let entries = fs::read_dir(&args.dir_maps)?;
    let mut pliki_shp = Vec::new();

    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|s| s.to_str()) == Some("shp") {
            let p = fs::canonicalize(&path).unwrap_or_else(|_| path.clone());
            let pad = "                          ";

            println!("  [+] Wciągam do kolejki: {} (rdzeń ESRI)", p.display());

            if konf.select_shp_shx_dbf {
                let shx = p.with_extension("shx");
                let dbf = p.with_extension("dbf");
                if shx.exists() {
                    println!("{}{}", pad, shx.display());
                }
                if dbf.exists() {
                    println!("{}{}", pad, dbf.display());
                }
            }

            if konf.select_prj || konf.select_cpg || konf.select_versiontxt {
                println!("{pad}  + ekstra metadane (zależne od flag):");
                let prj = p.with_extension("prj");
                let cpg = p.with_extension("cpg");
                let ver = p.with_extension("VERSION.txt");

                if konf.select_prj && prj.exists() {
                    println!("{}    - {}", pad, prj.display());
                }
                if konf.select_cpg && cpg.exists() {
                    println!("{}    - {}", pad, cpg.display());
                }
                if konf.select_versiontxt && ver.exists() {
                    println!("{}    - {}", pad, ver.display());
                }
            }
            println!();
            pliki_shp.push(path);
        }
    }

    if pliki_shp.is_empty() {
        return Ok(());
    }
    GeoProcessor::procesuj_paczke(&pliki_shp, &folder_wyjsciowy, &konf)?;

    if any_make {
        println!("\n========================================");
        println!("SUKCES! Przygotowano {} warstw.", pliki_shp.len());
        println!("Zapisano do: {}", folder_wyjsciowy.display());
        println!("========================================");
    } else {
        println!("\n========================================");
        println!(
            "SUKCES (DRY-RUN)! Przeanalizowano {} warstw bez zapisu.",
            pliki_shp.len()
        );
        println!("========================================");
    }

    Ok(())
}
