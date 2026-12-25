/** The files of the ready looks, which `server/voice/domain/looks.rs` names. */
export const designUrl = (design: string, wide: boolean) => `/voice/${design}${wide ? "-wide.jpg" : ".png"}`;
export const hostUrl = (design: string) => `/voice/${design}-host.jpg`;
export const iconUrl = (icon: string) => `/voice/icons/${icon}.png`;

/** Whether the picture of a channel is the ready one called `design`. */
export const isDesign = (picture: string, design: string) => picture.endsWith(`/voice/${design}.png`) || picture.endsWith(`/voice/${design}-wide.jpg`);
