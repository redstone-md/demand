import type { MetadataRoute } from "volt-rs";

/** Lets browsers install the panel as an app. The colours are those of the dark theme in `globals.css`. */
export default function manifest(): MetadataRoute.Manifest {
  return {
    id: "/",
    name: "Demand",
    short_name: "Demand",
    description: "On-demand game servers on your own cloud credits, rented capacity or home hardware.",
    start_url: "/dashboard",
    scope: "/",
    display: "standalone",
    background_color: "#121212",
    theme_color: "#121212",
    categories: ["games", "utilities"],
    icons: [
      { src: "/icons/icon-192.png", sizes: "192x192", type: "image/png", purpose: "any" },
      { src: "/icons/icon-512.png", sizes: "512x512", type: "image/png", purpose: "any" },
      { src: "/icons/maskable-512.png", sizes: "512x512", type: "image/png", purpose: "maskable" },
    ],
    shortcuts: [
      { name: "Servers", url: "/servers", icons: [{ src: "/icons/icon-192.png", sizes: "192x192" }] },
      { name: "New server", url: "/servers/new", icons: [{ src: "/icons/icon-192.png", sizes: "192x192" }] },
    ],
  };
}
