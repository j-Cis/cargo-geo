
---

# 1. Podstawowe obiekty geometryczne

| Koncepcja geometryczna | GeoJSON           | TopoJSON          | SHP                     |
| ---------------------- | ----------------- | ----------------- | ----------------------- |
| Punkt                  | `Point`           | `Point`           | `Point`                 |
| Zbiór punktów          | `MultiPoint`      | `MultiPoint`      | `MultiPoint`            |
| Linia                  | `LineString`      | `LineString`      | `Polyline`              |
| Zbiór linii            | `MultiLineString` | `MultiLineString` | `Polyline` (multi-part) |
| Polygon                | `Polygon`         | `Polygon`         | `Polygon`               |
| MultiPolygon           | `MultiPolygon`    | `MultiPolygon`    | `Polygon` (multi-part)  |

**Uwaga fundamentalna:**

* SHP **nie ma osobnego typu MultiPolygon**
* TopoJSON **dzieli łuki między obiektami**
* GeoJSON **duplikuje współrzędne**

---

# 2. Obiekty kontenerowe

| Typ                  | GeoJSON              | TopoJSON             | SHP        |
| -------------------- | -------------------- | -------------------- | ---------- |
| pojedyncza geometria | `Geometry`           | `Geometry`           | rekord     |
| zbiór geometrii      | `GeometryCollection` | `GeometryCollection` | brak       |
| obiekt z atrybutami  | `Feature`            | `Object`             | rekord DBF |
| zbiór obiektów       | `FeatureCollection`  | `Topology.objects`   | plik SHP   |

Interpretacja:

**GeoJSON**

```
FeatureCollection
 ├─ Feature
 │   ├─ geometry
 │   └─ properties
```

**TopoJSON**

```
Topology
 ├─ arcs
 └─ objects
     ├─ geometry
     └─ properties
```

**SHP**

```
SHP geometry
DBF attributes
SHX index
```

---

# 3. Typy geometryczne szczegółowo

## GeoJSON

```
Point
MultiPoint
LineString
MultiLineString
Polygon
MultiPolygon
GeometryCollection
```

plus kontenery:

```
Feature
FeatureCollection
```

---

## TopoJSON

TopoJSON używa **tych samych typów co GeoJSON**, ale geometria odnosi się do **arcs**.

```
Point
MultiPoint
LineString
MultiLineString
Polygon
MultiPolygon
GeometryCollection
```

ale:

```
coordinates → arcs
```

czyli:

```
arcs: [
  [[0,0],[10,10],[20,20]]
]
```

a geometria wskazuje indeksy.

---

## SHP

Typy SHP są **inne i bardziej rozdrobnione**.

| Kod | Typ         |
| --- | ----------- |
| 0   | Null shape  |
| 1   | Point       |
| 3   | PolyLine    |
| 5   | Polygon     |
| 8   | MultiPoint  |
| 11  | PointZ      |
| 13  | PolyLineZ   |
| 15  | PolygonZ    |
| 18  | MultiPointZ |
| 21  | PointM      |
| 23  | PolyLineM   |
| 25  | PolygonM    |
| 28  | MultiPointM |
| 31  | MultiPatch  |

Czyli:

SHP wspiera dodatkowo:

* **Z** (wysokość)
* **M** (measure)
* **MultiPatch** (3D surfaces)

---

# 4. Model danych

| Cecha                   | GeoJSON | TopoJSON     | SHP     |
| ----------------------- | ------- | ------------ | ------- |
| struktura               | JSON    | JSON         | binarna |
| topologia               | ❌       | ✔            | ❌       |
| współdzielenie krawędzi | ❌       | ✔            | ❌       |
| duplikacja punktów      | duża    | minimalna    | duża    |
| atrybuty                | JSON    | JSON         | DBF     |
| kompresja               | słaba   | bardzo dobra | średnia |

---

# 5. Przykład tego samego obiektu

## GeoJSON

```
{
 "type": "Polygon",
 "coordinates": [
   [[0,0],[10,0],[10,10],[0,10],[0,0]]
 ]
}
```

---

## TopoJSON

```
{
 "type": "Topology",
 "arcs": [
   [[0,0],[10,0],[0,10],[-10,0],[0,-10]]
 ],
 "objects": {
   "poly": {
     "type": "Polygon",
     "arcs": [[0]]
   }
 }
}
```

---

## SHP (logicznie)

```
ShapeType = 5 (Polygon)

Parts:
0

Points:
0,0
10,0
10,10
0,10
0,0
```

---

# 6. Różnica filozoficzna (najważniejsza)

### GeoJSON

**opisuje geometrię**

każdy obiekt zapisany niezależnie

---

### TopoJSON

**opisuje topologię**

granice współdzielone między obiektami

np.

```
Polska | Niemcy
```

mają **jedną wspólną granicę**

---

### SHP

**format archiwalny GIS**

* szybki
* binarny
* ale starożytny (1998)

---

# 7. Wydajność (przykładowo dla map świata)

| Format   | Rozmiar |
| -------- | ------- |
| GeoJSON  | ~80 MB  |
| TopoJSON | ~15 MB  |
| SHP      | ~40 MB  |

TopoJSON bywa **5× mniejszy**.

---

# 8. Funkcje których brakuje

| Funkcja        | GeoJSON | TopoJSON | SHP |
| -------------- | ------- | -------- | --- |
| 3D             | ❌       | ❌        | ✔   |
| topologia      | ❌       | ✔        | ❌   |
| UTF-8          | ✔       | ✔        | ❌   |
| struktura JSON | ✔       | ✔        | ❌   |

---

# 9. Najważniejsza różnica w jednym zdaniu

**GeoJSON**

> opisuje *co to jest*

**TopoJSON**

> opisuje *jak to się łączy*

**SHP**

> zapisuje *surowe punkty w pliku binarnym*

---