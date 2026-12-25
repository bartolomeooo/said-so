# Window

The window is one page without any framework, built into the program.

| File | Contents |
|------|----------|
| `body.html` | The page |
| `style.css` | Layout and colors |
| `stage.js` | Everything drawn: the wave, the lines around the button, the text arriving |
| `app.js` | Buttons, messages from the app, sounds |

`src/page.rs` puts them together and lists all messages. The page asks with
`ask("record")`, and the app answers by calling `tell({ tell: "recording", ... })`. The
page never decides the state itself.

## How it should feel

- Calm. No cards, no labels in capital letters, no decoration without a reason.
- The wave is the real voice. A bar keeps its height once it is drawn, and all bars have
  one color.
- The glow is only under the button, and only while someone speaks.
- The lines around the button are quiet. They move a little with the voice.
- The text appears once, when it is whole. There is no live preview.

When recording stops, the bars fold into small waves where lines of text will be. When the
text is ready, they move to the places of the real words, and a front running out from the
button turns them into words.

## Motion

The window follows the system's setting for less motion. The menu has **Animations** to
choose it for this app only.

`wake()` starts drawing, and `draw()` stops on its own when nothing moves. Anything new
that moves must keep this rule, or the app uses the processor while idle.
