---
type: result
summary: The smallest excess test error any exact fit of the noisy training labels can pay is the squared norm of the label noise seen through the inverse of the Gram matrix of the whitened training inputs.
rigor: proved
kind: theorem
provenance: published
source: "[[muthukumar2020harmless]]"
locator: "Theorem 1"
assumes: ["[[Linear model with additive noise]]", "[[More parameters than samples]]", "[[Interpolation of the training data]]", "[[Exact minimizer of the training objective]]"]
independent-of: [initialization, architecture, objective]
quantity: ["[[Out-of-sample prediction risk]]"]
about: ["[[Interpolation]]"]
models: ["[[Linear regression]]"]
review: draft
---

Let the labels follow a [[linear model with additive noise]] with $m$ features and $n$ samples, the case the source treats, in which there are [[more parameters than samples]]. Let $X \in \mathbb{R}^{n \times m}$ be the matrix of the training inputs, with rank $n$, let $\Sigma$ be the covariance of the $m$-dimensional feature vector of the model, invertible as the source assumes, and let $\varepsilon \in \mathbb{R}^n$ be the vector of the label noise on the training sample. Let $\hat\theta$ be any estimator whose predictions reproduce the training labels exactly, $X\hat\theta = y$: an [[interpolation of the training data|exact fit]] of the noisy labels. Then the [[out-of-sample prediction risk]] of every such estimator satisfies

$$R_X(\hat\theta;\theta^\star) \ge \varepsilon^\top \left( X \Sigma^{-1} X^\top \right)^{-1} \varepsilon ,$$

and the bound is attained by the ideal interpolator, the exact fit that minimizes the risk. The right-hand side is the label noise seen through the inverse Gram matrix of the whitened training inputs: it is the least that any exact fit pays, and it depends on the training sample only through that matrix and the noise vector.

```quote
For any joint distribution on $(\mathbf{X},Y)$ and realization of training data matrix $\mathbf{A}_{\mathsf{train}}$ and noise vector $\mathbf{W}_{\mathsf{train}}$, the lowest possible test MSE any interpolating solution can incur is bounded below as $\mathcal{E}_{\mathsf{test}}\geq\mathcal{E}_{\mathsf{test}}^{*}$, where

$\displaystyle\mathcal{E}_{\mathsf{test}}^{*}=\mathbf{W}_{\mathsf{train}}^{\top}(\mathbf{B}_{\mathsf{train}}\mathbf{B}_{\mathsf{train}}^{\top})^{-1}\mathbf{W}_{\mathsf{train}}.$

(2)

Here, $\mathbf{B}_{\mathsf{train}}:=\mathbf{A}_{\mathsf{train}}\bm{\Sigma}^{-1/2}$ is the whitened training data matrix.
```

## Proof

In [[muthukumar2020harmless]], Theorem 1, with the proof outlined in Section 3.3, which computes the test MSE of the ideal interpolator directly. In the note's symbols, an exact fit reproduces the labels, which are the noiseless values plus the noise, so the error of the fit on a new input contains the noise term $\varepsilon^\top (X \Sigma^{-1} X^\top)^{-1} X \Sigma^{-1} x$; the ideal interpolator minimizes the remaining term over the affine set of exact fits and attains the bound.

## Remarks

- The source writes `d` for the number of features, `p` for the input dimension, `A_train` for the training matrix, `W_train` for the noise vector, and `E_test` for the test error minus the irreducible noise variance $\sigma^2$. This note writes $m$ for the features, $X$ for the training matrix and $R_X$ for the risk; the noise vector is $\varepsilon$ of [[Linear model with additive noise]], collected over the sample. The source's $\Sigma$ is the covariance of the features; it assumes it invertible. The source's setup draws the noise from the normal distribution with mean zero and variance $\sigma^2$; the bound itself is an identity in the noise vector and does not use that distribution, so this note states the noise as the noise vector of the linear model and does not assume its distribution.
- The bound holds for every exact fit, whatever estimator it is: every point of the affine set of exact fits pays at least this much. The statement is a lower bound, not a formula for any particular algorithm; the source does not name an estimator among them.
- The source states Theorem 1 for any joint distribution on the covariate-response pair, for every realization of the training matrix and the noise vector; the rank $n$ of the training matrix is the condition that makes exact fits exist. This note states it for the overparameterized case the page is about; the source discusses the case $d \sim n$ separately, in its Section B.
- The bound is a property of the training sample and the noise vector; it changes with the sample. Its order in $m$ and $n$ for Gaussian features is [[The fundamental price of interpolation is of order n over m]].