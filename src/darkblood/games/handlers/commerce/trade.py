"""Player-to-player trade request, item/gold staking and completion."""
from darkblood.games.dispatcher import packet_handler
from darkblood.games.handlers.commerce.service_base import CommerceServiceBase
from darkblood.games.network import results
from darkblood.games.network import messages as proto


class TradeHandlers(CommerceServiceBase):
    @packet_handler(proto.RequestTradeReq)
    async def handle_request_trade(self, correlation: int, req: proto.RequestTradeReq) -> None:
        # eERC_REQUEST_TRADE_REQ -> 5070 eERC_REQUEST_TRADE_ACK (0x00770E50).
        self.transport.record('trade-request-req', req, target=req.target_uid)
        target = self.find_char(req.target_uid) or {}
        ack = proto.RequestTradeAck(result=0, target_uid=req.target_uid, target_name=target.get('name', ''),
                              level=min(int(target.get('level', 1)), 0xFF), job=int(target.get('char_class', 0)) & 0xFF)
        await self.reply(ack, correlation, note=f'trade request ack (target={req.target_uid})')


    @packet_handler(proto.AcceptRequestTradeReq)
    async def handle_accept_request_trade(self, correlation: int, req: proto.AcceptRequestTradeReq) -> None:
        # eERC_ACCEPT_REQUEST_TRADE_REQ -> 5072 eERC_ACCEPT_REQUEST_TRADE_ACK (0x007587B0).
        self.transport.record('trade-accept-request-req', req, source=req.source_uid)
        my_uid = self.char_id
        # Not implemented: refused (JERI_INVALID_STATE) rather than acknowledged as a
        # success that changes nothing (the client would show a result it never got).
        ack = proto.AcceptRequestTradeAck(result=results.INVALID_STATE, source_uid=req.source_uid, target_uid=my_uid)
        await self.reply(ack, correlation, note='trade accept request ack')


    @packet_handler(5073)
    async def handle_cancel_trade(self, correlation: int, body: bytes) -> None:
        # eERC_CANCEL_TRADE_REQ -> 5074 eERC_CANCEL_TRADE_ACK (0x0077DE00).
        self.transport.record('trade-cancel-req', body)
        ack = proto.CancelTradeAck(result=0, items=[])
        await self.reply(ack, correlation, note='trade cancel ack')


    @packet_handler(proto.InsertTradeItemReq)
    async def handle_insert_trade_item(self, correlation: int, req: proto.InsertTradeItemReq) -> None:
        # eERC_INSERT_TRADE_ITEM_REQ -> 5076 eERC_INSERT_TRADE_ITEM_ACK (0x0077D980).
        self.transport.record('trade-insert-item-req', req, item_uid=req.item_uid, slot=req.slot)
        # Not implemented: refused (JERI_INVALID_STATE) rather than acknowledged as a
        # success that changes nothing (the client would show a result it never got).
        ack = proto.InsertTradeItemAck(result=results.INVALID_STATE, items=[])
        await self.reply(ack, correlation, note=f'trade insert item ack (item={req.item_uid})')


    @packet_handler(proto.DeleteTradeItemReq)
    async def handle_delete_trade_item(self, correlation: int, req: proto.DeleteTradeItemReq) -> None:
        # eERC_DELETE_TRADE_ITEM_REQ -> 5078 eERC_DELETE_TRADE_ITEM_ACK (0x0077DBB0).
        self.transport.record('trade-delete-item-req', req, item_uid=req.item_uid,
                              destination_bag_id=req.destination_bag_id)
        # Not implemented: refused (JERI_INVALID_STATE) rather than acknowledged as a
        # success that changes nothing (the client would show a result it never got).
        ack = proto.DeleteTradeItemAck(result=results.INVALID_STATE, items=[])
        await self.reply(ack, correlation, note=f'trade delete item ack (item={req.item_uid})')


    @packet_handler(proto.UpdateTradeArReq)
    async def handle_update_trade_ar(self, correlation: int, req: proto.UpdateTradeArReq) -> None:
        # eERC_UPDATE_TRADE_AR_REQ -> 5080 eERC_UPDATE_TRADE_AR_ACK (0x00758940).
        self.transport.record('trade-update-ar-req', req, gold=req.gold)
        my_uid = self.char_id
        # Not implemented: refused (JERI_INVALID_STATE) rather than acknowledged as a
        # success that changes nothing (the client would show a result it never got).
        ack = proto.UpdateTradeArAck(result=results.INVALID_STATE, char_uid=my_uid, gold=req.gold)
        await self.reply(ack, correlation, note=f'trade update ar ack (gold={req.gold})')


    @packet_handler(5081)
    async def handle_accept_trade(self, correlation: int, body: bytes) -> None:
        # eERC_ACCEPT_TRADE_REQ -> 5082 eERC_ACCEPT_TRADE_ACK (0x0078EB40).
        self.transport.record('trade-accept-req', body)
        my_uid = self.char_id
        # Not implemented: refused (JERI_INVALID_STATE) rather than acknowledged as a
        # success that changes nothing (the client would show a result it never got).
        ack = proto.AcceptTradeAck(result=results.INVALID_STATE, char_uid=my_uid, accepted=True)
        await self.reply(ack, correlation, note='trade accept ack')


    @packet_handler(5083)
    async def handle_finally_accept_trade(self, correlation: int, body: bytes) -> None:
        # eERC_FINALLY_ACCEPT_TRADE_REQ -> 5084 eERC_FINALLY_ACCEPT_TRADE_ACK.
        self.transport.record('trade-finally-accept-req', body)
        # Not implemented: refused (JERI_INVALID_STATE) rather than acknowledged as a
        # success that changes nothing (the client would show a result it never got).
        ack = proto.FinallyAcceptTradeAck(result=results.INVALID_STATE)
        await self.reply(ack, correlation, note='trade finally accept ack')

