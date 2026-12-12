---
type: definition
kind: object
summary: "The task of recovering the set of relevant bits from samples whose label is the parity of that set, with inputs uniform on the Boolean cube."
axis: [data, target]
source: "[[barak2022hidden]]"
locator: "Section 2"
review: draft
---

The **$(d,k)$-sparse parity learning problem** is the task of recovering a set $J \subseteq [d]$ of $k$ relevant bits from samples of the distribution $\mathcal{D}_J$. The input $x$ is drawn uniformly from $\{\pm 1\}^{d}$, the label is the parity $y = \chi_J(x) = \prod_{j \in J} x_j$, and the set $J$ is chosen uniformly at random among the $\binom{d}{k}$ sets of that size. A learner sees only the pairs $(x,y)$ and knows $k$, not $J$.

```quote
For integer $n\geq 1$ and non-empty set $S\subseteq[n]$, the $(n,S)$-parity function $\chi_{S}:\{\pm 1\}^{n}\rightarrow\{\pm 1\}$ is defined as $\chi_{S}(x)=\prod_{i\in S}x_{i}$. We define the $(n,S)$-parity distribution $\mathcal{D}_{S}$ as the joint distribution over $(x,y)$ [...] where $x$ is drawn from $\mathrm{Unif}(\{\pm 1\}^{n})$, the uniform distribution over random length-$n$ sign vectors, and $y:=\chi_{S}(x)$ is the product of the inputs at the indices given by the “relevant features” $S$ [...] We define the $(n,k)$-parity learning problem as the task of recovering the $S$ using samples from $\mathcal{D}_{S}$, where $S$ is chosen at random from $\binom{[n]}{k}$.
```

> [!notation]
> - $J$ — the set of the $k$ relevant bits, also called the relevant features.
> - $\chi$ — the parity function of a set of bits: $\chi_J(x) = \prod_{j \in J} x_j$.

## Remarks

- The source writes the number of bits as `n`, the relevant set as `S` and the parity as `χ_S`; this note writes $d$ and $J$, because the wiki reserves $n$ for the number of training examples and $S$ for the training sample.
- The label is noiseless. The source also analyses a noisy version in Appendix C.6, in which each label is flipped independently with a probability the source writes as half minus a noise parameter, so that at zero noise the labels are random and the set cannot be learned; the statistical limit there grows as the number of bits times its logarithm divided by the square of the noise parameter. This note writes the probability in words, because the wiki reserves the letter epsilon for the margin of a loss.
- This is the uniform-distribution version of the problem. [[Sparse parity target with correlated planted bits]] is a different target distribution, in which half the mass is placed where the relevant bits correlate with the label.