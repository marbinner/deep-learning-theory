---
type: result
summary: In a mean-field network trained by gradient flow, the covariance of its order parameters over random initializations falls as one over the width, with a coefficient the inverse Hessian of the dynamical mean-field action gives.
rigor: heuristic
provenance: published
source: "[[bordelon2023dynamics]]"
locator: "Proposition 1, Eq. (3), and Appendix D.1 and D.3, Eqs. (29) and (31)"
assumes: ["[[Mean-field parameterization at fixed feature-learning strength]]", "[[Gradient flow with the mean-field learning rate]]"]
independent-of: [data, target, objective]
uses: ["[[Feature and gradient kernels]]"]
quantity: "[[Variance of the order parameters over random initializations]]"
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Finite-width corrections]]", "[[Randomness of learned features at finite width]]"]
review: draft
---

Let a fully connected network of width $m$ be in the [[Mean-field parameterization at fixed feature-learning strength|mean-field parameterization]], and let its parameters follow [[Gradient flow with the mean-field learning rate|gradient flow with the mean-field learning rate]] on a training loss. Collect the predictions, the [[Feature and gradient kernels|feature and gradient kernels]] and the training errors of every layer and training input and time into one vector of order parameters $q$. Then the covariance of $q$ over the random initialization of the weights satisfies

$$\operatorname{Cov}(q) \;=\; \frac{1}{m}\,\boldsymbol{\Sigma} + O\bigl(m^{-2}\bigr),$$

where $\boldsymbol{\Sigma} = -\bigl[\nabla^2_q \mathcal{A}(q_\infty)\bigr]^{-1}$ is the inverse Hessian of the dynamical mean-field action $\mathcal{A}$ at its saddle point $q_\infty$ — the infinite-width solution of the [[The kernels of a wide network obey self-consistent saddle-point equations|self-consistent equations]]. The mean of $q$ over initializations differs from $q_\infty$ by $O(m^{-1})$, and the average of any observable $O(q)$ admits an expansion in powers of $1/m$ whose leading terms are the infinite-width average plus corrections built from the cubic-and-higher part of the action.

```quote
The terms shown include all the leading and sub-leading terms in the series in powers of $1/N$. The terms in ellipses are at least $\mathcal{O}(N^{-1})$ suppressed compared to the terms provided. [...] This object can be shown to capture leading order fluctuation statistics $\left<\left(\bm{q}-\bm{q}_{\infty}\right)\left(\bm{q}-\bm{q}_{\infty}\right)^{\top}\right>_{N}=\frac{1}{N}\bm{\Sigma}+\mathcal{O}(N^{-2})$ (App. D.1), which can be used to reason about, for example, expected square error over random initializations.
```

> [!notation]
> - $q$ — the vector of the order parameters of the network: its predictions, feature and gradient kernels, and training errors, at every layer, input and time.
> - $\mathcal{A}$ — the dynamical mean-field action: the functional whose saddle point gives the infinite-width training dynamics. The source writes it `S`.
> - $q_\infty$ — the saddle point of the action: the order parameters of the infinite-width network.
> - $\boldsymbol{\Sigma}$ — the propagator: the inverse Hessian of the action at $q_\infty$, the object whose entries give the leading fluctuation of every order parameter. The source writes it `\bm{\Sigma}`.

## Derivation

The source derives it in Appendix D by a cumulant expansion: the average of an observable is written as an integral over $q$ weighted by the exponential of the width times the action, the action is Taylor-expanded around $q_\infty$ with a remainder containing only cubic and higher powers of the deviation $q - q_\infty$, and a substitution that rescales the deviation by the square root of the width shows every term of the series carries increasing powers of $1/m$; odd moments of the Gaussian fluctuation vanish, so the leading term of the covariance depends on the propagator alone and not on the remainder (Appendix D.1). The structure of the propagator for a depth-$L$ network is computed in Appendix E: it factors into the inverse of a matrix of sensitivities of field averages to perturbations of the order parameters, the block of uncoupled variances of the kernels, and the transpose of the same inverse.

## Remarks

- The source states the regime the leading-order statement holds in: the width $m$ is large and finite, the expansion is in powers of one over the width, and it holds while the number of training examples $n$ is small against the width. The source says the leading terms "do not capture the complete finite size distribution [...] especially as the sample size becomes comparable to the width" (Section 10), and that "as $n$ increases, the leading order approximation breaks down as higher order terms become relevant" (Section 6.2); the note records no further condition on the depth or the input dimension, which the source leaves open.
- The source derives this at the level of physics rather than as a formally rigorous proof, and says that making the perturbation expansion properly defined would need several additional assumptions (Section 10).
- The statement is about the spread of the order parameters over random initializations of the weights, at a fixed dataset and a fixed loss: it is the seed-to-seed fluctuation the page [[Randomness of learned features at finite width]] asks about, and its order in the width is the answer for the mean-field parameterization.
- The leading terms do not capture the complete finite-width distribution, especially as the number of training examples becomes comparable to the width (Section 10); the source verifies the $O(1/m)$ scaling of the square deviation empirically in Figure 3(a) for a two-layer tanh network of width $256$ trained on a single training point, over an ensemble of $1000$ networks.
- The source writes the width as `N`; this wiki writes it $m$.