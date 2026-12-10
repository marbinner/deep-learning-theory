---
type: assumption
summary: The Atari agents use A2C with a pure convolutional policy and the RMSProp optimizer.
axis: algorithm
source: "[[mccandlish2018empirical]]"
locator: "Appendix A.4.2"
review: draft
---

The Atari agents are trained with A2C, an [[Advantage actor-critic|advantage actor-critic]] method, with a pure convolutional policy, and with the RMSProp optimizer.

```quote
For Atari, we use A2C [MBM+16] with a pure convolutional policy, adapted from OpenAI Baselines [DHK+17]. We train using RMSProp with $\alpha=0.99$ and $\epsilon=10^{-5}$.
```

## Remarks

- The batch size is varied by varying the number of environments running in parallel, not by changing the length of a rollout (Appendix A.4.2).
