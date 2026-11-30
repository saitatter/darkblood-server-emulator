"""Arena: Extended arena room, square, team, league stat and random matching handlers."""
from __future__ import annotations

from copy import deepcopy
import sqlite3

from darkblood.games.network import messages as proto
from darkblood.games.dispatcher import packet_handler
from darkblood.games.handlers.arena.league import league_arena_info, record_league_match_result
from darkblood.games.handlers.arena.service_base import ArenaServiceBase
from darkblood.games.handlers.arena.state import ArenaMatch
from darkblood.games.network import results
from darkblood.player_management.characters import gold_of


class ArenaExtendedHandlers(ArenaServiceBase):
    # Extended Arena Room, Square, Team, League CharStat & Random Matching

    @packet_handler(proto.ArenaJoinLayerReq)
    async def handle_arena_join_layer(self, correlation: int, req: proto.ArenaJoinLayerReq) -> None:
        square_id = self._current_arena_square_id or 101
        await self.reply(
            proto.ArenaJoinLayerAck(
                result=0,
                arena_square_uid=square_id,
                join_layer_net_id=req.layer_net_id,
                join_square_uid=square_id,
            ),
            correlation, note=f'arena join layer ack (square={square_id} layer={req.layer_net_id})',
        )
        await self.send_msg(proto.ArenaJoinLayerNot(players=[]), note='arena join layer roster')

    @packet_handler(proto.ArenaBanishUserReq)
    async def handle_arena_banish_user(self, correlation: int, req: proto.ArenaBanishUserReq) -> None:
        await self.reply(proto.ArenaBanishUserAck(result=0), correlation,
                         note=f'arena banish user ack (target={req.target_uid})')

    @packet_handler(proto.ArenaChangeRoomHostReq)
    async def handle_arena_change_room_host(self, correlation: int, req: proto.ArenaChangeRoomHostReq) -> None:
        room_id = self._current_arena_room_id
        room = self.arena.rooms.get(room_id) if room_id is not None else None
        char_uid, _, _, _ = self._get_active_char_info()
        new_host_uid = self.char_id_from_uid(req.new_host_uid)
        members = self.arena.room_members.get(room_id, []) if room_id is not None else []
        if room is None or room.host_uid != char_uid or not any(m['uid'] == new_host_uid for m in members):
            await self.reply(proto.ArenaChangeRoomHostAck(result=results.INVALID_STATE), correlation,
                             note='arena change room host refused')
            return

        room.host_uid = new_host_uid
        ack = proto.ArenaChangeRoomHostAck(new_host_uid=new_host_uid)
        peers = [m.get('session') for m in members if m.get('session') is not self.session]
        await self.reply(ack, correlation, note=f'arena change room host ack (host={new_host_uid})')
        await self.send_to(peers, ack, f'arena host changed ({new_host_uid})')

    @packet_handler(proto.ArenaStartGameReq)
    async def handle_arena_start_game(self, correlation: int, req: proto.ArenaStartGameReq) -> None:
        room_id = self._current_arena_room_id
        room = self.arena.rooms.get(room_id) if room_id is not None else None
        members = self.arena.room_members.get(room_id, []) if room_id is not None else []
        if (room_id is None or room is None or room.host_uid != self.char_id
                or not any(m['uid'] == self.char_id and m['session'] is self.session for m in members)):
            await self.reply(proto.ArenaStartGameAck(result=results.INVALID_STATE), correlation,
                             note='arena start refused (not the room host)')
            return
        match = self.arena.room_matches.get(room_id)
        if match is not None and match.result is None:
            await self.reply(proto.ArenaStartGameAck(result=results.ALREADY_PLAY_GAME), correlation,
                             note='arena start refused (match active)')
            return
        self.arena.room_matches[room_id] = ArenaMatch(tuple((m['session'].account, m['uid']) for m in members))
        await self.reply(proto.ArenaStartGameAck(result=0, rand_sync=1, played_map_id=1), correlation,
                         note='arena start game ack')

    @packet_handler(proto.ArenaFinishGameReq)
    async def handle_arena_finish_game(self, correlation: int, req: proto.ArenaFinishGameReq) -> None:
        """Opcode 5180 (eERC_ARENA_FINISH_GAME_REQ) -> 5179 (eERC_ARENA_FINISH_GAME_NOT).

        Records one outcome for the participants at match start and broadcasts
        their updated `LeagueArenaCharInfo` snapshots.
        """
        room_id = self._current_arena_room_id
        room = self.arena.rooms.get(room_id) if room_id is not None else None
        members = self.arena.room_members.get(room_id, []) if room_id is not None else []
        match = self.arena.room_matches.get(room_id) if room_id is not None else None
        caller = self.current_char()
        if caller is None:
            await self.send_msg(proto.ArenaFinishGameNot(result=results.NO_EXIST_CHAR),
                                note='arena finish game refused (no char)')
            return

        caller_key = (self.account, caller['id'])
        if (room is None or match is None or caller_key not in match.participants
                or not any(m['uid'] == caller['id'] and m['session'] is self.session for m in members)):
            await self.send_msg(proto.ArenaFinishGameNot(result=results.INVALID_STATE),
                                note='arena finish refused (no match for player)')
            return
        if match.result is not None:
            await self.send_msg(match.result, note='arena finish repeated (settled result)')
            return

        store = self.store()
        participants = {key: char for key in match.participants if (char := store.get(*key)) is not None}
        old_stats = {key: deepcopy(char['league_arena']) for key, char in participants.items()}
        # The existing emulator policy treats the first reporter as the winner.
        record_league_match_result([caller], [char for key, char in participants.items() if key != caller_key])
        try:
            store.save_chars(participants)
        except sqlite3.Error:
            for key, char in participants.items():
                char['league_arena'] = old_stats[key]
            await self.send_msg(proto.ArenaFinishGameNot(result=results.INVALID_STATE),
                                note='arena finish refused (storage failure)')
            return

        league_map = {char['id']: league_arena_info(char) for char in participants.values()}
        notice = proto.ArenaFinishGameNot(
            result=0,
            arena_info={uid: proto.ArenaGradeInfo() for uid in league_map},
            league_info=league_map,
            arena_type=room.game_mode,
            arena_mode=room.map_id,
            streak_win=league_map[caller['id']].win_streak,
        )
        match.result = notice
        await self.send_to(
            [m['session'] for m in members if (m['session'].account, m['uid']) in participants],
            notice,
            f'arena finish game not (room={room_id}, players={len(participants)})',
        )

    @packet_handler(proto.ArenaReadyGameReq)
    async def handle_arena_ready_game(self, correlation: int, req: proto.ArenaReadyGameReq) -> None:
        room_id = self._current_arena_room_id
        members = self.arena.room_members.get(room_id, []) if room_id is not None else []
        sender = next((member for member in members if member.get('session') is self.session), None)
        if sender is None or sender['uid'] != self.char_id:
            await self.reply(proto.ArenaReadyGameAck(result=results.INVALID_STATE), correlation,
                             note='arena ready refused (not in room)')
            return

        ack = proto.ArenaReadyGameAck(char_uid=sender['uid'], is_ready=req.is_ready)
        peers = [member.get('session') for member in members if member is not sender]
        await self.reply(ack, correlation, note=f'arena ready game ack (ready={req.is_ready})')
        await self.send_to(peers, ack, f'arena room member ready ({sender["uid"]}: {req.is_ready})')

    @packet_handler(proto.ArenaRandomMatchingRequestReq)
    async def handle_arena_random_matching_request(self, correlation: int, req: proto.ArenaRandomMatchingRequestReq) -> None:
        await self.reply(proto.ArenaRandomMatchingRequestAck(result=0), correlation,
                         note='arena random matching request ack')

    @packet_handler(proto.ArenaChangeRoomCharInfoReq)
    async def handle_arena_change_room_char_info(self, correlation: int, req: proto.ArenaChangeRoomCharInfoReq) -> None:
        char_uid, _, _, _ = self._get_active_char_info()
        await self.reply(
            proto.ArenaChangeRoomCharInfoAck(result=0, char_uid=char_uid, team_id=req.team_id, is_ready=req.is_ready),
            correlation, note=f'arena change room char info ack (team={req.team_id})',
        )

    @packet_handler(proto.ArenaChangeSlotCharInfoReq)
    async def handle_arena_change_slot_char_info(self, correlation: int, req: proto.ArenaChangeSlotCharInfoReq) -> None:
        await self.reply(proto.ArenaChangeSlotCharInfoAck(result=0), correlation,
                         note='arena change slot char info ack')

    @packet_handler(proto.ArenaTeamBanishReq)
    async def handle_arena_team_banish(self, correlation: int, req: proto.ArenaTeamBanishReq) -> None:
        await self.reply(proto.ArenaTeamBanishAck(result=0), correlation,
                         note=f'arena team banish ack (target={req.target_uid})')

    @packet_handler(proto.ArenaTeamChangeHostReq)
    async def handle_arena_team_change_host(self, correlation: int, req: proto.ArenaTeamChangeHostReq) -> None:
        await self.reply(proto.ArenaTeamChangeHostAck(result=0, new_host_uid=req.new_host_uid), correlation,
                         note=f'arena team change host ack (host={req.new_host_uid})')

    @packet_handler(proto.ArenaChangeTeamInfoReq)
    async def handle_arena_change_team_info(self, correlation: int, req: proto.ArenaChangeTeamInfoReq) -> None:
        team_id = self._current_arena_team_id
        team = self.arena.teams.get(team_id) if team_id is not None else None
        char_uid, _, _, _ = self._get_active_char_info()
        if team is None or not char_uid or team.leader_uid != char_uid:
            await self.reply(proto.ArenaChangeTeamInfoAck(result=results.INVALID_STATE), correlation,
                             note='arena change team info refused')
            return

        team.team_type = req.team_type
        team.team_name = req.team_name
        await self.reply(proto.ArenaChangeTeamInfoAck(result=0, team_type=team.team_type, team_name=team.team_name),
                         correlation, note=f'arena change team info ack ({req.team_name})')

    @packet_handler(proto.LeagueSeasonArenaCharStatUpdateReq)
    async def handle_league_season_arena_charstat_update(self, correlation: int, req: proto.LeagueSeasonArenaCharStatUpdateReq) -> None:
        char = self.current_char()
        if char is not None:
            char['league_season_stat'] = dict(req.season_stat)
            self.save_char()
        await self.reply(proto.LeagueSeasonArenaCharStatUpdateAck(result=0, season_stat=req.season_stat),
                         correlation, note='league season arena charstat update ack')

    @packet_handler(proto.LeagueSeasonArenaCharStatInitReq)
    async def handle_league_season_arena_charstat_init(self, correlation: int, req: proto.LeagueSeasonArenaCharStatInitReq) -> None:
        char = self.current_char()
        cur_ar = gold_of(char)
        if char is not None:
            char['league_season_stat'] = {}
            self.save_char()
        await self.reply(proto.LeagueSeasonArenaCharStatInitAck(result=0, cur_ar=cur_ar, season_init_stat_cnt=1),
                         correlation, note='league season arena charstat init ack')
