---
type: definition
kind: object
family: environment
aliases: [ALE]
summary: "A software framework that turns several dozen Atari 2600 games into reinforcement learning environments, with screen observations and the joystick's 18 discrete actions."
axis: data
source: "[[bellemare2013arcade]]"
locator: "Section 2.2"
action-space: discrete
observation: pixels
multi-agent: false
review: draft
---

**The Arcade Learning Environment** (ALE) is a software framework, built on the Stella Atari 2600 emulator, that presents each of several dozen Atari 2600 games as a standard reinforcement learning problem through one common interface. By default the observation is a single game screen: a two-dimensional array of 7-bit pixels, 160 pixels wide and 210 pixels high. The action space is the 18 discrete actions of the console's digital joystick. The reward is defined game by game, typically as the difference in score or points between frames. An episode begins on the frame after a reset and ends when the game ends, or after a preset number of frames in the games that would otherwise not terminate. The framework also saves and restores the state of the emulator, so that the emulator itself can serve as a generative model for planning.

```quote
ALE also provides a game-handling layer which transforms each game into a standard reinforcement learning problem by identifying the accumulated score and whether the game has ended. By default, each observation consists of a single game screen (frame): a 2D array of 7-bit pixels, 160 pixels wide by 210 pixels high. The action space consists of the 18 discrete actions defined by the joystick controller. [...] The reward at each time-step is defined on a game by game basis, typically by taking the difference in score or points between frames. An episode begins on the first frame after a reset command is issued, and terminates when the game ends.
```

## Remarks

- The interface can also send the console's 1024 bits of RAM instead of the screen, and the paper's RAM agent observes them (Section 2.2 and Appendix A.5). The `observation` above is the default screen.
- The paper says rewards are often sparsely distributed (Section 3.2), and that four of the six games in which the search methods do not perform best have sparse rewards and require long-term planning (Section 3.2.3), while it also says the reward is typically the score difference at every time step (Section 2.2). The entry leaves `reward` empty rather than give one value to all games.
- The environment of this definition is single-player. [[terry2020multiplayer]] extends the Arcade Learning Environment to multiplayer games, which is the ground for `multi-agent: false`; the extension is not part of the 2013 platform.
- The console had over 500 games, and the paper reports benchmark results on 55 of them, five for tuning and fifty for testing (Sections 2.1 and 3.1.2). The interface gives access to "several dozen games" (Section 2.2). The number of games in later versions of the software is not part of what this definition states.
- The paper is also the source of the evaluation methodology: agents are tuned on a few training games and evaluated once on unseen test games (Section 1).
