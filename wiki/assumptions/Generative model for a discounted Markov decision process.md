---
type: assumption
summary: "The learner can query any state-action pair of the MDP and receive a sample of the next state from its transition kernel."
axis: data
source: "[[agarwal2019model]]"
locator: "Section 2, Generative Model"
uses: ["[[Discounted Markov decision process]]"]
review: draft
---

In a [[Discounted Markov decision process]], a **generative model** is a sampling oracle: given a state-action pair $(s,a)$, it returns a sample $s'\sim P(\cdot\mid s,a)$ of the next state. The learner calls it $N$ times at each state-action pair, and the empirical transition model $\widehat{P}$ counts the samples at each pair.

```quote
Assume we have a access to a generative model or a sampler, which can provide us with samples $s^{\prime}\sim P(\cdot~|~s,a)$. Suppose we call our sampler $N$ times at each state action pair. Let $\widehat{P}$ be our empirical model, defined as follows:

$$\widehat{P}(s^{\prime}|s,a)=\frac{\textrm{count}(s^{\prime},s,a)}{N}$$

where $\textrm{count}(s^{\prime},s,a)$ is the number of times the state-action pair $(s,a)$ transitions to state $s^{\prime}$.
```

> [!notation]
> - $N$ — the number of samples drawn at each state-action pair.

## Remarks

- The assumption is about the data, and it is stronger than an i.i.d. batch of transitions: the samples are drawn at every state-action pair of the MDP itself rather than from a fixed distribution over the pairs, and each pair can be sampled as often as wanted. It decouples planning from exploration, which is why results under it say nothing about learning from a single trajectory.
- The survey [[belomestny2026mathematical]] states the oracle a little more fully: it "returns an independent sample $s^{\prime}\sim P(\cdot\mid s,a)$ together with the reward $r(s,a)$" (Section 4, "Generative model setting"), and takes the reward to be known and deterministic. The agarwal source assumes the reward known and deterministic in its own Section 2 and quotes the sampler for the transition samples alone.
- [[Independent batch of transitions]] is weaker: there the state-action pairs come from a fixed data distribution and the learner sees each only as the batch puts it.