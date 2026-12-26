"""Catalog 240 — Category F (F01–F04 — 40 lite characters: Birds, Reptiles, Aquatic, Exotic Jobs)."""

def _c(id_, label, base, preset, scale, skin, hair, prim, sec, acc, boot, ha=(), ba=(), r="none", l="none", cape=False, glow=None):
    d = dict(id=id_, label=label, base=base, preset=preset, scale=scale,
             skin=skin, hair=hair, primary=prim, secondary=sec, accent=acc, boot=boot,
             head_acc=ha, body_acc=ba, r_hand=r, l_hand=l, keep_cape=cape)
    if glow is not None:
        d["glow_rgb"] = glow
    return d


def _dr(id_, label, prim, sec, acc, eye, scale=(1.0, 1.0, 1.0), ba=()):
    return dict(id=id_, label=label, base="dragon", scale=scale,
                primary=prim, secondary=sec, accent=acc, eye_rgb=eye, body_acc=ba)


SHEETS = [
    ("f01", "Catalog F01 — Avian Clan (#01–#10)",
     "models/catalog_f01/ | Eagle, Owl, Crow, Parrot, Penguin, Duck, Rooster, Peacock, Flamingo, Ostrich", [
        _c("f01_01_eagle", "#01 Eagle", "Knight.glb", "broad_male", (1.06, 1.06, 1.06), (246, 244, 238), (118, 78, 42), (112, 74, 42), (248, 244, 234), (246, 198, 68), (218, 162, 52), ha=("beak", "feathers"), ba=("wings_bird",), r="sword"),
        _c("f01_02_owl", "#02 Owl", "Mage.glb", "stout_dwarf", (1.04, 1.04, 0.96), (192, 162, 128), (124, 94, 62), (96, 74, 52), (242, 232, 212), (242, 196, 72), (112, 82, 48), ha=("beak", "glasses", "feathers"), ba=("wings_bird",), r="book"),
        _c("f01_03_crow", "#03 Crow", "Rogue_Hooded.glb", "slim_female", (0.94, 0.94, 0.98), (48, 48, 58), (32, 32, 42), (42, 42, 54), (72, 68, 96), (192, 168, 232), (34, 34, 40), ha=("beak", "feathers"), ba=("wings_bird",), r="dagger", cape=True),
        _c("f01_04_parrot", "#04 Parrot", "Rogue.glb", "slim_female", (0.94, 0.94, 0.96), (232, 68, 62), (56, 168, 86), (62, 146, 218), (248, 214, 68), (248, 198, 58), (92, 64, 38), ha=("beak", "feathers", "pirate_hat"), ba=("wings_bird",), r="sword"),
        _c("f01_05_penguin", "#05 Penguin", "Mage.glb", "stout_dwarf", (0.98, 0.98, 0.86), (248, 248, 250), (42, 46, 58), (42, 48, 62), (250, 250, 252), (248, 168, 52), (238, 142, 42), ha=("beak", "beanie"), ba=("scarf", "wings_bird"), l="basket"),
        _c("f01_06_duck", "#06 Duck", "Rogue.glb", "goblin", (0.90, 0.90, 0.84), (248, 224, 92), (244, 214, 72), (62, 138, 168), (250, 244, 224), (248, 152, 48), (238, 136, 42), ha=("beak", "chef_hat"), ba=("apron",), r="spatula"),
        _c("f01_07_rooster", "#07 Rooster", "Knight.glb", "broad_male", (1.00, 1.00, 0.98), (248, 242, 232), (212, 56, 48), (196, 62, 48), (248, 238, 214), (248, 196, 62), (228, 152, 48), ha=("beak", "feathers"), ba=("wings_bird",), r="spear"),
        _c("f01_08_peacock", "#08 Peacock", "Mage.glb", "tall_elf", (0.96, 0.96, 1.04), (48, 128, 156), (42, 162, 138), (42, 108, 148), (78, 198, 146), (246, 204, 72), (82, 62, 42), ha=("beak", "tiara", "feathers"), ba=("wings_bird", "sash"), r="staff_gem", glow=(88, 238, 186)),
        _c("f01_09_flamingo", "#09 Flamingo", "Mage.glb", "tall_elf", (0.94, 0.94, 1.06), (248, 138, 168), (242, 112, 148), (248, 156, 182), (252, 242, 246), (246, 202, 86), (212, 108, 138), ha=("beak", "feathers"), ba=("wings_bird",), l="flower"),
        _c("f01_10_ostrich", "#10 Ostrich", "Rogue.glb", "tall_elf", (1.00, 1.00, 1.10), (224, 198, 178), (62, 56, 54), (58, 54, 52), (246, 242, 234), (238, 178, 68), (192, 148, 122), ha=("beak", "feathers"), ba=("wings_bird", "scarf"), r="banner"),
    ]),
    ("f02", "Catalog F02 — Reptile Clan (#01–#10)",
     "models/catalog_f02/ | Lizard, Snake, Turtle, Croc, Dragonkin, Chameleon, Gecko, Dino, Ptero, Wyrm", [
        _c("f02_01_lizard", "#01 Lizard", "Rogue.glb", "broad_male", (1.00, 1.00, 0.98), (88, 162, 92), (56, 118, 68), (124, 92, 52), (224, 224, 162), (228, 182, 66), (62, 86, 48), ha=("feathers",), ba=("tail_lizard",), r="spear"),
        _c("f02_02_snake", "#02 Snake", "Mage.glb", "slim_female", (0.95, 0.95, 1.02), (96, 158, 92), (48, 108, 62), (48, 118, 86), (218, 232, 168), (242, 196, 68), (38, 86, 58), ha=("tiara",), ba=("tail_snake",), r="staff_gem", glow=(136, 246, 136)),
        _c("f02_03_turtle", "#03 Turtle", "Barbarian.glb", "stout_dwarf", (1.12, 1.12, 0.92), (108, 158, 92), (76, 118, 64), (118, 88, 52), (218, 196, 146), (234, 186, 66), (72, 82, 48), ha=("beak",), ba=("shell",), l="shield_round"),
        _c("f02_04_croc", "#04 Croc", "Knight.glb", "broad_male", (1.18, 1.18, 1.06), (78, 128, 68), (52, 92, 46), (86, 98, 68), (212, 208, 156), (232, 186, 64), (48, 72, 38), ha=("tusks",), ba=("tail_lizard", "pauldron_iron"), r="axe"),
        _c("f02_05_dragonkin", "#05 Dragonkin", "Knight.glb", "broad_male", (1.12, 1.12, 1.08), (186, 56, 48), (138, 38, 36), (72, 46, 52), (236, 192, 96), (246, 202, 72), (58, 34, 34), ha=("horns_dragon", "eye_glow"), ba=("wings_dragon", "tail_dragon"), r="sword", glow=(255, 168, 52)),
        _c("f02_06_chameleon", "#06 Chameleon", "Rogue.glb", "goblin", (0.90, 0.90, 0.88), (112, 198, 138), (62, 162, 168), (72, 152, 118), (234, 242, 178), (248, 192, 68), (56, 112, 86), ha=("feathers",), ba=("tail_lizard", "scarf"), r="dagger"),
        _c("f02_07_gecko", "#07 Gecko", "Rogue.glb", "slim_female", (0.92, 0.92, 0.92), (168, 212, 92), (118, 168, 62), (138, 92, 52), (242, 246, 192), (246, 196, 68), (82, 118, 48), ha=("glasses",), ba=("tail_lizard", "apron"), r="hammer"),
        _c("f02_08_dino", "#08 Dino", "Barbarian.glb", "stout_dwarf", (1.16, 1.16, 1.06), (112, 162, 76), (76, 118, 48), (146, 92, 52), (234, 224, 158), (242, 192, 64), (68, 92, 42), ha=("tusks", "feathers"), ba=("tail_lizard",), r="hammer"),
        _dr("f02_09_ptero", "#09 Ptero", (196, 118, 62), (242, 224, 178), (146, 72, 42), (248, 196, 58), (1.08, 1.08, 1.04)),
        _dr("f02_10_wyrm", "#10 Wyrm", (56, 128, 186), (224, 242, 252), (244, 198, 72), (112, 232, 255), (1.12, 1.12, 1.14)),
    ]),
    ("f03", "Catalog F03 — Amphibians & Aquatic (#01–#10)",
     "models/catalog_f03/ | Frog, Toad, Merman, Shark, Octopus, Jelly, Seahorse, Crab, Shrimp, SeaTurtle", [
        _c("f03_01_frog", "#01 Frog", "Rogue.glb", "goblin", (0.90, 0.90, 0.84), (92, 188, 86), (56, 138, 58), (72, 146, 78), (238, 244, 196), (244, 198, 68), (52, 112, 48), ha=("leaf_crown",), ba=("scarf",), l="med_box"),
        _c("f03_02_toad", "#02 Toad", "Barbarian.glb", "stout_dwarf", (1.10, 1.10, 0.88), (138, 128, 72), (96, 86, 48), (112, 86, 52), (224, 212, 162), (234, 186, 66), (74, 62, 38), ha=("beanie",), ba=("sash",), r="crook"),
        _c("f03_03_merman", "#03 Merman", "Rogue.glb", "tall_elf", (0.98, 0.98, 1.02), (92, 186, 212), (48, 128, 168), (42, 138, 162), (228, 246, 250), (246, 198, 68), (38, 86, 112), ha=("feathers",), ba=("tail_fish", "sash"), r="spear"),
        _c("f03_04_shark", "#04 Shark", "Barbarian.glb", "broad_male", (1.14, 1.14, 1.06), (118, 142, 168), (78, 98, 124), (62, 88, 128), (242, 246, 250), (228, 182, 66), (52, 68, 92), ha=("tusks", "feathers"), ba=("tail_fish", "pauldron_iron"), r="axe"),
        _c("f03_05_octopus", "#05 Octopus", "Mage.glb", "slim_female", (0.96, 0.96, 0.98), (186, 88, 138), (138, 56, 102), (124, 52, 92), (246, 218, 232), (244, 196, 72), (88, 38, 68), ha=("turban",), ba=("tail_snake",), r="lute"),
        _c("f03_06_jellyfish", "#06 Jellyfish", "Mage.glb", "slim_female", (0.94, 0.94, 0.98), (168, 218, 248), (138, 192, 246), (118, 178, 238), (238, 248, 255), (246, 152, 224), (82, 128, 186), ha=("mushroom_cap", "long_hair"), ba=("sash",), r="staff_water", glow=(146, 228, 255)),
        _c("f03_07_seahorse", "#07 Seahorse", "Rogue.glb", "tall_elf", (0.94, 0.94, 1.02), (244, 178, 72), (218, 138, 48), (52, 148, 158), (250, 236, 196), (246, 202, 72), (138, 86, 36), ha=("feathers",), ba=("tail_fish", "scarf"), r="spear"),
        _c("f03_08_crab", "#08 Crab", "Knight.glb", "stout_dwarf", (1.14, 1.14, 0.92), (212, 72, 56), (168, 48, 38), (186, 56, 44), (248, 218, 188), (242, 192, 68), (124, 38, 32), ha=("helm_visor",), ba=("shell", "pauldron_iron"), r="hammer", l="shield_round"),
        _c("f03_09_shrimp", "#09 Shrimp", "Rogue.glb", "goblin", (0.90, 0.90, 0.86), (246, 132, 92), (218, 96, 62), (196, 78, 52), (250, 228, 204), (244, 198, 68), (138, 56, 38), ha=("feathers",), ba=("tail_fish", "scarf"), r="dagger"),
        _c("f03_10_sea_turtle", "#10 Sea Turtle", "Mage.glb", "stout_dwarf", (1.08, 1.08, 0.92), (76, 152, 138), (48, 112, 102), (56, 118, 108), (224, 234, 198), (242, 196, 72), (48, 86, 78), ha=("beads" if False else "beak",), ba=("shell", "beads"), r="staff_water", glow=(98, 238, 218)),
    ]),
    ("f04", "Catalog F04 — Exotic Race Occupations (#01–#10)",
     "models/catalog_f04/ | OwlMage, TortMerch, CrocKnt, DuckChef, FrogDoc, GeckoSmith, EagleAdv, TurtleMonk, CrowThief, OctoBard", [
        _c("f04_01_owl_mage", "#01 Owl Mage", "Mage.glb", "stout_dwarf", (1.04, 1.04, 0.98), (192, 162, 128), (124, 94, 62), (62, 52, 118), (242, 232, 212), (246, 202, 72), (72, 52, 42), ha=("beak", "witch_hat", "glasses"), ba=("wings_bird",), r="staff_gem", glow=(252, 224, 102)),
        _c("f04_02_tort_merch", "#02 Tort Merch", "Mage.glb", "stout_dwarf", (1.10, 1.10, 0.94), (108, 158, 92), (76, 118, 64), (146, 52, 52), (238, 224, 192), (242, 196, 68), (74, 54, 34), ha=("beak", "turban"), ba=("shell", "coin_bag"), l="abacus"),
        _c("f04_03_croc_knt", "#03 Croc Knt", "Knight.glb", "broad_male", (1.18, 1.18, 1.08), (78, 128, 68), (52, 92, 46), (146, 156, 172), (48, 86, 152), (244, 196, 68), (48, 68, 42), ha=("tusks", "helm_plume"), ba=("tail_lizard", "pauldron_iron"), r="sword", l="shield_cross", cape=True),
        _c("f04_04_duck_chef", "#04 Duck Chef", "Rogue.glb", "goblin", (0.92, 0.92, 0.86), (248, 224, 92), (244, 214, 72), (248, 246, 242), (192, 62, 52), (248, 152, 48), (238, 136, 42), ha=("beak", "chef_hat"), ba=("apron", "pot_side"), r="spatula"),
        _c("f04_05_frog_doc", "#05 Frog Doc", "Mage.glb", "goblin", (0.92, 0.92, 0.86), (92, 188, 86), (56, 138, 58), (246, 246, 244), (218, 58, 58), (112, 224, 148), (52, 108, 48), ha=("glasses",), ba=("cross_med",), l="med_box"),
        _c("f04_06_gecko_smith", "#06 Gecko Smith", "Barbarian.glb", "slim_female", (0.94, 0.94, 0.94), (168, 212, 92), (118, 168, 62), (96, 58, 34), (138, 92, 52), (186, 192, 204), (72, 92, 42), ha=("bandana",), ba=("apron", "tail_lizard"), r="hammer"),
        _c("f04_07_eagle_adv", "#07 Eagle Adv", "Rogue.glb", "broad_male", (1.06, 1.06, 1.06), (246, 244, 238), (118, 78, 42), (62, 118, 82), (242, 232, 208), (244, 196, 68), (196, 146, 48), ha=("beak", "feathers"), ba=("wings_bird", "backpack"), r="sword", l="lantern", glow=(255, 206, 98)),
        _c("f04_08_turtle_monk", "#08 Tort Monk", "Mage.glb", "stout_dwarf", (1.10, 1.10, 0.92), (88, 152, 112), (56, 112, 82), (214, 118, 42), (244, 218, 152), (242, 196, 68), (62, 82, 48), ha=("beak",), ba=("shell", "beads", "sash"), r="staff_earth"),
        _c("f04_09_crow_thief", "#09 Crow Thief", "Rogue_Hooded.glb", "slim_female", (0.94, 0.94, 0.96), (48, 48, 58), (32, 32, 42), (48, 48, 62), (146, 118, 86), (242, 196, 68), (34, 34, 42), ha=("beak", "bandana"), ba=("wings_bird", "coin_bag"), r="dagger"),
        _c("f04_10_octo_bard", "#10 Octo Bard", "Mage.glb", "slim_female", (0.96, 0.96, 0.98), (186, 88, 138), (138, 56, 102), (156, 52, 92), (248, 232, 214), (244, 198, 72), (88, 38, 68), ha=("feathers", "turban"), ba=("tail_snake", "scarf"), r="lute"),
    ]),
]
