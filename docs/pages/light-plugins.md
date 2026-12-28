# Light plug-ins

A light plug-in tells Sonicthesia how your light-up keyboard is lit and what it lights. A guided set-up
finds out how to talk to your keyboard, and a list of "If ... then ..." rules says which keys light up.

The LUMI needs no plug-in: Sonicthesia lights it by itself.

### Where to find them

Open **Settings > Devices > Light plug-ins**. There you can:

- choose the plug-in of each connected keyboard;
- make a **New** plug-in, or **Open a file** someone sent you;
- **Get more** from the community.

In the editor, **Use on my keyboard** picks the plug-in for your keyboard. Your work is saved by itself
as long as the plug-in has no mistake.

### Set up the lights

**New** opens the set-up, and **Set up the lights** in the editor runs it again:

1. Press a key on your keyboard.
2. Say whether that key is lit. Sonicthesia tries six usual ways, one after the other.
3. Say which colour you see, as often as you like, then **That is enough**. **No light** skips a colour,
   and **The colour never changes** is for keyboards with one colour.

When it is finished, the plug-in is saved and lights that keyboard. If you leave before the end, a new
plug-in is not saved and an existing one stays as it was. **Skip** goes straight to the rules without
trying anything on your keyboard. Running the set-up again keeps your rules; if you wrote the code by
hand, Sonicthesia asks before replacing it.

If none of the six ways lights the key, look for a plug-in in the community or write the code with your
keyboard's manual.

### Rules

Each rule reads **If** something happens, with a hand, **then** the keyboard does something, in a
colour. Tap a word to change it.

| Word     | Choices                                                                              |
| -------- | ------------------------------------------------------------------------------------ |
| **If**   | a note is waiting for me, I play the right note, I play a wrong note, I press any key |
| Hand     | any hand, right hand, left hand                                                      |
| **then** | light that key, light it in every octave, light every key, keep it dark              |
| Colour   | in its hand colour, or one fixed colour                                              |

If two rules fit the same key, the one higher up wins. The arrow moves a rule up. A plug-in holds at
most 8 rules; with none, the keyboard stays dark. A colour your keyboard does not have is shown as the
closest one it has.

### Try it

Under the rules, a small song (Ode to Joy) waits for one note at a time. Play on your keyboard, on the
computer keyboard or on the screen: the keys light on screen and on your keyboard, and the rule at
work has an amber border.

### Code

The **Code** tab shows the code that sends the lights to your keyboard; the rules still decide which
keys light up. A plug-in needs two functions:

```rust
// A key lights up
fn light(key, colour) {
  let known = ["#FF3B30", "#FFA020", "#30D158", "#4080FF"];
  let number = nearest(colour, known) + 1;
  send([144, key, number]);
}

// A key goes dark
fn dark(key) {
  send([144, key, 0]);
}
```

Two more are optional: `fn start()` runs before a song and `fn stop()` after it, for keyboards that
have to be put in a special mode.

| Word                                    | What it does                                                              |
| --------------------------------------- | ------------------------------------------------------------------------- |
| `send([...])`                           | Sends one message to the keyboard                                         |
| `nearest(colour, list)`                 | The position, from 0, of the closest colour in a list of `"#RRGGBB"` texts |
| `colour.red`, `.green`, `.blue`         | Each from 0 to 255. Divide by 2 to send it                                |

Only the functions run: lines outside them are ignored, so keep your lists inside a function.

Press **Escape** to leave the code.

### Limits

- A message starts with a number from 128 to 240. After it, each number is from 0 to 127.
- A message that starts with 240 ends with 247 and holds at most 256 numbers.
- At most 16 messages each time a function runs.
- A function that runs too long, such as an endless loop, is stopped.
- A list holds at most 256 things, and a function at most 64 variables.
- A short function like `|n| n * 2` cannot use the variables around it, and `curry` is not available.
- A plug-in cannot open your files, go online, or read your profile, songs or scores.
- A plug-in file is at most 64 KiB.

If a plug-in goes wrong while you play, it stops and Sonicthesia tells you why.

### Sharing

**Share** offers two ways:

- **As a file**: save a `.lightplugin` file and send it yourself. The other player uses **Open a file**.
  This works without the community.
- **To the community**: every player can find it and add it. You must confirm that you made it, or
  that you may share it. You can say which keyboards it is for: players whose keyboard name contains
  these words see it first.

In **Community > Light plug-ins**, **Add** shows the code before you add a plug-in. A new version offers
**Update**, and **Report** tells the people who run the server about a plug-in that should not be
there. A plug-in from the community cannot be changed: open it in the editor and use
**Make my own copy**.

Some messages can change a keyboard's own settings. Add plug-ins from people you trust.
