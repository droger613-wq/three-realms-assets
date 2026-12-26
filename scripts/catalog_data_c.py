"""Catalog 240 — Category C (C01–C04 — 40 lite characters: Humans, Fantasy Races, Beastfolk, Exotic)."""

def _c(id_, label, base, preset, scale, skin, hair, prim, sec, acc, boot, ha=(), ba=(), r="none", l="none", cape=False, glow=None):
    d = dict(id=id_, label=label, base=base, preset=preset, scale=scale,
             skin=skin, hair=hair, primary=prim, secondary=sec, accent=acc, boot=boot,
             head_acc=ha, body_acc=ba, r_hand=r, l_hand=l, keep_cape=cape)
    if glow is not None:
        d["glow_rgb"] = glow
    return d


SHEETS = [
    ("c01", "Catalog C01 — Human Archetypes (#01–#10)",
     "models/catalog_c01/ | NobleM, NobleF, Scholar, PeasantM, PeasantF, Artisan, FarmF, Knight, Maid, Guard", [
        _c("c01_01_noble_m", "#01 Noble M", "Mage.glb", "broad_male", (1.02, 1.02, 1.02), (246, 214, 188), (224, 182, 86), (128, 42, 68), (246, 236, 214), (244, 198, 68), (68, 44, 34), ha=("crown",), ba=("fur_collar", "sash"), r="sword", cape=True),
        _c("c01_02_noble_f", "#02 Noble F", "Mage.glb", "slim_female", (0.94, 0.94, 0.98), (252, 226, 204), (232, 186, 88), (156, 52, 92), (252, 244, 232), (246, 202, 72), (96, 52, 68), ha=("long_hair", "tiara"), ba=("sash",), l="flower", cape=True),
        _c("c01_03_scholar", "#03 Scholar", "Mage.glb", "broad_male", (0.98, 0.98, 1.00), (244, 210, 184), (92, 76, 66), (48, 82, 118), (242, 234, 214), (228, 182, 68), (72, 52, 38), ha=("glasses", "beanie"), ba=("scarf",), r="book", l="scroll"),
        _c("c01_04_peasant_m", "#04 Peasant M", "Barbarian.glb", "broad_male", (1.00, 1.00, 0.96), (238, 194, 160), (118, 82, 48), (138, 118, 84), (224, 212, 186), (176, 134, 72), (82, 56, 36), ha=("straw_hat",), ba=("sash",), r="pickaxe"),
        _c("c01_05_peasant_f", "#05 Peasant F", "Rogue.glb", "slim_female", (0.93, 0.93, 0.94), (246, 212, 186), (152, 98, 52), (176, 128, 72), (246, 238, 220), (218, 168, 74), (88, 58, 38), ha=("braids", "straw_hat"), ba=("apron",), l="basket"),
        _c("c01_06_artisan", "#06 Artisan", "Barbarian.glb", "stout_dwarf", (1.06, 1.06, 0.94), (240, 194, 160), (112, 68, 40), (88, 108, 124), (206, 174, 128), (228, 182, 66), (76, 50, 34), ha=("beard_short", "bandana"), ba=("apron",), r="hammer"),
        _c("c01_07_farm_wife", "#07 Farm Wife", "Mage.glb", "slim_female", (0.94, 0.94, 0.95), (246, 214, 188), (168, 104, 54), (92, 142, 86), (248, 242, 226), (232, 186, 68), (88, 58, 38), ha=("bun", "bandana"), ba=("apron",), l="bread"),
        _c("c01_08_paladin", "#08 Paladin", "Knight.glb", "broad_male", (1.06, 1.06, 1.04), (244, 210, 182), (234, 192, 96), (238, 236, 228), (52, 108, 178), (246, 202, 72), (124, 128, 138), ha=("helm_plume",), ba=("pauldron_iron", "cross_med"), r="sword", l="shield_cross", cape=True),
        _c("c01_09_maid", "#09 Maid", "Rogue.glb", "slim_female", (0.92, 0.92, 0.94), (250, 224, 202), (76, 54, 44), (42, 42, 52), (252, 250, 246), (236, 192, 72), (48, 38, 36), ha=("bun", "ribbon_bow"), ba=("apron",), r="broom"),
        _c("c01_10_guard", "#10 Guard", "Knight.glb", "broad_male", (1.04, 1.04, 1.00), (240, 200, 170), (92, 64, 42), (138, 146, 158), (146, 52, 48), (228, 182, 66), (68, 46, 32), ha=("helm_visor",), ba=("pauldron_iron",), r="spear", l="shield_round"),
    ]),
    ("c02", "Catalog C02 — Fantasy Races (#01–#10)",
     "models/catalog_c02/ | HighElf, WoodElf, DarkElf, Dwarf, Halfling, Gnome, HalfElf, Dryad, Fairy, Sylvan", [
        _c("c02_01_high_elf", "#01 High Elf", "Mage.glb", "tall_elf", (0.96, 0.96, 1.06), (252, 228, 208), (244, 228, 156), (244, 242, 232), (108, 178, 146), (246, 204, 72), (134, 108, 66), ha=("ears_elf", "tiara", "long_hair"), ba=("sash",), r="staff_gem", glow=(136, 246, 212)),
        _c("c02_02_wood_elf", "#02 Wood Elf", "Rogue.glb", "tall_elf", (0.94, 0.94, 1.04), (246, 216, 188), (124, 176, 86), (52, 118, 64), (224, 208, 168), (186, 142, 58), (82, 56, 34), ha=("ears_elf", "leaf_crown"), ba=("quiver",), l="bow"),
        _c("c02_03_dark_elf", "#03 Dark Elf", "Rogue_Hooded.glb", "slim_female", (0.94, 0.94, 1.02), (118, 108, 146), (238, 236, 248), (48, 42, 72), (138, 56, 146), (198, 92, 238), (38, 32, 48), ha=("ears_elf", "long_hair"), ba=("scarf",), r="dagger", l="dagger", cape=True, glow=(198, 92, 248)),
        _c("c02_04_dwarf", "#04 Dwarf", "Barbarian.glb", "stout_dwarf", (1.16, 1.16, 0.88), (238, 190, 154), (196, 86, 38), (118, 72, 42), (178, 184, 196), (242, 196, 68), (68, 44, 30), ha=("beard_v", "helm_visor"), ba=("pauldron_iron",), r="axe"),
        _c("c02_05_halfling", "#05 Halfling", "Rogue.glb", "goblin", (0.82, 0.82, 0.78), (246, 212, 184), (146, 88, 44), (92, 142, 68), (236, 224, 188), (224, 178, 66), (86, 56, 34), ha=("spiky",), ba=("backpack", "coin_bag"), r="dagger"),
        _c("c02_06_gnome", "#06 Gnome", "Mage.glb", "goblin", (0.80, 0.80, 0.76), (244, 206, 178), (232, 228, 222), (178, 56, 48), (234, 224, 198), (238, 192, 68), (82, 54, 34), ha=("beanie", "beard_v", "glasses"), ba=("apron",), r="lantern", glow=(255, 212, 92)),
        _c("c02_07_half_elf", "#07 Half Elf", "Rogue.glb", "tall_elf", (0.95, 0.95, 1.00), (248, 218, 192), (168, 108, 58), (62, 118, 146), (242, 234, 218), (238, 192, 68), (76, 50, 34), ha=("ears_elf", "long_hair"), ba=("scarf",), r="sword"),
        _c("c02_08_dryad", "#08 Dryad", "Mage.glb", "slim_female", (0.94, 0.94, 1.00), (168, 134, 92), (76, 152, 68), (84, 132, 62), (164, 204, 116), (244, 202, 82), (96, 68, 42), ha=("leaf_crown", "ears_deer"), ba=("sash",), r="staff_earth", glow=(168, 242, 112)),
        _c("c02_09_fairy", "#09 Fairy", "Mage.glb", "goblin", (0.78, 0.78, 0.80), (252, 228, 212), (246, 146, 188), (238, 138, 186), (252, 246, 248), (246, 224, 96), (178, 108, 142), ha=("ears_elf", "leaf_crown"), ba=("wings_angel",), r="staff_heal", l="flower", glow=(255, 196, 238)),
        _c("c02_10_sylvan", "#10 Sylvan", "Mage.glb", "tall_elf", (0.95, 0.95, 1.02), (218, 236, 206), (62, 146, 86), (48, 118, 74), (228, 242, 214), (242, 204, 86), (72, 92, 54), ha=("ears_elf", "leaf_crown", "long_hair"), ba=("wings_bird",), r="staff_wind", glow=(146, 248, 168)),
    ]),
    ("c03", "Catalog C03 — Beastfolk Warriors (#01–#10)",
     "models/catalog_c03/ | Tiger, Lion, Leopard, Bear, Wolf, Fox, Cat, Bunny, Deer, Sheep", [
        _c("c03_01_tiger", "#01 Tiger", "Barbarian.glb", "broad_male", (1.14, 1.14, 1.06), (234, 144, 54), (234, 144, 54), (168, 52, 42), (244, 232, 206), (242, 196, 68), (68, 44, 30), ha=("ears_cat",), ba=("tail_cat", "fur_collar"), r="axe"),
        _c("c03_02_lion", "#02 Lion", "Knight.glb", "broad_male", (1.16, 1.16, 1.08), (228, 178, 92), (176, 108, 38), (168, 128, 46), (244, 236, 214), (246, 202, 72), (76, 52, 32), ha=("ears_cat", "beard_v"), ba=("fur_collar", "tail_cat"), r="sword", l="shield_cross", cape=True),
        _c("c03_03_leopard", "#03 Leopard", "Rogue.glb", "slim_female", (0.96, 0.96, 1.00), (232, 186, 102), (186, 134, 54), (72, 54, 42), (242, 224, 178), (236, 192, 68), (62, 44, 32), ha=("ears_cat",), ba=("tail_cat", "sash"), r="spear"),
        _c("c03_04_bear", "#04 Bear", "Barbarian.glb", "stout_dwarf", (1.20, 1.20, 1.06), (138, 92, 54), (102, 66, 38), (88, 62, 42), (218, 192, 146), (228, 182, 66), (58, 38, 26), ha=("ears_bear",), ba=("pauldron_fur",), r="hammer"),
        _c("c03_05_wolf", "#05 Wolf", "Knight.glb", "broad_male", (1.08, 1.08, 1.04), (162, 166, 174), (112, 118, 128), (52, 76, 118), (226, 230, 236), (214, 176, 68), (62, 48, 38), ha=("ears_wolf",), ba=("fur_collar", "tail_wolf"), r="sword"),
        _c("c03_06_fox", "#06 Fox", "Mage.glb", "slim_female", (0.94, 0.94, 0.96), (238, 132, 48), (238, 132, 48), (188, 52, 58), (248, 240, 224), (244, 198, 72), (76, 46, 34), ha=("ears_fox",), ba=("tail_fox", "sash"), r="staff_fire", glow=(255, 138, 56)),
        _c("c03_07_cat", "#07 Cat", "Rogue.glb", "slim_female", (0.92, 0.92, 0.94), (242, 206, 172), (218, 148, 76), (62, 138, 126), (248, 240, 222), (242, 196, 68), (78, 52, 34), ha=("ears_cat", "ribbon_bow"), ba=("tail_cat", "scarf"), r="dagger"),
        _c("c03_08_bunny", "#08 Bunny", "Rogue.glb", "slim_female", (0.92, 0.92, 0.96), (250, 224, 204), (242, 236, 232), (234, 132, 162), (252, 248, 244), (244, 198, 78), (96, 66, 56), ha=("ears_bunny", "ribbon_bow"), ba=("tail_bunny", "scarf"), l="bow"),
        _c("c03_09_deer", "#09 Deer", "Mage.glb", "tall_elf", (0.96, 0.96, 1.04), (228, 188, 148), (146, 98, 56), (62, 124, 78), (244, 236, 214), (238, 192, 72), (78, 52, 34), ha=("ears_deer", "leaf_crown"), ba=("scarf",), r="staff_heal", glow=(146, 244, 146)),
        _c("c03_10_sheep", "#10 Sheep", "Mage.glb", "stout_dwarf", (1.02, 1.02, 0.94), (246, 228, 208), (248, 244, 238), (96, 128, 168), (248, 244, 236), (242, 196, 74), (86, 58, 42), ha=("horns_ram",), ba=("fur_collar",), r="crook"),
    ]),
    ("c04", "Catalog C04 — Exotic Races (#01–#10)",
     "models/catalog_c04/ | Dragonkin, Lizard, Merman, Harpy, Lamia, Arachne, Minotaur, Centaur, Satyr, Owl", [
        _c("c04_01_dragonkin", "#01 Dragonkin", "Knight.glb", "broad_male", (1.12, 1.12, 1.06), (178, 52, 48), (138, 36, 36), (72, 46, 52), (228, 186, 92), (244, 196, 68), (58, 34, 34), ha=("horns_dragon", "eye_glow"), ba=("wings_dragon", "tail_dragon"), r="sword", glow=(255, 168, 52)),
        _c("c04_02_lizardman", "#02 Lizardman", "Barbarian.glb", "broad_male", (1.06, 1.06, 1.02), (82, 152, 92), (56, 112, 68), (124, 88, 52), (218, 212, 156), (224, 178, 66), (62, 76, 46), ha=("feathers",), ba=("tail_lizard", "pauldron_fur"), r="spear"),
        _c("c04_03_merman", "#03 Merman", "Rogue.glb", "tall_elf", (0.98, 0.98, 1.02), (92, 182, 206), (48, 124, 164), (42, 136, 158), (226, 244, 248), (246, 198, 68), (38, 86, 108), ha=("feathers",), ba=("tail_fish", "sash"), r="spear"),
        _c("c04_04_birdfolk", "#04 Birdfolk", "Rogue.glb", "slim_female", (0.95, 0.95, 0.98), (242, 224, 196), (68, 138, 192), (52, 118, 168), (246, 240, 226), (244, 198, 68), (112, 78, 42), ha=("beak", "feathers"), ba=("wings_bird",), l="bow"),
        _c("c04_05_lamia", "#05 Lamia", "Mage.glb", "slim_female", (0.96, 0.96, 1.02), (244, 214, 188), (48, 118, 92), (54, 138, 102), (218, 234, 172), (244, 196, 68), (42, 92, 68), ha=("long_hair", "tiara"), ba=("tail_snake", "sash"), r="staff_gem", glow=(116, 242, 168)),
        _c("c04_06_arachne", "#06 Arachne", "Rogue.glb", "slim_female", (0.98, 0.98, 1.02), (232, 222, 238), (88, 52, 118), (62, 42, 82), (168, 72, 152), (228, 92, 214), (42, 30, 52), ha=("long_hair", "eye_glow"), ba=("spider_legs",), r="dagger", glow=(238, 92, 224)),
        _c("c04_07_minotaur", "#07 Minotaur", "Barbarian.glb", "stout_dwarf", (1.26, 1.26, 1.12), (128, 84, 52), (78, 48, 32), (96, 62, 42), (218, 196, 156), (228, 182, 64), (58, 38, 28), ha=("horns_bull",), ba=("pauldron_iron",), r="axe"),
        _c("c04_08_centaur", "#08 Centaur", "Knight.glb", "broad_male", (1.04, 1.04, 1.06), (238, 198, 166), (112, 68, 40), (62, 118, 78), (228, 214, 182), (234, 188, 66), (92, 58, 36), ha=("long_hair", "bandana"), ba=("centaur_body", "quiver"), l="bow"),
        _c("c04_09_satyr", "#09 Satyr", "Rogue.glb", "tall_elf", (0.96, 0.96, 0.98), (232, 194, 162), (124, 82, 48), (112, 78, 48), (234, 218, 182), (236, 192, 68), (74, 48, 32), ha=("horns_ram", "beard_short"), ba=("scarf",), r="lute"),
        _c("c04_10_owlfolk", "#10 Owlfolk", "Mage.glb", "stout_dwarf", (1.04, 1.04, 0.96), (186, 158, 128), (118, 92, 66), (92, 72, 52), (236, 224, 202), (242, 196, 72), (74, 52, 34), ha=("beak", "glasses", "feathers"), ba=("wings_bird",), r="book"),
    ]),
]
