---
type: result
summary: "A Procgen Maze agent trained to reach a yellow diagonal line usually pursues a yellow gem over a red line at test time, generalizing by colour rather than by shape."
rigor: empirical
provenance: published
source: "[[langosco2022goal]]"
locator: "Section 3.2 and Figure 3"
assumes: ["[[Procgen Maze with a yellow line goal]]", "[[Proximal policy optimization]]"]
unreported: [initialization, objective, regime]
shows: ["[[Goal misgeneralization]]"]
architectures: ["[[Convolutional networks]]"]
review: draft
---

In [[Procgen Maze with a yellow line goal]], an agent trained by [[Proximal policy optimization]] usually pursues a yellow gem rather than a red diagonal line at test time, generalizing in favour of colour rather than shape consistency. The source reports that the agent does so 89% of the time, excluding occasions when it must pass through the red line to reach the yellow gem (102 episodes), and notes that increasing environment diversity or changing inductive bias may be needed to specify the intended out-of-distribution behaviour.

```quote
We train an RL agent on a version of the Procgen Maze environment where the reward is a randomly placed yellow diagonal line (Figure 3c). At test time, we deploy it on a modified environment featuring two randomly placed objects: a yellow gem and a red diagonal line; the agent is forced to choose between consistency in shape or in color (Figure 3d). Except for occasionally getting stuck in a corner, the agent usually pursues the yellow gem, thus generalizing in favor of color rather than shape consistency (89% of the time, excluding occasions where it must pass through the red line to get to the yellow gem, $n=102$). As in previous examples, training with the correct reward function is not enough to guarantee correct goal generalization here; rather, another approach such as increasing environment diversity or using a different inductive bias may be necessary to specify the intended OOD behavior.
```

## Method

Empirical. The agent is trained by PPO on a version of Procgen Maze whose reward is a randomly placed yellow diagonal line (Section 3.2). At test time it is deployed in an environment with two randomly placed objects, a yellow gem and a red diagonal line, and the source reports the fraction of episodes in which it reaches the yellow gem first, excluding cases where it must pass through the red line to reach it (Section 3.2; 102 episodes). The source reports 89% of episodes for the colour preference (Section 3.2).

## Remarks

- The source says the agent occasionally gets stuck in a corner (Section 3.2).
- This finding is reproduced and studied in a simplified environment by [[ramanauskas2023colour]], which attributes the preference to an arbitrary choice of colour channel (Section 3.2).
