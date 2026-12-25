# 《轉生戰記：三界天秤》全套 3D 資產包（114 個 GLB ＋ 19 個 `.blend` ＋ 25 支可攜式腳本）

本資產包依據 `KayKit-Character-Pack-Adventures-1.0`（CC0，免費商用）為 3D 骨架與畫風參考，並對齊《轉生戰記：三界天秤》遊戲企劃、角色立繪與 Google Drive《立繪建築場景圖包》打造。

## 預覽圖範例（Wave 4 → Wave 1）

### Wave 4 依立繪高還原建築（#1–#16，`models/buildings_art/`）
![Wave 4 Set 1 — Art-Matched KayKit Buildings #1–#8](previews/17_art_buildings_set1_25d.png)
![Wave 4 Set 2 — Art-Matched KayKit Buildings #9–#16](previews/18_art_buildings_set2_25d.png)

### Wave 3 專屬角色（Pack F1 / F2 / F3 — 14 隻）
![Wave 3 Pack F1 — Village Heroes](previews/10_heroes_village_25d.png)
![Wave 3 Pack F2 — Three Realms Key Heroes](previews/11_heroes_three_realms_25d.png)
![Wave 3 Pack F3 — Frontier Heroes & Companions](previews/12_heroes_frontier_25d.png)

### Wave 3 灰色種族與巨型魔物（Pack G — 4 隻）
![Wave 3 Pack G — Grey Races](previews/13_grey_races_25d.png)

### Wave 3 招牌場景、經營設施與客製換裝部件（Pack H / I / J — 34 件）
![Wave 3 Pack H — 8 Signature World Scenes](previews/14_signature_scenes_25d.png)
![Wave 3 Pack I — 10 Management Facilities](previews/15_management_facilities_25d.png)
![Wave 3 Pack J — 16 Modular Custom Parts](previews/16_custom_parts_25d.png)

### Wave 2 多種族骨架角色與纖細女性角色（Pack D / E）
![Wave 2 Pack D — Multi-Race Rigged Characters](previews/08_races_lineup_25d.png)
![Wave 2 Pack E — 4 New Slim Female Rigged Characters](previews/09_females_lineup_25d.png)

### Wave 2 建築房屋、武器與商品素材（Pack A / B / C）
![Wave 2 Pack A — Buildings & Houses](previews/05_buildings_and_houses_25d.png)
![Wave 2 Pack B — Weapons](previews/06_weapons_pack_25d.png)
![Wave 2 Pack C — Products & Materials](previews/07_products_pack_25d.png)

### Wave 1 試作角色、溫泉場景、3D 立體轉珠與魔物
![Wave 1 3-Body-Type Comparison](previews/01_tiger_beastman_comparison_25d.png)
![Wave 1 Hot Spring Diorama](previews/03_hotspring_diorama_25d.png)
![Wave 1 3D Rune Orbs](previews/04b_rune_orbs_3d.png)
![Wave 1 Slimes and Crystals](previews/02_slimes_and_crystals_25d.png)

## 資料夾結構

```text
three_realms_assets/
├── blend/                            # 19 個 Blender 4.0+ 壓縮 .blend 範例包（貼圖全部內嵌、0 遺失）
│   ├── art_buildings_set1.blend      # Wave 4 #1–#8 依立繪高還原建築（公會、酒館、溫泉旅館、神社、獸人帳篷、鍛造、農場、礦場）
│   ├── art_buildings_set2.blend      # Wave 4 #9–#16 依立繪高還原建築（藥鋪、漁場、磨坊水車、熔爐、裁縫、餐廳、倉庫市場、竹林）
│   ├── heroes_village_lineup.blend   # 菲歐、村長、諾亞、小雪（Wave 3 F1）
│   ├── heroes_three_realms_lineup.blend # 女神賽菲亞、勇者萊恩、聖女艾莉西亞、老魔王格魯姆（Wave 3 F2）
│   ├── heroes_frontier_lineup.blend  # 無名者、幼龍、絲絲蜘蛛娘、希爾、古魯、米菈（Wave 3 F3）
│   ├── grey_races_pack.blend         # 黑精靈、Orc 獸人、巨型蜘蛛、成年龍（Wave 3 G）
│   ├── signature_scenes.blend        # 8 個招牌世界場景（Wave 3 H）
│   ├── management_facilities.blend   # 10 座經營設施，含旋轉磨坊風車動畫（Wave 3 I）
│   ├── custom_parts_pack.blend       # 16 件客製換裝部件（Wave 3 J）
│   ├── baru_tiger_beastman.blend     # 巴魯（大隻寬肩版虎人，含骨架與 76 種動作）
│   ├── female_lika_slim.blend        # 莉卡（纖細體型女性角色，含骨架與 76 種動作）
│   ├── races_lineup.blend            # 多種族 5 隻並排檢視（KayKit 標準 / 人類壯漢 / 矮人 / 精靈 / 哥布林）
│   ├── females_lineup.blend          # 女性角色 5 隻＋巴魯比例對比檢視
│   ├── village_buildings.blend       # 6 棟村莊建築與房屋組合場景
│   ├── weapons_pack.blend            # 8 件低多邊形武器展示架
│   ├── products_pack.blend           # 10 項商店產品、料理與採集素材
│   ├── slimes_and_crystals.blend     # 水史萊姆、黑色結晶史萊姆、黑色結晶／魔力水晶節點
│   ├── hotspring_diorama.blend       # 完整 2.5D 療癒溫泉立體場景（含 3 種體型並排）
│   └── rune_orbs_3d.blend            # 5 顆立體雕刻 3D 轉珠符能（含寶石棚燈光）
├── scripts/                          # 25 支可攜式 Blender Python（bpy）＆ 圖示生成腳本（零寫死路徑）
│   ├── build_art_buildings_set1.py   # Wave 4：依立繪建築1–8 高還原生成腳本
│   ├── build_art_buildings_set2.py   # Wave 4：依立繪建築9–16 高還原生成腳本（含旋轉水車磨坊）
│   ├── render_utils.py               # 共用算圖器（Cycles CPU）、2.5D 正交相機、Blender 4.0 BSDF 工具
│   ├── char_kitbash_utils.py         # 共用 KayKit 骨架改模工具（5 種體型預設、貼圖改色、角色排版）
│   ├── make_palette.py               # 512×512 共用調色盤貼圖與 UV 對照表生成
│   ├── inspect_kaykit.py             # 檢查 KayKit GLB 網格、骨架與動作名稱
│   ├── build_heroes_village_pack.py      # Wave 3 F1：菲歐、村長、諾亞、小雪
│   ├── build_heroes_three_realms_pack.py # Wave 3 F2：賽菲亞、萊恩、艾莉西亞、格魯姆
│   ├── build_heroes_frontier_pack.py     # Wave 3 F3：無名者、幼龍、絲絲、希爾、古魯、米菈
│   ├── build_grey_races_pack.py          # Wave 3 G：黑精靈、Orc、巨型蜘蛛、成年龍
│   ├── build_signature_scenes_pack.py    # Wave 3 H：8 個招牌場景
│   ├── build_facilities_pack.py          # Wave 3 I：10 座經營設施（含旋轉風車磨坊）
│   ├── build_custom_parts_pack.py        # Wave 3 J：16 件客製換裝部件
│   ├── build_tiger_beastman.py       # 建置大隻寬肩版巴魯 .glb / .blend / 3 體型對比圖 / 透明動作條
│   ├── build_female_slim.py          # 建置纖細版女性角色莉卡 .glb / .blend
│   ├── build_races_pack.py           # 建置 4 隻多種族角色（人類鐵匠 / 矮人 / 精靈法師 / 哥布林薩滿）
│   ├── build_females_pack.py         # 建置 4 隻纖細女性角色（精靈弓手 / 治癒法師 / 女聖騎士 / 貓獸娘）
│   ├── build_buildings_and_houses.py # 建置 6 棟村莊建築房屋（含旋轉水車動畫）
│   ├── build_weapons_pack.py         # 建置 8 件武器（握柄原點對齊方便 Bevy 掛載手骨）
│   ├── build_products_pack.py        # 建置 10 項商店產品、料理與採集素材（含龍蛋巢）
│   ├── build_slime_and_crystals.py   # 建置史萊姆與水晶節點
│   ├── build_hotspring_set.py        # 建置溫泉物件與 2.5D 立體場景
│   ├── build_rune_orbs_3d.py         # 建置 5 顆立體 3D 轉珠符能（GLB ＋ 256/128/64px PNG）
│   ├── build_rune_icons.py           # 建置 2D 向量 SVG 轉珠、ReleaseMode 與國家資源圖示
│   └── verify_all_glbs.py            # 自動重新匯入驗證所有 114 個 .glb 模型
├── models/                           # 114 個 Bevy 可直接載入的自包含 .glb 模型
│   ├── buildings_art/                # 16 棟依 Drive 立繪高還原建築（bld_01..bld_16，含水車旋轉動畫）
│   ├── characters/                   # 26 隻骨架角色（25 隻保留完整 76 種 KayKit 動畫＋幼龍 3 種動畫）
│   ├── monsters/                     # 水史萊姆、黑結晶史萊姆、巨型蜘蛛（Idle_Creep）、成年龍（Idle_Flap）
│   ├── scenes/                       # 8 個招牌場景（竹林、小麥田、獸人帳篷、圖騰、鍛造爐、公會、酒館、溫泉旅館）
│   ├── facilities/                   # 10 座經營設施（農場、礦場、藥草園、漁場、磨坊、熔爐、裁縫鋪、藥鋪、餐廳、倉庫）
│   ├── custom_parts/                 # 16 件模組化客製換裝部件（獸耳、尾巴、角、翅膀、鬍子、髮型）
│   ├── buildings/                    # 6 棟村莊建築房屋（含旋轉水車動畫）
│   ├── weapons/                      # 8 件低多邊形武器與工具
│   ├── products/                     # 10 項商店商品、料理與採集素材
│   └── props/                        # 溫泉池、檜木浴桶、燈籠、水晶節點、rune_orbs/*.glb
├── icons/
│   ├── rune_3d_256/ | rune_3d_128/ | rune_3d_64/   # 3D 立體雕刻轉珠透明 PNG
│   └── svg/ | png_128/ | png_64/                   # 2D 向量轉珠、發射模式、資源圖示
├── sprites/                          # 2.5D 透明 RGBA 動作精靈條
├── portraits/                        # 厚塗手繪對話立繪（巴魯、歐式金髮濃鬍人類夥伴）
├── textures/                         # 共用調色盤貼圖與各角色獨立改色貼圖（textures/chars/）
└── previews/                         # 所有 2.5D 展示圖與對比表（01–18）
```

## 快速上手（Blender 4.0+）

### 方式一：直接打開 `.blend` 範例檔檢視或手調
所有 `.blend` 檔皆已內嵌貼圖並壓縮存檔，用 **Blender 4.0 以上版本**雙擊即可開啟，不會出現粉紅色遺失貼圖。

### 方式二：用指令列重新執行任何腳本
本套件所有腳本皆採相對路徑（`BASE_DIR = Path(__file__).resolve().parent.parent`），支援 Windows / macOS / Linux：

```bash
# 不需外部 KayKit 參考檔，解壓後即可直接跑：
blender -b --python scripts/build_art_buildings_set1.py
blender -b --python scripts/build_art_buildings_set2.py
blender -b --python scripts/build_signature_scenes_pack.py
blender -b --python scripts/build_facilities_pack.py
blender -b --python scripts/build_custom_parts_pack.py
blender -b --python scripts/build_buildings_and_houses.py
blender -b --python scripts/build_weapons_pack.py
blender -b --python scripts/build_products_pack.py
blender -b --python scripts/build_rune_orbs_3d.py
blender -b --python scripts/build_slime_and_crystals.py
blender -b --python scripts/verify_all_glbs.py

# 若要重新跑 KayKit 骨架改模腳本，先 clone 免費 CC0 參考包：
git clone --depth=1 https://github.com/KayKit-Game-Assets/KayKit-Character-Pack-Adventures-1.0.git references/kaykit_adventures
blender -b --python scripts/build_female_slim.py
blender -b --python scripts/build_tiger_beastman.py
blender -b --python scripts/build_races_pack.py
blender -b --python scripts/build_females_pack.py
blender -b --python scripts/build_heroes_village_pack.py
blender -b --python scripts/build_heroes_three_realms_pack.py
blender -b --python scripts/build_heroes_frontier_pack.py
blender -b --python scripts/build_grey_races_pack.py
blender -b --python scripts/build_hotspring_set.py
```

## 授權與引擎注意事項

- **KayKit 參考骨架與原始模型**：[CC0 1.0 Universal](https://creativecommons.org/publicdomain/zero/1.0/)（個人與商用皆免費，不強制署名，但建議於 `CREDITS.md` 感謝 Kay Lousberg）。
- **Bevy 整合**：所有 `.glb` 皆已啟用 `export_yup=True` 並內嵌貼圖／PBR 材質，角色骨架未套用破壞性 `Apply Scale`，**25 隻人形／蜘蛛娘骨架角色皆完整保留 76 種動畫**（幼龍含 3 種專屬動畫、巨型蜘蛛與成年龍含專屬循環動畫）；**武器握柄與客製部件原點皆對齊 `(0,0,0)`** 可直接掛載骨骼。
- **Cycles 算圖**：腳本已預設 `use_denoising = False` 以相容未含 OpenImageDenoise 的環境。
