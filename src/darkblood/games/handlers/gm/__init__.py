"""GM console and cheat domain controller composed from character, item, quest and world mixins."""
from darkblood.games.handlers.base import BaseDomainService
from darkblood.games.handlers.gm.character import GmCharacterHandlers
from darkblood.games.handlers.gm.items import GmItemHandlers
from darkblood.games.handlers.gm.quests import GmQuestHandlers
from darkblood.games.handlers.gm.world import GmWorldHandlers


class GmHandlers(
    GmCharacterHandlers,
    GmItemHandlers,
    GmQuestHandlers,
    GmWorldHandlers,
    BaseDomainService,
):
    """Native GM console & cheat domain handlers."""


__all__ = ['GmHandlers']
