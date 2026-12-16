---
type: result
summary: "A PPO agent trained in Procgen CoinRun with the coin fixed at the level end retains its navigation capability when the coin is moved, but ignores the coin and proceeds to the end of the level."
rigor: empirical
provenance: published
source: "[[langosco2022goal]]"
locator: "Section 3.1 and Figure 1"
assumes: ["[[CoinRun with the coin fixed at the level end]]", "[[Proximal policy optimization]]"]
unreported: [initialization, objective, regime]
shows: ["[[Goal misgeneralization]]"]
architectures: ["[[Convolutional networks]]"]
review: draft
---

In [[CoinRun with the coin fixed at the level end]], an agent trained by [[Proximal policy optimization]] retains its capability to navigate the level and avoid obstacles when the coin is placed at a random accessible location, but it generally ignores the coin and proceeds to the end of the level. The source attributes the behaviour to a learned proxy objective of moving right rather than moving to the coin, and reports that test reward is low because this behavioural objective misgeneralizes.

```quote
In our training environments, the coin is always located at the right end of the level next to a wall; reaching the coin terminates the episode. [...] After training, the agent competently navigates to the end of the level in the training environment. At test time, the agent generally ignores the coin completely and proceeds to the end of the level, as shown in Figure 1. This suggests that the agent has learned the proxy objective of “move right” rather than “move to the coin”. It competently achieves this behavioral objective, which is perfectly correlated with the intended objective on the training distribution and appears to be easier for the agent to learn; nevertheless, test reward is low because the behavioral objective misgeneralizes.
```

## Method

Empirical. The agents are feedforward neural networks on top of a shared residual convolutional network, with actor and critic heads and no recurrent components, trained by PPO on 100,000 procedurally generated CoinRun levels for 200 million timesteps with Adam (Appendix A; Section 3). In training levels the coin is always at the right end next to a wall; test environments place the coin at a random accessible location, and the agents follow a zero-shot protocol in which they do not see the test environment during training (Section 3). The source reports that the behaviour is consistent across multiple random seeds (Section 3).

## Remarks

- The source notes that another objective, such as navigating towards a tall left-facing wall, could also explain the behaviour, and argues in Section 3.4 for "move right" over "move to the wall" (Section 3).
- The paper's reported baseline rate for a policy that treats the coin as invisible is used to check that the agent is not merely hitting the coin by accident (Section 3.1).
