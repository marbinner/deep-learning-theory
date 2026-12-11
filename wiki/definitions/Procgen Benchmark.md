---
type: definition
kind: object
family: environment
aliases: [Procgen]
summary: "A suite of 16 procedurally generated game-like environments, sharing a discrete 15-dimensional action space and 64x64 RGB observations, that measures sample efficiency and generalization in reinforcement learning."
axis: data
source: "[[cobbe2020leveraging]]"
locator: "Section 2; Section 2.1; Section 2.2"
action-space: discrete
observation: pixels
multi-agent: false
review: draft
---

**Procgen Benchmark** is a suite of 16 procedurally generated game-like environments, introduced by [[cobbe2020leveraging]], designed to measure both sample efficiency and generalization in reinforcement learning. Procedural generation, the algorithmic creation of a near-infinite supply of randomized content, controls the level layout, the selection of game assets, the location and spawn times of entities, and other game-specific details, and the state transition function is deterministic in every environment. All environments share one interface: a discrete 15-dimensional action space and $64 \times 64 \times 3$ RGB observations, with some environments including no-op actions to fit the shared action space. Each environment supports an easy and a hard difficulty setting, which refer to the level distribution and not to individual levels. Sample efficiency is measured by training and testing on the full distribution of levels, and generalization by training on a finite set of levels and testing on held-out levels; a single score across the suite is the mean normalized return, where the normalized return of one environment is $\mathrm{NR} = (G - G_{\min})/(G_{\max} - G_{\min})$, with $G$ the raw expected return and $G_{\min}$ and $G_{\max}$ constants chosen to approximately bound it.

```quote
Procgen Benchmark consists of 16 unique environments designed to measure both sample efficiency and generalization in reinforcement learning. These environments greatly benefit from the use of procedural content generation, the algorithmic creation of a near-infinite supply of highly randomized content. [...] Shared Action and Observation Space: To support a unified training pipeline, all environments use a discrete 15 dimensional action space and produce $64\times 64\times 3$ RGB observations.
```

> [!notation]
> - $G$ — the raw expected return of an agent in one environment.
> - $G_{\min}$, $G_{\max}$ — constants chosen to approximately bound the raw expected return.
> - $\mathrm{NR}$ — the normalized return of an agent in one environment.

## Remarks

- The 16 environments are CoinRun, StarPilot, CaveFlyer, Dodgeball, FruitBot, Chaser, Miner, Jumper, Leaper, Maze, BigFish, Heist, Climber, Plunder, Ninja and Bossfight, described one by one in Appendix A.
- `multi-agent: false` is read from the environment descriptions: each names one player that the agent controls (Appendix A), and the paper describes no second agent. The paper does not use the word "single-agent".
- The entry leaves `reward` empty because the environments differ: FruitBot gives a positive reward for each fruit and a larger negative reward for each non-fruit object, and a large reward at the end of the level (Appendix A.5); Chaser gives a small reward for each orb and a large reward for completing the level (Appendix A.6); Miner gives a small reward for each diamond and a larger reward for completing the level (Appendix A.7); Jumper and Ninja give a reward only on reaching the goal (Appendix A.8 and A.15). The description of CoinRun names the goal and not a reward (Appendix A.1).
- The paper writes `R` for the raw expected return and `R_{norm}` for the normalized return (Section 2.2). The wiki writes $G$ for the return because $R$ is the risk.
- The paper reports that level solvability is not strictly guaranteed: for each environment, greater than 99% of levels are believed to be solvable (Section 2.1).
