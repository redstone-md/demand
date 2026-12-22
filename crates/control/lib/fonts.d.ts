import type { GoogleFont } from "volt-rs/font/google";

/** The loader takes any Google family; the framework's types list only the usual ones. */
declare module "next/font/google" {
  export const Handjet: GoogleFont;
}
