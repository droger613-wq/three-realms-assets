# 《轉生戰記：三界天秤》

異世界轉生 × 療癒經營 × 轉珠塔防的冒險 RPG。你是天秤上未被登錄的靈魂——
轉生成人類（或亞人）對抗魔物、轉生成魔物對抗人類，或以弱小神明之姿指定代理人、
在兩邊維持平衡。從新手村練等、採集、開店，一路經營自己的陣營國家。

## ▶ 線上試玩

**https://droger613-wq.github.io/three-realms-assets/**

手機、平板、電腦瀏覽器直接開就能玩（WebGL2，免安裝）。
第一次載入後可離線遊玩（PWA），也可加入主畫面當 App 用。
頁面左下角顯示版本號（commit 短碼），重新整理即是最新版。

![溫泉村莊](previews/03_hotspring_diorama_25d.png)

## 遊戲介紹

- **三線開局**：人類／亞人、魔物、神明代理人，共用神殿選身分開場，
  主角性別、性向、種族、前世職業、外觀皆可自訂，不影響能力與結局。
- **新手村自由節奏**：想練到很強再出村，或拿著原始弱技能立刻出發都可以，
  隨時能回村；主線包含在公會任務裡，接不接、什麼時候接由玩家決定，沒有倒數催促。
- **療癒系基調**：種田、釣魚、採集、料理、泡溫泉、裝飾村莊、養幼龍、慶典；
  戰敗被送回家，沒有永久死亡，衝突也能談判、餵食、治療、安撫解決。
- **現代知識優勢**：農業、醫藥衛生、食品保存、工程、化學、商業、教育、戰術——
  回憶原理 → 找替代材料 → 實驗 → 原型 → 教會村民 → 量產，改變異世界。
- **經營陣營國家**：從一間小店到城市模擬，生產鏈（小麥→麵粉→麵包坊、
  鐵礦→鍛造、藥草→藥鋪…）、訂單、季節、品牌與物流，對抗另一陣營。

## 玩法

四大支柱，同一條循環：

1. **割草採集**：自動攻擊打怪採集，素材飛進背包，製作武器防具。
2. **村莊經營**：開店接訂單、定價、生產排程、聲望，逐步擴成城市。
3. **技能合成進化**：技能、武器、防具、道具都能通用合成演化；
   熟練度靠實戰累積，達門檻進化。
4. **劇情／迷宮 RPG**：橫向塔防 × 限時轉珠戰鬥，主線走公會任務板。

### 戰鬥：橫向塔防 × 轉珠

敵人從右邊推進，我方基地與主角在左邊守線；下方 6×5 轉珠盤面每次移動限時 5 秒，
七色對應七屬性：火（紅）、水（藍）、木（綠）、土（黃）、光（白）、暗（黑）、風（青）。
消除對應顏色累積該屬性技能經驗與符能，符能滿了釋放技能；
可切換即時釋放（Instant）或蓄力手動釋放（Magazine）。死盤自動重洗。

### 弱技能開局，進化變強

開局沒有強技能，只有七個生活系初始技能，逐漸進化成強力魔法，初始能力全程保留：

| 屬性 | 初始技能 | 進化方向 |
|---|---|---|
| 火 | 溫度調節 | 火球術 → 爆裂火花 → 流星火雨 → 焚天火浪 |
| 水 | 儲水 | 水箭術 → 霜凍束縛 → 海嘯波 → 暴風雪 |
| 木 | 捆包 | 藤蔓束縛 → 荊棘甲 → 樹人守衛 → 世界樹祈禱 |
| 土 | 捏陶 | 黏土魔像 → 水晶尖刺 → 山岳守衛 → 地形改造 |
| 風 | 疾風步行 | 疾風步 → 飛行術 → 龍捲風 → 颶風 |
| 光 | 五感敏銳 | 真實之眼 → 聖光淨化 → 復活之光 → 天秤裁決 |
| 暗 | 操偶 | 影步 → 魔物馴服 → 吞噬 → 暗蝕日蝕 |

武術從「體操」起步，進化「體術」後選一種武器專精（劍／弓／鎚／鞭／槍／斧／杖，
選後鎖定）；消任何顏色的珠子都累積武術經驗。共 137 種技能、15 棵技能樹
（七屬性＋八武術），分支節點直接影響戰鬥數值。

### 迷宮與練等

隨機生成的迷宮房間（戰鬥／寶箱／休息／Boss），隨時可撤退回村、保留戰利品與經驗。
等級無上限，升級三選一學技能；新手村練等收益遞減但不歸零，離村與回村完全自由。

## 操作

**手機與電腦都只用點選／滑鼠，不需要鍵盤。**

- 點地面：主角移動
- 點下方選單：依情境顯示可用功能
  - 村莊：互動／公會主線／進迷宮／商店經營／對話繼續
  - 迷宮：前進房間／開寶箱／撤退回村
  - 戰鬥：轉珠消除／釋放技能／切換模式
  - 升級：直接點技能名選擇
- 右上「技能樹」按鈕：進化、選武器專精、15 棵技能樹點選
- 存檔／讀檔按鈕常駐；網頁版存瀏覽器 localStorage，桌面版存 `save.json`
- 直式（手機）與橫式（電腦／平板）雙介面，視窗比例自動切換版面

## 截圖

| 建築群 | 角色 |
|---|---|
| ![建築](previews/17_art_buildings_set1_25d.png) | ![巴魯](previews/01_tiger_beastman_comparison_25d.png) |
| ![建築2](previews/18_art_buildings_set2_25d.png) | ![史萊姆與水晶](previews/02_slimes_and_crystals_25d.png) |

### Wave 5 依立繪打造 KayKit 風格角色（28 位，`models/characters_art/`）

![Wave 5 全 28 位新角色編號縮圖總覽](previews/23_wave5_all_28_thumbnails.png)

| Set 1（#1–#8） | Set 2（#9–#17） |
|---|---|
| ![Wave 5 Set 1](previews/19_art_chars_set1_25d.png) | ![Wave 5 Set 2](previews/20_art_chars_set2_25d.png) |
| **Set 3（#18–#24）** | **Set 4（#25–#28）** |
| ![Wave 5 Set 3](previews/21_art_chars_set3_25d.png) | ![Wave 5 Set 4](previews/22_art_chars_set4_25d.png) |

對話立繪為厚塗手繪風，遊玩畫面為鎖定等角 2.5D 低多邊形 Q 版。

## 角色立繪

16 位主要角色厚塗立繪：

| 菲歐・村長・諾亞・小雪 | 賽菲亞・萊恩・艾莉西亞・格魯姆 |
|---|---|
| ![立繪1](portraits/portrait_sheet1.svg) | ![立繪2](portraits/portrait_sheet2.svg) |
| **無名者・幼龍・絲絲・希爾** | **古魯・米菈・莉卡・巴魯** |
| ![立繪3](portraits/portrait_sheet3.svg) | ![立繪4](portraits/portrait_sheet4.svg) |

![巴魯立繪](portraits/portrait_baru_tiger.jpg)

## 場景與建築立繪

| 公會大廳 | 溫泉旅館 |
|---|---|
| ![公會大廳](portraits/scene_guild_hall.svg) | ![溫泉旅館](portraits/scene_hotspring_inn.svg) |
| **獸人帳篷** | **鍛造爐工坊** |
| ![獸人帳篷](portraits/scene_beast_tent.svg) | ![鍛造爐工坊](portraits/scene_forge.svg) |

建築外觀（無人物版）：

| 公會 | 溫泉旅館 | 獸人帳篷 | 鍛造工坊 |
|---|---|---|---|
| ![公會建築](portraits/building_guild.svg) | ![溫泉建築](portraits/building_hotspring.svg) | ![帳篷建築](portraits/building_beast_tent.svg) | ![鍛造建築](portraits/building_forge.svg) |

## 技術架構

- **引擎**：[Bevy](https://bevyengine.org/) 0.20.1（Rust），WASM 為主要平台
  （WebGL2 基線、PWA 離線），同一份程式碼可出 Windows／macOS／Linux 桌面版。
- **三 crate 解耦**（依賴單向，編譯器強制邊界）：
  - `game/crates/game-core`：純邏輯、無渲染。轉珠、技能進化、技能樹、
    公會任務狀態機、迷宮生成、版本化存檔，可獨立單元測試。
  - `game/crates/game-content`：種族／技能／武器／建築等靜態資料，名稱走 i18n key。
  - `game/crates/game-client`：Bevy 畫面層。鎖定等角相機、glTF 載入、
    直橫響應式版面、點選輸入、廣告抽象層。
- **程式規範**：單檔 ≤ 1,200 行、解耦先行、多語言介面（繁中先行，預留英／日）、
  直橫雙介面、全選單化操作。
- **部署**：push 到 `main` 後 GitHub Actions 自動建置 WASM 並部署 GitHub Pages，
  快取以 commit 序號辨識，舊快取自動清除。

本地執行：

```bash
cd game
cargo test                 # core + content 單元測試
cargo run -p game-client   # 桌面版
bash web/build_wasm.sh     # 打包 WASM 試玩版到 web/dist
```

## 開發狀態

- ✅ Phase 0 骨架：三 crate 解耦、i18n、直橫雙介面、廣告抽象層
- ✅ Phase 1 第一章垂直切片：米魯村探索、割草採集、開店經營、公會任務、
  對話與溫泉事件、存檔
- ✅ 戰鬥：橫向塔防 × 6×5 七色轉珠、釋放模式切換、死盤重洗
- ✅ 迷宮練等、137 種技能與進化鏈、15 棵技能樹與分支戰鬥效果、技能樹面板 UI
- ✅ WASM 試玩版上線（GitHub Pages），全選單化操作，網頁版存檔
- 🔜 Phase 2：魔物線（吞噬進化、命名部下）與神明線（信仰、平衡、代理人）
- 🔜 Phase 3：生產鏈擴城市、季節天氣、NPC 日程、後續章節、音效音樂

## 素材與授權致謝

- 遊戲內 3D 模型（`models/`，398 個 GLB：含角色圖鑑 240 隻精簡 3 動畫角色 `catalog_a01..f04/`、立繪角色、建築、怪物、地牢、道具）以
  Headless Blender 腳本自產（`scripts/`，`.blend` 範例在 `blend/`），
  骨架與畫風參考 [KayKit](https://github.com/KayKit-Game-Assets)（CC0）。
- 外部素材包（KayKit、Quaternius、Kenney 等）僅作參考與備援，
  使用時逐包確認授權，優先 CC0、CC-BY 附致謝，不使用 NC／SA／GPL 素材。
- 字型：Noto Sans TC（OFL）。
- 劇情與技能設計借用異世界轉生類型套路，世界、角色、技能名與劇情皆為原創。

### 資料夾一覽

```text
├── game/        # 遊戲程式（Rust workspace：core / content / client + web 打包）
├── models/      # 自產 GLB 模型（catalog_a01..f04 / characters / characters_art / buildings_art / monsters / dungeon / props）
├── blend/       # Blender 範例檔（貼圖內嵌，Blender 4.0+ 直接開啟）
├── scripts/     # Headless Blender 建模與驗證腳本
├── portraits/   # 厚塗對話立繪
├── previews/    # 展示圖（含 23/24 全 54 位人物縮圖總覽與 catalog A01–F04 共 24 張縮圖表）
├── icons/ sprites/ textures/
└── .github/workflows/pages.yml   # 試玩版自動部署
```
