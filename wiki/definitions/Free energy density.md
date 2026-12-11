---
type: definition
kind: quantity
summary: "The free energy per parameter of an ensemble of networks, minus the logarithm of the partition function divided by the inverse temperature and the number of parameters."
source: "[[zdeborova2016statistical]]"
locator: "Section I.3.4, Eqs. (28) and (29)"
uses: ["[[Partition function]]"]
review: draft
---

Let a model have $p$ parameters $\theta$, a prior density $\varrho_0$ over them, and the empirical risk $\hat R$ of $n$ examples as its energy, and let $Z_n(\beta)$ be the [[partition function]] of the ensemble at inverse temperature $\beta$. The **free energy density** of the ensemble is

$$\Phi(\beta)=-\frac{1}{\beta p}\log Z_n(\beta),$$

its free energy per parameter. It is a random variable, because it depends on the training sample; it is expected to have a limit as $p$ grows with $n/p$ fixed that does not depend on the sample. A phase transition is a non-analyticity of that limit in $\beta$: at finite $p$ the density is a logarithm of a sum of exponentials and is analytic, so no non-analyticity can appear before the limit ([[zdeborova2016statistical]], Section I.3.4).

```quote
One of the most important quantities that we expect to be self-averaging is the
free energy density

$$f(\beta,{\bf y},N)=-\frac{1}{N\beta}\log{Z({\bf y})}\,$$

(28)

that is assumed to have a thermodynamic limit

$$f(\beta)=\lim_{N\to\infty}f(\beta,{\bf y},N)$$

(29)

that does not
depend on the realization of ${\bf y}$.
```

> [!notation]
> - $\Phi$ — the free energy per parameter of the ensemble: minus the logarithm of the partition function, divided by the inverse temperature and the number of parameters. The source writes the density `f`, and writes `F` for the extensive free energy.

## Remarks

- The source's density is per variable, which it writes `N`, and it takes the limit as `N` goes to infinity with the number of observations per variable fixed (Section I.2.5). This note divides by $p$ because the ensembles here are over parameters, and $p$ is the number of parameters of the model.
- The source calls the density at finite size `f(\beta, y, N)` and keeps the dependence on the disorder in it; this note writes $\Phi(\beta)$ for the same object and says in words that it depends on the sample.
- The average of $\Phi$ over the training sample is the [[quenched free energy]], and the [[annealed free energy]] replaces the average of the logarithm by the logarithm of the average.
- The source uses the non-analyticity of the free energy density as the definition of a phase transition, and distinguishes a genuine transition from a smooth, even if very rapid, change (Section I.3.4). [[Phase transitions in learning]] is the page on the transitions that learning problems show.