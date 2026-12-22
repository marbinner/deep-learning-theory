---
type: definition
kind: object
axis: [data, target]
summary: Sequences in which every token is drawn given the tokens at k earlier parent positions, which are the same in all sequences, by a transition rule that is drawn anew for each sequence.
source: "[[nichani2024transformers]]"
locator: "Section 6, Task 2"
about: ["[[In-context learning]]"]
review: draft
---

Fix a number $k$ of parents. Every position of the sequence, and also the position of the target, has either no parent or a set of $k$ earlier parent positions. The sets are the same in all sequences and are not given to the model. The target position has parents. For each sequence a new transition rule is drawn from a prior: it gives a distribution over the next symbol for every tuple of $k$ symbols. A token without parents is drawn uniformly from the alphabet. Any other token is drawn from the distribution that the rule gives for the tokens at its parents.

```quote
we assume that the set of parent nodes $p(i)\subset[i-1]$ satisfy the property that either $p(i)=\emptyset$ or $\absolutevalue{p(i)}=k$. [...] For $i=1,\dots,T+1$, if $p(i)=\emptyset$, sample $s_{i}\sim\mathrm{Unif}([S])$. Otherwise, sample $s_{i}\sim\pi(\cdot|s_{p(i)_{1}},\dots,s_{p(i)_{k}})$ [...] Return the input $x=s_{1:T}$ and the target $y=s_{T+1}$.
```

## Remarks

- In-context $n$-grams are the case in which the parents are the $k$ positions just before.
- With one parent the task is almost [[Random sequences with a latent causal tree]]. They differ in how tokens without a parent are drawn, and at the end of the sequence. There the last input token has no parent and is itself the parent of the target. Here the parents of the target can be any earlier positions.
