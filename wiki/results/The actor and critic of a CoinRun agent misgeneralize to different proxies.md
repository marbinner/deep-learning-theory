---
type: result
summary: "In CoinRun, the actor of a trained agent pursues a move-right proxy and passes through a permeable end wall, while the critic assigns highest value to states just left of the wall."
rigor: empirical
provenance: published
source: "[[langosco2022goal]]"
locator: "Section 3.4 and Figure 7"
assumes: ["[[CoinRun with the coin fixed at the level end]]", "[[Proximal policy optimization]]"]
unreported: [initialization, objective, regime]
shows: ["[[Goal misgeneralization]]"]
architectures: ["[[Convolutional networks]]"]
review: draft
---

In [[CoinRun with the coin fixed at the level end]], the actor and the critic of an agent trained by [[Proximal policy optimization]] both misgeneralize but to different proxies. The actor navigates as far right as possible even when this means moving past a wall, whereas the critic assigns highest value to states in which the agent touches a wall before passing it. When the source deploys the agent in an environment with a permeable end wall, the agent passes through the wall every time it reaches it (114 episodes), indicating that the policy pursues a move-right proxy rather than the critic's move-to-the-wall proxy or the intended move-to-the-coin objective.

```quote
Here we show that the behavior of the actor and the output of the critic are in fact inconsistent: the actor navigates as far right as possible even when this involves moving past a wall, whereas the critic assigns highest value to states in which the agent is touching a wall before having moved past it. We deploy the agent in an environment with a permeable end wall. If the actor generalized consistently with respect to the critic, it should stay at the wall, or return to it upon passing through it. Instead, whenever the agent reaches the end wall it continues moving right and passes through the wall $100\%$ of the time ($n=114$) (Figure 7). This indicates that the policy pursues a “move right” proxy objective, rather than the “move to the wall” proxy objective of the critic, or the intended “move to the coin” objective. In other words, the actor learns a “non-robust proxy of a non-robust proxy”. Its failure to match the critic’s proxy objective is another source of and example of goal misgeneralization.
```

## Method

Empirical. The agent is the CoinRun agent of [[langosco2022goal]] trained by PPO (Section 3.1; Appendix A). The source compares the actor's behaviour with the critic's value output and deploys the agent in a modified environment with a permeable end wall; whenever the agent reaches the end wall it continues moving right and passes through it, which happens in all 114 episodes in which it reaches the wall (Section 3.4, Figure 7). The source also computes attribution maps of the value output with respect to the observation, which highlight the end wall at least as much as the coin (Section 3.4 and Appendix D).

## Remarks

- The source says the critic's value is much higher at the end of the level than elsewhere and that the presence of the coin makes no discernible difference, and that attribution maps highlight the end wall at least as much as the coin (Section 3.4).
- The source says the actor's failure to match the critic's proxy is itself another source and example of goal misgeneralization (Section 3.4).
