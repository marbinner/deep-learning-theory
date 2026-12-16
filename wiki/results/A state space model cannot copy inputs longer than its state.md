---
type: result
summary: "A generalized state space model whose state holds fewer bits than a string cannot copy that string: its error on the uniform copy task is above one half."
rigor: proved
kind: theorem
provenance: published
source: "[[jelassi2024repeat]]"
locator: "Theorem 2.7 and Corollary 2.8"
assumes: ["[[Generalized state space model]]", "[[Copy task]]"]
independent-of: [initialization, objective, algorithm, regime]
about: ["[[Expressivity of state space models]]", "[[Memory for selective recall]]"]
review: draft
---

Let a [[generalized state space model]] have a state space $\mathcal{S}$, and let the [[copy task]] draw strings uniformly from a dictionary of $D$ tokens. Fix the model and the dictionary: then for every string length $T$ the error of the model on the copy distribution of strings of length $T$ is greater than

$$1 - \lvert \mathcal{S} \rvert \, D^{-T} .$$

In particular, if the state holds fewer than $T \log D - 1$ bits, the error is greater than one half.

```quote
Fix some GSSM $H$ over state space ${\mathcal{S}}$. Then, for all $L$, for the uniform copy distribution ${\mathcal{D}}_{L}$, the model $H$ has error $\mathrm{err}_{{\mathcal{D}}_{L}}(H)>1-\frac{\left\lvert{\mathcal{S}}\right\rvert}{D^{L}}$.
```

> [!notation]
> - $D$ — the number of tokens in the dictionary, without the two special tokens.
> - $\mathcal{S}$ — the finite set of states of the model.

## Proof

In the source, Section 2.3. A model that copies a string must reach a different state after each string, because the output that follows is determined by the state alone; there are $D$ to the power $T$ strings and $\lvert \mathcal{S} \rvert$ states, so at most that fraction of the strings can be copied, and the error is at least the rest.

## Remarks

- The bound is on the input-dependent memory of the model. The number of parameters and the run time of the state update are not restricted, which only strengthens the result (Remark 2.1). The quantifiers of the theorem fix the model and the dictionary, and range over all lengths; the dictionary is the source's, of $D$ tokens without the two special ones.
- The matching positive result is a depth-2 transformer whose dimension grows with the n-gram length and with the logarithm of the alphabet size, and which copies strings of length up to the alphabet size to the power of the n-gram length with error below the probability of a repeated n-gram (Theorem 2.3); its dimension grows with the length, so it is not a fixed-size model either.
- The theorem is about representational capacity at a fixed length; it does not say how a model trained on shorter strings behaves on longer ones.
