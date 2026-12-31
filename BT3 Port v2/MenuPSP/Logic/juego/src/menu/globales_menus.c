/* Las variables sin valor inicial (.bss) de los menús que ningún archivo C define, con el tamaño de config/symbols. Sin cabeceras: las de
 * unos menús chocan con las de otros, y aquí solo importa el tamaño. */
#include "types.h"

u8 gUbMenuPlate3Open[0x4] __attribute__((aligned(4)));
u8 gCharRefState[0x24] __attribute__((aligned(4)));
u8 gChrPassBits[0x20] __attribute__((aligned(4)));
u8 gChrPassMtState[0x9c0] __attribute__((aligned(4)));
u8 gChrPassText[0x30] __attribute__((aligned(4)));
u8 gOldPassBits[0x20] __attribute__((aligned(4)));
u8 gOldPassMtState[0x9c0] __attribute__((aligned(4)));
u8 gOldPassText[0x30] __attribute__((aligned(4)));
u8 gPassChk[0x4] __attribute__((aligned(4)));
u8 gSimCardNext[0x4] __attribute__((aligned(4)));
u8 gSimCardOrder[0x28] __attribute__((aligned(4)));
u8 gSimCardPicked[0x1] __attribute__((aligned(4)));
u8 gSimCardRank[0x4] __attribute__((aligned(4)));
u8 gSimCardShown[0x28] __attribute__((aligned(4)));
u8 gSimCardWrong[0x1] __attribute__((aligned(4)));
u8 gSimPopoDx[0x4] __attribute__((aligned(4)));
u8 gSimPopoDy[0x4] __attribute__((aligned(4)));
u8 gSimPopoSpeed[0x4] __attribute__((aligned(4)));
u8 gSimPopoState[0x4] __attribute__((aligned(4)));
u8 gSimPopoTarget[0x4] __attribute__((aligned(4)));
u8 gSimPopoA[0x4] __attribute__((aligned(4)));
u8 gSimPopoB[0x4] __attribute__((aligned(4)));
u8 gSimPopoCount[0x4] __attribute__((aligned(4)));
u8 gSimPopoWon[0x4] __attribute__((aligned(4)));
u8 gSimPopoRank[0x4] __attribute__((aligned(4)));
u8 gSimRockFlags[0x1] __attribute__((aligned(4)));
u8 gSimRockHits[0x4] __attribute__((aligned(4)));
u8 gSimRockLeft[0x4] __attribute__((aligned(4)));
u8 gSimRockRank[0x4] __attribute__((aligned(4)));
u8 gSimRockSpeed[0x4] __attribute__((aligned(4)));
u8 gSimRockX[0x4] __attribute__((aligned(4)));
u8 gSimTrainOutcome0[0x4] __attribute__((aligned(4)));
u8 gSimTrainOutcome1[0x4] __attribute__((aligned(4)));
u8 gSimTrainOutcome2[0x4] __attribute__((aligned(4)));
u8 gJobQueue[0x4] __attribute__((aligned(4)));
