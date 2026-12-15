---
type: result
summary: In the proportional overparameterized regime with Gaussian features and single-index labels, the maximum-margin classifier separates the data above a threshold, its margin and prediction error converge to scalar limits.
rigor: proved
kind: theorem
provenance: published
source: "[[montanari2019generalization]]"
locator: "Theorem 3(a)–(c)"
assumes: ["[[Linear predictor]]", "[[Proportional asymptotics]]", "[[Gaussian features with a covariance spectrum of bounded eigenvalue moments]]", "[[Convergent covariance spectrum and signal alignment]]", "[[Continuous single-index label probability with full support]]"]
independent-of: [initialization, objective]
quantity: ["[[Classification error]]", "[[Margin (definition)]]"]
review: draft
---

Let the training data $(x_i,y_i)$, $i=1,\dots,n$, be i.i.d. with $x_i\sim\mathcal{N}(0,\Sigma_n)$ and labels whose conditional probability is given by the continuous single-index function of [[Continuous single-index label probability with full support]], under [[Gaussian features with a covariance spectrum of bounded eigenvalue moments]] and [[Convergent covariance spectrum and signal alignment]]. Work in the [[Proportional asymptotics|proportional regime]] $n,p\to\infty$ with $p/n\to\gamma\in(0,\infty)$, and let $\gamma_{\mathrm{sep}}$, $\kappa^\star(\gamma)$ and $\mathrm{Err}^\star(\gamma)$ be respectively the threshold $\psi^\star(0)$ and the asymptotic maximum margin and generalization error determined by Definition 5.1 of [[montanari2019generalization]] with $(\mu,\psi)=(\mu,\gamma)$. Then:

- With probability tending to one, the data are linearly separable if $\gamma>\gamma_{\mathrm{sep}}$ and are not linearly separable if $\gamma<\gamma_{\mathrm{sep}}$.
- Let $\kappa_n=\max_{\lVert\theta\rVert=1}\min_{i\le n} y_i\,\theta^\top x_i$ be the maximum margin. If $\gamma>\gamma_{\mathrm{sep}}$, then $\kappa_n\xrightarrow{\mathbb{P}}\kappa^\star(\gamma)$ as $n\to\infty$.
- Let $\hat\theta^{\mathrm{MM}}$ be the maximum-margin classifier and let $\mathrm{Err}_n=\mathbb{P}\bigl(y_{\mathrm{new}}\langle\hat\theta^{\mathrm{MM}},x_{\mathrm{new}}\rangle\le 0\bigr)$ be its prediction error on a new example. If $\gamma>\gamma_{\mathrm{sep}}$, then $\mathrm{Err}_n\xrightarrow{\mathbb{P}}\mathrm{Err}^\star(\gamma)$ as $n\to\infty$.

```quote
Consider i.i.d. data $({\boldsymbol{y}},{\boldsymbol{X}})=\{(y_{i},{\boldsymbol{x}}_{i})\}_{i\leq n}$ where ${\boldsymbol{x}}_{i}\sim\mathsf{N}({\boldsymbol{0}},{\boldsymbol{\Sigma}}_{n})$ and $\mathbb{P}\big(y_{i}=+1\big|{\boldsymbol{x}}_{i}\big)=f(\langle{\boldsymbol{\theta}}_{*,n},{\boldsymbol{x}}_{i}\rangle)$. Assume $n,p\to\infty$ with $p/n\to\psi\in(0,\infty)$, and ${\boldsymbol{\theta}}_{*,n},{\boldsymbol{\Sigma}}_{n},f$ satisfying Assumptions 1, 2, 3. (In particular, $\rho,\mu$ are defined by Assumption 2.) Let $\psi^{*}(0)$ be defined as per Eq. (5.4), and $\kappa^{*}(\mu,\psi)$, ${\rm Err}^{*}(\mu,\psi)$ be determined as per Definition 5.1. Then the following hold: $(a)$ With probability tending to one, the data are linearly separable if $\psi>\psi^{*}(0)$ and are not linearly separable if $\psi<\psi^{*}(0)$. $(b)$ Let $\kappa_{n}({\boldsymbol{y}},{\boldsymbol{X}})\equiv\max_{\|{\boldsymbol{\theta}}\|_{2}=1}\min_{i\leq n}y_{i}\langle{\boldsymbol{\theta}},{\boldsymbol{x}}_{i}\rangle$ be the maximum margin for data $({\boldsymbol{y}},{\boldsymbol{X}})$. In the overparametrized regime $\psi>\psi^{*}(0)$ we have, as $n\to\infty$, $\displaystyle\kappa_{n}({\boldsymbol{y}},{\boldsymbol{X}})\stackrel{{\scriptstyle p}}{{\to}}\kappa^{*}(\mu,\psi)\,.$ (5.13) $(c)$ Let ${\rm Err}_{n}({\boldsymbol{y}},{\boldsymbol{X}})\equiv\mathbb{P}\big(y^{\mbox{\tiny\rm new}}\langle\hat{\boldsymbol{\theta}}^{\mbox{\tiny\rm MM}}({\boldsymbol{y}},{\boldsymbol{X}}),{\boldsymbol{x}}^{\mbox{\tiny\rm new}}\rangle\leq 0\big)$ be the prediction error of the maximum margin classifier. In the overparametrized regime $\psi>\psi^{*}(0)$ we have, as $n\to\infty$, $\displaystyle{\rm Err}_{n}({\boldsymbol{y}},{\boldsymbol{X}})\stackrel{{\scriptstyle p}}{{\to}}{\rm Err}^{*}(\mu,\psi)\,.$ (5.14)
```

> [!notation]
> - $\gamma_{\mathrm{sep}}$ — the threshold of the ratio $p/n$ above which the data are linearly separable with probability tending to one.
> - $\kappa_n$ — the maximum margin of the training data.
> - $\kappa^\star$ — the limiting maximum margin in the overparameterized regime.
> - $\mathrm{Err}_n$ — the prediction error of the maximum-margin classifier.
> - $\mathrm{Err}^\star$ — its limiting generalization error.
> - $\hat\theta^{\mathrm{MM}}$ — the weight vector of the maximum-margin classifier.

## Proof

The source reduces the maximum-margin problem to a primary min-max optimization and compares it with an auxiliary scalar optimization through the convex Gaussian min-max argument (Section 6 and Appendices), with the random covariance spectrum and signal alignment encoded in the measure $\mu$ of [[Convergent covariance spectrum and signal alignment]]. Solving the scalar system gives the threshold $\gamma_{\mathrm{sep}}$, the limiting margin and the limiting prediction error.

## Remarks

- The source writes the feature dimension as `p`, the sample size as `n`, the ratio as `\psi`, the separability threshold as `\psi^{*}(0)`, and the label function as `f`. This note keeps $n$ and $p$, writes the ratio as $\gamma$ to match [[Proportional asymptotics]], the threshold as $\gamma_{\mathrm{sep}}$, and the label function as $q$ in [[Continuous single-index label probability with full support]].
- The theorem in the source also has a part (d) on the convergence in Wasserstein distance of the empirical distribution of the eigenvalues, signal alignments and projections of the maximum-margin weight vector; this note states parts (a)–(c), the margin and prediction-error limits.
- The maximum-margin classifier is the homogeneous linear predictor of [[Linear predictor]], and the theorem's regime $\gamma>\gamma_{\mathrm{sep}}$ is the overparametrized (separable) regime of the source, in which the set of zero-error classifiers is non-empty; it is defined by $\gamma>\gamma_{\mathrm{sep}}$, not by $p>n$. The result describes the exact margin-maximizing classifier, not a particular gradient descent trajectory or a loss-trained predictor.
