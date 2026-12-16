---
type: definition
kind: quantity
summary: A divergence between two input distributions measured by the largest difference of their probabilities of a set that a hypothesis in a class labels one.
source: "[[Ben-David et al. 2010]]"
locator: "Definition 1"
review: draft
---

For a hypothesis class $\mathcal{F}$ on the input space and two distributions $\mathcal{D}$ and $\mathcal{D}'$ over it, the **$\mathcal{F}$-divergence** between the distributions is

$$\Delta_{\mathcal{F}}(\mathcal{D}, \mathcal{D}') = 2 \sup_{h \in \mathcal{F}} \bigl\lvert \mathbb{P}_{x \sim \mathcal{D}}[h(x) = 1] - \mathbb{P}_{x \sim \mathcal{D}'}[h(x) = 1] \bigr\rvert .$$

For the symmetric-difference class $\mathcal{F} \Delta \mathcal{F}$, whose functions are the disagreements $x \mapsto h(x) \oplus h'(x)$ of two hypotheses $h, h' \in \mathcal{F}$, we write $\Delta_{\mathcal{F} \Delta \mathcal{F}}$ for the same quantity. The source calls $\Delta_{\mathcal{F}}$ the $\mathcal{H}$-divergence.

```quote
Definition 1 (Based on Kifer et al. 2004) Given a domain $X$ with $D$ and $D'$ probability distributions over $X$, let $H$ be a hypothesis class on $X$ and denote by $I(h)$ the set for which $h \in H$ is the characteristic function; that is, $x \in I(h) \Leftrightarrow h(x) = 1$. The $H$-divergence between $D$ and $D'$ is $d_H(D, D') = 2 \sup_{h \in H} |\mathbb{P}_D[I(h)] - \mathbb{P}_{D'}[I(h)]|$.
```

> [!notation]
> - $\Delta_{\mathcal{F}}$ — the $\mathcal{F}$-divergence between two distributions: twice the largest difference in the probability that a hypothesis of the class labels one.
> - $h$ — a hypothesis in the class $\mathcal{F}$.

## Remarks

- The source writes the class as `H`, the divergence as `d_H(D, D')` and the set where $h$ equals one as `I(h)`. Here the class is $\mathcal{F}$ and the divergence is $\Delta_{\mathcal{F}}$, because the wiki reserves $\mathcal{H}$ for a reproducing kernel Hilbert space and $d$ for the input dimension. The probability that `I(h)` occurs equals the probability that $h(x) = 1$.
- The symmetric difference class $\mathcal{F} \Delta \mathcal{F}$ contains the indicators of the sets on which two hypotheses disagree; the divergence $\Delta_{\mathcal{F} \Delta \mathcal{F}}$ bounds, for any two hypotheses $h, h' \in \mathcal{F}$, the difference between their source and target disagreement errors.
