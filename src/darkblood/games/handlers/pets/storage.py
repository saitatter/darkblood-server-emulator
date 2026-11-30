"""Pet depot: slot extension and moving pets between the summon list and storage."""
import time

from darkblood.games.dispatcher import packet_handler
from darkblood.games.handlers.pets.service_base import PetServiceBase
from darkblood.games.entities.items import Item, UPDATE_OWNER
from darkblood.games.network import messages as proto, results
from darkblood.player_management.characters import find_by_uid


class PetStorageHandlersMixin(PetServiceBase):
    @packet_handler(proto.PetExtendDepotReq)
    async def handle_pet_extend_depot(self, correlation: int, req: proto.PetExtendDepotReq) -> None:
        # eEGS_PET_EXTEND_DEPOT_REQ (0x007A1030) -> 2499 eEGS_PET_EXTEND_DEPOT_ACK (0x00781990)
        if not 0 <= req.depot_slot_index < 4:
            await self.reply(proto.PetExtendDepotAck(result=results.INVALID_STATE), correlation,
                             note='pet depot extension refused (invalid page)')
            return
        extend_time = 30 * 86400
        wire_items = []
        char = self.current_char()
        if char is not None:
            pet_extend = list(char.get('pet_depot_extend', [0, 0, 0, 0]))
            slot = req.depot_slot_index
            while len(pet_extend) <= slot:
                pet_extend.append(0)
            now = int(time.time())
            deadlines = char.setdefault('pet_depot_extend_expires', {})
            key = str(slot)
            previous_deadline = int(deadlines.get(key, now + int(pet_extend[slot])))
            deadlines[key] = max(now, previous_deadline) + extend_time
            pet_extend[slot] = deadlines[key] - now
            char['pet_depot_extend'] = pet_extend
            items = char['items']
            used = find_by_uid(items, req.item_uid)
            if used is not None:
                rem = int(used.get('count', 1)) - 1
                if rem <= 0:
                    items.remove(used)
                    wire_items.append(Item(
                        owner=UPDATE_OWNER,
                        uid=0,
                        code='',
                        container=used.get('container', 3),
                        slot=used.get('slot', 0),
                        count=0,
                    ))
                else:
                    used['count'] = rem
                    wire_items.append(Item(owner=UPDATE_OWNER, **used))
            self.save_char()
        await self.reply(
            proto.PetExtendDepotAck(result=0, depot_slot_index=req.depot_slot_index,
                              extend_time=extend_time, items=wire_items),
            correlation, note=f'pet extend depot ack (slot={req.depot_slot_index}, time={extend_time})',
        )

    @packet_handler(proto.PetSwitchStorageReq)
    async def handle_pet_switch_storage(self, correlation: int, req: proto.PetSwitchStorageReq) -> None:
        # eEGS_PET_SWITCH_STORAGE_REQ (0x007A0D00) -> 2501 eEGS_PET_SWITCH_STORAGE_ACK (0x007A0E30)
        char = self.current_char()
        source_slot, target_slot = req.move_slot_index, req.target_slot_index
        if char and min(source_slot, target_slot) >= 0 and source_slot != target_slot:
            pets_by_slot = {pet.get('slot', -1): pet for pet in char['pets']}
            source = pets_by_slot.get(source_slot)
            target = pets_by_slot.get(target_slot)
            if source is not None:
                source['slot'] = target_slot
            if target is not None:
                target['slot'] = source_slot
            if source is not None or target is not None:
                self.save_char()

        await self.reply(
            proto.PetSwitchStorageAck(result=0, move_slot_index=req.move_slot_index,
                                target_slot_index=req.target_slot_index),
            correlation, note=f'pet switch storage ack ({req.move_slot_index}->{req.target_slot_index})',
        )
