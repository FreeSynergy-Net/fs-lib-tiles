# fs-lib-tiles

Map tiles for FreeSynergy programs. Built with help from Claude (AI).

## Deutsch

Eine Bibliothek für Kartenkacheln: welche Kacheln ein Gebiet braucht, woher sie kommen und in welcher Reihenfolge
Quellen gefragt werden. Noch nicht veröffentlicht.

## English

A library for map tiles: which tiles an area needs, where they come from and in which order sources are asked.
Not released yet.

## For developers

- Crate `fs-tiles` (no I/O). Crate `fs-tiles-pmtiles` (PMTiles v3 archives from a file or over HTTP, with limits on
  what an archive can make us read). Crate `fs-tiles-cache` (a disk cache around any source).
  Crate `fs-tiles-region` (an area of a source into one offline package). Licence: MIT OR Apache-2.0.
