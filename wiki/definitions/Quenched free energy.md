---
type: definition
kind: quantity
summary: "The free energy per parameter of a typical training sample: the average over the sample of the logarithm of the partition function."
source: "[[zdeborova2016statistical]]"
locator: "Section II.5.1, Eq. (48)"
uses: ["[[Free energy density]]"]
review: draft
---

Let a model have $p$ parameters, a partition function $Z_n(\beta)$ at inverse temperature $\beta$, and a training sample of $n$ examples drawn from a distribution $\mathcal{D}$, with $n/p$ fixed. The **quenched free energy** of the ensemble is the average of the [[free energy density]] over the sample,

$$\Phi_{\mathrm{q}}=\lim_{p\to\infty}-\frac{1}{\beta p}\,\mathbb{E}\left[\log Z_n(\beta)\right],$$

where the expectation is over the training sample. The average is of the logarithm, and not of the partition function itself, so the quantity is the free energy of a typical sample rather than the free energy of the average sample. It is the average that a physicist takes when the free energy density is self-averaging, that is, when its value in the limit does not depend on the realization of the disorder.

```quote
How to take the average over disorder of $J_{ij}$ meaningfully is a problem that was solved a long time ago by Edwards
in his work on spin glasses and vulcanization (see the
wonderful book Stealing the gold
[109]). If one takes a large enough system, he
suggested, then the system becomes self-averaging: all
extensive thermodynamic quantities have the same values (in densities)
for almost all realizations of the Hamiltonian. Therefore, one needs to compute the average free energy

$$f_{\textrm{quenched}}=\left[\frac{F}{N}\right]=\lim_{N\to\infty}-\frac{1}{\beta N}\left[\log{Z}\right],$$

(48)

where here $\left[\cdot\right]$ denotes the average over the disorder. This is called the quenched average, and the corresponding
computations are the quenched computations.
```

> [!notation]
> - $\Phi_{\mathrm{q}}$ — the quenched free energy: the average over the training sample of the free energy per parameter, in the limit.

## Remarks

- The source writes the number of variables as `` `N` ``, the disorder of its spin model as the vectors `` `y` `` or `` `J` ``, the average over the disorder as `` `[\cdot]` ``, and the quantity as `` `f_{\textrm{quenched}}` ``. This note writes the limit in the number of parameters $p$, the average as the expectation $\mathbb{E}$ over the training sample, and the quantity $\Phi_{\mathrm{q}}$ because the source's `` `f` `` is the model in this wiki and `` `F` `` is its extensive free energy.
- The source defines the quenched free energy for a general disordered system, and notes that the self-averaging of the free energy has been proved rigorously in many cases, in particular for all lattices in finite dimension and for some mean-field models (Section II.5.1). The limit in the definition is what self-averaging makes well defined.
- The definition does not require the replica trick. The average of the logarithm is what the replica trick computes, and the trick is not part of the definition: see [[replica method (definition)]].
- The [[annealed free energy]] is the other way of averaging, the logarithm of the average partition function, and it is different in general.