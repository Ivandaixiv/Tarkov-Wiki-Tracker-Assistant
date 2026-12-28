# Wiki catalog and attribution

The bundled catalog was retrieved on 2026-12-26 from Escape from Tarkov Wiki contributors:
- https://escapefromtarkov.fandom.com/wiki/Quests (revision 371268)
- https://escapefromtarkov.fandom.com/wiki/Hideout (revision 370568)

Wiki text is available under Creative Commons Attribution-NonCommercial-ShareAlike (as reported by the source API):
https://www.fandom.com/licensing
History and author attribution are available through each page's history. No endorsement is implied. Underlying game names and assets belong to their respective owners. Offline reference maps are now bundled; see the map-source manifest and map attribution below.

The original retrieved wikitext is retained in wiki/. catalog.json is a modified extraction of the quest/objective and Hideout/requirement tables, with wiki markup removed and stable source keys added. This derived catalog is distributed under CC BY-NC-SA; that notice applies to data, separately from application code.

Coverage: 536 named quests listed in the Quests tables and all 69 numbered construction levels across 27 Hideout modules, with 1,998 checklist lines. Includes optional/context lines and special/seasonal modules as listed by the wiki. Alternative paths are retained as text rather than enforced as dependencies. This is a snapshot, not a guarantee of availability in a particular account, edition, mode, patch, or event. Story chapters outside the Quests tables and dynamically assigned daily/weekly tasks are not included.

Refresh manually with Node 18+: node scripts/import-wiki.cjs. Review source changes, counts, optional/alternative wording, and tests before shipping a new snapshot. The running application never fetches data. Catalog mission objectives now reconcile exact text on refresh: unchanged objectives retain progress; changed/removed definitions are archived with progress for review. Construction edits remain preserved.

## Offline map artwork

Bundled offline reference maps

Retrieved 2026-12-26 from Escape from Tarkov Wiki file pages. Map artwork remains credited to its creators. File pages and their histories provide original authorship and reuse information. Game content belongs to its respective owners.

Maps were converted from CDN WebP thumbnails to PNG and proportionally resized to at most 2048 pixels on either axis. No objective markers were generated. Source URLs, revisions, dimensions, hashes, and metadata are recorded in manifest.json.

- Ground Zero: [GroundZero3DMapByRe3mr.png](https://escapefromtarkov.fandom.com/wiki/File:GroundZero3DMapByRe3mr.png)
- Customs: [re3mrCustoms2.jpg](https://escapefromtarkov.fandom.com/wiki/File:Re3mrCustoms2.jpg)
- Woods: [WikiWoodsRe3mr.jpg](https://escapefromtarkov.fandom.com/wiki/File:WikiWoodsRe3mr.jpg)
- Interchange: [InterchangeMapByre3mr.jpg](https://escapefromtarkov.fandom.com/wiki/File:InterchangeMapByre3mr.jpg)
- Factory: [Factory2DMapbyRe3mr.jpg](https://escapefromtarkov.fandom.com/wiki/File:Factory2DMapbyRe3mr.jpg)
- Shoreline: [ShorelineQuestsRe3mr.jpg](https://escapefromtarkov.fandom.com/wiki/File:ShorelineQuestsRe3mr.jpg)
- Reserve: [Re3mrReserveCardinalNorthWikiVer.jpg](https://escapefromtarkov.fandom.com/wiki/File:Re3mrReserveCardinalNorthWikiVer.jpg)
- Lighthouse: [Re3mrLighthouseVerticalDay-min.jpg](https://escapefromtarkov.fandom.com/wiki/File:Re3mrLighthouseVerticalDay-min.jpg)
- Streets of Tarkov: [StreetsOfTarkov3DMapByRE3MR.jpg](https://escapefromtarkov.fandom.com/wiki/File:StreetsOfTarkov3DMapByRE3MR.jpg)
- The Lab: [TheLabMapFull.png](https://escapefromtarkov.fandom.com/wiki/File:TheLabMapFull.png)
- Terminal: [Terminal2DMapByRE3MR.jpg](https://escapefromtarkov.fandom.com/wiki/File:Terminal2DMapByRE3MR.jpg)

Refresh (development only): node scripts/discover-maps.cjs; node scripts/download-maps.cjs; python scripts/convert-maps.py; node scripts/generate-map-assets.cjs; cargo fmt. Python requires Pillow only for asset preparation; the installed application needs neither Python nor Node. Inspect source selection and attribution when refreshing.

## Mission unlock requirement snapshot
Loyalty-tier and quests-completed thresholds were read from individual quest infoboxes on 2026-12-26. data/mission-unlocks.json records source revision IDs and extracted requirement values. The wiki template labels these as Loyalty level and LL quests completed. 298 of the 536 catalog missions expose an explicit numeric tier; unavailable values are retained as unknown. These additional source-derived metadata follow the same upstream wiki attribution as the catalog. Refresh with node scripts/import-unlocks.cjs before regenerating a release.

## EFT Ammo reference snapshot
Numeric ammunition values and source comparison scores are saved in data/reference/stats.json, extracted from EFT Ammo on 2026-12-26. Original charts are rendered by this application. The headset graphic's numeric range/rating values were transcribed as a single source dataset, with a fingerprint and retrieval date; the site's separate prose walking/running test is not mixed with them. See reference/ATTRIBUTION.md for source credits, interpretation, and upstream rights notices. No original site software, prose, or chart image is bundled.

## Embedded trader portraits

Local trader portraits

Portrait artwork: Battlestate Games; source file pages/history: Escape from Tarkov Wiki contributors. Retrieved 2026-12-26. No endorsement is implied. Original artwork remains subject to its owners rights; application code licensing does not license game artwork.

Images were converted from source thumbnails to PNG with preserved aspect ratio, at most 160 pixels on either axis. The executable embeds the PNGs and caches small textures. Source URLs, metadata, dimensions and SHA-256 hashes are recorded in manifest.json.

- Prapor: [File:Prapor Portrait.png](https://escapefromtarkov.fandom.com/wiki/File:Prapor_Portrait.png)
- Therapist: [File:Therapist Portrait.png](https://escapefromtarkov.fandom.com/wiki/File:Therapist_Portrait.png)
- Fence: [File:Fence Portrait.png](https://escapefromtarkov.fandom.com/wiki/File:Fence_Portrait.png)
- Skier: [File:Skier Portrait.png](https://escapefromtarkov.fandom.com/wiki/File:Skier_Portrait.png)
- Peacekeeper: [File:Peacekeeper Portrait.png](https://escapefromtarkov.fandom.com/wiki/File:Peacekeeper_Portrait.png)
- Mechanic: [File:Mechanic Portrait.png](https://escapefromtarkov.fandom.com/wiki/File:Mechanic_Portrait.png)
- Ragman: [File:Ragman Portrait.png](https://escapefromtarkov.fandom.com/wiki/File:Ragman_Portrait.png)
- Jaeger: [File:Jaeger Portrait.png](https://escapefromtarkov.fandom.com/wiki/File:Jaeger_Portrait.png)
- Ref: [File:Ref Portrait.png](https://escapefromtarkov.fandom.com/wiki/File:Ref_Portrait.png)
- Lightkeeper: [File:Lightkeeper Portrait.png](https://escapefromtarkov.fandom.com/wiki/File:Lightkeeper_Portrait.png)
- BTR Driver: [File:BTR Driver Portrait.png](https://escapefromtarkov.fandom.com/wiki/File:BTR_Driver_Portrait.png)

Development refresh: node scripts/download-traders.cjs; python scripts/convert-traders.py; node scripts/generate-trader-assets.cjs; cargo fmt. Python/Pillow are preparation tools only; users need neither Python nor Node.

## Source recheck

All datasets and existing asset selections rechecked 2026-12-28T00:42:55.691Z. Current wiki revisions: Quests 373385, Hideout 373381. Original creator/licensing notices above remain applicable. The one objective change and unchanged numeric/artwork hashes are recorded in [refresh-report.json](./refresh-report.json). Original headset transcription date is retained; rechecking an unchanged source does not establish patch accuracy.
