"""Steam cash shop offline: 2712 -> 2714 (Premium inventory), 2394 -> 2395 moves a product to the bags."""
import os
import sqlite3
import struct
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

from tests.common import ServerTestCase, create_request, lobby_flow
from darkblood.core.hashing import jhash
from darkblood.games import session
from darkblood.games.game_data import cash_shop, client_dict
from darkblood.games.network.messages import (
    BillingGetItemListAck, BillingUseItemReq, SteamFinalizeBuyItemAck,
)
from darkblood.games.handlers.character_select import build_select_char_ack


class CashShopFlowTest(ServerTestCase):
    def test_steam_init_buy_grants_items(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        root = Path(temp.name)
        path = root / 'cash_shop.tsv'
        cash_shop.load_catalog.cache_clear()
        self.addCleanup(cash_shop.load_catalog.cache_clear)
        with patch.object(cash_shop, 'CATALOG_PATH', path):
            self.assertEqual(cash_shop.load_catalog()[288], ('IRanCashEtc232', 1))
        cash_shop.load_catalog.cache_clear()

        async def scenario(client):
            await lobby_flow(client)
            client.send_event(2012, create_request('Buyer', char_class=1))
            _, ack2013 = await client.expect_event(2013)
            char_id = struct.unpack_from('<Q', ack2013, 10)[0]
            client.send_event(2006, struct.pack('<iQ', 0x7fffffff, char_id))
            await client.expect_event(2007)

            # Live 2712 body: prefix, SteamID, vector<u32> {288}.
            purchase = bytes.fromhex('ffffff7f0100000001001001108120010000')
            with patch.object(cash_shop, 'DEFAULT_CATALOG_PATH', root / 'missing.tsv'):
                client.send_event(2712, purchase)
                _, ack = await client.expect_event(2714)
                self.assertEqual(struct.unpack_from('<I', ack)[0], 24)

            path.write_text('product_id\titem_code\tquantity\n288\tIRanCashEtc232\t0\n', encoding='utf-8')
            client.send_event(2712, purchase)
            _, ack = await client.expect_event(2714)
            self.assertEqual(struct.unpack_from('<I', ack)[0], 24)

            path.write_text('product_id\titem_code\tquantity\n288\tIRanCashEtc232\t2\n', encoding='utf-8')
            client.send_event(2712, purchase[:-4] + struct.pack('<I', 99999))
            _, ack = await client.expect_event(2714)
            self.assertEqual(struct.unpack_from('<I', ack)[0], 442)

            # A purchase lands in the account's Premium inventory, not in a bag:
            # 2714 carries the whole vecCashItemOut list and no 2037 is sent.
            store = session.GameSession.store()
            bag_items = len(store.get('OfflinePlayer', char_id)['items'])
            client.send_event(2712, purchase)
            _, ack = await client.expect_event(2714)
            finalize = SteamFinalizeBuyItemAck.decode(ack)
            self.assertEqual((finalize.result, finalize.cash_items, finalize.authorized), (0, [288], True))
            client.send_event(2712, purchase)
            _, ack = await client.expect_event(2714)
            self.assertEqual(SteamFinalizeBuyItemAck.decode(ack).cash_items, [288, 288])
            encoded_list = ack[4:-2]  # the vector<u32> between the result and the two bools
            self.assertEqual(len(store.get('OfflinePlayer', char_id)['items']), bag_items)
            self.assertEqual(store.account_data('OfflinePlayer')['cash_items'], [288, 288])

            # Reselecting the character restores the list through 2007 (+0x428).
            client.send_event(2006, struct.pack('<iQ', 0x7fffffff, char_id))
            _, select = await client.expect_event(2007)
            # (2007 has extern fields and cannot be decoded; the same encoded
            # vector must follow learned_proficiencies.)
            self.assertIn(encoded_list, select)
            self.assertNotIn(encoded_list, build_select_char_ack(store.get('OfflinePlayer', char_id)))

            # 2394 moves one product to the bags (UI_2420: one-way).
            use = lambda product: BillingUseItemReq(product_id=product).encode()
            with patch('darkblood.games.handlers.commerce.free_bag_slots', return_value=0):
                client.send_event(2394, use(288))
                _, ack = await client.expect_event(2395)
                self.assertEqual(ack, struct.pack('<I', 67))  # ok_only: result alone
            client.send_event(2394, use(5))
            _, ack = await client.expect_event(2395)
            self.assertEqual(ack, struct.pack('<I', 63))

            char = store.get('OfflinePlayer', char_id)
            before = [dict(item) for item in char['items']]
            uid_before = char['next_item_uid']
            with patch.object(store, '_write_account_data', side_effect=sqlite3.OperationalError('disk unavailable')):
                client.send_event(2394, use(288))
                _, failed = await client.expect_event(2395)
            self.assertEqual(failed, struct.pack('<I', 12))
            self.assertEqual(char['items'], before)
            self.assertEqual(char['next_item_uid'], uid_before)
            self.assertEqual(store.account_data('OfflinePlayer')['cash_items'], [288, 288])
            saved = store._get_connection().execute('SELECT data_json FROM characters WHERE id = ?', (char_id,))
            self.assertNotIn('IRanCashEtc232', saved.fetchone()['data_json'])

            client.send_event(2394, use(288))
            _, ack = await client.expect_event(2395)
            # Item is not readable here: compare the result and the remaining list
            # bytes; vecItemOut then holds one record (the stack checked below).
            remaining = BillingGetItemListAck(cash_items=[288]).encode()
            self.assertTrue(ack.startswith(remaining))
            self.assertEqual(ack[len(remaining):len(remaining) + 2], bytes.fromhex('1081'))
            char = store.get('OfflinePlayer', char_id)
            self.assertIn(('IRanCashEtc232', 2), [(i['code'], i.get('count', 1)) for i in char['items']])
            self.assertEqual(store.account_data('OfflinePlayer')['cash_items'], [288])

            client.send_event(2392, b'')
            _, ack = await client.expect_event(2393)
            self.assertEqual(BillingGetItemListAck.decode(ack).cash_items, [288])

        with patch.object(cash_shop, 'CATALOG_PATH', path):
            self.run_async(self.with_server(scenario))

    def test_cash_package_opens_into_bag(self):
        dict_dir = Path(os.environ['DARKBLOOD_CLIENT_DATA']) / 'lua_src' / 'data' / 'dict'
        dict_dir.mkdir(parents=True, exist_ok=True)
        path = dict_dir / 'item_cash.lua'
        # Shapes copied from the client's item_cash.lua (LoadItem / LoadPackage).
        path.write_text(chr(10).join([
            'assert(DictItem:LoadItem({', '  {', '    AdjValue = "PACKAGE9",', '    ItemID = "CPkgTest",',
            '    Type = 36,', '  }', '}), "DictItem:LoadItem")',
            'assert(DictItem:LoadPackage({', '  {', '    GroupID = "PACKAGE9",', '    ItemID = {',
            '      {', '        "Ihppa0000",', '        2,', '        0', '      },',
            '      {', '        "Imppa0000",', '        1,', '        0', '      }', '    }', '  }',
            '}), "DictItem:LoadPackage")', '']), encoding='utf-8')
        for fn in (client_dict.cash_items, client_dict.cash_packages):
            fn.cache_clear()
            self.addCleanup(fn.cache_clear)
        self.addCleanup(path.unlink)

        async def scenario(client):
            await lobby_flow(client)
            client.send_event(2012, create_request('Opener', char_class=1))
            _, ack2013 = await client.expect_event(2013)
            char_id = struct.unpack_from('<Q', ack2013, 10)[0]
            client.send_event(2006, struct.pack('<iQ', 0x7fffffff, char_id))
            await client.expect_event(2007)
            char = session.GameSession.store().get('OfflinePlayer', char_id)
            bag = next(b['bag_id'] for b in char['bags'] if b['bag_id'] != 1)
            # Non-stackable filler (BagSize items stack to 1): the package's potions
            # would otherwise top up a potion stack instead of needing a free cell.
            filler = [dict(code='IbagU160', uid=60 + s, container=bag, slot=s) for s in range(1, 5)]
            char['items'] = [dict(code='CPkgTest', uid=50, container=bag, slot=0)] + filler
            session.GameSession.store().save()

            # A full bag gets JERI_INVEN_05 (67, "Not enough space in inventory."),
            # not 1 (JERI_NO_EXIST_CHAR, "Unavailable character.").
            client.send_event(2038, struct.pack('<iqi', 0x7fffffff, 50, 1))
            _, ack = await client.expect_event(2039)
            self.assertEqual(struct.unpack_from('<i', ack)[0], 67)
            client.send_event(2038, struct.pack('<iqi', 0x7fffffff, 999, 1))
            _, ack = await client.expect_event(2039)
            self.assertEqual(struct.unpack_from('<i', ack)[0], 63)  # JERI_INVEN_01
            char['items'].remove(filler[0])
            session.GameSession.store().save()

            # One empty cell plus the box's own slot makes enough room.
            # Live 2038 shape: prefix + i64 uid + i32 count.
            client.send_event(2038, struct.pack('<iqi', 0x7fffffff, 50, 1))
            _, ack = await client.expect_event(2039)
            self.assertEqual(struct.unpack_from('<i', ack)[0], 0)
            _, items = await client.expect_event(2037)
            self.assertEqual(items[4:6], bytes.fromhex('1082'))
            codes = sorted(i['code'] for i in char['items'])
            self.assertEqual(codes, ['IbagU160'] * 3 + ['Ihppa0000', 'Imppa0000'])
            self.assertEqual({item['slot'] for item in char['items']}, set(range(5)))

        self.run_async(self.with_server(scenario))

    def test_full_card_book_keeps_unopened_items(self):
        from darkblood.games.network import results
        from darkblood.games.network.messages import MonsterCardInsertReq, UseItemReq

        async def scenario(client):
            client.account = 'FullCardBook'
            await lobby_flow(client)
            client.send_event(2012, create_request('FullCardBinder'))
            _, created = await client.expect_event(2013)
            char_id = struct.unpack_from('<Q', created, 10)[0]
            client.send_event(2006, struct.pack('<iQ', 0x7fffffff, char_id))
            await client.expect_event(2007)

            store = session.GameSession.store()
            char = store.get(client.account, char_id)
            book = store.account_data(client.account)
            book['monster_card_max_slots'] = 70
            cards = [dict(uid=uid, code='Card001', level=1, owner_uid=0) for uid in range(1, 71)]
            book['monster_cards'] = cards
            card = dict(uid=81, code='MCard001', container=3, slot=0, count=1)
            booster = dict(uid=82, code='IRanCashEtc260', container=3, slot=1, count=1)
            char['items'] = [card, booster]
            insert_request = MonsterCardInsertReq(item_uid=81).encode()

            client.send_event(2604, insert_request)
            _, insert = await client.expect_event(2605)
            self.assertEqual(struct.unpack_from('<i', insert)[0], results.INVEN_FULL)
            client.send_event(2038, UseItemReq(item_uid=82, use_count=1).encode())
            _, use_ack = await client.expect_event(2039)
            self.assertEqual(struct.unpack_from('<i', use_ack)[0], results.INVEN_FULL)
            self.assertEqual(len(cards), 70)
            self.assertEqual(char['items'], [card, booster])

            cards.pop()
            client.send_event(2604, insert_request)
            _, inserted = await client.expect_event(2605)
            self.assertEqual(struct.unpack_from('<i', inserted)[0], 0)
            await client.expect_event(2603)
            self.assertEqual(len(cards), 70)
            self.assertEqual(char['items'], [booster])

        self.run_async(self.with_server(scenario))

    def test_same_account_boosters_compete_for_the_last_card_slot(self):
        import asyncio

        from darkblood.games.handlers.inventory import InventoryHandlers
        from darkblood.games.network import results
        from darkblood.games.network.messages import UseItemReq
        from headless_client import HeadlessClient

        async def select_character(client, name):
            await lobby_flow(client)
            client.send_event(2012, create_request(name))
            _, created = await client.expect_event(2013)
            char_id = struct.unpack_from('<Q', created, 10)[0]
            client.send_event(2006, struct.pack('<iQ', 0x7fffffff, char_id))
            await client.expect_event(2007)
            return char_id

        async def scenario(first):
            first.account = 'SharedCardBook'
            second = HeadlessClient(port=first.port, account=first.account)
            resume_first = asyncio.Event()
            ack_ready = asyncio.Event()
            original_reply = InventoryHandlers.reply
            try:
                first_id = await select_character(first, 'FirstBooster')
                second_id = await select_character(second, 'SecondBooster')
                store = session.GameSession.store()
                book = store.account_data(first.account)
                cards = [dict(uid=uid, code='Card001', level=1, owner_uid=0) for uid in range(1, 60)]
                book['monster_cards'] = cards
                first_char, second_char = (store.get(first.account, cid) for cid in (first_id, second_id))
                for char in (first_char, second_char):
                    char['items'] = [dict(uid=82, code='IRanCashEtc260', container=3, slot=0, count=1)]
                request = UseItemReq(item_uid=82, use_count=1).encode()

                async def pause_first_reply(handler, message, *args, **kwargs):
                    if handler.char_id == first_id and message.OPCODE == 2039 and message.result == 0:
                        ack_ready.set()
                        await resume_first.wait()
                    await original_reply(handler, message, *args, **kwargs)

                with patch.object(InventoryHandlers, 'reply', pause_first_reply):
                    first.send_event(2038, request)
                    await asyncio.wait_for(ack_ready.wait(), 2)
                    second.send_event(2038, request)
                    _, second_ack = await second.expect_event(2039)
                    self.assertEqual(struct.unpack_from('<i', second_ack)[0], results.INVEN_FULL)
                    self.assertEqual(second_char['items'][0]['count'], 1)
                    resume_first.set()
                    _, first_ack = await first.expect_event(2039)
                    self.assertEqual(struct.unpack_from('<i', first_ack)[0], 0)
                    await first.expect_event(2603)
                self.assertEqual(len(cards), 60)
                self.assertEqual(first_char['items'], [])
            finally:
                resume_first.set()
                await second.close()

        self.run_async(self.with_server(scenario))

    def test_monster_card_requests_get_empty_lists(self):
        async def scenario(client):
            await lobby_flow(client)
            for request, response, expected in ((2601, 2602, bytes.fromhex('10801780')),
                                                (2608, 2609, bytes.fromhex('1080')),
                                                (2617, 2618, bytes.fromhex('1080'))):
                client.send_event(request)
                _, ack = await client.expect_event(response)
                self.assertEqual(ack, struct.pack('<I', 0) + expected)

        self.run_async(self.with_server(scenario))

    def test_opening_two_card_boosters_grants_two_cards(self):
        from darkblood.games.network.messages import UseItemReq

        async def scenario(client):
            client.account = 'BoosterStackBook'  # the card book is per account
            await lobby_flow(client)
            client.send_event(2012, create_request('BoosterStack'))
            _, created = await client.expect_event(2013)
            char_id = struct.unpack_from('<Q', created, 10)[0]
            client.send_event(2006, struct.pack('<iQ', 0x7fffffff, char_id))
            await client.expect_event(2007)
            char = session.GameSession.store().get(client.account, char_id)
            pack = dict(code='IRanCashEtc260', uid=301, container=3, slot=0, count=3)
            char['items'] = [pack]

            client.send_event(2038, UseItemReq(item_uid=301, use_count=2).encode())
            _, used = await client.expect_event(2039)
            self.assertEqual(struct.unpack_from('<i', used)[0], 0)
            _, granted = await client.expect_event(2603)
            self.assertEqual(granted[:2], b'\x10\x82')
            self.assertEqual(pack['count'], 1)
            book = session.GameSession.store().account_data(client.account)
            self.assertEqual(len({card['uid'] for card in book['monster_cards']}), 2)

        self.run_async(self.with_server(scenario))

    def test_equipment_random_box_opens_in_a_full_bag(self):
        """IRana0146 (RboxWG1019N152: BaseClass 0, ItemType 1, Lv 11-20) has no item
        groups; it yields a warrior armour piece. A single box frees its own cell,
        so it opens with every other bag cell occupied. A box whose table has no
        item is refused and kept."""
        from darkblood.games.game_data import client_dict
        from darkblood.games.network import results
        from darkblood.player_management.characters import ARMOR_SLOTS

        async def scenario(client):
            await lobby_flow(client)
            client.send_event(2012, create_request('ArmorBoxOpener'))
            _, created = await client.expect_event(2013)
            char_id = struct.unpack_from('<Q', created, 10)[0]
            client.send_event(2006, struct.pack('<iQ', 0x7fffffff, char_id))
            await client.expect_event(2007)
            await client.expect_event(2410)

            store = session.GameSession.store()
            char = store.get('OfflinePlayer', char_id)
            bags = [b for b in char['bags'] if b['bag_id'] != 1]
            filler = [dict(code='Ihppa0000', uid=1000 + n, container=b['bag_id'], slot=s, count=1)
                      for n, (b, s) in enumerate((b, s) for b in bags for s in range(int(b.get('b29', 5))))]
            box = filler.pop(0)
            box.update(code='IRana0146', uid=60)
            char['items'] = [i for i in char['items'] if i.get('container') == 1] + [box] + filler
            store.save_char('OfflinePlayer', char_id)

            client.send_event(2038, struct.pack('<iqi', 0x7fffffff, 60, 1))
            _, ack = await client.expect_event(2039)
            self.assertEqual(struct.unpack_from('<i', ack)[0], 0)
            await client.expect_event(2037)
            _, result = await client.expect_event(2196)
            self.assertEqual(struct.unpack_from('<i', result)[0], 0)
            self.assertFalse(any(i['code'] == 'IRana0146' for i in char['items']))
            reward = next(i for i in char['items'] if (i['container'], i['slot']) == (box['container'], box['slot']))
            self.assertIn(reward['code'][:4], ARMOR_SLOTS)
            self.assertEqual(client_dict.equip_base_class_masks()[reward['code']][0], '1')

            # RboxWG19U117 (Unique, Lv 1-10) has no matching item: refused, box kept.
            empty_box = next(code for code, info in client_dict.cash_items().items()
                             if info['adj'] == 'RboxWG19U117')
            reward.update(code=empty_box, uid=61, count=1)
            store.save_char('OfflinePlayer', char_id)
            client.send_event(2038, struct.pack('<iqi', 0x7fffffff, 61, 1))
            _, ack = await client.expect_event(2039)
            self.assertEqual(struct.unpack_from('<i', ack)[0], results.INVALID_STATE)
            self.assertTrue(any(i['uid'] == 61 for i in char['items']))

        self.run_async(self.with_server(scenario))

    def test_random_box_opens_without_disconnect(self):
        """Using a random box backed by assets/random_boxes.json (e.g. Gem box IRanCashbod1)
        rolls an item and grants it via 2037 without raising TypeError / disconnecting."""
        async def scenario(client):
            await lobby_flow(client)
            client.send_event(2012, create_request('GemOpener'))
            _, created = await client.expect_event(2013)
            char_id = struct.unpack_from('<Q', created, 10)[0]
            client.send_event(2006, struct.pack('<iQ', 0x7fffffff, char_id))
            await client.expect_event(2007)
            await client.expect_event(2410)

            char = session.GameSession.store().get('OfflinePlayer', char_id)
            bag = next(b['bag_id'] for b in char['bags'] if b['bag_id'] != 1)
            char['items'] = [dict(code='IRanCashbod1', uid=53, container=bag, slot=0, count=1)]
            session.GameSession.store().save_char('OfflinePlayer', char_id)

            client.send_event(2038, struct.pack('<iqi', 0x7fffffff, 53, 1))
            _, ack2039 = await client.expect_event(2039)
            self.assertEqual(struct.unpack_from('<i', ack2039)[0], 0)
            _, drag2037 = await client.expect_event(2037)
            self.assertEqual(struct.unpack_from('<i', drag2037)[0], 0)
            _, result2196 = await client.expect_event(2196)
            result, reward_hash, reward_count, is_jackpot = struct.unpack('<iih?', result2196)
            self.assertEqual(result, 0)
            expected_hash = jhash(char['items'][0]['code'])
            if expected_hash >= 0x80000000:
                expected_hash -= 0x100000000
            self.assertEqual(reward_hash, expected_hash)
            self.assertGreaterEqual(reward_count, 1)
            self.assertTrue(is_jackpot)
            # Box was consumed and replaced by a rolled item
            self.assertEqual(len(char['items']), 1)
            self.assertNotEqual(char['items'][0]['code'], 'IRanCashbod1')

            # Card Booster Pack (Type 58: IRanCashEtc260 -> RboxEEtc150R628).
            # Client opens this via JAppPageMonsterCard (page 0x93), not Page_RandomBox (0x41),
            # so the server must send 2603 MonsterCardChangeListNot(from_random_card=True)
            # instead of 2196 RandomboxResultItemNot (which crashes when Page_RandomBox is closed).
            char['items'] = [dict(code='IRanCashEtc260', uid=54, container=bag, slot=0, count=1)]
            session.GameSession.store().save_char('OfflinePlayer', char_id)
            client.send_event(2038, struct.pack('<iqi', 0x7fffffff, 54, 1))
            _, ack2039_card = await client.expect_event(2039)
            self.assertEqual(struct.unpack_from('<i', ack2039_card)[0], 0)
            _, card2603 = await client.expect_event(2603)
            # vector<MonsterCardInfo> (1 elem, 36B) + empty del_cards (10 80) + from_random_card=True (01)
            self.assertEqual(card2603[:2], b'\x10\x81')
            self.assertEqual(card2603[-3:], b'\x10\x80\x01')
            self.assertEqual(len(char['items']), 0)
            acct = session.GameSession.store().account_data('OfflinePlayer')
            self.assertEqual(len(acct['monster_cards']), 1)
            card_code = acct['monster_cards'][0]['code']
            self.assertTrue(card_code.startswith('Card'))
            self.assertEqual(struct.unpack_from('<I', card2603, 10)[0], jhash(card_code))
            _, album2619 = await client.expect_event(2619)
            self.assertEqual(struct.unpack('<I', album2619)[0], jhash(card_code))

            # Opening Card Collection (2601 -> 2602, 2617 -> 2618) returns the collected card
            client.send_event(2601)
            _, list2602 = await client.expect_event(2602)
            self.assertEqual(struct.unpack_from('<I', list2602)[0], 0)
            self.assertIn(struct.pack('<I', jhash(card_code)), list2602)

            client.send_event(2617)
            _, album2618 = await client.expect_event(2618)
            self.assertEqual(album2618, struct.pack('<I', 0) + b'\x10\x81' + struct.pack('<I', jhash(card_code)))

            # Card Book is shared across characters on the same account
            client.send_event(2012, create_request('AltReader', char_class=2))
            _, created_alt = await client.expect_event(2013)
            alt_id = struct.unpack_from('<Q', created_alt, 10)[0]
            client.send_event(2006, struct.pack('<iQ', 0x7fffffff, alt_id))
            await client.expect_event(2007)
            await client.expect_event(2410)

            client.send_event(2601)
            _, alt_list2602 = await client.expect_event(2602)
            self.assertIn(struct.pack('<I', jhash(card_code)), alt_list2602)

            client.send_event(2617)
            _, alt_album2618 = await client.expect_event(2618)
            self.assertEqual(alt_album2618, struct.pack('<I', 0) + b'\x10\x81' + struct.pack('<I', jhash(card_code)))

        self.run_async(self.with_server(scenario))


if __name__ == '__main__':
    unittest.main()
