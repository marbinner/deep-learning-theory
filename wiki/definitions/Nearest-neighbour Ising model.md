---
type: definition
kind: object
summary: A distribution of binary spins on a lattice whose energy is a ferromagnetic coupling times the sum over neighbouring pairs of the product of the two spins.
axis: data
source: "[[mehta2014exact]]"
locator: "Section IV.1, Eq. (23); Section IV.2, Eq. (25)"
review: draft
---

The **nearest-neighbour Ising model** on a lattice of $N$ sites is the distribution of spins $s_j \in \{\pm 1\}$ with energy

$$U(s) = -J \sum_{\langle jk \rangle} s_j s_k$$

at temperature one, where $J > 0$ is the ferromagnetic coupling and the sum runs over pairs of neighbouring sites. On a line each site has two neighbours; on a square lattice it has four, and the square-lattice model has a phase transition at the critical coupling $J = 0.4352$. A sample from the model is a configuration of $N$ spins, so a data set is a collection of such configurations.

```quote
The one-dimensional Ising model describes a collection of binary spins $\{v_{i}\}$ organized along a one-dimensional lattice with lattice spacing $a$. Such a system is described by a Hamiltonian of the form $$H=-J\sum_{i}v_{i}v_{i+1},$$ (23) where $J$ is a ferromagnetic coupling that energetically favors configurations where neighboring spins align.
```

> [!notation]
> - $s$ — the spin at a site, taking the values $\pm 1$. The source writes `v_i`.
> - $N$ — the number of sites of the lattice.
> - $J$ — the ferromagnetic coupling of the model.
> - $U$ — the energy of a configuration of spins: minus the logarithm of its probability up to a constant. The source writes it `H`.

## Remarks

- The source uses this model in one and two dimensions: the one-dimensional chain (Section IV.1, Eq. (23)) and the square lattice (Section IV.2, Eq. (25)). The quoted transition at $J = 0.4352$ is the source's value for the square lattice with the temperature set to one.
- The source sets the temperature equal to one and writes the coupling as `J`; this note follows it and keeps $J$ dimensionless.
- A configuration of the two-dimensional model on a $40 \times 40$ lattice is an image of $1600$ binary pixels, which is how the source feeds it to a network.
