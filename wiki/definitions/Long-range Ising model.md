---
type: definition
kind: object
summary: A square lattice of binary spins whose pairwise interaction falls off as a power of the distance between the sites, here the inverse cube with no external field.
axis: data
source: "[[koch2020short]]"
locator: "Section I.1, Eq. (1) and (2)"
review: draft
---

The **long-range Ising model** on a square lattice is the distribution of spins $s_{\bf k} \in \{\pm 1\}$ on a lattice whose sites are labelled by integer coordinates ${\bf k} = (x, y)$, with energy

$$U = -\sum_{\langle {\bf i},{\bf j}\rangle} J_{\bf ij} s_{\bf i} s_{\bf j} - \mu \sum_{\bf j} s_{\bf j}, \qquad J_{\bf ij} = \frac{1}{r^\alpha}, \qquad r = |{\bf i} - {\bf j}|,$$

where $\mu$ is the external magnetic field; the source sets $\alpha = 3$ and $\mu = 0$, so the coupling between two sites falls off as the inverse cube of their distance. No analytic results exist for this model, so the source determines its critical temperature and scaling dimensions by Markov chain Monte Carlo simulation, finding a critical temperature of about $7.7$. A sample from the model is a configuration of spins, so a data set is a collection of such configurations.

```quote
The Hamiltonian of the long range spin lattice model is given by

$$H=-\sum_{\langle{\bf i},{\bf j}\rangle}J_{{\bf i}{\bf j}}s_{{\bf i}}s_{{\bf j}}-\mu\sum_{{{\bf j}}}s_{{\bf j}}.$$

(1)

The interaction strength $J_{{\bf i}{\bf j}}$ is inversely proportional to a power of the distance between sites ${\bf i}$ and ${\bf j}$

$$J_{{\bf i}{\bf j}}=\frac{1}{r^{\alpha}}$$

(2)

where $r=|{\bf i}-{\bf j}|$. We set $\alpha=3$ and $\mu=0$.
```

> [!notation]
> - $s_{\bf k}$ — the spin on the lattice site ${\bf k}$, taking the values $\pm 1$; the source writes it `s_k`.
> - $U$ — the energy of a configuration of the long-range Ising model: minus the logarithm of its probability up to a constant. The source writes it `H`.
> - $J_{\bf ij}$ — the interaction strength between the sites ${\bf i}$ and ${\bf j}$, which falls off as the inverse $\alpha$-th power of their distance; the source writes it `J_ij`.
> - $r$ — the distance $|{\bf i} - {\bf j}|$ between two sites.
> - $\alpha$ — the exponent of the power-law coupling, set at $3$ in the source.
> - $\mu$ — the external magnetic field, set at $0$ in the source.

## Remarks

- The definition differs from the [[Nearest-neighbour Ising model]] only in the range of the coupling: here every pair of sites interacts, with strength $1/r^3$, so distant spins are correlated by interactions that switch off smoothly with distance rather than abruptly beyond nearest neighbours.