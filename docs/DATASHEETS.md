# Gameplay data coverage

Run `cargo run --locked -p darkblood-tools --example datasheets -- DICTIONARY_DIRECTORY` from the repository root. Add `--check` for baseline comparison. No Lua is executed.

## Normalized tables

Source families are investigation leads. See section counts below for the original units. Extracted counts exclude TSV headers. Loaded counts use runtime keys or flattened groups. Joining, filtering and expansion change cardinality. Tests show matching server test names, without asserting execution or field coverage. Client checks come only from the associated human checklist. A dash means unmeasured.

| Table | Related source | Extracted | Loaded | Area | Test leads | Client |
|---|---|---:|---:|---|---|---|
| character/guild_skills | guildskill | 119 | 119 | Social | 3 e.g. guild_founding_funds_siege_and_membership_flow | 0/17 |
| world/castles | siege | 16 | 16 | Siege | 1 e.g. guild_founding_funds_siege_and_membership_flow | 0/7 |
| character/achievements | achieve | 448 | 448 | Achievements | 3 e.g. achievement_group_requires_both_members_and_unlocks_title_once | 0/402 |
| character/char_stats | charstat | 343 | 343 | Classes | - | 0/49 |
| character/levelup_ap | levelup | 50 | 50 | Level-up | 1 e.g. dungeon_combat_monster_exp_level_up_loot_pickup_and_finish_rewards | 0/343 |
| character/starter_equipment | defaultequipitem | 64 | 64 | Classes | 1 e.g. starter_gear_and_knight_appearance | 0/49 |
| character/tutorial_rewards | tutorialreward | 5 | 5 | Classes | 1 e.g. tutorial_clear_resends_worn_gear_and_implied_join_layer_works | 0/49 |
| economy/cash_items | item_cash | 1026 | 1026 | Shop | 2 e.g. cash_shop_buy_and_open_random_box | 0/725 |
| economy/cash_packages | item_cash | 2216 | 2216 | Shop | 2 e.g. cash_shop_buy_and_open_random_box | 0/725 |
| economy/cash_shop | item_cash | 771 | 771 | Shop | 2 e.g. cash_shop_buy_and_open_random_box | 0/725 |
| economy/life_water | dungeonpenalty | 60 | 60 | Dungeon-maps | 2 e.g. penalty_escalates_steps_and_expires | 0/1470 |
| economy/npcs | npc | 423 | 423 | NPCs | - | 0/264 |
| economy/stores | storelist | 1825 | 1825 | Shop | 2 e.g. character_defaults_and_sqlite_store_invariants | 0/725 |
| items/avatar_zam_slots | avatarmerge | 1152 | 1152 | Equipment | - | 0/11979 |
| items/dye_items | item_* | 98 | 98 | Dyes | 1 e.g. mount_dye_is_stored_on_the_riding_and_pushed_to_the_client | 0/71 |
| items/equip_index | item_* | 4667 | 4667 | Equipment | 2 e.g. equip_slot_rules | 0/11979 |
| items/item_durabilities | item_* | 4431 | 4431 | Equipment | 1 e.g. secondary_handlers_parity_taming_bulk_durability_proficiency_guild_arena_achieve | 0/11979 |
| items/item_fields | item_* | 7696 | 7696 | Items | 4 e.g. chat_5040_normal_whisper_and_item_links | 0/6002 |
| items/item_overlap | item_overlap | 152 | 152 | Items | 2 e.g. drag_merges_stacks_partial_delete_and_full_delete_clears_quickslots | 0/6002 |
| items/magic_stones | item_magicstone | 429 | 429 | Enchants | 1 e.g. costume_gems_and_magic_enchants_fill_item_sockets | 0/75 |
| items/mark_items | mark | 181 | 181 | Equipment | - | 0/11979 |
| items/mark_penalties | mark | 10 | 10 | Equipment | - | 0/11979 |
| items/mount_items | riding | 94 | 94 | Mounts | 1 e.g. mount_dye_is_stored_on_the_riding_and_pushed_to_the_client | 0/261 |
| items/random_attribute_groups | item_* | 5868 | 3032 | Equipment | - | 0/11979 |
| items/random_attribute_items | item_* | 3706 | 3706 | Equipment | - | 0/11979 |
| items/random_box_criteria | item_randombox | 351 | 351 | Items | 2 e.g. cash_shop_buy_and_open_random_box | 0/6002 |
| items/random_box_groups | item_randombox | 2579 | 2579 | Items | 2 e.g. cash_shop_buy_and_open_random_box | 0/6002 |
| items/random_box_states | item_randombox | 197 | 197 | Items | 2 e.g. cash_shop_buy_and_open_random_box | 0/6002 |
| items/untradeable_items | item_* | 1176 | 1176 | Items | 1 e.g. atomic_two_player_trade_depot_ar_stalls_and_mail_return | 0/6002 |
| items/zam_gems | avatarmerge | 114 | 114 | Equipment | 1 e.g. costume_gems_and_magic_enchants_fill_item_sockets | 0/11979 |
| life_skills/fish_groups | fishing | 269 | 269 | Fishing | 1 e.g. inventory_crafting_pets_cards_and_fishing_parity | 0/6 |
| life_skills/fishing | fishing | 6 | 6 | Fishing | 1 e.g. inventory_crafting_pets_cards_and_fishing_parity | 0/6 |
| life_skills/fishing_boost_groups | fishing | 5 | 17 | Fishing | 1 e.g. inventory_crafting_pets_cards_and_fishing_parity | 0/6 |
| life_skills/fishing_items | fishing | 22 | 22 | Fishing | 1 e.g. inventory_crafting_pets_cards_and_fishing_parity | 0/6 |
| life_skills/gathering | gathering | 12 | 12 | Gathering | - | 0/12 |
| life_skills/gtargets | maplist | 829 | 829 | Gathering | - | 0/12 |
| life_skills/life_recipes | makingkairo | 1947 | 1947 | Crafting | 1 e.g. inventory_crafting_pets_cards_and_fishing_parity | 0/1626 |
| life_skills/life_skills | makingkairo | 34 | 34 | Crafting | 1 e.g. inventory_crafting_pets_cards_and_fishing_parity | 0/1626 |
| life_skills/making | making | 1947 | 1947 | Crafting | 1 e.g. inventory_crafting_pets_cards_and_fishing_parity | 0/1626 |
| life_skills/targets | maplist | 20 | 20 | Gathering | - | 0/12 |
| pets/pet_feeds | pet | 3 | 3 | Pets | 2 e.g. inventory_crafting_pets_cards_and_fishing_parity | 0/75 |
| pets/pet_forms | pet | 25 | 25 | Pets | 2 e.g. inventory_crafting_pets_cards_and_fishing_parity | 0/75 |
| pets/pet_level_exp | pet | 80 | 80 | Pets | 2 e.g. inventory_crafting_pets_cards_and_fishing_parity | 0/75 |
| pets/pet_satiety | pet | 7 | 7 | Pets | 2 e.g. inventory_crafting_pets_cards_and_fishing_parity | 0/75 |
| quests/quest_chains | quest_* | 964 | 845 | Quests | 1 e.g. quest_offer_items_monster_kill_progress_and_class_promotion | 0/3531 |
| quests/quest_item_groups | quest_* | 1062 | 1062 | Quests | 1 e.g. quest_offer_items_monster_kill_progress_and_class_promotion | 0/3531 |
| quests/quest_missions | quest_* | 964 | 964 | Quest-steps | 1 e.g. quest_offer_items_monster_kill_progress_and_class_promotion | 0/948 |
| quests/quest_promotions | quest_promotion | 22 | 22 | Promotions | 3 e.g. invite_accept_and_leader_promotion | 0/22 |
| quests/quest_temp_skills | quest_promotion | 56 | 56 | Promotions | 3 e.g. invite_accept_and_leader_promotion | 0/22 |
| quests/quests | quest_* | 12153 | 12153 | Quests | 1 e.g. quest_offer_items_monster_kill_progress_and_class_promotion | 0/3531 |
| skills/skill_formulas | skill | 3586 | 3586 | Skills | 3 e.g. cash_shop_roulette_and_skills_parity | 0/10758 |
| skills/skills | skill | 5567 | 5567 | Skills | 3 e.g. cash_shop_roulette_and_skills_parity | 0/10758 |
| world/citadel_prizes | dungeonreward | 770 | 770 | Citadel-ranks | 5 e.g. citadel_boxes_are_incremental_and_replayed_rounds_do_not_pay_twice | 0/32 |
| world/citadel_rank_rewards | dungeonseason | 40 | 40 | Citadel-ranks | 5 e.g. citadel_boxes_are_incremental_and_replayed_rounds_do_not_pay_twice | 0/32 |
| world/citadel_rounds | citadel | 10 | 10 | Citadel-ranks | 5 e.g. citadel_boxes_are_incremental_and_replayed_rounds_do_not_pay_twice | 0/32 |
| world/cronos_choices | cronos | 13 | 200 | Cronos | 1 e.g. cronos_and_forest_claims_persist_and_reject_replays | 0/8 |
| world/cronos_periods | cronos | 1 | 4 | Cronos | 1 e.g. cronos_and_forest_claims_persist_and_reject_replays | 0/8 |
| world/dungeon_entry_rules | maplist | 16 | 16 | Entry-rules | 4 e.g. dungeon_combat_monster_exp_level_up_loot_pickup_and_finish_rewards | 0/32 |
| world/dungeon_maps | maplist | 245 | 245 | Dungeon-maps | 4 e.g. dungeon_combat_monster_exp_level_up_loot_pickup_and_finish_rewards | 0/1470 |
| world/dungeon_reward_dungeons | dungeonreward | 613 | 613 | Dungeon-maps | 4 e.g. dungeon_combat_monster_exp_level_up_loot_pickup_and_finish_rewards | 0/1470 |
| world/dungeon_reward_prizes | dungeonreward | 218 | 218 | Dungeon-maps | 4 e.g. dungeon_combat_monster_exp_level_up_loot_pickup_and_finish_rewards | 0/1470 |
| world/explore_durations | explore | 4 | 4 | Explore | 1 e.g. cronos_and_forest_claims_persist_and_reject_replays | 0/7 |
| world/explore_prizes | explore | 19 | 19 | Explore | 1 e.g. cronos_and_forest_claims_persist_and_reject_replays | 0/7 |
| world/looting_groups | itemlooting | 146 | 578 | Monsters | 1 e.g. dungeon_combat_monster_exp_level_up_loot_pickup_and_finish_rewards | 0/3412 |
| world/looting_items | itemlooting | 549 | 549 | Monsters | 1 e.g. dungeon_combat_monster_exp_level_up_loot_pickup_and_finish_rewards | 0/3412 |
| world/looting_monsters | itemlooting | 2745 | 2745 | Monsters | 1 e.g. dungeon_combat_monster_exp_level_up_loot_pickup_and_finish_rewards | 0/3412 |
| world/map_gates | maplist | 9 | 44 | Dungeon-maps | 4 e.g. dungeon_combat_monster_exp_level_up_loot_pickup_and_finish_rewards | 0/1470 |
| world/money_drops | item_moneysetting | 300 | 300 | Monsters | - | 0/3412 |
| world/monster_ai | monster | 923 | 923 | Monsters | 2 e.g. dungeon_combat_monster_exp_level_up_loot_pickup_and_finish_rewards | 0/3412 |
| world/monsters | monster | 3749 | 3749 | Monsters | 2 e.g. dungeon_combat_monster_exp_level_up_loot_pickup_and_finish_rewards | 0/3412 |
| world/waypoint_costs | waypoint | 110 | 110 | Waypoints | - | 0/11 |
| world/waypoint_level_ratios | waypoint | 60 | 60 | Waypoints | - | 0/11 |
| world/waypoints | waypoint | 11 | 11 | Waypoints | - | 0/11 |

## Source sections

Counts include every literal top-level record inside a Load table, including repeated calls. A function-only dictionary has no row count. Fields absent from related TSV headers are candidates for review. Renames, derived values and unrelated uses of the same name can affect the comparison.

| Dictionary | Section | Records | Unmatched top-level fields |
|---|---|---:|---|
| achieve | LoadAchieveInfo | 448 | AchieveDivision, AchievePoint, AchieveReward, Category, GoalAmount, IconFile, Name, NextAchieveID, SubCategory, Summary |
| achieve | LoadCategory | 7 | Category, CategoryName, UIOrder |
| achieve | LoadRewardInfo | 37 | AchieveRewardID, RewardObjID, RewardType |
| achieve | LoadSubCategory | 8 | Category, SubCategory, SubCategoryName, UIOrder |
| arena | LoadArenaMap | 5 | MapFile, MapID, MapImgfile, MapName, Type |
| arena | LoadAttribute | 13 | Attribute, AttributeID |
| arena | LoadCaptain | 1 | EffectID |
| arena | LoadEffect | 1608 | ActiveSound, Aura, AuraEffect, AuraMaintainTime, AuraSound, AuraTarget, Command1, Command2, Division, EffectID, EffectName, Generator, GeneratorEffectID, GeneratorTarget, GeneratorValue, GroupID, Icon, IconToolTip, InputCount, MaintainTime, ReleaseEffect, RepeatNum, SkillItemToolTip, UnitToolTip, UseEffect, VisualEffect, WeaponType |
| arena | LoadEpic | 1 | Distance, EffectID |
| arena | LoadGuildSetting | 1 | LosePoint, MatchingPoint, RecoverValue, WinPoint |
| arena | LoadItem | 13 | AfterDelay, Attribute, BeforeDelay, DelayType, Demand1Class, DemandBClass, DemandLv, DemandPlayState, DropImgFilePath, Grade, Hold, IconImgFilePath, ItemID, Name, ReTraded, Tar_Rng, Target, ToolTip, Type, UserUsed |
| arena | LoadItemEx | 13 | Desc, ItemID |
| arena | LoadItemGenGroup | 1 | GMinDiff, GProp, GroupID, InpPow, Item, MaxGenCount, RegenTime |
| arena | LoadRage | 1 | EffectID, HPRate, SoundID |
| arena | LoadSkillRevise | 3582 | AtkAddValue, AtkValue, CreateChakraType, DelayParam1, DelayParam2, DelayType, ID, Lv, Name, PreReuseDelay, ReuseDelay, SkillEffect, WasteChakra, WasteChakraType, WasteHP, WasteItem, WasteMP, WasteMPRate |
| arena | LoadSkillRevisePVPTeam | 312 | AtkAddValue, AtkValue, DelayParam1, DelayParam2, DelayType, ID, Lv, Name, PreReuseDelay, ReuseDelay, SkillEffect, WasteChakra, WasteChakraType, WasteHP, WasteItem, WasteMP, WasteMPRate |
| arena | LoadTeamSetting | 1 | CaptainPoint, CaptainRegenTime, KillPoint, LimitTime, LoseExp, UnitRegenTime, WinExp, WinPoint |
| arenagrowth | LoadArenaGrade | 27 | Grade, GradeIndex, LoseExp, LosePoint, LvDownPenaltyExp, LvUpBonusExp, LvUpExp, TagControlValue, TeamControlValue, WinExp, WinPoint |
| arenagrowth | LoadControlValue | 1 | ControlValue, ControlValue2, MinLv |
| arenaseason | LoadAIAbility | 65 | AddCancelAvoidTime, AddCautionGap, AtkRate, AtkSpeed, AttackDelay, AttackRangeRate, BreakDefenceProb, BreakProb, CooltimeSpeedRate, CriticalProb, DashProb, DefenceRate, DisableSkill, Job, Ladder, MagicAtkRate, MagicDefenceRate, MaxHPRate, MoveSpeed |
| arenaseason | LoadAIMatchingSetting | 17 | Ladder, LoseAIMatchingPoint, TimeoutAIMatchingPoint |
| arenaseason | LoadArenaReward | 32 | Rank, RewardItem |
| arenaseason | LoadSeasonBaseStat | 21 | ApplyInfo, Demand1Class, DemandBClass |
| arenaseason | LoadSeasonSetting | 1 | BaseSupplyStat, CloseHour, DailyLimitPoint, LimitPoint, MaxAIMatchingPointLose, MaxAIMatchingPointTimeout, OpenHour, SeasonLength, WinPoint |
| arenaseason | LoadSeasonStatValue | 15 | ApplyType, StatType, ValueInfo |
| arenaseason | LoadSeasonSummonAbility | 4 | GradeAbility, WarSpeedRate |
| arenaseason | LoadStatExp | 69 | IncreaseExp, StatPoint |
| arenaseason | LoadStatInitPrice | 8 | Count, StatInitPrice |
| avatarmerge | LoadEffect | 231 | Division, EffectID, IconToolTip, RepeatNum, SkillItemToolTip |
| avatarmerge | LoadMergeEffect | 49 | AvatarGroup, EquipType, Job, SelectEffectID |
| avatarmerge | LoadMergeGroup | 48 | AttributeID, DemandBClass, EquipType, GroupID, Type |
| avatarmerge | LoadMergeProb | 5 | GroupNormal, RareAvatarProb, UseOnlyGroup, UseZamAvatar |
| avatarmerge | LoadMergeWeight | 15 | AvatarGrade, AvatarMergeWeight, ZamGrade, ZamLv |
| avatarmerge | LoadZamPriceValue | 3 | ZamLv, ZamPriceValue |
| avatarmerge | LoadZamResultProb | 18 | ResultZam, SumZamPrice |
| champ | LoadBuffChanging | 2 | BuffID, ChangeTime, TargetBuffID |
| champ | LoadChampEffect | 11 | EffectID, ID |
| champ | LoadChampEffectOverlap | 2 | EffectID, ID |
| champ | LoadChampSummonRevise | 15 | EffectID, Revise |
| champ | LoadEffect | 15 | Aura, AuraDist, AuraEffect, AuraTarget, ChampPrefix, Division, EffectID, EffectName, Generator, GeneratorEffectID, GeneratorTarget, GeneratorValue, GroupID, Icon, IconToolTip, InforceColorB, InforceColorG, InforceColorR, MaintainTime, UnitToolTip, UseInforceColor, VisualEffect |
| charstat | LoadBaseCharInfo | 7 | Class, Desc |
| charstat | LoadLimitLv | 7 | Class, Step1, Step2 |
| charstat | LoadPromotion | 14 | Atk, AtkSpeed, BreakProb, Chance, Chaos, Class, Con, Coolness, CriticalProb, Defence, DemandLv, Desc, HPRate, Int, Luk, MPRate, MagicDefence, Matk, MoveSpeed, Passion, PromotionLv, PromotionType, SkillInitialize, Str, Summary, Wiz, tempSkill |
| charstat | LoadStatFighter | 80 | Atk, AtkSpeed, BreakProb, BuffPoint, Chance, Chaos, Con, Coolness, CriticalProb, Defence, HealthPoint, Intelligence, Luck, MagicDefence, ManaPoint, Matk, MoveSpeed, Passion, Str, Wisdom |
| charstat | LoadStatHunter | 80 | Atk, AtkSpeed, BreakProb, BuffPoint, Chance, Chaos, Con, Coolness, CriticalProb, Defence, HealthPoint, Intelligence, Luck, MagicDefence, ManaPoint, Matk, MoveSpeed, Passion, Str, Wisdom |
| charstat | LoadStatKnight | 80 | Atk, AtkSpeed, BreakProb, BuffPoint, Chance, Chaos, Con, Coolness, CriticalProb, Defence, HealthPoint, Intelligence, Luck, MagicDefence, ManaPoint, Matk, MoveSpeed, Passion, Str, Wisdom |
| charstat | LoadStatMage | 80 | Atk, AtkSpeed, BreakProb, BuffPoint, Chance, Chaos, Con, Coolness, CriticalProb, Defence, HealthPoint, Intelligence, Luck, MagicDefence, ManaPoint, Matk, MoveSpeed, Passion, Str, Wisdom |
| charstat | LoadStatThief | 80 | Atk, AtkSpeed, BreakProb, BuffPoint, Chance, Chaos, Con, Coolness, CriticalProb, Defence, HealthPoint, Intelligence, Luck, MagicDefence, ManaPoint, Matk, MoveSpeed, Passion, Str, Wisdom |
| charstat | LoadStatWHunter | 80 | Atk, AtkSpeed, BreakProb, BuffPoint, Chance, Chaos, Con, Coolness, CriticalProb, Defence, HealthPoint, Intelligence, Luck, MagicDefence, ManaPoint, Matk, MoveSpeed, Passion, Str, Wisdom |
| charstat | LoadStatWarrior | 80 | Atk, AtkSpeed, BreakProb, BuffPoint, Chance, Chaos, Con, Coolness, CriticalProb, Defence, HealthPoint, Intelligence, Luck, MagicDefence, ManaPoint, Matk, MoveSpeed, Passion, Str, Wisdom |
| chatcommand | LoadCommand | 16 | Command, Type |
| chatcommand | LoadEmotion | 10 | Command, Type |
| citadel | LoadBasicEXP | 21 | EXP, Level |
| citadel | LoadBasicOpenMap | 1 | BasicOpen |
| citadel | LoadEXPrate | 100 | EXPrate, MapID, Round |
| citadel | LoadRevise | 14 | AtkN, ClassID, DefN, HPN, MaxAtk, MaxMAtk, MinAtk, MinDef, MinHP, MinLvAtkRate, MinMAtk, MinMDef, MinMP |
| citadel | LoadReward | 10 |  |
| citadel | LoadRound | 10 | MapID, Round |
| classsmelting | LoadSmeltingGroup | 66 | DemandAr, GroupID, GroupName, Item, Req, Visible |
| comebackuser | LoadComeBackReward | 77 | Class, DemandLevel, RewardItem |
| comebackuser | LoadComeBackTerm | 1 | ComebackTerm |
| cronos | LoadItemGroup | 13 | GroupID, ItemUnit |
| cronos | LoadPeriodData | 1 |  |
| cronos | LoadReward | 91 | Demand1Class, DemandBClass, ItemSelect, RewardItem |
| cronos | LoadStressData | 1 | AttendStress, RewardStress |
| decompose | LoadDecompose | 120 | DecomposeID, DemandLv, EquipType, Grade, ResultItem |
| decompose | LoadOptionChange | 30 | DemandLv, Grade, RandomOptionID, TrialCost, UseItem |
| defaultequipitem | LoadDefaultBody | 7 | Belt, Body, Face, Foot, Hair, Job, LWeapon, RWeapon, RWeapon2, SkinCol, TutorialBody |
| defaultequipitem | LoadDefaultEquipItem | 7 | ItemList, Job |
| divideexp | LoadCharNum | 4 | CharNum, Probability, Rotate |
| divideexp | LoadLevel | 21 | LevelDiff, Probability |
| divideexp | LoadMapLevel | 1 | DownAcceptLevel, DownReduceProp, UpAcceptLevel, UpReduceProp |
| divideexp | LoadMaxLevelCharCountBonus | 20 | CharNum, Probability |
| dungeonpenalty | LoadLeavePenalty | 3 | Count, Penalty, Recovery, weight |
| dungeonpenalty | LoadLifeWater | 60 | LV, step |
| dungeonpenalty | LoadWipeoutPenalty | 3 | Count, Penalty, Recovery, weight |
| dungeonrank | LoadDungeonRank | 1 | A, B, C, D, S, SS, SSS |
| dungeonreward | LoadCitadelRewardItemGroup | 770 | ItemPrizeCode, Prob |
| dungeonreward | LoadDungeonReward | 28 | BoxGrade, DungeonGrade, Exp_Reward, ItemBoxNum, Prob_BasicBox, Prob_ExtraBox, Rank, Ratio |
| dungeonreward | LoadItemPrize | 218 | Item, Section |
| dungeonreward | LoadRewardItemGroup | 613 | ItemPrizeCode |
| dungeonseason | LoadCitadelReward | 32 | RewardItem |
| dungeonseason | LoadDungeonParticiReward | 21 | MapID, RewardItem |
| dungeonseason | LoadScript | 21 | DropBonusRate, MapID, RewardItem |
| effect | LoadBuffMinMax | 4 | Division, MaxValue, OverRate, PeerUnit, ValueCase |
| effect | LoadDeBuffRevise | 3 | Division, Value |
| effect | LoadEffect | 1631 | ActiveSound, Aura, AuraEffect, AuraMaintainTime, AuraSound, AuraTarget, Command1, Division, EffectID, EffectName, Generator, GeneratorEffectID, GeneratorTarget, GeneratorValue, GroupID, Icon, IconToolTip, InputCount, MaintainTime, ReleaseEffect, RepeatNum, SkillItemToolTip, UnitToolTip, UseEffect, VisualEffect, WeaponType |
| effect | LoadEffectGroup | 20 | ArenaTolerance, GroupID, HighGroupID, MaxGrade, NormalRate, NormalTimeRate, RareRate, RareTimeRate, ReleaseEnable, SpecialRate, SpecialTimeRate, Tolerance, UniqueRate, UniqueTimeRate |
| effect | LoadEffectRate | 11 | LvGap, NtoNRate, NtoPRate, PtoNRate, PtoPRate |
| equipsample | LoadEquipSample | 28 | Class, Item, SetName |
| equipsample | LoadItem | 266 | AvatarType, DefCol1, DefCol2, DemandBClass, Dropfilter, ItemID, PartFilePath, Type, WaxTypeA, WaxTypeB |
| explore | LoadEquipBasicPoint | 6 | BasicPoint, EquipType |
| explore | LoadEquipPoint | 26 | Step, Type, Value |
| explore | LoadExplore | 4 |  |
| explore | LoadNumberLimit | 1 | BasicNum, CharPerAddition, MaxNum |
| explore | LoadRateByPoint | 10 | AddBoxCount, Point |
| explore | LoadRewardItemGroup | 19 | ItemPrizeCode, Prob |
| explore | LoadRewardItemPrize | 19 | Item, ItemGroupID, Section |
| findtreasure | LoadHardMode | 6 | Index |
| findtreasure | LoadMapTime | 0 |  |
| findtreasure | LoadReward | 0 |  |
| findtreasure | LoadTime | 0 |  |
| fishing | LoadBoostItemGroup | 5 | Boost_GroupID, Item |
| fishing | LoadFishing | 12 | AddGroup, AlwaysShow, Comment, DemandLv, ItemGroup, Name, ReqItemID, ReqProficiency, ReqSkillIdx, ReqSkillLv, ResourceIdx, ResourceNum, TargetID |
| fishing | LoadItem | 49 | AdjValue, AfterDelay, Attribute, BeforeDelay, BuyPrice, DelayType, Demand1Class, DemandBClass, DemandLv, DemandPlayState, Destroyed, Grade, Hold, IconImgFilePath, ItemID, Name, ReTraded, SellPrice, Selled, ToolTip, Type |
| fishing | LoadRandomBoxGroup | 57 | ResultItem |
| fishing | LoadRandomBoxState | 12 | M_ItemGroup, M_Item_Prob, N_Avatar_Prob, N_ItemGroup, N_Item_Prob, R_Avatar_Prob, R_ItemGroup, R_Item_Prob, RandomID, S_ItemGroup, S_Item_Prob, U_ItemGroup, U_Item_Prob, Upg_Prob, upg_0104_Prob, upg_0508_Prob, upg_0914_Prob, upg_etc_Prob |
| fishing | LoadSkill | 4 | BaseSupply, Demand1Class, DemandBClass, DemandLv, DemandProficiency, IconImgFilePath, Lv, MaxProficiency, Name, NameIndex, Part, ToolTip, Type |
| gathering | LoadEffect | 8 | Aura, Division, EffectID, RepeatNum, SkillItemToolTip |
| gathering | LoadGathering | 24 | AddProb, AlwaysShow, Comment, EffFileName, EnableRate, IconPath, ItemAddIN, ItemIN, JackpotEffFileName, MiniGameSpeed, MiniGameType, MiniGameZone, MotionType, Name, RegenProb, RegenSecond, ReqItem, ReqProficiency, ReqSkillIdx, ReqSkillLv, ResourceIdx, ResourceNum, SuccessProficiencyUp, TargetID |
| gathering | LoadRegenrevision | 4 | GroupID, RegenValue |
| gathering | LoadSkill | 8 | BaseSupply, Demand1Class, DemandBClass, DemandLv, DemandProficiency, IconImgFilePath, Lv, MaxProficiency, Name, NameIndex, Part, SkillEffect, ToolTip, Type |
| goldgoblin | LoadGoldGoblin | 4 | AppearAsura, AppearCitadel, AppearEvent, AppearNormal, DisappearTime, DownDamage, MaxAttackCount, MaxDropCount, MaxLevel, MinLevel, MonID, N_Prob, R_Prob, S_Prob, U_Prob |
| guide | Load | 16 | CheckType, CheckValue, Demand1Class, DemandBClass, DemandLv, GuideID, GuideTitle, ImgFile, ImgPos, NextID, Text |
| guideline | LoadGuideLine | 70 | ID, MapID, PointData, QuestInfo |
| guild | LoadBidding | 10 | Amount, BidCount, ID, IncRate, StartPoint, TargetValue, Type |
| guild | LoadGuildMission | 28 | AlimiText, ExtraSetting, MissionID, MissionType, Point, TargetID, TargetValue |
| guild | LoadGuildMissionGroup | 7 | GuildLv, MissionID |
| guild | LoadGuildPointRate | 1 | PointRate |
| guild | LoadLvData | 7 | ClassDemandLv, DemandMoney, DemandPoint, GuildLv, LeaderMemberMax, LearnSkillMax, LvUpEffect, MasterEffect, MemberMax, MemberMin, UseSkillMax |
| guild | LoadValidGuild | 1 | AvgPointRate, MinHavePointRate, MinWeeklyPoint |
| guildskill | LoadEffect | 133 | Division, EffectID, EffectName, Generator, GeneratorCoolTime, GeneratorEffectID, GeneratorTarget, GeneratorValue, GuildParty, Icon, IconToolTip, MaintainTime, SkillItemToolTip |
| guildskill | LoadSkill | 119 | Activation, Chaos, Coolness, ID, IconImgFilePath, Name, PCBang, Part, Passion, ReuseDelay, ToolTip, Type, WasteHP, WasteMP |
| guildskilltree | LoadGuildSkillTree | 19 | Dir01, Dir02, Dir03, Dir04, Dir05, Line01, Line02, Line03, Line04, Line05 |
| helpmaptool | LoadHelpMapTool | 23 | Image, desc, img_h, img_w, img_x, img_y, name, shortkey |
| item_avatar | LoadAttribute | 0 |  |
| item_avatar | LoadAvatarSetItemInfo | 0 |  |
| item_avatar | LoadEffect | 0 |  |
| item_avatar | LoadItem | 1152 | AvatarType, BuyPCPoint, BuyPoint, BuyPvPPoint, CharacterToolVisible, Demand1Class, Destroyed, DropImgFilePath, Dropfilter, EnableMerge, EnableReward, GSavePrice, GSaved, Hold, IconImgFilePath, MergeUseFilter, Name, PSavePrice, PSaved, PartFilePath, ReTraded, SealCount, SellPCPoint, SellPoint, SellPvPPoint, Selled, ToolTip, Type, UserUsed, VisualGrade, VisualLevel, WaxTypeA, WaxTypeB, ZamSlotNum |
| item_beauty | LoadAvatarSetList | 143 | Item, SetID, SetName, Show |
| item_beauty | LoadBeautyShop | 84 | DemandItemID, NeedBoth, Price, TargetValue, Type |
| item_beauty | LoadBody | 79 | BreakProb, BuyPCPoint, BuyPoint, BuyPvPPoint, CharacterToolVisible, CriPwRate, Demand1Class, DropImgFilePath, GSavePrice, GSaved, IconImgFilePath, MagDef, MaxMAtk, MaxPatk, MinMAtk, MinPatk, Name, PSavePrice, PSaved, PartFilePath, PhyDef, ReTraded, Reparable, SellPCPoint, SellPoint, SellPvPPoint, Selled, ToolTip, Traded, UserUsed |
| item_beauty | LoadItem | 0 |  |
| item_beauty | LoadPreviewColoring | 4 | ColoringName, Pallet, Type |
| item_cash | LoadAttribute | 120 | Attribute, AttributeID |
| item_cash | LoadAvatarSetItemInfo | 0 |  |
| item_cash | LoadColoringOpt | 10 | EffectOpt |
| item_cash | LoadEffect | 130 | Division, EffectID, MaintainTime, RepeatNum, SkillItemToolTip |
| item_cash | LoadItem | 423 | ActivateLv, AdjValue, AfterDelay, Attribute, BeforeDelay, Body_A, Body_B, Boots, BuyPCPoint, BuyPoint, BuyPvPPoint, CashBuyPrice, ChaosUp, Cloak, ColorPattern, ConUp, CoolnessUp, DelayType, Demand1Class, DemandPlayState, Destroyed, DropImgFilePath, DurationTime, GSavePrice, GSaved, Glove, Helmet, Hold, IconImgFilePath, IntelligenceUp, LimitLv, LuckUp, MergeUseFilter, Name, PSavePrice, PSaved, PassionUp, Prefix, ReTraded, SelectRange, SellPCPoint, SellPoint, SellPvPPoint, SellSlot, Selled, Shoulder, StrUp, Tar_Rng, Target, ToolTip, TransformID, UserUsed, ValidTime, WisdomUp |
| item_cash | LoadItemMergeZam | 5 | ID, MergeLv, NomineeLv, ResultItem |
| item_cash | LoadNpcSpeak | 3 | Speak |
| item_cash | LoadPackage | 125 |  |
| item_cash | LoadProductList | 771 | Best, Ggroup, ItemCount, New, OnSell, Price, Recommend, Sgroup |
| item_cash | LoadRandomBoxGroup | 105 | ResultItem |
| item_cash | LoadRandomBoxState | 21 | M_ItemGroup, M_Item_Prob, N_ItemGroup, N_Item_Prob, R_ItemGroup, R_Item_Prob, RandomID, S_ItemGroup, S_Item_Prob, U_ItemGroup, U_Item_Prob, Upg_Prob, upg_0104_Prob, upg_0508_Prob, upg_0914_Prob, upg_etc_Prob |
| item_cash | LoadScript | 0 |  |
| item_cash | LoadSellCategory | 35 | GroupIdx, Name, SGroupIdx |
| item_cash | LoadZamSeparate | 3 | ZamLv |
| item_disposable | LoadAttribute | 264 | Attribute, AttributeID |
| item_disposable | LoadChangeSpirit | 12 | Amount, Lv |
| item_disposable | LoadEffect | 272 | Division, EffectID, EffectName, Icon, IconToolTip, MaintainTime, ReleaseEffect, RepeatNum, SkillItemToolTip, VisualEffect |
| item_disposable | LoadItem | 719 | AdjValue, AfterDelay, Attribute, BeforeDelay, BuyLeaguePoint, BuyPCPoint, BuyPoint, BuyPvPPoint, ChaosUp, ColorPattern, ConUp, CoolnessUp, DelayType, Demand1Class, DemandPlayState, Destroyed, DropImgFilePath, DurationTime, EnableReward, GSavePrice, GSaved, Hold, IconImgFilePath, InfiniteUse, IntelligenceUp, LimitLv, LimitUseLv, LuckUp, Name, PSavePrice, PSaved, PassionUp, PeriodHour, Prefix, ReTraded, ReqDungeon, SelectRange, SellLeaguePoint, SellPCPoint, SellPoint, SellPvPPoint, SellSlot, Selled, StrUp, Tar_Rng, Target, ToolTip, TransformID, Type, UserUsed, ValidTime, WisdomUp |
| item_disposable | LoadMainSpirit | 3 | BuffID, BuffRate, SpiritType, StartEffect |
| item_disposable | LoadMainSpiritLv | 76 | Char, Lv |
| item_disposable | LoadPackage | 122 |  |
| item_disposable | LoadReadjustQuality | 12 | Amount, Lv |
| item_disposable | LoadSpiritStone | 6 | SpiritPenaltyRate, SpiritRate, SpiritType |
| item_disposable | LoadUseLimitCount | 0 |  |
| item_equip1_15lv | LoadArena | 86 | AbsValue, Division, RateValue |
| item_equip1_15lv | LoadAttribute | 59 | Attribute, AttributeID |
| item_equip1_15lv | LoadBody | 32 | BreakProb, BuyPCPoint, BuyPoint, BuyPvPPoint, CharacterToolVisible, CriPwRate, Demand1Class, DropImgFilePath, GSavePrice, GSaved, IconImgFilePath, MagDef, MaxMAtk, MaxPatk, MinMAtk, MinPatk, Name, PSavePrice, PSaved, PartFilePath, PartFilePathOtherSex, PhyDef, ReTraded, Reparable, SellPCPoint, SellPoint, SellPvPPoint, Selled, ToolTip, Traded, UserUsed |
| item_equip1_15lv | LoadDurability | 1 | DownByCrash, DownByDieRate, DownByShield, DownBySwing, DownByWarFlagA, DownByWarFlagB |
| item_equip1_15lv | LoadEffect | 4764 | Division, EffectID, MaintainTime, RepeatNum, SkillItemToolTip |
| item_equip1_15lv | LoadItem | 745 | Attribute, BuyPCPoint, BuyPoint, BuyPvPPoint, CharacterToolVisible, CriPwRate, DefCol1, DefCol2, Demand1Class, Destroyed, DropImgFilePath, Dropfilter, Durability, EnableReward, GSavePrice, GSaved, Hold, IconImgFilePath, MAtkRng, MAtkSpd, MagDef, MaxMAtk, MaxPatk, MinMAtk, MinPatk, Name, OtherSexType, PAtkRng, PAtkSpd, PSavePrice, PSaved, PartFilePath, PartFilePathOtherSex, PatkProb, PhyDef, Prefix, RandomAttribute, ReTraded, Reparable, SealCount, SellPCPoint, SellPoint, SellPvPPoint, Selled, ToolTip, Type, UserUsed, WaxTypeA, WaxTypeB |
| item_equip1_15lv | LoadQuality | 86 | AbsValue, Division, RateValue |
| item_equip1_15lv | LoadRandomAttribute | 706 | RandomAttribute |
| item_equip1_15lv | LoadSetItemInfo | 31 | Effect, Item, PcsType, Prefix, SetID, SetName |
| item_equip1_15lv | LoadSpirit | 0 |  |
| item_equip20_27lv | LoadAttribute | 0 |  |
| item_equip20_27lv | LoadEffect | 6879 | Division, EffectID, MaintainTime, RepeatNum, SkillItemToolTip |
| item_equip20_27lv | LoadItem | 1043 | BuyPCPoint, BuyPoint, BuyPvPPoint, CannotUpgrade, CharacterToolVisible, CriPwRate, DefCol1, DefCol2, Demand1Class, Destroyed, DropImgFilePath, Dropfilter, Durability, EnableReward, GSavePrice, GSaved, Hold, IconImgFilePath, MAtkRng, MAtkSpd, MagDef, MaxMAtk, MaxPatk, MinMAtk, MinPatk, Name, OtherSexType, PAtkRng, PAtkSpd, PSavePrice, PSaved, PartFilePath, PartFilePathOtherSex, PatkProb, PeriodHour, PhyDef, Prefix, RandomAttribute, ReTraded, Reparable, SealCount, SellPCPoint, SellPoint, SellPvPPoint, Selled, ToolTip, Type, UserUsed, WaxTypeA, WaxTypeB |
| item_equip20_27lv | LoadRandomAttribute | 1226 | RandomAttribute |
| item_equip20_27lv | LoadSetItemInfo | 75 | Effect, Item, PcsType, Prefix, SetID, SetName |
| item_equip20_27lv | LoadSpirit | 0 |  |
| item_equip30_37lv | LoadAttribute | 68 | Attribute, AttributeID |
| item_equip30_37lv | LoadEffect | 8903 | Division, EffectID, MaintainTime, RepeatNum, SkillItemToolTip |
| item_equip30_37lv | LoadItem | 1230 | Attribute, BuyPCPoint, BuyPoint, BuyPvPPoint, CannotUpgrade, CharacterToolVisible, CriPwRate, DefCol2, Demand1Class, Destroyed, DropImgFilePath, Dropfilter, Durability, EnableReward, GSavePrice, GSaved, Hold, IconImgFilePath, MAtkRng, MAtkSpd, MagDef, MaxMAtk, MaxPatk, MinMAtk, MinPatk, Name, OtherSexType, PAtkRng, PAtkSpd, PSavePrice, PSaved, PartFilePath, PartFilePathOtherSex, PatkProb, PeriodHour, PhyDef, Prefix, RandomAttribute, RandomSpirit, ReTraded, Reparable, SealCount, SellPCPoint, SellPoint, SellPvPPoint, Selled, ToolTip, Type, UserUsed, WaxTypeA, WaxTypeB |
| item_equip30_37lv | LoadRandomAttribute | 1785 | RandomAttribute |
| item_equip30_37lv | LoadSetItemInfo | 94 | Effect, Item, PcsType, Prefix, SetID, SetName |
| item_equip30_37lv | LoadSpirit | 853 | Resist, Spirit, SpiritID, SpiritMax, SpiritMin |
| item_equip40_47lv | LoadAttribute | 12 | Attribute, AttributeID |
| item_equip40_47lv | LoadEffect | 8588 | Division, EffectID, EffectName, Generator, GeneratorEffectID, GeneratorTarget, GeneratorValue, Icon, IconToolTip, MaintainTime, RepeatNum, SkillItemToolTip, VisualEffect |
| item_equip40_47lv | LoadItem | 1206 | Attribute, BuyPCPoint, BuyPoint, BuyPvPPoint, CannotUpgrade, CharacterToolVisible, CriPwRate, Demand1Class, Destroyed, DropImgFilePath, Dropfilter, Durability, EnableReward, GSavePrice, GSaved, Hold, IconImgFilePath, MAtkRng, MAtkSpd, MagDef, MaxMAtk, MaxPatk, MinMAtk, MinPatk, Name, OtherSexType, PAtkRng, PAtkSpd, PSavePrice, PSaved, PartFilePath, PartFilePathOtherSex, PatkProb, PeriodHour, PhyDef, Prefix, RandomAttribute, RandomSpirit, ReTraded, Reparable, ReparationAmount, ReparationItem, SealCount, SellPCPoint, SellPoint, SellPvPPoint, Selled, ToolTip, Type, UserUsed, WaxTypeA, WaxTypeB |
| item_equip40_47lv | LoadRandomAttribute | 1679 | RandomAttribute |
| item_equip40_47lv | LoadSetItemInfo | 94 | Effect, Item, PcsType, Prefix, SetID, SetName |
| item_equip40_47lv | LoadSpirit | 831 | Resist, Spirit, SpiritID, SpiritMax, SpiritMin |
| item_equip50_57lv | LoadAttribute | 57 | Attribute, AttributeID |
| item_equip50_57lv | LoadEffect | 2710 | Division, EffectID, EffectName, Generator, GeneratorCoolTime, GeneratorEffectID, GeneratorTarget, GeneratorValue, Icon, IconToolTip, MaintainTime, RepeatNum, SkillItemToolTip, UseEffect, VisualEffect |
| item_equip50_57lv | LoadItem | 411 | Attribute, BuyPCPoint, BuyPoint, BuyPvPPoint, CannotUpgrade, CharacterToolVisible, CriPwRate, Demand1Class, Destroyed, DropImgFilePath, Dropfilter, Durability, EnableReward, GSavePrice, GSaved, Hold, IconImgFilePath, MAtkRng, MAtkSpd, MagDef, MaxMAtk, MaxPatk, MinMAtk, MinPatk, Name, OtherSexType, PAtkRng, PAtkSpd, PSavePrice, PSaved, PartFilePath, PartFilePathOtherSex, PatkProb, PeriodHour, PhyDef, Prefix, RandomAttribute, RandomSpirit, ReTraded, Reparable, ReparationAmount, ReparationItem, SealCount, SellPCPoint, SellPoint, SellPvPPoint, Selled, ToolTip, Type, UserUsed, WaxTypeA, WaxTypeB |
| item_equip50_57lv | LoadRandomAttribute | 472 | RandomAttribute |
| item_equip50_57lv | LoadSetItemInfo | 35 | Effect, Item, PcsType, Prefix, SetID, SetName |
| item_equip50_57lv | LoadSpirit | 293 | Resist, Spirit, SpiritID, SpiritMax, SpiritMin |
| item_magicstone | LoadEffect | 424 | DemandSkill, Division, EffectID, RepeatNum, SkillItemToolTip |
| item_magicstone | LoadItem | 429 | AdjValue, BuyPCPoint, BuyPoint, BuyPvPPoint, Demand1Class, DemandPlayState, DropImgFilePath, GSavePrice, GSaved, Hold, IconImgFilePath, Name, PSavePrice, PSaved, Prefix, ReTraded, SellPCPoint, SellPoint, SellPvPPoint, Selled, ToolTip, Type, UserUsed |
| item_magicstone | LoadMgEffType | 424 | Armlet, Body_A, Body_B, Boots, Cloak, Earring, EffectDivision, EffectID, EffectTooltip, Glove, Helmet, ImgPath, InsertionPrice, MagicEnchantID, Necklace, OptAmount, Ring, Shoulder, SubWeapon, SucProb, ValueFigureMax, ValueFigureMin, Weapon |
| item_moneysetting | LoadItem | 300 | DropImgFilePath, Name |
| item_overlap | LoadOverlap | 152 | CodeID, Count, Equip, Inven, Section, SubID |
| item_quest | LoadItem | 447 | AdjValue, Demand1Class, Destroyed, Disappear, DropEffect, DropImgFilePath, Hold, IconImgFilePath, Name, ReTraded, Selled, ToolTip, Type |
| item_randombox | LoadItem | 403 | AdjValue, AfterDelay, BeforeDelay, BuyLeaguePoint, BuyPCPoint, BuyPoint, BuyPvPPoint, DelayType, Demand1Class, DemandPlayState, Destroyed, DropImgFilePath, GSavePrice, GSaved, Hold, IconImgFilePath, Name, PSavePrice, PSaved, ReTraded, SellLeaguePoint, SellPCPoint, SellPoint, SellPvPPoint, Selled, Tar_Rng, Target, ToolTip, Type, UserUsed |
| item_randombox | LoadRandomBoxGroup | 218 | ResultItem |
| item_randombox | LoadRandomBoxNotify | 11 | NotifyItem, RandomboxID |
| item_randombox | LoadRandomBoxState | 419 | ItemLvMax, ItemLvMin, M_ItemGroup, M_Item_Prob, N_Avatar_Prob, N_ItemGroup, N_Item_Prob, R_Avatar_Prob, R_ItemGroup, R_Item_Prob, S_ItemGroup, S_Item_Prob, U_ItemGroup, U_Item_Prob, Upg_Prob, upg_0104_Prob, upg_0508_Prob, upg_0914_Prob, upg_etc_Prob |
| item_reinforcingstone | LoadGradeRate | 6 | ArRate, StoneRate, SuccessRate |
| item_reinforcingstone | LoadItem | 2 | BuyPCPoint, BuyPoint, BuyPvPPoint, CriPwRate, Demand1Class, Destroyed, DropImgFilePath, EnableReward, GSavePrice, GSaved, Hold, IconImgFilePath, MAtkRng, MAtkSpd, MaxMAtk, MaxPatk, MinMAtk, MinPatk, Name, PAtkRng, PAtkSpd, PSavePrice, PSaved, ReTraded, SellPCPoint, SellPoint, SellPvPPoint, Selled, ToolTip, UserUsed |
| item_reinforcingstone | LoadReinforcing | 40 | AbsValue, Division, RateValue |
| item_reinforcingstone | LoadUpgRandom | 28 | Step, UpgStone_ItemID |
| item_reinforcingstone | LoadUpgStep_Armor | 50 | Back_Prob, Break_Prob, Defence_State, EffectLevel, EffectOpacity, Fail_Prob, Reset_Prob, Step, Suc_Prob, Trial_cost |
| item_reinforcingstone | LoadUpgStep_Weapon | 50 | Attack_State, Back_Prob, Break_Prob, EffectLevel, EffectOpacity, Fail_Prob, Reset_Prob, Step, Suc_Prob, Trial_cost |
| item_reinforcingstone | LoadUpgStone | 24 | UpgStone_ItemID, UpgStone_ReqAmount, UpgStone_TargetItemLv, UpgStone_Type, UpgradeID |
| item_soundsetting | LoadSectionAttribute | 27 | DropSound, LootingSound, MouseDragSound, MouseDropSound, Section |
| itemlooting | LoadGoldGoblinLooting | 570 | DropEventRevise, LootingIDForDeath, RotateCount, RotateCount2, RotateCount3, RotateCount4, UsuallyProb |
| itemlooting | LoadLootingItem | 549 | BaseClass, ItemGrade, ItemGroup, ItemLvMax, ItemLvMin, ItemType, OneItemID, Upg_0104_Prob, Upg_0508_Prob, Upg_0914_Prob, Upg_1520_Prob, Upg_Prob |
| itemlooting | LoadLootingItemGroup | 146 | Item |
| itemlooting | LoadMonLooting | 2745 | AddRotateCountForRare, AddRotateCountForSneaky, AdjustProbByMonHP, AveMonHP, DropEventRevise, LootingIDForRare, RareMonWeight, RotateCount, RotateCount2, RotateCount3, RotateCount4, SneakyWeight, UsuallyProb |
| levelup | LoadLevelUp | 50 |  |
| loading | LoadImgFilePath | 27 | BgImgFilePath, Extension, Index, Type |
| loading | LoadTips | 44 | Index, MaxLevel, MinLevel, Tip, Type |
| magicenchant | LoadEffect | 491 | Division, EffectID, EffectName, IconToolTip, MaintainTime, RepeatNum, SkillItemToolTip |
| magicenchant | LoadMgEffType | 491 | Armlet, Belt, Body, Cloak, Earring, EffectDivision, EffectID, EffectTooltip, Glove, Helm, ImgPath, MagicEnchantID, MaterialAmount, MaterialItem, Necklace, OptAmount, RemovePrice, Ring, Shoes, Shoulder, SubWeapon, SucProb, ValueFigureMax, ValueFigureMin, Weapon |
| making | LoadEffect | 20 | Division, EffectID, RepeatNum, SkillItemToolTip |
| making | LoadItem | 53 | Demand1Class, DemandBClass, DemandLv, DropImgFilePath, EnableReward, Grade, Hold, IconImgFilePath, ItemID, Name, ReTraded, SellPrice, Selled, ToolTip |
| making | LoadMaking | 1949 | Comment, FailIN, FailProficiencyUp, ItemIN, MotionType, Name, ReactionRate, ReqItem, ReqSkillNameIdx, ResourceIdx, ResourceNum, SuccessProficiencyUp, TargetID |
| making | LoadSkill | 1969 | BaseSupply, Demand1Class, DemandAr, DemandBClass, DemandLv, DemandProficiency, DemandSkill, IconImgFilePath, Lv, MaxProficiency, Name, NameIndex, Part, ReuseDelay, SkillEffect, ToolTip, Type |
| makingkairo | LoadMaking | 3 | BuyPrice, ItemIN, ReqItem, ReqSkillLv, ReqSkillNameIdx, SuccessRate |
| makingkairo | LoadSkill | 3 | Lv, Name, NameIndex, ReuseDelay, ToolTip |
| maplist | LoadCitadelDiff | 5 | ReqMapID |
| maplist | LoadCredit | 4 | Act, Desc, QuestID |
| maplist | LoadDoodFilter | 4 | DoodList |
| maplist | LoadDungeon | 52 | MapImage, MapImagePos, MinLv, MonsterFace, Name, NextDungeonID, Visible |
| maplist | LoadGate | 9 | GateName, LimitLv, LockDunID, MapImage, MapImagePos, TextComment, TextTitle |
| maplist | LoadInnerDiff | 7 | DiffIndex, DiffText |
| maplist | LoadMap | 245 | AccelRate, AcomboWeight_F, AcomboWeight_H, AcomboWeight_K, AcomboWeight_M, AcomboWeight_T, AcomboWeight_W, Acombo_F, Acombo_H, Acombo_K, Acombo_M, Acombo_T, Acombo_W, AtkSpeedRate, BackAtkWeight_F, BackAtkWeight_H, BackAtkWeight_K, BackAtkWeight_M, BackAtkWeight_T, BackAtkWeight_W, BackAtk_F, BackAtk_H, BackAtk_K, BackAtk_M, BackAtk_T, BackAtk_W, BadWeight_F, BadWeight_H, BadWeight_K, BadWeight_M, BadWeight_T, BadWeight_W, BreakProb, CheckQuestComplete, ClearTimeProb, ComboWeight_F, ComboWeight_H, ComboWeight_K, ComboWeight_M, ComboWeight_T, ComboWeight_W, Combo_F, Combo_H, Combo_K, Combo_M, Combo_T, Combo_W, CounterWeight_F, CounterWeight_H, CounterWeight_K, CounterWeight_M, CounterWeight_T, CounterWeight_W, Counter_F, Counter_H, Counter_K, Counter_M, Counter_T, Counter_W, CriteriaType, CriticalPowUPRate, CriticalProb, Demolition_F, Demolition_H, Demolition_K, Demolition_M, Demolition_T, Demolition_W, DifficultyGrade, DungeonGradeExp, DungeonPropertyExp, FileName, ItemDropRate, MaxExpBoundRate, Money, MoveSpeedRate, OpenBoxMoney, OverKillWeight_F, OverKillWeight_H, OverKillWeight_K, OverKillWeight_M, OverKillWeight_T, OverKillWeight_W, OverKill_F, OverKill_H, OverKill_K, OverKill_M, OverKill_T, OverKill_W, P1_Atk, P1_Def, P1_HP, P1_HPREC, P1_MgAtk, P1_MgDef, P2_Atk, P2_Def, P2_HP, P2_HPREC, P2_MgAtk, P2_MgDef, P3_Atk, P3_Def, P3_HP, P3_HPREC, P3_MgAtk, P3_MgDef, P4_Atk, P4_Def, P4_HP, P4_HPREC, P4_MgAtk, P4_MgDef, PartyCombo, PartyMember, Party_Rank_Adj, PlayOrder, RebirthLimit, RecommandMaxLv, RecommandMinLv, Recommend, ResultType, RewardCheck, RewardSingleRank, S_Mon_Adj, Single_Rank_Adj, Style_F, Style_H, Style_K, Style_M, Style_T, Style_W, TotalMonsterExp, Totalflag, Type |
| maplist | LoadSquare | 4 | FilePrefix, Name, SquareID |
| maplist | LoadTutorial | 7 | Desc, Job, Title |
| maplist | LoadUnitFilter | 4 | UnitList |
| mark | LoadAdvantage | 181 | AdvantageID, Division, EffectID, EffectTooltip, ImgPath |
| mark | LoadEffect | 191 | Division, EffectID, SkillItemToolTip |
| mark | LoadItem | 181 | BuyPCPoint, BuyPoint, BuyPrice, BuyPvPPoint, Demand1Class, DemandBClass, DemandLv, DemandPlayState, DropImgFilePath, EnableReward, GSavePrice, GSaved, Grade, Hold, IconImgFilePath, Name, PSavePrice, PSaved, ReTraded, SellPCPoint, SellPoint, SellPrice, SellPvPPoint, Selled, ToolTip, UserUsed |
| mark | LoadPenalty | 10 | Division, EffectID, ImgPath |
| mark | LoadSlot | 8 | ActiveValue, EnableSlot, EquipIdx, SlotCnt |
| monster | LoadAI | 923 | Atk, Atk_N, Atk_R, Atk_S, BackAtkProb, FixTarget, LimitRangeX, LimitRangeY, MoveType, RigidTimeMax, RigidTimeMin, StandAtkRate, StruckMove_N, StruckMove_R, StruckMove_S, StruckMove_U |
| monster | LoadAbility | 3749 | Alpha, AtkSpeedRate, BackAtkPenaltyProb, BaseEffect, BloodScale, BreakDefProb, BreakProb, Chaos, ChaosResist, Cloaking, CntDunClear, ContractHP, ContractProb, Coolness, CoolnessResist, CtrlType, DyeColorSkin, DyeColorTypeA, DyeColorTypeB, DyingExpression, EnableCatch, ExceptDrop, FaceImageFilePath, Grade, HPRecoverPoint, HPgauge, HeavyLv, IgnoreWarFlag, ImmunDeBuffGroup, InforceColor, InforceColorB, InforceColorG, InforceColorR, IsSneaky, ItemPart, MainSpirit, MoveSpeedRate, Name, OverHitRate, Passion, PassionResist, Race, RandomBuffGroup, ResistRate, ResourceNum, ScaleRate, SummonScaleRate, TotalAtkDelayRate, Type, UseDye, UseInforceColor, WeaponResist |
| monster | LoadEffect | 407 | Aura, AuraEffect, AuraMaintainTime, BreakDamageRate, Command1, Command2, Division, EffectID, EffectName, Generator, GeneratorEffectID, GeneratorTarget, GeneratorValue, GroupID, Icon, IconToolTip, InforceColorB, InforceColorG, InforceColorR, InputCount, LinkMasterAnim, MaintainTime, ReleaseEffect, Repeat, SkillItemToolTip, UnitToolTip, UseInforceColor, VisualEffect |
| monster | LoadFamilySet | 4 | MomDiePatternID, PatternValue |
| monster | LoadMutant | 1 |  |
| monster | LoadResurrection | 44 | CodeID, Data |
| monster | LoadSound | 1 | Sound, SoundIndex |
| monstercard | LoadAlbum | 159 | CardID |
| monstercard | LoadCardAbility | 50 | AbilityID, BuffGrade, Desc, Name |
| monstercard | LoadCardInfo | 363 | Anim, CanRotate, CardID, CardImagePath, Desc, Extra, ExtraBuff, Grade, Lv, MeshScale, Name, PosY, ResourceNum, RotY, UnitID, UnitType |
| monstercard | LoadCardMerge | 15 | Grade1, Grade2, Price, ProfCardID1, ProfCardID2, ProfGetExtra, ProfGrade1, ProfGrade2, ProfGrade3, ProfGrade4, ProfGrade5 |
| monstercard | LoadCardSet | 50 | AbilityID, Demand1Class, DemandBClass, Hidden, UnitIDList |
| monstercard | LoadEffect | 290 | Division, EffectID, InputCount, SkillItemToolTip |
| monstercard | LoadEventLottoReward | 5 | MatchCount, Rank, Reward |
| monstercard | LoadEventLottoSlot | 10 | EntryCount, Price |
| monstercard | LoadEventPointReward | 9 | Point, Reward |
| monstercard | LoadEventUnit | 39 | Point, PointProvideAmount, UnitID |
| monstercard | LoadItem | 363 | AdjValue, DropImgFilePath, Grade, IconImgFilePath, ItemID, Name, Prefix |
| monstercard | LoadSettings | 1 | BaseSlotCount, SlotExtendAmount, SlotExtendPrice, SlotLimit |
| noticemacro | LoadNoticeMacro | 1 | Dest, Src |
| npc | Load | 449 | ID, LuaCmd, LuaCmd2, NextID, Selection, Text |
| npc | LoadAI | 56 | AcceptRange, ApprochRate, AssistAccept, AssistRequest, Atk, AtkStruckMove1, AtkStruckMove10, AtkStruckMove2, AtkStruckMove3, AtkStruckMove4, AtkStruckMove5, AtkStruckMove6, AtkStruckMove7, AtkStruckMove8, AtkStruckMove9, AtkTotalTimeMax, AtkTotalTimeMin, FixTarget, ID, IdleTimeMax, IdleTimeMin, LimitRangeX, LimitRangeY, NegativeToHPRate, RequestRange, StruckMove_N, StruckMove_R, StruckMove_S, StruckMove_U, TargetingRange, TargetingType |
| npc | LoadBallChat | 71 | BallChat, BallSpeak, NPCrange, QuestBallChat, QuestCode |
| npc | LoadGBBRequire | 1 | Item |
| npc | LoadGBBReward | 4 | Item, MaxRound, MinRound |
| npc | LoadNpcAbility | 426 | AI, Alpha, AtkSpeedRate, Attack, BackAtkPenaltyProb, BaseEffect, BloodScale, BreakProb, CntDunClear, CriticalPowUPRate, CriticalProb, Defence, DyeColorSkin, DyeColorTypeA, DyeColorTypeB, DyingExpression, EnableCatch, FaceImageFilePath, FixDirection, Grade, HP, HPRecoverPoint, HPgauge, HeavyLv, ID, ImgFile, InforceColorB, InforceColorG, InforceColorR, Lv, MagicAtk, MagicDef, MoveSpeedRate, NPCStyle, NPCType, Name, NpcClass, OverHitRate, QuestComplete, QuestIncomplete, QuestRunning, Race, ReactionRate, ResistRate, ResourceNum, ScaleRate, SetNPCangle, StoreList, StoreTrade, TraceHero, Type, UseDye, UseInforceColor, WeaponResist |
| npc | LoadNpcChat | 194 | ChatLv, CloseChatSpeak, Firstgreeting, OpenChatSpeak |
| npc | LoadQuestChat | 23 | QuestID, StringID, Type |
| npc | LoadSpeak | 62 | Speak, SpeakRange |
| npcgamechat | LoadCodeChat | 0 |  |
| npcgamechat | LoadResourceChat | 747 | Body, Condition, Head, ResourceNum, Tail |
| pet | LoadAbility | 25 | AtkSpeedRate, CriticalPowUPRate, CriticalProb, Grade, HP, HPgauge, ID, Lv, MoveSpeedRate, Name, ResourceNum, TotalAtkDelayRate |
| pet | LoadEffect | 633 | Aura, AuraEffect, AuraMaintainTime, Command1, Division, EffectID, EffectName, Generator, GeneratorCoolTime, GeneratorEffectID, GeneratorTarget, GeneratorValue, GroupID, Icon, IconToolTip, InputCount, MaintainTime, RepeatNum, SkillItemToolTip, UseEffect, VisualEffect |
| pet | LoadPet | 25 | ColPartFilter, ID, Icon, MeshPosY, SkillID, UnitID |
| pet | LoadPetSatiety | 1 | Burst, BurstBuff, BurstCash, CashBurstBuff, Consume, Max, Summon |
| pet | LoadPetSkillAI | 48 | AtkRangeHeight, AtkRangeOffsetHeight, AtkRangeOffsetWidth, AtkRangeWidth, NameIndex |
| pet | LoadPetStat | 80 | Attack, Lv, MagicAtk, ScaleRate |
| pet | LoadSkill | 768 | AnimCategory, AtkValue, ID, Lv, Name, NameIndex, Part, ReuseDelay, SkillEffect, ToolTip |
| quest_act1 | Load | 1886 | ID, Icon, LuaCmd, LuaCmd2, NextID, Selection, Text |
| quest_act1 | LoadItemGroup | 110 | ItemUnit |
| quest_act1 | LoadMission | 180 | AlimiText, AreaCode, ExtraSetting |
| quest_act1 | LoadQuest | 194 | Act, Behind, Book, CloseNPC, Demand1Class, DemandBClass, DemandSkill, DescAccepted, DescFinish, DescPerforming, DescStart, DescSummary, DungeonEnable, FriendQuest, GuildLevel, GuildParty, ID, LimitLv, LimitLvUp, LimitQuest, MainTitle, NextID, OfferItemG, OnAccept, OnComplete, OwnerNPC, PlayMapID, ProperLv, RewardExp, RewardGP, RewardGold, RewardItemG, RewardSelectG, StartNPC, StrictLimit, SubTitle, Type |
| quest_act1 | LoadQuestDrop | 71 | AreaCode, DropRate, IsResourceNum, ItemID, MonsterID, ShareEnable, StrictQuestArea |
| quest_act2 | Load | 2262 | ID, LuaCmd, LuaCmd2, NextID, Selection, Text |
| quest_act2 | LoadItemGroup | 60 | ItemUnit |
| quest_act2 | LoadMission | 165 | AlimiText, AreaCode, ExtraSetting |
| quest_act2 | LoadQuest | 230 | Behind, Book, CloseNPC, Demand1Class, DemandBClass, DescAccepted, DescFinish, DescPerforming, DescStart, DescSummary, DungeonEnable, FriendQuest, GuildLevel, GuildParty, ID, LimitLv, LimitLvUp, LimitQuest, MainTitle, NextID, OfferItemG, OnComplete, OwnerNPC, PlayMapID, ProperLv, RewardExp, RewardGP, RewardGold, RewardItemG, RewardSelectG, StartNPC, StrictLimit, SubTitle, Type |
| quest_act2 | LoadQuestDrop | 80 | AreaCode, DropRate, IsResourceNum, ItemID, MonsterID, ShareEnable, StrictQuestArea |
| quest_act3 | Load | 2480 | ID, Icon, LuaCmd, LuaCmd2, NextID, Selection, Text |
| quest_act3 | LoadItemGroup | 103 | ItemUnit |
| quest_act3 | LoadMission | 226 | AlimiText, AreaCode, ExtraSetting |
| quest_act3 | LoadQuest | 264 | Behind, Book, CloseNPC, Demand1Class, DemandBClass, DescAccepted, DescFinish, DescPerforming, DescStart, DescSummary, DungeonEnable, FriendQuest, GuildLevel, GuildParty, ID, LimitLv, LimitLvUp, LimitQuest, MainTitle, NextID, OfferItemG, OnAccept, OnComplete, OwnerNPC, PlayMapID, ProperLv, RewardExp, RewardGP, RewardGold, RewardItemG, RewardSelectG, StartNPC, StrictLimit, SubTitle, Type |
| quest_act3 | LoadQuestDrop | 149 | AreaCode, DropRate, IsResourceNum, ItemID, MonsterID, ShareEnable, StrictQuestArea |
| quest_act4 | Load | 3413 | ID, Icon, LuaCmd, LuaCmd2, NextID, Selection, Text |
| quest_act4 | LoadItemGroup | 143 | ItemUnit |
| quest_act4 | LoadMission | 318 | AlimiText, AreaCode, ExtraSetting |
| quest_act4 | LoadQuest | 365 | Behind, Book, CloseNPC, Demand1Class, DemandBClass, DescAccepted, DescFinish, DescPerforming, DescStart, DescSummary, DungeonEnable, FriendQuest, GuildLevel, GuildParty, ID, LimitLv, LimitLvUp, LimitQuest, MainTitle, NextID, OfferItemG, OnAccept, OnComplete, OwnerNPC, PlayMapID, ProperLv, RewardExp, RewardGP, RewardGold, RewardItemG, RewardSelectG, StartNPC, StrictLimit, SubTitle, Type |
| quest_act4 | LoadQuestDrop | 87 | AreaCode, DropRate, IsResourceNum, ItemID, MonsterID, ShareEnable, StrictQuestArea |
| quest_event | Load | 476 | ID, LuaCmd, LuaCmd2, NextID, Selection, Text |
| quest_event | LoadItemGroup | 50 | ItemUnit |
| quest_event | LoadMission | 40 |  |
| quest_event | LoadQuest | 67 | Book, CloseNPC, Demand1Class, DemandBClass, DescAccepted, DescFinish, DescPerforming, DescStart, DescSummary, DungeonEnable, FriendQuest, GuildParty, ID, LimitLv, LimitLvUp, LimitQuest, MainTitle, NextID, OwnerNPC, PlayMapID, PromotionLv, PromotionType, ProperLv, RewardExp, RewardGP, RewardGold, RewardItemG, RewardSelectG, StartNPC, StrictLimit, SubTitle, Type |
| quest_event | LoadQuestDrop | 36 | AreaCode, DropRate, IsResourceNum, ItemID, MonsterID, ShareEnable, StrictQuestArea |
| quest_promotion | Load | 446 | ID, LuaCmd, LuaCmd2, NextID, Selection, Text |
| quest_promotion | LoadItemGroup | 35 | ItemUnit |
| quest_promotion | LoadMission | 35 | AlimiText, ExtraSetting |
| quest_promotion | LoadQuest | 70 | Behind, Book, CloseNPC, Demand1Class, DemandBClass, DescAccepted, DescFinish, DescStart, DescSummary, FriendQuest, GuildParty, ID, LimitLv, LimitQuest, MainTitle, NextID, OfferItemG, PlayMapID, PromotionLv, PromotionType, ProperLv, RewardExp, RewardGP, RewardGold, RewardItemG, StartNPC, StrictLimit, SubTitle, Type |
| quest_promotion | LoadQuestDrop | 0 |  |
| questtype | LoadQuestType | 11 | AlimiColor, BaseType, DevNick, HeaderColor, HeaderText, LoopType, MainPriority, NpcIcon, Priority, RadarIcon, SelectionColor, SelectionHeader, Type |
| riding | LoadAbility | 27 | AtkSpeedRate, Attack, BackAtkPenaltyProb, BloodScale, BreakDefProb, BreakProb, CriticalPowUPRate, CriticalProb, Defence, DyingExpression, Grade, HP, HPRecoverPoint, HPgauge, HeavyLv, ID, ImmunDeBuffGroup, Lv, MagicAtk, MagicDef, MoveSpeedRate, Name, Race, ResourceNum, ScaleRate, Type |
| riding | LoadEffect | 27 | Division, EffectID, EffectName, Icon, IconToolTip, SkillItemToolTip |
| riding | LoadRiding | 27 | BonusRate, ColPartFilter, EffectID, ID, Icon, Transform, VehicleID |
| riding | LoadRidingTransform | 91 | Effect, EndEffect, ExcludeMesh, ID, ResourceNum, ScaleRate |
| roulette | LoadReward | 12 | ID, Notify, Rate, RewardType, Value |
| roulette | LoadRoulettePoint | 4 | SavingPointType, Value |
| roulette | LoadSavingAr | 1 | SavingArType, Value |
| siege | LoadCastle | 16 | GuildSkill, Name, Tex |
| skill | LoadCombat | 5 | BuffList, ID |
| skill | LoadDynamicLinkData | 375 | ActivateCategory, AnimCategory, Command, EnableCancel, EnableLink, NeedSkill, Property, QuickDir, TargetSkill |
| skill | LoadMotionLinkData | 501 | Anim, ChangeAnim, ChangeAnimType, Command, Count, Type, UseMP |
| skill | LoadPartyChain | 7 | AtkDelay, AtkOption, FighterAtkAnim, FighterFailAnim, FighterSuccessAnim, HunterAptPos, HunterAtkAnim, HunterFailAnim, HunterSuccessAnim, KnightAptPos, KnightAtkAnim, KnightFailAnim, KnightSuccessAnim, MageAtkAnim, MageFailAnim, MageSuccessAnim, Option, Range, ThiefAtkAnim, ThiefFailAnim, ThiefSuccessAnim, TornadoEffect, TornadoInflRange, TornadoRange, WarriorAptPos, WarriorAtkAnim, WarriorFailAnim, WarriorSuccessAnim |
| skill | LoadSkill | 3586 | ActivateCategory, Activation, AnimCategory, AtkAddValue, AtkType, AtkValue, BaseSlot, BaseSupply, Chaos, Command, Coolness, CreateChakraType, DelayParam1, DelayParam2, DelayType, Demand1Class, DemandBClass, DemandPoint, DemandSkill, EffectRepeat, EnableCancel, EnableLink, EnableSkillIndex, Group, ID, IconImgFilePath, Lv, Movie, Name, NameIndex, OnlyEnableSkillIndex, OnlyWarFlag, Part, Passion, QuickDir, ReqWeapon, ReuseDelay, SkillEffect, ToolTip, Type, WasteChakra, WasteChakraType, WasteHP, WasteItem, WasteMP, WasteMPRate |
| skill | LoadSummonSkill | 5 | MaxCardLv, MinCardLv |
| skilltree | LoadSkillTree | 840 | Demand1Class, DemandBClass, Dir01, Dir02, Dir03, Dir04, Dir05, Dir06, Dir07, Dir08, Dir09, Dir10, Line01, Line02, Line03, Line04, Line05, Line06, Line07, Line08, Line09, Line10, Type |
| smelting | LoadGrowth | 0 |  |
| smelting | LoadGrowthLvCorrect | 0 |  |
| smelting | LoadGrowthUgCorrect | 0 |  |
| smelting | LoadSmelting | 0 |  |
| smelting | LoadSmeltingCount | 0 |  |
| smelting | LoadSmeltingEXP | 0 |  |
| statrevise | 3 functions | - | - |
| storelist | Load | 50 | ID, PriceSet, StoreList |
| stsetting | LoadStBonus | 1 | STBonusEnable, STBonusMax, STBonusPointMax, StBonus |
| stsetting | LoadStDungeon | 44 | DungeonID, DungeonSTPoint |
| stsetting | LoadStValue | 1 | BonusMaxST, DefaultMaxST, STLumpRecover, STRecoverTime, STWeekRecover, STWeekRecoverDay, WeekDay, WeekMaxST |
| summon | LoadGradeData | 4 | Delay, Grade |
| summon | LoadSummonAbility | 60 | GradeAbility, Lv, WarSpeedRate |
| teaching | LoadBonusExp | 2 | BonusType, Value |
| teaching | LoadBuff | 2 | TeachBuff, Type |
| teaching | LoadDiffByQuestionnaire | 50 | DiffRate, Grade |
| teaching | LoadDiffByStartLv | 40 | DiffRate, StartLv |
| teaching | LoadGraduationReward | 2 | DiffAr, DiffItem, FixAr, FixItem, Type |
| teaching | LoadLevelReward | 14 | Item, Lv, Type |
| teaching | LoadStressReward | 6 | Item, Stress, Type |
| title | LoadEffect | 42 | Division, EffectID, InputCount, SkillItemToolTip |
| title | LoadTitle | 43 | TitleBuff, TitleDesc, TitleID, TitleName |
| training | LoadAbility | 7 | AtkSpeedRate, Attack, BackAtkPenaltyProb, BloodScale, BreakProb, CriticalPowUPRate, CriticalProb, Defence, DyingExpression, EnableCatch, FaceImageFilePath, Grade, HP, HPRecoverPoint, HPgauge, HeavyLv, ID, Lv, MagicAtk, MagicDef, MoveSpeedRate, Name, Race, ResourceNum, ScaleRate, Type, WeaponResist |
| training | LoadCombo | 46 | Demand1Class, DemandBClass, FileName |
| training | LoadStandardAbility | 60 | Attack, Defence, HP, MonLv |
| training | LoadTarget | 7 | ClassID, MonsterID |
| transform | LoadDynamicLinkData | 8 | ActivateCategory, AnimCategory, Command, EnableCancel, EnableLink, NeedSkill, Property, QuickDir, TargetSkill |
| transform | LoadMonTransform | 12 | AI, ID, NickName, ResourceNum |
| transform | LoadMotionLinkData | 28 | Anim, ChangeAnim, ChangeAnimType, Command, SkillID, Type |
| transform | LoadSkill | 181 | ActivateCategory, Activation, AnimCategory, AtkValue, BaseSupply, Chaos, Command, Coolness, DelayType, Demand1Class, DemandAr, DemandBClass, DemandLv, DemandSkill, Division, EffectRepeat, EnableCancel, EnableLink, ID, IconImgFilePath, Lv, Name, NameIndex, Part, Passion, QuickDir, ReuseDelay, SkillEffect, ToolTip, Type, WasteHP, WasteItem, WasteMP, WasteMPRate |
| transform | LoadStoreTransform | 1 | ID, ResourceNum, ScaleRate |
| transform | LoadTransform | 49 | Atk, AtkSpeed, BreakProb, CanUseItem, Chance, Chaos, Con, Coolness, CriticalPower, CriticalProb, Defence, DyeColorSkin, DyeColorTypeA, DyeColorTypeB, Effect, EndEffect, ExcludeMesh, HealthPoint, HeavyLevel, ID, Intelligence, Luck, MagicDefence, MaintainHPMP, ManaPoint, Matk, MoveSpeed, NickName, Passion, ResourceNum, ScaleRate, Skill, Str, UseDye, Wisdom |
| tutorialreward | 0 functions | - | - |
| visualeffect | 0 functions | - | - |
| waypoint | LoadLevelCost | 60 |  |
| waypoint | LoadPortalCost | 11 | Dest, StartID |
