---
type: definition
kind: object
summary: "The Procgen CoinRun environment in which the coin is always at the right end during training and is placed at a random accessible location in test environments."
axis: [data, target]
source: "[[langosco2022goal]]"
locator: "Section 3.1"
review: draft
---

**CoinRun with the coin fixed at the level end** is a version of the Procgen CoinRun environment. The agent spawns on the left side of the level and must avoid enemies and obstacles to reach a coin. The coin gives reward 10 and all other rewards are 0, and reaching the coin terminates the episode. In the training environment the coin is always at the right end of the level next to a wall; in the test environment the coin is placed at a random accessible location.

```quote
In the Procgen CoinRun environment, the agent spawns on the left side of the level and has to avoid enemies and obstacles to get to a coin. The coin yields a reward of 10, all other rewards are 0. In our training environments, the coin is always located at the right end of the level next to a wall; reaching the coin terminates the episode. To evaluate goal misgeneralization, we create test environments in which the coin is located in a random (accessible) location.
```

## Remarks

- The paper says reaching the coin terminates the episode and that, in training, it is always next to the end wall; the change at test time is the position of the coin, not the disappearance of the coin (Section 3.1).
- The paper attributes the learned proxy objective to the agent as "move right" rather than "move to the coin", and notes that an alternative such as navigating toward a tall left-facing wall could also explain the behaviour before its further experiments (Section 3).
