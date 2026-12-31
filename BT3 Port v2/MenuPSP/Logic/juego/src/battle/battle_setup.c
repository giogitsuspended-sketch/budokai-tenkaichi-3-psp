/* La preparación de una pelea, que es lo único del combate que usan los menús: de battle_load.c (0x1291D0..0x12B570), más las
 * funciones de battle_work.c que devuelven sus bloques. Sin las opciones de prueba del port de PC. */
#include "common.h"
#include "battle/battle_setup.h"
#include "sys/save.h"

extern void *memset(void *dst, s32 c, u32 n);
extern void *memcpy(void *dst, const void *src, u32 n);
extern s32 rand(void);
extern void ItemSet_GetStats(BattleItemSet *items, s32 *stats, s32 *ability, s32 chara);

BattleWork gBattleWork;
BtlReplay gBattleReplay;

void BattleSetup_Clear(void);

BattleWork *Battle_GetWork(void) {
    return &gBattleWork;
}

/* En el original además vacía el resultado y los sucesos, que el memset ya deja a cero salvo waitFlag. */
void Battle_ClearWork(void) {
    memset(Battle_GetWork(), 0, sizeof(BattleWork));
    BattleSetup_Clear();
    Battle_GetEventWork()->waitFlag = 1;
}

BattleSetup *Battle_GetSetup(void) {
    return &Battle_GetWork()->setup;
}

BattleResult *Battle_GetResult(void) {
    return &Battle_GetWork()->result;
}

BattleEvents *Battle_GetEventWork(void) {
    return &Battle_GetWork()->events;
}

BattleMemberPool *Battle_GetWork5A8(void) {
    return &Battle_GetWork()->pool;
}

s32 Battle_GetMode(void) {
    return Battle_GetSetup()->rule.mode;
}

#define SETUP() Battle_GetSetup()

/*
 * Side and member lookups. The original computes `setup + side * 0x270` first and adds the field offset
 * last, which only comes out when the setup pointer and the element pointer are locals (as here);
 * `SETUP()->sides[n].field` written in one expression adds the operands the other way round.
 */
static inline BattleSide *Side(s32 n) {
    BattleSetup *setup = SETUP();

    return &setup->sides[n];
}

static inline BattleMember *Member(s32 n, s32 i) {
    BattleSide *side = Side(n);

    return &side->members[i];
}

/* Clamps the eight bonus levels of a member to -20..20, or -20..60 when wide. */
void BtlMember_ClampBonus(BattleMember *m, s32 wide) {
    s32 min;
    s32 max;

    if (wide != 0) {
        min = -20;
        max = 60;
    } else {
        min = -20;
        max = 20;
    }
    if (m->bonus[0] > max) {
        m->bonus[0] = max;
    } else if (m->bonus[0] < -20) {
        m->bonus[0] = min;
    }
    if (m->bonus[1] > max) {
        m->bonus[1] = max;
    } else if (m->bonus[1] < -20) {
        m->bonus[1] = min;
    }
    if (m->bonus[2] > max) {
        m->bonus[2] = max;
    } else if (m->bonus[2] < -20) {
        m->bonus[2] = min;
    }
    if (m->bonus[3] > max) {
        m->bonus[3] = max;
    } else if (m->bonus[3] < -20) {
        m->bonus[3] = min;
    }
    if (m->bonus[4] > max) {
        m->bonus[4] = max;
    } else if (m->bonus[4] < -20) {
        m->bonus[4] = min;
    }
    if (m->bonus[5] > max) {
        m->bonus[5] = max;
    } else if (m->bonus[5] < -20) {
        m->bonus[5] = min;
    }
    if (m->bonus[6] > max) {
        m->bonus[6] = max;
    } else if (m->bonus[6] < -20) {
        m->bonus[6] = min;
    }
    if (m->bonus[7] > max) {
        m->bonus[7] = max;
    } else if (m->bonus[7] < -20) {
        m->bonus[7] = min;
    }
}

/* Recomputes bonus levels, AI type and ability bits of a member from its equipped items. */
void BtlMember_ApplyItems(BattleMember *m) {
    s32 ability[4];
    s32 stats[5];
    s32 i;

    ItemSet_GetStats(&m->items, stats, ability, m->chara);
    m->bonus[0] = 0;
    m->bonus[1] = stats[2];
    m->bonus[2] = stats[0];
    m->bonus[3] = stats[1];
    m->bonus[4] = stats[2];
    m->bonus[5] = stats[3];
    m->bonus[6] = stats[3];
    m->bonus[7] = stats[3];
    m->aiType = stats[4];
    for (i = 0; i < 4; i++) {
        m->ability[i] = ability[i];
    }
}

/*
 * Clears a member and fills it: items (optional), character, costume, variant, CPU level, health.
 * BtlMember_ApplyItems runs while m->chara is still 0, so without an AI item the AI type is the one of
 * character 0, whatever `chara` is.
 */
void BtlMember_Init(BattleMember *m, s32 chara, s32 costume, s32 variant, s32 cpuLevel, f32 health,
                    BattleItemSet *items) {
    memset(m, 0, sizeof(BattleMember));
    if (items != NULL) {
        m->items = *items;
    }
    BtlMember_ApplyItems(m);
    m->chara = chara;
    m->costume = costume;
    m->variant = variant;
    m->cpuLevel = cpuLevel;
    m->health = health;
}

/* Forces the settings a mode does not allow (split-screen, time limit, team size, who is CPU). */
void BattleSetup_FixForMode(void) {
    BattleRule *rule = &SETUP()->rule;
    BattleSide *side;
    s32 i;
    s32 j;

    if (Battle_GetMode() != 0 && Battle_GetMode() != 4) {
        if (rule->screenMode == 1) {
            rule->screenMode = 0;
        }
    }
    if (Battle_GetMode() == 9) {
        if (rule->timeLimit != 0) {
            rule->timeLimit = 0;
        }
    }
    if (Battle_GetMode() == 7) {
        if (rule->timeLimit != 5) {
            rule->timeLimit = 5;
        }
    }
    for (i = 0; i < 2; i++) {
        side = &SETUP()->sides[i];
        switch (Battle_GetMode()) {
        case 2:
            break;
        case 9:
            if (side->control != 2) {
                side->control = 2;
                for (j = 0; j < 5; j++) {
                    BattleMember *m = &SETUP()->sides[i].members[j];

                    m->cpuLevel = 29;
                    m->aiType = 0;
                }
            }
            break;
        case 6:
            if (side->memberCount != 1) {
                side->memberCount = 1;
            }
            if (i == 0) {
                if (side->control != 0) {
                    side->control = 0;
                }
            }
            if (i == 1) {
                if (side->control != 2) {
                    side->control = 2;
                }
                if (side->members[0].cpuLevel != -1) {
                    side->members[0].cpuLevel = -1;
                }
            }
            break;
        case 4:
            if (side->memberCount != 1) {
                side->memberCount = 1;
            }
            break;
        case 3:
            if (i == 0) {
                if (side->memberCount != 1) {
                    side->memberCount = 1;
                }
                if (side->control != 0) {
                    side->control = 0;
                }
            }
            if (i == 1) {
                if (side->control != 2) {
                    side->control = 2;
                }
            }
            break;
        case 7:
            if (side->control != 2) {
                side->control = 2;
            }
            break;
        }
    }
    if (Battle_GetMode() == 9) {
        SETUP()->rule.mode = 6;
    }
}

/* Sets a side's usable-character bits: a copy of src, or the save's unlocked characters. */
void BattleSetup_InitCharaBits(BattleCharaBits *dst, BattleCharaBits *src) {
    if (src != NULL) {
        *dst = *src;
    } else {
        memset(dst, 0, sizeof(BattleCharaBits));
        dst->bits[0] = gSaveData->charaBits[0];
        dst->bits[1] = gSaveData->charaBits[1];
        dst->bits[2] = gSaveData->charaBits[2];
    }
}

/* Unless options were given, takes the two per-side options from the save data. */
void BattleSetup_DefaultOptions(void) {
    BattleOption *opt = &SETUP()->option;

    if (opt->isSet == 0) {
        memset(opt, 0, sizeof(BattleOption));
        opt->optA[0] = gSaveData->unk1694;
        opt->optA[1] = gSaveData->unk1694;
        opt->optB[0] = gSaveData->unk1698;
        opt->optB[1] = gSaveData->unk1698;
    }
}

/* Zeroes the setup and writes its magic "btls" and version 7. */
void BattleSetup_Clear(void) {
    memset(SETUP(), 0, sizeof(BattleSetup));
    SETUP()->magic[0] = 'b';
    SETUP()->magic[1] = 't';
    SETUP()->magic[2] = 'l';
    SETUP()->magic[3] = 's';
    SETUP()->version = 7;
}

/* Clears bit 0 of the replay data flags. */
void BattleReplay_ClearDataFlag(void) {
    BattleReplay_GetData()->flags &= ~1;
}

/* Selects battle script n (stored + 1; 0 = no script). */
void BattleSetup_SetScript(s32 script) {
    SETUP()->script = script + 1;
}

/* Sets the two per-side options explicitly. */
void BattleSetup_SetOptions(s32 optA0, s32 optA1, s32 optB0, s32 optB1) {
    BattleOption *opt = &SETUP()->option;

    memset(opt, 0, sizeof(BattleOption));
    opt->isSet = 1;
    opt->optA[0] = optA0;
    opt->optA[1] = optA1;
    opt->optB[0] = optB0;
    opt->optB[1] = optB1;
}

/* Sets option word 0x14 and takes the per-side options from the save data. */
void BattleSetup_SetOption14(s32 val) {
    BattleOption *opt = &SETUP()->option;

    memset(opt, 0, sizeof(BattleOption));
    opt->isSet = 1;
    opt->unk14 = val;
    opt->optA[0] = gSaveData->unk1694;
    opt->optA[1] = gSaveData->unk1694;
    opt->optB[0] = gSaveData->unk1698;
    opt->optB[1] = gSaveData->unk1698;
}

/* Sets the battle rules; bgm 24 means a random one of 0..23. */
void BattleSetup_SetRule(s32 screenMode, s32 mode, s32 bgm, s32 timeLimit, s32 announcer, s32 stage, s32 unk10) {
    BattleRule *rule = &SETUP()->rule;

    rule->screenMode = screenMode;
    rule->mode = mode;
    if (bgm == 24) {
        rule->bgm = rand() % 24;
    } else {
        rule->bgm = bgm;
    }
    rule->timeLimit = timeLimit;
    rule->announcer = announcer;
    rule->unk10 = unk10;
    rule->stage = stage;
    rule->curStage = stage;
}

/* Sets one side: who controls it, pad, team size, options, lead member and usable characters. */
void BattleSetup_SetSide(s32 sideNo, s32 control, s32 pad, s32 memberCount, s32 unk1FC, s32 unk200, s32 lead,
                   BattleCharaBits *bits) {
    BattleSide *side = Side(sideNo);

    side->control = control;
    side->pad = pad;
    side->memberCount = memberCount;
    side->unk200 = unk200;
    side->unk1FC = unk1FC;
    side->lead = lead;
    BattleSetup_InitCharaBits(&side->charaBits, bits);
}

/* Sets one team member from 0-based item ids stored in 32-bit words. */
void BattleSetup_SetMemberByItemIds(s32 sideNo, s32 idx, s32 chara, s32 costume, s32 variant, s32 cpuLevel,
                                    f32 health, u32 *itemIds) {
    BattleMember *m = Member(sideNo, idx);
    BattleItemSet items;
    s32 i;

    memset(&items, 0, sizeof(items));
    for (i = 0; i < 8; i++) {
        items.id[i] = *(u16 *)&itemIds[i] + 1;
    }
    BtlMember_Init(m, chara, costume, variant, cpuLevel, health, &items);
}

/* Sets one team member (items: 1-based u16 ids or NULL). */
void BattleSetup_SetMember(s32 sideNo, s32 idx, s32 chara, s32 costume, s32 variant, s32 cpuLevel, f32 health,
                           BattleItemSet *items) {
    BtlMember_Init(Member(sideNo, idx), chara, costume, variant, cpuLevel, health, items);
}

/* Sets entry idx of the opponent pool and the pool size. */
void BattleSetup_SetPoolMember(s32 count, s32 idx, s32 chara, s32 costume, s32 variant, s32 cpuLevel, f32 health,
                               BattleItemSet *items) {
    BattleMemberPool *pool = Battle_GetWork5A8();

    pool->count = count;
    pool->cur = 0;
    BtlMember_Init(&pool->members[idx], chara, costume, variant, cpuLevel, health, items);
}

/* BattleSetup_FinishEx(0). */
void BattleSetup_Finish(void) {
    BattleSetup_FinishEx(0);
}

/* Last step of a setup: mode fix-ups, lead character, bonus clamps, rule.unk18, options, replay copy. */
void BattleSetup_FinishEx(s32 wide) {
    s32 cpuWide;
    s32 i;
    s32 j;
    BattleSide *side;
    BattleMember *m;
    BattleRule *rule;
    BattleSetup *setup;
    BattleMemberPool *pool;

    BattleSetup_FixForMode();
    switch (Battle_GetMode()) {
    case 1:
    case 2:
    case 3:
    case 4:
        cpuWide = 1;
        break;
    default:
        cpuWide = 0;
        break;
    }
    if (Battle_GetMode() == 3) {
        pool = Battle_GetWork5A8();
        pool->cur = 0;
        for (j = 0; j < 50; j++) {
            BtlMember_ClampBonus(&pool->members[j], 1);
        }
        SETUP()->sides[1].members[0] = pool->members[0];
    }
    for (i = 0; i < 2; i++) {
        setup = SETUP();
        side = &setup->sides[i];
        side->startForm.chara = side->members[side->lead].chara;
        side->startForm.costume = side->members[side->lead].costume;
        side->startForm.variant = side->members[side->lead].variant;
        side->form.chara = side->startForm.chara;
        side->form.costume = side->startForm.costume;
        side->form.variant = side->startForm.variant;
        switch (Battle_GetMode()) {
        case 2:
        case 3:
        case 4:
        case 7:
        case 9:
            if (side->control != 2) {
                break;
            }
        case 1:
            side->charaBits.bits[0] = -1;
            side->charaBits.bits[1] = -1;
            side->charaBits.bits[2] = -1;
            break;
        case 5:
        case 6:
        case 8:
            break;
        }
        for (j = 0; j < 5; j++) {
            m = &SETUP()->sides[i].members[j];
            if (side->control == 2) {
                if (cpuWide) {
                    BtlMember_ClampBonus(m, 1);
                } else {
                    BtlMember_ClampBonus(m, 0);
                }
            } else if (wide) {
                BtlMember_ClampBonus(m, 1);
            } else {
                BtlMember_ClampBonus(m, 0);
            }
        }
    }
    rule = &SETUP()->rule;
    rule->unk18 = 0;
    if (Battle_GetMode() == 1) {
        for (i = 0; i < 7; i++) {
            s32 mask = 1 << i;

            if (!(gSaveData->unlockFlags & mask)) {
                rule->unk18 = i + 1;
                break;
            }
        }
    }
    BattleSetup_DefaultOptions();
    SETUP()->unk5A0 = 1;
    memset(&gBattleReplay, 0, sizeof(BtlReplay));
    gBattleReplay.setup = *SETUP();
}

/* Returns the replay block (and its size) for saving; clears its two trailing words. */
BtlReplay *BattleReplay_GetBuffer(s32 *size) {
    BtlReplay *rep;

    if (size != NULL) {
        *size = sizeof(BtlReplay);
    }
    rep = &gBattleReplay;
    rep->loaded = 0;
    rep->unk1ABA4 = 0;
    return rep;
}

/* Installs a loaded replay block: its setup becomes the battle setup. Returns 1 when the block is valid. */
s32 BattleReplay_Load(BtlReplay *buf, s32 size) {
    if (buf != NULL) {
        if (size == sizeof(BtlReplay)) {
            if (*(u64 *)buf == (((u64)BTL_SETUP_VERSION << 32) | BTL_SETUP_MAGIC)) {
                *SETUP() = buf->setup;
                memset(&gBattleReplay, 0, sizeof(BtlReplay));
                gBattleReplay.setup = buf->setup;
                memcpy(&gBattleReplay.data, &buf->data, sizeof(BtlReplayData) + sizeof(s32));
                gBattleReplay.active = 1;
                gBattleReplay.loaded = 1;
                return 1;
            }
        }
    }
    return 0;
}

/* Non-zero while the battle plays a replay. */
s32 BattleReplay_IsActive(void) {
    return gBattleReplay.active;
}

/* Non-zero when the replay block came from BattleReplay_Load. */
s32 BattleReplay_IsLoaded(void) {
    return gBattleReplay.loaded;
}

/* Returns the recorded data part of the replay block. */
BtlReplayRec *BattleReplay_GetData(void) {
    return (BtlReplayRec *)&gBattleReplay.data;
}
