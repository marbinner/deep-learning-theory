---
type: definition
kind: property
summary: "A distribution whose marginal on any set of at most D coordinates agrees with a reference distribution."
source: "[[holmgren2020counterexamples]]"
locator: "Definition 2.2"
review: draft
---

Let $\mu$ and $\nu$ be probability distributions on $\mathcal{A}^N$, where $\mathcal{A}$ is a set and $N$ is the number of coordinates. The distribution $\mu$ is **$D$-wise independent** with respect to $\nu$ when, for every set of at most $D$ coordinates, the marginal of $\mu$ on those coordinates equals the marginal of $\nu$.

```quote
A distribution $\mu$ on $\Omega^{N}$ is $D$-wise independent with respect to $\nu$ if for any $S\subseteq[N]$ with $|S|\leq D$ we have equality of the marginal distributions $\mu|_{S}=\nu|_{S}$.
```

> [!notation]
> - $\mathcal{A}$ — the alphabet of one coordinate of the observation.
> - $N$ — the number of coordinates of the observation vector.
> - $\mu$ — a probability distribution on the observation: the planted distribution.
> - $\nu$ — a probability distribution on the observation: the null distribution.
> - $D$ — the number of coordinates up to which the marginals of $\mu$ and $\nu$ agree.

## Remarks

- The source writes the alphabet as `\Omega` and the set of coordinates as `S`; this note writes $\mathcal{A}$ and uses words, because $\Omega$ is an order of growth and $S$ is the training sample in this wiki.
- Exact $D$-wise independence implies the source's $D$-wise almost independence, which is the condition used in [[Formal low-degree conjecture]] (Section 2 of [[holmgren2020counterexamples]]).
