// use std::env;

mod cli;
// mod tui; // <- odkomentujesz, jak będziesz dodawał terminalowy interfejs graficzny!

fn main() -> anyhow::Result<()> {
    // [QoL Fix]: Jeśli uruchomiono binarkę bez żadnych argumentów (czyli tablica args ma tylko 1 element: ścieżkę do pliku .exe)
    // pomijamy walidację Clapa i (docelowo) odpalamy TUI.
    // let args: Vec<String> = env::args().collect();

    // if args.len() <= 1 {
    //     println!("[*] Tryb interaktywny (TUI) nie jest jeszcze zaimplementowany.");
    //     println!("[*] Użyj 'cargo-geo --help' aby zobaczyć listę flag, lub uruchom program normalnie z argumentami.");
    //     // tui::run_tui()?;
    //     return Ok(());
    // }

    // Jeśli są argumenty, pozwalamy modułowi CLI i bibliotece clap przejąć stery
    cli::run_cli()
}
