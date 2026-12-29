# Android Hub UI style

[Light and dark color and type samples](../assets/design/theme.svg) · [Colors, typography and UI review in Vietnamese](THEME.vi.md)

For the default light and dark palettes, use a restrained macOS-inspired desktop style with a neutral canvas, modest
rounding, a single blue accent and compact controls. Rust is the implementation
language; the visual system lives in Iced's shared styles and widgets. This is
an app-specific treatment, not a claim that Iced controls are native AppKit.

| Element | Shared treatment |
| --- | --- |
| Buttons, text inputs, pickers | 10 pt corner radius |
| Input border | 1 pt muted border; 1.5 pt accent on keyboard focus |
| Input surface | Base surface, panel surface when disabled |
| Input placeholder | Readable secondary text in every theme |
| Dialog and empty state titles | 20 pt medium (500) |
| Panel, sidebar and toolbar titles | 18 pt medium (500) |
| Notification title | 14 pt medium (500) |
| Body / compact labels and actions / captions | 14 / 13 / 12 pt regular (400) |
| Disabled buttons | Secondary text on Raised, Text border at 20% opacity |
| Current language and appearance | Checkmark in a fixed 16 pt slot and Raised background |
| Icon | 20 pt SVG viewport, 1.6 pt rounded strokes; filled Android navigation glyphs |
| Icon hover | Subtle neutral fill and accent tint on press. Close icons use a soft accent fill for focus without an outline. Other icons retain the focus ring. |
| Tooltip | 12 pt text, 260 pt maximum content width, 6 pt padding, 8 pt gap |
| Tooltip surface | Opaque theme background, 8 pt corners, thin border, small shadow |

Show name errors directly below the input. Suppress background tooltips and
menus while a blocking dialog is open. Keep the dialog’s own menus available.

Keep labels and hints short. Preserve field labels and validation messages:
placeholder text disappears when people type. Tooltips explain an icon, while
essential information stays visible. Guidance: [Apple text fields](https://developer.apple.com/design/human-interface-guidelines/text-fields)
and [offering help](https://developer.apple.com/design/human-interface-guidelines/offering-help).
The numerical tokens above are Android Hub's choices, not Apple's prescribed values.

Implementation lives in `crates/desktop/src/app/ui/style.rs`, the shared `hint`
helper in `ui.rs`, and the existing keyboard-aware wrappers in `ui/focus.rs`.
All current tooltip call sites use `hint`; text inputs and pickers receive the
shared styling through their wrappers.

`ui/icons.rs` defines [29 SVG icons](ICONS.vi.md). The [preview](../assets/design/icons.svg) predates Camera. Handles are initialized once, and Iced caches
their rasterization by size and color. This replaces the aliased canvas icon
paths without enabling full-window MSAA on the Android video canvas. [Rotate](../assets/design/rotate.svg)
shows a phone tilted 45° between two curved arrows, all inside the 20 pt viewport.
Normal, hovered and pressed icons share the same geometry.

Running device cards have ten actions. Group Back, Home and Recents, then Rotate,
Clipboard and Install APK, followed by Screenshot, volume down, volume up and mute.
Below 288 pt per slot, Screenshot and the three volume controls move to a second row.
See [navigation layout](../../crates/desktop/src/app/workspace.rs) and
[button order](../../crates/desktop/src/app/ui/workspace.rs).

Stopped cards show only Start, plus an actionable
failure if present; omit the disabled navigation bar and ANDROID label.
Center the complete device/control group vertically within 16pt stage padding.
Fit reserves only visible chrome: 44pt navigation (82pt with two rows), a 3pt bezel per edge, 42pt split header and 36pt retry
action, with 8pt between elements. Do not retain empty footer/status space.
Always fit the device to its available stage and preserve aspect ratio. Omit the
zoom picker, percentage controls and Native 1:1. Host DPI determines physical
pixel boundaries; display changes do not alter guest resolution or density.
Icons share compact tooltips and shrink their horizontal padding in narrow split
views. APK remains accessible when the screen stream reconnects.
Single-device names live in the main header; split cards
use a centered header sharing the visible device frame width, not the full slot
width. This keeps the picker aligned above portrait devices on wide windows.
Use a compact 42pt header with a transparent device picker (up to 220pt),
and keyboard-focus indication. Keep lifecycle status out of the header;
the stopped-device placeholder already offers Start.
Versions remain available in the sidebar and device settings rather than repeating
in every heading. Do not add a redundant information icon. Never wrap a picker in a tooltip: its overlay
can obscure the open menu. The menu uses a muted selection tint and marks the current device
with a check. Keyboard selection and focus behavior remain unchanged.
API and configured-image details live
in device settings. Normal readiness has no extra workspace label; the keyboard
keyboard icon and screen border indicate the actual input target. Show startup
and reconnect progress once, centered in the device canvas with a small spinner.
Only call it reconnecting after that display session has received a frame.
Hide progress when frames arrive. Intermediate boot-probe failures keep the
spinner running while automatic retries continue; show the retry action only
when observation finishes with an error. Diagnostic details are available on
the retry button, never in a tooltip covering the device canvas.
Successful Start/Stop operations do not create toasts; failures still do.

There is no permanent Ready footer. History is a toolbar icon with an unread dot;
Stop uses a power symbol (not a square), is placed beside its device and confirms
that device's name and PID. Center the Stop heading and explanation above two
equal-width, 38pt-high actions with a 12pt gap. Cancel has initial focus. Use
the theme primary color for Stop and keep destructive colors for data loss. Keep
non-lifecycle busy work and stale-state warnings visible in a conditional strip.
For fewer than six devices, search is collapsed until the
search icon or Cmd+F is used; a nonempty query stays visible. Workspace focus mode
keeps device identity, Stop and a visible exit control, preserving draft settings
and prior sidebar preference. Cmd+F restores the sidebar and search field.

Notifications use a compact title row with a target only when needed. Persistent
errors retain Details; safe-summary Copy error is available inside the detail
dialog. Do not repeat a generic Success/Information heading or keyboard manual
on every card/dialog. Keep irreversible effects explicit in confirmations.

Device settings show editable configuration first. Data and Diagnostics are
disclosures, as is shortcut help in Hub settings. Inset each disclosure by 12pt
on both sides so the label and toggle clear the rounded hover surface. Clean settings do not show a
Saved label or disabled Save/Discard buttons. Edited settings show their actions
and one next-start note. Put technical version/FPS/resource explanations in
contextual help; important validation and conflict warnings remain visible.

Inspectors share `ui/panels.rs`: a fixed 18pt heading with a right-aligned 36pt
close control, a separator, and an independently scrolling body. Keep actions at
13pt and explanatory text at 12–13pt. SDK and Java use flat sections separated by a rule; common
save restrictions appear once, while technical prerequisites live in Details.
Path fields use 12pt monospace text, 10×12pt padding, and a wrapping full-path
tooltip. Inputs keep their existing edit, validation and save behavior. Settings,
storage, archived devices and history use the same inspector shell. Information
dialogs put Close in the heading; destructive confirmations retain explicit Cancel.

Localize retained Hub diagnostics when rendering (`Language::diagnostic`), not
when storing errors. Switching En/Vi must also update existing stream errors,
retry tooltips and dialogs. Only known messages and complete template wrappers
are translated: preserve device names, paths and external tool output. History
uses its own action translator so device names never pass through translation.

Scroll containers share `ui/scroll.rs`: a neutral 5pt rounded thumb inside a 10pt
pointer target. Hover/drag increases contrast without switching to the accent
color. Vertical lists reserve a stable 14pt content gutter so device menus and
form actions cannot sit under the rail. Rails have no painted background and
only appear on overflow; do not use Iced 0.13 `Scrollbar::spacing`, which forces
empty rails. Workspace scrollbars share the style. Keep stage padding and guest
pointer coordinates consistent as the device fits its slot.

Workspace view-mode buttons use a single rounded frame and two side-by-side frames.
Both share the 20pt SVG viewport and 1.6pt stroke. Mode names live in localized
tooltips; the selected mode retains its accent background with contrasting icon.

### Compact creation and settings

Keep device type and Android version on the same row. Show readiness only when
creation is allowed. Keep download sizes, insufficient storage and probe errors
visible. Preserve the form across SDK setup and probe again on return. Keep
Cancel and Create outside the scrolling form.

Use neutral selection fills for language and appearance. Device settings keep
the saved device name in the heading and pin unsaved actions below the scroll
area. Distinguish a selected folder from a verified and saved path in SDK setup.
