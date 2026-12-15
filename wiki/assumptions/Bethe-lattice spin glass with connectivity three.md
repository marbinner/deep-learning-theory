---
type: assumption
summary: "An Ising spin glass on a random Bethe lattice of fixed connectivity three with independent ±J couplings, in the limit of many spins."
axis: [data, architecture]
source: "[[mezard2003cavity]]"
locator: "Section II and Section III.2"
uses: ["[[Ground state energy density]]"]
about: ["[[Cavity method]]"]
review: draft
---

The **Bethe lattice** of the source is a random lattice with fixed connectivity: every vertex has the same number of neighbours (three here, written `k+1` in the source with `k=2`), the graph is locally a portion of a Cayley tree, and it has loops only at distances of order $\log N$. Each edge carries an independent coupling $J_{ij}$ taking the values $+1$ and $-1$ with equal probability, and the energy of a spin configuration is

$$\mathcal{E}(s)=-\sum_{(ij)}J_{ij}s_i s_j,$$

with Ising spins $s_i=\pm1$. The ground-state energy density and the local ground states are considered in the limit in which the number of spins $N$ grows without bound.

```quote
We consider an Ising spin glass model on a special class of random lattices
which we call Bethe lattice. This is defined here as as a random lattice with
fixed connectivity $k+1$. Such graphs locally look like a portion of a Cayley
tree, but they display loops at large distances (of length of order
$\log(N)/\log(k)$, where $N$ is the number of points in the lattice). [...]
Spins are located at the vertices of the
graph, and interact with neighbouring spins with exchange couplings.
In the spin glass case the Hamiltonian is defined as:

$$H=-\sum_{<ij>}J_{ij}\sigma_{i}\sigma_{j}\ .$$

The sum is over all links of the lattice (there are $k+1$ links incoming
onto each site $i$).
For each link $<ij>$ the coupling $J_{ij}$ is an
independent random variable chosen with the same probability distribution $P(J)$. [...] This is particularly easy in the case where the couplings are
taken from the distribution $P(J)=(1/2)(\delta(J-1)+\delta(J+1))$.
```

> [!notation]
> - $N$ — the number of spins of the random Bethe lattice.
> - $J_{ij}$ — the coupling on edge $(ij)$, an independent random variable taking values $+1$ and $-1$ with equal probability.
> - $s_i$ — the Ising spin at vertex $i$, taking the values $\pm1$.
> - $\mathcal{E}$ — the energy of a spin configuration.
> - $P(J)$ — the probability distribution of a coupling: one half at $J=+1$ and one half at $J=-1$.

## Remarks

- The source calls the random graph with fixed connectivity a Bethe lattice because it is locally tree-like while still having loops that produce frustration; it is not a finite Cayley tree (Section II).
- The couplings $\pm1$ with equal probability are the $\pm J$ model specialized to the three-coordinated lattice in Section III.2; the full 1RSB computation of [[One-step cavity method gives the ground-state energy of the Bethe-lattice spin glass]] uses the same model.
