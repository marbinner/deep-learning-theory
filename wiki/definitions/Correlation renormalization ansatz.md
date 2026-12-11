---
type: definition
kind: object
summary: A parameterization of a distribution on a lattice by a composition of local stochastic maps, one for each scale of a coarse-graining.
axis: architecture
source: "[[beny2013deep]]"
locator: "Section 2"
review: draft
---

The **correlation renormalization ansatz** (CORA) is a parameterization of a distribution $\mu$ on the sites of a lattice $\Gamma_0$ by a sequence of local stochastic maps. Let $\Gamma_j$, for $j = 1, \dots, j_{\max}$, be the lattice obtained from $\Gamma_{j-1}$ by grouping $2^D$ neighbouring sites into one, so that each site of $\Gamma_j$ represents a block of the sites below it. The ansatz is

$$\mu = g_1 \circ g_2 \circ \cdots \circ g_{j_{\max}}(\nu),$$

where each $g_j$ is a product of local stochastic maps that takes a distribution on $\Gamma_j$ to one on $\Gamma_{j-1}$, and $\nu$ is a fiducial distribution on the coarsest lattice $\Gamma_{j_{\max}}$, such as the uniform one. Each local map may depend only on the block that a coarse site represents and on its neighbours at that scale, so that a layer can create correlations only up to the scale it represents. The variational parameters are the entries of the local maps and the fiducial distribution.

```quote
We call $\Gamma_{0}$ the original square lattice on which the data lives, and $\Gamma_{j}$, $j=1,2,\dots$ the successive coarse-graining of that lattice. Each site of $\Gamma_{j}$ must be thought of as representing a block of $2^{d}$ sites of $\Gamma_{j-1}$, in the sense that the neighborhood relations between the sites of $\Gamma_{j}$ represent that of the corresponding blocks on $\Gamma_{j-1}$. [...] The idea is to represent a state $\mu\in S(\Gamma_{0})$ through a sequence of stochastic maps [...] where $\circ$ denotes composition, and $e$ is some fiducial state on the coarsest lattice $\Gamma_{j_{\max}}$, e.g., the uniform distribution.
```

> [!notation]
> - $\Gamma_j$ — the lattice at scale $j$; $\Gamma_0$ is the lattice on which the data live, and $\Gamma_j$ represents blocks of $2^D$ sites of $\Gamma_{j-1}$.
> - $j_{\max}$ — the number of coarse-graining steps, which is logarithmic in the number $N$ of sites of $\Gamma_0$.
> - $g_j$ — the stochastic map from the state at scale $j$ to the state at scale $j-1$, a product of local maps. The source writes it as `π_j`.
> - $\mu$ — the distribution on $\Gamma_0$ that the ansatz represents.
> - $\nu$ — the fiducial distribution on the coarsest lattice, from which the ansatz generates $\mu$. The source writes it as `e`.
> - $N$ — the number of sites of the lattice.
> - $D$ — the dimension of the lattice. The source writes it as `d`, which the wiki reserves for the input dimension.

## Remarks

- The source calls the model CORA by analogy with the multiscale entanglement renormalization ansatz (MERA), which is its quantum counterpart: the stochastic maps take the place of isometries, and classical correlations take the place of entanglement (Section 2).
- The maps are the inverse of a coarse-graining channel: instead of discarding information by mapping a fine lattice to a coarse one, the ansatz creates sites and builds the distribution scale by scale (Section 2).
- The source's MERA is defined on a square lattice and groups $2 \times 2$ blocks in two dimensions. The general construction works for other lattices and other block sizes (Section 2).
