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

A page can have a sky of its own (`Page::sky`): the pier is seen at first light, at dusk and at night, and the lodge by day, in a storm and at night. What lies outdoors is then darker and bluer (`view::moonlit`), so that a window shows the night from a lit room too. Nothing in the rules knows of it: how far a guard sees does not change with it.

## A page

| | A quiet page | A loud page |
|---|---|---|
| What it asks | One name, and no one else | A name, a thing to take or to burn, and a way out |
| What it pays for | Only the name dead, no alarm, nothing found | The name, the thing, and the time |
| What another death costs | A guard a quarter of the pay, a bystander half; three and the page is void | A guard nothing; a bystander a quarter |
| What the book offers for it | Kits that do not show | Rifles, plates and charges |
| Who comes when it goes wrong | The guards there are, and the mark runs | More, in waves, and heavier each time |
| How it is lost | The mark leaves, the page is void, or both are down | Both are down, or a bystander too many |

The two kinds are kept level by four rules, and `tests/balance.rs` holds the first three to numbers:

1. **They pay the same.** The most a quiet page and a loud one pay is within a tenth.
2. **They take about as long.** The two simulated players finish each within a factor of two of the other.
3. **Neither is won by playing the other.** Shooting through a quiet page voids it. Creeping through a loud one still ends in the hold, since the safe takes its time and is heard.
4. **The rules of the world are the same.** A guard sees, hears and shoots alike in both; only the page differs, and what the two choose to carry.

## Two players

A page can be filled alone, but two have what one has not:

- One watches a guard, or draws him off with a rock or a phone, while the other goes by. One puts him off with a rock to the head, and the other takes him from in front.
- A mark, once seen by one, is seen by the other through the walls for a while.
- A player who goes down is brought back by the other. Alone there is one second wind, and no more. After a moment flat on the floor one is on one's knees: too slow to flee and with no hand for anything else, but with the sidearm out, so there is something to do in those forty seconds. Those who come leave one who is down be.
- In the loud page one keeps the drill going and the other keeps the door.

Both are paid the same, and what one does the other answers for: the page counts deaths, not whose.

## Being seen

Where people may be, a guest is a guest: walking about the halls with empty hands, nobody minds. What makes a guard look twice, each faster than the last: creeping about, running, being where guests may not, a gun in the hand, a body.

A person has a cone they see in and an eye that fills. It fills faster the nearer, the more in the open and the worse what they see. A third full, they turn and look; full, a guard goes for his gun and three seconds later has called it in, which is the alarm. A guard stopped before he has called has told no one.

He is no fool: a guard who has gone to look for nothing four times stays where he is, and one who is hit by a second rock knows it for what it is.

They hear, too: a shot across the whole place, a quiet one across a room, running feet near by, a rock, a phone or a pane of glass. A shot sets them all going. A small noise draws the nearest guard to look, and the others only turn their heads.

## What the two carry

The owner's words of 2026-12-24 for this: "add guns, mechanics like throwing a rock for noise, loadouts, smart inventories". How each works is this plan's, and his to change.

**A kit** is a long gun or none, a side arm, two pieces of gear and something to wear under a coat. The book offers six by name, three made for a quiet page (Guest, Sandman, Ghost) and three for a loud one (Soldier, Breaker, Watcher), and any of them, or one's own, goes to any page. Each of the two keeps a kit for quiet pages and another for loud ones.

**One number is its price**, its bulk. On a quiet page a guest shows it: over 4 a guard is always a little sure of them, so whatever else they do is made out sooner, and over 9 he makes them out for that alone. On a loud page no one minds, and it slows a run. So the rules are the same on both, and a rifle at a private view is a choice and not a thing forbidden.

**The guns** (`src/gear.rs`) differ in what they ask of the one who holds them:

| Gun | For | Against |
|---|---|---|
| quiet pistol | heard a room away | eight rounds |
| pistol | quick | heard by all |
| revolver | two shots a guard | six rounds, a long reload |
| dart pistol | puts out, kills no one | three breaths to work, and armor stops it |
| quiet carbine | quiet, and it does not stop | light on armor |
| rifle | good at all | bulk, and noise |
| shotgun | a doorway | little across a hall, loads round by round |
| long rifle | one shot, and through one into the next | one shot a second, and useless from the hip |

**The gear** has a use on both kinds of page:

| Gear | Quiet | Loud |
|---|---|---|
| rock, free, from the ground | the nearest guard goes to see; a head, and he is open from any side | puts a man off his aim |
| ringer | a phone a guard comes to answer, and stays at | draws those who hunt to an empty room |
| smoke | past a door that is watched | over a friend who is down |
| flash | a guard who faces it calls no one | a room full of rifles |
| charge | every head in the house turns, and a mark who runs, runs to his car | doors, and fifteen seconds off the drill |
| medkit | a friend up in one second | the same, and the worse off of the two mended |
| rounds | darts | a bag either draws from |
| jammer | no call gets out for twenty seconds | no wave sets out for as long |
| lock gun | locks in half a second | the drill freed as fast |

**The belt sorts itself.** The owner said "smart inventories" and no more; this plan reads it as an inventory that needs no managing. There is no bag to open. Five places stand at the foot of the picture: two guns, rocks, and the two pieces of gear. The place that would help here beats, one button takes it out, and `World::suggests` is the whole of that rule. Rounds that fit go into the guns as one walks over them, rocks into a pocket, an empty gun gives way to the other by itself, and a medkit goes to whichever of the two is worse off.

**A throw shows its end** before it is made: the arc, where it lands, and over whose head the mark stands who will go.

## Odds

The two choose easy, fair or hard in the book, and see what it does to the pay (`pages::Odds`). Hard: guards grow sure two fifths sooner, a hit takes a seventh more, one more comes with each wave, and one more guard goes his rounds, by a way the two would like to use. It pays half as much again. Easy takes a third off all that, one off each wave and three tenths off the pay. The numbers in this plan are for fair odds.

## Between the two

No one has to talk. What one looks at and points out, both see through walls for eight seconds, in the color of the one who did it, and a person pointed out stays marked for a while longer. A shot down the sights marks as well.

## The plan

A sheet each of the two holds up while a button is held, in the book as well (`plan.rs`). It shows the rooms, tinted by where one may be as one is dressed now, the doors that are locked, windows, cameras, the fuse box, what hides a body and the way out. Of the people it shows whom either of the two sees or has marked, and no one else, so it is worth having one look while the other reads. The game does not wait meanwhile.

## Clothes

A guard's clothes, or the staff's, come off one who lies there (hold the button that changes guns). A guard's pass everywhere, a pistol in the hand and all; the staff's pass in the corridor, the store and the yard, and at the bar a hand over a glass is only work. They hold until someone is sure of the face. A guard who has a stranger within four and a half meters grows doubtful and looks, but only one within two or so makes them out, so a guard can be walked past but not stood beside. In a house that is hunting it is eight meters. A docker's clothes, at the pier, pass wherever dockers work. Clothes changed where no guard sees make a known face a new one. On the loud page they are a way in: until the bell goes, a man in a guard's clothes is a guard.

## Up close

One who knows a player and stands within arm's reach before them is shoved with `use`. A guard staggers for under two seconds, in which he can be taken from any side; one in armor for one, with his shield down. Four seconds go by before the next. So a slip in a quiet page can still be mended by who is quick and near, and a shield can be opened alone, at the price of standing in front of it.

## Windows

A window is a way in that no guard uses. Its latch is forced with `use` held for as long as a lock takes, which no one hears but one who stands by; shot or thrown out, it is heard far. Open or broken, one climbs through in under a second, with both hands on the sill: no shot, no throw, and whoever sees it knows it for what it is. A body does not go through. Who comes along climbs after the player where that is the only way or saves a long one.

## Bad luck

Every quiet page should have a death in it that looks like none. Whoever finds him comes and stands about, no one reaches for a gun or a bell, he does not count as found, and the page pays a tenth more. At Private View there are two (`src/traps.rs`):

- **His glass.** Rat poison stands on the cupboard in the staff corridor. Vale comes back to one glass at the bar, and the man behind it looks at it all evening, but turns his head for a noise. One throws, the other pours.
- **The lamp.** It hangs over where he stops in the great hall, on one chain, from a winch on the other side of the wall. From the winch one cannot see him: the other says when. A shot or a rock at the chain does it too.

At Night Ferry there are two more:

- **The rail.** He walks to the end of the quay to look at the sea, with his back to all. A hand between his shoulders, and there is no one there at all.
- **The load.** He takes a last look at his cargo under the crane, inside a fence where a suit has no business. A docker has, and one works alone in the baggage room.

What hangs, falls on a loud page too, on whoever is under it.

A loud page has the same tenth more for a pair of whom neither went down.

## The lamps

A box on an outside wall, where no guest has any business, has the power of the house (`dark.rs`). With it off a guard indoors sees less than half as far and shoots nearly twice as wide, on a quiet page and a loud one. The nearest guard who has nothing on his hands goes out to it and has it on again in a moment, so it is a way to move a man as well, and if none can it comes back after a minute.

## Cameras

Three at each place, where no guest may be, and on quiet pages only (`cameras.rs`). Each turns from side to side in fourteen seconds and sees thirteen meters. What a guard would mind, it minds, but it knows no face, so clothes are as good as a pass. Once sure it sends the nearest guard to look, and rings no bell; a body it sends one to as well. A shot, a rock, the dark and a jammer are each an answer, so four of the things the two carry have one more use.

## Those who come

A loud page is a fight with people who mean to win it (`minds.rs`):

- **Cover.** One who fights looks for something chest high within a few steps that is between them, ducks behind it between bursts, and moves on after three. Whoever waits for him to come up has him; so does whoever goes round.
- **A shield**, from the third wave, and two from the sixth. It stops what comes from ahead between the shins and the brow, and turns slowly. It gives way to a head shot over it, a shot at the feet, a long rifle, a charge, a flash, a hand from behind, or enough rounds.
- **A flash**, from one of the others in the later waves, at a player who has gone to ground. "LOOK AWAY" stands over it, and who does sees on.
- **The drill.** One in two of those who have lost sight of the players makes for it, and a second and a half there stops it. So the store has to be held, not only outlived.
- **One in plates**, with the fourth wave and every third after it (sooner on hard odds). He walks, turns slowly and fires long bursts that go wide. Two fifths of a shot from ahead gets through and much more than all of one from behind, where a bright pack marks the place, so one of the two draws him and the other goes round. A shotgun close by stops his fire for a moment, and no one takes him by the neck.
- **A marksman** on a balcony (`nests.rs`), once three waves have come, for whoever is outdoors. The red line shows where the shot will go and drags behind whoever moves, so to run is an answer, as are a roof, a crate, smoke and a shot back. The next is not there for most of a minute.

## The city round them

What no one can reach is drawn and is not of the rules (`town.rs`): rows of houses behind the walls, some windows lit, trees between them, an upper floor on each house with its name in letters, stars and a moon over the gallery, and clouds over the pier.

## The first place

**The Halden Gallery**, a private house of pictures on the quay: a foyer and a great hall with a gallery on either side, where guests may be, and behind them an office, a corridor, a guards' room and a store with a loading dock, where they may not. There is a street before it, a garden on one side and a yard on the other. Two pages:

- **Private View**, quiet. An evening showing. Augustin Vale sells pictures that were taken from people who can no longer ask for them. He goes round his guests, takes a glass at the bar and goes to his office to be alone.
- **Closing Time**, loud. The same house, shut. Dario Brandt has bought the back rooms and what is in the safe, and brought his own men. Kill him, open the safe, take the case, and get to the van.

A third page came with the second place:

- **Double Entry**, quiet, and the one page that asks for two people. Ilse and Anton Marr keep two sets of books. She goes to the garden for air and he behind the van in the yard to smoke, at about the same time and sixty meters apart. Once one is dead the other hears of it in twenty seconds and runs; for one who plays alone it takes two and a half minutes.

## The second place

**Pier Nine**, the ferry terminal of the same city, at first light: the road, a ticket hall, a waiting hall with a buffet, a baggage room and the harbormaster's office, the quay with the ferry at it, and behind a fence the berth with its crane, a yard of steel boxes and the customs shed. A fence stops whoever walks and not who looks or shoots. This plan made it up, with its names, in the night of 2026-12-24, when the owner asked for "anything you can think of". Two pages:

- **Night Ferry**, quiet. Casimir Roth ships people in steel boxes and is paid whether they arrive or not. He sails in seven minutes, and once he is aboard the page is void: a quiet page with a clock on it, where the first one gives all the time there is.
- **Dead Freight**, loud. The gates are shut and a year of Viktor Hale's takings goes out. Kill him, drill the safe in the customs shed, and carry bags to a boat at the berth: four of them, one each at a time, and whoever has one is slow. Two fill the page and each more pays, so the two choose at the boat, with more coming all the while, whether to go back.

A third page came last, made up in the same night:

- **Safe Passage**, quiet, and the one page whose name has to live (`Page::alive`). Livia Sorn kept Roth's books and can say who paid. She goes to the end of the quay to be let alone; put out there, she is dragged down the west side of the house, past the windows of two halls, to the car. One guard walks that side, so one of the two sees to him while the other waits for her, and then says when no one looks out. A body goes through no window, she goes into no bin, one who has seen what they are there for runs and can be caught, and a death voids the page. At the car she is in it, whoever has her by the arms.

## The third place

**Kestrel Lodge**, a house of logs on a ledge over a valley, deep in snow and in daylight, so that no one takes it for either of the others: a great room with a fire, a dining room with a bar, a library, a reception, a kitchen, a suite, a terrace along the drop, pines to the west, and to the east the house of the cable car and a landing pad. This plan made it up as well, in the same night. Two pages:

- **Cold Call**, quiet. Ottoline Krag sold a village walls against the snow and never built them. Each minute the guns on the ridge bring the snow down, and for two and a half seconds after no one hears a thing (`Spots::guns`), a loud gun and a broken window included. A line counts the last five seconds down. She leans on the wall over the valley at the end of the terrace, behind a stack of wood, and has a glass at the bar, a lamp over her and a suite to be alone in.
- **Whiteout**, loud. The same house in a storm, with no one seeing far but the marksman. Kill Emil Stroud, drill the safe in the cable house and hold the pad for half a minute, until the helicopter is down.

A third page came last here too:

- **Open Fire**, loud, on a clear night, and the one loud page with no safe (`Page::papers`, `src/fires.rs`). Aurel Tallow writes down what he hears and sells it by the page. Four boxes of it lie in the kitchen, the dining room, the library and the suite; three burnt will do, and four pay best. A box burns for 26 seconds by itself, so where a drill keeps the two in one room this page sends them to two. Every second one of those who come goes for a fire and has it out in a moment and a half; what has burnt stays burnt. A charge beside a box lights it and does twelve seconds of its work. The smoke rings the bell, so no one burns the house in silence, and one fewer comes in each wave where two people play, since each of them stands alone more.

## The fourth place

**The Meridian**, an opera house on a square of the same city: about twice the ground of the others, and three floors with roofs over them. It was made round climbing, after the owner's words under "Height". This plan made it up with its names and pages. In the middle stands one tall room, stalls and stage. Round it lie the foyer with the bar over it and a balcony to the square, the wardrobe, strongroom, box office and manager's office to the west, the workshop, green room, costumes and dressing room to the east, and the dock behind. Two stairs join all that. What else does, and what each way costs:

- **The alley's pipe** goes past every window of the west side to the wing's roof: slow and in the dark, and no bag comes along.
- **The ledges** round the first floor go from window to window past the doors that are watched, with no hand for a gun and in full view of whoever is in the street.
- **The scaffold** in the court has the best of ladders and sheets to hide it, and leads to the dressing room's window alone.
- **The roofs** join all of it, behind chimneys. On a loud page the marksmen across the street see them.
- **The window in the great roof** opens over the ways above the stage, and from those one leaps.
- **The rope** from the front roof ends by the van on the square: once down, no way back up, and everyone hears it.

Three pages:

- **Curtain Call**, quiet, an hour before the curtain. Lucan Quade tries the stage, has a glass in the bar, stands on the balcony, shuts himself in the manager's office and tries the royal box. So he is once in each part of the house, and each of those has its own death: the weight over the stage, from its winch or by a shot, a leap from the ways above, a push or a pull at the balcony, a hand in the office by its window. His minder goes a stop behind him.
- **Full House**, loud, after the season's last night. Kill Rupert Kessel, drill the safe behind the box office, and get the case to the van, by the doors or over the roofs and down the rope.
- **Ghost Light**, quiet, and the whole house is shut to them. Behind each door is a guard, and no one is on the roofs. Irma Marchetti goes from the stage to the green room to her dressing room.

## Alone

The game is for two, and most evenings one of them is not there. `src/mate.rs` puts one made of code into the second seat while it holds nothing (`World::with`, `World::mate`): the bots' hands of the tests, but one who follows. They live in the state, so a match of two machines stays the same on both, and they give the seat up to the first button a friend presses. What the player points out is their order (`Order`). They keep no one waiting at the way out, a wave has one fewer with them than with a friend, and of two names the second hears of the first after 100 seconds, not 20.

Bots who play as one alone fill 11, 4 and 4 of 12 loud pages by themselves, and 23, 22 and 20 of 24 with them along.

## Height

The owner, on 2026-12-28: "we should add some scaling ect to move around the map in different ways", and bigger places "to accomodate more ways of moving around and potentially killing targets". So everyone stands at a height (`Player::z`, `Person::z`), and what a place is made of bears whoever is on it (`Stuff::bears`).

- What is climbed is `src/climbs.rs`: vaults to 1.35 m, getting up on things to 2.65 m, letting oneself down over an edge, and four kinds of line. A ladder is quick and takes a bag, a pipe is slow and quiet and takes none, a ledge is gone along by the hands and leads past windows, and a rope goes down once, fast and loud. Each costs something another does not, which is the reason to have four.
- Everything is `use`, as whatever else a hand does, and hands and brackets are yellow, so that one sees from the ground what can be climbed.
- Walking stops at an edge and running leaps from it. A fall is free to 3.3 m; after that each meter costs 26, less for one who is crouched, and it is heard the farther the deeper it was.
- **No one but the two climbs.** Guards and guests walk, on stairs too, and one who is after somebody up there goes as near under them as feet go. That is what makes height worth its risk: they cannot follow, but one who hangs from a ledge has no hand for a gun.
- People hardly look up (`minds::heeds`), and a noise from another floor is as good as farther off (`minds::heard_from`).
- Over any edge with three meters or more behind it, whoever stands there and looks out can be pushed, and pulled by one who hangs under them. From above one drops on them. All three are quiet; a fall over an edge is bad luck to whoever finds them.
- Of one who hangs at an edge there are only the hands to see from over it (`minds::HANDS`); from below they are all there.
- The three places there were have ways up as well, each where it is worth something: the gallery's back wing has a flat roof with a pipe on the lane and one in the garden, and windows over the office and the store; the pier's customs shed and the lodge's cable house have a ladder at the back and a window over the safe. Under the lodge's terrace wall one hangs over the valley, where no one lets go, and whoever is pulled down there is never found.
- A page with floors has a sheet of the plan for each (`plan.rs`), turned by looking up or down.

## Training

The owner, on 2026-12-24: "Can we create a tutorial for each game mechanic? Like mini training rooms or something". The book opens them beside its contracts. There are twenty, in the order one needs them, and each is a `Course` in `src/rooms.rs`: a page and a place of its own that only it is played in, and scenes, each an engine's `Lesson`. The rules are those of the pages, so what works there works on a contract. The people are only set out to suit: one who knows them does not fire while they learn to shove him, a drill is found nearly through.

What goes wrong is told in a line, and the scene is set out once more. No one is thrown out, nothing is paid, and the odds are the fair ones whatever the book has. A room is gone through alone or by two, and what either does counts for both. Three need a second hand, and Sable comes along to them: those who come, being down, and pointing.

The owner played it on 2026-12-28 and wrote "i still can't figure out how to do the training", and that it was "finding it" that lost him: the one sign of it was a small line in the book. So now:

- **The first screen** asks one who has not trained yet, and one press begins the first room. It comes once, and is kept in the save. An online match reads no save, so there it comes each time.
- **The book** says TRAINING in letters twice the size of its own, between its two sheets, and a page that came to nothing has the button for it as well.
- **The list** is in four parts, begins with what one needs first, and says START with the buttons that do it, a click among them. Who waits for a friend reads whom they wait for.
- **The card** of a room says what to do in white with each button on a key, and under it in gray what is good to know. An arrow stands over where to go, or says which way to turn.

What has no room: the odds, the kits, clothes and colors, the pay and its stamps, which the book itself explains; the ferry's clock and the helicopter, which are one page's each and said there; and Sable's own ways beyond an order.

## Where one may be

The owner, on 2026-12-28: "more visual queues if you are in a "private" location (i think kingdom come deliverance has a 3 color system or something)". The second of those games marks where one may not be with a shield, blue where it is less grave and orange where it is more so. From it is only the thought of grades; the signs are this game's own (`src/areas.rs`):

- **Public**, a green circle: no one minds them there.
- **Staff only**, a yellow square on its point with a `!`: a guard who sees them there grows sure of them sooner. The staff's clothes pass, and a guard's.
- **Private**, a red circle with a bar across: the same, but only a guard's clothes pass.

It is the rules' own `trespasses` and `is_private`, for the one who looks and in the clothes they wear, so a room turns green as they dress for it. The sign stands at the foot of the picture all the time. Where they may not be a line goes round the picture too, broken for the staff's and whole for a private one. At each way in there is a stripe on the floor and the same sign over the door, or on a post where there is no wall over it, and the way they are headed for is named before they are through. The plan has the three with lines and with squares on them. So each is told by its shape and its words as well, for who sees no red or no green. Once the bell has gone it is all no matter, and the signs are down.

## Footsteps

The owner, on 2026-12-28: "walking sound is very loud". All feet together came out some nine decibels over the music, the guards' boots most of all, and Sable's shoes beside one's own doubled those. Now they are four under it: soft for oneself, softer for the other, harder for a run, and a guard's boots over them, near by louder than further off, since they tell where he is.

## The buttons on the screen

The owner, on 2026-12-27, asked for the cleanup Clanker Wizards had got: each thing's button beside it, and no bar of keys in a mission. Over each square of the belt is the button that takes it out, before the gun in hand the one that fires and before the gear in hand the one that throws or uses it (the engine's `d.button`, its A215, which shows what the player has bound). A pad has no button for a place, so it shows the one that changes the gun and, over the place `{a}` would take out, that one. The bar at the foot is there for what holds a moment, dragging, a throw being wound up, being down, and `hold to leave` in a training room. Aiming, reloading, crouching, running, drawing and what helps have no place of their own: they are under the plan while it is held up, and the line that first tells of the plan says so. That last choice is this plan's.

## The view

Each sets how fast their own view turns, from 1 to 10 with 5 as the game is made, and whether up is down: in the book, on a page with `-` and `=`, and in the menu of Esc. It is the first player's that is kept.

## What is kept

`src/kept.rs`: the kits, the clothes, the odds, the page, the best each has paid, its stamps, and which lessons the first player has had. It is written as a page is begun and as it is over, and read at the launch. A page is kept by its name, so one put between two others later takes no one's stamps. An online match begins from a new world on both machines, so it neither reads nor writes any of this: that wants a choice of the owner's, whose book counts there.

Each page has four stamps (`Page::feats`), and no single evening earns all of a loud page's easily: sidearms only, hard odds and haste pull different ways. They open nothing. Whether they should, and what, is the owner's to say.

## The time played

The owner, on 2026-12-30, of every game in the launcher: "can we show time played for each game? i don't want just how long it was opened, because if i pause a game or i am in the menu, it should not count that as play time", and "Do the rest". The engine counts it (its A226) and leaves out what it draws, the menu and the front. `Game::in_play` leaves out this game's own: the first screen, the book with its pages, kits and list of rooms, which is where the game opens and one waits for a friend, and the sheet at the end of a page or a room. A friend who comes into a page that is on counts from the first thing they do. One who is out of it and watches the other still plays.

## What comes after

Not begun, and the owner's to choose: more pages for the four places, things bought with the pay, and pages that may be done either way for a different price.
