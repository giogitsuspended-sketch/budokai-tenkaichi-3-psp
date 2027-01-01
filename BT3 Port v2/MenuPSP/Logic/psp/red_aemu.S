/* La función con la que aemu olvida el servidor que ya buscó, para que lea otra vez server.txt (pspnet_adhoc/exports.exp de aemu). Es de una
 * biblioteca suya: se enlaza sola cuando aemu la carga. Sin aemu no se llama (red_adhoc.c). Escrito por Claude. */
	.set noreorder

#include "pspstub.s"

	STUB_START "sceNetAdhocInternal",0x00090011,0x00010005
	STUB_FUNC  0x2,aemu_OlvidarServidor
	STUB_END
