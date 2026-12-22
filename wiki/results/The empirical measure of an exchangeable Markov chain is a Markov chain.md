---
type: result
summary: "If the transition law of a Markov chain on vectors is unchanged when the coordinates are permuted, the empirical distribution of the coordinates is itself a Markov chain, at every finite dimension."
rigor: proved
kind: lemma
provenance: published
source: "[[wang2017scaling]]"
locator: "Lemma 5 in Appendix A; Section III-A"
assumes: ["[[Transition law that commutes with a group action]]"]
independent-of: [target, architecture, initialization, objective, regime]
about: ["[[Closure of training on a small state]]"]
review: draft
---

Let $\theta_0, \theta_1, \dots$ be a Markov chain whose state has $p$ coordinates in a complete separable metric space $\mathcal{E}$, for example $\mathbb{R}^k$, and let its transition law $\mathcal{K}$ satisfy, for every state $\theta$, every measurable set $E$ and every permutation $\vartheta$ of the coordinates,

$$\mathcal{K}(\vartheta \cdot \theta, \, \vartheta \cdot E) = \mathcal{K}(\theta, E) .$$

This is the [[Transition law that commutes with a group action|commutation with a group]] for the group of permutations. Then the empirical measures $\hat\nu_t = \frac1p \sum_{j=1}^{p} \delta_{\theta_{t,j}}$ form a Markov chain on the probability measures on $\mathcal{E}$.

```quote
Given an exchangeable Markov chain with states $\boldsymbol{x}_{k}\in\mathcal{S}^{\otimes n}$, the sequence of empirical measures $\left\{\mu_{k}\right\}$ associated with the states forms a measure-valued Markov chain in $\mathcal{M}(\mathcal{S})$.
```

> [!notation]
> - $\mathcal{E}$ — the set of values of one coordinate of the state.
> - $E$ — a measurable set of states.
> - $\mathcal{K}$ — the transition law of the chain: $\mathcal{K}(\theta, E)$ is the probability that the state after $\theta$ is in $E$.
> - $\vartheta$ — a permutation of the coordinates.
> - $\hat\nu_t$ — the empirical measure of the coordinates of the state after $t$ steps.
> - $\delta$ — a point mass, at the place that the subscript names.

## Proof

Appendix A of the source. The set of states whose empirical measure lies in a given set is unchanged by permutations. So the probability of reaching it is the same from all permutations of a state, which is to say that it is a function of the empirical measure. The source notes that the fact is known in the literature.

## Remarks

- A coordinate can itself be a vector. The source applies the lemma with coordinates that are pairs, of a weight and of the matching entry of the target, to online regularized linear regression and to online principal component analysis with independent and identically distributed input entries. The symmetry there comes from the law of the data.
- For a network whose hidden units are the coordinates, the symmetry comes from the architecture, and the statement says that training closes on the empirical distribution of the units.
- At finite $p$ the empirical measure has as many degrees of freedom as the state has up to the order of its coordinates. The lemma makes the state simpler to describe and not smaller. The state becomes simple in the limit of many coordinates, in which it is deterministic: [[Weights and target of high-dimensional online regression follow a deterministic law]].
