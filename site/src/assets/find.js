const plain = (text) => text.toLowerCase().replace(/[^\p{L}\p{N}]+/gu, "");
const games = [...document.querySelectorAll("#games li")].map((node) => ({ node, name: plain(node.textContent) }));
const find = document.getElementById("find");

function filter() {
  const wanted = plain(find.value);
  for (const { node, name } of games) node.hidden = !name.includes(wanted);
  document.getElementById("none").hidden = games.some(({ node }) => !node.hidden);
}
find.addEventListener("input", filter);
filter();
