"""Comprehensive test suite for Pet, Mount and Taming subsystem."""
import struct
import unittest

from tests.common import ServerTestCase, create_request, lobby_flow
from darkblood.games import session
from darkblood.games.network.messages.pets import (
    PetCreateAck,
    PetCreateReq,
    PetDeleteAck,
    PetDeleteReq,
    PetEatNormalAck,
    PetEatNormalReq,
    PetEvolutionAck,
    PetEvolutionReq,
    PetLoadAck,
    PetLoadReq,
    PetNickChangeAck,
    PetNickChangeReq,
    PetReleaseSummonAck,
    PetReleaseSummonReq,
    PetReplaceAck,
    PetReplaceReq,
    PetSaveAck,
    PetSaveReq,
    PetSummonAck,
    PetSummonReq,
    RidingGetListAck,
    RidingGetListReq,
    RidingRideObjectAck,
    RidingRideObjectReq,
    TameingMonsterDeleteReq,
    TameingMonsterInsertReq,
    TamingMonsterDeleteAck,
    TamingMonsterInsertAck,
)


class PetsWireMessagesTest(unittest.TestCase):
    """Wire encoding and decoding tests for pet and mount messages."""

    def test_taming_messages_encoding_and_decoding(self):
        # 2348: Insert req
        req_insert = TameingMonsterInsertReq(monster_id=101, slot=2)
        encoded_ins = req_insert.encode()
        decoded_ins = TameingMonsterInsertReq.decode(encoded_ins)
        self.assertEqual(decoded_ins.monster_id, 101)
        self.assertEqual(decoded_ins.slot, 2)

        # 2349: Insert ack
        ack_insert = TamingMonsterInsertAck(result=0).encode()
        self.assertEqual(ack_insert, b'\x00\x00\x00\x00\x10\x80')  # empty vector: element layout unknown

        # 2350: Delete req
        req_del = TameingMonsterDeleteReq(monster_id=101, slot=2)
        encoded_del = req_del.encode()
        decoded_del = TameingMonsterDeleteReq.decode(encoded_del)
        self.assertEqual(decoded_del.monster_id, 101)
        self.assertEqual(decoded_del.slot, 2)

        # 2351: Delete ack
        ack_del = TamingMonsterDeleteAck(result=0, monster_id=2).encode()
        self.assertEqual(struct.unpack_from('<I', ack_del, 0)[0], 0)
        self.assertEqual(struct.unpack_from('<i', ack_del, -4)[0], 2)

    def test_riding_messages_encoding_and_decoding(self):
        # 2434: Get list req
        req_list = RidingGetListReq()
        self.assertEqual(req_list.encode(), b'\xff\xff\xff\x7f')
        self.assertIsInstance(RidingGetListReq.decode(b''), RidingGetListReq)  # header is optional

        # 2435: Get list ack
        ack_list = RidingGetListAck(result=0).encode()
        self.assertEqual(struct.unpack_from('<I', ack_list, 0)[0], 0)
        self.assertEqual(ack_list[4], 0x17)  # tag 0x17 container map

        # 2437: Ride object req
        req_ride = RidingRideObjectReq(ride_object_id=5)
        encoded_ride = req_ride.encode()
        decoded_ride = RidingRideObjectReq.decode(encoded_ride)
        self.assertEqual(decoded_ride.ride_object_id, 5)

        # 2438: Ride object ack
        ack_ride = RidingRideObjectAck(result=0, ride_object_id=5).encode()
        decoded_ack_ride = RidingRideObjectAck.decode(ack_ride)
        self.assertEqual(decoded_ack_ride.result, 0)
        self.assertEqual(decoded_ack_ride.ride_object_id, 5)

    def test_pet_lifecycle_messages_encoding_and_decoding(self):
        # 2464 / 2465: Create (vecItem >> nItemID >> jNewPetInfo 0x00A52CF0)
        from darkblood.games.network.messages.pets import PetInfo
        req_create = PetCreateReq(pet_uid=42)
        self.assertEqual(PetCreateReq.decode(req_create.encode()).pet_uid, 42)
        ack_create = PetCreateAck(
            result=0, items=[], item_id=0x12345678,
            pet=PetInfo(pet_uid=42, pet_id=0xAABBCCDD, level=1, satiety=100, name='Pet', slot=-1),
        ).encode()
        self.assertEqual(ack_create[:10], b'\x00\x00\x00\x00\x10\x80\x78\x56\x34\x12')
        # PetInfo starts with empty dye array (0x80), then i64 pet_uid, h32 pet_id, u8 level
        self.assertEqual(ack_create[10], 0x80)
        self.assertEqual(struct.unpack_from('<qIB', ack_create, 11), (42, 0xAABBCCDD, 1))

        # 2466 / 2467: Delete
        req_delete = PetDeleteReq(pet_uid=42)
        self.assertEqual(PetDeleteReq.decode(req_delete.encode()).pet_uid, 42)
        ack_delete = PetDeleteAck(result=0, pet_uid=42).encode()
        self.assertEqual(struct.unpack_from('<Iq', ack_delete, 0), (0, 42))

        # 2468 / 2469: Summon
        self.assertEqual(PetSummonReq().encode(), b'')  # sender 0x0079E3C0 writes no fields
        ack_summon = PetSummonAck(result=0, satiety=100).encode()
        self.assertEqual(struct.unpack_from('<IH', ack_summon, 0), (0, 100))

        # 2470 / 2471: Release summon
        ack_release = PetReleaseSummonAck(result=0).encode()
        self.assertEqual(struct.unpack_from('<I', ack_release, 0)[0], 0)

        # 2475 / 2476: Load
        req_load = PetLoadReq(pet_uid=99)
        self.assertEqual(PetLoadReq.decode(req_load.encode()).pet_uid, 99)
        ack_load = PetLoadAck(result=0, pet_uid=99).encode()
        self.assertEqual(struct.unpack_from('<Iq', ack_load, 0), (0, 99))

        # 2480 / 2481: Eat
        req_eat = PetEatNormalReq(item_uid=123)
        self.assertEqual(PetEatNormalReq.decode(req_eat.encode()).item_uid, 123)
        ack_eat = PetEatNormalAck(result=0, satiety=80, cash_food=True).encode()
        self.assertEqual(struct.unpack_from('<I', ack_eat, 0)[0], 0)
        self.assertEqual(ack_eat[4], 0x10)

        # 2484 / 2485: Evolution
        ack_evo = PetEvolutionAck(result=0, old_pet_uid=1, new_pet_id=8001, cur_ar=1).encode()
        self.assertEqual(struct.unpack_from('<IqI', ack_evo, 0), (0, 1, 8001))

        # 2510 / 2511: Nick change
        req_nick = PetNickChangeReq(pet_uid=10, new_name="Furry")
        encoded_nick = req_nick.encode()
        decoded_nick = PetNickChangeReq.decode(encoded_nick)
        self.assertEqual(decoded_nick.pet_uid, 10)
        self.assertEqual(decoded_nick.new_name, "Furry")

        ack_nick = PetNickChangeAck(result=0, pet_uid=10, new_name="Furry").encode()
        self.assertEqual(struct.unpack_from('<I', ack_nick, 0)[0], 0)


class PetsFlowTest(ServerTestCase):
    """Headless integration test for Pet, Mount and Taming server session handling."""

    def test_pets_and_mounts_lifecycle(self):
        async def scenario(client):
            await lobby_flow(client)
            client.send_event(2012, create_request('PetHero', char_class=1))
            _, ack2013 = await client.expect_event(2013)
            char_id = struct.unpack_from('<Q', ack2013, 10)[0]
            client.send_event(2006, struct.pack('<iQ', 0x7fffffff, char_id))
            await client.expect_event(2007)

            char = session.GameSession.store().get('OfflinePlayer', char_id)

            # 1. Monster Taming: fill the empty first slot while slot 1 is occupied.
            char['tamed_monsters'] = [{'monster_id': 502, 'slot': 1}]
            client.send_event(2348, TameingMonsterInsertReq(monster_id=501, slot=0).encode())
            _, ack2349 = await client.expect_event(2349)
            self.assertEqual(struct.unpack_from('<I', ack2349, 0)[0], 0)
            char = session.GameSession.store().get('OfflinePlayer', char_id)
            self.assertEqual({m['slot']: m['monster_id'] for m in char['tamed_monsters']},
                             {0: 501, 1: 502})

            # 2. Monster Taming: Delete (2350 -> 2351)
            client.send_event(2350, TameingMonsterDeleteReq(monster_id=501, slot=0).encode())
            _, ack2351 = await client.expect_event(2351)
            self.assertEqual(struct.unpack_from('<I', ack2351, 0)[0], 0)
            char = session.GameSession.store().get('OfflinePlayer', char_id)
            self.assertEqual(char['tamed_monsters'], [{'monster_id': 502, 'slot': 1}])

            # 3. Mounts: Get List (2434 -> 2435)
            client.send_event(2434, RidingGetListReq().encode())
            _, ack2435 = await client.expect_event(2435)
            self.assertEqual(struct.unpack_from('<I', ack2435, 0)[0], 0)
            self.assertEqual(ack2435[4], 0x17)

            # 4. Mounts: Ride Object / Mount activation (2437 -> 2438)
            client.send_event(2437, RidingRideObjectReq(ride_object_id=2).encode())
            _, ack2438 = await client.expect_event(2438)
            res, r_id = struct.unpack_from('<II', ack2438, 0)
            self.assertEqual(res, 0)
            self.assertEqual(r_id, 2)
            char = session.GameSession.store().get('OfflinePlayer', char_id)
            self.assertEqual(char.get('mounted_ride_id'), 2)

            # 4b. Mounts: Dismount toggle (2437 -> 2438)
            client.send_event(2437, RidingRideObjectReq(ride_object_id=2).encode())
            _, ack2438_off = await client.expect_event(2438)
            res, r_id = struct.unpack_from('<II', ack2438_off, 0)
            self.assertEqual(res, 0)
            self.assertEqual(r_id, 0)
            char = session.GameSession.store().get('OfflinePlayer', char_id)
            self.assertEqual(char.get('mounted_ride_id'), 0)

            # 5. Pet Lifecycle: Create pet from Pet Egg (2464 -> 2465)
            char = session.GameSession.store().get('OfflinePlayer', char_id)
            char.setdefault('items', []).append(dict(code='Pegg1Cash96', uid=10, container=3, slot=0, count=1))
            session.GameSession.store().save_char('OfflinePlayer', char_id)
            client.send_event(2464, PetCreateReq(pet_uid=10).encode())
            _, ack2465 = await client.expect_event(2465)
            self.assertEqual(struct.unpack_from('<I', ack2465, 0)[0], 0)
            char = session.GameSession.store().get('OfflinePlayer', char_id)
            self.assertFalse(any(i.get('uid') == 10 for i in char.get('items', [])))
            self.assertEqual(len(char.get('pets', [])), 1)
            self.assertEqual(char['pets'][0]['uid'], 10)
            self.assertEqual(char['pets'][0]['code'], 'PetCall001')

            # A retry from the hatch window must not create a second pet.
            client.send_event(2464, PetCreateReq(pet_uid=10).encode())
            _, retry = await client.expect_event(2465)
            self.assertEqual(struct.unpack('<I', retry), (63,))
            self.assertEqual(len(char['pets']), 1)

            # 6. Pet Lifecycle: Summon pet (2468 -> 2469)
            client.send_event(2468, PetSummonReq().encode())
            _, ack2469 = await client.expect_event(2469)
            res, satiety = struct.unpack_from('<IH', ack2469, 0)
            self.assertEqual(res, 0)
            self.assertEqual(satiety, 100)
            char = session.GameSession.store().get('OfflinePlayer', char_id)
            self.assertEqual(char.get('summoned_pet'), 10)

            # 7. Pet Lifecycle: Feed pet (2480 -> 2481). Ptfn1N1 (Type 41) adds AdjValue 20
            # energy and is consumed; a uid that is not a feed is refused.
            from darkblood.games.network import results
            from darkblood.games.network.messages import PetEatCashReq

            client.send_event(2480, PetEatNormalReq(item_uid=999).encode())
            _, ack2481 = await client.expect_event(2481)
            self.assertEqual(struct.unpack_from('<I', ack2481, 0)[0], results.INVEN_ITEM_NOT_FOUND)

            normal = dict(code='Ptfn1N1', uid=990, container=3, slot=1, count=2)
            special = dict(code='Ptfc1S65', uid=991, container=3, slot=2, count=1)
            char['items'] += [normal, special]
            active = char['pets'][0]
            active['satiety'] = 50
            stored = dict(uid=887, slot=0, code='PetCall001', name='In depot', satiety=20)
            char['pets'].insert(0, stored)
            client.send_event(2470, PetReleaseSummonReq().encode())
            await client.expect_event(2471)

            client.send_event(2480, PetEatNormalReq(item_uid=990).encode())
            _, ack2481 = await client.expect_event(2481)
            self.assertEqual(struct.unpack_from('<I', ack2481, 0)[0], 0)
            self.assertEqual((active['satiety'], stored['satiety'], normal['count']), (70, 20, 1))
            self.assertFalse(active['is_cash_food'])
            # Special feed (Type 42, +40) sets bCashFood and is used up.
            client.send_event(2482, PetEatCashReq(item_uid=991).encode())
            _, ack2483 = await client.expect_event(2483)
            self.assertEqual(struct.unpack_from('<I', ack2483, 0)[0], 0)
            self.assertEqual((active['satiety'], stored['satiety']), (110, 20))
            self.assertTrue(active['is_cash_food'])
            self.assertFalse(any(i['uid'] == 991 for i in char['items']))
            # Energy is capped at Max 150; a pet already at Max refuses the feed and keeps it.
            client.send_event(2480, PetEatNormalReq(item_uid=990).encode())
            await client.expect_event(2481)
            self.assertEqual(active['satiety'], 130)
            self.assertFalse(any(i['code'] == 'Ptfn1N1' for i in char['items']))
            active['satiety'] = 150
            char['items'].append(dict(code='Ptfn1N1', uid=992, container=3, slot=1, count=1))
            client.send_event(2480, PetEatNormalReq(item_uid=992).encode())
            _, ack2481 = await client.expect_event(2481)
            self.assertEqual(struct.unpack_from('<I', ack2481, 0)[0], results.INVALID_STATE)
            self.assertTrue(any(i['uid'] == 992 for i in char['items']))
            char['items'] = [i for i in char['items'] if i['uid'] != 992]
            active['satiety'] = 100
            char['pets'].remove(stored)

            # 8. Pet Lifecycle: Change nickname (2510 -> 2511)
            client.send_event(2510, PetNickChangeReq(pet_uid=10, new_name='Kittie').encode())
            _, ack2511 = await client.expect_event(2511)
            self.assertEqual(struct.unpack_from('<I', ack2511, 0)[0], 0)
            char = session.GameSession.store().get('OfflinePlayer', char_id)
            self.assertEqual(char['pets'][0]['name'], 'Kittie')

            # 8b. Relog (2006 -> 2007 SelectCharacterAck) persists pets map (0x00A1E8C0 -> 0x00A52CF0)
            client.send_event(2006, struct.pack('<iQ', 0x7fffffff, char_id))
            _, ack2007_pet = await client.expect_event(2007)
            self.assertIn('Kittie'.encode('utf-16le'), ack2007_pet)

            # 9. Pet Lifecycle: Evolution (2484 -> 2485) per DictPet:LoadPet.
            from darkblood.core.hashing import jhash
            from darkblood.games.game_data.client_dict import pet_forms
            from darkblood.games.network import results
            char = session.GameSession.store().get('OfflinePlayer', char_id)
            pet = char['pets'][0]
            # The egg needs pet level 10 and 50,000 AR; below either the pet stays an egg.
            pet['level'] = 9
            char['gold'] = 60000
            client.send_event(2484, PetEvolutionReq().encode())
            _, ack2485 = await client.expect_event(2485)
            self.assertEqual(struct.unpack_from('<i', ack2485, 0)[0], results.LEVEL_NOT_MET)
            pet['level'] = 10
            char['gold'] = 49999
            client.send_event(2484, PetEvolutionReq().encode())
            _, ack2485 = await client.expect_event(2485)
            self.assertEqual(struct.unpack_from('<i', ack2485, 0)[0], results.NOT_ENOUGH_AR)
            self.assertEqual(pet['code'], 'PetCall001')
            char['gold'] = 60000
            client.send_event(2484, PetEvolutionReq().encode())
            _, ack2485 = await client.expect_event(2485)
            res, uid, new_id = struct.unpack_from('<IqI', ack2485, 0)
            self.assertEqual((res, uid), (0, 10))
            self.assertEqual(pet_forms()[pet['code']]['demand_pet'], 'PetCall001')
            self.assertEqual(new_id, jhash(pet['code']) & 0xFFFFFFFF)
            self.assertEqual(struct.unpack_from('<q', ack2485, len(ack2485) - 8)[0], 10000)
            self.assertEqual((char['gold'], pet['level']), (10000, 10))
            # A second stage brings the form's pet skills (2485 vecSkill, PetInfo +0x31).
            pet['level'] = 20
            char['gold'] = 200000
            client.send_event(2484, PetEvolutionReq().encode())
            _, ack2485 = await client.expect_event(2485)
            self.assertEqual(struct.unpack_from('<I', ack2485, 0)[0], 0)
            self.assertEqual(char['gold'], 0)
            self.assertEqual(pet['skills'], pet_forms()[pet['code']]['skills'])
            self.assertTrue(pet['skills'])

            # 10. Pet Lifecycle: Dismiss / Release Summon (2470 -> 2471)
            client.send_event(2470, PetReleaseSummonReq().encode())
            _, ack2471 = await client.expect_event(2471)
            self.assertEqual(struct.unpack_from('<I', ack2471, 0)[0], 0)
            char = session.GameSession.store().get('OfflinePlayer', char_id)
            self.assertIsNone(char.get('summoned_pet'))

            # 11. Pet Lifecycle: Delete (2466 -> 2467)
            client.send_event(2466, PetDeleteReq(pet_uid=10).encode())
            _, ack2467 = await client.expect_event(2467)
            self.assertEqual(struct.unpack_from('<Iq', ack2467, 0), (0, 10))
            char = session.GameSession.store().get('OfflinePlayer', char_id)
            self.assertEqual(len(char.get('pets', [])), 0)

            # 12. Item Use: PetCall creates a second pet alongside a survivor.
            char['pets'] = [{'uid': 2, 'slot': 1, 'code': 'PetCall002', 'name': 'Survivor'}]
            char['items'] = [
                {'uid': 1001, 'code': 'PetCall001', 'container': 3, 'slot': 0, 'count': 1},
                {'uid': 1002, 'code': 'ridecall0', 'container': 3, 'slot': 1, 'count': 1},
            ]
            session.GameSession.store().save()

            client.send_event(2038, struct.pack('<iqI', 0x7fffffff, 1001, 1))
            _, ack2039_pet = await client.expect_event(2039)
            self.assertEqual(struct.unpack_from('<i', ack2039_pet, 0)[0], 0)
            char = session.GameSession.store().get('OfflinePlayer', char_id)
            self.assertEqual(len(char['pets']), 2)
            self.assertEqual(len({pet['uid'] for pet in char['pets']}), 2)
            self.assertEqual({pet['code']: pet['slot'] for pet in char['pets']},
                             {'PetCall002': 1, 'PetCall001': 0})

            # 14. Item Use: ridecall whistle item consumption activates mount
            client.send_event(2038, struct.pack('<iqI', 0x7fffffff, 1002, 1))
            _, ack2039_ride = await client.expect_event(2039)
            self.assertEqual(struct.unpack_from('<i', ack2039_ride, 0)[0], 0)
            await client.expect_event(2436)
            char = session.GameSession.store().get('OfflinePlayer', char_id)
            self.assertIn('ridecall0', char.get('ridings', {}))

        self.run_async(self.with_server(scenario))

    def test_extended_fishing_commerce_stalls_and_pets(self):
        """Test newly recovered Fishing, Commerce, Stalls, and Pets opcodes."""
        from darkblood.games.network.messages.fishing import (
            FishingStartAck, FishingStartReq, FishingStopAck, FishingStopReq,
        )
        from darkblood.games.network.messages.stalls import (
            SaleByBulkOptionAck, SaleByBulkOptionReq, SaleByBulkRegistAck, SaleByBulkRegistReq,
        )
        from darkblood.games.network.messages.commerce import (
            BeautyShopCareReq, BeautyShopInfo, SellItemAllReq, SteamBuyPackageAck, SteamBuyPackageReq,
        )
        from darkblood.games.network.messages.pets import (
            PetCashFoodEquipAck, PetCashFoodEquipReq, PetCashFoodUnequipAck, PetCashFoodUnequipReq,
            PetEatCashReq, PetExtendDepotReq, PetSwitchStorageAck, PetSwitchStorageReq,
            RidingExpireUpdateReq,
        )

        async def scenario(client):
            await lobby_flow(client)
            client.send_event(2012, create_request('AnglerHero', char_class=2))
            _, created = await client.expect_event(2013)
            char_id = struct.unpack_from('<Q', created, 10)[0]
            client.send_event(2006, struct.pack('<iQ', 0x7fffffff, char_id))
            await client.expect_event(2007)

            # Fishing (2523-2526): an unknown hole is refused (casts: tests/test_life_skills_flow.py)
            client.send_event(2523, FishingStartReq(fishing_hole_id='Act1_Fish01', bait_item_id=2).encode())
            _, r = await client.expect_event(2524)
            self.assertEqual(FishingStartAck.decode(r).result, 12)  # INVALID_STATE

            client.send_event(2525, FishingStopReq().encode())
            _, r = await client.expect_event(2526)
            self.assertEqual(FishingStopAck.decode(r).result, 0)

            # Stalls / SaleByBulk (2586-2589)
            client.send_event(2586, SaleByBulkOptionReq(equip_idx=3, enable=True).encode())
            _, r = await client.expect_event(2587)
            ack = SaleByBulkOptionAck.decode(r)
            self.assertEqual(ack.result, 0)
            self.assertTrue(ack.sell_equip_info.get(3))
            equipment_wire = r[4:]

            client.send_event(2588, SaleByBulkRegistReq(reg_item_id=555, is_add=True).encode())
            _, r = await client.expect_event(2589)
            ack = SaleByBulkRegistAck.decode(r)
            self.assertEqual(ack.result, 0)
            self.assertIn(555, ack.custom_item_list)
            item_list_wire = r[4:]

            client.send_event(2006, struct.pack('<iQ', 0x7fffffff, char_id))
            _, login = await client.expect_event(2007)
            self.assertIn(equipment_wire + item_list_wire, login)

            # Commerce: BeautyShop (2416), SellItemAll (2590), SteamBuyPackage (2721)
            client.send_event(2416, BeautyShopCareReq(info=BeautyShopInfo(style_slots=[1, 2, 3], style_param1=0, style_param2=0)).encode())
            _, r = await client.expect_event(2417)
            self.assertEqual(struct.unpack_from('<i', r)[0], 0)

            client.send_event(2590, SellItemAllReq().encode())
            _, r = await client.expect_event(2591)
            self.assertEqual(struct.unpack_from('<i', r)[0], 0)

            client.send_event(2721, SteamBuyPackageReq(package_id=42).encode())
            _, r = await client.expect_event(2722)
            self.assertEqual(SteamBuyPackageAck.decode(r).result, 0)

            # Pets (2482, 2492, 2494, 2498, 2500, 2646)
            char = session.GameSession.store().get('OfflinePlayer', char_id)
            char.setdefault('items', []).append(dict(code='Ptfc1Cash94', uid=700, container=3, slot=4, count=1))
            stored_pet = dict(uid=702, slot=0, code='PetCall001', satiety=50)
            char['pets'] = [stored_pet]
            char.pop('summoned_pet', None)
            request = PetEatCashReq(item_uid=700).encode()
            client.send_event(2482, request)
            _, refused = await client.expect_event(2483)
            self.assertEqual(struct.unpack('<I', refused), (12,))
            self.assertEqual(stored_pet['satiety'], 50)
            self.assertTrue(any(item['uid'] == 700 for item in char['items']))

            stored_pet['slot'] = -1
            client.send_event(2482, request)
            _, r = await client.expect_event(2483)
            self.assertEqual(struct.unpack_from('<I', r)[0], 0)

            # Only a special feed stack in the bag can be selected for auto-feeding.
            client.send_event(2492, PetCashFoodEquipReq(cash_food_item_uid=701).encode())
            _, r = await client.expect_event(2493)
            self.assertNotEqual(PetCashFoodEquipAck.decode(r).result, 0)
            char['items'].append(dict(code='Ptfc1Cash94', uid=701, container=3, slot=5, count=3))
            client.send_event(2492, PetCashFoodEquipReq(cash_food_item_uid=701).encode())
            _, r = await client.expect_event(2493)
            ack = PetCashFoodEquipAck.decode(r)
            self.assertEqual((ack.result, ack.cash_food_item_uid), (0, 701))
            self.assertEqual(char['pet_cash_food_uid'], 701)
            # The selection is re-sent after every town load (5124); the stack stays in the bag.
            client.send_event(5124)
            await client.expect_event(5125)
            _, r = await client.expect_event(2493)
            self.assertEqual(PetCashFoodEquipAck.decode(r).cash_food_item_uid, 701)
            self.assertEqual(next(i for i in char['items'] if i['uid'] == 701)['count'], 3)

            client.send_event(2494, PetCashFoodUnequipReq().encode())
            _, r = await client.expect_event(2495)
            self.assertEqual(PetCashFoodUnequipAck.decode(r).result, 0)

            client.send_event(2498, PetExtendDepotReq(item_uid=702, depot_slot_index=1).encode())
            _, r = await client.expect_event(2499)
            self.assertEqual(struct.unpack_from('<Ih', r), (0, 1))

            from darkblood.games.handlers.character_select import _build_pet_depot_slots

            char = session.GameSession.store().get('OfflinePlayer', char_id)
            self.assertIn('pet_depot_extend_expires', char)
            deadline = char['pet_depot_extend_expires']['1']
            running = _build_pet_depot_slots(char, now=deadline - 60)[1]
            self.assertEqual((running.active, running.remain_sec), (True, 60))
            expired = _build_pet_depot_slots(char, now=deadline)[1]
            self.assertEqual((expired.active, expired.slot_index, expired.remain_sec), (False, 0xFFFF, 0))

            char['pets'] = [
                {'uid': 10, 'slot': 0, 'code': 'PetCall001', 'name': 'First'},
                {'uid': 20, 'slot': 1, 'code': 'PetCall001', 'name': 'Second'},
                {'uid': 30, 'slot': -1, 'code': 'PetCall001', 'name': 'Active'},
            ]
            char['summoned_pet'] = 30
            client.send_event(2500, PetSwitchStorageReq(move_slot_index=0, target_slot_index=1).encode())
            _, r = await client.expect_event(2501)
            ack = PetSwitchStorageAck.decode(r)
            self.assertEqual((ack.result, ack.move_slot_index, ack.target_slot_index), (0, 0, 1))
            self.assertEqual({pet['uid']: pet['slot'] for pet in char['pets']}, {10: 1, 20: 0, 30: -1})
            self.assertEqual(char['summoned_pet'], 30)

            from darkblood.games.handlers.character_select import _build_pets_map

            client.send_event(2006, struct.pack('<iQ', 0x7fffffff, char_id))
            _, selected = await client.expect_event(2007)
            for pet in _build_pets_map(char).values():
                self.assertIn(pet.encode(), selected)

            client.send_event(2646, RidingExpireUpdateReq(item_uid=703, riding_id=5).encode())
            _, r = await client.expect_event(2647)
            self.assertEqual(struct.unpack_from('<I', r)[0], 0)

        self.run_async(self.with_server(scenario))

    def test_releasing_a_card_from_another_character_keeps_its_details(self):
        from darkblood.core.hashing import jhash
        from darkblood.games.network.messages.pets import MonsterCardReleaseAllCharAck, MonsterCardReleaseAllCharReq

        async def scenario(client):
            client.account = 'ReleaseCardBook'
            await lobby_flow(client)
            char_ids = []
            for name in ('CardBookOwner', 'CardBookAlt'):
                client.send_event(2012, create_request(name))
                _, created = await client.expect_event(2013)
                char_ids.append(struct.unpack_from('<Q', created, 10)[0])
            owner_id, alt_id = char_ids
            client.send_event(2006, struct.pack('<iQ', 0x7fffffff, alt_id))
            await client.expect_event(2007)

            store = session.GameSession.store()
            owner, alt = (store.get(client.account, cid) for cid in char_ids)
            account_book = store.account_data(client.account)
            selected = dict(uid=1, code='Card001', level=3, owner_uid=owner_id)
            retained = dict(uid=2, code='Card001', level=1, owner_uid=owner_id)
            other = dict(uid=3, code='Card001', level=1, owner_uid=alt_id)
            account_book['monster_cards'] = [selected, retained, other]
            owner['monster_card_deck'] = [1, 2]
            alt['monster_card_deck'] = [3]
            store.save_chars([(client.account, cid) for cid in char_ids])
            store.save_account_data(client.account)

            client.send_event(2613, MonsterCardReleaseAllCharReq(card_uid=1).encode())
            _, body = await client.expect_event(2614)
            released = MonsterCardReleaseAllCharAck.decode(body)
            self.assertEqual((released.result, released.deck_uids), (0, [3]))
            self.assertEqual((released.card.card_uid, released.card.card_id, released.card.level,
                              released.card.owner_uid), (1, jhash('Card001'), 3, 0))
            self.assertEqual(owner['monster_card_deck'], [2])
            self.assertEqual(alt['monster_card_deck'], [3])
            self.assertEqual(account_book['monster_cards'], [
                dict(uid=1, code='Card001', level=3, owner_uid=0),
                dict(uid=2, code='Card001', level=1, owner_uid=owner_id),
                dict(uid=3, code='Card001', level=1, owner_uid=alt_id),
            ])

        self.run_async(self.with_server(scenario))

    def test_monster_card_roulette_cronos_explore_clear_rank(self):
        """Test MonsterCard, Roulette, StorageShare, Cronos, Explore, and ClearRank opcodes."""
        from darkblood.games.network.messages.pets import (
            MonsterCardExtendSlotAck, MonsterCardExtendSlotReq,
            MonsterCardGetRewardLottoReq, MonsterCardGetRewardPointArrivalReq,
            MonsterCardInsertAck, MonsterCardInsertReq,
            MonsterCardLottoRegAck, MonsterCardLottoRegReq,
            MonsterCardMergeAck, MonsterCardMergeReq,
            MonsterCardReleaseAllCharAck, MonsterCardReleaseAllCharReq,
            MonsterCardSetCharDeckAck, MonsterCardSetCharDeckReq,
        )
        from darkblood.games.network.messages.commerce import (
            RouletteNoticeReq, RoulettePointInsertNot, RouletteRollDiceAck, RouletteRollDiceReq,
            StorageShareReq,
        )
        from darkblood.games.network.messages.dungeon import (
            ClearRankHistoryInfoAck, ClearRankHistoryInfoReq,
            ClearRankInfoAck, ClearRankInfoReq,
            CronosDateAck, CronosDateReq, CronosInfoAck, CronosInfoReq,
            CronosRewardReq, CronosStampReq, CronosTodayTimeAck, CronosTodayTimeReq,
            ExploreCancelAck, ExploreCancelByUserUidAck, ExploreCancelByUserUidReq,
            ExploreCancelReq, ExploreGetRewardReq, ExploreStartReq,
        )

        async def scenario(client):
            await lobby_flow(client)
            client.send_event(2012, create_request('CardMaster', char_class=1))
            _, created = await client.expect_event(2013)
            char_id = struct.unpack_from('<Q', created, 10)[0]
            client.send_event(2006, struct.pack('<iQ', 0x7fffffff, char_id))
            await client.expect_event(2007)

            # Monster Card
            client.send_event(2604, MonsterCardInsertReq(item_uid=10).encode())
            _, r = await client.expect_event(2605)
            self.assertEqual(MonsterCardInsertAck.decode(r).result, 0)

            client.send_event(2606, MonsterCardMergeReq(card_uids=[1, 2]).encode())
            _, r = await client.expect_event(2607)
            self.assertEqual(MonsterCardMergeAck.decode(r).result, 0)

            client.send_event(2610, MonsterCardSetCharDeckReq(deck_uids=[1, 2, 3]).encode())
            _, r = await client.expect_event(2611)
            self.assertEqual(MonsterCardSetCharDeckAck.decode(r).deck_uids, [1, 2, 3])

            client.send_event(2613, MonsterCardReleaseAllCharReq(card_uid=1).encode())
            _, r = await client.expect_event(2614)
            self.assertEqual(MonsterCardReleaseAllCharAck.decode(r).result, 0)

            # 2615 is bare; requires 500,000 AR (SlotExtendPrice) and expands 60 -> 70
            client.send_event(2615, MonsterCardExtendSlotReq().encode())
            _, r = await client.expect_event(2616)
            self.assertEqual(MonsterCardExtendSlotAck.decode(r).result, 168)
            char = session.GameSession.store().get('OfflinePlayer', char_id)
            char['gold'] = 1_000_000
            session.GameSession.store().save_char('OfflinePlayer', char_id)
            client.send_event(2615, MonsterCardExtendSlotReq().encode())
            _, r = await client.expect_event(2616)
            ack2616 = MonsterCardExtendSlotAck.decode(r)
            self.assertEqual(ack2616.result, 0)
            self.assertEqual(ack2616.max_inven_cnt, 70)
            self.assertEqual(ack2616.cur_ar, 500_000)

            client.send_event(2633, MonsterCardLottoRegReq(numbers=[1, 2, 3]).encode())
            _, r = await client.expect_event(2634)
            self.assertEqual(MonsterCardLottoRegAck.decode(r).result, 0)

            client.send_event(2636, MonsterCardGetRewardLottoReq(lotto_reg_uid=1).encode())
            _, r = await client.expect_event(2637)
            self.assertEqual(struct.unpack_from('<Iq', r), (0, 1))

            client.send_event(2638, MonsterCardGetRewardPointArrivalReq(choice_point=100).encode())
            _, r = await client.expect_event(2639)
            self.assertEqual(struct.unpack_from('<Ii', r), (0, 100))

            # Roulette & StorageShare
            from darkblood.core.hashing import jhash
            from darkblood.games.handlers.commerce.stores import ROULETTE_REWARDS
            from darkblood.games.network.messages.events import RouletteManagerInfoAck
            client.send_event(2390, b'')
            _, r2391 = await client.expect_event(2391)
            self.assertEqual(len(r2391), 13)
            mgr2391 = RouletteManagerInfoAck.decode(r2391)
            self.assertTrue(mgr2391.active)
            self.assertGreater(mgr2391.jackpot_ar, 0)

            client.send_event(2386, RouletteRollDiceReq(count=1).encode())
            _, r = await client.expect_event(2387)
            ack2387 = RouletteRollDiceAck.decode(r)
            self.assertEqual(ack2387.result, 0)
            valid_reward_hashes = {jhash(entry[0]) & 0xFFFFFFFF for entry in ROULETTE_REWARDS}
            self.assertIn(ack2387.reward_id & 0xFFFFFFFF, valid_reward_hashes)

            client.send_event(2388, RouletteNoticeReq().encode())
            _, r = await client.expect_event(2389)
            self.assertEqual(len(r), 4)
            self.assertEqual(RoulettePointInsertNot.decode(r).roulette_points, 0.0)

            client.send_event(2530, StorageShareReq(item_uid=5).encode())
            _, r = await client.expect_event(2531)
            self.assertEqual(struct.unpack_from('<I', r)[0], 0)

            # Cronos (Attendance)
            client.send_event(2289, CronosRewardReq(index=1, reward_select=0).encode())
            _, r = await client.expect_event(2290)
            self.assertEqual(struct.unpack_from('<I', r)[0], 0)

            client.send_event(2292, CronosInfoReq().encode())
            _, r = await client.expect_event(2293)
            self.assertEqual(CronosInfoAck.decode(r).result, 0)

            client.send_event(2294, CronosDateReq().encode())
            _, r = await client.expect_event(2295)
            self.assertEqual(CronosDateAck.decode(r).result, 0)

            client.send_event(2296, CronosTodayTimeReq().encode())
            _, r = await client.expect_event(2297)
            self.assertEqual(CronosTodayTimeAck.decode(r).today_login_second, 60)

            client.send_event(2299, CronosStampReq().encode())
            _, r = await client.expect_event(2300)
            self.assertEqual(struct.unpack_from('<I', r)[0], 0)

            # Explore
            client.send_event(2651, ExploreStartReq(char_uid=char_id, explore_time=60).encode())
            _, r = await client.expect_event(2652)
            self.assertEqual(struct.unpack_from('<Iq', r), (0, char_id))

            client.send_event(2653, ExploreCancelReq(explore_char_uid=char_id).encode())
            _, r = await client.expect_event(2654)
            self.assertEqual(ExploreCancelAck.decode(r).explore_char_uid, char_id)

            client.send_event(2656, ExploreGetRewardReq(reward_uid=9).encode())
            _, r = await client.expect_event(2657)
            self.assertEqual(struct.unpack_from('<Iq', r), (0, 9))

            client.send_event(2662, ExploreCancelByUserUidReq(explore_char_uid=char_id).encode())
            _, r = await client.expect_event(2663)
            self.assertEqual(ExploreCancelByUserUidAck.decode(r).explore_char_uid, char_id)

            # Clear Rank
            client.send_event(2539, ClearRankHistoryInfoReq(map_id=100, page=1).encode())
            _, r = await client.expect_event(2540)
            self.assertEqual(ClearRankHistoryInfoAck.decode(r).map_id, 100)

            client.send_event(5228, ClearRankInfoReq(map_id=100, page=1).encode())
            _, r = await client.expect_event(5229)
            self.assertEqual(ClearRankInfoAck.decode(r).map_id, 100)

        self.run_async(self.with_server(scenario))

    def test_hatching_several_eggs_from_one_stack_keeps_each_pet(self):
        async def scenario(client):
            await lobby_flow(client)
            client.send_event(2012, create_request('StackHatcher'))
            _, created = await client.expect_event(2013)
            char_id = struct.unpack_from('<Q', created, 10)[0]
            client.send_event(2006, struct.pack('<iQ', 0x7fffffff, char_id))
            await client.expect_event(2007)

            char = session.GameSession.store().get('OfflinePlayer', char_id)
            egg_uid = 900
            char['items'].append(dict(code='Pegg1Cash96', uid=egg_uid, container=3, slot=1, count=2))
            for _ in range(2):
                client.send_event(2464, PetCreateReq(pet_uid=egg_uid).encode())
                _, body = await client.expect_event(2465)
                self.assertEqual(struct.unpack_from('<I', body)[0], 0)

            self.assertFalse(any(item['uid'] == egg_uid for item in char['items']))
            self.assertEqual(len({pet['uid'] for pet in char['pets']}), 2)
            self.assertEqual({pet['slot'] for pet in char['pets']}, {-1, 0})
            client.send_event(2006, struct.pack('<iQ', 0x7fffffff, char_id))
            _, selected = await client.expect_event(2007)
            for pet in char['pets']:
                self.assertIn(struct.pack('<q', pet['uid']), selected)

        self.run_async(self.with_server(scenario))

    def test_mount_item_unlock_and_relog_persistence(self):
        from darkblood.core.hashing import jhash
        from darkblood.games.network.messages.inventory import UseItemReq
        from darkblood.games.network.messages.lobby import SelectCharacterAck
        from darkblood.games.network.messages.pets import (
            RidingChangeListNot,
            RidingExpireUpdateAck,
            RidingExpireUpdateReq,
            RidingInfo,
        )

        # Round-trip RidingInfo wire layout (0x00A4BD80)
        rid = jhash('ridecall2')
        info = RidingInfo(dye_colors=[], riding_id=rid, remain_sec=864000, expire_date=1800000000)
        decoded_info = RidingInfo.decode(info.encode())
        self.assertEqual(decoded_info.riding_id, rid)
        self.assertEqual(decoded_info.remain_sec, 864000)
        self.assertEqual(decoded_info.expire_date, 1800000000)
        self.assertEqual(decoded_info.dye_colors, [])

        async def scenario(client):
            await lobby_flow(client)
            client.send_event(2012, create_request('MountHero', char_class=1))
            _, ack2013 = await client.expect_event(2013)
            char_id = struct.unpack_from('<Q', ack2013, 10)[0]
            client.send_event(2006, struct.pack('<iQ', 0x7fffffff, char_id))
            await client.expect_event(2007)

            # Give two mount items (IRid1Cash46 -> ridecall2, 240h)
            char = session.GameSession.store().get('OfflinePlayer', char_id)
            char.setdefault('items', []).append(dict(code='IRid1Cash46', uid=501, container=3, slot=0, count=2))
            session.GameSession.store().save_char('OfflinePlayer', char_id)

            # Use one mount item via 2038 -> expect 2039 + 2436 RidingChangeListNot
            client.send_event(2038, UseItemReq(item_uid=501, use_count=1).encode())
            _, ack2039 = await client.expect_event(2039)
            self.assertEqual(struct.unpack_from('<I', ack2039, 0)[0], 0)
            _, not2436 = await client.expect_event(2436)
            msg2436 = RidingChangeListNot.decode(not2436)
            self.assertIn(rid, msg2436.ridings)
            self.assertGreater(msg2436.ridings[rid].remain_sec, 239 * 3600)

            # 2434 -> 2435 RidingGetListAck returns the unlocked mount
            client.send_event(2434, RidingGetListReq().encode())
            _, ack2435 = await client.expect_event(2435)
            msg2435 = RidingGetListAck.decode(ack2435)
            self.assertEqual(msg2435.result, 0)
            self.assertIn(rid, msg2435.ridings)

            # 2646 -> 2647 RidingExpireUpdateAck extends duration using second item
            from darkblood.core.serialization.jser import JSerBufferReader
            prev_remain = msg2435.ridings[rid].remain_sec
            client.send_event(2646, RidingExpireUpdateReq(item_uid=501, riding_id=rid).encode())
            _, ack2647 = await client.expect_event(2647)
            r = JSerBufferReader(ack2647)
            self.assertEqual(r.read_u32(), 0)
            ridings2647 = r.read_tagged_map(JSerBufferReader.read_u32, RidingInfo.read)
            self.assertIn(rid, ridings2647)
            self.assertGreater(ridings2647[rid].remain_sec, prev_remain + 239 * 3600)

            # Relog (2006 -> 2007 SelectCharacterAck) persists the mount in 2007.ridings
            client.send_event(2006, struct.pack('<iQ', 0x7fffffff, char_id))
            _, ack2007 = await client.expect_event(2007)
            # Verify raw wire contains the RidingInfo map entry (0x0F + rid + 0x80 + rid)
            marker = b'\x0f' + struct.pack('<I', rid) + b'\x80' + struct.pack('<I', rid)
            self.assertIn(marker, ack2007)

            # Explore (Forest of Oblivion): 5358 -> 5359 and 5360 -> 5361
            client.send_event(5358, b'')
            _, ack5359 = await client.expect_event(5359)
            self.assertEqual(struct.unpack_from('<I', ack5359, 0)[0], 0)
            client.send_event(5360, b'')
            _, ack5361 = await client.expect_event(5361)
            self.assertEqual(struct.unpack_from('<I', ack5361, 0)[0], 0)

        self.run_async(self.with_server(scenario))

    def test_taming_delete_keeps_same_species_in_another_slot(self):
        async def scenario(client):
            await lobby_flow(client)
            client.send_event(2012, create_request('TameKeeper'))
            _, created = await client.expect_event(2013)
            char_id = struct.unpack_from('<Q', created, 10)[0]
            client.send_event(2006, struct.pack('<iQ', 0x7fffffff, char_id))
            await client.expect_event(2007)

            char = session.GameSession.store().get('OfflinePlayer', char_id)
            char['tamed_monsters'] = [{'monster_id': 501, 'slot': 0}, {'monster_id': 501, 'slot': 1}]
            client.send_event(2350, TameingMonsterDeleteReq(monster_id=501, slot=1).encode())
            _, body = await client.expect_event(2351)
            self.assertEqual(TamingMonsterDeleteAck.decode(body).result, 0)
            self.assertEqual(char['tamed_monsters'], [{'monster_id': 501, 'slot': 0}])

        self.run_async(self.with_server(scenario))

    def test_pet_depot_slot_wire_size_matches_client_reader(self):
        """0x00A1E820 reads 0x1B (27) raw bytes per pet_depot_slots entry (unlike 0x00A1EBF0's 0x13 bytes)."""
        from darkblood.games.network.messages import DepotSlotInfo, PetDepotSlotInfo
        self.assertEqual(len(DepotSlotInfo().encode()), 0x13)
        self.assertEqual(len(PetDepotSlotInfo().encode()), 0x1B)

    def test_roulette_points_and_jackpot_accumulation(self):
        """Roulette points follow roulette.lua SavingPointType (0.7 kill, 10 clear, 6 quest) capped at 100."""
        from darkblood.games.handlers.commerce.stores import (
            add_roulette_points,
            contribute_roulette_jackpot,
        )
        char = {'roulette_points': 0.0}
        self.assertAlmostEqual(add_roulette_points(char, 0), 0.7)
        self.assertAlmostEqual(add_roulette_points(char, 1), 10.7)
        self.assertAlmostEqual(add_roulette_points(char, 2), 16.7)
        char['roulette_points'] = 98.0
        self.assertAlmostEqual(add_roulette_points(char, 1), 100.0)
        before = contribute_roulette_jackpot(0)
        after = contribute_roulette_jackpot(1000)
        self.assertEqual(after, before + 200)

    def test_summoned_pet_gains_exp_and_levels_up_on_kills(self):
        """Summoned pet receives 5324 PetChangeExpNot and 5323 PetLevelUpNot on monster kills."""
        from darkblood.games.handlers.pets.pets import grant_pet_exp

        sent = []

        class _FakeTransport:
            async def send_event(self, payload, note=''):
                sent.append((payload, note))

        class _FakeSession:
            transport = _FakeTransport()

        char = {
            'id': 7,
            'summoned_pet': 42,
            'pets': [{'uid': 42, 'code': 'PetCall001', 'level': 1, 'exp': 0, 'satiety': 100, 'name': 'Pup'}],
        }
        # Small gain -> 5324 PetChangeExpNot
        self.run_async(grant_pet_exp(_FakeSession(), char, 50))
        self.assertEqual((char['pets'][0]['level'], char['pets'][0]['exp']), (1, 50))
        self.assertEqual(len(sent), 1)
        self.assertIn('pet change exp not', sent[0][1])

        # Crossing level-1 UPExp (144) -> 5323 PetLevelUpNot with 21-byte <qqBi payload
        self.run_async(grant_pet_exp(_FakeSession(), char, 120))
        self.assertEqual((char['pets'][0]['level'], char['pets'][0]['exp']), (2, 26))
        self.assertEqual(len(sent), 2)
        self.assertIn('pet level up not', sent[1][1])
        self.assertIn(struct.pack('<qqBi', 7, 42, 2, 26), sent[1][0])

        from darkblood.games.game_data.client_dict import pet_level_exp, pet_max_level

        # Pets level past the character cap (60) up to DictPet:LoadPetStat's last level (80),
        # on the pet curve (Lv 60 -> 61 needs 4,009,478 EXP, not the character's 3.5e12).
        pet = char['pets'][0]
        self.assertEqual(pet_max_level(), 80)
        pet.update(level=60, exp=0)
        self.assertTrue(self.run_async(grant_pet_exp(_FakeSession(), char, int(pet_level_exp()[60]))))
        self.assertEqual(pet['level'], 61)
        pet.update(level=80, exp=0)
        self.assertFalse(self.run_async(grant_pet_exp(_FakeSession(), char, 50)))
        self.assertEqual((pet['level'], pet['exp']), (80, 0))
        self.assertEqual(len(sent), 3)

        # No level-difference limit: a level-1 pet of a level-50 character still gains EXP.
        char['level'] = 50
        pet.update(level=1, exp=0)
        self.assertTrue(self.run_async(grant_pet_exp(_FakeSession(), char, 50)))
        self.assertEqual(pet['exp'], 50)

        # Special feed alone does not double EXP: Premium Burst needs energy >= BurstCash (110).
        pet.update(is_cash_food=True, satiety=109)
        self.assertTrue(self.run_async(grant_pet_exp(_FakeSession(), char, 20)))
        self.assertEqual(pet['exp'], 70)
        # Premium Burst Mode doubles gained pet EXP (+100%)
        pet['satiety'] = 110
        self.assertTrue(self.run_async(grant_pet_exp(_FakeSession(), char, 20)))
        self.assertEqual(pet['exp'], 110)

    def test_pet_dungeon_energy_drain_and_auto_unsummon(self):
        """Summoned pet loses 1 Energy on dungeon entry and 1 every 30s via 2479, unsummoning at 0."""
        from darkblood.games.handlers.pets.pets import PET_DUNGEON_ENERGY_INTERVAL, PetCoreHandlersMixin, consume_pet_energy

        sent = []

        class _FakeTransport:
            async def send_event(self, payload, note=''):
                sent.append((payload, note))

        class _FakePets(PetCoreHandlersMixin):
            def __init__(self, session):
                self.session = session
                self.pet_energy_last_tick = None

        class _FakeSession:
            def __init__(self):
                self.transport = _FakeTransport()
                self.pets = _FakePets(self)

        sess = _FakeSession()
        char = {
            'id': 7,
            'summoned_pet': 42,
            'pets': [{'uid': 42, 'code': 'PetCall001', 'level': 1, 'exp': 0, 'satiety': 3, 'name': 'Pup'}],
        }
        # Entry consumes 1 Energy (3 -> 2)
        self.assertTrue(self.run_async(consume_pet_energy(sess, char, 1)))
        self.assertEqual(char['pets'][0]['satiety'], 2)
        self.assertEqual(char['summoned_pet'], 42)
        self.assertIn('pet consume satiety not', sent[-1][1])

        # First tick arms timer; +29s drains nothing; +30s drains 1 (2 -> 1); +60s drains to 0 and unsummons
        self.assertFalse(self.run_async(sess.pets.tick_dungeon_energy(char, now=1000.0)))
        self.assertFalse(self.run_async(sess.pets.tick_dungeon_energy(char, now=1029.0)))
        self.assertEqual(char['pets'][0]['satiety'], 2)

        self.assertTrue(self.run_async(sess.pets.tick_dungeon_energy(char, now=1000.0 + PET_DUNGEON_ENERGY_INTERVAL)))
        self.assertEqual(char['pets'][0]['satiety'], 1)
        self.assertEqual(char['summoned_pet'], 42)

        self.assertTrue(self.run_async(sess.pets.tick_dungeon_energy(char, now=1000.0 + 2 * PET_DUNGEON_ENERGY_INTERVAL)))
        self.assertEqual(char['pets'][0]['satiety'], 0)
        self.assertIsNone(char['summoned_pet'])

    def test_login_sends_the_trained_pet_even_when_unsummoned(self):
        """2007 +0x0C is the nurture pet, not only a summoned one; extra slot -1 pets move to storage."""
        from darkblood.games.handlers.character_select import (
            build_select_char_ack, normalize_pet_slots, nurture_pet_uid)
        from darkblood.games.network.messages import SelectCharacterAck

        char = {'id': 9, 'summoned_pet': None, 'pets': [
            {'uid': 15, 'code': 'PetCall111', 'slot': -1},
            {'uid': 18, 'code': 'PetCall001', 'slot': -1},
            {'uid': 18, 'code': 'PetCall001', 'slot': 2},
        ]}
        char['pets'][0]['level'] = 232  # %petlv had no cap
        self.assertTrue(normalize_pet_slots(char))
        self.assertEqual([(p['uid'], p['slot']) for p in char['pets']], [(15, -1), (18, 0)])
        self.assertEqual(char['pets'][0]['level'], 80)
        self.assertFalse(normalize_pet_slots(char))
        self.assertEqual(nurture_pet_uid(char), 15)
        char['summoned_pet'] = 18  # a summoned pet is the trained one
        self.assertEqual(nurture_pet_uid(char), 18)
        self.assertEqual(nurture_pet_uid({'pets': []}), 0)

    def test_login_ack_carries_the_unsummoned_nurture_pet(self):
        async def scenario(client):
            await lobby_flow(client)
            client.send_event(2012, create_request('Trainer'))
            _, created = await client.expect_event(2013)
            char_id = struct.unpack_from('<Q', created, 10)[0]
            char = session.GameSession.store().get('OfflinePlayer', char_id)
            char['pets'] = [{'uid': 15, 'code': 'PetCall111', 'slot': -1},
                            {'uid': 18, 'code': 'PetCall001', 'slot': -1}]
            char['summoned_pet'] = None
            session.GameSession.store().save_char('OfflinePlayer', char_id)
            client.send_event(2006, struct.pack('<iQ', 0x7fffffff, char_id))
            _, ack2007 = await client.expect_event(2007)
            # pets map, then i64 nurture pet UID and bool summoned (0x00A1E8C0 order).
            self.assertIn(struct.pack('<q?', 15, False), ack2007)
            self.assertEqual([(p['uid'], p['slot']) for p in char['pets']], [(15, -1), (18, 0)])

        self.run_async(self.with_server(scenario))

    def test_selected_special_feed_auto_feeds_below_burst_cash(self):
        """With a special feed selected (2492), a drain below 110 eats one (+40) via an unsolicited 2483."""
        from darkblood.games.handlers.pets.pets import consume_pet_energy

        sent = []

        class _FakeTransport:
            async def send_event(self, payload, note=''):
                sent.append((payload, note))

        class _FakeSession:
            transport = _FakeTransport()

        char = {
            'id': 7, 'summoned_pet': 42, 'pet_cash_food_uid': 5,
            'pets': [{'uid': 42, 'code': 'PetCall001', 'satiety': 111, 'is_cash_food': False}],
            'items': [dict(code='Ptfc1Cash94', uid=5, container=3, slot=0, count=2)],
        }
        pet = char['pets'][0]
        self.run_async(consume_pet_energy(_FakeSession(), char, 1))  # 111 -> 110: no feed
        self.assertEqual((pet['satiety'], char['items'][0]['count']), (110, 2))
        self.run_async(consume_pet_energy(_FakeSession(), char, 1))  # 110 -> 109 -> +40
        self.assertEqual((pet['satiety'], pet['is_cash_food'], char['items'][0]['count']), (149, True, 1))
        self.assertIn('pet auto feed', sent[-1][1])
        from darkblood.games.entities.items import DEPOT_CONTAINER

        pet['satiety'] = 50
        stack = char['items'][0]
        stack['container'] = DEPOT_CONTAINER
        self.run_async(consume_pet_energy(_FakeSession(), char, 1))
        self.assertEqual((pet['satiety'], stack['count'], char['pet_cash_food_uid']), (49, 1, 5))
        self.assertIn('pet consume satiety', sent[-1][1])

        stack['container'] = 3
        self.run_async(consume_pet_energy(_FakeSession(), char, 1))  # returned feed used up
        self.assertEqual(pet['satiety'], 88)
        self.assertEqual(char['items'], [])
        self.assertNotIn('pet_cash_food_uid', char)
        self.run_async(consume_pet_energy(_FakeSession(), char, 1))  # nothing left to eat
        self.assertEqual(pet['satiety'], 87)


if __name__ == '__main__':
    unittest.main()
