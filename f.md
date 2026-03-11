# RAPORT 2026Q1D070W11_Wed11Mar_111322683

**Wywołana komenda:**
```bash
C:\Users\GEPIDEN\.cargo\bin\cargo-plot.exe plot tree --out-file f.md --print-command --watermark none -w binary --weight-precision 5 --no-dir-weight -s files-first
```

```text
[  B 14.00] ├──• 📄 .gitignore
[KiB 24.44] ├──• 📄 Cargo.lock
[KiB 1.437] ├──• ⚙️ Cargo.toml
[KiB 2.173] ├──• 📄 DEV.txt
[KiB 5.051] ├──• 📝 _gis.md
[KiB 20.69] ├──• 📝 d.md
[KiB 5.099] ├──• 📝 f.md
            ├──┬ 📂 src
[KiB 3.458] │  ├──• 🦀 main.rs
            │  └──┬ 📂 lib
[  B 206.0] │     ├──• 🦀 mod.rs
[  B 852.0] │     ├──• 🦀 modele.rs
[KiB 2.370] │     ├──• 🦀 procesor.rs
            │     ├──┬ 📂 dekoder
[  B 455.0] │     │  ├──• 🦀 filetype_cpg.rs
[  B 688.0] │     │  ├──• 🦀 filetype_dbf_shp.rs
[  B 717.0] │     │  ├──• 🦀 filetype_prj.rs
[KiB 1.175] │     │  ├──• 🦀 filetype_shp.rs
[  B 560.0] │     │  ├──• 🦀 filetype_shx_shp.rs
[  B 540.0] │     │  ├──• 🦀 filetype_versiontxt.rs
[KiB 2.264] │     │  └──• 🦀 mod.rs
            │     ├──┬ 📂 enkoder
[KiB 1.546] │     │  ├──• 🦀 filetype_geojson.rs
[  B 473.0] │     │  ├──• 🦀 filetype_rkyv.rs
[KiB 2.021] │     │  ├──• 🦀 filetype_svg2.rs
[KiB 3.138] │     │  ├──• 🦀 filetype_topojson.rs
[  B 258.0] │     │  └──• 🦀 mod.rs
            │     └──┬ 📂 transformacje
[  B 458.0] │        ├──• 🦀 mod.rs
[  B 313.0] │        ├──• 🦀 proj_dymaxion.rs
[KiB 1.212] │        └──• 🦀 proj_wgs84.rs
            └──┬ 📂 test
[KiB 36.17]    ├──• 🌐 ne_10m_coastline.README.html
[  B 12.00]    ├──• 📄 ne_10m_coastline.VERSION.txt
[  B 5.000]    ├──• 📄 ne_10m_coastline.cpg
[KiB 383.6]    ├──• 📄 ne_10m_coastline.dbf
[MiB 16.15]    ├──• 📄 ne_10m_coastline.geojson
[  B 145.0]    ├──• 📄 ne_10m_coastline.prj
[MiB 3.939]    ├──• 📄 ne_10m_coastline.rkyv
[MiB 6.492]    ├──• 📄 ne_10m_coastline.shp
[KiB 32.39]    ├──• 📄 ne_10m_coastline.shx
[MiB 7.657]    ├──• 📄 ne_10m_coastline.svg
[MiB 16.03]    ├──• 📄 ne_10m_coastline.topojson
[KiB 35.28]    ├──• 🌐 ne_10m_geographic_lines.README.html
[  B 5.000]    ├──• 📄 ne_10m_geographic_lines.cpg
[KiB 38.20]    ├──• 📄 ne_10m_geographic_lines.dbf
[KiB 100.8]    ├──• 📄 ne_10m_geographic_lines.geojson
[  B 145.0]    ├──• 📄 ne_10m_geographic_lines.prj
[KiB 31.58]    ├──• 📄 ne_10m_geographic_lines.rkyv
[KiB 37.93]    ├──• 📄 ne_10m_geographic_lines.shp
[  B 148.0]    ├──• 📄 ne_10m_geographic_lines.shx
[KiB 44.83]    ├──• 📄 ne_10m_geographic_lines.svg
[KiB 100.7]    ├──• 📄 ne_10m_geographic_lines.topojson
[KiB 44.68]    ├──• 🌐 ne_10m_lakes.README.html
[  B 7.000]    ├──• 📄 ne_10m_lakes.VERSION.txt
[  B 5.000]    ├──• 📄 ne_10m_lakes.cpg
[MiB 9.530]    ├──• 📄 ne_10m_lakes.dbf
[MiB 8.237]    ├──• 📄 ne_10m_lakes.geojson
[  B 145.0]    ├──• 📄 ne_10m_lakes.prj
[MiB 3.685]    ├──• 📄 ne_10m_lakes.rkyv
[MiB 2.558]    ├──• 📄 ne_10m_lakes.shp
[KiB 10.68]    ├──• 📄 ne_10m_lakes.shx
[MiB 2.997]    ├──• 📄 ne_10m_lakes.svg
[MiB 8.199]    ├──• 📄 ne_10m_lakes.topojson
[KiB 43.75]    ├──• 🌐 ne_10m_lakes_australia.README.html
[  B 12.00]    ├──• 📄 ne_10m_lakes_australia.VERSION.txt
[  B 5.000]    ├──• 📄 ne_10m_lakes_australia.cpg
[KiB 640.2]    ├──• 📄 ne_10m_lakes_australia.dbf
[KiB 337.5]    ├──• 📄 ne_10m_lakes_australia.geojson
[  B 145.0]    ├──• 📄 ne_10m_lakes_australia.prj
[KiB 174.4]    ├──• 📄 ne_10m_lakes_australia.rkyv
[KiB 95.72]    ├──• 📄 ne_10m_lakes_australia.shp
[  B 772.0]    ├──• 📄 ne_10m_lakes_australia.shx
[KiB 118.7]    ├──• 📄 ne_10m_lakes_australia.svg
[KiB 335.0]    ├──• 📄 ne_10m_lakes_australia.topojson
[KiB 44.68]    ├──• 🌐 ne_10m_lakes_europe.README.html
[  B 7.000]    ├──• 📄 ne_10m_lakes_europe.VERSION.txt
[  B 5.000]    ├──• 📄 ne_10m_lakes_europe.cpg
[MiB 4.769]    ├──• 📄 ne_10m_lakes_europe.dbf
[MiB 1.683]    ├──• 📄 ne_10m_lakes_europe.geojson
[  B 145.0]    ├──• 📄 ne_10m_lakes_europe.prj
[MiB 1.370]    ├──• 📄 ne_10m_lakes_europe.rkyv
[KiB 323.3]    ├──• 📄 ne_10m_lakes_europe.shp
[KiB 6.090]    ├──• 📄 ne_10m_lakes_europe.shx
[KiB 377.4]    ├──• 📄 ne_10m_lakes_europe.svg
[MiB 1.660]    ├──• 📄 ne_10m_lakes_europe.topojson
[KiB 44.68]    ├──• 🌐 ne_10m_lakes_historic.README.html
[  B 7.000]    ├──• 📄 ne_10m_lakes_historic.VERSION.txt
[  B 5.000]    ├──• 📄 ne_10m_lakes_historic.cpg
[KiB 29.71]    ├──• 📄 ne_10m_lakes_historic.dbf
[KiB 47.90]    ├──• 📄 ne_10m_lakes_historic.geojson
[  B 145.0]    ├──• 📄 ne_10m_lakes_historic.prj
[KiB 15.67]    ├──• 📄 ne_10m_lakes_historic.rkyv
[KiB 17.43]    ├──• 📄 ne_10m_lakes_historic.shp
[  B 132.0]    ├──• 📄 ne_10m_lakes_historic.shx
[KiB 20.49]    ├──• 📄 ne_10m_lakes_historic.svg
[KiB 47.84]    ├──• 📄 ne_10m_lakes_historic.topojson
[KiB 44.68]    ├──• 🌐 ne_10m_lakes_north_america.README.html
[  B 7.000]    ├──• 📄 ne_10m_lakes_north_america.VERSION.txt
[  B 5.000]    ├──• 📄 ne_10m_lakes_north_america.cpg
[MiB 7.695]    ├──• 📄 ne_10m_lakes_north_america.dbf
[MiB 2.909]    ├──• 📄 ne_10m_lakes_north_america.geojson
[  B 143.0]    ├──• 📄 ne_10m_lakes_north_america.prj
[MiB 1.895]    ├──• 📄 ne_10m_lakes_north_america.rkyv
[KiB 732.2]    ├──• 📄 ne_10m_lakes_north_america.shp
[KiB 9.176]    ├──• 📄 ne_10m_lakes_north_america.shx
[KiB 823.3]    ├──• 📄 ne_10m_lakes_north_america.svg
[MiB 2.874]    ├──• 📄 ne_10m_lakes_north_america.topojson
[KiB 30.98]    ├──• 🌐 ne_10m_lakes_pluvial.README.html
[  B 7.000]    ├──• 📄 ne_10m_lakes_pluvial.VERSION.txt
[  B 5.000]    ├──• 📄 ne_10m_lakes_pluvial.cpg
[KiB 39.72]    ├──• 📄 ne_10m_lakes_pluvial.dbf
[KiB 704.8]    ├──• 📄 ne_10m_lakes_pluvial.geojson
[  B 147.0]    ├──• 📄 ne_10m_lakes_pluvial.prj
[KiB 180.6]    ├──• 📄 ne_10m_lakes_pluvial.rkyv
[KiB 273.3]    ├──• 📄 ne_10m_lakes_pluvial.shp
[KiB 1.184]    ├──• 📄 ne_10m_lakes_pluvial.shx
[KiB 306.5]    ├──• 📄 ne_10m_lakes_pluvial.svg
[KiB 700.8]    └──• 📄 ne_10m_lakes_pluvial.topojson

```
