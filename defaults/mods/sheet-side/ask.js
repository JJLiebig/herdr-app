import { div, image, svg } from "gpui-kit";
import { h_flex } from "gpui-base";
import { knownAgents, run, shared, terminals } from "herdr";
import { mark } from "./agents.js";

export class Ask {
  constructor(cx) {
    this.silentSince = {};
    // Only to notice the silence running out; it draws nothing by itself.
    cx.timer.every(1000, cx => { if (this.askStatus() !== this.askShown) cx.notify(); });
    // The full-color agent icons, held below (the app lets go of an image
    // unused for a few seconds, and one loaded afresh shows ~0.3 s late).
    cx.spawn(async cx => {
      try { this.icons = (await knownAgents()).filter(a => !a.tint).map(a => a.icon); } catch {}
      cx.notify();
    });
  }
  // This session's Change anything conversation: working, waiting on you, or done.
  askStatus() {
    const ask = shared("ask");
    const term = ask ? terminals().find(term => term.address === ask) : null;
    if (term?.state !== "live") return null;
    const seen = shared("ask.seen");
    if (term.status === "working") return "working";
    if (term.status === "blocked" || term.status === "error") return "blocked";
    // A finish is news until it's opened (app.ask notes the turn it was opened at).
    if (term.turn > (seen ?? 0)) return "done";
    if (seen != null) return "idle";
    // Before its first message is done, it's on it (some say idle while they
    // start), unless it says nothing for long: then it asks before it starts.
    if (term.status) return "working";
    const since = this.silentSince[ask] ??= Date.now();
    return Date.now() - since > 6000 ? "blocked" : "working";
  }
  row(t, narrow) {
    const status = this.askShown = this.askStatus();
    const active = Boolean(status && status !== "idle");
    const icon = svg("mods/workspace-chrome/message-circle.svg").size(14).flex_none();
    return h_flex().id("ask").h(28).mx(8).px(8).gap(6).flex_none().items_center().rounded(7)
      .text_color(t.dim).hover(s => s.bg(t.hover).text_color(t.foreground)).cursor_pointer()
      .on_click(() => run("app.ask"))
      .children((this.icons ?? []).map(icon => image(icon).absolute().size(1).opacity(0)))
      .when(narrow, el => el.px(0).justify_center().tooltip("Change anything").child(active ? mark(t, status, true) : icon))
      .when(!narrow, el => el.child(icon).child(div().flex_1().min_w(0).truncate().child("Change anything"))
        .when(active, el => el.child(mark(t, status, true))));
  }
}
