# 0009 — Square corners ride a patched rune-kit

Leaf's geometry is 0px everywhere and 3px on key caps. rune-kit hardcodes radii in the surfaces it owns — code card `8.0`, callout `6.0`, scrollbar at `width / 2.0`, a toggle at `999.0` — so the app cannot style its way to square. The change is a radius token in rune-kit, offered upstream first and carried as a patch on the pinned revision until it lands. The alternatives either concede the design's only geometric signature (accept round fences) or re-implement a component the kit already does well (draw our own markdown code and scrollbar).
