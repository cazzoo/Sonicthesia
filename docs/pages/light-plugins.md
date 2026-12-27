# Light plug-ins

A light plug-in tells Sonicthesia how your light-up keyboard is lit: which messages to send when a
key lights up and when it goes dark. You make one with blocks or with a few lines of code, then use it
while you play.

The LUMI needs no plug-in: Sonicthesia lights it by itself.

A plug-in is never switched on by itself. You pick it for a keyboard.

### Where to find them

Open **Settings > Devices > Light plug-ins**. There you can:

- choose the plug-in of each connected keyboard;
- make a **New** plug-in, or **Open a file** someone sent you;
- **Get more** from the community.

In the editor, **Use on my keyboard** picks the plug-in for your keyboard. Your work is saved by itself
as long as the plug-in has no mistake.

While you play, a plug-in lights the notes that sound and the keys the game waits for, at full
brightness.

### Blocks

A plug-in sends one message to the keyboard for each key. A message is a row of boxes, and each box is
one number. Tap a box to change what goes in it:

| Box               | What is sent                                            |
| ----------------- | ------------------------------------------------------- |
| **Number**        | Always the same number                                  |
| **Key**           | The number of the key (middle C is 60)                  |
| **Colour number** | The number your keyboard uses for the closest colour    |
| **Red**           | How much red is in the colour, from 0 to 127            |
| **Green**         | How much green is in the colour, from 0 to 127          |
| **Blue**          | How much blue is in the colour, from 0 to 127           |

A new plug-in starts from one of three examples: **Several colours**, **One colour** or **Any colour**.
Your keyboard's manual says which message it expects.

Under **When the key goes dark** you choose between the same boxes with no colour, or a message of its
own.

**Play a test** plays a few notes on screen, and on your keyboard when it uses the plug-in.

Press a key on your keyboard, or click the one on screen: the blocks show the numbers sent for that
key, and your keyboard lights it even before you choose **Use on my keyboard**.

### Find the colours

Many keyboards pick a colour from a number, and the manual does not always say which. **Find the
colours** tries the numbers one by one: it lights three keys, and you say which colour you see, or
**No light**. **Go back** undoes the last answer. Press **Use these colours** when you have enough.

If your message has no **Colour number** box, using the colours replaces your boxes with three boxes
that have one. Sonicthesia asks you first.

Without a keyboard connected, you can fill the colours in from the manual.

### Code

Switch from **Blocks** to **Code** at any time to see the same plug-in as code. Once you edit the code,
going back to the blocks drops your changes, after you confirm.

A plug-in needs two functions:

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
