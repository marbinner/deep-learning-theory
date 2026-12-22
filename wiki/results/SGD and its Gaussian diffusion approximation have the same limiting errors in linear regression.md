---
type: result
summary: "In linear regression the overlaps and the training and test errors of multi-pass SGD and of its Gaussian diffusion approximation have the same high-dimensional limit at every learning rate, although the training projections differ in law."
rigor: proved
kind: corollary
provenance: published
source: "[[fan2026highdimensional]]"
locator: "Section 3.3"
assumes: ["[[Small random batches of one sample with a learning rate proportional to the batch size]]", "[[Independent design entries with all moments bounded]]", "[[Proportional growth of the sample and the input dimension]]", "[[A fixed number of epochs as the dimension grows]]", "[[Coordinates of the start and of the teacher with a joint limiting law]]", "[[Linear regression (definition)]]"]
uses: ["[[Stochastic modified equation]]"]
proof-uses: ["[[Multi-pass SGD with small batches converges to a mean-field process driven by a Poisson clock]]"]
frameworks: ["[[Dynamical mean-field theory]]", "[[Stochastic differential equation approximations of SGD]]"]
models: ["[[Linear regression]]"]
about: ["[[Effective dynamics of summary statistics]]"]
review: draft
---

Fit a linear model with the squared loss by SGD on small batches of one sample, in the setting of [[Multi-pass SGD with small batches converges to a mean-field process driven by a Poisson clock]], with a separable penalty that is smooth enough for that theorem. Take also the diffusion whose drift and noise covariance are those of the SGD steps. Over a fixed number of epochs, as $n$ and $d$ grow in proportion, the two have the same limits for

- the overlap of the weights with the teacher,
- the training error, and
- the test error.

This holds at every value of the learning-rate constant, not only at small ones.

```quote
Thus, the asymptotic overlaps $\frac{1}{d}\bm{\theta}^{t\top}\bm{\theta}^{*}$ and training and generalization errors also coincide for SGD and SME. (More generally, they coincide in linear regression with any regularizer, as the mapping $(C_{\theta},R_{\theta})\mapsto(C_{f},R_{f},R_{f}^{*},\Gamma)$ is always the same for both SGD and SME.)
```

## Proof

With the squared loss and a linear model the equation of the training projections is linear in the driving process. Its correlation and response functions then depend only on the mean and the variance of the Poisson process, and the Brownian motion with drift has the same two.

## Remarks

- The laws of the training projections of the two algorithms are different: one has jumps and the other has not (Figure 1 of the source).
- Outside linear regression the errors differ as well. The source shows this in simulations and in solutions of the limit equations for two non-convex problems at a large learning rate (Figures 2 and 3).
