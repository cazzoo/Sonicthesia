# Second bundled course: "Songs with both hands"

**Goal:** a course that follows "Piano from zero". That course ends with mostly right-hand tunes; this one teaches the left hand to accompany, then minor keys, new scales, broken chords, faster fingers, leaps and off-beats, and ends with a five-piece recital. It is for older children and adults; the children's mode is a separate piece of work.

**Global constraints**

- Data and tests only: `assets/courses/songs_with_both_hands.ron` and `course-model/tests/songs_with_both_hands.rs`. No existing Rust file changes, so nothing overlaps with the local profiles branch.
- The file name sorts after `piano_from_zero.ron`, so the beginner course stays first for new players.
- Lesson ids are unique across all bundled courses (prefix `bh_`).
- Every tune is by a composer who died before 1950, or is traditional. The accompaniments are written for this course.
- Everything fits a 61-key keyboard (C2 to C7), and no hand has to hold more than an octave.
- Technique tags are true of the notes. This course is the first to train `leap`, `big_leap`, `fast_run` and `syncopation`, so the coach can now suggest lessons for them.

**Rulings**

- No mockup: the course uses the existing Learn and course pages as they are.
- `syncopation` means what the coach measures: a note that starts off the eighth-note grid.
- Pieces in 3/8 or 2/4 may be written with longer note values so that a bar is a whole number of quarter notes.
- Titles stay under about 27 characters and the description under about 120, so the lesson panel and the course card do not cut them.

## Lesson content

Format of each entry: `id | title | hands | bpm | beats per bar | tags`, then the instruction, then the source. `R:` and `L:` lines are `Melody` strings; `|` marks bar lines for the reader and is left out of the course file. `beats_per_bar` is written in the file only when it is not 4. `R`, `L` and `Both` are the `Hands` values Right, Left and Both. Tag short forms: rh = right_hand, lh = left_hand, ht = hands_together, bk = black_keys, rep = repeated_notes, others are spelled out.

Course id `songs_with_both_hands`, title "Songs with both hands", description "Give the left hand a real part: waltzes, broken chords, minor keys and off-beats, up to Canon in D and Fur Elise."

### Unit bh_u1 "A busier left hand"

bh_u1_l1 | Open fifths | L | 76 | 4 | lh
"Left hand, fingers 5 and 1. Press two notes together and hold them."
L: C3+G3/2 C3+G3/2 | F2+C3/2 F2+C3/2 | G2+D3/2 G2+D3/2 | C3+G3/1 | C3+G3/2 F2+C3/2 | C3+G3/2 G2+D3/2 | C3+G3/1

bh_u1_l2 | Rocking bass | L | 80 | 4 | lh
"Left hand, rock between finger 5 and finger 1. Keep your wrist loose."
L: C3/4 G3/4 C3/4 G3/4 | F2/4 C3/4 F2/4 C3/4 | G2/4 D3/4 G2/4 D3/4 | C3/4 G3/4 C3/4 G3/4 | F2/4 C3/4 F2/4 C3/4 | G2/4 D3/4 G2/4 D3/4 | C3/4 G2/4 C3/2

bh_u1_l3 | When the Saints | Both | 96 | 4 | ht rh lh
"Right thumb on middle C. The left hand holds two notes under the tune."
R: r/4 C4/4 E4/4 F4/4 | G4/1 | r/4 C4/4 E4/4 F4/4 | G4/1 | r/4 C4/4 E4/4 F4/4 | G4/2 E4/2 | C4/2 E4/2 | D4/1 | r/4 E4/4 E4/4 D4/4 | C4/2. C4/4 | E4/2 G4/4 G4/4 | F4/1 | r/2 E4/4 F4/4 | G4/2 E4/2 | C4/2 D4/2 | C4/1
L: r/1 | C3+G3/1 | C3+G3/1 | C3+G3/1 | C3+G3/1 | C3+G3/1 | C3+G3/1 | G2+D3/1 | G2+D3/1 | C3+G3/1 | C3+G3/1 | F2+C3/1 | F2+C3/1 | C3+G3/1 | C3+G3/2 G2+D3/2 | C3+G3/1

bh_u1_l4 | Walk the bass | L | 88 | 4 | lh
"Left hand, one note on every beat, like a double bass player."
L: C3/4 D3/4 E3/4 G3/4 | F3/4 E3/4 D3/4 C3/4 | G2/4 A2/4 B2/4 D3/4 | C3/4 G2/4 C3/2 | C3/4 D3/4 E3/4 G3/4 | F3/4 E3/4 D3/4 C3/4 | G2/4 A2/4 B2/4 D3/4 | C3/4 G2/4 C3/2

bh_u1_l5 | Jingle Bells | Both | 104 | 4 | ht rh lh rep
"The left hand rocks like sleigh bells while the right hand sings."
R: E4/4 E4/4 E4/2 | E4/4 E4/4 E4/2 | E4/4 G4/4 C4/4. D4/8 | E4/1 | F4/4 F4/4 F4/4. F4/8 | F4/4 E4/4 E4/4 E4/8 E4/8 | E4/4 D4/4 D4/4 E4/4 | D4/2 G4/2 | E4/4 E4/4 E4/2 | E4/4 E4/4 E4/2 | E4/4 G4/4 C4/4. D4/8 | E4/1 | F4/4 F4/4 F4/4. F4/8 | F4/4 E4/4 E4/4 E4/8 E4/8 | G4/4 G4/4 F4/4 D4/4 | C4/1
L: C3/4 G3/4 C3/4 G3/4 | C3/4 G3/4 C3/4 G3/4 | C3/4 G3/4 C3/4 G3/4 | C3/4 G3/4 C3/4 G3/4 | F2/4 C3/4 F2/4 C3/4 | C3/4 G3/4 C3/4 G3/4 | G2/4 D3/4 G2/4 D3/4 | G2/4 D3/4 G2/4 D3/4 | C3/4 G3/4 C3/4 G3/4 | C3/4 G3/4 C3/4 G3/4 | C3/4 G3/4 C3/4 G3/4 | C3/4 G3/4 C3/4 G3/4 | F2/4 C3/4 F2/4 C3/4 | C3/4 G3/4 C3/4 G3/4 | G2/4 D3/4 G2/4 D3/4 | C3/4 G2/4 C3/2

### Unit bh_u2 "Waltz time"

bh_u2_l1 | Long, short, long | R | 80 | 3 | rh rep
"Count 1 2 and 3. The dotted note lasts a beat and a half."
Rhythm(pitch: "G4", pattern: "4. 8 4 4. 8 4 2 4 2.", repeats: 2)

bh_u2_l2 | One, two, three | L | 88 | 3 | lh
"Left hand, one low note, then two light chords. This is the waltz bass."
L: C3/4 E3+G3/4 E3+G3/4 | C3/4 E3+G3/4 E3+G3/4 | C3/4 F3+A3/4 F3+A3/4 | C3/4 F3+A3/4 F3+A3/4 | B2/4 F3+G3/4 F3+G3/4 | B2/4 F3+G3/4 F3+G3/4 | C3/4 E3+G3/4 E3+G3/4 | C3/2.

bh_u2_l3 | Silent Night | Both | 88 | 3 | ht rh lh
"Three slow beats in every bar. Let the left hand notes ring."
R: G4/4. A4/8 G4/4 | E4/2. | G4/4. A4/8 G4/4 | E4/2. | D5/2 D5/4 | B4/2. | C5/2 C5/4 | G4/2. | A4/2 A4/4 | C5/4. B4/8 A4/4 | G4/4. A4/8 G4/4 | E4/2. | A4/2 A4/4 | C5/4. B4/8 A4/4 | G4/4. A4/8 G4/4 | E4/2. | D5/2 D5/4 | F5/4. D5/8 B4/4 | C5/2. | E5/2. | C5/4 G4/4 E4/4 | G4/4. F4/8 D4/4 | C4/2.
L: C3+G3/2. | C3+G3/2. | C3+G3/2. | C3+G3/2. | G2+D3/2. | G2+D3/2. | C3+G3/2. | C3+G3/2. | F2+C3/2. | F2+C3/2. | C3+G3/2. | C3+G3/2. | F2+C3/2. | F2+C3/2. | C3+G3/2. | C3+G3/2. | G2+D3/2. | G2+D3/2. | C3+G3/2. | C3+G3/2. | C3+G3/2. | G2+D3/2. | C3+G3/2.

bh_u2_l4 | Reach for the low notes | L | 88 | 3 | lh leap
"Left hand, jump down to the low note, then back up to the chord."
L: C3/4 E3+G3/4 E3+G3/4 | G2/4 E3+G3/4 E3+G3/4 | F2/4 C3+F3/4 C3+F3/4 | C3/4 F3+A3/4 F3+A3/4 | G2/4 D3+F3/4 D3+F3/4 | B2/4 F3+G3/4 F3+G3/4 | C3/4 E3+G3/4 E3+G3/4 | G2/4 E3+G3/4 E3+G3/4 | C3/2.

bh_u2_l5 | Brahms' Lullaby | Both | 84 | 3 | ht rh lh
"The tune starts just before the bar. Play the waltz bass very softly."
R: r/2 E4/8 E4/8 | G4/4. E4/8 E4/4 | G4/2 E4/8 G4/8 | C5/4 B4/4. A4/8 | A4/4 G4/4 D4/8 E4/8 | F4/4. D4/8 D4/8 E4/8 | F4/2 D4/8 F4/8 | B4/8 A4/8 G4/4 B4/4 | C5/2 C4/8 C4/8 | C5/2 A4/8 F4/8 | G4/2 E4/8 C4/8 | F4/4 G4/4 A4/4 | G4/2 C4/8 C4/8 | C5/2 A4/8 F4/8 | G4/2 E4/8 C4/8 | F4/4 E4/4 D4/4 | C4/2.
L: r/2. | C3/4 E3+G3/4 E3+G3/4 | C3/4 E3+G3/4 E3+G3/4 | C3/4 E3+G3/4 E3+G3/4 | C3/4 E3+G3/4 E3+G3/4 | B2/4 F3+G3/4 F3+G3/4 | B2/4 F3+G3/4 F3+G3/4 | B2/4 F3+G3/4 F3+G3/4 | C3/4 E3+G3/4 E3+G3/4 | C3/4 F3+A3/4 F3+A3/4 | C3/4 E3+G3/4 E3+G3/4 | B2/4 F3+G3/4 F3+G3/4 | C3/4 E3+G3/4 E3+G3/4 | C3/4 F3+A3/4 F3+A3/4 | C3/4 E3+G3/4 E3+G3/4 | B2/4 F3+G3/4 F3+G3/4 | C3/2.

### Unit bh_u3 "New keys: F and D"

bh_u3_l1 | F major scale | R | 84 | 4 | rh bk
"Right hand, start on F with your thumb. Tuck the thumb under after finger 4, on B flat."
Scale(tonic: "F4", octaves: 1, hands: Right, value: 4)

bh_u3_l2 | Left hand in F | L | 84 | 4 | lh bk
"Left hand, little finger on F. Finger 2 plays the black key, B flat."
FiveFinger(tonic: "F3", pattern: [1, 2, 3, 4, 5, 4, 3, 2, 1], hands: Left, value: 4, repeats: 2)

bh_u3_l3 | Auld Lang Syne | Both | 96 | 4 | ht rh lh bk
"In F major. The first note comes just before the bar."
R: r/2. C4/4 | F4/4. F4/8 F4/4 A4/4 | G4/4. F4/8 G4/4 A4/4 | F4/4. F4/8 A4/4 C5/4 | D5/2. D5/4 | C5/4. A4/8 A4/4 F4/4 | G4/4. F4/8 G4/4 A4/4 | F4/4. D4/8 D4/4 C4/4 | F4/2. D5/4 | C5/4. A4/8 A4/4 F4/4 | G4/4. F4/8 G4/4 D5/4 | C5/4. A4/8 A4/4 C5/4 | D5/2. D5/4 | C5/4. A4/8 A4/4 F4/4 | G4/4. F4/8 G4/4 A4/4 | F4/4. D4/8 D4/4 C4/4 | F4/1
L: r/1 | F2+C3/1 | C3+G3/1 | F2+C3/1 | Bb2+F3/1 | F2+C3/1 | C3+G3/1 | Bb2+F3/2 C3+G3/2 | F2+C3/1 | F2+C3/1 | C3+G3/1 | F2+C3/1 | Bb2+F3/1 | F2+C3/1 | C3+G3/1 | Bb2+F3/2 C3+G3/2 | F2+C3/1

bh_u3_l4 | D major scale | R | 88 | 4 | rh bk
"Right hand, start on D. Two black keys: F sharp and C sharp."
Scale(tonic: "D4", octaves: 1, hands: Right, value: 4)

bh_u3_l5 | Ode to Joy in D | Both | 104 | 4 | ht rh lh bk
"Beethoven's own key. Start with finger 3 on F sharp, and enjoy the middle part."
R: F#4/4 F#4/4 G4/4 A4/4 | A4/4 G4/4 F#4/4 E4/4 | D4/4 D4/4 E4/4 F#4/4 | F#4/4. E4/8 E4/2 | F#4/4 F#4/4 G4/4 A4/4 | A4/4 G4/4 F#4/4 E4/4 | D4/4 D4/4 E4/4 F#4/4 | E4/4. D4/8 D4/2 | E4/4 E4/4 F#4/4 D4/4 | E4/4 F#4/8 G4/8 F#4/4 D4/4 | E4/4 F#4/8 G4/8 F#4/4 E4/4 | D4/4 E4/4 A3/2 | F#4/4 F#4/4 G4/4 A4/4 | A4/4 G4/4 F#4/4 E4/4 | D4/4 D4/4 E4/4 F#4/4 | E4/4. D4/8 D4/2
L: D3/2 A2/2 | D3/2 A2/2 | D3/2 A2/2 | A2/1 | D3/2 A2/2 | D3/2 A2/2 | D3/2 A2/2 | A2/2 D3/2 | A2/1 | A2/2 D3/2 | A2/1 | D3/2 A2/2 | D3/2 A2/2 | D3/2 A2/2 | D3/2 A2/2 | A2/2 D3/2

### Unit bh_u4 "Chord shapes"

bh_u4_l1 | Turn the chord around | R | 76 | 4 | chord rh
"The same three notes, C E G, in three different orders. Move the whole hand."
R: C4+E4+G4/2 E4+G4+C5/2 | G4+C5+E5/2 E4+G4+C5/2 | C4+E4+G4/1 | C4+E4+G4/2 E4+G4+C5/2 | G4+C5+E5/2 E4+G4+C5/2 | C4+E4+G4/1

bh_u4_l2 | Small moves | R | 80 | 4 | chord rh
"C, F and G again, but the hand hardly moves. The shared note keeps its finger."
R: C4+E4+G4/1 | C4+F4+A4/1 | C4+E4+G4/1 | B3+D4+G4/1 | C4+E4+G4/2 C4+F4+A4/2 | C4+E4+G4/2 B3+D4+G4/2 | C4+E4+G4/1

bh_u4_l3 | Broken chords | L | 88 | 4 | lh
"Left hand, play each chord one note at a time: low, high, middle, high."
L: C3/8 G3/8 E3/8 G3/8 C3/8 G3/8 E3/8 G3/8 | C3/8 A3/8 F3/8 A3/8 C3/8 A3/8 F3/8 A3/8 | B2/8 G3/8 D3/8 G3/8 B2/8 G3/8 D3/8 G3/8 | C3/8 G3/8 E3/8 G3/8 C3/8 G3/8 E3/8 G3/8 | C3/8 A3/8 F3/8 A3/8 C3/8 A3/8 F3/8 A3/8 | B2/8 G3/8 D3/8 G3/8 B2/8 G3/8 D3/8 G3/8 | C3/8 G3/8 E3/8 G3/8 C3/2

bh_u4_l4 | Amazing Grace | Both | 84 | 3 | ht rh lh bk
"In G major. The left hand moves by small steps under a slow tune."
R: r/2 D4/4 | G4/2 B4/8 G4/8 | B4/2 A4/4 | G4/2 E4/4 | D4/2 D4/4 | G4/2 B4/8 G4/8 | B4/2 A4/4 | D5/2. | r/2 B4/4 | D5/4. B4/8 D5/8 B4/8 | G4/2 D4/4 | E4/4. G4/8 G4/8 E4/8 | D4/2 D4/4 | G4/2 B4/8 G4/8 | B4/2 A4/4 | G4/2.
L: r/2. | G3+B3/2. | G3+B3/2. | G3+C4/2. | G3+B3/2. | G3+B3/2. | G3+B3/2 F#3+A3/4 | F#3+A3/2. | F#3+A3/2. | G3+B3/2. | G3+B3/2. | G3+C4/2. | G3+B3/2. | G3+B3/2. | G3+B3/2 F#3+C4/4 | G3+B3/2.

bh_u4_l5 | Sonata in C (opening) | Both | 104 | 4 | ht rh lh
"Mozart's most famous broken chords. Left hand soft, right hand singing."
R: C5/2 E5/4 G5/4 | B4/4. C5/16 D5/16 C5/4 r/4 | A5/2 G5/4 C6/4 | G5/4 F5/4 E5/4 r/4 | C5/2 E5/4 G5/4 | B4/4. C5/16 D5/16 C5/4 r/4 | A5/2 G5/4 C6/4 | G5/4 F5/4 E5/2
L: C4/8 G4/8 E4/8 G4/8 C4/8 G4/8 E4/8 G4/8 | D4/8 G4/8 F4/8 G4/8 C4/8 G4/8 E4/8 G4/8 | C4/8 A4/8 F4/8 A4/8 C4/8 G4/8 E4/8 G4/8 | B3/8 G4/8 D4/8 G4/8 C4/8 G4/8 E4/8 G4/8 | C4/8 G4/8 E4/8 G4/8 C4/8 G4/8 E4/8 G4/8 | D4/8 G4/8 F4/8 G4/8 C4/8 G4/8 E4/8 G4/8 | C4/8 A4/8 F4/8 A4/8 C4/8 G4/8 E4/8 G4/8 | B3/8 G4/8 D4/8 G4/8 C4/2

### Unit bh_u5 "Minor keys"

bh_u5_l1 | A darker colour | R | 80 | 4 | rh
"Right hand, thumb on A. Only white keys, but the mood changes: this is A minor."
R: A4/4 B4/4 C5/4 D5/4 | E5/4 D5/4 C5/4 B4/4 | A4/4 C5/4 E5/4 C5/4 | A4/1 | E5/4 D5/4 C5/4 B4/4 | A4/4 C5/4 B4/4 D5/4 | C5/4 E5/4 D5/4 B4/4 | A4/1

bh_u5_l2 | A minor scale | R | 84 | 4 | rh bk
"Right hand, A to A. The seventh note is raised to G sharp."
R: A4/4 B4/4 C5/4 D5/4 | E5/4 F5/4 G#5/4 A5/4 | G#5/4 F5/4 E5/4 D5/4 | C5/4 B4/4 A4/2

bh_u5_l3 | Minor chords | L | 80 | 4 | chord lh bk
"Left hand, A minor, D minor and E major. Finger 1 or 5 stays close to home."
L: A3+C4+E4/1 | A3+D4+F4/1 | A3+C4+E4/1 | G#3+B3+E4/1 | A3+C4+E4/2 A3+D4+F4/2 | A3+C4+E4/2 G#3+B3+E4/2 | A3+C4+E4/1

bh_u5_l4 | Mountain King | Both | 104 | 4 | ht rh lh bk
"Grieg's trolls tiptoe in. Start quietly and stay very even."
R: A4/8 B4/8 C5/8 D5/8 E5/8 C5/8 E5/4 | D#5/8 B4/8 D#5/4 D5/8 Bb4/8 D5/4 | A4/8 B4/8 C5/8 D5/8 E5/8 C5/8 E5/8 A5/8 | G5/8 E5/8 C5/8 E5/8 G5/2 | A4/8 B4/8 C5/8 D5/8 E5/8 C5/8 E5/4 | D#5/8 B4/8 D#5/4 D5/8 Bb4/8 D5/4 | A4/8 B4/8 C5/8 D5/8 E5/8 C5/8 E5/8 A5/8 | G5/8 E5/8 C5/8 E5/8 G5/2 | A4/1
L: A2/4 E3/4 A2/4 E3/4 | B2/4 F#3/4 Bb2/4 F3/4 | A2/4 E3/4 A2/4 E3/4 | C3/4 G3/4 C3/4 G3/4 | A2/4 E3/4 A2/4 E3/4 | B2/4 F#3/4 Bb2/4 F3/4 | A2/4 E3/4 A2/4 E3/4 | C3/4 G3/4 C3/4 G3/4 | A2/1

bh_u5_l5 | Greensleeves | Both | 112 | 3 | ht rh lh bk
"An old English tune in A minor. Let every bar lean on its first beat."
R: r/2 A4/4 | C5/2 D5/4 | E5/4. F5/8 E5/4 | D5/2 B4/4 | G4/4. A4/8 B4/4 | C5/2 A4/4 | A4/4. G#4/8 A4/4 | B4/2 G#4/4 | E4/2 A4/4 | C5/2 D5/4 | E5/4. F5/8 E5/4 | D5/2 B4/4 | G4/4. A4/8 B4/4 | C5/4. B4/8 A4/4 | G#4/4. F#4/8 G#4/4 | A4/2. | G5/2. | G5/4. F#5/8 E5/4 | D5/2 B4/4 | G4/4. A4/8 B4/4 | C5/2 A4/4 | A4/4. G#4/8 A4/4 | B4/2 G#4/4 | E4/2. | G5/2. | G5/4. F#5/8 E5/4 | D5/2 B4/4 | G4/4. A4/8 B4/4 | C5/4. B4/8 A4/4 | G#4/4. F#4/8 G#4/4 | A4/2.
L: r/2. | A2+E3/2. | A2+E3/2. | G2+D3/2. | G2+D3/2. | A2+E3/2. | A2+E3/2. | E2+B2/2. | E2+B2/2. | A2+E3/2. | A2+E3/2. | G2+D3/2. | G2+D3/2. | A2+E3/2. | E2+B2/2. | A2+E3/2. | C3+G3/2. | C3+G3/2. | G2+D3/2. | G2+D3/2. | A2+E3/2. | A2+E3/2. | E2+B2/2. | E2+B2/2. | C3+G3/2. | C3+G3/2. | G2+D3/2. | G2+D3/2. | A2+E3/2. | E2+B2/2. | A2+E3/2.

### Unit bh_u6 "Quick fingers"

bh_u6_l1 | Finger gym, right hand | R | 96 | 4 | rh
"Hanon's first exercise. Every finger works; make all the notes equal."
R: C4/8 E4/8 F4/8 G4/8 A4/8 G4/8 F4/8 E4/8 | D4/8 F4/8 G4/8 A4/8 B4/8 A4/8 G4/8 F4/8 | E4/8 G4/8 A4/8 B4/8 C5/8 B4/8 A4/8 G4/8 | F4/8 A4/8 B4/8 C5/8 D5/8 C5/8 B4/8 A4/8 | G4/8 B4/8 C5/8 D5/8 E5/8 D5/8 C5/8 B4/8 | C5/1

bh_u6_l2 | Finger gym, left hand | L | 92 | 4 | lh
"The same exercise for the left hand. Start with the little finger."
L: C3/8 E3/8 F3/8 G3/8 A3/8 G3/8 F3/8 E3/8 | D3/8 F3/8 G3/8 A3/8 B3/8 A3/8 G3/8 F3/8 | E3/8 G3/8 A3/8 B3/8 C4/8 B3/8 A3/8 G3/8 | F3/8 A3/8 B3/8 C4/8 D4/8 C4/8 B3/8 A3/8 | G3/8 B3/8 C4/8 D4/8 E4/8 D4/8 C4/8 B3/8 | C4/1

bh_u6_l3 | Two octaves, two hands | Both | 88 | 4 | ht rh lh
"Both hands play the C scale over two octaves. Listen for notes that split."
Scale(tonic: "C4", octaves: 2, hands: Both, value: 8)

bh_u6_l4 | Four notes to a beat | R | 92 | 4 | rh fast_run
"Say 1-e-and-a. Run along the keys, then land on the long note."
R: C4/16 D4/16 E4/16 F4/16 G4/4 G4/16 F4/16 E4/16 D4/16 C4/4 | D4/16 E4/16 F4/16 G4/16 A4/4 A4/16 G4/16 F4/16 E4/16 D4/4 | E4/16 F4/16 G4/16 A4/16 B4/4 B4/16 A4/16 G4/16 F4/16 E4/4 | D4/16 E4/16 F4/16 G4/16 A4/4 A4/16 G4/16 F4/16 E4/16 D4/4 | C4/16 D4/16 E4/16 F4/16 G4/4 G4/16 F4/16 E4/16 D4/16 C4/4 | C4/1

bh_u6_l5 | Can-can | Both | 92 | 4 | ht rh lh fast_run
"Offenbach's dance. Light fingers, and never rush the quick notes."
R: C4/4 D4/16 F4/16 E4/16 D4/16 G4/8 G4/8 G4/16 A4/16 E4/16 F4/16 | D4/8 D4/8 D4/16 F4/16 E4/16 D4/16 C4/16 C5/16 B4/16 A4/16 G4/16 F4/16 E4/16 D4/16 | C4/4 D4/16 F4/16 E4/16 D4/16 G4/8 G4/8 G4/16 A4/16 E4/16 F4/16 | D4/8 D4/8 D4/16 F4/16 E4/16 D4/16 C4/16 G4/16 D4/16 E4/16 C4/4 | C4/4 D4/16 F4/16 E4/16 D4/16 G4/8 G4/8 G4/16 A4/16 E4/16 F4/16 | D4/8 D4/8 D4/16 F4/16 E4/16 D4/16 C4/16 C5/16 B4/16 A4/16 G4/16 F4/16 E4/16 D4/16 | C4/4 D4/16 F4/16 E4/16 D4/16 G4/8 G4/8 G4/16 A4/16 E4/16 F4/16 | D4/8 D4/8 D4/16 F4/16 E4/16 D4/16 C4/16 G4/16 D4/16 E4/16 C4/4
L: C3/4 G2/4 C3/4 C3/4 | G2/4 G2/4 C3/4 G2/4 | C3/4 G2/4 C3/4 C3/4 | G2/4 G2/4 G2/4 C3/4 | C3/4 G2/4 C3/4 C3/4 | G2/4 G2/4 C3/4 G2/4 | C3/4 G2/4 C3/4 C3/4 | G2/4 G2/4 G2/4 C3/4

### Unit bh_u7 "Leaps and off-beats"

bh_u7_l1 | Stride jumps | L | 72 | 4 | lh leap big_leap
"Left hand, jump from a deep bass note to a chord. Look where you will land."
L: C2/4 E3+G3/4 G2/4 E3+G3/4 | F2/4 F3+A3/4 C3/4 F3+A3/4 | G2/4 D3+F3/4 B2/4 D3+F3/4 | C2/4 E3+G3/4 C3/2 | C2/4 E3+G3/4 G2/4 E3+G3/4 | F2/4 F3+A3/4 C3/4 F3+A3/4 | G2/4 D3+F3/4 B2/4 D3+F3/4 | C2/4 E3+G3/4 C2/2

bh_u7_l2 | Octave jumps | R | 80 | 4 | rh leap
"Right hand, thumb and little finger. Keep the hand open at the same width."
R: C4/4 C5/4 D4/4 D5/4 | E4/4 E5/4 F4/4 F5/4 | G4/4 G5/4 F4/4 F5/4 | E4/4 E5/4 D4/4 D5/4 | C4/4 C5/4 C4/2

bh_u7_l3 | Between the beats | R | 66 | 4 | rh syncopation
"Tap your foot on the beat. Some notes come just before or after it."
R: C4/4 C4/4 E4/16 G4/8 E4/16 G4/4 | C4/4 C4/4 E4/16 G4/8 E4/16 G4/4 | D4/4 D4/4 F4/16 A4/8 F4/16 A4/4 | D4/4 D4/4 F4/16 A4/8 F4/16 A4/4 | C4/16 E4/8 C4/16 E4/4 D4/16 F4/8 D4/16 F4/4 | E4/16 G4/8 E4/16 G4/4 C4/2

bh_u7_l4 | Twelve-bar boogie | L | 104 | 4 | lh bk
"Left hand, the engine of the blues. Roll up and down without stopping."
L: C3/8 E3/8 G3/8 A3/8 Bb3/8 A3/8 G3/8 E3/8 | C3/8 E3/8 G3/8 A3/8 Bb3/8 A3/8 G3/8 E3/8 | C3/8 E3/8 G3/8 A3/8 Bb3/8 A3/8 G3/8 E3/8 | C3/8 E3/8 G3/8 A3/8 Bb3/8 A3/8 G3/8 E3/8 | F2/8 A2/8 C3/8 D3/8 Eb3/8 D3/8 C3/8 A2/8 | F2/8 A2/8 C3/8 D3/8 Eb3/8 D3/8 C3/8 A2/8 | C3/8 E3/8 G3/8 A3/8 Bb3/8 A3/8 G3/8 E3/8 | C3/8 E3/8 G3/8 A3/8 Bb3/8 A3/8 G3/8 E3/8 | G2/8 B2/8 D3/8 E3/8 F3/8 E3/8 D3/8 B2/8 | F2/8 A2/8 C3/8 D3/8 Eb3/8 D3/8 C3/8 A2/8 | C3/8 E3/8 G3/8 A3/8 Bb3/8 A3/8 G3/8 E3/8 | C3/1

bh_u7_l5 | The Entertainer | Both | 70 | 2 | ht rh lh bk syncopation
"Joplin's ragtime. The left hand is the clock; the right hand dances around it."
R: r/4. D4/16 D#4/16 | E4/16 C5/8 E4/16 C5/8 E4/16 C5/4. C5/16 D5/16 D#5/16 | E5/16 C5/16 D5/16 E5/8 B4/16 D5/8 | C5/4 r/8 D4/16 D#4/16 | E4/16 C5/8 E4/16 C5/8 E4/16 C5/4. r/16 A4/16 G4/16 | F#4/16 A4/16 C5/16 E5/8 D5/16 C5/16 A4/16 | D5/4 r/8 D4/16 D#4/16 | E4/16 C5/8 E4/16 C5/8 E4/16 C5/4. C5/16 D5/16 D#5/16 | E5/16 C5/16 D5/16 E5/8 B4/16 D5/8 | C5/4 r/8 C5/16 D5/16 | E5/16 C5/16 D5/16 E5/8 C5/16 D5/16 C5/16 | E5/16 C5/16 D5/16 E5/8 C5/16 D5/16 C5/16 | E5/16 C5/16 D5/16 E5/8 B4/16 D5/8 | C5/2
L: r/2 | C3/4 E3+G3/4 C3/4 E3+G3/4 | C3/4 G2/4 | C3/2 | C3/4 E3+G3/4 C3/4 E3+G3/4 | D3/4 F#3+C4/4 | G2/2 | C3/4 E3+G3/4 C3/4 E3+G3/4 | C3/4 G2/4 | C3/2 | C3/4 Bb2/4 | A2/4 Ab2/4 | G2/4 G2/4 | C3/2

### Unit bh_u8 "Your recital"

bh_u8_l1 | Frere Jacques as a round | Both | 88 | 4 | ht rh lh
"The left hand enters two bars late with the same tune. Follow your own path in each hand."
R: C5/4 D5/4 E5/4 C5/4 | C5/4 D5/4 E5/4 C5/4 | E5/4 F5/4 G5/2 | E5/4 F5/4 G5/2 | G5/8 A5/8 G5/8 F5/8 E5/4 C5/4 | G5/8 A5/8 G5/8 F5/8 E5/4 C5/4 | C5/4 G4/4 C5/2 | C5/4 G4/4 C5/2 | r/1 | r/1
L: r/1 | r/1 | C3/4 D3/4 E3/4 C3/4 | C3/4 D3/4 E3/4 C3/4 | E3/4 F3/4 G3/2 | E3/4 F3/4 G3/2 | G3/8 A3/8 G3/8 F3/8 E3/4 C3/4 | G3/8 A3/8 G3/8 F3/8 E3/4 C3/4 | C3/4 G2/4 C3/2 | C3/4 G2/4 C3/2

bh_u8_l2 | Canon in D | Both | 84 | 4 | ht rh lh bk
"Pachelbel's eight bass notes come back three times. The third time, the tune moves twice as fast."
R: F#5/2 E5/2 | D5/2 C#5/2 | B4/2 A4/2 | B4/2 C#5/2 | D5/2 C#5/2 | B4/2 A4/2 | G4/2 F#4/2 | G4/2 E4/2 | D4/4 F#4/4 A4/4 G4/4 | F#4/4 D4/4 F#4/4 E4/4 | D4/4 B3/4 D4/4 A4/4 | G4/4 B4/4 A4/4 G4/4 | F#4/1
L: D3/2 A2/2 | B2/2 F#2/2 | G2/2 D2/2 | G2/2 A2/2 | D3/2 A2/2 | B2/2 F#2/2 | G2/2 D2/2 | G2/2 A2/2 | D3/2 A2/2 | B2/2 F#2/2 | G2/2 D2/2 | G2/2 A2/2 | D3/1

bh_u8_l3 | Carol of the Bells | Both | 126 | 3 | ht rh lh bk
"Four notes ring like bells, again and again. The left hand walks down below them."
R: Bb4/4 A4/8 Bb4/8 G4/4 | Bb4/4 A4/8 Bb4/8 G4/4 | Bb4/4 A4/8 Bb4/8 G4/4 | Bb4/4 A4/8 Bb4/8 G4/4 | Bb4/4 A4/8 Bb4/8 G4/4 | Bb4/4 A4/8 Bb4/8 G4/4 | Bb4/4 A4/8 Bb4/8 G4/4 | Bb4/4 A4/8 Bb4/8 G4/4 | D5/4 C5/8 D5/8 Bb4/4 | D5/4 C5/8 D5/8 Bb4/4 | D5/4 C5/8 D5/8 Bb4/4 | D5/4 C5/8 D5/8 Bb4/4 | Bb4/4 A4/8 Bb4/8 G4/4 | Bb4/4 A4/8 Bb4/8 G4/4 | Bb4/4 A4/8 Bb4/8 G4/4 | Bb4/4 A4/8 Bb4/8 G4/4 | G4/2.
L: r/2. | r/2. | r/2. | r/2. | G3/2. | F3/2. | Eb3/2. | D3/2. | G3+Bb3/2. | F3+Bb3/2. | Eb3+Bb3/2. | D3+Bb3/2. | G3/2. | F3/2. | Eb3/2. | D3/2. | G2+D3/2.

bh_u8_l4 | Prelude in C (opening) | Both | 96 | 4 | rh lh bk
"Bach passes one chord from hand to hand. Two notes left, three notes right, twice."
R: r/4 G4/8 C5/8 E5/8 G4/8 C5/8 E5/8 | r/4 A4/8 D5/8 F5/8 A4/8 D5/8 F5/8 | r/4 G4/8 D5/8 F5/8 G4/8 D5/8 F5/8 | r/4 G4/8 C5/8 E5/8 G4/8 C5/8 E5/8 | r/4 A4/8 E5/8 A5/8 A4/8 E5/8 A5/8 | r/4 F#4/8 A4/8 D5/8 F#4/8 A4/8 D5/8 | r/4 G4/8 D5/8 G5/8 G4/8 D5/8 G5/8 | r/4 E4/8 G4/8 C5/8 E4/8 G4/8 C5/8 | r/4 E4/8 G4/8 C5/8 E4/8 G4/8 C5/8 | r/4 D4/8 F#4/8 C5/8 D4/8 F#4/8 C5/8 | r/4 D4/8 G4/8 B4/8 D4/8 G4/8 B4/8 | r/4 E4/8 G4/8 C5/8 E4/8 G4/8 C5/8 | r/4 C5/2.
L: C4/8 E4/4. r/2 | C4/8 D4/4. r/2 | B3/8 D4/4. r/2 | C4/8 E4/4. r/2 | C4/8 E4/4. r/2 | C4/8 D4/4. r/2 | B3/8 D4/4. r/2 | B3/8 C4/4. r/2 | A3/8 C4/4. r/2 | D3/8 A3/4. r/2 | G3/8 B3/4. r/2 | C3/8 G3/4. r/2 | C3/1

bh_u8_l5 | Fur Elise (opening) | Both | 104 | 3 | ht rh lh bk leap
"Beethoven's famous theme. The hands share one long line, so pass it smoothly."
R: r/2 E5/8 D#5/8 | E5/8 D#5/8 E5/8 B4/8 D5/8 C5/8 | A4/4 r/8 C4/8 E4/8 A4/8 | B4/4 r/8 E4/8 G#4/8 B4/8 | C5/4 r/8 E4/8 E5/8 D#5/8 | E5/8 D#5/8 E5/8 B4/8 D5/8 C5/8 | A4/4 r/8 C4/8 E4/8 A4/8 | B4/4 r/8 E4/8 C5/8 B4/8 | A4/2 E5/8 D#5/8 | E5/8 D#5/8 E5/8 B4/8 D5/8 C5/8 | A4/4 r/8 C4/8 E4/8 A4/8 | B4/4 r/8 E4/8 G#4/8 B4/8 | C5/4 r/8 E4/8 E5/8 D#5/8 | E5/8 D#5/8 E5/8 B4/8 D5/8 C5/8 | A4/4 r/8 C4/8 E4/8 A4/8 | B4/4 r/8 E4/8 C5/8 B4/8 | A4/2.
L: r/2. | r/2. | A2/8 E3/8 A3/8 r/4. | E2/8 E3/8 G#3/8 r/4. | A2/8 E3/8 A3/8 r/4. | r/2. | A2/8 E3/8 A3/8 r/4. | E2/8 E3/8 G#3/8 r/4. | A2/8 E3/8 A3/8 r/4. | r/2. | A2/8 E3/8 A3/8 r/4. | E2/8 E3/8 G#3/8 r/4. | A2/8 E3/8 A3/8 r/4. | r/2. | A2/8 E3/8 A3/8 r/4. | E2/8 E3/8 G#3/8 r/4. | A2/8 E3/8 A3/2

## Tasks

### Task 1: course file and tests

1. Write `assets/courses/songs_with_both_hands.ron` in the exact style of `piano_from_zero.ron` (same `#![enable(implicit_some)]` first line, one comment line naming the course and saying all tunes are public domain, same field order and indentation). Copy titles, instructions and notes exactly from the content above. Left-hand-only melodies use `right: ""`.
2. Write `course-model/tests/songs_with_both_hands.rs`, using only the public API of `course-model` (add nothing to `Cargo.toml` unless a dependency is missing). Read both bundled files from `CARGO_MANIFEST_DIR/../assets/courses`. Tests:
   - `parses_with_eight_units_of_five_lessons`: `parse_course` succeeds, id matches, 8 units of 5 lessons, no blank title or instruction, `60.0..=130.0` contains every bpm.
   - `lesson_ids_do_not_clash_with_the_first_course`: no shared lesson id and different course ids.
   - `melody_hands_fill_whole_bars_and_end_together`: for each `Melody`, sum `notation::value_beats` over the tokens of each non-empty hand; each sum is a whole number of bars and the two hands are equal (tolerance 1e-3).
   - `hands_never_cross_or_collide`: for lessons with both hands, any two notes of different hands that overlap in time have right pitch above left pitch (tolerance 1e-3 beats).
   - `notes_fit_a_61_key_keyboard_and_one_hand`: every pitch in 36..=96; notes of one hand that start together span at most 12 semitones.
   - `tags_match_the_notes`: every tag is in `TECHNIQUE_TAGS`; `right_hand`, `left_hand`, `chord` (3 or more notes starting together in one hand), `black_keys` and `hands_together` (some onset shared by both hands) are declared exactly when the notes have them; if declared, `leap` / `big_leap` (smallest interval between consecutive onset groups of one hand above 7 / 12 semitones), `fast_run` (4 consecutive onsets in one hand at 6 notes per second or more at the lesson's bpm) and `syncopation` (an onset off the eighth-note grid) must be present in the notes. The reverse is not required for those four.
   - `smf_round_trip_keeps_every_note`: `render_smf` then `read_smf` gives the same number of notes.
   - `course_trains_every_technique`: the lessons together declare every tag in `TECHNIQUE_TAGS`.
3. Run `cargo test -p course-model`, `cargo test -p neothesia course::`, and `rustfmt --check` plus clippy on the new test file only.

### Task 2: review and screenshots

Review the course file against this plan, then render the Learn courses tab and the course page with both real bundled courses (temporary snapshot code, not committed).
