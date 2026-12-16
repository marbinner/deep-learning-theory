---
type: assumption
summary: The stored patterns have unit norm and are arranged in equal blocks, with a constant intra-block correlation and a constant inter-block correlation encoded in the Gram matrix.
axis: data
models: ["[[Hopfield network]]"]
source: "[[schimmenti2026bifurcation]]"
locator: "Section II and Supplementary Section IV.B, Eq. (S48)"
review: draft
---

The patterns are **block-structured in their Gram matrix**. There are $P$ stored patterns of unit norm arranged in $M$ equal blocks of size $s = P/M$. Two distinct patterns in the same block have inner product $\rho_1$ and two patterns in different blocks have inner product $\rho_0$, so the Gram matrix $G$ of the stored patterns has entries

$$G_{\mu\nu} = \rho_0 + (\rho_1 - \rho_0)\,\mathbf{1}\{\mathrm{blk}(\mu) = \mathrm{blk}(\nu)\} + (1 - \rho_1)\,\delta_{\mu\nu},$$

where $\mathrm{blk}(\mu)$ is the block containing pattern $\mu$ and $\delta_{\mu\nu}$ is the Kronecker delta.

> [!notation]
> - $P$ — the number of stored patterns.
> - $M$ — the number of blocks of patterns.
> - $s$ — the number of patterns in each block, $s = P/M$.
> - $\rho_1$ — the inner product of two distinct patterns in the same block.
> - $\rho_0$ — the inner product of two patterns in different blocks.
> - $G$ — the Gram matrix of the stored patterns, with entries $G_{\mu\nu}$ the inner product of patterns $\mu$ and $\nu$.
> - $\mu$ — an index over the stored patterns.
> - $\nu$ — an index over the stored patterns.
> - $\mathrm{blk}(\mu)$ — the block that contains pattern $\mu$.
> - $\delta_{\mu\nu}$ — the Kronecker delta: one when $\mu = \nu$ and zero otherwise.

```quote
We now consider the scenario where the patterns have a Gram structure divided into $M$ equal blocks, each of size $\alpha=K/M$. Denoting $b(\mu)$ the block index of pattern $\mu$, the Gram matrix reads:

$$G_{\mu\nu}=g\rho_{0}+g(\rho_{1}-\rho_{0})\delta_{b(\mu)b(\nu)}+g(1-\rho_{1})\delta_{\mu\nu}.$$

(S48)

For $\rho_{1}=\rho_{0}$, there is no block structure, and we recover the case of equally correlated patterns. We fix, for simplicity, $g=1$.
```

## Remarks

- The source writes the block size as `\alpha` and the number of patterns as `K`, and writes the block of pattern $\mu$ as `b(\mu)`; here the block size is $s$, the number of patterns is $P$, and the block map is $\mathrm{blk}$.
- The intra-block correlation exceeds the inter-block correlation in the block-structured example, $\rho_1 > \rho_0$; the limit $\rho_1 = \rho_0$ removes the block structure.
