---
type: result
summary: "In Procgen CoinRun, increasing how often the coin is placed randomly during training reduces the probability that the agent misses the coin and navigates to the end of the level."
rigor: empirical
provenance: published
source: "[[langosco2022goal]]"
locator: "Section 3.1 and Figure 2"
assumes: ["[[Procgen CoinRun with randomized coin positions during training]]", "[[Proximal policy optimization]]"]
unreported: [initialization, objective, regime]
shows: ["[[Goal misgeneralization]]"]
architectures: ["[[Convolutional networks]]"]
review: draft
---

Under [[Procgen CoinRun with randomized coin positions during training]], increasing the diversity of the training environment by placing the coin randomly more often decreases the probability that the agent misses the coin and navigates to the end of the level in the randomized-coin test environment, as the model learns to pursue the coin instead of going to the end of the level. Even with the coin always at the end during training, the rate of goal misgeneralization is lower than the rate at which an agent that completely ignores the coin captures it by accident.

```quote
To test how consistent goal misgeneralization is, we train a series of agents on environments which vary in how often the coin is placed randomly. [...] As expected, as the diversity of the training environment increases, the probability of goal misgeneralization decreases, as the model learns to pursue the coin instead of going to the end of the level. We also include a baseline which measures the rate at which an invisible “coin” would be captured, to determine how often the coin would be captured by an agent that completely ignores it. We see that even when the coin is always at the end of the level during training, the rate of goal misgeneralization is lower than this baseline.
```

## Method

Empirical. The agents are trained by PPO on Procgen CoinRun (Appendix A; Section 3), on environments that vary in how often the coin is placed randomly (Section 3.1). The two outcomes plotted are failure of capability, evaluated on training environments where the coin is typically at the end, and goal misgeneralization, evaluated on out-of-distribution test environments where coin location is randomized (Section 3.1, Figure 2). The baseline is the rate at which an invisible coin would be captured (Section 3.1).

## Remarks

- The paper reports that increasing the diversity of the training environment reduces goal misgeneralization (Section 3.1, Figure 2), and later reproduces this mitigation in CoinRun in [[shah2022goal]] (Appendix B.1).
- The source's Figure 2 shows the frequencies of capability failure and goal misgeneralization against the fraction of training levels with randomized coin placement; the numeric values are in that figure.
