# Geometry functions

<!-- doccheck: sql .mode list -->
<!-- doccheck: sql .headers off -->

Functions on GEOMETRY values. The result of each example is shown under it.

| Function | Description |
|---|---|
| [`st_astext`](#st_astext) | Returns the Well-Known Text (WKT) representation of the geometry |
| [`st_aswkb`](#st_aswkb) | Returns the Well-Known Binary (WKB) representation of the geometry |
| [`st_crs`](#st_crs) | Returns the Coordinate Reference System (CRS) identifier of the geometry |
| [`st_geomfromwkb`](#st_geomfromwkb) | Creates a geometry from Well-Known Binary (WKB) representation |
| [`st_intersects_extent`](#st_intersects_extent) | Returns true if the geometries bounding boxes intersect |
| [`st_setcrs`](#st_setcrs) | Sets the Coordinate Reference System (CRS) identifier of the geometry |
| [`vertex_extract`](#vertex_extract) | Extracts the specified coordinate (X, Y, Z, M) from a point geometry |

## st_astext

```text
st_astext(geom GEOMETRY) → VARCHAR
```

Returns the Well-Known Text (WKT) representation of the geometry

Also: `st_aswkt`.

```sql,no-run
SELECT ST_AsText(ST_GeomFromWKB(X'01010000000000000000000000000000000000000000000000'));
```

## st_aswkb

```text
st_aswkb(geom GEOMETRY) → BLOB
```

Returns the Well-Known Binary (WKB) representation of the geometry

Also: `st_asbinary`.

```sql,no-run
SELECT st_aswkb(ST_GeomFromWKB(X'01010000000000000000000000000000000000000000000000000'));
```

## st_crs

```text
st_crs(geom GEOMETRY) → VARCHAR
```

Returns the Coordinate Reference System (CRS) identifier of the geometry

## st_geomfromwkb

```text
st_geomfromwkb(wkb BLOB) → GEOMETRY
```

Creates a geometry from Well-Known Binary (WKB) representation

```sql,no-run
SELECT ST_GeomFromWKB(X'01010000000000000000000000000000000000000000000000');
```

## st_intersects_extent

```text
st_intersects_extent(geom1 GEOMETRY, geom2 GEOMETRY) → BOOLEAN
```

Returns true if the geometries bounding boxes intersect

```sql
SELECT 'POINT(5 5)'::GEOMETRY && 'LINESTRING(0 0, 10 20)'::GEOMETRY;
```

```text
true
```

## st_setcrs

```text
st_setcrs(geom GEOMETRY, crs VARCHAR) → GEOMETRY
```

Sets the Coordinate Reference System (CRS) identifier of the geometry

## vertex_extract

```text
vertex_extract(geom GEOMETRY, coordinate VARCHAR) → DOUBLE
```

Extracts the specified coordinate (X, Y, Z, M) from a point geometry

```sql,no-run
SELECT vertex_extract('POINT(1 2 3)', 'Z');
```
