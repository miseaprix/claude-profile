// Shared by the window and the menu bar panel.
const { core, event } = window.__TAURI__;
export const invoke = core.invoke;
export const $ = (s, root = document) => root.querySelector(s);

export let i18n = { strings: {}, available: [] };
export const t = (key, values = {}) =>
  (i18n.strings[key] ?? key).replace(/\{(\w+)\}/g, (_, k) => values[k] ?? "");
export const errorText = (e) => (e?.code ? t(`error.${e.code}`, { detail: e.detail }) : String(e));

export function el(tag, props = {}, ...children) {
  const node = Object.assign(document.createElement(tag), props);
  node.append(...children.filter((c) => c != null));
  return node;
}

export function notice(text, action) {
  const box = $("#notice");
  box.replaceChildren(text ?? "", ...(action ? [action] : []));
  box.hidden = !text;
}

async function translate() {
  i18n = await invoke("i18n");
  document.documentElement.lang = i18n.lang;
  document.querySelectorAll("[data-t]").forEach((n) => (n.textContent = t(n.dataset.t)));
}

export function iconOf(p) {
  if (p.icon) return el("img", { src: p.icon, alt: "", className: "icon" });
  const initial = el("span", { className: "icon initial", textContent: [...p.name][0] }, );
  initial.ariaHidden = "true";
  return initial;
}

export function stateOf(p) {
  const text = !p.desktop_dir ? t("terminal_only") : t(p.running ? "open" : "stopped");
  return el("span", { className: "state", textContent: text });
}

// Launch and terminal buttons. `launch` lets the window guide a first sign-in.
export function actionsOf(p, launch) {
  const terminal = el("button", { textContent: t("terminal"), title: t("terminal_for", { name: p.name }) });
  terminal.onclick = () => run(terminal, () => invoke("open_terminal", { id: p.id }));
  if (!p.desktop_dir) return [terminal];
  const main = el("button", { className: p.running ? "" : "primary", textContent: t(p.running ? "show" : "launch") });
  main.ariaLabel = `${main.textContent} ${p.name}`;
  main.onclick = () => run(main, () => launch(p), t("launching"));
  return [terminal, main];
}

export async function run(button, action, busy) {
  const text = button.textContent;
  button.disabled = true;
  if (busy) button.textContent = busy;
  notice();
  try {
    await action();
  } catch (e) {
    notice(errorText(e));
  } finally {
    button.disabled = false;
    button.textContent = text;
  }
}

// Draws again on every change, and keeps the keyboard focus where it was.
export async function start(draw) {
  const refresh = async () => {
    try {
      await translate();
      const state = await invoke("state");
      const buttons = () => [...document.querySelectorAll("#profiles button")];
      const focused = buttons().indexOf(document.activeElement);
      draw(state);
      if (focused >= 0) buttons()[focused]?.focus();
    } catch (e) {
      notice(errorText(e));
    }
  };
  await event.listen("changed", refresh);
  await refresh();
}
