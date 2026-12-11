---
type: definition
kind: object
family: environment
aliases: [NLE]
summary: "A turn-based Gym environment around the game NetHack, with a symbolic observation of the dungeon, 93 discrete actions and a suite of tasks."
axis: data
source: "[[kuttler2020nethack]]"
locator: "Section 2.2"
action-space: discrete
observation: mixed
multi-agent: false
reward:
review: draft
---

**The NetHack Learning Environment** (NLE) is a turn-based reinforcement learning environment: a Gym interface around the procedurally generated, stochastic terminal game NetHack 3.6.6, the 36th public release of the game, which leaves the game's dynamics unchanged and adds control over the random number generator and access to the game's internal state. By default an observation holds the dungeon map as arrays of glyph identifiers, ASCII characters, colours and highlighting, a vector of 25 character statistics such as the hero's position, health and depth, the current game message, and padded arrays of the hero's inventory. The action space is discrete, with 93 actions: 77 commands and 16 compass directions, eight one-step and eight move-far. NLE ships a suite of tasks with their own reward functions, among them reaching the staircase down, eating, collecting gold, maximising the in-game score and finding the Oracle.

```quote
The NetHack Learning Environment (NLE) is built on NetHack 3.6.6, the 36th public release of NetHack, which was released on March 8th, 2020 and is the latest available version of the game at the time of publication of this paper. NLE is designed to provide a common, turn-based (i.e., synchronous) RL interface around the standard terminal interface of NetHack. We use the game as-is as the backend for our NLE environment, leaving the game dynamics unchanged. [...] By default, the observation space consists of the elements glyphs, chars, colors, specials, blstats, message, inv_glyphs, inv_strs, inv_letters, as well as inv_oclasses. [...] The environment has 93 available actions, corresponding to all the actions a human player can take in NetHack. More precisely, the action space is composed of 77 command actions and 16 movement actions.
```

## Remarks

- The paper gives two counts of the actions. Section 2.2 says the environment has 93 actions, 77 command and 16 movement actions, while Appendix C says it pre-defines 98 actions, 16 compass directions and 82 command actions. The catalogue property `action-space` records only that the space is discrete, and this note records both counts rather than choose one.
- `observation` is `mixed` because the default observation is not pixels but a symbolic dungeon map and a statistics vector together with the current message and the inventory descriptions, which are text. Section 2.5 calls it a "multi-modal observation". Appendix B gives the arrays and their shapes: the map tensors are $21 \times 79$, `blstats` has length 25, the message is a padded byte vector of length 256, and the inventory arrays have length 55. Section 2.5 describes the statistics vector as 21-dimensional, while Appendix B gives it length 25; this note takes the count from Appendix B, which is the section on the observation space. The baseline model of Section 2.5 learns an embedding for each of the 5991 possible glyphs, which is why the observation is symbolic.
- `reward` is left empty because the environment's reward is defined by the task and the released tasks differ. In Appendix E the staircase, pet and Oracle tasks give a reward once, of 100, 100 and 1000, while the eat, gold, scout and score tasks give the increase of nutrition, the gold collected, one per newly seen tile and the increase of the in-game score. The paper calls the environment one "in which reward is sparse" in its discussion of broader impact (Section 6), and calls gold a "relatively sparse reward signal" (Section 3), but the suite as a whole is not one or the other.
- The environment is single-player: the abstract calls NetHack a "single-player terminal-based roguelike game", and Section 2.1 describes one hero.
- NLE is open source, and the paper gives the repository address, https://github.com/facebookresearch/nle (Section 2.2).
- The game is procedurally generated and stochastic, and an episode of the full game is long: the paper reports that successful expert episodes usually last tens of thousands of turns and average successful runs hundreds of thousands (Section 2.1).
