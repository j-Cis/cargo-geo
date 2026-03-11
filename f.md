# Struktura Projektu 2026Q1D070W11_Wed11Mar_014226140

**Wywołana komenda:**
```bash
C:\Users\GEPIDEN\.cargo\bin\cargo-plot.exe plot tree -s files-first --no-default-excludes -e ./doc/ -e ./f.md -e ./d.md -e ./target/ -e ./.git/ -e ./.gitignore -e ./DEV.txt -e ./Cargo.lock -e ./LICENSE-APACHE -e ./LICENSE-MIT -e ./.github/ -e ./.cargo/ -e ./doc/ -e ./README.md -w binary --weight-precision 5 --no-dir-weight --out-file f.md --print-console --watermark last --print-command --title-file Struktura Projektu
```

```text
[KiB 1.345] ├──• ⚙️ Cargo.toml
            ├──┬ 📂 src
[KiB 2.270] │  ├──• 🦀 main.rs
            │  ├─── 📂 asset
            │  └──┬ 📂 lib
[  B 206.0] │     ├──• 🦀 mod.rs
[  B 962.0] │     ├──• 🦀 modele.rs
[KiB 1.732] │     ├──• 🦀 procesor.rs
            │     ├──┬ 📂 dekoder
[  B 455.0] │     │  ├──• 🦀 cpg.rs
[  B 688.0] │     │  ├──• 🦀 dbf.rs
[KiB 2.012] │     │  ├──• 🦀 mod.rs
[  B 717.0] │     │  ├──• 🦀 prj.rs
[KiB 1.175] │     │  ├──• 🦀 shp.rs
[  B 560.0] │     │  ├──• 🦀 shx.rs
[  B 540.0] │     │  └──• 🦀 version_txt.rs
            │     ├──┬ 📂 enkoder
[KiB 1.544] │     │  ├──• 🦀 geojson.rs
[  B 220.0] │     │  ├──• 🦀 mod.rs
[  B 473.0] │     │  ├──• 🦀 rkyv.rs
[KiB 1.811] │     │  └──• 🦀 svg2.rs
            │     └──┬ 📂 transformacje
[  B 458.0] │        ├──• 🦀 mod.rs
[  B 269.0] │        ├──• 🦀 proj_dymaxion.rs
[KiB 1.454] │        └──• 🦀 proj_wgs84.rs
            └──┬ 📂 test
[KiB 36.17]    ├──• 🌐 ne_10m_coastline.README.html
[  B 12.00]    ├──• 📄 ne_10m_coastline.VERSION.txt
[  B 5.000]    ├──• 📄 ne_10m_coastline.cpg
[KiB 383.6]    ├──• 📄 ne_10m_coastline.dbf
[  B 145.0]    ├──• 📄 ne_10m_coastline.prj
[MiB 6.492]    ├──• 📄 ne_10m_coastline.shp
[KiB 32.39]    ├──• 📄 ne_10m_coastline.shx
[KiB 35.28]    ├──• 🌐 ne_10m_geographic_lines.README.html
[  B 5.000]    ├──• 📄 ne_10m_geographic_lines.cpg
[KiB 38.20]    ├──• 📄 ne_10m_geographic_lines.dbf
[  B 145.0]    ├──• 📄 ne_10m_geographic_lines.prj
[KiB 37.93]    ├──• 📄 ne_10m_geographic_lines.shp
[  B 148.0]    ├──• 📄 ne_10m_geographic_lines.shx
[KiB 44.68]    ├──• 🌐 ne_10m_lakes.README.html
[  B 7.000]    ├──• 📄 ne_10m_lakes.VERSION.txt
[  B 5.000]    ├──• 📄 ne_10m_lakes.cpg
[MiB 9.530]    ├──• 📄 ne_10m_lakes.dbf
[  B 145.0]    ├──• 📄 ne_10m_lakes.prj
[MiB 2.558]    ├──• 📄 ne_10m_lakes.shp
[KiB 10.68]    ├──• 📄 ne_10m_lakes.shx
[KiB 43.75]    ├──• 🌐 ne_10m_lakes_australia.README.html
[  B 12.00]    ├──• 📄 ne_10m_lakes_australia.VERSION.txt
[  B 5.000]    ├──• 📄 ne_10m_lakes_australia.cpg
[KiB 640.2]    ├──• 📄 ne_10m_lakes_australia.dbf
[  B 145.0]    ├──• 📄 ne_10m_lakes_australia.prj
[KiB 95.72]    ├──• 📄 ne_10m_lakes_australia.shp
[  B 772.0]    ├──• 📄 ne_10m_lakes_australia.shx
[KiB 44.68]    ├──• 🌐 ne_10m_lakes_europe.README.html
[  B 7.000]    ├──• 📄 ne_10m_lakes_europe.VERSION.txt
[  B 5.000]    ├──• 📄 ne_10m_lakes_europe.cpg
[MiB 4.769]    ├──• 📄 ne_10m_lakes_europe.dbf
[  B 145.0]    ├──• 📄 ne_10m_lakes_europe.prj
[KiB 323.3]    ├──• 📄 ne_10m_lakes_europe.shp
[KiB 6.090]    ├──• 📄 ne_10m_lakes_europe.shx
[KiB 44.68]    ├──• 🌐 ne_10m_lakes_historic.README.html
[  B 7.000]    ├──• 📄 ne_10m_lakes_historic.VERSION.txt
[  B 5.000]    ├──• 📄 ne_10m_lakes_historic.cpg
[KiB 29.71]    ├──• 📄 ne_10m_lakes_historic.dbf
[  B 145.0]    ├──• 📄 ne_10m_lakes_historic.prj
[KiB 17.43]    ├──• 📄 ne_10m_lakes_historic.shp
[  B 132.0]    ├──• 📄 ne_10m_lakes_historic.shx
[KiB 44.68]    ├──• 🌐 ne_10m_lakes_north_america.README.html
[  B 7.000]    ├──• 📄 ne_10m_lakes_north_america.VERSION.txt
[  B 5.000]    ├──• 📄 ne_10m_lakes_north_america.cpg
[MiB 7.695]    ├──• 📄 ne_10m_lakes_north_america.dbf
[  B 143.0]    ├──• 📄 ne_10m_lakes_north_america.prj
[KiB 732.2]    ├──• 📄 ne_10m_lakes_north_america.shp
[KiB 9.176]    ├──• 📄 ne_10m_lakes_north_america.shx
[KiB 30.98]    ├──• 🌐 ne_10m_lakes_pluvial.README.html
[  B 7.000]    ├──• 📄 ne_10m_lakes_pluvial.VERSION.txt
[  B 5.000]    ├──• 📄 ne_10m_lakes_pluvial.cpg
[KiB 39.72]    ├──• 📄 ne_10m_lakes_pluvial.dbf
[  B 147.0]    ├──• 📄 ne_10m_lakes_pluvial.prj
[KiB 273.3]    ├──• 📄 ne_10m_lakes_pluvial.shp
[KiB 1.184]    └──• 📄 ne_10m_lakes_pluvial.shx

```

---
> 🚀 Wygenerowano przy użyciu [cargo-plot](https://crates.io/crates/cargo-plot) | Źródło: [GitHub](https://github.com/j-Cis/cargo-plot)

