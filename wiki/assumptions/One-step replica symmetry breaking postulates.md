---
type: assumption
summary: "The 1RSB hypotheses: many local ground states with one-to-one correspondence under adding spins or links, uncorrelated cavity spins within a state, Poisson low energies, and site-dependent independent cavity fields."
axis: [objective, regime]
source: "[[mezard2003cavity]]"
locator: "Abstract and Section IV.1"
uses: ["[[Ground state energy density]]"]
about: ["[[Cavity method]]"]
review: draft
---

The one-step replica-symmetry-breaking (1RSB) cavity method assumes that the local ground states (LGS) of the random spin glass have the following structure, where a LGS is a configuration whose energy cannot be decreased by flipping a finite number of spins in the infinite-size limit. The main assumption is that there are many local ground states: at low energy the LGS correspond one-to-one before and after spins or links are added, equivalently a change of the value of one cavity spin perturbs only an infinitesimal fraction of the lattice in the infinite-size limit. The remaining hypotheses are:

- Within a given LGS labelled by $\alpha$, the cavity spins are uncorrelated, and the energy of a cavity graph is $E^\alpha=E_0^\alpha-\sum_i h_i^\alpha s_i$, with $E_0^\alpha$ the energy of the state and $h_i^\alpha$ its local cavity field.
- The energies $E_0^\alpha$ of low-lying LGS are independent and identically distributed with a Poisson distribution of density $\rho(E_0)=\exp(\mu(E_0-E_{\mathrm{ref}}))$, where $E_{\mathrm{ref}}$ is a reference energy near the global ground state and $\mu$ is a parameter.
- On a given site $i$, the local cavity fields $h_i^\alpha$ of different states are independent draws from a distribution $P_i(h)$ that fluctuates from site to site; the order parameter is the distribution of $P_i(h)$ over sites, and cavity fields and state energies are uncorrelated.

```quote
In presence of several ground states, the assumption is that there is a one-to-one
correspondence among the LGS before and after the addition of spins or
links (at least for the LGS with low energies). Equivalently we assume that
the perturbation due to the change of the value of a cavity spin propagates
(in the limit $N$ going to infinity) only to an infinitesimal fraction of the
lattice. [...] Let us state here the postulates of the cavity method, at the level
equivalent to the 1RSB solution in
the replica language. [...] The cavity spins are uncorrelated within one given LGS. [...] The energies $E_{0}^{\alpha}$ of the LGS of low energy (near to that of the GGS)
are assumed to be iid variables with a distribution given by a Poisson process
of density

$$\rho(E_{0})=\exp(\mu(E_{0}-E_{ref}))$$

(20)

where $E_{ref}$ is a
reference energy, which is near to the GGS energy, and $\mu$ is a parameter
whose physical interpretation will be explained in sect. IV.4. [...] On a given site $i$, the local cavity fields in the various states,
$h_{i}^{\alpha}$, are iid variables taken from the same distribution $P_{i}(h)$.
However the distribution $P_{i}(h)$ fluctuates from site to site, so that
the correct order parameter is a functional ${\cal Q}[P(h)]$ [...].
Moreover the cavity fields and the LGS energies are not correlated.
```

> [!notation]
> - $\alpha$ — the label of a local ground state.
> - $E^\alpha$ — the energy of a cavity graph in the local ground state labelled $\alpha$.
> - $E_0^\alpha$ — the energy of the local ground state $\alpha$ in the reference graph before cavity spins are fixed.
> - $h_i^\alpha$ — the local cavity field at site $i$ in the local ground state $\alpha$.
> - $\mu$ — the parameter multiplying the energy in the Poisson density of local ground states; the source's breaking parameter.
> - $\rho$ — the density of local ground state energies.
> - $E_{\mathrm{ref}}$ — a reference energy near the global ground-state energy.
> - $P_i$ — the distribution of the local cavity field at site $i$ across local ground states; it fluctuates from site to site.

## Remarks

- This is not a condition on the graph ensemble or on an algorithm: it is a hypothesis about the energy landscape of the model, namely that it has many local ground states whose low-energy representatives persist under adding spins or links so that one spin perturbs only an infinitesimal fraction of the lattice, whose low-energy statistics are Poisson, and whose cavity fields in different states at a site are independent draws from a site-dependent distribution. The source says the main assumptions underlying the one-step cavity approach are the existence of many local ground states, that these hypotheses are by no means evident, are likely to be wrong in models with subtle correlations, and that it does not attempt a rigorous treatment but checks the method through the validity of its results (Abstract and Section IV.1).
- The source expects higher orders of replica-symmetry breaking to be needed in the spin-glass problem; the 1RSB postulates are an approximation, which it says usually produces better results than the replica-symmetric approximation (Section IV.1).
