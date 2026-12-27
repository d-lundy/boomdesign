# The design of boomzip and boomrust

Both apps follow this page, so that they look and behave like one family. The values are in
[src/lib.rs](src/lib.rs), and both apps take them from there. A test compares them with this page.

What only one app has is on its own page: [boomzip](https://github.com/d-lundy/boomzip/blob/main/docs/design.md),
[boomrust](https://github.com/d-lundy/boomrust/blob/main/docs/design.md).

## The idea

1. **The user's files are the subject.** Surfaces are gray. Color means something, or it isn't there.
2. **One main button.** Blue filled, once per window or sheet. It says what will happen: "Extract
   All", never "OK".
3. **Few values.** Four text sizes, four corners, one spacing scale. If a size isn't below, use the
   nearest one. Don't add one.
4. **Quiet until needed.** Rare options are in a menu or behind "More options".
5. **It feels like the system.** System font, light and dark, reduced motion, usual shortcuts.

## Colors

Use the role, never a hex value in a view.

| Role | Light | Dark | For |
| --- | --- | --- | --- |
| `window` | `f6f6f8` | `1f1f23` | bars, sidebars, the area behind a picture that is edited |
| `list` | `ffffff` | `18181b` | content, and inside text fields |
| `raised` | `ffffff` | `2a2a30` | cards, menus, sheets, floating panels |
| `text` | `18181b` | `f4f4f6` | text and icons |
| `quiet` | `5a5a64` | `b8b8c2` | labels, notes, columns, shortcuts |
| `hint` | `5a5a64` | `b8b8c2` | what an empty field says about itself |
| `disabled` | `18181b` at 40% | `f4f4f6` at 40% | text and icons of what can't be used now |
| `control` | `18181b` at 7% | white at 10% | gray buttons, tracks |
| `hover` | `18181b` at 12% | white at 14% | gray buttons under the pointer, the chosen menu item |
| `line` | `18181b` at 12% | white at 13% | between areas, around cards |
| `edge` | `8a8a96` | `777784` | around text fields and empty check marks |
| `outline` | none | none | 1 px around what `control` fills: gray buttons, the track of choices |
| `chosen` | `ffffff` | `63636f` | the choice that is on, in a row of choices |
| `on_chosen` | `18181b` | `f4f4f6` | text on `chosen` |
| `accent` | `2563eb` | `2f6feb` | the main button, check marks and switches that are on |
| `on_accent` | `ffffff` | `ffffff` | on `accent` and `danger` |
| `knob` | `ffffff` | `ffffff` | the knob of a switch |
| `focus` | `2563eb` | `7db0ff` | the ring around what the keyboard would press |
| `selected` | `dce8fe` | `233a66` | selected rows, and a place where files can be dropped |
| `on_selected` | `18181b` | `f4f4f6` | text and icons on `selected`. Notes there stay `quiet` |
| `error` | `b3261e` | `ff8a80` | text and icons that say what went wrong |
| `danger` | `c62828` | `c93a34` | the main button when it takes something away |
| `good` | `15803d` | `4ade80` | the icon of something that worked |

- `control`, `hover` and `line` are see-through, so they are equally visible on every surface.
- Behind a sheet: black at 40%.
- Something that can't be used now: the whole of it at 40% opacity, which is what `disabled` is for its text.
- The brand gradient goes from `5b9bff` to `2360e0`. Only for the app icons, the mark in a title bar,
  the large tile on a start screen and progress. What lies on it is white.

### Contrast themes of Windows

Some people need the colors they chose in Windows. With a contrast theme, only its own colors are used:

| From the theme | Roles |
| --- | --- |
| ground | `window`, `list`, `raised`, `knob` |
| text | `text`, `quiet`, `line`, `edge`, `outline`, `error`, `good` |
| text at 10% | `control` |
| text at 20% | `hover` |
| marked | `accent`, `focus`, `selected`, `chosen`, `danger` |
| on marked | `on_accent`, `on_selected`, `on_chosen` |
| gray | `hint`, `disabled` |

- On `selected`, everything is `on_selected`, also notes and icons.
- Where someone is has to stand out: the menu item under the pointer or the keyboard, the page that is
  open in Settings, and an icon button or tool that is on, are `selected`.
- Something that can't be used now has everything in `disabled`, also its `outline`, and no opacity. A main
  button loses its fill then, and looks like a gray one that can't be used.
- The ring around what is filled with `accent`, `danger` or `selected` has two lines: 2 px of `text` in its
  usual place, and right inside of that 2 px of `on_selected` over the fill. Nothing moves.
- Icons in `focus` are `on_selected` on something that is `selected`. Otherwise they disappear.
- The brand gradient is `accent`. Kinds of files have no color of their own.
- A place where files can be dropped is `selected` at 25%, so that what is on it can still be read.
- A window follows at once when the theme changes.

## Text

The system font. Fixed width (Menlo, Consolas, DejaVu Sans Mono) only for the contents of files.

| Name | Size | Weight | For |
| --- | --- | --- | --- |
| `SMALL` | 12 | regular | notes, labels above fields, column heads, places, tooltips |
| `BODY` | 13 | regular; medium on buttons and for the choice that is on; semibold for where you are | everything else |
| `TITLE` | 16 | semibold | the title of a sheet or page |
| `HERO` | 20 | semibold | one line on a start or first-run screen |

Quiet text is `quiet` or `SMALL`, often both. Nothing is smaller than 12.

## Sizes

| What | Values |
| --- | --- |
| Space | 1, 2, 4, 6, 8, 12, 16, 20, 24. 1 is for borders and right beside them, and 6 for evening out a 2 px ring. |
| Corners | `MARK_CORNER` 4 check marks · `INNER_CORNER` 6 what lies in a control, tiles, text buttons, tooltips · `CORNER` 8 buttons, fields, rows, menu items · `CARD_CORNER` 12 cards, menus, sheets, panels |
| Heights | `CONTROL` 32 buttons, fields, choices · `SMALL_CONTROL` 24 text buttons · `BAR` 52 the bar at the top · menu item 28 · row 34 · column heads 28 |
| Icons | `TINY_ICON` 12 in small text and check marks · `ICON` 16 in controls and tiles · `STATUS_ICON` 20 before a message and in a list of tools · `EMPTY_ICON` 32 in an empty place |
| Shadows | `sm` the choice that is on, tooltips · `lg` menus and floating panels · `xl` sheets |

**Everything lines up 16 px from the edge of the window**: titles, column heads, the tiles in rows,
the text at the bottom, the icons in the bar. A highlight reaches 8 px further out.

An inner corner is the outer one minus the space between: a menu has 12, its space is 4, its items
have 8.

## Controls

Every one has a role and a name for screen readers, can be reached with Tab and pressed with Return
or Space, and shows its focus with a **2 px ring in `focus`** (`text` on the main button). The ring's
place is always there, as a transparent border, so nothing moves. An `outline` lies in the outer half of
that place, and the ring covers it.

| Control | Looks like |
| --- | --- |
| Button | 32 high, 12 + 2 at the sides, corner 8, medium. Gray `control` with an `outline`, `hover` under the pointer. The main one is `accent` with `on_accent`, 85% under the pointer. |
| Icon button | 32 × 32, icon 16, no fill, `hover` under the pointer. Always with a tooltip. |
| Text button | 24 high, `quiet`, `control` and `text` under the pointer. For what few people need. |
| Text field | 32 high, `list` inside, 1 px `edge`, with focus 2 px `focus`. An icon at its start is 16 and `quiet`. What it says while it is empty is `hint`, so that it doesn't look like something typed. |
| Choices (2 to 5) | One 32 high track in `control` with an `outline` and 3 px space. The one that is on: `chosen` with `on_chosen`, shadow `sm`, medium. The others: `quiet`. Tab goes to the group, arrows go through it. |
| Check mark | 16 × 16, corner 4, `edge`. On: `accent` with a 12 px check. For options in a sheet. |
| Switch | 36 × 20, round, knob 16. On: `accent`; off: `edge`; the knob is `knob`. For settings that take effect at once. |
| Tooltip | `raised`, `line`, corner 6, shadow `sm`, `SMALL`, 8 and 4 px space. Says what the button does, with its shortcut in `quiet` if it has one. None while the button's own menu is open. |

## Parts of a window

| Part | Looks like |
| --- | --- |
| Bar | 52 high, `window`. It is also the title bar, so empty places move the window. On macOS, 86 px are free for the round buttons. Where you are is semibold; the way there is `quiet`. |
| Row of tools | 40 high, `window`, right below the bar: icon buttons with their names in `BODY`, 6 px between icon and name, 4 px between buttons. What makes something new comes first, then a line, then what fits what is selected. It is never empty. Without room for the names, the icons stay and their tooltips say them. Everything in it is also in a menu. |
| Window buttons | At the end of the bar, over everything, also over a sheet. Windows: 46 wide and as high as the bar, the system's own signs, `hover`, and `danger` for closing. Linux: 24 px circles in `control`, 36 apart, in the order the desktop says. In a window that isn't in front they are `quiet`. |
| Edge of a Linux window | Corner 12, a `line`, shadow `lg`. The 12 px around it resize the window. None where the window touches the edge of the screen. |
| Row | 34 high: 1 px space, 32 of highlight, corner 8. Tile 24 with a 16 icon, 8 px, name, then columns in `SMALL` and `quiet`. Numbers and dates are aligned right. |
| Dragging in the list | Where it can be dropped is filled with `selected`. What was cut stays in its place at 50% until it is pasted. |
| Sheet | 460 wide, corner 12, 20 px inside, 16 px between title, content and buttons. Labels stand above fields with 4 px. Rows are 16 px apart. |
| Menu | 280 wide, 4 px inside, items 28 with the shortcut at the right in `quiet`. A line between groups. "…" when more is asked. |
| Message | A card at the bottom: status icon 20, what happened, one button, close. It doesn't cover anything and stays until it is closed. |
| Progress | 6 px, round, brand gradient on `control`. How far and how long at the right, in `SMALL` and `quiet`. |
| Empty place | Icon 32 at 60%, a sentence in `quiet`, and a button if something can be done. |
| Floating panel | `raised`, `line`, corner 12, 4 px inside, 2 px between buttons, shadow `lg`. |
| Settings | Pages at the left on `window`, content on `list`. Groups are cards with a `line`; each row is at least 48 high and has its name, a `SMALL` note, and the control at the right. The version and updates are together in one place. |
| List of tools | One card. Each row has the icon of the tool, `STATUS_ICON`, in `focus` when it is on and `quiet` when it is off; then 12 px, its name, a `SMALL` note, and a switch. |
| Keys | Caps in `raised` with a `line`, corner 6, medium. |

A tool that is on, in a floating panel, is filled with `control` and its icon is `accent` (`focus` in
dark).

### Sheets

- The title is the question or the task, and names the thing: "Delete “a.txt” from this archive?"
  Long names lose their middle, so that the question can always be read.
- Buttons are at the right: Cancel, then the main one. A different way out is at the far left.
- Return does what was asked for. The exception is a question that Return itself opened about
  something risky: there, Cancel is the main button.
- What can't be undone says so, and its button is `danger`.

## Motion

Things move to show where they come from, once, and never while nothing happens. All use
`ease_out_quint`, and none run if the system asks for less motion.

| Name | Time | For |
| --- | --- | --- |
| `FADE` | 200 ms | the cover behind a sheet, a preview |
| `RISE` | 240 ms | sheets from 16 px, messages from 14 px, menus from −6 px |
| `SLIDE` | 260 ms | going into a folder and back |
| `GROW` | 600 ms | a bar that shows shares |

Hover and focus change at once.

## Words

- Short, whole sentences. Say what happened and what to do, not what the program did inside.
- Buttons and menu items are in title case and start with a verb. Everything else is in sentence case.
- "can’t", not "unable to". No "please", "sorry", "oops" or "!".
- “Curly quotes” around names, and a real "…".

## Can everyone use it?

- Text has a contrast of at least 4.5, and rings, field edges and status icons at least 3, on every
  surface and in both looks and in the contrast themes of Windows 11. `everything_can_be_seen` in [tests/contrast.rs](tests/contrast.rs) checks it.
- Color never says something alone. There is always a word or an icon too.
- Everything works with the keyboard. Tab stays inside a sheet or menu, and Escape closes it. What can be
  dragged can also be cut and pasted, or has a button.
- Every text that is shown is in the tree for screen readers. On Windows and Linux, the name of a plain
  text is its value, not its label.
- A list or a row of choices keeps the focus, and the item in it that is on is the active descendant.
- Messages and errors are live: they are read when they appear, errors at once.
- Everything works in the smallest window. Columns go first, then labels; the main button never.

## Icons

[Lucide](https://lucide.dev), unchanged, 24 × 24 with a 2 px line, in one color. Each app has its own
app icon and may show it large on its start screen.

## What may differ

The app icon, what the windows contain, and colors that belong to the content: in boomzip,
those for kinds of files; in boomrust, those people draw with, and marks that have to be visible on any
picture. Everything else is the same.

## Before a change is done

1. Look at it in light and dark, in a dark and a light contrast theme, and in the smallest window.
2. Go through it with only the keyboard. Is the ring always visible?
3. No hex values, and no sizes that aren't above. `sizes_come_from_the_scheme` in each app tests most of it.
4. Is there still only one main button?
