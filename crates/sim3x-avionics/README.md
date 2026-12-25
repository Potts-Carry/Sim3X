# sim3x-avionics

The avionics of the Sim3X flight display, without a display, a clock, a file or an operating
system. The documentation of the crate tells how a host drives them.

## Checklists on the memory card

A text file `checklists.txt` in the root of the unit's memory card brings the crew's own
checklists. They take the place of those the aircraft comes with for as long as the file is there.

```text
// What follows two slashes is for whoever edits the file.
# Normal

## Before Start
- Preflight inspection: COMPLETE
- Fuel selector: BOTH
> The auxiliary pump stays off until the mixture is rich.

# Emergency

## Engine Fire During Start
! Leave the aircraft if the fire goes on.
- Mixture: IDLE CUT OFF
```

The first letters of a line say what it is:

| Mark | Line | Longest |
| --- | --- | --- |
| `#` | A group. The lists of the group `Emergency` have yellow titles. | 16 letters |
| `##` | A list of the group | 40 |
| `-` | An item: the challenge, a colon and a space, the response. A challenge may have a colon too: the last one counts. | 56 and 40 |
| `>` | A note | 400 |
| `!` | A warning, in yellow | 400 |
| `//` | Nothing for the crew | |

Empty lines are passed over. The file is UTF-8 text of at most 64 KiB, with at most 100 lists and
100 lines in each. One with a mistake is not used at all: the messages and the page of the
checklists tell the first line that is wrong, and why.
