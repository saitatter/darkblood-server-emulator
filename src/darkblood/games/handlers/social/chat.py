"""Town/party/whisper chat and speaker item handlers."""
from typing import List, TYPE_CHECKING
from darkblood.games.dispatcher import packet_handler
from darkblood.games.network import results
from darkblood.games.network import messages as proto
from darkblood.games.world import GameWorldManager
from darkblood.games.handlers.social.service_base import SocialServiceBase

if TYPE_CHECKING:
    from darkblood.games.session import GameSession


class ChatHandlers(SocialServiceBase):
    @packet_handler(proto.UseSpeakerItemReq)
    async def handle_use_speaker_item(self, correlation: int, req: proto.UseSpeakerItemReq) -> None:
        # eEGS_USE_SPEAKER_ITEM_REQ (0x00790000.c:1992) -> 2129 eEGS_USE_SPEAKER_ITEM_ACK (0x0077F320).
        self.transport.record('use-speaker-req', req, speaker=req.speaker_uid, msg=req.message)
        # Not implemented: refused (JERI_INVALID_STATE) rather than acknowledged as a
        # success that changes nothing (the client would show a result it never got).
        ack = proto.UseSpeakerItemAck(result=results.INVALID_STATE, speaker_uid=req.speaker_uid)
        await self.reply(ack, correlation, note=f'use speaker ack (speaker={req.speaker_uid} msg={req.message[:20]})')


    @packet_handler(proto.ChatReq)
    async def handle_chat(self, correlation: int, req: proto.ChatReq) -> None:
        # eERC_CHAT_REQ (0x007AC5E0) -> 5041 eERC_CHAT_ACK (0x007AC890).
        msg = req.message.strip()
        self.transport.record('chat-req', req, message=msg)

        char = self.current_char()
        char_name = char.get('name', 'Player') if char else 'Player'
        target = req.target
        # Item link: the client sends the linked item's UID (+0x8A) and leaves CharUID
        # (+0x82) and ItemInfoID (+0x92) at -1. The display (0x005402D0) attaches both to
        # the line, and a click asks 6028 (ItemInfoID, CharUID); 6028 looks the item up by
        # UID in that character's items, so ItemInfoID is the item UID.
        link = {}
        if char and req.linked_item_uid != -1 and any(
                int(i.get('uid', 0)) == req.linked_item_uid for i in char['items']):
            link = dict(link_char_uid=int(char['id']), linked_item_uid=req.linked_item_uid,
                        item_info_id=req.linked_item_uid & 0x7FFFFFFF)
        ack = proto.ChatAck(result=0, channel=req.channel, target=target, sender=char_name, message=msg,
                      paint=req.paint, **link)
        await self.reply(ack, correlation, note=f'chat ack ({msg})')
        if not msg:
            return
        # Other players receive the line as an unsolicited 5041 (global handler
        # 0x007AC890). Channel 1 is normal chat (live), 2 a whisper (the handler
        # compares server_key at +0x76 against local bits 54-58 and target name);
        # any other channel goes to the sender's party room.
        recipients = self._chat_recipients(req.channel, target)
        await self.send_to(recipients, ack, f'chat from {char_name} (channel {req.channel})')
        self.transport.record('chat-route', b'', channel=req.channel, target=target, recipients=len(recipients))


    def _chat_recipients(self, channel: int, target: str) -> List['GameSession']:
        """Sessions other than the sender that should see a chat line."""
        world = GameWorldManager.get()
        me = self.session
        if channel == 2:
            player = world.find_player_by_name(target)
            return [player.session] if player is not None and player.session is not me else []
        room = me.dungeon.room
        party_room = room if room is not None and room.info.name != '_singleplay' else None
        if channel != 1 or (party_room is not None and party_room.started):
            # Party channel, or normal chat inside a shared dungeon run.
            return [m for m in party_room.members if m is not me] if party_room is not None else []
        player = world.get_player(me.active_char_id) if me.active_char_id else None
        square = player.square_id if player else me.square_id
        return [p.session for p in world.get_players_in_square(square) if p.session is not me]


    @packet_handler(proto.ChatNotifyReq)
    async def handle_chat_notify(self, correlation: int, req: proto.ChatNotifyReq) -> None:
        # eEGS_CHAT_NOTIFY_REQ (0x004E6D30) -> 2355 eEGS_CHAT_NOTIFY_ACK.
        self.transport.record('chat-notify-req', req, target=req.target_name, category=req.category)
        await self.reply(proto.ChatNotifyAck(result=0), correlation, note='chat notify ack')

