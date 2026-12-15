---
type: definition
kind: quantity
summary: "The minimum energy of a random spin system per spin, averaged over the random graph and couplings and taken in the limit of many spins."
source: "[[mezard2003cavity]]"
locator: "Section II, Eqs. (1)–(2)"
about: ["[[Cavity method]]"]
review: draft
---

For Ising spins $s_i\in\{-1,+1\}$ on the vertices of a graph with edges $(ij)$ and couplings $J_{ij}$, define the energy of a spin configuration $s$ by

$$\mathcal{E}(s)=-\sum_{(ij)}J_{ij}s_i s_j,$$

where the couplings are independent and identically distributed random variables. Let $E_N$ be the minimum of $\mathcal{E}(s)$ over the configurations of an $N$-spin system, averaged over the random graph and the couplings. The **ground-state energy density** is

$$U=\lim_{N\to\infty}\frac{E_N}{N}.$$

```quote
One of our aims is to compute, in the infinite $N$ limit, the
value of the energy density of
the global ground state (GGS), which is the configuration of Ising spins
$\sigma_{i}=\pm 1$ which minimizes the Hamiltonian.
More precisely
the ground state energy of a $N$ spin system, averaged
over the distribution of samples (i.e. both over the choices of random graphs,
and the values of the couplings) will be denoted by $E_{N}$. We want to compute

$$U=\lim_{N\to\infty}{E_{N}\over N}\ .$$
```

> [!notation]
> - $N$ — the number of spins in the system; the source writes it `N`.
> - $s_i$ — the Ising spin at vertex $i$, taking the values $\pm1$.
> - $J_{ij}$ — the random coupling on the edge between spins $i$ and $j$.
> - $E_N$ — the ground-state energy of an $N$-spin system, averaged over the graph and the couplings.
> - $U$ — the ground-state energy density: the limit of $E_N/N$ as $N\to\infty$.
> - $\mathcal{E}$ — the energy of a spin configuration, the source's Hamiltonian.

## Remarks

- The source writes the spin as `$\sigma_i$`, the Hamiltonian as `$H$` and the ground state as GGS; this note writes the spin $s_i$ because the wiki's $\sigma$ is a standard deviation, and $\mathcal{E}$ for the energy because $H$ is the Hessian in this wiki.
- The average in $E_N$ is over both the random graph and the random couplings, and the limit is taken after that average (Section II). The source also asks for the number of local ground states with a given energy, which is a different quantity from $U$.
