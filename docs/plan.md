# The game: plan

Two people who are paid to make one person disappear. The words the owner gave on 2026-12-24: a 3D co-op game for two, "inspired by Hitman and maybe Hitman 3, maybe Payday 2", where "you fill out contracts"; some "need to be stealth or punished for killing multiple people", others "just guns blazing", and "kind of a balance between the two". The rest is this plan's.

All names, places and people are this game's own. Nothing is taken from either game but the kind of play: no name, face, mask, mark, word or level.

## The world

Port Vesper is a harbor city that money moves through and nobody asks about. Its rich keep galleries, hotels, clinics and yachts, and every one of them has a back door.

Work comes from **the Ledger**, a broker who has never been seen. It keeps a book. A page of it is a contract: a name, a place, an hour, what it pays, and what it does not pay for. The two who fill its pages are **Wren**, who wears a suit and is taken for a guest, and **Sable**, who does not and is not.

A place is used by more than one page, at other hours, with other people in it. So a place the two have learned quietly is one they know when it is loud.

## The look

Low poly, simple shapes and flat colors, the people and the place alike, in the owner's words "stick with that". People are told apart by what they wear, not by their faces:

- Guards, those in armor and the staff each have an outfit that no one else wears, always in the same color.
- The name on a page has a suit or a coat in a color that no guest wears.
- Guests each have their own outfit and color.
- The two who play choose one of five outfits (suit, knit, coat, hood, dress) in one of eight colors while the book is open, and a player's name shows in their color. What they wear changes nothing else.

## A page

| | A quiet page | A loud page |
|---|---|---|
| What it asks | One name, and no one else | A name, a thing to take, and a way out |
| What it pays for | Only the name dead, no alarm, nothing found | The name, the thing, and the time |
| What another death costs | A guard a quarter of the pay, a bystander half; three and the page is void | A guard nothing; a bystander a quarter |
| What it gives | A quiet pistol with two magazines, no armor | A rifle, armor, and a pistol |
| Who comes when it goes wrong | The guards there are, and the mark runs | More, in waves, and heavier each time |
| How it is lost | The mark leaves, the page is void, or both are down | Both are down, or a bystander too many |

The two kinds are kept level by four rules, and `tests/balance.rs` holds the first three to numbers:

1. **They pay the same.** The most a quiet page and a loud one pay is within a tenth.
2. **They take about as long.** The two simulated players finish each within a factor of two of the other.
3. **Neither is won by playing the other.** Shooting through a quiet page voids it. Creeping through a loud one still ends in the hold, since the safe takes its time and is heard.
4. **The rules of the world are the same.** A guard sees, hears and shoots alike in both; only the page and what the two carry differ.

## Two players

A page can be filled alone, but two have what one has not:

- One watches a guard, or draws him off with a thrown coin, while the other goes by.
- A mark, once seen by one, is seen by the other through the walls for a while.
- A player who goes down is brought back by the other. Alone there is one second wind, and no more.
- In the loud page one keeps the drill going and the other keeps the door.

Both are paid the same, and what one does the other answers for: the page counts deaths, not whose.

## Being seen

Where people may be, a guest is a guest: walking about the halls with empty hands, nobody minds. What makes a guard look twice, each faster than the last: creeping about, running, being where guests may not, a gun in the hand, a body.

A person has a cone they see in and an eye that fills. It fills faster the nearer, the more in the open and the worse what they see. A third full, they turn and look; full, a guard goes for his gun and three seconds later has called it in, which is the alarm. A guard stopped before he has called has told no one.

They hear, too: a shot across the whole place, a quiet one across a room, running feet and a coin near by. What they hear they go and look at.

## The first place

**The Halden Gallery**, a private house of pictures on the quay: a foyer and a great hall with a gallery on either side, where guests may be, and behind them an office, a corridor, a guards' room and a store with a loading dock, where they may not. There is a street before it, a garden on one side and a yard on the other. Two pages:

- **Private View**, quiet. An evening showing. Augustin Vale sells pictures that were taken from people who can no longer ask for them. He goes round his guests, takes a glass at the bar and goes to his office to be alone.
- **Closing Time**, loud. The same house, shut. Dario Brandt has bought the back rooms and what is in the safe, and brought his own men. Kill him, open the safe, take the case, and get to the van.

## What comes after

Not begun, and the owner's to choose: more pages for the gallery, a second place, clothes to take from people and be taken for them, things bought with the pay, and pages that may be done either way for a different price.
