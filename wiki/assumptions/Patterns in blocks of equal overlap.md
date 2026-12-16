---
type: assumption
summary: "The stored patterns form equal blocks of mutually correlated patterns: every pair inside a block has Gram-matrix entry rho_1 and every pair across blocks rho_0."
axis: data
source: "[[schimmenti2026bifurcation]]"
locator: "Section II and Supplementary Materials B"
models: ["[[Modern Hopfield networks]]"]
review: draft
---

The stored patterns of a [[Modern Hopfield networks|modern Hopfield network]] are arranged in $M_{\mathrm{blk}}$ equal blocks of $\alpha$ patterns. Inside a block, every pair of patterns has Gram-matrix entry $\rho_{1}$; across blocks, every pair has entry $\rho_{0}$. At the source's convention, with patterns of unit norm, the Gram matrix of the patterns is

$$\mathrm{Gram}_{\mu\nu} = \rho_{0} + (\rho_{1} - \rho_{0})\,\mathrm{I}_{\mathrm{blk}(\mu) = \mathrm{blk}(\nu)} + (1 - \rho_{1})\,\mathrm{I}_{\mu = \nu},$$

where $\mathrm{blk}(\mu)$ is the index of the block of pattern $\mu$ and $\mathrm{I}$ the indicator; the diagonal is fixed by the unit norm of the patterns. The source states one endpoint: $\rho_{1} = \rho_{0}$ removes the block structure and gives equally correlated patterns. A second endpoint follows from the Gram matrix above, which the source does not state as an endpoint: $\rho_{0} = 0$ makes the off-diagonal entries of patterns in different blocks vanish, so patterns of different blocks are orthogonal. The source states no ordering between $\rho_{1}$ and $\rho_{0}$.

> [!notation]
> - $\mathrm{Gram}$ — the Gram matrix of the stored patterns: its entry at indices $\mu$, $\nu$ is the inner product of patterns $\mu$ and $\nu$. The source writes it `G`.
> - $\mu$, $\nu$ — indices over the stored patterns of the modern Hopfield network.
> - $\mathrm{I}$ — the indicator of the event written as its subscript: $1$ when the event holds, $0$ otherwise.
> - $M_{\mathrm{blk}}$ — the number of blocks of stored patterns; the source writes `M`.
> - $\alpha$ — the number of patterns in each block: the total number of patterns is $\alpha M_{\mathrm{blk}}$; the source writes `alpha` and `K`.
> - $\mathrm{blk}$ — the map from a pattern index to the index of its block; the source writes `b`.
> - $\rho_{0}$ — the inter-block correlation: the Gram-matrix entry of a pair of patterns in different blocks; the source writes `rho_{0}`.
> - $\rho_{1}$ — the intra-block correlation: the Gram-matrix entry of a pair of patterns in the same block; the source writes `rho_{1}`.

```quote
We then consider a system of $K=\alpha M$ patterns with unit modulus arranged in $M$ blocks of size $\alpha$. We set the intra-block correlations to $\rho_{1}$, and the inter-block correlation to $\rho_{0}$. [...] The symmetry of the problem allows for an analytical treatment of the bifurcations. [...] The first transition happens from a uniform $\mathbf{w}$ among the patterns to fixed points concentrated inside the single blocks. The second transition involves a further localization to fixed points concentrated in single patterns. Notably, for specific values of $M/K$ and $\alpha$, the second temperature is lower than the first one, meaning that there is a unique bifurcation from a uniform state to states localized on single patterns.
```

## Remarks

- The condition is the data half of the setting of [[schimmenti2026bifurcation]], Section II: it fixes the correlation structure of the stored patterns and leaves the number of blocks, the block size and the inverse temperature free.
- The source's own example uses inter-block correlation $\rho_{0} = 0.1$ and intra-block correlation $\rho_{1} = 0.9$ (Figure 1(b) of the source), so in its example $\rho_{1} > \rho_{0}$; the source states no ordering between the two in general.
- Unlike the planted-item model of [[Gaussian distractor scores in supplied clusters]], where the correlations come from a random score ensemble, this condition fixes the Gram matrix of the stored patterns; the source verifies its transitions numerically for random realizations of such block Gram matrices ([[schimmenti2026bifurcation]], Section II).