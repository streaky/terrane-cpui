# Terrane CPUI

`streaky/cpui` builds native desktop windows with [CPUI 0.3](https://github.com/DEEIX-AI/cpui).
Write a synchronous Terrane function that draws the current state. A button returns
whether it was clicked; editors update your variables by mutable reference. There
is no event-name registry, retained widget tree or Rust code in the application.

From this package, run `terrane run examples/counter` on a Linux desktop, or
`terrane test .` without a display. Both need installed system fonts.

## A first window

Add `[terrane-dependencies.streaky.cpui]` with `path = "../cpui"` to a
sibling application's `package.toml`. Adjust the relative path as needed.

```terrane
namespace app

from /streaky/cpui import window, run, heading, button, close-window

function welcome;
    heading; 'Hello, Terrane'
    if button; 'Done', primary = true
        close-window;

function main;
    run; (instance window; 'Welcome', 360, 180), welcome
```

Call `run` once on the main thread. It blocks until the window closes.
`window` defaults to 640 × 480 logical pixels and is resizable. Invalid sizes
and errors returned by the event loop throw `ui-error`.

## Drawing and state

Only call widgets inside a `run` or `preview` draw callback, on that thread.
CPUI can call the function repeatedly: put persistent state outside it, and
perform actions only in response to input. The [counter](examples/counter/src/main.trn)
captures one `shared ref` model and composes its methods in a padded column.

- `column` and `row` call their children immediately. Both accept `gap` and
  `padding` in logical pixels. Use `keyed` with a stable item identity around
  a child that may change position. `spacer` and `separator` divide a layout.
- `heading`, `text`, `badge` and `progress` display values. Progress uses a
  fraction from zero to one. `button` accepts `primary` and `enabled`.
- `checkbox` and `toggle` edit booleans. `slider` edits a `float64`, defaulting
  to the range 0–1. `text-input` and `text-area` edit strings. Each returns
  whether it changed the value, not the value itself.

For validation, create a fresh `form` on every draw. Pass `field` a caption,
a writable string and a validator returning `none` or a message. `check` adds
cross-field errors. `submit` draws a primary button enabled only if all checks
so far passed. Keep the data, not the form, between frames.

```terrane
function require-name string|none; value ref string
    if value == ''
        return 'Enter a name'
    return none

class profile
    name string = ''
    saved string = ''

    mutable function draw;
        fields = instance form;
        fields.field; 'Name', this.name, require-name
        if fields.submit; 'Save'
            this.saved = this.name
```

## Offscreen rendering

`preview; width, height, draw` runs the same controls in a light-themed
offscreen frame at scale 1. It returns tightly packed RGBA bytes in row
order, not a PNG. Each side must be 1–8192 pixels and the total at most
16,777,216 pixels. Rendering errors throw `ui-error`. This runs real draw
code, including any side effects, but does not simulate input.

The [host adapter](rust/host.rs) owns the Rust `App` implementation and
scopes the borrowed UI to each synchronous callback. Calling a control
outside that scope is a programming error. The package covers single-window
forms and controls, not the entire upstream widget catalog.
