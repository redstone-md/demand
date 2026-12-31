// Tells the search engines behind IndexNow (Bing, Yandex, Seznam and others) that the pages changed.
// The key is public by design: a file on the site with the same name proves that both have one owner.
import { readFile } from "node:fs/promises";

const key = "c1f0a7de5b8e4b52a4b7b0c5a9e36d18";
const sitemap = await readFile("_site/sitemap.xml", "utf8");
const urlList = [...sitemap.matchAll(/<loc>(.*?)<\/loc>/g)].map(([, url]) => url);
const site = urlList.reduce((shortest, url) => (url.length < shortest.length ? url : shortest));

const answer = await fetch("https://api.indexnow.org/indexnow", {
  method: "POST",
  headers: { "content-type": "application/json; charset=utf-8" },
  body: JSON.stringify({ host: new URL(site).host, key, keyLocation: `${site}${key}.txt`, urlList }),
});
console.log(`IndexNow answered ${answer.status} for ${urlList.length} pages`);
