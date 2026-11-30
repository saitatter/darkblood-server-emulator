"""Town GTargets (5124/5125/5126), gathering (2177/2178) and fishing (2523-2529)."""
import asyncio
import random
import struct
import unittest
from unittest.mock import PropertyMock, patch

from tests.common import ServerTestCase, create_request, lobby_flow
from darkblood.games.entities.items import UPDATE_OWNER, Item
from darkblood.games.game_data.life_skills import FISHING, GATHERING, MAKING, town_gtargets
from darkblood.games.handlers import life_skills as life_handlers
from darkblood.games.life_targets import LifeTargetState
from darkblood.games.network.messages import (
    ActKairoReq,
    ChangeGTargetNot,
    FishingProficiencyNot,
    FishingStartAck,
    FishingStartReq,
    FishingStopReq,
    GTargetListAck,
    NpcMakingKairoReq,
)
from darkblood.games.session import GameSession


async def enter_town(client, name, level=1, skills=None):
    await lobby_flow(client)
    client.send_event(2012, create_request(name))
    _, created = await client.expect_event(2013)
    char_id = struct.unpack_from('<Q', created, 10)[0]
    char = GameSession.store().get('OfflinePlayer', char_id)
    char['level'] = level
    char.setdefault('skills', {}).update(skills or {})
    client.send_event(2006, struct.pack('<iQ', 0x7fffffff, char_id))
    await client.expect_event(2007)
    client.send_event(5124, struct.pack('<i', 0x7fffffff))
    _, body = await client.expect_event(5125)
    return char, {t.target_uid: t.is_active for t in GTargetListAck.decode(body).targets}


class LifeTargetStateTest(unittest.TestCase):
    def test_town_targets_come_from_the_map_objects(self):
        act1 = town_gtargets()['Act1']
        kinds = {}
        for _, kind in act1:
            kinds[kind['kind']] = kinds.get(kind['kind'], 0) + 1
        self.assertEqual(kinds, {MAKING: 2, GATHERING: 152, FISHING: 8})
        fishing_ids = {kind['id'] for _, kind in act1 if kind['kind'] == FISHING}
        self.assertEqual(fishing_ids, {'Fish_ACT1_N0', 'Fish_ACT1_S1'})

    def test_quota_depletion_and_regeneration(self):
        state = LifeTargetState(rng=random.Random(7))
        states = {s.target_uid: s.is_active for s in state.states('Act1', now=0)}
        act1 = dict(town_gtargets()['Act1'])
        self.assertTrue(all(states[uid] for uid, kind in act1.items() if kind['kind'] in (FISHING, MAKING)))
        mines = [uid for uid, kind in act1.items() if kind['id'] == 'G1mscA01n0']
        active = [uid for uid in mines if states[uid]]
        self.assertEqual(len(active), 9)  # ceil(EnableRate 0.1 * 82)

        node = active[0]
        self.assertEqual(state.deplete('Act1', node, now=10).is_active, False)
        self.assertIsNone(state.deplete('Act1', node, now=11))  # already collected
        self.assertEqual(state.regenerate(now=30), {})           # RegenSecond 60 not reached
        regenerated = {}
        for now in range(70, 2000, 60):
            for square, changes in state.regenerate(now=now).items():
                regenerated.setdefault(square, []).extend(changes)
            if regenerated:
                break
        returned = [s.target_uid for s in regenerated.get('Act1', [])]
        self.assertTrue(returned and all(s.is_active for s in regenerated['Act1']))
        self.assertEqual(sum(state.is_active('Act1', uid) for uid in mines), 9)


    def test_respawn_time_multiplier_scales_regen_second(self):
        def first_return(multiplier):
            rate = {'gather_respawn_time': multiplier}
            with patch('darkblood.core.options.number', side_effect=lambda key: rate.get(key, 1.0)):
                state = LifeTargetState(rng=random.Random(7))
                states = {s.target_uid: s.is_active for s in state.states('Act1', now=0)}
                node = next(uid for uid, kind in dict(town_gtargets()['Act1']).items()
                            if kind['id'] == 'G1mscA01n0' and states[uid])
                state.deplete('Act1', node, now=1)
                for now in range(2, 2000):
                    if state.regenerate(now=now):
                        return now
            return None

        self.assertGreaterEqual(first_return(1.0), 60)   # RegenSecond 60
        self.assertLess(first_return(0.1), 60)           # 6 s checks
        self.assertGreaterEqual(first_return(0.1), 6)

class LifeSkillsFlowTest(ServerTestCase):
    def test_town_load_lists_every_target(self):
        async def scenario(client):
            _, states = await enter_town(client, 'NodeWatcher')
            act1 = dict(town_gtargets()['Act1'])
            self.assertEqual(set(states), set(act1))
            self.assertTrue(all(states[uid] for uid, kind in act1.items() if kind['kind'] == FISHING))
            self.assertTrue(any(states[uid] for uid, kind in act1.items() if kind['kind'] == GATHERING))
            self.assertFalse(all(states[uid] for uid, kind in act1.items() if kind['kind'] == GATHERING))

        self.run_async(self.with_server(scenario))

    def test_gathering_yields_items_proficiency_and_depletes_the_node(self):
        async def scenario(client):
            char, states = await enter_town(client, 'RockMiner', level=20, skills={'9007': 1})
            act1 = dict(town_gtargets()['Act1'])
            node = next(uid for uid, kind in act1.items() if kind['id'] == 'G1mscA01n0' and states[uid])
            request = ActKairoReq(kairo_id='ge00001', param=node).encode()

            client.send_event(2177, request)
            _, body = await client.expect_event(2178)
            self.assertEqual(struct.unpack_from('<i', body)[0], 0)
            kairo_id = 'ge00001'.encode('utf-16le')
            self.assertIn(kairo_id, body)
            flags_at = body.index(kairo_id) + len(kairo_id)
            proficiency_changed, _jackpot, proficiency = struct.unpack_from('<??f', body, flags_at)
            self.assertTrue(proficiency_changed)
            self.assertAlmostEqual(proficiency, 0.2666666667, places=5)
            ore = next(item for item in char['items'] if item['code'] == 'IMnr20N')
            self.assertIn(Item(owner=UPDATE_OWNER, **ore).encode(), body)
            self.assertAlmostEqual(char['proficiencies'][0], 0.2666666667, places=5)
            _, change = await client.expect_event(5126)
            self.assertEqual([(t.target_uid, t.is_active) for t in ChangeGTargetNot.decode(change).targets],
                             [(node, False)])

            client.send_event(2177, request)
            _, again = await client.expect_event(2178)
            self.assertEqual(struct.unpack_from('<i', again)[0], life_handlers.GATHERING_COLLECTED)

        self.run_async(self.with_server(scenario))

    def test_life_proficiency_rate_multiplies_the_gain(self):
        async def scenario(client):
            char, states = await enter_town(client, 'FastMiner', level=20, skills={'9007': 1})
            node = next(uid for uid, kind in dict(town_gtargets()['Act1']).items()
                        if kind['id'] == 'G1mscA01n0' and states[uid])
            rate = {'life_proficiency_rate': 3.0}
            with patch('darkblood.core.options.number', side_effect=lambda key: rate.get(key, 1.0)):
                client.send_event(2177, ActKairoReq(kairo_id='ge00001', param=node).encode())
                _, body = await client.expect_event(2178)
            self.assertEqual(struct.unpack_from('<i', body)[0], 0)
            self.assertAlmostEqual(char['proficiencies'][0], 0.8, places=5)  # 3 x 0.2667

        self.run_async(self.with_server(scenario))

    def _crafter(self, char, gold=100000, proficiency=None, items=()):
        bag = next(b['bag_id'] for b in char['bags'] if b['bag_id'] != 1)
        char['gold'] = gold
        if proficiency:
            profs = [0.0] * 10
            for ptype, value in proficiency.items():
                profs[ptype] = value
            char['proficiencies'] = profs
        char['items'] = [dict(code=code, uid=100 + n, container=bag, slot=n, **({'count': count} if count > 1 else {}))
                         for n, (code, count) in enumerate(items)]
        GameSession.store().save()
        return bag

    def test_crafting_consumes_materials_and_ar_and_yields_the_recipe_item(self):
        """2177 with a DictKairo:LoadMaking id (sender 0x00727551) -> 2178, Kairo kind 1."""
        async def scenario(client):
            char, _ = await enter_town(client, 'Smith', level=20, skills={'9000': 1, '10032': 1})
            materials = [('IMai20N', 5), ('IMaia0007', 3), ('ISuba0002', 3), ('IGema0000', 2)]
            self._crafter(char, proficiency={2: 50.0}, items=materials[:3])

            client.send_event(2177, ActKairoReq(kairo_id='Wmake33_Info').encode())
            _, body = await client.expect_event(2178)
            self.assertEqual(struct.unpack_from('<i', body)[0], 12)   # IGema0000 missing
            self.assertEqual(char['gold'], 100000)

            bag = self._crafter(char, proficiency={2: 50.0}, items=materials)
            client.send_event(2177, ActKairoReq(kairo_id='Wmake33_Info').encode())
            _, body = await client.expect_event(2178)
            self.assertEqual(struct.unpack_from('<i', body)[0], 0)
            kairo_id = 'Wmake33_Info'.encode('utf-16le')
            flags_at = body.index(kairo_id) + len(kairo_id)
            success, _jackpot, proficiency = struct.unpack_from('<??f', body, flags_at)
            self.assertTrue(success)                                   # +0x1C: GAME_299 crafted
            self.assertAlmostEqual(proficiency, 51.395, places=3)
            self.assertEqual(char['gold'], 100000 - 12900)
            self.assertEqual(sorted((i['code'], i.get('count', 1)) for i in char['items']),
                             [('IMai20N', 1), ('Wlsww0052', 1)])
            # A used-up stack is sent with count 0 (deleted cell).
            self.assertIn(Item(owner=UPDATE_OWNER, code='IGema0000', uid=103, container=bag,
                               slot=3, count=0).encode(), body)

            # AR below BuyPrice, and proficiency below ReqProficiency, are refused.
            self._crafter(char, gold=100, proficiency={2: 50.0}, items=materials)
            client.send_event(2177, ActKairoReq(kairo_id='Wmake33_Info').encode())
            _, body = await client.expect_event(2178)
            self.assertEqual(struct.unpack_from('<i', body)[0], 168)  # NOT_ENOUGH_AR
            self._crafter(char, proficiency={2: 10.0}, items=materials)
            client.send_event(2177, ActKairoReq(kairo_id='Wmake33_Info').encode())
            _, body = await client.expect_event(2178)
            self.assertEqual(struct.unpack_from('<i', body)[0], 12)

        self.run_async(self.with_server(scenario))

    def test_crafting_uses_a_cell_freed_by_one_of_several_material_stacks(self):
        from darkblood.player_management.characters import free_cells

        async def scenario(client):
            char, _ = await enter_town(client, 'FullBagSmith', level=20, skills={'9000': 1, '10032': 1})
            materials = [('IMai20N', 1), ('IMai20N', 4), ('IMaia0007', 4), ('ISuba0002', 4), ('IGema0000', 3)]
            bag = self._crafter(char, proficiency={2: 50.0}, items=materials)
            for container, slot in free_cells(char):
                char['items'].append(dict(code='Ihppa0000', container=container, slot=slot, uid=1000 + slot))
            self.assertFalse(free_cells(char))
            client.send_event(2177, ActKairoReq(kairo_id='Wmake33_Info').encode())
            _, body = await client.expect_event(2178)
            self.assertEqual(struct.unpack_from('<i', body)[0], 0)
            product = next(item for item in char['items'] if item['code'] == 'Wlsww0052')
            self.assertEqual((product['container'], product['slot']), (bag, 0))
            self.assertEqual(sum(item.get('count', 1) for item in char['items'] if item['code'] == 'IMai20N'), 1)

        self.run_async(self.with_server(scenario))

    def test_failed_craft_gives_a_fail_item_and_fail_proficiency(self):
        class Rolls:
            def __init__(self, values):
                self.values = list(values)

            def random(self):
                return self.values.pop(0)

        async def scenario(client):
            char, _ = await enter_town(client, 'Alchemist', level=20, skills={'9003': 1, '16000': 1})
            self._crafter(char, proficiency={5: 20.0}, items=[('IMai20Na', 1), ('ILqd20N', 2)])
            # SuccessRate 0.9: 0.95 fails; FailIN has five 0.2 weights, 0.5 picks the third.
            with patch.object(life_handlers.LifeSkillHandlers, 'rng', new_callable=PropertyMock,
                              return_value=Rolls([0.95, 0.5])):
                client.send_event(2496, NpcMakingKairoReq(kairo_id='Pmake1_Info').encode())
                _, body = await client.expect_event(2497)
            self.assertEqual(struct.unpack_from('<i', body)[0], 0)
            kairo_id = 'Pmake1_Info'.encode('utf-16le')
            success, _, _ = struct.unpack_from('<??f', body, body.index(kairo_id) + len(kairo_id))
            self.assertFalse(success)                                  # GAME_300 "Failed ... acquired %s"
            self.assertEqual([i['code'] for i in char['items']], ['IpotS240'])
            self.assertAlmostEqual(char['proficiencies'][5], 20.125, places=4)
            _, note = await client.expect_event(2529)
            msg = FishingProficiencyNot.decode(note)
            self.assertEqual(msg.proficiency_type, 5)
            self.assertAlmostEqual(msg.proficiency, 20.125, places=3)

        self.run_async(self.with_server(scenario))

    def test_profession_and_recipe_learning_follow_the_dict_requirements(self):
        from darkblood.games.network.messages import LearnSkillReq

        async def scenario(client):
            char, _ = await enter_town(client, 'Apprentice', level=20, skills={'9000': 1})
            char['gold'] = 10 ** 9
            char['proficiencies'] = [0.0, 0.0, 150.0] + [0.0] * 7

            # Weapon Making level 2: DemandLv 30, DemandProficiency 200.
            client.send_event(2050, LearnSkillReq(skill_index=9000, level=2).encode())
            _, ack = await client.expect_event(2051)
            self.assertNotEqual(struct.unpack_from('<i', ack)[0], 0)
            char['level'] = 30
            client.send_event(2050, LearnSkillReq(skill_index=9000, level=2).encode())
            _, ack = await client.expect_event(2051)
            self.assertNotEqual(struct.unpack_from('<i', ack)[0], 0)   # 150 < 200
            char['proficiencies'][2] = 200.0
            client.send_event(2050, LearnSkillReq(skill_index=9000, level=2).encode())
            _, ack = await client.expect_event(2051)
            self.assertEqual(struct.unpack_from('<i', ack)[0], 0)

            # Recipe Wmake33 (10032) needs Weapon Making level 1 (DemandSkill spnw19301).
            del char['skills']['9000']
            client.send_event(2050, LearnSkillReq(skill_index=10032, level=1).encode())
            _, ack = await client.expect_event(2051)
            self.assertNotEqual(struct.unpack_from('<i', ack)[0], 0)
            char['skills']['9000'] = 1
            client.send_event(2050, LearnSkillReq(skill_index=10032, level=1).encode())
            _, ack = await client.expect_event(2051)
            self.assertEqual(struct.unpack_from('<i', ack)[0], 0)
            self.assertEqual(char['skills']['10032'], 1)

            # 2384 resetting Weapon Making (proficiency 2) drops the profession and its recipes.
            from darkblood.games.network.messages import InitProficiencyReq
            client.send_event(2384, InitProficiencyReq(item_uid=0, pf_index=2).encode())
            _, ack = await client.expect_event(2385)
            self.assertEqual(struct.unpack_from('<i', ack)[0], 0)
            self.assertNotIn('9000', char['skills'])
            self.assertNotIn('10032', char['skills'])
            self.assertEqual(char['proficiencies'][2], 0.0)

        self.run_async(self.with_server(scenario))

    def test_gathering_requires_the_life_skill(self):
        async def scenario(client):
            _, states = await enter_town(client, 'NoPickaxe', level=20)
            act1 = dict(town_gtargets()['Act1'])
            node = next(uid for uid, kind in act1.items() if kind['id'] == 'G1mscA01n0' and states[uid])
            client.send_event(2177, ActKairoReq(kairo_id='ge00001', param=node).encode())
            _, body = await client.expect_event(2178)
            self.assertEqual(struct.unpack_from('<i', body)[0], 12)  # INVALID_STATE: Mining not learned

        self.run_async(self.with_server(scenario))

    def test_fishing_ignores_depot_bait(self):
        from darkblood.core.hashing import jhash
        from darkblood.games.entities.items import DEPOT_CONTAINER

        async def scenario(client):
            char, _ = await enter_town(client, 'DepotAngler', level=10)
            stored = dict(code='ILurN1', uid=7710, container=DEPOT_CONTAINER, slot=0, count=5)
            char['items'].append(stored)
            request = FishingStartReq(fishing_hole_id='Fish_ACT1_N0', bait_item_id=jhash('ILurN1')).encode()
            client.send_event(2523, request)
            _, refused = await client.expect_event(2524)
            self.assertEqual(FishingStartAck.decode(refused).result, life_handlers.FISHING_NEED_BAIT)

            carried = dict(code='ILurN1', uid=7711, container=3, slot=0, count=1)
            char['items'].append(carried)
            with patch.object(life_handlers, 'FISHING_TIME_SCALE', 0.001), \
                 patch.object(life_handlers.LifeSkillHandlers, '_roll_catch', return_value=None):
                client.send_event(2523, request)
                _, start = await client.expect_event(2524)
                self.assertEqual(FishingStartAck.decode(start).result, 0)
                await client.expect_event(2527)
                await client.expect_event(2528)
            self.assertIn(stored, char['items'])
            self.assertEqual(stored['count'], 5)
            self.assertNotIn(carried, char['items'])

        self.run_async(self.with_server(scenario))

    def test_fishing_loop_casts_until_the_bait_runs_out(self):
        """Live: one 2523 with the Bait slot's ItemID; the server keeps casting (2527 per cast)."""
        from darkblood.core.hashing import jhash

        async def scenario(client):
            char, _ = await enter_town(client, 'PierAngler', level=10)
            char['items'].append(dict(code='ILurS3', uid=7700, container=3, slot=20, count=2))
            request = FishingStartReq(fishing_hole_id='Fish_ACT1_N0', hole_hash=jhash('Fish_ACT1_N0'),
                                      bait_item_id=jhash('ILurS3'))
            catches = iter([('INfiN8', 1), None])
            with patch.object(life_handlers, 'FISHING_TIME_SCALE', 0.001),                     patch.object(life_handlers.LifeSkillHandlers, '_roll_catch', side_effect=lambda kairo: next(catches)):
                client.send_event(2523, request.encode())
                _, start = await client.expect_event(2524)
                self.assertEqual(FishingStartAck.decode(start).result, 0)
                _, first = await client.expect_event(2527)
                _, second = await client.expect_event(2527)
                _, stopped = await client.expect_event(2528)
            self.assertEqual(struct.unpack_from('<i', first)[0], 0)
            fish = next(item for item in char['items'] if item['code'] == 'INfiN8')
            self.assertIn(Item(owner=UPDATE_OWNER, **fish).encode(), first)
            self.assertEqual(char.get('proficiencies', [0.0] * 10)[9], 0.0)  # a catch adds no proficiency
            self.assertEqual(struct.unpack_from('<i', second)[0], life_handlers.FISHING_NOTHING)
            self.assertIn(Item(owner=UPDATE_OWNER, code='ILurS3', uid=7700, container=3, slot=20, count=0).encode(),
                          second)  # a miss still carries the bait update
            self.assertEqual(struct.unpack_from('<i', stopped)[0], life_handlers.FISHING_NEED_BAIT)
            self.assertFalse(any(item['code'] == 'ILurS3' for item in char['items']))

        self.run_async(self.with_server(scenario))

    def test_catch_can_use_the_last_bait_cell(self):
        from darkblood.core.hashing import jhash
        from darkblood.games.network import results
        from darkblood.player_management.characters import add_reward_items, free_cells

        async def scenario(client):
            char, _ = await enter_town(client, 'FullBagAngler', level=10)
            free = len(free_cells(char))
            bait, *_ = add_reward_items(char, [('ILurN1', 2)] + [('Ihppa0001', 1)] * (free - 1))
            self.assertFalse(free_cells(char))
            request = FishingStartReq(fishing_hole_id='Fish_ACT1_N0', bait_item_id=jhash('ILurN1')).encode()
            with patch.object(life_handlers, 'FISHING_TIME_SCALE', 0.001), \
                 patch.object(life_handlers.LifeSkillHandlers, '_roll_catch', return_value=('INfiN8', 1)):
                client.send_event(2523, request)
                await client.expect_event(2524)
                _, full = await client.expect_event(2528)
                self.assertEqual(struct.unpack_from('<i', full)[0], results.INVEN_FULL)
                self.assertEqual(bait['count'], 2)

                bait['count'] = 1
                client.send_event(2523, request)
                await client.expect_event(2524)
                _, stopped = await client.expect_event(2528)
                self.assertEqual(struct.unpack_from('<i', stopped)[0], life_handlers.FISHING_NEED_BAIT)
                fish = next(item for item in char['items'] if item['code'] == 'INfiN8')
                self.assertEqual((fish['container'], fish['slot']), (bait['container'], bait['slot']))
                self.assertNotIn(bait, char['items'])

        self.run_async(self.with_server(scenario))

    def test_fishing_proficiency_items_raise_the_total(self):
        """Type 46: "Increases the proficiency of the fisher by N when used"; 2529 carries the total."""
        from darkblood.games.network.messages import UseItemReq

        async def scenario(client):
            char, _ = await enter_town(client, 'ShrimpEater', level=10)
            char['items'] += [dict(code='ISfiS21', uid=7800, container=3, slot=22, count=1),   # Starfish +2
                              dict(code='ISfiS20', uid=7801, container=3, slot=23, count=3)]   # Red Shrimp +1
            totals = []
            for uid, count in ((7800, 1), (7801, 2)):
                client.send_event(2038, UseItemReq(item_uid=uid, use_count=count).encode())
                _, used = await client.expect_event(2039)
                self.assertEqual(struct.unpack_from('<i', used)[0], 0)
                _, prof = await client.expect_event(2529)
                notice = FishingProficiencyNot.decode(prof)
                totals.append((notice.proficiency_type, notice.proficiency))
            self.assertEqual(totals, [(9, 2.0), (9, 4.0)])
            self.assertEqual(char['proficiencies'][9], 4.0)

            char['proficiencies'][9] = 199.0  # Fishing Lv1 MaxProficiency is 200
            char['items'].append(dict(code='ISfiS23', uid=7802, container=3, slot=24, count=1))  # +8
            client.send_event(2038, UseItemReq(item_uid=7802, use_count=1).encode())
            await client.expect_event(2039)
            _, capped = await client.expect_event(2529)
            self.assertEqual(FishingProficiencyNot.decode(capped).proficiency, 200.0)

            from darkblood.games.network import results
            shrimp = next(item for item in char['items'] if item['uid'] == 7801)
            client.send_event(2038, UseItemReq(item_uid=shrimp['uid'], use_count=1).encode())
            _, refused = await client.expect_event(2039)
            self.assertEqual(struct.unpack_from('<i', refused)[0], results.INVALID_STATE)
            self.assertEqual(shrimp['count'], 1)
            self.assertIn(shrimp, char['items'])

        self.run_async(self.with_server(scenario))

    def test_fishing_proficiency_uses_the_quantity_remaining_in_the_stack(self):
        from darkblood.games.network.messages import UseItemReq

        async def scenario(client):
            char, _ = await enter_town(client, 'ShrimpStack', level=10)
            char['items'].append(dict(code='ISfiS20', uid=7820, container=3, slot=0, count=2))
            client.send_event(2038, UseItemReq(item_uid=7820, use_count=3).encode())
            _, used = await client.expect_event(2039)
            self.assertEqual(struct.unpack_from('<i', used)[0], 0)
            _, prof = await client.expect_event(2529)
            self.assertEqual(FishingProficiencyNot.decode(prof).proficiency, 2.0)
            self.assertFalse(any(item['uid'] == 7820 for item in char['items']))

        self.run_async(self.with_server(scenario))

    def test_cast_time_is_max_time_minus_the_bait_reduction(self):
        handlers = life_handlers.LifeSkillHandlers.__new__(life_handlers.LifeSkillHandlers)
        kairo = {'max_time': 60}
        self.assertEqual(handlers.cast_seconds(kairo, {'code': 'ILurN1'}), 60)  # "reduced by 0 s"
        self.assertEqual(handlers.cast_seconds(kairo, {'code': 'ILurS4'}), 30)

    def test_pending_fishing_stops_when_changing_layers(self):
        from darkblood.core.hashing import jhash
        from darkblood.games.entities.character import layer_net_id

        async def scenario(client):
            char, _ = await enter_town(client, 'MovingAngler', level=10)
            bait = dict(code='ILurN1', uid=7712, container=3, slot=0, count=2)
            char['items'].append(bait)
            request = FishingStartReq(fishing_hole_id='Fish_ACT1_N0', bait_item_id=jhash('ILurN1')).encode()
            with patch.object(life_handlers, 'FISHING_TIME_SCALE', 0.005), \
                 patch.object(life_handlers.LifeSkillHandlers, '_roll_catch', return_value=None):
                client.send_event(2523, request)
                _, start = await client.expect_event(2524)
                self.assertEqual(FishingStartAck.decode(start).result, 0)
                client.send_event(5030, struct.pack('<iQ?', 0x7fffffff, layer_net_id('Act1', 4), False))
                _, moved = await client.expect_event(5031)
                self.assertEqual(struct.unpack_from('<i', moved)[0], 0)
                with self.assertRaises(asyncio.TimeoutError):
                    await asyncio.wait_for(client.expect_event(2527), 0.65)
            self.assertEqual(bait['count'], 2)

        self.run_async(self.with_server(scenario))

    def test_fishing_refusals_and_stop(self):
        from darkblood.core.hashing import jhash

        async def scenario(client):
            char, _ = await enter_town(client, 'ShoreNovice', level=5)
            char['items'].append(dict(code='ILurN1', uid=7701, container=3, slot=21, count=5))
            request = FishingStartReq(fishing_hole_id='Fish_ACT1_N0', bait_item_id=jhash('ILurN1')).encode()
            client.send_event(2523, request)
            _, low = await client.expect_event(2524)
            self.assertEqual(FishingStartAck.decode(low).result, 12)  # DemandLv 10

            char['level'] = 10
            client.send_event(2523, FishingStartReq(fishing_hole_id='Fish_ACT1_N0', bait_item_id=12345).encode())
            _, no_bait = await client.expect_event(2524)
            self.assertEqual(FishingStartAck.decode(no_bait).result, life_handlers.FISHING_NEED_BAIT)

            with patch.object(life_handlers, 'FISHING_TIME_SCALE', 0.005):  # 0.3 s casts
                client.send_event(2523, request)
                await client.expect_event(2524)
                client.send_event(2525, FishingStopReq().encode())
                await client.expect_event(2526)
                with self.assertRaises(asyncio.TimeoutError):
                    await asyncio.wait_for(client.expect_event(2527), 0.6)
            self.assertEqual(next(i for i in char['items'] if i['uid'] == 7701)['count'], 5)

        self.run_async(self.with_server(scenario))

    def test_fishing_permit_unlocks_special_hole_and_accumulates_time(self):
        from darkblood.core.hashing import jhash
        from darkblood.games.network.messages import (
            FishingLicenseChangeNot, FishingLicenseExpireNot, UseItemReq,
        )

        async def scenario(client):
            char, _ = await enter_town(client, 'PermitAngler', level=25)
            char['skills']['9009'] = 1
            char['proficiencies'] = [0.0] * 10
            char['proficiencies'][9] = 250.0
            char['items'].append(dict(code='ILurN1', uid=7801, container=3, slot=0, count=5))
            char['items'].append(dict(code='ILicR5', uid=7802, container=3, slot=1, count=2))
            GameSession.store().save_char('OfflinePlayer', char['id'])

            # Special hole Fish_ACT1_S1 requires ILicR5 permit.
            start_req = FishingStartReq(fishing_hole_id='Fish_ACT1_S1', bait_item_id=jhash('ILurN1')).encode()
            client.send_event(2523, start_req)
            _, refused = await client.expect_event(2524)
            self.assertEqual(FishingStartAck.decode(refused).result, 12)

            # Use one ILicR5 -> 2541 FishingLicenseChangeNot (~30 min).
            client.send_event(2038, UseItemReq(item_uid=7802, use_count=1).encode())
            await client.expect_event(2039)
            _, lic1_raw = await client.expect_event(2541)
            lic1 = FishingLicenseChangeNot.decode(lic1_raw)
            self.assertEqual(lic1.result, 0)
            self.assertEqual(lic1.fishing_hole_id, life_handlers._i32_hash('Fish_ACT1_S1'))
            self.assertEqual(lic1.item_id, life_handlers._i32_hash('ILicR5'))
            self.assertGreater(lic1.remain_time, 1_700_000)

            # Using a second ILicR5 accumulates time (~60 min).
            client.send_event(2038, UseItemReq(item_uid=7802, use_count=1).encode())
            await client.expect_event(2039)
            _, lic2_raw = await client.expect_event(2541)
            lic2 = FishingLicenseChangeNot.decode(lic2_raw)
            self.assertGreater(lic2.remain_time, 3_500_000)

            # Re-requesting town targets (5124) pushes active licenses (2541).
            client.send_event(5124)
            await client.expect_event(5125)
            _, synced_raw = await client.expect_event(2541)
            self.assertEqual(FishingLicenseChangeNot.decode(synced_raw).fishing_hole_id,
                             life_handlers._i32_hash('Fish_ACT1_S1'))

            # Expire the permit after a cast has begun and before it can finish.
            cast_started = asyncio.Event()

            def cast_seconds(kairo, bait):
                cast_started.set()
                return 0.1

            items_before_cast = [item.copy() for item in char['items']]
            with patch.object(life_handlers.LifeSkillHandlers, 'cast_seconds', side_effect=cast_seconds), \
                 patch.object(life_handlers.LifeSkillHandlers, '_roll_catch', return_value=None) as roll_catch:
                client.send_event(2523, start_req)
                _, started = await client.expect_event(2524)
                self.assertEqual(FishingStartAck.decode(started).result, 0)
                await asyncio.wait_for(cast_started.wait(), 1)
                char['fishing_licenses']['Fish_ACT1_S1']['expires_at'] = 0.0
                _, expired_raw = await client.expect_event(2542)
                self.assertEqual(FishingLicenseExpireNot.decode(expired_raw).expire_fishing_hole_id,
                                 life_handlers._i32_hash('Fish_ACT1_S1'))
                roll_catch.assert_not_called()
            self.assertEqual(char['items'], items_before_cast)
            self.assertNotIn('Fish_ACT1_S1', char['fishing_licenses'])

        self.run_async(self.with_server(scenario))

    def test_fishing_boost_item_consumes_boost_and_rolls_add_group(self):
        from darkblood.core.hashing import jhash

        async def scenario(client):
            char, _ = await enter_town(client, 'BoostAngler', level=15)
            bait = dict(code='ILurN1', uid=7901, container=3, slot=0, count=1)
            boost = dict(code='IMaia0007', uid=7902, container=3, slot=1, count=2)
            char['items'].extend([bait, boost])
            GameSession.store().save_char('OfflinePlayer', char['id'])

            boost_hash = life_handlers._i32_hash('IMaia0007')
            req = FishingStartReq(
                fishing_hole_id='Fish_ACT1_N0',
                bait_item_id=jhash('ILurN1'),
                boost_item_id=boost_hash,
            ).encode()
            with patch.object(life_handlers, 'FISHING_TIME_SCALE', 0.001), \
                 patch.object(life_handlers.LifeSkillHandlers, '_roll_catch', return_value=('INfiN8', 1)), \
                 patch.object(life_handlers.LifeSkillHandlers, '_roll_group', return_value=('ISfiS20', 1)), \
                 patch.object(life_handlers.Random, 'random', return_value=0.0):
                client.send_event(2523, req)
                _, started = await client.expect_event(2524)
                self.assertEqual(FishingStartAck.decode(started).result, 0)
                _, res = await client.expect_event(2527)
                self.assertEqual(struct.unpack_from('<i', res)[0], 0)
                await client.expect_event(2528)  # bait ran out after 1 cast

            codes = [i['code'] for i in char['items']]
            self.assertIn('INfiN8', codes)
            self.assertIn('ISfiS20', codes)
            self.assertEqual(next(i for i in char['items'] if i['uid'] == 7902)['count'], 1)

        self.run_async(self.with_server(scenario))

    def test_skill_formulas_and_damage_estimation(self):
        from darkblood.games.game_data import progression

        formula = progression.skill_formula(5, 1)
        self.assertIsNotNone(formula)
        assert formula is not None
        self.assertEqual(formula['skill_type'], 'a')
        self.assertEqual(formula['cooldown'], 7.0)
        self.assertEqual(formula['mp_cost'], 2)
        self.assertAlmostEqual(formula['atk_rate'], 0.8, places=3)
        self.assertAlmostEqual(progression.estimate_skill_damage(5, 1, 100.0), 100.0 * 0.8 + formula['atk_add'], places=3)

if __name__ == '__main__':
    unittest.main()
