# Accessibility

RepoMemo aims to be usable by keyboard, with visible focus, readable contrast in the light and dark themes and respect for
reduced-motion settings. It does not claim to conform to a standard, and no independent audit has been made.

## What is checked

`npm run a11y:check` reads the web client's source and styles: text contrast of 4.5:1 and a focus ring of 3:1 on the theme colours,
accessible names on controls, keyboard support for clickable elements and toolbars, one shared dialog, and buttons of at least 24 px.
It reads files only, so it cannot tell how a screen behaves.

## Where it is used

The web client in a current browser, and the desktop app. It is designed for desktop displays first; narrower screens are supported
with less room for dense views.

## Known limits

- No screen-reader testing of the whole product is recorded.
- Imported documents and their previews are only as accessible as the files themselves.

## Report a barrier

Open an issue with the *Accessibility barrier* template: the screen, what you were doing, and your browser, system and assistive
technology. There is no promised response time.
