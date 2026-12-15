---
type: assumption
summary: "The Viana-Bray Ising spin glass on a sparse Erdős–Rényi graph with fixed average degree c, independent ±1 couplings and no magnetic field, as the number of vertices grows."
axis: [data, regime]
source: "[[zdeborova2016statistical]]"
locator: "Section III.1 and Section III.3"
uses: ["[[Ground state energy density]]"]
about: ["[[Cavity method]]"]
review: draft
---

Let $G$ be drawn from the Erdős–Rényi ensemble $\mathcal{G}(N,M)$ with $N$ vertices and $M=c(N-1)/2$ edges, so that the average degree is $c$; in the sparse limit the degree distribution is Poisson with mean $c$ and the graph is locally tree-like. Each edge $(ij)$ carries an independent coupling $J_{ij}$, equal to $+1$ or $-1$ with equal probability, and there is no magnetic field. The resulting Ising spin glass with energy

$$\mathcal{E}(s)=-\sum_{(ij)\in E}J_{ij}s_i s_j$$

at inverse temperature $\beta$ is the **Viana-Bray model** in its randomly quenched ensemble. The condition includes the sparse limit in which the number of vertices $N$ grows without bound while the average degree $c$ stays of order one, so the number of edges grows proportionally to $N$.

```quote
An ER random graph is taken uniformly at random from the ensemble,
denoted ${\cal G}(N,M)$, of graphs that have $N$ vertices and $M$
edges. [...] The constant $c$ is called the average degree. [...] We will mainly be interested in the sparse graph limit, where
$N\to\infty$, $c\sim O(1)$, $M\sim N$. The key point is that, in this
limit, such random graphs can be considered locally as trees [139, 37]. [...] Viana and Bray studied the Ising spin glass
Hamiltonian (30) with the lattice being an
Erdős-Rényi random graph with average degree $c$. Interactions
$J_{ij}$ are chosen from $\pm 1$ independently and uniformly at random and, for
simplicity, we consider the absence of a magnetic field.
```

> [!notation]
> - $G$ — the random graph drawn from the Erdős–Rényi ensemble.
> - $N$ — the number of vertices of the random graph.
> - $M$ — the number of edges of the random graph, $M=c(N-1)/2$.
> - $c$ — the average degree of the random graph.
> - $\mathcal{G}(N,M)$ — the Erdős–Rényi ensemble of graphs with $N$ vertices and $M$ edges, uniformly distributed.
> - $J_{ij}$ — the coupling on edge $(ij)$, an independent uniform random variable on $\{-1,+1\}$.
> - $s_i$ — the Ising spin at vertex $i$, taking the values $\pm1$.
> - $\mathcal{E}$ — the energy of a spin configuration.
> - $\beta$ — the inverse temperature.
> - $E$ — the edge set of the graph.

## Remarks

- The graph is part of the quenched disorder, together with the couplings, so the condition is on the data and on the regime. It fixes the graph ensemble and the scaling of its size, while saying nothing about an algorithm or a target.
- The source also treats regular random graphs with degree fixed to $c$ (Section III.1), where the branching factor is $c-1$ rather than $c$; the assumption here is the Erdős–Rényi ensemble of the Viana-Bray model.
