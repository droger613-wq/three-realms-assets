# 《轉生戰記：三界天秤》Phase 0 骨架

主 repo：droger613-wq/three-realms-assets。素材在 repo 根目錄 models/ 等，
程式在 game/（Rust workspace）。先本地驗證，未 push。

## 架構與模組邊界（解耦先行）
- `crates/game-core`：純邏輯，無 Bevy、無渲染、無 IO。轉珠、RuneChannel、
  ReleaseMode（Instant/Magazine）、合成演化樹、技能熟練度、公會任務狀態機、
  版本化存檔、確定性種子 PRNG。可獨立單元測試與平衡模擬。
- `crates/game-content`：靜態資料定義（種族/技能/武器/建築），名稱一律 i18n key，
  資料在 data/content.json。
- `crates/game-client`：Bevy 0.20.1（pin）畫面層。鎖定等角相機、glb 載入、
  i18n 語言檔、AdProvider mock、響應式版面與輸入抽象。
- 依賴單向：game-client -> game-content -> game-core，編譯器強制邊界。

## 程式規範
- 單檔不超過 1200 行，接近上限先拆，新功能優先開新模組。
- 多語言：玩家可見文字不寫死，走語言檔 key（assets/i18n/zh-TW.json 先行，
  預留 en/ja），UI 排版預留文字長度變化。
- 直式/橫式雙介面：不寫死單一方向。
  - 直式（手機觸控）：轉珠盤面下置、戰場上置、HUD 頂置。
  - 橫式（電腦滑鼠/平板）：轉珠盤面側置、戰場置中。
  - layout.rs 依視窗比例切換 Orientation，UI 元件依方向重排；
    input.rs 把觸控/滑鼠/鍵盤抽象成同一組 Action，玩法程式不分裝置。

## 執行
```bash
cargo test            # core + content + client 單元測試
cargo run -p game-client   # 開視窗，載入巴魯 glb（assets/models/baru.glb）
```
WASM/PWA、H5 Games Ads 為後續階段；AdProvider 目前為 mock，離線自動停用廣告。

## Phase 1 vertical slice (local, not pushed yet)
Miru Village exploration (locked isometric, WASD/arrows + click/tap move),
auto gather/mowing with flying drops, first shop (orders/pricing/production),
lane-defense x untimed orb battle (6x5, ReleaseMode toggle, 6 element skills, exp),
two-skill merge/evolution, guild board (daily + chapter 1 main quest),
Lika/Baru dialogue + hot-spring event, save/load (F5/F9, save v2).
Keys: E interact, G accept main quest, R resolve board, Space release,
M toggle mode, F shop, Enter dialogue.
Placeholders: building/NPC colored blocks (Wave models swap in), Baru glb,
no orb-board UI grid yet (logic in core), no audio, portrait art not in client.

## Wave 4 buildings

16 art-matched buildings (`models/buildings_art/bld_01..16`) regenerated locally via headless Blender scripts `build_art_buildings_set1/2.py`; village places (guild/shop/tavern/smithy/hotspring/shrine/farm/apothecary/restaurant/bamboo) all load real glb, no building block fallback.

## Seven-element orbs

Skill/orb colors are seven elements: fire=red, wood=green, water=blue,
earth=yellow, light=white, dark=black, wind=cyan/teal (`OrbColor::ALL`,
one RuneChannel per element; NO strong starter skill). A 6x5 (30-cell)
board with seven colors can be dead
(no adjacent swap makes a match), so core detects dead boards
(`has_possible_move`) and auto-reshuffles on resolve; new boards always
start match-free with a possible move.

Skill catalog (`game-core::skill_catalog`, mirrored in game-content
`content.json`): 133 skills = 20 weak tier-0 life skills (packing,
weight feel, lukewarm touch, hermit life, jobless...) + 15 per orb
element (x7 = 105) plus 8 basic martial arts. Starters are three
1-of-3 weak-skill choices; strong skills come from combining weak
skills (weak+weak, weak+element) or element-tree unlocks whose root
is a weak skill. Level-up offers only weak / tier<=2 skills. Martial arts (sword/bow/hammer/whip/spear/axe/staff/body)
have NO element and are all owned from the start: any orb clear of any
color feeds one shared martial exp pool, and the player chooses which
weapon art to spend it on (`GameState::upgrade_martial`). Equipped weapon
still gates martial use (matching +20% power, wrong weapon unusable,
plain skills always usable). 37 merge recipes (13 cross-element + 24 weak combos); level-up
1-of-3 draws weak/low-tier skills minus owned. Skill trees: 15 trees in
`game-core::skill_tree` -- 8 weapon trees (root + 3 branches + mastery,
spend martial pool) and 7 element trees (weak root + 15 skills, prerequisite
skill at Lv2+); mirrored in content.json `skill_trees`, node names
i18n `tree.<id>`.

## Dungeon + leveling

Seeded dungeon room graph (entrance/battle/treasure/rest/boss, always
connected, boss reachable); encounters trigger lane-defense x orb battles;
treasure opens once; retreat to village anytime keeping loot/exp (J enter,
N advance, T treasure, B retreat). Leveling has no cap: exp curve +
stat growth, level-up queues a 1-of-3 skill choice (keys 1/2/3), skill
proficiency exp from orb clears, starter-village grinding diminishes but
never reaches zero, leaving/returning to the village is always free.

## 初始技能與進化（2026-12-25 定案）
七屬性固定初始：火溫度調節、水儲水、木捆包、土捏陶、風疾風步行、光五感敏銳、暗操偶。各沿進化鏈升級成強魔法，初始能力保留不取代。武術只有體操起步，Lv3 進化體術，體術 Lv3 選一種武器專精（選後鎖定、不可重選），體術與武器各一種。

## Skill UI + branch effects (2026-12-25)
K or the top-right button opens the skill panel (mouse/touch, portrait
near-full-width, landscape centered, scrollable): element evolution
offers (initial -> next, ready/level requirement), martial path
(gymnastics -> body art -> choose ONE weapon specialization, locked),
martial exp upgrades, and all 15 skill trees with node states
(unlocked/available/locked, cost, level); ,/. switch trees, Esc closes.
Martial branch/mastery nodes now feed battle math via
`skill_tree::branch_bonus` (skill damage, basic dps, knockback, enemy
speed, base damage), snapshotted at battle start and refreshed on
unlock. HUD/panel use a subset Noto Sans CJK TC font
(assets/fonts, OFL) so zh-TW renders in WASM.

## WASM trial build
```bash
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.131 # match Cargo.lock
bash web/build_wasm.sh        # -> web/dist (WebGL2, PWA shell + sw.js)
python3 -m http.server --directory web/dist 8000
```
WebGL2 is the baseline (no WebGPU feature); canvas fits parent, so
portrait phone / landscape desktop layouts both apply. Service worker
runtime-caches wasm/js/assets for offline PWA play after first load.
Only scene-loaded assets are copied into dist. Save/load (F5/F9) is
native-filesystem only for now; web saves are a follow-up
(localStorage/IndexedDB).
