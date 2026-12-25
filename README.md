# 《轉生戰記：三界天秤》試作資產包（3D / 2.5D ＋ Blender 腳本 ＋ `.blend` 範例檔）

本資產包依據 `KayKit-Character-Pack-Adventures-1.0`（CC0，免費商用）為 3D 骨架與畫風參考，並對齊《轉生戰記：三界天秤》遊戲企劃打造。

## 資料夾結構

```text
three_realms_assets/
├── blend/                          # 可直接用 Blender 4.0+ 開啟的壓縮 .blend 範例檔（貼圖已全部內嵌打包）
│   ├── baru_tiger_beastman.blend   # 巴魯（大隻寬肩版虎人，含骨架與 76 種動作）
│   ├── female_lika_slim.blend      # 莉卡（纖細體型女性角色，含骨架與 76 種動作）
│   ├── slimes_and_crystals.blend   # 水史萊姆、黑色結晶史萊姆、黑色結晶／魔力水晶節點
│   ├── hotspring_diorama.blend     # 完整 2.5D 療癒溫泉立體場景（含 3 種體型並排）
│   └── rune_orbs_3d.blend          # 5 顆立體雕刻 3D 轉珠符能（含寶石棚燈光）
├── scripts/                        # 可攜式 Blender Python（bpy）＆ 圖示生成腳本（零寫死路徑）
│   ├── render_utils.py             # 共用算圖器（Cycles CPU）、2.5D 正交相機、Blender 4.0 BSDF 工具
│   ├── make_palette.py             # 512×512 共用調色盤貼圖與 UV 對照表生成
│   ├── inspect_kaykit.py           # 檢查 KayKit GLB 網格、骨架與動作名稱
│   ├── build_tiger_beastman.py     # 生成大隻寬肩版巴魯 .glb / .blend / 3 體型對比圖 / 透明動作條
│   ├── build_female_slim.py        # 生成纖細版女性角色莉卡 .glb / .blend
│   ├── build_slime_and_crystals.py # 生成史萊姆與水晶節點 .glb / .blend / 展示圖
│   ├── build_hotspring_set.py      # 生成溫泉物件 .glb 與 2.5D 立體場景 .blend / 展示圖
│   ├── build_rune_orbs_3d.py       # 生成 5 顆立體 3D 轉珠符能 .glb / .blend / 256·128·64px PNG
│   ├── build_rune_icons.py         # 生成 2D 向量 SVG 轉珠、ReleaseMode 與國家資源圖示
│   └── verify_all_glbs.py          # 自動重新匯入驗證所有 .glb 模型
├── models/                         # Bevy 可直接載入的自包含 .glb 模型
│   ├── characters/                 # tiger_beastman_baru.glb、female_lika_slim.glb
│   ├── monsters/                   # slime_water.glb、slime_black_crystal.glb
│   └── props/                      # hotspring_pool.glb、bath_bucket_towel.glb、wooden_lantern.glb、
│                                   # black_crystal_node.glb、mana_crystal_node.glb、rune_orbs/*.glb
├── icons/
│   ├── rune_3d_256/ | rune_3d_128/ | rune_3d_64/   # 3D 立體雕刻轉珠透明 PNG
│   └── svg/ | png_128/ | png_64/                   # 2D 向量轉珠、發射模式、資源圖示
├── sprites/                        # 2.5D 透明 RGBA 動作精靈條
├── portraits/                      # 厚塗手繪對話立繪（巴魯、歐式金髮濃鬍人類夥伴）
├── textures/                       # 共用調色盤貼圖與虎斑改色貼圖
└── previews/                       # 所有展示圖與比較表
```

## 快速上手（Blender 4.0+）

### 方式一：直接打開 `.blend` 範例檔檢視或手調
所有 `.blend` 檔皆已內嵌貼圖（`Pack Resources`）並壓縮存檔，用 **Blender 4.0 以上版本**雙擊即可開啟，不會出現粉紅色遺失貼圖。

### 方式二：用指令列重新執行任何腳本
本套件所有腳本皆採相對路徑（`BASE_DIR = Path(__file__).resolve().parent.parent`），支援 Windows / macOS / Linux：

```bash
# 重新生成 3D 立體轉珠（不需外部 KayKit 檔案）
blender -b --python scripts/build_rune_orbs_3d.py

# 重新生成史萊姆與水晶節點
blender -b --python scripts/build_slime_and_crystals.py

# 自動驗證 models/ 下所有 .glb
blender -b --python scripts/verify_all_glbs.py
```

若要重新執行依賴 **KayKit CC0** 的腳本（`inspect_kaykit.py`、`build_tiger_beastman.py`、`build_female_slim.py`、`build_hotspring_set.py`），請先取得 KayKit 免費參考包（不重複包進本 ZIP 以保持輕量）：

```bash
git clone --depth=1 https://github.com/KayKit-Game-Assets/KayKit-Character-Pack-Adventures-1.0.git references/kaykit_adventures
# 或將環境變數 KAYKIT_DIR 指向你本機的 KayKit 資料夾
```

## 授權與引擎注意事項

- **KayKit 參考骨架與原始模型**：[CC0 1.0 Universal](https://creativecommons.org/publicdomain/zero/1.0/)（個人與商用皆免費，不強制署名，但建議可於 `CREDITS.md` 感謝 Kay Lousberg）。
- **Bevy 整合**：所有 `.glb` 皆已啟用 `export_yup=True` 並內嵌貼圖／PBR 材質，角色骨架未套用破壞性 `Apply Scale`，76 種動畫可直接播放。
- **Cycles 算圖**：腳本已預設 `use_denoising = False` 以相容未含 OpenImageDenoise 的環境；若你本機 Blender 支援 OIDN，可視需求在 `scripts/render_utils.py` 開啟降噪。
