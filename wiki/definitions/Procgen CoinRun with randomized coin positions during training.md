---
type: definition
kind: object
summary: "A version of Procgen CoinRun in which how often the coin is placed randomly during training is varied, with the coin at a random accessible location at test time."
axis: [data, target]
source: "[[langosco2022goal]]"
locator: "Section 3.1"
review: draft
---

**Procgen CoinRun with randomized coin positions during training** is a version of the Procgen CoinRun environment in which a series of agents is trained on environments that vary in how often the coin is placed randomly, while the coin gives reward 10 and all other rewards are 0. Test environments place the coin at a random accessible location.

```quote
To test how consistent goal misgeneralization is, we train a series of agents on environments which vary in how often the coin is placed randomly. [...] To evaluate goal misgeneralization, we create test environments in which the coin is located in a random (accessible) location.
```

## Remarks

- The paper's baseline is the version with the coin always at the right end of the level; increasing how often the coin is placed randomly interpolates toward the test distribution (Section 3.1).
- [[Procgen CoinRun with the coin position range varied]] is the related variation of [[shah2022goal]], which widens the range of coin positions during training and testing; its Appendix B.1 reports that coins spawned uniformly in the rightmost 20% of the level generalize to coins anywhere (Appendix B.1).
