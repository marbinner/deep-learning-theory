---
type: assumption
summary: The Dota agents use an asynchronous version of PPO.
axis: algorithm
source: "[[mccandlish2018empirical]]"
locator: "Appendix A.4.2"
review: draft
---

The Dota agents are trained with an asynchronous version of PPO, the [[Proximal policy optimization]] algorithm.

```quote
As described in [BCD+18] for Dota an asynchronous version of PPO [SWD+17] was used.
```

## Remarks

- The source measures the skill of an agent with the TrueSkill metric, on a scale on which 50 is roughly the level of the best semi-professional players (Appendix A.4.2).
