# 《轉生戰記：三界天秤》遊戲程式

手機直式觸控為主；電腦用滑鼠點擊和拖拉玩同一套畫面。
素材在 repo 根目錄 `models/`，程式在 `game/`（Rust workspace，版本固定在 `rust-toolchain.toml`）。

## 怎麼玩
- 村莊：點地面走路，點房子或村民就會走過去使用。站在樹、礦、藥草旁邊會自動採集。
- 戰鬥：按住一顆符石拖動，經過的符石會交換，放手後三顆連線就消除並連鎖。不限時，按住時戰場放慢到一成。
- 每種元素集滿 5 顆就施放該元素目前最強的技能。「滿了就放」或「先存起來」可隨時切換，兩種練到的經驗一樣。
- 打輸由夥伴帶回村，練到的經驗保留，可以再試。

## 模組
- `crates/game-core`：純規則，沒有畫面也不讀寫檔案。技能、配方、進化鏈、技能樹只定義在這裡。
- `crates/game-content`：種族、武器、建築的模型對照。
- `crates/game-client`：Bevy 0.20.1 畫面。
  - `input` 觸控與滑鼠合成同一個指標；`act` 所有可點的動作；`ui`／`hud`／`modals` 介面；`theme` 配色、字型與元件
  - `board` 轉珠盤；`lane` 戰場；`scene` 村莊與鏡頭；`actors` 角色動作與手持武器；`save` 存檔

## 規範
- 單檔不超過 1200 行；提交前跑 `cargo fmt`。
- 玩家看得到的字都放 `assets/i18n/zh-TW.json`。加字後執行 `python3 tools/build_font.py` 重建字型；缺字或缺 key 時測試會失敗。
- 介面圖示由遊戲模型算圖，不另外畫：`cd tools/icons && npm i && npm run render`。
- 直式、橫式都要能玩；不顯示鍵盤提示。
- 平衡以「玩家模擬」測試把關（`state_tests.rs`）：完全不操作會輸，新手隨手拖第一章要會贏。
- 可發展關係的角色都是成年人，關係需要雙方同意；畫面保持全年齡。

## 執行
```bash
cargo test --workspace
cargo install wasm-bindgen-cli --version 0.2.131 --locked   # 要和 Cargo.lock 一致
bash web/build_wasm.sh          # 產生 web/dist，模型會自動去掉用不到的動作
python3 -m http.server --directory web/dist 8000
```
併入 `main` 且測試通過後，會自動部署到 GitHub Pages。

## 授權
介面字型 Huninn（粉圓）採 SIL Open Font License 1.1，見 `crates/game-client/assets/fonts/README.md`。
迷宮場景與骷髏來自 KayKit（Kay Lousberg，CC0），授權原文在 `models/licenses/`。
蘑菇怪與蘑菇王來自 Quaternius Ultimate Monsters（CC0），授權原文同樣在 `models/licenses/`。
