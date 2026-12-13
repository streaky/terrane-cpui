# Terrane CPUI

![Native windows, drawn on the CPU. The Daily goal counter shows Sam at six out of ten, with Two at a time checked and the pointer over Add.](docs/assets/daily-goal.svg)

`streaky/cpui` is a library for building native Linux desktop apps in [Terrane](https://github.com/streaky/terrane). You write the interface and application logic in Terrane. [CPUI](https://github.com/DEEIX-AI/cpui) draws the window on the CPU, without a browser or GPU.

The library focuses on single-window tools like settings panels, data entry forms and progress trackers. Your app owns the data the controls display. When someone edits a name or checks a box, the rest of the interface can respond immediately.

For example, a profile form can ask for an email address only when someone opts into updates. If they change their mind, the field disappears and a missing address no longer stops them from saving. You can test both versions of the form without opening a window.

## Try the daily goal counter

Run the [example](examples/counter/src/main.trn) from the package root:

```sh
terrane run examples/counter
```

Enter your name, check **Two at a time**, then press **Add** three times to match the illustration above. **Reset** clears the count but keeps your name and step size.

## Explore the widget gallery

The [gallery](examples/gallery/src/main.trn) groups the controls by what they do. Try editing a date range, rearranging a list, opening a dialog or switching a city skyline from day to night. Switch pages to compare controls without losing your edits.

```sh
terrane run examples/gallery
```

## Waking an idle window

Call `window-waker;` inside a draw callback and retain the returned function, not the frame. A worker can call it after publishing a change to shared state. This schedules a redraw on the UI thread without polling; keep all widget calls inside the draw callback.

## Manual sources (Terrane YAML)

[Getting started](docs/src/records/guides/introduction.yaml) · [Your first window](docs/src/records/tutorials/first-window.yaml) · [Forms](docs/src/records/guides/forms.yaml) · [Testing without a display](docs/src/records/guides/testing.yaml) · [Manual index](docs/src/manual.yaml)
