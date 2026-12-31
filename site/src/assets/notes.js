/** A note beside the screenshot lights the part it speaks of. */
const shown = document.querySelector(".shown");
const light = (part) => {
  for (const element of shown.querySelectorAll("[data-part]")) element.toggleAttribute("data-lit", element.dataset.part === part);
};
for (const button of shown.querySelectorAll("button")) {
  button.addEventListener("pointerenter", () => light(button.dataset.part));
  button.addEventListener("focus", () => light(button.dataset.part));
  button.addEventListener("click", () => light(button.dataset.part));
  button.addEventListener("pointerleave", () => light());
  button.addEventListener("blur", () => light());
}
