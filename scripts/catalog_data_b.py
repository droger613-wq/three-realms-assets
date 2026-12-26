"""Catalog 240 — Category B (B01–B04 — 40 lite characters: Combat, Magic, Frontier, Soldiers)."""

def _c(id_, label, base, preset, scale, skin, hair, prim, sec, acc, boot, ha=(), ba=(), r="none", l="none", cape=False, glow=None):
    d = dict(id=id_, label=label, base=base, preset=preset, scale=scale,
             skin=skin, hair=hair, primary=prim, secondary=sec, accent=acc, boot=boot,
             head_acc=ha, body_acc=ba, r_hand=r, l_hand=l, keep_cape=cape)
    if glow is not None:
        d["glow_rgb"] = glow
    return d


SHEETS = [
    ("b01", "Catalog B01 — Combat Classes (#01–#10)",
     "models/catalog_b01/ | Swordsman, Knight, Lancer, Archer, Axe, Hammer, Shield, Brawler, Whip, Assassin", [
        _c("b01_01_swordsman", "#01 Swordsman", "Knight.glb", "broad_male", (1.00, 1.00, 1.00), (242, 204, 174), (82, 58, 42), (48, 86, 146), (226, 224, 218), (232, 188, 68), (74, 48, 32), ha=("spiky", "bandana"), ba=("scarf",), r="sword"),
        _c("b01_02_knight", "#02 Knight", "Knight.glb", "broad_male", (1.06, 1.06, 1.04), (240, 202, 172), (124, 86, 48), (156, 166, 184), (48, 86, 152), (240, 194, 68), (76, 52, 34), ha=("helm_plume",), ba=("pauldron_iron",), r="sword", l="shield_cross", cape=True),
        _c("b01_03_lancer", "#03 Lancer", "Knight.glb", "broad_male", (1.02, 1.02, 1.04), (242, 206, 176), (178, 72, 48), (168, 56, 52), (228, 220, 204), (238, 192, 68), (76, 50, 34), ha=("helm_visor",), ba=("pauldron_iron", "scarf"), r="spear", l="shield_round"),
        _c("b01_04_archer", "#04 Archer", "Rogue.glb", "slim_female", (0.94, 0.94, 0.96), (246, 214, 188), (168, 92, 44), (62, 118, 72), (234, 224, 198), (228, 178, 64), (82, 54, 34), ha=("braids", "feathers"), ba=("quiver", "scarf"), l="bow"),
        _c("b01_05_axe_warrior", "#05 Axe War", "Barbarian.glb", "broad_male", (1.14, 1.14, 1.04), (232, 182, 146), (138, 62, 34), (138, 56, 44), (204, 182, 146), (196, 158, 62), (68, 44, 28), ha=("beard_short", "bandana"), ba=("pauldron_fur",), r="axe"),
        _c("b01_06_hammer_war", "#06 Hammer War", "Barbarian.glb", "stout_dwarf", (1.16, 1.16, 0.98), (234, 186, 150), (96, 62, 38), (92, 98, 112), (178, 128, 72), (234, 188, 66), (66, 44, 30), ha=("beard_v",), ba=("pauldron_iron",), r="hammer"),
        _c("b01_07_shield_guard", "#07 Shield Grd", "Knight.glb", "broad_male", (1.12, 1.12, 1.00), (236, 196, 164), (102, 72, 46), (82, 94, 112), (214, 208, 196), (236, 186, 64), (68, 46, 32), ha=("helm_visor",), ba=("pauldron_iron",), r="sword", l="shield_cross"),
        _c("b01_08_brawler", "#08 Brawler", "Barbarian.glb", "broad_male", (1.08, 1.08, 1.00), (234, 184, 148), (44, 36, 34), (178, 68, 48), (242, 228, 202), (242, 196, 68), (74, 46, 32), ha=("spiky", "bandana"), ba=("sash", "beads")),
        _c("b01_09_whip_master", "#09 Whip Mstr", "Rogue.glb", "slim_female", (0.94, 0.94, 0.96), (244, 208, 182), (128, 46, 72), (82, 44, 68), (212, 184, 148), (232, 182, 68), (64, 40, 34), ha=("long_hair", "bandana"), ba=("sash", "scarf"), r="dagger"),
        _c("b01_10_assassin", "#10 Assassin", "Rogue_Hooded.glb", "slim_female", (0.93, 0.93, 0.96), (234, 202, 178), (38, 34, 44), (42, 42, 54), (78, 48, 62), (188, 62, 72), (34, 30, 36), ha=("ninja_mask",), ba=("scarf",), r="dagger", l="dagger", cape=True),
    ]),
    ("b02", "Catalog B02 — Magic & Support Classes (#01–#10)",
     "models/catalog_b02/ | Fire, Water, Wind, Earth, Cleric, Warlock, Summoner, Alchemist, Astro, Bard", [
        _c("b02_01_fire_mage", "#01 Fire Mage", "Mage.glb", "slim_female", (0.94, 0.94, 0.96), (248, 214, 188), (212, 68, 42), (178, 46, 38), (248, 204, 118), (248, 152, 44), (78, 42, 32), ha=("witch_hat", "long_hair"), ba=("sash",), r="staff_fire", glow=(255, 116, 38)),
        _c("b02_02_water_mage", "#02 Water Mage", "Mage.glb", "slim_female", (0.94, 0.94, 0.96), (248, 218, 198), (74, 162, 224), (42, 108, 178), (228, 244, 252), (96, 218, 248), (42, 72, 108), ha=("witch_hat", "long_hair"), ba=("sash",), r="staff_water", glow=(88, 206, 255)),
        _c("b02_03_wind_mage", "#03 Wind Mage", "Mage.glb", "tall_elf", (0.94, 0.94, 0.98), (248, 220, 196), (112, 214, 152), (54, 146, 112), (238, 248, 240), (146, 242, 178), (58, 96, 76), ha=("ears_elf", "feathers"), ba=("scarf",), r="staff_wind", glow=(136, 246, 176)),
        _c("b02_04_earth_mage", "#04 Earth Mage", "Mage.glb", "stout_dwarf", (1.06, 1.06, 0.94), (234, 190, 156), (118, 84, 48), (116, 86, 52), (222, 204, 166), (218, 168, 66), (74, 52, 34), ha=("beard_v",), ba=("beads",), r="staff_earth", glow=(228, 188, 72)),
        _c("b02_05_cleric", "#05 Cleric", "Mage.glb", "slim_female", (0.94, 0.94, 0.96), (250, 224, 202), (244, 216, 128), (242, 240, 234), (238, 222, 168), (246, 202, 72), (112, 92, 68), ha=("long_hair", "tiara"), ba=("cross_med", "sash"), r="staff_heal", cape=True, glow=(255, 244, 162)),
        _c("b02_06_warlock", "#06 Warlock", "Rogue_Hooded.glb", "broad_male", (0.98, 0.98, 1.00), (206, 192, 214), (62, 42, 82), (68, 38, 92), (112, 58, 138), (192, 92, 238), (38, 28, 46), ha=("eye_glow", "horns_demon"), ba=("pauldron_spike",), r="staff_skull", cape=True, glow=(198, 88, 255)),
        _c("b02_07_summoner", "#07 Summoner", "Mage.glb", "slim_female", (0.94, 0.94, 0.96), (248, 218, 194), (112, 74, 168), (78, 56, 138), (236, 224, 248), (122, 226, 238), (58, 42, 84), ha=("long_hair", "tiara"), ba=("sash",), r="staff_gem", l="book", glow=(116, 232, 255)),
        _c("b02_08_alchemist", "#08 Alchemist", "Mage.glb", "broad_male", (0.98, 0.98, 0.96), (244, 208, 178), (186, 128, 62), (138, 92, 48), (238, 228, 202), (82, 228, 146), (78, 52, 34), ha=("glasses", "beanie"), ba=("apron", "backpack"), r="potion", l="book", glow=(82, 238, 146)),
        _c("b02_09_astrologer", "#09 Astrologer", "Mage.glb", "tall_elf", (0.95, 0.95, 1.00), (248, 222, 202), (198, 214, 242), (38, 52, 118), (222, 228, 248), (246, 204, 78), (34, 42, 78), ha=("witch_hat", "long_hair"), ba=("scarf",), r="staff_gem", l="scroll", glow=(252, 226, 102)),
        _c("b02_10_bard", "#10 Bard", "Rogue.glb", "slim_female", (0.93, 0.93, 0.96), (248, 218, 194), (218, 116, 58), (168, 52, 92), (246, 234, 212), (242, 196, 68), (88, 54, 38), ha=("feathers", "beanie"), ba=("scarf",), r="lute", cape=True),
    ]),
    ("b03", "Catalog B03 — Frontier & Rogue Classes (#01–#10)",
     "models/catalog_b03/ | Thief, Scout, Hunter, Tamer, Pirate, Merc, Gladiator, Monk, Ninja, Gunner", [
        _c("b03_01_thief", "#01 Thief", "Rogue_Hooded.glb", "slim_female", (0.93, 0.93, 0.94), (240, 202, 174), (62, 48, 42), (72, 78, 86), (178, 146, 104), (228, 186, 66), (52, 42, 36), ha=("bandana",), ba=("coin_bag", "backpack"), r="dagger"),
        _c("b03_02_scout", "#02 Scout", "Rogue.glb", "tall_elf", (0.96, 0.96, 0.98), (242, 204, 174), (108, 76, 44), (72, 118, 68), (224, 212, 182), (206, 162, 68), (74, 52, 34), ha=("beanie", "feathers"), ba=("backpack", "scarf"), r="dagger", l="lantern", glow=(255, 206, 98)),
        _c("b03_03_hunter", "#03 Hunter", "Rogue.glb", "broad_male", (1.02, 1.02, 1.00), (238, 196, 164), (92, 62, 40), (88, 102, 58), (204, 178, 134), (192, 142, 62), (68, 46, 30), ha=("beard_short", "bandana"), ba=("fur_collar", "quiver"), l="bow"),
        _c("b03_04_tamer", "#04 Tamer", "Barbarian.glb", "slim_female", (0.95, 0.95, 0.96), (244, 208, 180), (168, 104, 52), (146, 96, 52), (234, 214, 174), (238, 186, 64), (82, 52, 34), ha=("braids", "feathers"), ba=("fur_collar", "sash"), r="crook"),
        _c("b03_05_pirate", "#05 Pirate", "Rogue.glb", "broad_male", (1.04, 1.04, 0.98), (232, 184, 148), (44, 34, 32), (146, 42, 42), (242, 236, 222), (242, 196, 68), (52, 36, 28), ha=("pirate_hat", "beard_short"), ba=("sash",), r="sword", cape=True),
        _c("b03_06_mercenary", "#06 Mercenary", "Knight.glb", "broad_male", (1.08, 1.08, 1.02), (234, 188, 152), (82, 62, 44), (96, 86, 74), (168, 142, 108), (198, 158, 68), (64, 44, 32), ha=("beard_short", "bandana"), ba=("pauldron_spike",), r="sword"),
        _c("b03_07_gladiator", "#07 Gladiator", "Barbarian.glb", "broad_male", (1.12, 1.12, 1.04), (228, 178, 140), (52, 38, 32), (168, 118, 52), (218, 194, 152), (238, 192, 68), (74, 48, 30), ha=("helm_plume",), ba=("pauldron_iron",), r="spear", l="shield_round"),
        _c("b03_08_monk", "#08 Monk", "Mage.glb", "broad_male", (1.00, 1.00, 0.98), (242, 200, 166), (48, 42, 38), (214, 118, 42), (244, 214, 146), (238, 186, 62), (76, 52, 32), ha=(), ba=("beads", "sash"), r="staff_earth"),
        _c("b03_09_ninja", "#09 Ninja", "Rogue_Hooded.glb", "slim_female", (0.94, 0.94, 0.96), (244, 212, 186), (34, 32, 42), (38, 44, 62), (72, 78, 104), (192, 56, 62), (30, 30, 36), ha=("ninja_mask",), ba=("scarf",), r="dagger", l="dagger"),
        _c("b03_10_gunner", "#10 Gunner", "Rogue.glb", "broad_male", (1.00, 1.00, 0.98), (240, 200, 170), (112, 68, 42), (108, 72, 44), (224, 212, 188), (228, 182, 68), (64, 42, 30), ha=("pirate_hat", "glasses"), ba=("sash", "backpack"), r="scroll"),
    ]),
    ("b04", "Catalog B04 — Kingdom Soldiers (#01–#10)",
     "models/catalog_b04/ | Captain, Archer, Pikeman, Heavy, Light Cav, Mage, Medic, Engineer, Banner, Scout", [
        _c("b04_01_captain", "#01 Captain", "Knight.glb", "broad_male", (1.08, 1.08, 1.04), (240, 200, 170), (132, 86, 46), (48, 86, 152), (224, 224, 218), (244, 196, 68), (68, 46, 32), ha=("helm_plume",), ba=("pauldron_iron",), r="sword", l="shield_cross", cape=True),
        _c("b04_02_bowman", "#02 Bowman", "Rogue.glb", "broad_male", (0.98, 0.98, 0.98), (242, 202, 172), (112, 76, 46), (48, 86, 152), (218, 214, 202), (224, 178, 66), (72, 48, 32), ha=("helm_visor",), ba=("quiver",), l="bow"),
        _c("b04_03_pikeman", "#03 Pikeman", "Knight.glb", "broad_male", (1.00, 1.00, 1.02), (240, 200, 170), (96, 66, 42), (48, 86, 152), (206, 210, 216), (228, 182, 66), (68, 46, 32), ha=("helm_visor",), ba=("pauldron_iron",), r="spear"),
        _c("b04_04_heavy_inf", "#04 Heavy Inf", "Knight.glb", "broad_male", (1.14, 1.14, 1.02), (236, 196, 166), (86, 62, 42), (124, 134, 148), (48, 86, 152), (236, 188, 66), (62, 46, 36), ha=("helm_plume",), ba=("pauldron_iron",), r="hammer", l="shield_cross"),
        _c("b04_05_cavalry", "#05 Light Cav", "Knight.glb", "tall_elf", (1.00, 1.00, 1.02), (242, 204, 174), (168, 112, 56), (52, 96, 162), (236, 232, 218), (242, 196, 68), (74, 48, 32), ha=("helm_plume",), ba=("scarf",), r="spear", cape=True),
        _c("b04_06_war_mage", "#06 War Mage", "Mage.glb", "slim_female", (0.94, 0.94, 0.96), (248, 216, 192), (68, 112, 178), (48, 86, 152), (236, 238, 246), (112, 214, 248), (48, 56, 78), ha=("helm_visor",), ba=("sash",), r="staff_water", glow=(108, 216, 255)),
        _c("b04_07_medic", "#07 Medic", "Mage.glb", "slim_female", (0.93, 0.93, 0.96), (248, 218, 196), (156, 98, 62), (242, 242, 238), (48, 86, 152), (218, 56, 56), (78, 56, 44), ha=("bun", "ribbon_bow"), ba=("cross_med",), l="med_box"),
        _c("b04_08_engineer", "#08 Engineer", "Barbarian.glb", "stout_dwarf", (1.08, 1.08, 0.94), (236, 190, 154), (118, 72, 40), (96, 108, 124), (186, 132, 72), (238, 192, 68), (68, 46, 32), ha=("glasses", "beanie"), ba=("apron", "backpack"), r="pickaxe"),
        _c("b04_09_standard", "#09 Banner", "Knight.glb", "broad_male", (1.02, 1.02, 1.02), (240, 202, 172), (108, 74, 46), (48, 86, 152), (236, 230, 212), (244, 196, 68), (72, 48, 32), ha=("helm_plume",), ba=("pauldron_iron",), r="banner", cape=True),
        _c("b04_10_scout_sold", "#10 Scout Sol", "Rogue_Hooded.glb", "broad_male", (0.98, 0.98, 0.98), (240, 200, 170), (88, 62, 40), (54, 92, 136), (196, 192, 178), (226, 182, 66), (68, 46, 32), ha=("bandana",), ba=("backpack",), r="dagger", l="scroll"),
    ]),
]
