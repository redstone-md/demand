const week = document.getElementById("week");
const show = (id, text) => (document.getElementById(id).textContent = text);

function update() {
  const share = week.value / 168;
  show("chosen", week.value);
  show("used", week.value);
  show("share", `${Math.round((1 - share) * 100)}%`);
  document.getElementById("lane").style.width = `${share * 100}%`;
}
week.addEventListener("input", update);
update();
