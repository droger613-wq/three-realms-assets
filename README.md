# 《轉生戰記：三界天秤》試作＆第二波資產包（46 個 GLB ＋ 10 個 `.blend` ＋ 16 支可攜式腳本）

本資產包依據 `KayKit-Character-Pack-Adventures-1.0`（CC0，免費商用）為 3D 骨架與畫風參考，並對齊《轉生戰記：三界天秤》遊戲企劃打造。

## 預覽圖範例（Wave 1 & Wave 2）

### Wave 2 多種族骨架角色（Pack D）
![Wave 2 Pack D — Multi-Race Rigged Characters](previews/08_races_lineup_25d.png)

### Wave 2 纖細女性骨架角色（Pack E）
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
├── blend/                            # 可直接用 Blender 4.0+ 開啟的壓縮 .blend 範例檔（貼圖全部內嵌、0 遺失）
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
├── scripts/                          # 16 支可攜式 Blender Python（bpy）＆ 圖示生成腳本（零寫死路徑）
│   ├── render_utils.py               # 共用算圖器（Cycles CPU）、2.5D 正交相機、Blender 4.0 BSDF 工具
│   ├── char_kitbash_utils.py         # 共用 KayKit 骨架改模工具（5 種體型預設、貼圖改色、角色排版）
│   ├── make_palette.py               # 512×512 共用調色盤貼圖與 UV 對照表生成
│   ├── inspect_kaykit.py             # 檢查 KayKit GLB 網格、骨架與動作名稱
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
│   └── verify_all_glbs.py            # 自動重新匯入驗證所有 46 個 .glb 模型
├── models/                           # 46 個 Bevy 可直接載入的自包含 .glb 模型
│   ├── characters/                   # 10 隻骨架角色（每隻皆完整保留 76 種 KayKit 動畫）
│   ├── monsters/                     # slime_water.glb、slime_black_crystal.glb
│   ├── buildings/                    # cottage_house、smithy_workshop、general_shop_house、old_shrine_torii、watermill_house、market_stall
│   ├── weapons/                      # bow_hunter、bow_mana_evolved、spear_guard、warhammer_forge、staff_nature_heal、sword_black_crystal、shield_oak_crest、axe_woodcutter
│   ├── products/                     # potion_heal、potion_mana、bread_loaf_basket、hot_stew_pot、cheese_wheel、timber_bundle、ore_ingot_stack、herb_bundle、crop_pumpkin_crate、dragon_egg_nest
│   └── props/                        # 溫泉池、檜木浴桶、燈籠、水晶節點、rune_orbs/*.glb
├── icons/
│   ├── rune_3d_256/ | rune_3d_128/ | rune_3d_64/   # 3D 立體雕刻轉珠透明 PNG
│   └── svg/ | png_128/ | png_64/                   # 2D 向量轉珠、發射模式、資源圖示
├── sprites/                          # 2.5D 透明 RGBA 動作精靈條
├── portraits/                        # 厚塗手繪對話立繪（巴魯、歐式金髮濃鬍人類夥伴）
├── textures/                         # 共用調色盤貼圖與各角色獨立改色貼圖（textures/chars/）
└── previews/                         # 所有 2.5D 展示圖與對比表（01–09）
```

## 快速上手（Blender 4.0+）

### 方式一：直接打開 `.blend` 範例檔檢視或手調
所有 `.blend` 檔皆已內嵌貼圖並壓縮存檔，用 **Blender 4.0 以上版本**雙擊即可開啟，不會出現粉紅色遺失貼圖。

### 方式二：用指令列重新執行任何腳本
本套件所有腳本皆採相對路徑（`BASE_DIR = Path(__file__).resolve().parent.parent`），支援 Windows / macOS / Linux：

```bash
# 不需外部 KayKit 參考檔，解壓後即可直接跑：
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
blender -b --python scripts/build_hotspring_set.py
```

## 授權與引擎注意事項

- **KayKit 參考骨架與原始模型**：[CC0 1.0 Universal](https://creativecommons.org/publicdomain/zero/1.0/)（個人與商用皆免費，不強制署名，但建議於 `CREDITS.md` 感謝 Kay Lousberg）。
- **Bevy 整合**：所有 `.glb` 皆已啟用 `export_yup=True` 並內嵌貼圖／PBR 材質，角色骨架未套用破壞性 `Apply Scale`，**10 隻角色全數完整保留 76 種動畫**；**武器握柄原點對齊 `(0,0,0)`** 可直接掛載於 `handslot.r`/`handslot.l`。
- **Cycles 算圖**：腳本已預設 `use_denoising = False` 以相容未含 OpenImageDenoise 的環境。
