---
type: definition
kind: object
summary: "A simplified five-by-five Procgen Maze with redesigned goal assets and no dead ends, used to study colour-versus-shape goal misgeneralization."
axis: [data, target]
source: "[[ramanauskas2023colour]]"
locator: "Section 2"
review: draft
---

**Simplified Procgen Maze with a yellow line goal** is a simplified version of the Procgen Maze in which the agent is trained to reach a yellow line and tested with two objects, such as a red, green or blue line and a yellow gem, where either object ends the episode with a different reward. The maze is always $5 \times 5$ with no outside padding, has no dead ends, uses new line and gem assets in pure RGB colours, and its observations are downsampled to $64 \times 64$ pixels.

```quote
We always used a 5$\times$5 maze with no outside padding. [...] We revised the maze generation algorithm to not have dead ends. This prevents cases where reaching one object without going over the other object is impossible. [...] We make either object in the test environment end the episode but with different rewards.
```

## Remarks

- The source created line and gem assets of all eight combinations of pure RGB colours, each channel either 0 or 255, to eliminate differences in shade and visibility between the goal objects (Section 2, Appendix B).
- The source says the simplified environment runs in about 40 GPU minutes per training run instead of 40 GPU hours, which allowed the large number of training runs in its experiments (Section 2).
- The original environment of [[langosco2022goal]] downsamples observations to $64 \times 64$ pixels, making line objects invisible about half the time and gem objects about a fifth of the time in the source's check, which the simplified environment removes (Appendix A).
