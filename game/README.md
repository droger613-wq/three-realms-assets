# 《轉生戰記：三界天秤》遊戲程式

手機直式觸控為主；電腦用滑鼠點擊和拖拉玩同一套畫面。
素材在 repo 根目錄 `models/`，程式在 `game/`（Rust workspace，版本固定在 `rust-toolchain.toml`）。

## 怎麼玩
- 村莊：點地面走路，點房子或村民就會走過去使用。站在樹、礦、藥草旁邊會自動採集。
- 第一章（人類線）：新遊戲從森林開始，跟著對話、選擇和目標前進。選擇沒有對錯，也不會錯過主線；三個選擇會移動天秤，玩家只看到文字結果。劇情戰打輸可以再試，對手每次會少兩成體力。武器店、鍛造工坊和據點隨劇情開放；劇情加入前的舊存檔全部照常開放。
- 採集：限時兩分鐘的割草模式。拖動畫面走路，武器和目前最強的各元素技能會自動出手；升級時喚醒或強化技能。素材可以帶回去，也可以當場全部換成金幣。
- 據點：在空地蓋民房、農田和工坊，把素材加工成貨品，完成訂單換金幣和名聲，名聲會開放新土地。民房、農田、熔爐升到 3 級和 5 級會換外觀。離開遊戲後最多繼續生產 8 小時。
- 戰鬥：按住一顆符石拖動，經過的符石會交換，放手後三顆連線就消除並連鎖。每次移動限時 5 秒（從第一步開始算），時間到自動放手；移動時戰場放慢到一成。
- 武器店：用金幣買武器，隨時可以更換，再用金幣加礦石或金屬錠強化，最多 5 次。武器決定普通攻擊的力道、距離和推力。選了武器專精就會送一把那種武器，拿著同類武器時專精等級才算數。
- 鍛造工坊（和武器店同一間）：10 種武器各有 7 種屬性、4 種金屬，店裡買不到，要用金屬礦、屬性靈礦、金屬錠和據點貨品打造。金屬決定強度，越強的礦越少見（數值與機率在 `metal.rs`）；礦在採集時挖礦或打倒菁英怪取得，三個地區各產不同屬性的靈礦。材料在 `armory.rs` 的 `materials`。
- 防具：頭盔、胸甲、肩甲、靴子各穿一件，用金屬礦和金屬錠打造，沒有屬性，只看金屬。提高生命和防禦，更好的金屬會直接換掉舊的。打好的防具會照金屬的顏色穿在主角身上（`wear.rs`）。
- 每種元素集滿 5 顆就施放該元素目前最強的技能。「滿了就放」或「先存起來」可隨時切換，兩種練到的經驗一樣。
- 打輸由夥伴帶回村，練到的經驗保留，可以再試。

- 音效：選單可調靜音、小、中、大。瀏覽器要等玩家碰過畫面才准許出聲。素材來自 Kenney（CC0），由 `tools/build_sounds.py` 產生。
- 背景音樂：原始檔放 `audio/bgm/`，加進 `tools/build_music.py` 的 `TRACKS` 後執行即可，有收尾的歌會自動接成循環；同一場景可以有多首（`battle_2`、`battle_3`…），每場戰鬥輪流換下一首。場景有 title、village、night、base、gather、dungeon、battle、boss，沒有檔案的場景會用替代曲或保持安靜。
- 存檔：每 5 秒自動存在瀏覽器的 localStorage（戰鬥和採集途中不存），開場可選繼續或新遊戲。主角名字由玩家輸入。

## 模組
- `crates/game-core`：純規則，沒有畫面也不讀寫檔案。技能、配方、進化鏈、技能樹只定義在這裡。`harvest` 採集模式、`town` 據點經營、`armory` 武器店與鍛造、`armor` 防具、`metal` 四種金屬、`story` 第一章的順序、選擇與結果。
- `crates/game-content`：種族、武器、建築的模型對照。
- `crates/game-client`：Bevy 0.20.1 畫面。
  - `input` 觸控與滑鼠合成同一個指標；`act` 所有可點的動作；`ui`／`hud`／`modals` 介面；`theme` 配色、字型與元件
  - `board` 轉珠盤；`lane` 戰場；`scene` 村莊與鏡頭；`actors` 角色動作與手持武器；`save` 存檔
  - `modes` 採集與據點的面板；`smithy` 武器店與鍛造的面板；`cast` 決定誰在哪裡登場（完整名單見 `CHARACTERS.md`）；`harvest_view`、`town_view` 對應的 3D 場景；`story_view` 劇情人物、目標指標、旗幟、圍牆和天色；`burst` 採集時各元素的打擊特效；`sound` 比對前後狀態決定播放哪個音效；`naming` 主角命名（用網頁的輸入欄，才能打中文）

## 規範
- 單檔不超過 1200 行；提交前跑 `cargo fmt`。
- 玩家看得到的字都放 `assets/i18n/zh-TW.json`。加字後執行 `python3 tools/build_font.py` 重建字型；字型另含 5401 個常用字供玩家取名；缺字或缺 key 時測試會失敗。
- 劇情台詞的 key 是 `ch1.<場景>.<第幾句>`，誰說話和場景順序在 `story.rs`；兩邊句數不合時測試會失敗。
- 介面圖示由遊戲模型算圖，不另外畫：`cd tools/icons && npm i && npm run render`。
- 新的建築模型先跑 `python3 tools/fix_overlaps.py <檔案>`：同一平面上疊了兩種顏色的牆會閃爍破碎，加 `--write` 可直接修正。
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
