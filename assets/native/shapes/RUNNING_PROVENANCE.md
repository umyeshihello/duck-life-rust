# Running pose shape assets

`121.png` and `135.png` plus `122.png`–`134.png` are PNG shape exports from the untouched `assets/Duck Life 1.swf` (SHA-256 `503eb1608277a0ae4822f71112cdc3820a25d8eca804013875e2b28474cfcfe5`) using JPEXS FFDec 26.5.0, `shape:png` export. The files are keyed by the original SWF character IDs. The running display-list shape bounds and matrices are read from the JPEXS XML dump at `/home/san/.hermes/cache/scratch/ducklife-tags.xml`; source handler scripts are under `reverse-engineering/export/scripts/DefineSprite_288/` and `DefineSprite_54/`.

No edits were made to the SWF. Shape 133 and 135 are tiny overlay pieces at display depths 10 in the corresponding running timeline frames.
