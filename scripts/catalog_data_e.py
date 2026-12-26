"""Catalog 240 — Category E (E01–E04 — 40 lite characters: Felines, Canines, Mammals, Beastfolk Jobs)."""

def _c(id_, label, base, preset, scale, skin, hair, prim, sec, acc, boot, ha=(), ba=(), r="none", l="none", cape=False, glow=None):
    d = dict(id=id_, label=label, base=base, preset=preset, scale=scale,
             skin=skin, hair=hair, primary=prim, secondary=sec, accent=acc, boot=boot,
             head_acc=ha, body_acc=ba, r_hand=r, l_hand=l, keep_cape=cape)
    if glow is not None:
        d["glow_rgb"] = glow
    return d


SHEETS = [
    ("e01", "Catalog E01 — Feline Clan (#01–#10)",
     "models/catalog_e01/ | Tiger, Lion, Leopard, Panther, Cheetah, Ginger, Lynx, SnowLeop, Ocelot, WhiteTiger", [
        _c("e01_01_tiger", "#01 Tiger", "Barbarian.glb", "broad_male", (1.14, 1.14, 1.06), (236, 146, 52), (236, 146, 52), (168, 56, 42), (244, 234, 208), (242, 196, 68), (68, 44, 30), ha=("ears_cat",), ba=("tail_cat", "fur_collar"), r="axe"),
        _c("e01_02_lion", "#02 Lion", "Knight.glb", "broad_male", (1.16, 1.16, 1.08), (232, 182, 92), (186, 114, 38), (156, 118, 42), (244, 236, 214), (246, 202, 72), (76, 52, 32), ha=("ears_cat", "beard_v"), ba=("fur_collar", "tail_cat"), r="sword", cape=True),
        _c("e01_03_leopard", "#03 Leopard", "Rogue.glb", "slim_female", (0.96, 0.96, 1.00), (232, 188, 102), (192, 142, 56), (92, 68, 44), (244, 228, 184), (238, 192, 68), (68, 48, 34), ha=("ears_cat",), ba=("tail_cat", "sash"), r="spear"),
        _c("e01_04_panther", "#04 Panther", "Rogue_Hooded.glb", "slim_female", (0.95, 0.95, 1.00), (48, 46, 56), (34, 32, 42), (42, 42, 54), (92, 68, 118), (242, 196, 68), (28, 28, 34), ha=("ears_cat", "eye_glow"), ba=("tail_cat", "scarf"), r="dagger", l="dagger", glow=(248, 208, 72)),
        _c("e01_05_cheetah", "#05 Cheetah", "Rogue.glb", "tall_elf", (0.94, 0.94, 1.02), (238, 196, 112), (206, 158, 68), (62, 128, 112), (246, 234, 196), (238, 192, 68), (74, 52, 34), ha=("ears_cat", "bandana"), ba=("tail_cat", "scarf"), l="bow"),
        _c("e01_06_ginger_cat", "#06 Ginger Cat", "Rogue.glb", "slim_female", (0.92, 0.92, 0.94), (242, 158, 72), (242, 158, 72), (68, 134, 168), (250, 244, 232), (244, 198, 72), (88, 56, 36), ha=("ears_cat", "ribbon_bow"), ba=("tail_cat", "apron"), l="basket"),
        _c("e01_07_lynx", "#07 Lynx", "Rogue.glb", "broad_male", (1.02, 1.02, 1.00), (196, 168, 138), (156, 126, 98), (72, 108, 78), (234, 224, 204), (224, 178, 66), (74, 54, 38), ha=("ears_cat", "beard_short"), ba=("fur_collar", "tail_cat"), l="bow"),
        _c("e01_08_snow_leop", "#08 Snow Leop", "Mage.glb", "slim_female", (0.95, 0.95, 0.98), (236, 238, 242), (212, 218, 226), (72, 128, 168), (248, 250, 252), (112, 218, 248), (82, 92, 108), ha=("ears_cat",), ba=("fur_collar", "tail_cat"), r="staff_water", glow=(116, 224, 255)),
        _c("e01_09_ocelot", "#09 Ocelot", "Rogue.glb", "slim_female", (0.93, 0.93, 0.95), (226, 178, 108), (178, 122, 58), (118, 72, 42), (242, 224, 186), (236, 186, 66), (72, 48, 32), ha=("ears_cat", "feathers"), ba=("tail_cat", "sash"), r="dagger"),
        _c("e01_10_white_tiger", "#10 Wht Tiger", "Knight.glb", "broad_male", (1.16, 1.16, 1.08), (246, 244, 242), (232, 234, 238), (52, 86, 138), (250, 248, 246), (112, 214, 248), (68, 74, 88), ha=("ears_cat",), ba=("fur_collar", "tail_cat"), r="sword", l="shield_cross", cape=True),
    ]),
    ("e02", "Catalog E02 — Canine Clan (#01–#10)",
     "models/catalog_e02/ | Wolf, RedFox, Shiba, Husky, Corgi, Golden, Collie, Dalmatian, Dachs, WhiteFox", [
        _c("e02_01_wolf", "#01 Wolf", "Knight.glb", "broad_male", (1.08, 1.08, 1.04), (156, 162, 172), (108, 112, 122), (56, 82, 118), (228, 230, 236), (218, 176, 68), (62, 48, 38), ha=("ears_wolf",), ba=("fur_collar", "tail_wolf"), r="sword"),
        _c("e02_02_red_fox", "#02 Red Fox", "Mage.glb", "slim_female", (0.94, 0.94, 0.96), (236, 122, 44), (236, 122, 44), (178, 52, 52), (248, 240, 224), (244, 198, 68), (78, 46, 32), ha=("ears_fox",), ba=("tail_fox", "scarf"), r="lantern", glow=(255, 196, 82)),
        _c("e02_03_shiba", "#03 Shiba", "Rogue.glb", "stout_dwarf", (1.00, 1.00, 0.94), (232, 168, 86), (224, 154, 72), (168, 62, 48), (248, 238, 218), (242, 196, 68), (82, 54, 34), ha=("ears_dog",), ba=("scarf", "tail_dog"), r="sword"),
        _c("e02_04_husky", "#04 Husky", "Barbarian.glb", "broad_male", (1.06, 1.06, 1.02), (146, 156, 172), (72, 78, 92), (52, 108, 152), (246, 248, 250), (112, 218, 248), (58, 62, 72), ha=("ears_wolf",), ba=("fur_collar", "tail_wolf"), r="axe"),
        _c("e02_05_corgi", "#05 Corgi", "Rogue.glb", "goblin", (0.90, 0.90, 0.78), (236, 168, 82), (228, 152, 68), (62, 128, 168), (250, 244, 234), (244, 198, 68), (92, 62, 42), ha=("ears_dog",), ba=("tail_bunny", "scarf"), l="bread"),
        _c("e02_06_golden", "#06 Golden", "Knight.glb", "broad_male", (1.04, 1.04, 1.02), (238, 194, 108), (228, 178, 86), (62, 118, 86), (248, 240, 216), (244, 196, 68), (88, 62, 38), ha=("ears_dog",), ba=("tail_dog", "scarf"), r="sword", l="shield_round"),
        _c("e02_07_collie", "#07 Collie", "Rogue.glb", "slim_female", (0.95, 0.95, 0.98), (48, 46, 52), (244, 242, 238), (58, 124, 112), (248, 246, 242), (238, 192, 68), (52, 48, 44), ha=("ears_dog",), ba=("tail_dog", "scarf"), r="crook"),
        _c("e02_08_dalmatian", "#08 Dalmatian", "Rogue.glb", "broad_male", (1.00, 1.00, 1.00), (248, 246, 242), (38, 36, 40), (186, 52, 48), (248, 246, 242), (242, 196, 68), (48, 44, 42), ha=("ears_dog", "helm_visor"), ba=("tail_dog",), r="axe"),
        _c("e02_09_dachshund", "#09 Dachshund", "Rogue.glb", "goblin", (0.92, 0.92, 0.78), (138, 84, 46), (102, 58, 32), (168, 118, 52), (238, 218, 178), (228, 182, 66), (68, 44, 28), ha=("ears_dog", "glasses"), ba=("tail_dog", "apron"), r="scroll"),
        _c("e02_10_white_fox", "#10 White Fox", "Mage.glb", "slim_female", (0.95, 0.95, 1.00), (250, 246, 242), (250, 246, 242), (188, 52, 62), (252, 248, 244), (246, 202, 72), (112, 48, 52), ha=("ears_fox", "tiara"), ba=("tail_fox", "sash"), r="staff_heal", glow=(255, 214, 146)),
    ]),
    ("e03", "Catalog E03 — Woodland Mammals (#01–#10)",
     "models/catalog_e03/ | Bear, Bunny, Deer, Horse, Cow, Sheep, Pig, Mouse, Bat, Hedgehog", [
        _c("e03_01_bear", "#01 Bear", "Barbarian.glb", "stout_dwarf", (1.20, 1.20, 1.06), (146, 98, 58), (108, 68, 38), (92, 62, 42), (224, 198, 154), (234, 186, 66), (62, 40, 26), ha=("ears_bear",), ba=("apron",), r="hammer"),
        _c("e03_02_bunny", "#02 Bunny", "Rogue.glb", "slim_female", (0.92, 0.92, 0.94), (250, 224, 204), (246, 242, 238), (234, 148, 174), (252, 248, 244), (244, 198, 78), (98, 68, 56), ha=("ears_bunny", "ribbon_bow"), ba=("tail_bunny", "apron"), l="flower"),
        _c("e03_03_deer", "#03 Deer", "Mage.glb", "tall_elf", (0.96, 0.96, 1.04), (226, 186, 146), (152, 104, 58), (62, 124, 78), (244, 236, 214), (238, 192, 72), (78, 52, 34), ha=("ears_deer", "leaf_crown"), ba=("scarf",), r="crook"),
        _c("e03_04_horse", "#04 Horse", "Knight.glb", "broad_male", (1.06, 1.06, 1.06), (168, 118, 72), (96, 62, 36), (52, 92, 142), (238, 232, 216), (242, 196, 68), (62, 42, 28), ha=("long_hair",), ba=("tail_wolf", "pauldron_iron"), r="spear"),
        _c("e03_05_cow", "#05 Cow", "Barbarian.glb", "stout_dwarf", (1.16, 1.16, 1.02), (246, 242, 236), (56, 48, 44), (72, 118, 162), (248, 244, 236), (242, 196, 68), (64, 48, 38), ha=("horns_bull",), ba=("apron",), l="basket"),
        _c("e03_06_sheep", "#06 Sheep", "Mage.glb", "stout_dwarf", (1.04, 1.04, 0.94), (246, 228, 206), (248, 244, 238), (112, 148, 178), (248, 244, 236), (242, 196, 74), (86, 58, 42), ha=("horns_ram",), ba=("fur_collar",), r="scroll"),
        _c("e03_07_pig", "#07 Pig", "Barbarian.glb", "stout_dwarf", (1.12, 1.12, 0.94), (248, 188, 184), (232, 146, 142), (168, 92, 62), (248, 238, 224), (238, 192, 68), (92, 58, 44), ha=("ears_bear", "chef_hat"), ba=("apron",), r="spatula"),
        _c("e03_08_mouse", "#08 Mouse", "Rogue.glb", "goblin", (0.80, 0.80, 0.78), (186, 186, 192), (156, 156, 164), (168, 128, 62), (236, 224, 196), (238, 192, 68), (74, 58, 46), ha=("ears_bear",), ba=("tail_cat", "coin_bag"), r="dagger"),
        _c("e03_09_bat", "#09 Bat", "Rogue.glb", "goblin", (0.86, 0.86, 0.86), (86, 68, 102), (56, 42, 68), (62, 48, 82), (146, 98, 158), (244, 196, 72), (42, 32, 52), ha=("ears_cat", "eye_glow"), ba=("wings_bat",), glow=(255, 196, 72)),
        _c("e03_10_hedgehog", "#10 Hedgehog", "Barbarian.glb", "goblin", (0.90, 0.90, 0.82), (226, 194, 158), (118, 82, 52), (96, 128, 74), (238, 224, 196), (228, 182, 66), (72, 52, 36), ha=("spiky", "ears_bear"), ba=("backpack",), r="lantern", glow=(255, 206, 96)),
    ]),
    ("e04", "Catalog E04 — Beastfolk Occupations (#01–#10)",
     "models/catalog_e04/ | FoxMerch, BearSmith, CowFarm, CatMage, WolfKnt, PigChef, BunnyDoc, DeerBard, MouseThief, TigerMonk", [
        _c("e04_01_fox_merch", "#01 Fox Merch", "Mage.glb", "slim_female", (0.94, 0.94, 0.96), (238, 134, 48), (238, 134, 48), (146, 48, 52), (248, 236, 212), (244, 196, 68), (82, 48, 32), ha=("ears_fox", "glasses"), ba=("tail_fox", "coin_bag"), l="abacus"),
        _c("e04_02_bear_smith", "#02 Bear Smith", "Barbarian.glb", "stout_dwarf", (1.20, 1.20, 1.04), (146, 98, 56), (108, 68, 38), (92, 58, 36), (124, 78, 44), (176, 182, 194), (62, 40, 26), ha=("ears_bear", "bandana"), ba=("apron",), r="hammer"),
        _c("e04_03_cow_farm", "#03 Cow Farm", "Barbarian.glb", "stout_dwarf", (1.16, 1.16, 1.00), (246, 242, 236), (56, 48, 44), (72, 128, 78), (238, 224, 196), (232, 186, 68), (74, 52, 34), ha=("horns_bull", "straw_hat"), ba=("apron",), r="pickaxe"),
        _c("e04_04_cat_mage", "#04 Cat Mage", "Mage.glb", "slim_female", (0.94, 0.94, 0.96), (244, 212, 184), (236, 152, 72), (76, 56, 138), (244, 236, 248), (244, 198, 72), (62, 44, 78), ha=("ears_cat", "witch_hat"), ba=("tail_cat",), r="staff_gem", glow=(198, 128, 255)),
        _c("e04_05_wolf_knt", "#05 Wolf Knt", "Knight.glb", "broad_male", (1.10, 1.10, 1.06), (162, 166, 174), (112, 118, 128), (156, 166, 184), (48, 86, 152), (242, 196, 68), (62, 52, 46), ha=("ears_wolf", "helm_plume"), ba=("tail_wolf", "pauldron_iron"), r="sword", l="shield_cross", cape=True),
        _c("e04_06_pig_chef", "#06 Pig Chef", "Barbarian.glb", "stout_dwarf", (1.14, 1.14, 0.96), (248, 188, 184), (232, 146, 142), (246, 244, 240), (192, 62, 52), (238, 192, 68), (88, 56, 42), ha=("ears_bear", "chef_hat"), ba=("apron", "pot_side"), r="spatula"),
        _c("e04_07_bunny_doc", "#07 Bunny Doc", "Mage.glb", "slim_female", (0.92, 0.92, 0.96), (250, 224, 204), (244, 238, 232), (246, 246, 244), (218, 62, 62), (108, 214, 148), (96, 72, 62), ha=("ears_bunny", "glasses"), ba=("tail_bunny", "cross_med"), l="med_box"),
        _c("e04_08_deer_bard", "#08 Deer Bard", "Rogue.glb", "tall_elf", (0.96, 0.96, 1.04), (228, 188, 148), (146, 98, 56), (146, 52, 88), (246, 236, 214), (242, 196, 68), (82, 52, 34), ha=("ears_deer", "feathers"), ba=("scarf",), r="lute", cape=True),
        _c("e04_09_mouse_thief", "#09 Mouse Thief", "Rogue_Hooded.glb", "goblin", (0.82, 0.82, 0.78), (186, 186, 192), (156, 156, 164), (58, 62, 72), (178, 142, 92), (238, 192, 68), (48, 42, 38), ha=("ears_bear", "bandana"), ba=("tail_cat", "coin_bag"), r="dagger"),
        _c("e04_10_tiger_monk", "#10 Tiger Monk", "Barbarian.glb", "broad_male", (1.14, 1.14, 1.06), (236, 146, 52), (236, 146, 52), (218, 124, 42), (244, 224, 168), (242, 196, 68), (74, 48, 32), ha=("ears_cat",), ba=("tail_cat", "beads", "sash"), r="staff_earth"),
    ]),
]
