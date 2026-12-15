---
type: paper
title: "The cavity method at zero temperature"
authors: ["Marc Mézard", "Giorgio Parisi"]
year: 2003
venue: "J. Stat. Phys. 111 (2003) 1"
arxiv: "cond-mat/0207121"
summary: "Explains the zero-temperature cavity method on a Bethe lattice in the replica-symmetric and one-step replica-symmetry-breaking approximations and computes the ground-state energy of the three-coordinated Ising spin glass."
review: draft
---

This paper formulates the cavity method directly at zero temperature for an Ising spin glass on a random lattice of fixed connectivity, which its authors call a Bethe lattice because it is locally tree-like and has loops only at distances of order $\log N$. It treats the replica-symmetric approximation and then the one-step replica-symmetry-breaking (1RSB) approximation, states the hypotheses behind the latter explicitly, and applies the method to the $\pm J$ model with connectivity three. The authors present the calculation as non-rigorous and point to the existence of many local ground states as the main obstacle to a proof.

## What it shows

- On a random graph with fixed connectivity $k+1$, the zero-temperature cavity method computes the ground-state energy density $U=\lim_{N\to\infty}E_N/N$ in the replica-symmetric approximation and, at the 1RSB level, also the complexity of local ground states (Sections II–IV). In the replica-symmetric approximation for the $\pm J$ model with $k=2$, it obtains $U\simeq-1.2777$ (reported as $E=-23/18\approx-1.278$, Section III.2).
- The 1RSB cavity equations, with postulates on local ground states and a Poisson distribution of their energies, give for the same three-coordinated $\pm J$ Bethe-lattice spin glass a maximum of the zero-temperature free energy $\Phi(\mu)$ at $\mu\simeq 0.7$ and a predicted ground-state energy density $U\simeq-1.2717$ (Section IV.6.2).
- The paper states that the 1RSB solution is an approximation, that the energies of local ground states are assumed independent with a Gumbel-limit Poisson distribution, and that higher orders of replica-symmetry breaking are expected to be needed in the spin-glass case; the quantitative difference between the 1RSB and factorized values is small in this example (Section IV.1 and Section IV.6.2).

> [!notation]
> - $N$ — the number of spins of the random lattice; the source writes it `N`.
> - $J_{ij}$ — the coupling on the edge between spins $i$ and $j$: an independent random variable taking the values $\pm 1$ in the $\pm J$ model.
> - $E_N$ — the ground-state energy of an $N$-spin system averaged over the graph and the couplings.
> - $U$ — the ground-state energy density, $U=\lim_{N\to\infty}E_N/N$.
> - $\Phi$ — the zero-temperature free energy per site as a function of the cavity parameter; the source writes it $\Phi(\mu)$.
> - $\mu$ — the parameter of the 1RSB cavity distribution that weights local ground states by their energy; the source calls it the breaking parameter.

## Limits

- The derivation is not rigorous. The paper states the basic hypotheses of the cavity method explicitly, including the existence of many local ground states and their energy distribution, and says it will not attempt a rigorous treatment (Section IV.1).
- The 1RSB result is an approximation to the full spin-glass problem: the authors expect an infinite order of replica-symmetry breaking to be needed in the spin-glass case, and use the difference between the factorized, 1RSB and replica-symmetric values only as an indication that higher-order effects on the ground-state energy are small (Section IV.1 and Section IV.6.2).
- The explicit numerical results are for zero temperature, fixed connectivity three, and $\pm J$ couplings; the paper does not prove that the random-lattice cavity computation equals the thermodynamic limit for every realization (Sections II, IV.1 and IV.6).
