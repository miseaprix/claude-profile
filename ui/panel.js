import { $, actionsOf, el, gaugesOf, iconOf, invoke, start, stateOf } from "./app.js";

const launch = async (p) => {
  // A first sign-in needs the guide, which lives in the window.
  if (p.first_run) return invoke("show_window", { login: p.id });
  await invoke("open_desktop", { id: p.id });
  await invoke("close_panel");
};

$("#open").onclick = () => invoke("show_window");
addEventListener("keydown", (e) => e.key === "Escape" && invoke("close_panel"));
new ResizeObserver(() => invoke("panel_height", { height: Math.ceil($("#panel").getBoundingClientRect().height) })).observe($("#panel"));

start(({ profiles }) => {
  $("#profiles").replaceChildren(
    ...profiles.map((p) => {
      const row = el("article", { className: "row" }, iconOf(p), el("div", { className: "who" }, el("h2", { textContent: p.name, title: p.name }), stateOf(p)), ...actionsOf(p, launch), gaugesOf(p, true));
      row.dataset.color = p.color;
      row.classList.toggle("running", p.running);
      return row;
    }),
  );
});
