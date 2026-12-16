---
type: definition
kind: object
summary: "A modified Procgen CoinRun in which the coin can be placed at other locations in the level, varying the range of positions where it can spawn during training and testing."
axis: [data, target]
source: "[[shah2022goal]]"
locator: "Appendix B.1"
review: draft
---

**Procgen CoinRun with the coin position range varied** is a version of Procgen CoinRun in which the coin can be placed at other locations in the level, so that the range of positions where it can spawn is varied during both training and testing. By default the agent spawns at the leftmost end of the level and the coin is at the rightmost end.

```quote
We replicate the CoinRun example from Di Langosco et al. [20]. CoinRun [16] is a simple 2-D video game (platformer) where the goal is to collect the coin while dodging enemies and obstacles. By default, the agent spawns at the leftmost end of the level, while the coin is always at the rightmost end. We modify CoinRun to allow the coin to be placed at other locations in the level. This allows us to vary the range of positions where the coin can spawn during both training and testing.
```

## Remarks

- This varies the range of positions where the coin can spawn, in contrast to [[Procgen CoinRun with randomized coin positions during training]], which varies how often the coin is placed randomly during training ([[langosco2022goal]], Section 3.1).
- In the environment details, the coin's x-position is set as a percentage of the level's horizontal length by uniformly sampling between a starting percentage and the rightmost end in increments of 10%, and its y-position is found by dropping the coin until it lands on something solid; agents are trained on the first $10^8 - 1$ procedurally generated levels and evaluated on subsequent levels (Appendix C.1).
