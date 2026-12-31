const week = document.getElementById("week");
const hours = [...document.querySelectorAll(".week li")].flatMap((day, weekday) =>
  [...day.querySelectorAll("i")].map((block, hour) => ({ block, dear: price(weekday, hour) })),
);
hours.sort((a, b) => a.dear - b.dear);

/** Evenings come first, and those of the weekend before all others. */
function price(weekday, hour) {
  const late = Math.abs(((hour + 3) % 24) - 23.4);
  return late * 1.6 + (weekday > 3 ? 0 : 5) + (weekday === 6 ? 1.5 : 0);
}

function update() {
  document.getElementById("chosen").textContent = week.value;
  document.getElementById("share").textContent = `${Math.round((1 - week.value / 168) * 100)}%`;
  hours.forEach(({ block }, i) => block.classList.toggle("on", i < week.value));
}
week.addEventListener("input", update);
update();
