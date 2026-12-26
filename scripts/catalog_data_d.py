"""Catalog 240 — Category D (D01–D04 — 40 lite characters: Slimes, Undead, Dragons, Monsters)."""

def _c(id_, label, base, preset, scale, skin, hair, prim, sec, acc, boot, ha=(), ba=(), r="none", l="none", cape=False, glow=None):
    d = dict(id=id_, label=label, base=base, preset=preset, scale=scale,
             skin=skin, hair=hair, primary=prim, secondary=sec, accent=acc, boot=boot,
             head_acc=ha, body_acc=ba, r_hand=r, l_hand=l, keep_cape=cape)
    if glow is not None:
        d["glow_rgb"] = glow
    return d


def _sl(id_, label, prim, sec, acc, scale=(1.0, 1.0, 1.0), ha=(), ba=()):
    return dict(id=id_, label=label, base="slime", scale=scale,
                primary=prim, secondary=sec, accent=acc, head_acc=ha, body_acc=ba)


def _dr(id_, label, prim, sec, acc, eye, scale=(1.0, 1.0, 1.0), ba=()):
    return dict(id=id_, label=label, base="dragon", scale=scale,
                primary=prim, secondary=sec, accent=acc, eye_rgb=eye, body_acc=ba)


SHEETS = [
    ("d01", "Catalog D01 — Slimes & Goblins (#01–#10)",
     "models/catalog_d01/ | Red/Blue/Green/Gold/King/Queen Slimes, Goblin War/Arch/Shaman/Boss", [
        _sl("d01_01_slime_red", "#01 Red Slime", (232, 72, 72), (168, 42, 42), (252, 168, 86), (0.95, 0.95, 0.90)),
        _sl("d01_02_slime_blue", "#02 Blue Slime", (66, 172, 238), (42, 118, 178), (156, 236, 255), (0.95, 0.95, 0.90)),
        _sl("d01_03_slime_green", "#03 Green Slime", (86, 206, 98), (52, 138, 62), (178, 248, 142), (0.95, 0.95, 0.90)),
        _sl("d01_04_slime_gold", "#04 Gold Slime", (246, 204, 58), (192, 142, 34), (255, 242, 146), (1.02, 1.02, 0.96)),
        _sl("d01_05_slime_king", "#05 Slime King", (52, 164, 232), (178, 42, 58), (248, 198, 62), (1.36, 1.36, 1.24), ha=("crown",), ba=("cape_collar",)),
        _sl("d01_06_slime_queen", "#06 Slime Queen", (236, 108, 172), (158, 56, 128), (252, 212, 92), (1.28, 1.28, 1.18), ha=("crown",), ba=("cape_collar",)),
        _c("d01_07_goblin_war", "#07 Goblin War", "Rogue.glb", "goblin", (0.86, 0.86, 0.82), (118, 172, 72), (62, 82, 42), (124, 82, 46), (192, 168, 124), (206, 158, 56), (68, 48, 30), ha=("ears_goblin",), ba=("pauldron_fur",), r="axe", l="shield_round"),
        _c("d01_08_goblin_arch", "#08 Goblin Arch", "Rogue.glb", "goblin", (0.84, 0.84, 0.80), (112, 166, 68), (58, 76, 40), (88, 108, 52), (186, 162, 118), (196, 146, 52), (62, 46, 28), ha=("ears_goblin", "bandana"), ba=("quiver",), l="bow"),
        _c("d01_09_goblin_sham", "#09 Goblin Sham", "Mage.glb", "goblin", (0.86, 0.86, 0.82), (108, 162, 66), (196, 192, 178), (92, 58, 112), (218, 202, 168), (112, 238, 146), (62, 44, 32), ha=("ears_goblin", "feathers", "head_skull"), ba=("beads",), r="staff_skull", glow=(116, 242, 146)),
        _c("d01_10_goblin_king", "#10 Goblin King", "Barbarian.glb", "goblin", (0.98, 0.98, 0.92), (104, 158, 62), (48, 62, 34), (146, 46, 46), (204, 174, 122), (244, 196, 68), (58, 38, 26), ha=("ears_goblin", "crown", "tusks"), ba=("fur_collar",), r="sword", cape=True),
    ]),
    ("d02", "Catalog D02 — Undead & Dungeon Monsters (#01–#10)",
     "models/catalog_d02/ | Skel Sol/Knt/Mage/Arch, Spider, Wolf, Bat, Shroom, Treant, Gargoyle", [
        _c("d02_01_skel_sol", "#01 Skel Sol", "Knight.glb", "broad_male", (0.98, 0.98, 0.98), (232, 226, 212), (218, 212, 198), (92, 86, 82), (168, 162, 152), (186, 142, 62), (58, 52, 48), ha=("eye_glow", "helm_visor"), ba=("pauldron_iron",), r="sword", l="shield_round", glow=(112, 238, 186)),
        _c("d02_02_skel_knt", "#02 Skel Knt", "Knight.glb", "broad_male", (1.08, 1.08, 1.04), (228, 222, 208), (208, 202, 188), (62, 58, 68), (128, 42, 52), (192, 68, 86), (48, 44, 52), ha=("eye_glow", "helm_plume"), ba=("pauldron_spike",), r="sword", l="shield_cross", cape=True, glow=(255, 86, 98)),
        _c("d02_03_skel_mage", "#03 Skel Mage", "Mage.glb", "tall_elf", (0.96, 0.96, 1.00), (232, 226, 212), (218, 212, 198), (68, 42, 88), (146, 86, 178), (198, 92, 248), (46, 36, 56), ha=("eye_glow", "witch_hat"), ba=("sash",), r="staff_skull", cape=True, glow=(198, 92, 255)),
        _c("d02_04_skel_arch", "#04 Skel Arch", "Rogue_Hooded.glb", "tall_elf", (0.96, 0.96, 0.98), (232, 226, 212), (218, 212, 198), (72, 66, 62), (146, 138, 126), (112, 238, 186), (52, 48, 44), ha=("eye_glow",), ba=("quiver",), l="bow", glow=(112, 238, 186)),
        _c("d02_05_spider_mob", "#05 Spider Mob", "Rogue.glb", "goblin", (0.92, 0.92, 0.88), (68, 52, 82), (48, 36, 58), (52, 38, 66), (138, 52, 92), (244, 72, 92), (38, 28, 46), ha=("eye_glow",), ba=("spider_legs",), glow=(255, 68, 88)),
        _c("d02_06_dire_wolf", "#06 Dire Wolf", "Barbarian.glb", "broad_male", (1.06, 1.06, 1.00), (76, 78, 88), (48, 50, 58), (62, 64, 72), (138, 134, 142), (248, 92, 72), (42, 42, 48), ha=("ears_wolf", "eye_glow"), ba=("fur_collar", "tail_wolf"), r="dagger", glow=(255, 92, 68)),
        _c("d02_07_bat_fiend", "#07 Bat Fiend", "Rogue.glb", "goblin", (0.86, 0.86, 0.86), (82, 58, 98), (48, 36, 62), (56, 40, 72), (118, 68, 138), (238, 186, 72), (38, 28, 48), ha=("horns_demon", "eye_glow"), ba=("wings_bat",), glow=(255, 198, 72)),
        _c("d02_08_shroom_mob", "#08 Shroom", "Mage.glb", "goblin", (0.88, 0.88, 0.84), (242, 224, 198), (192, 56, 48), (192, 56, 48), (246, 236, 214), (244, 196, 68), (118, 88, 62), ha=("mushroom_cap",), ba=("scarf",)),
        _c("d02_09_treant", "#09 Treant", "Barbarian.glb", "stout_dwarf", (1.22, 1.22, 1.12), (124, 86, 52), (62, 128, 58), (92, 64, 38), (76, 146, 66), (178, 238, 98), (64, 46, 28), ha=("leaf_crown", "beard_v"), ba=("pauldron_fur",), r="staff_earth", glow=(178, 248, 98)),
        _c("d02_10_gargoyle", "#10 Gargoyle", "Knight.glb", "broad_male", (1.12, 1.12, 1.04), (118, 124, 134), (82, 86, 94), (92, 98, 108), (146, 152, 162), (248, 112, 62), (64, 68, 74), ha=("horns_demon", "eye_glow"), ba=("wings_bat", "pauldron_spike"), r="axe", glow=(255, 112, 56)),
    ]),
    ("d03", "Catalog D03 — Dragonkin & Elemental Dragons (#01–#10)",
     "models/catalog_d03/ | Baby, Fire, Ice, Storm, Venom, Slime, Turtle, Bird, Serpent, Cat Dragons", [
        _dr("d03_01_baby_drg", "#01 Baby Drag", (102, 184, 98), (236, 224, 178), (218, 118, 52), (38, 152, 138), (0.95, 0.95, 0.95), ba=("scarf",)),
        _dr("d03_02_fire_drg", "#02 Fire Drag", (212, 62, 48), (246, 198, 96), (146, 38, 34), (255, 186, 48), (1.16, 1.16, 1.14)),
        _dr("d03_03_ice_drg", "#03 Ice Drag", (102, 196, 238), (232, 246, 255), (56, 134, 198), (82, 226, 255), (1.16, 1.16, 1.14)),
        _dr("d03_04_storm_drg", "#04 Storm Drag", (112, 92, 198), (246, 232, 146), (62, 48, 138), (255, 228, 72), (1.16, 1.16, 1.14)),
        _dr("d03_05_venom_drg", "#05 Venom Drag", (88, 156, 62), (192, 214, 108), (118, 52, 138), (186, 255, 72), (1.14, 1.14, 1.12)),
        _sl("d03_06_slime_drg", "#06 Slime Drag", (96, 222, 178), (48, 146, 128), (244, 198, 68), (1.12, 1.12, 1.06), ha=("crown",)),
        _dr("d03_07_turtle_drg", "#07 Turtle Drag", (76, 138, 86), (218, 196, 138), (138, 102, 54), (238, 192, 72), (1.12, 1.12, 1.04), ba=("shell",)),
        _dr("d03_08_bird_drg", "#08 Bird Drag", (62, 152, 206), (246, 242, 228), (242, 196, 68), (48, 112, 172), (1.06, 1.06, 1.06), ba=("scarf",)),
        _dr("d03_09_serpent_drg", "#09 Serpent Drg", (48, 138, 118), (218, 238, 192), (242, 196, 68), (252, 206, 72), (1.08, 1.08, 1.14)),
        _dr("d03_10_cat_drg", "#10 Cat Drag", (238, 162, 86), (252, 242, 218), (186, 92, 48), (68, 186, 156), (1.02, 1.02, 1.02), ba=("scarf",)),
    ]),
    ("d04", "Catalog D04 — Mythic Beasts & Bosses (#01–#10)",
     "models/catalog_d04/ | Orc War, Orc Shaman, Troll, Ogre, Minotaur, Centaur, Griffin, Unicorn, Kitsune, King", [
        _c("d04_01_orc_war", "#01 Orc War", "Barbarian.glb", "broad_male", (1.20, 1.20, 1.10), (96, 146, 72), (38, 36, 36), (124, 62, 42), (192, 168, 128), (228, 182, 66), (56, 38, 28), ha=("tusks",), ba=("pauldron_spike",), r="axe", l="shield_round"),
        _c("d04_02_orc_shaman", "#02 Orc Shaman", "Mage.glb", "broad_male", (1.14, 1.14, 1.06), (88, 138, 68), (224, 220, 212), (96, 52, 82), (206, 182, 142), (112, 242, 156), (52, 38, 28), ha=("tusks", "head_skull", "feathers"), ba=("beads",), r="staff_skull", glow=(116, 248, 156)),
        _c("d04_03_troll", "#03 Troll", "Barbarian.glb", "stout_dwarf", (1.24, 1.24, 1.12), (108, 134, 124), (62, 82, 72), (96, 72, 48), (186, 164, 124), (196, 156, 62), (56, 46, 36), ha=("tusks", "ears_goblin"), ba=("pauldron_fur",), r="hammer"),
        _c("d04_04_ogre", "#04 Ogre", "Barbarian.glb", "stout_dwarf", (1.28, 1.28, 1.14), (178, 142, 112), (62, 42, 32), (118, 68, 42), (218, 196, 156), (228, 182, 64), (58, 38, 28), ha=("tusks", "beard_short"), ba=("pauldron_iron",), r="hammer"),
        _c("d04_05_minotaur_b", "#05 Minotaur", "Barbarian.glb", "stout_dwarf", (1.26, 1.26, 1.14), (118, 72, 46), (68, 42, 28), (146, 46, 42), (218, 194, 152), (242, 194, 68), (54, 34, 24), ha=("horns_bull", "eye_glow"), ba=("pauldron_spike",), r="axe", glow=(255, 112, 56)),
        _c("d04_06_centaur_b", "#06 Centaur", "Knight.glb", "broad_male", (1.06, 1.06, 1.08), (236, 194, 162), (124, 72, 42), (146, 52, 48), (234, 218, 186), (242, 196, 68), (82, 52, 34), ha=("helm_plume",), ba=("centaur_body", "pauldron_iron"), r="spear"),
        _c("d04_07_griffin", "#07 Griffin", "Knight.glb", "broad_male", (1.08, 1.08, 1.06), (234, 192, 108), (246, 242, 228), (212, 168, 68), (248, 242, 226), (246, 202, 72), (112, 78, 42), ha=("beak", "feathers"), ba=("wings_bird", "tail_cat"), r="sword"),
        _c("d04_08_unicorn", "#08 Unicorn", "Mage.glb", "tall_elf", (0.98, 0.98, 1.06), (252, 248, 244), (246, 196, 224), (248, 246, 252), (196, 224, 248), (248, 214, 88), (168, 148, 186), ha=("long_hair", "tiara"), ba=("centaur_body",), r="staff_heal", glow=(255, 214, 246)),
        _c("d04_09_kitsune", "#09 Kitsune", "Mage.glb", "slim_female", (0.96, 0.96, 1.02), (252, 228, 208), (248, 244, 238), (198, 48, 56), (252, 248, 242), (248, 202, 68), (138, 42, 46), ha=("ears_fox", "tiara"), ba=("tail_fox", "sash"), r="staff_fire", cape=True, glow=(255, 164, 72)),
        _sl("d04_10_king_boss", "#10 Boss Slime", (142, 56, 214), (48, 36, 68), (248, 204, 64), (1.42, 1.42, 1.28), ha=("crown",), ba=("cape_collar",)),
    ]),
]
