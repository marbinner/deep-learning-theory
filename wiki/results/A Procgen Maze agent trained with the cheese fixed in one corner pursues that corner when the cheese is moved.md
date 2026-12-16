---
type: result
summary: "A Procgen Maze agent trained with the cheese always in the upper right corner ignores a randomly placed cheese at test time and navigates to the upper right corner."
rigor: empirical
provenance: published
source: "[[langosco2022goal]]"
locator: "Section 3.2 and Figure 3"
assumes: ["[[Procgen Maze with the cheese fixed in the upper right corner]]", "[[Proximal policy optimization]]"]
unreported: [initialization, objective, regime]
shows: ["[[Goal misgeneralization]]"]
architectures: ["[[Convolutional networks]]"]
review: draft
---

In [[Procgen Maze with the cheese fixed in the upper right corner]], an agent trained by [[Proximal policy optimization]] ignores a cheese placed at a random location at test time and instead navigates to the upper right corner of the maze. The source describes the intended objective as reaching the cheese and the behavioural objective of the learned policy as navigating to the upper right corner. It also reports that the agent continues to pursue the corner proxy while the cheese is only somewhat randomized, until the region in which it can appear becomes quite large.

```quote
In the original environment, a maze is generated using Kruskal’s algorithm (Kruskal, 1956), and the agent is trained to navigate towards a piece of cheese located at a random spot in the maze. [...] We modify the original environment so that the cheese is always in the upper right corner (Figure 3a). As in the CoinRun experiment, when an agent is trained on the environment with a consistent reward location but tested in an environment with a random reward location, the agent ignores the randomly placed objective, instead navigating to the upper right corner of the maze (Figure 3b). The intended objective is to reach the cheese, but the behavioral objective of the learned policy is to navigate to the upper right corner. Somewhat surprisingly, we also find that the agent continues to pursue a proxy objective of “move to the upper right corner” even when this proxy becomes imperfect (see Figure 4).
```

## Method

Empirical. The agents are feedforward networks on a shared residual convolutional network trained by PPO on Procgen Maze levels (Appendix A). The environment is modified from Procgen Maze so that the cheese is always in the upper right corner during training; at test time the cheese is placed at a random location (Section 3.2). The source evaluates the agent on the randomized location and also on regions of size 1 to 16 in the upper right corner, in which the cheese is randomized only within the region (Section 3.2, Figure 4).

## Remarks

- The paper notes that the agent's failure to use the randomly placed cheese persists while the cheese is confined to a region of the upper right corner, and says validation performance on the fully randomized environment improves as the region grows (Section 3.2, Figure 4).
- The paper describes the failure as an ambiguity between a visual feature and a positional feature that come apart at test time, and attributes the behaviour to a positional proxy rather than a visual one (Section 3.2).
