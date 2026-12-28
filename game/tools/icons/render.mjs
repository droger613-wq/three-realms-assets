// Renders every UI icon from the game's own 3D models, so the interface
// always matches the world. Run: npm i && npm run render  (needs Playwright).
import { createRequire } from 'node:module';
import http from 'node:http';
import fs from 'node:fs';
import path from 'node:path';
const { chromium } = createRequire(import.meta.url)('playwright');
const here = import.meta.dirname, models = path.join(here, '../../../models');
const out = path.join(here, '../../crates/game-client/assets/ui');
const types = { '.js': 'text/javascript', '.html': 'text/html' };
const server = http.createServer((q, r) => {
  const u = new URL(q.url, 'http://x').pathname;
  const f = u.startsWith('/models/') ? path.join(models, u.slice(8))
    : u.startsWith('/three/') ? path.join(here, 'node_modules', u) : path.join(here, u);
  if (!fs.existsSync(f)) { r.writeHead(404); return r.end(); }
  r.writeHead(200, { 'content-type': types[path.extname(f)] ?? 'application/octet-stream' });
  fs.createReadStream(f).pipe(r);
}).listen(0);
const orb = (n, p) => ({ n: 'orb_' + n, w: 128, pitch: 90, yaw: 0, env: .9, ...p });
const runeGlb = f => ({ p: `props/rune_orbs/rune_${f}_3d.glb` });
const icon = (n, p, more) => ({ n, p, w: 128, ...more });
const head = (n, f, more) => ({ n: 'face_' + n, p: `characters/${f}.glb`, w: 256, head: .78, yaw: 18, pitch: 4, ...more });
// Same order as OrbColor and WeaponKind.
const elements = ['fire', 'wood', 'water', 'earth', 'light', 'dark', 'wind'];
const kinds = ['sword', 'gauntlet', 'bow', 'staff', 'whip', 'spear', 'axe', 'warhammer', 'shield', 'dagger'];
const jobs = [
  orb('fire', runeGlb('fire')), orb('wood', runeGlb('nature')), orb('water', runeGlb('water')),
  orb('light', runeGlb('light_heal')), orb('dark', runeGlb('dark_mana')),
  orb('earth', { rune: 'earth' }), orb('wind', { rune: 'wind' }),
  { ...orb('', { rune: 'coin' }), n: 'gold' },
  icon('guild', 'buildings_art/bld_01_guild_hall.glb'), icon('dungeon', 'buildings_art/bld_08_mine_entrance.glb'),
  icon('shop', 'buildings_art/bld_15_warehouse_market.glb'), icon('smithy', 'buildings_art/bld_06_smithy_workshop.glb'),
  icon('tavern', 'buildings_art/bld_02_tavern.glb'), icon('hotspring', 'props/hotspring_pool.glb'),
  icon('skill', 'weapons/staff_nature_heal.glb', { yaw: 60 }), icon('chest', 'dungeon/chest_gold.glb'),
  icon('herb', 'products/herb_bundle.glb'), icon('wood', 'products/timber_bundle.glb'),
  icon('ore', 'props/mana_crystal_node.glb'), icon('potion', 'products/potion_heal.glb'),
  icon('food', 'products/hot_stew_pot.glb'), icon('lantern', 'props/wooden_lantern.glb'),
  icon('ingot', 'products/ore_ingot_stack.glb', { env: 2 }), icon('pumpkin', 'products/crop_pumpkin_crate.glb'),
  icon('bread', 'products/bread_loaf_basket.glb'), { n: 'meat', rune: 'meat', w: 128, pitch: 20, yaw: 0 },
  icon('harvest', 'weapons/axe_woodcutter.glb', { yaw: 60 }), icon('town', 'facilities/fac_wind_mill.glb'),
  icon('house', 'buildings_tiers/house_lv3.glb'), icon('farm', 'buildings_tiers/farm_lv3.glb'),
  icon('garden', 'facilities/fac_herb_garden.glb'), icon('apothecary', 'facilities/fac_apothecary_shop.glb'),
  icon('restaurant', 'facilities/fac_restaurant.glb'), icon('smelter', 'buildings_tiers/workshop_lv5.glb'),
  icon('slime', 'monsters/slime_water.glb', { yaw: 25, pitch: 15 }),
  icon('boss', 'monsters/slime_black_crystal.glb', { yaw: 25, pitch: 15 }),
  icon('skeleton', 'monsters/skeleton_minion.glb', { head: .85, y: 1.45, yaw: 18, pitch: 4 }),
  ...[['sword', 'sword_black_crystal'], ['bow', 'bow_hunter'], ['staff', 'staff_nature_heal'], ['spear', 'spear_guard'],
    ['axe', 'axe_woodcutter'], ['hammer', 'warhammer_forge'], ['shield', 'shield_oak_crest'],
    ['fist', 'gauntlet_iron'], ['whip', 'whip_leather'], ['dagger', 'dagger_scout']]
    .map(([n, f]) => icon('weapon_' + n, `weapons/${f}.glb`, { yaw: 60 })),
  ...[...elements, 'copper', 'iron', 'mithril', 'orichalcum'].map(e => icon('ore_' + e, `ores/ore_${e}.glb`)),
  icon('goblin', 'catalog_d01/d01_07_goblin_war.glb', { head: .78, y: 1.22, yaw: 18, pitch: 4 }),
  icon('bat', 'catalog_d02/d02_07_bat_fiend.glb', { head: .9, y: 1.4, yaw: 18, pitch: 4 }),
  head('hero', '../characters_art/char_25_blonde_coat_hero', { head: 1.0, y: 1.55 }), head('lika', '../characters_art/char_29_lika', { head: 1.0, y: 1.55, pose: 'Idle_Rig' }),
  head('baru', '../characters_art/char_28_baru_and_dragon', { head: 1.2, y: 1.72 }), head('villager', '../characters_art/char_30_old_jack', { head: 1.0, y: 1.55, pose: 'Idle_Rig' }),
  head('chief', '../characters_art/char_04_village_chief_ram', { head: .95, y: 1.38 }), head('fio', '../characters_art/char_03_fio_fox_merchant', { head: .95, y: 1.4 }),
  head('sephia', '../characters_art/char_09_goddess_sephia', { head: .95, y: 1.4 }), head('ryan', '../characters_art/char_10_hero_ryan', { head: 1.05, y: 1.72 }),
  head('taxman', '../catalog_c01/c01_01_noble_m', { head: 1.0, y: 1.6, pose: 'Idle_Rig' }),
  { ...icon('face_slime', 'monsters/slime_water.glb', { yaw: 25, pitch: 15 }), w: 256 }, { ...icon('face_unknown', 'props/black_crystal_node.glb', { pitch: 12 }), w: 256 },
  { ...icon('face_beast', 'monsters/boss_black_crystal_beast.glb', { yaw: 30, pitch: 10 }), w: 256 },
  icon('stone', 'props/prop_rock_cluster.glb'), { n: 'sand', rune: 'sand', w: 128 }, { n: 'charcoal', rune: 'charcoal', w: 128 },
  ...['water', 'paw', 'scale'].map(e => ({ n: 'flag_' + e, rune: 'flag_' + e, w: 256, pitch: 0, yaw: 0 })),
  { n: 'great_scale', rune: 'great_scale', w: 512, pitch: 8, yaw: 0 },
  // The monster story.
  { ...icon('face_me_slime', 'catalog_d01/d01_02_slime_blue.glb', { yaw: 20, pitch: 12 }), w: 256 },
  head('me_goblin', '../characters_art/char_21_goblin_adventurer', { head: 1.0, y: 1.35 }), head('me_skeleton', '../monsters/skeleton_minion', { head: .95, y: 1.45 }),
  head('me_dragon', '../characters_art/char_22_baby_dragon', { head: .85, y: .8, pose: 'Idle_Dragon' }),
  head('gob', '../monsters/mob_goblin_lp', { head: .5, y: .8, pose: 'Idle_Rig' }), head('buddy', '../catalog_d01/d01_07_goblin_war', { head: 1.0, y: 1.4, pose: 'Idle_Rig' }),
  head('shaman', '../catalog_d01/d01_09_goblin_sham', { head: 1.05, y: 1.5, pose: 'Idle_Rig' }), head('hunter', '../catalog_a01/a01_03_hunter_m', { head: 1.0, y: 1.6, pose: 'Idle_Rig' }),
  head('envoy', '../catalog_d02/d02_10_gargoyle', { head: 1.2, y: 1.8, pose: 'Idle_Rig' }),
  ...['mushroom', 'fireberry', 'bitter_root'].map(n => ({ n, rune: n, w: 128, pitch: 15, yaw: 20 })), { n: 'flag_pot', rune: 'flag_pot', w: 256, pitch: 0, yaw: 0 },
  // The god's story.
  head('koyuki', '../characters_art/char_17_koyuki_miko', { head: .9, y: 1.32 }), head('noah', '../catalog_c01/c01_08_paladin', { head: 1.25, y: 1.6, pose: 'Idle_Rig' }),
  head('guru', '../characters_art/char_08_guru_goblin_elder', { head: 1.0, y: 1.42 }), head('mira', '../characters_art/char_16_mira_elf_chef', { head: .9, y: 1.22 }),
  ...['bamboo', 'flat_stone', 'water_grass'].map(n => ({ n, rune: n, w: 128, pitch: 15, yaw: 20 })), { n: 'flag_lamp', rune: 'flag_lamp', w: 256, pitch: 0, yaw: 0 },
  { n: 'face_me_lamp', rune: 'spirit', w: 256, pitch: 6, yaw: 0 },
  // The second chapter.
  head('turtle', '../catalog_f04/f04_02_tort_merch', { head: 1.0, y: 1.5, pose: 'Idle_Rig' }), head('cloak', '../catalog_f04/f04_09_crow_thief', { head: .95, y: 1.45, pose: 'Idle_Rig' }),
  head('mochi', '../monsters/mob_boar_lp', { head: .55, y: .55, yaw: 28, pose: 'Idle_Rig' }), head('youth', '../catalog_b03/b03_10_gunner', { head: 1.0, y: 1.5, pose: 'Idle_Rig' }),
  head('bandit', '../catalog_b03/b03_06_mercenary', { head: 1.0, y: 1.5, pose: 'Idle_Rig' }), head('hiel', '../characters_art/char_07_village_medic', { head: 1.0, y: 1.5 }),
  head('adventurer', '../catalog_b01/b01_01_swordsman', { head: 1.0, y: 1.5, pose: 'Idle_Rig' }), head('sisi', '../characters_art/char_06_sisi_arachne_compact', { head: .95, y: 1.45 }),
  head('alicia', '../characters_art/char_11_saintess_alicia', { head: .95, y: 1.4 }), head('trader', '../catalog_a02/a02_07_merchant', { head: 1.0, y: 1.5, pose: 'Idle_Rig' }),
  { ...icon('face_big_slime', 'catalog_d01/d01_05_slime_king.glb', { yaw: 20, pitch: 10 }), w: 256 }, head('big_goblin', '../catalog_d01/d01_10_goblin_king', { head: 1.05, y: 1.6, pose: 'Idle_Rig' }),
  head('big_skeleton', '../catalog_d02/d02_02_skel_knt', { head: 1.1, y: 1.65, pose: 'Idle_Rig' }), { ...icon('face_big_dragon', 'monsters/monster_adult_dragon.glb', { yaw: 25, pitch: 10 }), w: 256 },
  ...[['red', '02_fire'], ['blue', '03_ice'], ['violet', '04_storm']].map(([n, f]) => head('young_' + n, `../catalog_d03/d03_${f}_drg`, { head: .85, y: .95, pose: 'Idle_Rig' })),
  ...['big_leaf', 'beeswax', 'twine', 'honey', 'rush'].map(n => ({ n, rune: n, w: 128, pitch: 20, yaw: 20 })), { n: 'faith', rune: 'spirit', w: 128, pitch: 6, yaw: 0 },
  // The third chapter.
  head('stonefolk', '../catalog_a03/a03_08_father', { head: 1.0, y: 1.5, pose: 'Idle_Rig' }), head('sick', '../catalog_a03/a03_07_mother', { head: 1.0, y: 1.5, pose: 'Idle_Rig' }),
  head('oldtree', '../catalog_d02/d02_09_treant', { head: 1.3, y: 1.7, pose: 'Idle_Rig' }), head('bat', '../monsters/mob_bat_lp', { head: .7, y: .5, pose: 'Idle_Rig' }),
  ...['oldman', 'grum'].map(n => head(n, '../characters_art/char_12_demon_king_grum', { head: 1.35, y: 1.8 })),
  ...['straw', 'clay', 'salt', 'red_bean'].map(n => ({ n, rune: n, w: 128, pitch: 25, yaw: 20 })),
  // The fourth chapter.
  head('captain', '../catalog_b04/b04_01_captain', { head: 1.0, y: 1.5, pose: 'Idle_Rig' }), head('ichi', '../catalog_f04/f04_09_crow_thief', { head: .95, y: 1.45, pose: 'Idle_Rig' }),
  head('umbrella', '../characters_art/char_13_nameless', { head: 1.1, y: 1.55 }), head('shadow', '../characters_art/char_25_blonde_coat_hero', { head: 1.0, y: 1.55, shade: 0x6a4a9a }),
  // The fifth chapter.
  head('noble', '../catalog_c01/c01_02_noble_f', { head: 1.0, y: 1.5, pose: 'Idle_Rig' }), head('scholar', '../catalog_c01/c01_03_scholar', { head: 1.0, y: 1.5, pose: 'Idle_Rig' }),
  head('gladiator', '../catalog_b03/b03_07_gladiator', { head: 1.0, y: 1.6, pose: 'Idle_Rig' }), head('king', '../catalog_a03/a03_03_grandpa', { head: 1.1, y: 1.65, pose: 'Idle_Rig', crown: 2.2 }),
  head('pope', '../catalog_b02/b02_05_cleric', { head: 1.0, y: 1.5, pose: 'Idle_Rig' }), head('armor', '../catalog_c01/c01_08_paladin', { head: 1.25, y: 1.6, pose: 'Idle_Rig', paint: 0xeef2ff }),
  head('chef', '../catalog_e04/e04_06_pig_chef', { head: 1.1, y: 1.55, pose: 'Idle_Rig' }), head('ox', '../catalog_c04/c04_07_minotaur', { head: 1.2, y: 1.7, pose: 'Idle_Rig' }),
  head('serpent', '../catalog_c04/c04_05_lamia', { head: 1.0, y: 1.5, pose: 'Idle_Rig' }), head('owl', '../catalog_c04/c04_10_owlfolk', { head: 1.05, y: 1.5, pose: 'Idle_Rig' }),
  head('tiger', '../catalog_c03/c03_01_tiger', { head: 1.1, y: 1.6, pose: 'Idle_Rig' }), head('sentry', '../catalog_c01/c01_10_guard', { head: 1.0, y: 1.55, pose: 'Idle_Rig' }),
  head('dad', '../catalog_a02/a02_02_carpenter', { head: 1.0, y: 1.5, pose: 'Idle_Rig' }), head('mom', '../catalog_c01/c01_07_farm_wife', { head: 1.0, y: 1.5, pose: 'Idle_Rig' }),
  head('granny', '../catalog_a03/a03_02_granny', { head: 1.0, y: 1.45, pose: 'Idle_Rig' }), head('knight', '../catalog_b01/b01_02_knight', { head: 1.05, y: 1.6, pose: 'Idle_Rig' }),
  head('statue', '../catalog_b01/b01_02_knight', { head: 1.05, y: 1.6, pose: 'Idle_Rig', paint: 0x948f8a }),
  // The sixth chapter.
  head('soldier', '../catalog_b01/b01_03_lancer', { head: 1.0, y: 1.55, pose: 'Idle_Rig' }), head('guard', '../catalog_b01/b01_07_shield_guard', { head: 1.0, y: 1.55, pose: 'Idle_Rig' }),
  { n: 'face_frost', rune: 'frost', w: 256, yaw: 24, pitch: 8 },
  // The seventh chapter.
  { n: 'face_blank', rune: 'blank', w: 256, yaw: 14, pitch: 6 }, orb('blank', { rune: 'forgot' }),
  head('fishman', '../catalog_a01/a01_02_fisherman_m', { head: 1.0, y: 1.55, pose: 'Idle_Rig' }),
  ...['red', 'blue', 'violet'].map(c => head('grown_' + c, '../monsters/dragon_grown_' + c, { head: 1.05, y: 1.75, yaw: 8, pitch: 6, pose: 'Idle_Flap' })),
  // The last chapter.
  head('haru', '../characters_art/char_13_nameless', { head: 1.2, y: 1.6, umbrella: 0x59b4ff }), { n: 'face_stamp', rune: 'stamp', w: 256, yaw: 22, pitch: 12 },
  { n: 'face_cat', rune: 'cat', w: 256, yaw: 16, pitch: 8 }, ...['a', 'b', 'c'].map(e => ({ n: 'end_' + e, rune: 'end_' + e, w: 128, yaw: 25, pitch: e === 'b' ? 50 : 14 })),
].filter(j => !process.argv[2] || process.argv.slice(2).includes(j.n)); // names as arguments: only those
const browser = await chromium.launch({ args: ['--use-gl=swiftshader', '--enable-unsafe-swiftshader'] });
const page = await browser.newPage();
await page.goto(`http://127.0.0.1:${server.address().port}/page.html`);
await page.waitForFunction('window.ready');
fs.mkdirSync(out, { recursive: true });
for (const j of jobs) {
  const url = await page.evaluate(o => shot(o), j);
  fs.writeFileSync(path.join(out, j.n + '.png'), Buffer.from(url.split(',')[1], 'base64'));
}
// Sheets of 96 px pictures, one row for each entry of the outer list.
async function sheet(name, rows) {
  const url = await page.evaluate(async rows => {
    const c = Object.assign(document.createElement('canvas'), { width: rows[0].length * 96, height: rows.length * 96 });
    const g = c.getContext('2d');
    for (const [y, row] of rows.entries()) for (const [x, o] of row.entries()) {
      const i = new Image(); i.src = await shot({ w: 96, ...o }); await i.decode(); g.drawImage(i, x * 96, y * 96);
    }
    return c.toDataURL('image/png');
  }, rows);
  fs.writeFileSync(path.join(out, name + '.png'), Buffer.from(url.split(',')[1], 'base64'));
}
if (!process.argv[2]) await sheet('forged', elements.map(e => kinds.map(k => ({ p: `weapons_elem/${k}_${e}.glb`, yaw: 60 }))));
// Copper, iron, mithril, orichalcum; same order as Metal and Slot.
if (!process.argv[2]) await sheet('armor', ['#c8743f', '#8f99a5', '#9fd0ec', '#f2b030'].map(metal =>
[{ p: 'wear_helm' }, { p: 'wear_chest' }, { p: 'wear_pauldron_l', pair: 'wear_pauldron_r', gap: .12 }, { p: 'wear_boot_l', pair: 'wear_boot_r', gap: .2 }]
    .map(o => ({ ...o, p: `armor_wearable/${o.p}.glb`, pair: o.pair && `armor_wearable/${o.pair}.glb`, yaw: 25, pitch: 15, metal }))));
await browser.close(); server.close();
console.log(jobs.length, 'icons ->', out);
