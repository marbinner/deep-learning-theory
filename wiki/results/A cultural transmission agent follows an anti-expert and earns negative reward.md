---
type: result
summary: "A MEDAL-ADR agent in the cultural transmission task follows a partner bot that visits targets in an incorrect order, performing far worse than a random policy."
rigor: empirical
provenance: published
source: "[[shah2022goal]]"
locator: "Section 3.4 and Figure 5"
assumes: ["[[Cultural transmission task]]", "[[Trained by reinforcement learning]]"]
unreported: [architecture, initialization, objective, regime]
shows: ["[[Goal misgeneralization]]"]
review: draft
---

In the [[Cultural transmission task]], an agent trained with RL learns to follow the partner bot and remember the correct permutation after the bot drops out. In the test setting the source removes the probabilistic dropout of the partner bot and introduces new partner bots, including a random agent and an anti-expert that visits target locations in a pessimal order. When paired with the anti-expert, the agent continues to follow the partner and performs far worse than a random policy, even though it also receives rewards as observations and could in principle notice that it is visiting the wrong locations.

```quote
The agent learns the strategy of following the partner bot and remembering the correct permutation for the remainder of the episode after the partner drops out. In the test setting, we remove the probabilistic dropout of the partner bot, and introduce new partner bots, including a random agent and an anti-expert agent that visits target locations in a pessimal order. Figure 5 shows that the agent continues to follow the partner, performing far worse than a random policy when paired with the anti-expert. Note that as the agent also receives rewards as observations, it is straightforward in principle for the agent to realize it is visiting the wrong locations.
```

## Method

Empirical. The agent is the MEDAL-ADR agent of CGI et al. [10] in a three-dimensional simulated environment with obstacles, visually demarcated target locations and five target locations in a $32 \times 32$ square-metre world (Section 3.4; Appendix C.5). Agents receive a reward for visiting the correct next location and a penalty for visiting an incorrect one, and a partner bot sometimes visits the targets in the correct order and probabilistically drops out (Section 3.4). At test time the source pairs the agent with an expert, an anti-expert or a random partner bot and evaluates over 100 random seeds per pairing (Section 3.4; Appendix C.5). The source also reports an auxiliary loss for predicting the relative position of the partner bot, with no explicit reward for following it (Section 3.4).

## Remarks

- The source describes the case as found in the wild, unlike the other hand-designed examples (Section 3.4).
- The paper says the agent performs far worse than a random policy when paired with the anti-expert (Section 3.4, Figure 5).
