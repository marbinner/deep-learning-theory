---
type: assumption
summary: The number of active features is drawn from a distribution, then that many features are chosen uniformly at random and set active, with independent uniform strengths.
axis: data
source: "[[guo2026emergent]]"
locator: "Section 2 and Appendix C.2"
review: draft
---

The input has $d$ features and is sparse: the mean number of active features is much smaller than $d$. The number $k$ of active features is drawn from a discrete distribution $q_k$, and then $k$ features are selected uniformly at random and set active while the remaining features are inactive. Each active feature receives a strength drawn independently from the uniform distribution on $[0,2]$. This makes the feature law exchangeable: every feature has the same marginal firing probability and every pair the same correlation, so the pairwise statistics are determined by the distribution of $k$.

The source restricts $q_k$ to a Pólya–Eggenberger urn family and notes that its mean and variance do not determine $q_k$ uniquely. The condition records a broad exchangeable family; the result below uses the source's urn choices.

```quote
Generating $E$, the number of active features in the input, following a discrete distribution $\{P_{E}\}$, where $P_{E}$ is the probability that $E$ active features occur. [...] Randomly selecting $E$ features uniformly at random. Selected features are set active, and the rest are inactive.
The probability array $\{P_{E}\}$ is tunable, and is not uniquely determined by its mean $\bar{E}$ and variance $\sigma_{E}^{2}$. We restrict ourselves to the setup of Pólya–Eggenberger urn (Johnson and Kotz, 1977).
```

> [!notation]
> - $q_k$ — the distribution from which the active-feature count $k$ is drawn.

## Remarks

- The source writes the number of active features as `E` and its distribution as `P_E`; this note writes $k$ and $q_k$ because $\mathbb{E}$ is expectation in the wiki's notation. The source writes the number of features as `n`; this note writes $d$ as the input dimension and number of features.
- The source draws active strengths uniformly on $[0,2]$ in Section 2; it presents the exchangeable construction in Appendix C.2. Exchangeability is a strong restriction: it forces all marginal firing probabilities and all pairwise covariances to be determined by the mean and variance of $k$, while leaving the full distribution of $K$ free.
