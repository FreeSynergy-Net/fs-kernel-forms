# Open work – fs-kernel-forms

These are the open items for this repo, moved here from the program checklist.

- [ ] Open flow phase 1: window id with record, WhenOpen as data, decide and Opened, before the next stage and the scope style rule.
- [ ] Host windows should only provide the window and the instance hand-over with the scope option.
- [ ] Cut the in_parent and style-of-parent options and replace them with per-element theme fallback.
- [ ] Switch the frontend during a run per area (tabs and split), add the frontend-switch picture, and finish the non-must cards.
- [ ] Two open() paths (FakeWindows, HostWindows) should share one core; fresh() runs under the open lock, a deadlock risk once a real module answers synchronously.
- [ ] The one-pane layout is blank without a notice when the source serves no grouped fields.
- [ ] Forms offers the settings page as a template; fs-settings becomes a fill without copy.
- [ ] State column filled from the value layer; lands with the next forms release and starter pin.
- [ ] The starter implements `OpenWith` (the fs-forms-run port, released in 0.7.1); until then the other-frontend lines stay locked "not finished yet".
- [ ] A theme setting the host applies and shows (today the host only reads dark or light from `ThemeState`, and a program window hides `theme.*`); needs the components and settings side.
- [ ] Picture test: change a setting (theme or frontend), the picture changes; proves the settings page has an effect.
- [ ] Free panels (everything in a window is a panel; side, in flow, docked, floating, own window): frames `flow` and `dock` are in the contract but have no run object (only `split`, `tabs`); build them as registered frame objects.
- [ ] Free panels: a floating panel (moves above the page, own size) as a frame kind or a placement, not a separate mechanism.
- [ ] Free panels: the person arranges panels at run time (drag to dock, split, float, tear out into an own window) and the arrangement is kept per person as data; today only the author's description arranges them.
- [ ] Layout node kinds as objects (cut CUT-layout-node-kinds.md, packages LM-0..LM-7): the node `Frontend` is refused by store and wire today; one declaration per kind. Waits for the stock LM-0.
- [x] 14.12. `--color-scheme`, `StyleInUse` and `LookFollow` (live re-style from `Sources::look_settings`): landed and tagged as forms v0.8.0 (pinned to fs-components v0.7.1, no DEV patch).
- [ ] Look follow, proven in a real window: settings program -> service -> window, end to end, in the installed package; `look_pictures` runs nowhere (no adapter locally, none in CI) so the pixel proof stays unproven until one machine with an adapter runs it. Also on C1's repaint card in the starter.
- [ ] `LookFollow` applies the theme off the UI thread and nothing asks for a redraw (K2): apply on the UI thread or request a redraw after applying; the call is forms/components, the end-to-end test is the starter's.
- [ ] `LookFollow::start` takes an injected `Arc<dyn Clock>` (today `SystemClock` is built inside the thread).
- [ ] The wall clock can step back (NTP): the negative difference of the look pace becomes 0 and the pace restarts; keep the maximum so time never runs backwards.
- [ ] First act (v0.8.2): not proven in a real launch loop (form in a real window, repaint after the swap to the program, menus and keys inside the host, close during the form); acceptance is one real run in the starter's channel run.
- [ ] First act: launch sequencing, window swap and `set_title` belong in `fs-components-app` (card for C4); today the title stays the form's title after the swap.
- [ ] First act: confirm that the click closure runs synchronously (the swap to the program must not race the form's last write).
- [ ] First act: `use_style_of` is not re-applied at the swap from the form to the program.
- [ ] `RecordKey` accepts a `provider:` prefix (today a bare id only).
- [ ] The `FakeWindows` helpers sit behind the `testing` feature, not in the normal build.
- [ ] Edit-mode fields are not yet offered by `HostWindows`.
- [ ] Wording: "the starter's repaint card" in the CHANGELOG names the card by its old title; use the checklist line's title.
- [ ] Run 5 (C1): a stale save shows the raw code `form-source-conflict`, and the other window's list does not refresh after a save; show the named refusal text and re-read the list of the other window.
- [ ] Run 5 (C1): the Value cell shows the raw choice values `light` and `standard`; show the choice label.
- [ ] Run 5 (C1): when the change-style dialog opens the text wraps letter by letter (no minimum width); the min-width/wrap card applies.
- [ ] Run 5 (C1): the owner shows as a raw urn (`ref-no-owner`): `Membership.who` is not resolved for `me`; owner of the fix unknown (forms or module person).
- [ ] Greyed Member menu (add, invite): the cause is in fs-module-group (`members_page` offers an empty page-level `may`; group 0.3.5, C4), not in forms and not in fs-groups; source 3 IS loaded (run 6 datum). Nothing to do here once 0.3.5 is served; delete this card then.
- [ ] Menu entries of a served command show the command label from the SERVING module's text object (no `label =` copy in the program description); the greyed/raw member entries of fs-groups need it if the host shows a raw key.
- [ ] 14.12. `crates/fs-forms-bin`: the `fs-kernel-types` git dependency (old rev of fs-types). after fs-kernel-types/objects are landed under their new names, move this git dependency's `rev` to the landed head or a registry pin.
