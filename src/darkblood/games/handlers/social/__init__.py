"""Social domain controller composed from friends, chat, party and guild mixins
(founding/membership, administration, broker/siege)."""
from darkblood.games.handlers.base import BaseDomainService
from darkblood.games.handlers.social.chat import ChatHandlers
from darkblood.games.handlers.social.friends import FriendsHandlers
from darkblood.games.handlers.social.guild import GuildHandlers
from darkblood.games.handlers.social.guild_admin import GuildAdminHandlers
from darkblood.games.handlers.social.guild_siege import GuildSiegeHandlers
from darkblood.games.handlers.social.party import PartyHandlers
from darkblood.games.handlers.social.profile import ProfileHandlers


class SocialHandlers(
    FriendsHandlers,
    ProfileHandlers,
    ChatHandlers,
    PartyHandlers,
    GuildHandlers,
    GuildAdminHandlers,
    GuildSiegeHandlers,
    BaseDomainService,
):
    """Friends, chat, party, teaching, guild and social notifications."""
