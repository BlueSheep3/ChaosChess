# Todo

- error information when a move is not possible/valid/legal


# Rules

These rules are mostly just a proof of concept and dont adhere
to the precise definitions of the terminology.

- [x] changes nothing
- [ ] when moving a bishop, that one swaps with a rook
- [x] pawns can move and take backwards
- [ ] the board wraps around horizontally
- [ ] queens can knight jump
- [ ] pawns can do knight movement
- [ ] when moving a rook, that one swaps with a bishop
- [x] taking a piece instead just swaps it with the taker
      (check still works and you can't move into check)
- [ ] knight can't jump over pieces(2 first then 90° turn and 1)
- [ ] queen moves like king
- [ ] pawns promote to kings when moving to row 7 and 8
- [ ] pawns can move right left like a rook
- [x] promotion happens when moving to row 6 and after
- [ ] pawns can always move 2 spaces forward even if it takes
      or even if it takes your own piece or off the board but dies
- [ ] queens can't take pawns
- [x] bishops can move one space cardinally
- [ ] king can move 2 spaces knight moves as well
- [ ] knights move in 2, 2 instead of 2, 1
- [x] king can't take
- [x] knights can teleport anywhere but can't take
- [ ] rooks can do the taking moves of pawns
- [ ] pawns can not take nor move to en passante
- [x] lonely pieces can't move(lonely: 3x3 square only has this piece)
- [ ] you get 2 moves in one turn but can not check or take the king
      (not even in in-between moves and can't move king into check either
      not even in in-between moves)
- [x] pieces with the same value cant take each other
- [x] pawns are immortal
- [ ] pawns can move diagonally even with no piece there
- [x] a pawn can do 1 free non taking moves in per turn(free: doesn't use turn move)
- [x] king can castle with any piece
- [ ] knights can do the walks of pawns
- [ ] pieces can't move to lonely spaces
- [ ] taking rerolls a rule of the takers choice
- [ ] taking rerolls a rule of the victims choice
- [x] taking a piece of lower value means your piece dies
- [x] taking a piece of higher value means your piece dies
- [x] you can take your own pieces
- [ ] all pieces can move and take to the center 4 squares
- [ ] queen is like a king having to move out of check
- [x] any piece without another piece in front of it can't move
- [ ] any piece without another piece behind it can't move
- [ ] any move made repeats 2 times or until no longer valid
- [ ] pawns take the opponents pieces to the left and right of them after walking
- [ ] knight moves take the 4 adjacent pieces along with them
- [ ] walking somewhere takes the piece 1 space in front of it
- [ ] taking your own pieces is possible, but it swaps them instead
- [ ] if a move in a cardinal direction is made to right before another piece,
      then that piece walks as far as it can in that same direction
- [ ] all moves can move at most 3 spaces of king distance away
- [ ] players swap sides. the next rule is forced to replace this one, switching it back
- [ ] when a piece becomes lonely it is removed
- [ ] any chain of exactly 4 pieces is immortal(adjacency 8)
- [ ] taking a piece makes it appear(taking) at their original position
- [ ] the pieces furthes to their promotion rank are immortal
- [ ] no piece can take forwards(neutral still works)
- [ ] when you move a pawn then all your pawns that can will do the same move
- [ ] when you move a non pawn then all your non pawns that can will do the same move
- [ ] when you move a non pawn then all your opponents non pawns that can will do the same move
- [ ] when taking a piece, you instead lower it's value and your piece does not move
      (knight is lower than bishop and it doesn't apply to king or pawn)
- [ ] when taking a piece, you instead your piece increases it's value
      (knight is lower than bishop and it doesn't apply to king)
- [ ] castling can be done for any relative position by any of your pieces
- [ ] each turn on each king a win square is spawned,
      which lets the opponent king win if it lands on it
- [ ] when the king moves then all connected(even indirectly) pieces walk with it(adjacency 4)
- [ ] taking a piece with value of at least 5 lets you promote a pawn of your choice
- [ ] moving backwards lets you do another move and disables this rule until the next turn
- [ ] each non pawn move you promote an opponents pawn into your choice
- [ ] all non king or pawns promote to king or pawn on the third rank
- [ ] when there is no check any piece with no moves is removed
- [ ] on any capture, the pieces with the highest possible moves are removed
- [ ] any piece that can move 6 spaces long is removed
- [ ] nobody can do takes
- [x] no piece can move less than 3 manhattan distance
- [ ] piece moves have to move a prime king distance
- [x] each piece has the moves of the piece directly behind it instead of its own
      (not considering this rule)(if it is nothing then they have their own)
- [ ] every piece makes an en-passant square on their move start that can be taken by any take
- [ ] knights can also move exactly 3 in a cardinal direction
- [ ] board wraps around vertically, but you cant take through the wrap-around
- [ ] you can spend your turn to make an extra move in your next turn
- [x] only pieces in a rectangle made by opposing kings can move
- [ ] after moving a piece, if it does not threaten a piece then it has to move again
- [ ] the player with more pieces has to sacrifice a piece(if possible in 1 move)
      (sacrifice: move it to a place where it can be attacked by an enemy but an
      opponent piece there can not be taken by you)
- [ ] pawns in line of sight of a rook can do knight moves
- [x] rooks and bishops leave en-passant trails
- [ ] all rules are inactive
- [ ] bishops, rooks and knights cycle their moves and queens and kings swap their moves
- [ ] pawns can castle with other pawns
- [x] swap bishop and rook moves
- [ ] if a piece can not attack anything after a move, that piece can move again
      (exact details need to be worked out, due to move repitition and stalemates)
- [x] when moving a piece, it's visibility toggles
- [x] pawn value is equal to its rank and pawns also get the moves of pieces with that value
- [x] takes are mirrored along ranks
- [x] takes are mirrored along files
- [x] increase rule count by 2 while this rule is active
- [ ] pawn's moves are replaced by checkers pieces moves
- [ ] takes cannot happen between pawns and non pawns
- [ ] moving a lonely piece turns it into a king (or back) (doesn't affect king)
- [x] swap value of king and queen
- [ ] kings cant take each other and if a king takes a piece, it instead gets turned into a king
- [ ] can discard own piece instead of moving
- [ ] taking a piece lets the victim player do a move
- [x] rook moves are jumping
- [x] bishop moves are jumping
- [x] when moving, you leave behind a link at the starting pos
- [ ] any move will place links to the moving piece at all pieces adjacent to the starting pos
- [ ] each player must alternate moving to a light or dark square
- [x] pieces must move into some rectangle formed by pieces of the same kind
- [ ] knights move like knightriders (also change value)
- [ ] swap taking and walking moves of pawns
- [ ] when taking with a move N manhatten distance long,
      destroy all pieces less than N manhatten distance away from the start of the move
- [ ] when taking with a queen, destroy itself and all adjacent (8) pieces with lower value
- [x] pawns can *take* forward like a rook
- [x] taking a piece, kills all adjacent (8) pieces of the attackers color
- [ ] activate king of the hill, once all kings (of that color) are at rank 1
- [ ] all pieces move like the last piece that was moved (or like they normally do)
- [ ] knights can move to any space that a normal knight can reach in 2 moves,
      where the first move must be to an empty space
      (this will override other changes to knight's possible moves)

<!-- not clear how to implement these rules -->
- [ ] if you can take a piece, you have to
- [ ] all moves that deliver check are illegal, except if it's a mate
- [ ] if you took on your last move and a valid take exists, you have to take
- [ ] if your opponent took on their last move and a valid take exists, you have to take



# Terminology

These are more precise definitions of what the words mean.
These should also be used when explaining the rules ingame.
These are used in the documentation of the code.
Some terms (like `pos`) are easier to accuretly describe in terms
of code, so the code should be used along with this to get the most
accurate understanding of all these terms.

The word "usually" is used a lot here.
It's suppossed to mean that something is true,
except when a rule says that it's not.


## Moving, Taking, and related

`relocating`: A `piece` going from one `pos` to another `pos`.\
`move`: A player deciding to `relocate` a piece.\
`walk`: A `move` that goes to a `pos` that was empty before the `move`.\
`take`: A `move` that goes to a `pos` that was not empty before the `move`
or when `taking` a `link` (see the section on `links`)
(This usually results in the piece getting `killed`)\
`kill` or `die`: The action of a `piece` being removed from the `board`.\
`forgetting`: Removing a `piece` from the board without triggering any events.

When saying that a piece can `move` to a certain `pos`, this implies that
it can `walk` to that `pos` and `take` to that `pos`,
depending on what is at that `pos`.

`walking` to a `linked pos` does not trigger a `kill`.\
This means that if both a `walk` and a `take` are possible,
the `take` will take priority and it will not be counted as a `walk`.

invariant:\
A `walk` cannot **directly** trigger a `kill`.\
Note that a `take` may not trigger a `kill`.\
It's also possible to take an `empty space`.

invariant:\
A `kill` must leave the space where the `piece` was empty.

`block`: The fact that a `move` is not `valid` due to a `piece` being in the way,
either on the line you are moving along, or at the end when performing a `walk`.\
`jumping`: A `move` that cannot be `blocked` (except at the end if this is a `walk`).
`jump` may be combined with `walk` or `take` (for example: a knight may do a `jumping take`).\
`grounded`: A `move` that can be `blocked`.

`cardinal move`: a typical rook move.\
`intercardinal move`: a typical bishop move.\
`straight move`: a typical queen move.

For example:\
If the rule "taking a piece of lower value means your piece dies" is active,
and there is a white pawn on `a1` and a black pawn on `b2`.\
The white player may make the `move`: `a1 -> b2`.
This means the `a1` pawn `takes` the `b2` pawn, resulting in the `b2` pawn `dying`.
Due to the rule, this causes the pawn that was on `a1` (but is now on `b2`) to `die`.

Note that the `a1` pawn does not get `taken`.\
Also note that, to replace the `b2` pawn, the `take` had to trigger a `kill`.
This means that the `kill` had to occur before the `a1` pawn could move to `b2`.
Therefore, `kill` must be a subroutine of `take`.

relocation:\
`relocation` may sometimes be done by rules to not trigger
any events caused by `moves`, but a `move` is a much more common action.
Note that a `move` is always a `relocation`.
What should happen when a `piece` is `relocated` to another `piece` must always be specified.

grounded:\
for some `moves`, it might not be obvious under what conditions they get `blocked`.
In those cases you should specify which `spaces` can `block` the `move`.



## Pieces

`space`: The thing at a certain `pos` on the board. The type of a `space` is `Option<Piece>`.\
`empty space`: A `space` without a `piece`.\
`piece`: Any piece in the intuitive sense, including pawns. This is a `space` that is not `empty`.\
`white piece`: A `piece` that can (usually, but not always) be moved by the white player.\
`black piece`: A `piece` that can (usually, but not always) be moved by the black player.\
`gray piece`: A `piece` that is neither `white` nor `black`.\
`color`: Who this piece belongs to. aka: "is this a white/black/gray/etc. piece?"\
`value of X`: A number (including infinity) assigned to the piece `X`.\
`kind of X`: The answer to: "is `X` a pawn, knight, ...?".\
`has_moved of X`: Whether `X` has performed a `move`.

Note that each piece on the board is associated with a `piece id`, meaning you should really
think about them being `instances of pieces`, instead of just `pieces`.
For example, a castle can still work, even if the rook was turned into a bishop in between
when you decided to castle and when the actual relocation happened, because the bishop
has the same `id` as the rook previously had.
The `id` should only ever be important during an `action`.
Starting on a board which is only different via the pieces `ids` should be impossible to tell.

Usually, a piece's value is described by the following table, but rules may change this.
```
pawn: 1,
knight: 3,
bishop: 3,
rook: 5,
queen: 9,
king: infinity,
```

~~Note that `white` and `black` are specific colors, whereas `gray` refers to everything else.
This means that handling just these 3 cases guarantees that you handled every color.~~

The specifics of whether `gray` is a single color or not are currently unspecified,
due to uncertainty about how to handle equality of colors.\
This makes it difficult to say what should happen when a rule simply says:
"change the color of this piece to gray".


## More advanced moves

Sometimes a `move` may actually refer to the offset in position,
and not the absolute starting and ending positions.

`possible moves of X`: The list of `moves` that `X` could do, if you ignore other pieces on the board.\
`valid moves of X`: The list of `moves` that `X` can do when ignoring checks and checkmates.\
`legal moves of X`: The list of `moves` that `X` can actually do.
`promotion`: The act of changing the kind of a pawn to something else (this preserves its `id`).
Free choice by the player that pawn belongs to if not specified.\
`castle`: The king and rook moving together. The rook moves first, and then the king moves.
(The reason for this is that this is the only order where the moves always make sense.
If you move the king first a castle with 1 space in between will try to first move
the king onto the rook.)
These positions must usually be empty, but these moves can still take.\

When is a `kill` triggered?\
The most common `kill` trigger is usually a normal `take`, but it can also happen when `taking`
to a `linked pos`, which will `kill` the `piece` associated with that `link`.\

`promotion`:\
After every `action`, all pawns of that player that are on the last rank
will trigger a `promotion`, where that player will usually get a free choice
of which `piece` to `promote` to.
This is done by inserting the `promote action` as being the next action,
meaning that the `promotion` will not happen in the same `action` as the `move action`.
The `promotion` will only change the `kind` of the `piece`
and the list of `pieces` you can normally promote to are: queen, knight, rook, bishop.

For exmaple:

If a rule says "you may move `X`, ignoring legality", then you can move `X`,
even if that move would put your king in check.

If a rule says "rook moves ignore validity", then you can move a rook through another piece.


## Links

A `linked pos` is a `pos` associated with a `piece id`.
You can `take` at a `link` and that will `kill` the associated `piece` as well.
Both `en passant` and `castling` are implemented by creating `links` to those `pieces`.
A `link` for an `en passant` has a special flag set, that states that only a `pawn` may use this `link`.

To check whether `taking` through a `link` is valid, `swap` the `piece` associated with the `link`
with its associated `pos` and try to perform a regular `take`.\
The `swap` is done so that the `piece` that may be in the way does not have to be `forgotten`.
This probably causes fewer unexpected behaviour.\
For example, if you have a rule that says pieces next to a queen can't get taken, and you
have a queen on the en passant square of a pawn that is directly next to it, swapping them
in this check will still leave the queen next to the pawn.
Yes, this example is a little coincidental, but i think this will often produce mostly expected results.

A `move` is still `blocked` only by the `piece` at the ending `pos`,
but when a `move` is successfull, the `piece` at the ending `pos` is killed (if there is one)
and then each `link` is considered individually to determine whether that specific `piece` will be `killed`.
If at least one of these attempts at a `kill` was successfull (meaning the `kill` itself does not have
to have been successfull, but you have to have attempted it), then this `move` is considered as a `take`,
otherwise it is a `walk`.



## Turns

`turn`: the period of time where one player gets to do actions while the other cant do anything.\
Usually, you must perform exactly 1 `move` per `turn`,
but a `turn` can consist of any number of `moves`.

`action`: something you do in a `turn`. For example: a `move`.\
`turn_action_list`: all `actions` that you have to perform in this `turn`.

At the start of a `turn`, the `turn_action_list` is set to contain a single `move action`.\
You will do the `action` at the start of the `turn_action_list` and then that `action`
will be removed from the list.\
When the list is empty, your `turn` ends, and the `turn` of the opponent begins.

Both `promotion` and `rule rerolls` should be implemented as `actions`.

Since the `turn action list` is now shown in game, should a `rule reroll` be included
at the end of the `list` when the `turn` starts, or should it only be added to the `list`
once the end is reached (like it is now)?\
Already adding it at the start of the `turn` also has the benefit of not needing to store
and extra value of whether this `reroll action` has already been added.



## Rules



## Checkmate and Stalemate

Most of the things here are defined in terms of `being in check`,
so the start will explain some of the higher level terms depending on this,
and the rest of this section will then define what it means to `be in check`.
`being in check` in turn is defined by what it means to `lose`, meaning this will also be defined.

"The `action` X is `legal`" means that after doing X, you are not `in check`.

Players are not allowed to perform `illegal actions`.


### Old Checkmate / Stalemate system

At the start of any action, all your options are checked for `legality`.\
If there are no `legal` options one of the following happens:
- If you are `in check`, you will `lose by checkmate` (which ends the game).
- If you are not `in check`, this will result in a `stalemate` (which ends the game).

The idea behind `being in check` is that a min-max algorithm is used on the
next few actions to see if the opponent has a guaranteed way of making you `lose`.

`losing` does not mean that you have been `checkmated`,
instead it is usually triggered by `killing` a `piece` with infinite `value`.
The difference here is that a `checkmate` happens way before you `lose`.
Notice that it is called `losing` and that the term "winning" is never used.
These are not symmetric, as there are certain things wich make you `lose`,
but nothing will stop you from `losing`. Also, both players may `lose` during
at the same time, for example if both kings `die` at the same time.
It is not possible for both players to `win` at the same time.
Again, this concept is different from `stalemates`.


being in check

The following explanation assumes that you are trying to figure out whether white
`is in check`. Of course, the colors can simply be flipped if this is not the case.
To check whether you `are in check`, you will need to look at all `actions`
until the 2nd `new turn` (meaning you ignore actions after the 2nd `new turn`).
There, you will go through each `action` in a min-max algorithm where white tries
to not `lose` and black tries to make white `lose`.
This involves a recursive algorithm, which returns whether a given sequence
of `actions` will result in a `loss`.
If, during the first `action`, white is `actionable`, and there exists an option
in which (by recursive application on the rest of the actions) white does not `lose`,
then this counts as not `losing` (see footnote).
An `action` for black behaves similarly: if there exists an option in which white `loses`,
then this counts as `losing`.

(footnote)\
This has the unfortunate side-effect of making it so that, if white does not have any
options left, it counts as `losing`, which is currently the only way to `lose` without
any expected cause to `lose` (like `killing` the king, or something specific in a rule).
This means that if white has no `valid` moves, white will be `in check`,
evne if black has no way of `killing` white's king.
One workaround to this is to make the exception that,
if white does not have any options, it counts as not `losing`.
I'm currently unsure whether this has any negative side-effects,
and this will have to be looked into more precisely.

Looking at all `actions` until the 2nd `new turn` seems a bit arbitary considering that
this game may have any sequence of `actions` in any `turn`, meaning you could have a lot
of interaction between the players during that time.
However, this seems to avoid a lot of unintuitive side-effects that other systems have.
If you first look for a black `action` and then stop as soon as you see a white `action`,
then a situation where you have a black promote and a white promote would mean that anything
that black may do after that is not considered, even though the promotes most likely don't
change much. This would be very likely to cause a `stalemate` as soon as the white promote
`action` is reached.
It still needs to be looked into more precisely whether there is a better system for this.

("options" here are for example `valid moves` or choosing what to promote to.
If a `move` is not `valid`, it is not counted as an "option" here.)


### New Checkmate / Stalemate system

(These are currently very rough notes, and not really explainations or definitions.
These will be made much clearer in the future.)

TODO specific example why old system doesnt work

TODO make the text below nicer

2 separate min-max passes for stalemate / checkmate
during stalemate white can chose to do nothing

This must be the case due to this example:
White has a king and no valid moves (king might be boxed in).
There can be 2 cases: black might have a piece (for example: a knight) that is able to take
the king, or they might not.
However, because white has no valid moves, the old system would never get to black's move,
meaning the result must be independant of whether black can take the king.
Intuitively if black can take the king it should be checkmate, and stalemate otherwise.
This presents 2 different options for a system that must return the same result in both scenarios.

stalemate has priority over checkmate
TODO explain why
stalemate has more options than checkmate, therefore if its not checkmate its also not stalemate
only if its checkmate, it may or may not be stalemate
(terms are actually mutually exclusive, these are just a stand in for their respective checks)

doesnt have special case

questions:
- should other actions have a "do nothing" (see example 1)
- should during stalemate you be able to sometimes do nothing sometimes not
  (seems like yes, because that would be better in example 2)

example 1:
pawn only way to stop king from getting attacked, but atomic chess and immortal pawns,
so only way to stop opponent would be if pawn stayed as pawn, but it promotes.
=> cannot have "do nothing" option when promoting
similar with rule rerolls

example 2:
has 2 moves per turn
can do 1 move to block attack, but then every move would be illegal, but isnt in check right now.
if you were to make the pawn move it would be stalemate, so it should also be stalemate before,
not checkmate (even though king was being attacked).



# Precise Rules

These are the rules that i want to actually implement, written more formally.
These wordings may not be used ingame, as they are often needlessly complicated.

A lot of rules modify the moves a piece can do by doing += from another piece's moves.
This means that the order these rules are evaluated in is important.
This order is currently unspecified, but must be specified in the future for the game to work.
This will most likely either be a specific priority that each rule gets,
or will be based on the order in which the current active ruleset has the rules.
In the second case that would mean that the ruleset must be stored as a list of rules in
the internal game logic.

`X is lonely`: the 8 spaces around `X` are empty

- [x] for bishop X, moving X => kind(X) = rook
- [x] for rook X, moving X => kind(X) = bishop
- [x] possible_moves(pawn) += possible_moves(pawn) with y component flipped
- [ ] ~~every move has a 50% chance to do nothing~~
- [ ] the board wraps around horizontally
- [x] possible_moves(queen) += possible_moves(knight)
- [x] possible_moves(pawn) += possible_moves(knight)
- [x] for piece X Y, X takes Y => cancel take && relocate (X <-> Y)
      (legality ignores this rule)
- [x] if there exists a valid take, then all walks are illegal
- [ ] ~~promotion is random~~
- [x] knight moves are not jumping (path: moves 2 first, then 1)
- [x] possible_moves(queen) = possible_moves(king)
- [x] for pawn X, relocate X to rank 7 or 8 => promote X to king
- [x] possible_moves(pawn) += filter(possible_moves(rook), y component != 0)
- [x] for pawn X, relocate X to rank 6 or 7 or 8 => promote X to player's choice
- [x] pawn 2 forward walk no longer requires `has_moved == false`
      and is jumping and can also be done as a take and can take any color
- [x] valid_takes(queen) -= moves ending at pawns
- [x] possible_moves(bishop) += `[(1,0), (0,1), (-1,0), (0,-1)]`
- [x] possible_moves(king) = `[-2, ..., 2] x [-2, ..., 2]`
- [x] possible_moves(knight) = `[(2,2), (2,-2), (-2,2), (-2,-2)]`
- [x] possible_takes(king) = `[]`
- [x] possible_walks(knight) = everywhere;  possible_takes(knight) = []
- [x] possible_takes(rook) += possible_takes(pawn)
- [x] possible_moves(pawn) -= en_passant
- [ ] you get 2 moves in one turn but can not check or take the king(not even in in-between moves and can't move king into check either not even in in-between moves)
- [?] a death cannot be triggered on a pawn
      (should only takes not be allowed?)
- [x] possible_walks(pawn) += possible_takes(pawn)
- [ ] a pawn can do 1 free non taking moves in per turn(free: doesn't use turn move)
- [x] requirement for castle does not require king and rook to be `has_moved == false`
- [x] possible_moves(knight) += possible_walks(pawn)
- [x] for piece X, X is lonely => possible_moves(X) = []
- [x] for move (A -> B) pieces X to space Y,
      moving X to B, possibly killing Y, would make X lonely
      => the move is not valid
- [ ] taking rerolls a rule of the takers choice
- [ ] taking rerolls a rule of the victims choice
- [x] for piece X Y, value(X) == value(Y) => (X takes Y) is not valid
- [x] for piece X Y, value(X) < value(Y) && X takes Y => kill X
- [x] for piece X Y, value(X) > value(Y) && X takes Y => kill X
- [x] taking no longer requires that piece to have a different color

