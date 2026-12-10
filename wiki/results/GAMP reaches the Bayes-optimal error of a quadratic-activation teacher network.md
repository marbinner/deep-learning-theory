---
type: result
summary: For a quadratic-activation teacher network from quadratically many Gaussian samples, GAMP reaches the Bayes-optimal error in every region the source investigates, its state evolution having one fixed point there.
rigor: heuristic
provenance: published
source: "[[maillard2024bayes]]"
locator: "Section 3.2, Algorithm 1, Appendix D.9"
assumes: ["[[Bayes-optimal setting]]", "[[Isotropic Gaussian covariates]]", "[[Width and sample count quadratic]]"]
uses: ["[[Approximate message passing (algorithm)]]", "[[State evolution of approximate message passing]]"]
independent-of: [initialization, objective]
architectures: ["[[Multilayer perceptron]]"]
frameworks: ["[[Approximate message passing]]"]
review: draft
---

In the setting of the [[Bayes-optimal error of a quadratic-activation teacher network]] — a one-hidden-layer teacher with a quadratic activation, i.i.d. Gaussian teacher weights, Gaussian inputs and Gaussian noise added inside each hidden unit's square, in the limit $d\to\infty$ with $n/d^{2}$ and $m/d$ both $\Theta(1)$ ([[Width and sample count quadratic]]) — the **GAMP-RIE** algorithm, [[Approximate message passing (algorithm)|approximate message passing]] with a denoiser that is the rotationally invariant optimal estimator of the matrix denoising problem the teacher reduces to, tracks its own performance by [[State evolution of approximate message passing|state evolution]], and in every region of parameters the source investigates its state evolution has a single fixed point, which coincides with the fixed-point equations of the Bayes-optimal error. The algorithm therefore reaches the Bayes-optimal error asymptotically, in the regions the source investigates: there the source did not identify a computational-to-statistical gap. The statement is heuristic: the state evolution itself follows from rigorous work on non-separable estimation with GAMP, but the reduction of the teacher problem to the Gaussian equivalent on which it rests is Conjecture 4.1 of the source, and the uniqueness of the fixed point is observed in the regions investigated, not proved.

> [!notation]
> - $M_i$ — the sensing matrix of the reduced generalized linear model: the outer product of the $i$-th input with itself, centred and rescaled, $(x_i x_i^\top - I)/\sqrt{d}$.

```quote
In Appendix D.9 we sketch the derivation of the state evolution of Algorithm 1, assuming a universality result discussed in Section 4 holds as well for GAMP-RIE. [...] we obtain a so-called state-evolution of the GAMP-RIE algorithm (which turns out to follow from rigorous work on non-separable estimation with GAMP [Berthier et al., 2020, Gerbelot and Berthier, 2023]), and show that its fixed points agree with the fixed point equations that provide the Bayes-optimal error. In all regions of parameters that we investigated below we observed a unique fixed point, meaning that the GAMP-RIE algorithm asymptotically reaches the Bayes-optimal performance.
```

## Derivation

The learning problem reduces to a generalized linear model on the teacher matrix $S^\star$ with sensing matrices $M_i = (x_i x_i^\top - I)/\sqrt{d}$; the source forgets their structure, assumes Gaussianity by a universality argument, and runs GAMP with the rotationally invariant estimator of the Wishart matrix denoising problem as its denoiser (Section 3.2, Algorithm 1). The state evolution of the algorithm is sketched in Appendix D.9 under the universality conjecture, and its fixed points are shown to agree with the equations that give the Bayes-optimal error; the uniqueness of the fixed point is what the paper observed in the cases it evaluated.

## Remarks

- This is the opposite of what happens in the committee machine, where the state evolution of AMP stays at the non-specialized fixed point while the optimal error lies at the specialized one ([[Committee machine AMP computational gap]]). The sources state the two results and nothing about why one model has a gap and the other does not.
- The result says the algorithm reaches the optimum in the regions investigated; it does not rule out a gap in a region the source does not plot, and the uniqueness of the fixed point is an observation, not a theorem.
- The statement names no condition on the algorithm axis: the estimate it describes is produced by GAMP-RIE, the algorithm of the source, and not by another algorithm; the condition "the estimate is produced by AMP" that the compressed-sensing statements of this wiki hold under is a different one, stated for the compressed-sensing iteration of [[donoho2009message]].
- The source notes the GAMP-RIE implementation is public (Section 3.2).