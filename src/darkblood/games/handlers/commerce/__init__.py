"""Commerce domain controller composed from stores, cash shop, trade and stalls mixins."""
from darkblood.games.handlers.base import BaseDomainService
from darkblood.games.handlers.commerce.cash_shop import CashShopHandlers
from darkblood.games.handlers.commerce.stalls import StallHandlers
from darkblood.games.handlers.commerce.stores import StoreHandlers, store_record
from darkblood.games.handlers.commerce.trade import TradeHandlers
from darkblood.player_management.characters import free_bag_slots
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from darkblood.games.session import GameSession


class CommerceHandlers(
    StoreHandlers,
    CashShopHandlers,
    TradeHandlers,
    StallHandlers,
    BaseDomainService,
):
    """Store transactions, buybacks, cash packages, Steam integration, trade and stalls."""

    def __init__(self, session: 'GameSession') -> None:
        super().__init__(session)
        # Character UID -> repurchase UID -> (item record, price, sold_at).
        self._repurchase_items_by_character = {}

__all__ = [
    "CommerceHandlers",
    "free_bag_slots",
    "store_record",
]
