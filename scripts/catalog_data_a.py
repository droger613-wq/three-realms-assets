"""Catalog 240 — Category A (A02, A03, A04 — 30 lite characters; A01 already built)."""

def _c(id_, label, base, preset, scale, skin, hair, prim, sec, acc, boot, ha=(), ba=(), r="none", l="none", cape=False, glow=None):
    d = dict(id=id_, label=label, base=base, preset=preset, scale=scale,
             skin=skin, hair=hair, primary=prim, secondary=sec, accent=acc, boot=boot,
             head_acc=ha, body_acc=ba, r_hand=r, l_hand=l, keep_cape=cape)
    if glow is not None:
        d["glow_rgb"] = glow
    return d


SHEETS = [
    ("a02", "Catalog A02 — Villager Occupations 2 (#01–#10)",
     "models/catalog_a02/ | Blacksmith, Carpenter, Tailor, Leather, Potter, Apoth, Merchant, Inn, Maid, Mail", [
        _c("a02_01_blacksmith", "#01 Blacksmith", "Barbarian.glb", "stout_dwarf", (1.12, 1.12, 0.90), (236, 184, 148), (168, 72, 34), (96, 58, 34), (118, 74, 42), (168, 174, 186), (68, 46, 32), ha=("beard_v",), ba=("apron",), r="hammer"),
        _c("a02_02_carpenter", "#02 Carpenter", "Barbarian.glb", "broad_male", (1.02, 1.02, 0.98), (240, 194, 158), (132, 78, 40), (72, 108, 142), (186, 128, 66), (232, 186, 68), (88, 56, 34), ha=("bandana",), ba=("apron",), r="axe"),
        _c("a02_03_tailor", "#03 Tailor", "Mage.glb", "slim_female", (0.93, 0.93, 0.95), (248, 218, 192), (146, 78, 118), (168, 72, 106), (248, 238, 224), (242, 196, 72), (96, 56, 48), ha=("bun", "glasses"), ba=("apron", "sash"), l="basket"),
        _c("a02_04_leatherworker", "#04 Leatherwork", "Rogue.glb", "broad_male", (1.02, 1.02, 0.96), (236, 188, 154), (92, 58, 38), (124, 76, 42), (168, 122, 78), (224, 178, 66), (78, 48, 30), ha=("beard_short",), ba=("apron",), r="dagger"),
        _c("a02_05_potter", "#05 Potter", "Barbarian.glb", "stout_dwarf", (1.06, 1.06, 0.92), (234, 186, 150), (112, 76, 48), (176, 104, 62), (224, 196, 156), (192, 122, 68), (86, 56, 36), ha=("bandana",), ba=("apron", "pot_side"), r="spatula"),
        _c("a02_06_apothecary", "#06 Apothecary", "Mage.glb", "slim_female", (0.93, 0.93, 0.96), (246, 218, 194), (62, 118, 92), (48, 114, 96), (242, 236, 220), (88, 232, 146), (82, 56, 40), ha=("braids", "glasses"), ba=("apron",), r="potion", l="basket", glow=(88, 238, 146)),
        _c("a02_07_merchant", "#07 Merchant", "Mage.glb", "broad_male", (1.04, 1.04, 0.98), (240, 198, 166), (124, 82, 46), (146, 48, 52), (244, 228, 192), (242, 194, 64), (78, 52, 34), ha=("beard_short", "turban"), ba=("sash", "coin_bag"), l="abacus"),
        _c("a02_08_innkeeper", "#08 Innkeeper", "Barbarian.glb", "stout_dwarf", (1.10, 1.10, 0.94), (242, 196, 164), (146, 92, 48), (112, 72, 44), (246, 238, 222), (236, 186, 68), (82, 52, 32), ha=("beard_short",), ba=("apron", "scarf"), r="lantern", glow=(255, 206, 92)),
        _c("a02_09_tavern_maid", "#09 Tavern Maid", "Rogue.glb", "slim_female", (0.92, 0.92, 0.94), (250, 222, 198), (222, 162, 72), (178, 62, 56), (250, 246, 238), (238, 192, 72), (88, 56, 38), ha=("braids", "ribbon_bow"), ba=("apron",), l="bread"),
        _c("a02_10_postman", "#10 Postman", "Rogue.glb", "broad_male", (0.96, 0.96, 0.98), (242, 202, 172), (96, 66, 44), (48, 96, 164), (242, 234, 212), (238, 192, 62), (72, 48, 32), ha=("beanie",), ba=("backpack", "scarf"), r="scroll", l="sack"),
    ]),
    ("a03", "Catalog A03 — Villager Life & Families (#01–#10)",
     "models/catalog_a03/ | Elder, Granny, Grandpa, Kid, Teen, Mom, Dad, Pregnant, Twins, Orphan", [
        _c("a03_01_chief", "#01 Chief", "Mage.glb", "stout_dwarf", (1.06, 1.06, 0.94), (238, 198, 168), (238, 236, 230), (52, 92, 118), (242, 232, 212), (238, 190, 68), (78, 52, 34), ha=("beard_v",), ba=("beads",), r="crook", cape=True),
        _c("a03_02_granny", "#02 Granny", "Mage.glb", "slim_female", (0.94, 0.94, 0.86), (244, 210, 186), (226, 224, 220), (146, 98, 128), (246, 240, 228), (224, 186, 112), (88, 62, 48), ha=("bun", "glasses"), ba=("apron", "scarf"), l="basket"),
        _c("a03_03_grandpa", "#03 Grandpa", "Barbarian.glb", "stout_dwarf", (1.00, 1.00, 0.88), (238, 198, 170), (228, 226, 222), (108, 92, 74), (238, 230, 214), (206, 164, 92), (78, 54, 38), ha=("beard_v", "glasses"), ba=("scarf",), r="crook"),
        _c("a03_04_child", "#04 Child", "Rogue.glb", "goblin", (0.76, 0.76, 0.74), (248, 216, 188), (168, 102, 52), (226, 178, 68), (246, 240, 224), (88, 166, 96), (92, 58, 36), ha=("spiky",), ba=("scarf",), l="flower"),
        _c("a03_05_teen_boy", "#05 Teen Boy", "Rogue.glb", "tall_elf", (0.92, 0.92, 0.92), (244, 208, 180), (112, 74, 46), (68, 124, 164), (242, 236, 222), (234, 186, 66), (82, 54, 34), ha=("spiky",), ba=("scarf",), r="scroll"),
        _c("a03_06_teen_girl", "#06 Teen Girl", "Rogue.glb", "slim_female", (0.90, 0.90, 0.92), (250, 222, 198), (196, 118, 64), (234, 128, 146), (250, 244, 234), (244, 198, 86), (92, 60, 42), ha=("long_hair", "ribbon_bow"), ba=("sash",), l="flower"),
        _c("a03_07_mother", "#07 Mother", "Mage.glb", "slim_female", (0.95, 0.95, 0.96), (248, 216, 192), (132, 82, 48), (186, 112, 84), (248, 242, 228), (238, 192, 74), (92, 58, 38), ha=("bun",), ba=("apron",), l="basket"),
        _c("a03_08_father", "#08 Father", "Barbarian.glb", "broad_male", (1.06, 1.06, 1.04), (240, 196, 164), (96, 64, 40), (76, 118, 84), (236, 228, 210), (186, 142, 68), (78, 52, 34), ha=("beard_short",), ba=("sash",), r="axe"),
        _c("a03_09_expectant", "#09 Expectant", "Mage.glb", "slim_female", (0.98, 0.98, 0.96), (250, 222, 198), (218, 162, 82), (238, 192, 168), (252, 246, 236), (112, 178, 116), (98, 68, 48), ha=("long_hair", "leaf_crown"), ba=("sash",), l="flower"),
        _c("a03_10_orphan", "#10 Orphan", "Rogue.glb", "goblin", (0.76, 0.76, 0.74), (244, 210, 184), (108, 92, 78), (134, 116, 94), (214, 198, 172), (186, 142, 82), (82, 60, 42), ha=("spiky",), ba=("backpack",), r="lantern", glow=(255, 206, 102)),
    ]),
    ("a04", "Catalog A04 — Beastfolk Villagers (#01–#10)",
     "models/catalog_a04/ | Cat, Dog, Bunny, Bear, Deer, Sheep, Fox, Wolf, Bird, Fish", [
        _c("a04_01_cat_vill", "#01 Cat Vill", "Rogue.glb", "slim_female", (0.93, 0.93, 0.94), (246, 214, 188), (232, 142, 66), (86, 134, 118), (246, 238, 222), (238, 188, 68), (88, 56, 36), ha=("ears_cat",), ba=("apron", "tail_cat"), l="basket"),
        _c("a04_02_dog_vill", "#02 Dog Vill", "Barbarian.glb", "broad_male", (1.02, 1.02, 0.98), (238, 198, 164), (168, 112, 58), (74, 118, 162), (244, 236, 218), (228, 176, 62), (82, 54, 34), ha=("ears_dog",), ba=("scarf", "tail_dog"), r="axe"),
        _c("a04_03_bunny_vill", "#03 Bunny Vill", "Mage.glb", "slim_female", (0.92, 0.92, 0.94), (250, 224, 204), (244, 236, 228), (234, 148, 168), (252, 248, 242), (118, 192, 118), (112, 76, 62), ha=("ears_bunny", "ribbon_bow"), ba=("apron", "tail_bunny"), l="flower"),
        _c("a04_04_bear_vill", "#04 Bear Vill", "Barbarian.glb", "stout_dwarf", (1.16, 1.16, 1.04), (164, 112, 68), (124, 82, 46), (118, 72, 42), (224, 196, 152), (234, 186, 66), (72, 46, 28), ha=("ears_bear",), ba=("apron",), r="hammer"),
        _c("a04_05_deer_vill", "#05 Deer Vill", "Mage.glb", "tall_elf", (0.96, 0.96, 1.02), (234, 198, 162), (156, 108, 62), (68, 128, 78), (244, 236, 214), (234, 188, 72), (86, 56, 34), ha=("ears_deer", "leaf_crown"), ba=("scarf",), r="crook"),
        _c("a04_06_sheep_vill", "#06 Sheep Vill", "Mage.glb", "stout_dwarf", (1.02, 1.02, 0.92), (244, 226, 202), (246, 242, 234), (72, 124, 142), (246, 240, 228), (238, 192, 74), (88, 60, 40), ha=("horns_ram",), ba=("beads",), r="scroll"),
        _c("a04_07_fox_vill", "#07 Fox Vill", "Mage.glb", "slim_female", (0.94, 0.94, 0.94), (238, 134, 48), (238, 134, 48), (42, 132, 118), (246, 236, 214), (242, 194, 68), (92, 56, 34), ha=("ears_fox", "glasses"), ba=("sash", "tail_fox"), l="abacus"),
        _c("a04_08_wolf_vill", "#08 Wolf Vill", "Rogue.glb", "broad_male", (1.04, 1.04, 1.02), (168, 166, 170), (112, 112, 120), (62, 112, 68), (228, 224, 216), (206, 162, 68), (74, 50, 34), ha=("ears_wolf",), ba=("fur_collar", "tail_wolf"), r="spear"),
        _c("a04_09_bird_vill", "#09 Bird Vill", "Rogue.glb", "slim_female", (0.94, 0.94, 0.96), (242, 226, 202), (76, 148, 198), (58, 126, 172), (246, 240, 226), (242, 198, 68), (118, 82, 42), ha=("beak", "feathers"), ba=("wings_bird", "scarf"), r="scroll"),
        _c("a04_10_fish_vill", "#10 Fish Vill", "Rogue.glb", "slim_female", (0.94, 0.94, 0.94), (112, 192, 212), (56, 128, 168), (48, 148, 164), (234, 244, 248), (248, 182, 68), (42, 86, 112), ha=("feathers",), ba=("tail_fish", "sash"), l="basket"),
    ]),
]
