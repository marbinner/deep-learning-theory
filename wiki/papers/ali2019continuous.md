---
type: paper
title: "A Continuous-Time View of Early Stopping for Least Squares"
authors: [Alnur Ali, J. Zico Kolter, Ryan J. Tibshirani]
year: 2019
venue: "Proceedings of the Twenty-Second International Conference on Artificial Intelligence and Statistics, PMLR 89:1370-1378"
arxiv: "1810.10082"
doi:
summary: "Proves that, with the penalty calibrated as the inverse of the training time, the estimation risk of gradient flow on least squares is at most 1.69 times that of ridge regression, and gives closed forms for both."
review: draft
---

## What it shows

The paper studies [[Gradient flow (definition)|gradient flow]] on the least squares objective, from zero initialization, and compares its path with that of [[Ridge estimator|ridge regression]] under the calibration $\lambda = 1/t$ between the ridge penalty and the training time.

- The gradient flow path on the least squares loss has an exact closed form, and at each time $t$ it solves a quadratically penalized least squares problem whose penalty matrix is fixed by $t$ (Lemmas 1 and 4).
- Writing both estimators as spectral filters, the paper compares their shrinkage maps $1 - \exp(-ts)$ for gradient flow and $s/(s + \lambda)$ for ridge, and shows that no reparameterization of the penalty makes the two maps equal, while the calibration $\lambda = 1/t$ makes them grossly similar (Section 3.1).
- In finite samples, for a fixed and arbitrary design matrix and any true coefficient vector, the estimation risk of gradient flow at time $t$ is at most $1.6862$ times the estimation risk of ridge regression with penalty $1/t$, for every $t \geq 0$; the same bound holds for the Bayes risk under any prior and for the in-sample prediction risk (Theorem 1).
- The same relative bound holds for the out-of-sample prediction risk in the average (Bayes) sense over a spherical prior on the coefficient vector (Theorem 2).
- With both estimators optimally tuned, the Bayes estimation risk and the Bayes prediction risks of gradient flow lie between $1$ and $1.2147$ times those of ridge regression (Theorem 3).
- Under Marchenko-Pastur asymptotics, with $p/n \to \gamma \in (0, \infty)$, the Bayes risk of gradient flow converges almost surely to an integral over the limiting spectral distribution, with no hidden constants (Theorem 5, and Theorem 6 for the out-of-sample prediction risk).

> [!notation]
> - $s$ — a variable that runs over the eigenvalues of the sample covariance $X^\top X/n$, in the spectral shrinkage maps $1 - \exp(-ts)$ and $s/(s + \lambda)$.
> - $\gamma$ — the limit of the ratio $p/n$ of the number of parameters to the number of samples.

## Limits

- The comparison is between gradient flow and ridge regression, not between gradient descent at a finite step size and ridge: the paper states that its results transfer to discrete time through a discretization bound (Lemma 2) and does not carry the transfer out. The numerical examples use 200 tuning parameters for each path on Gaussian, Student $t$ and Bernoulli features with $n = 500$ or $1000$ and $p = 500$ or $1000$ (Section 7).
- The relative risk bound is a worst-case constant over all designs and all true coefficient vectors; the paper's numerics find a maximum ratio of 1.2164 over the path for its isotropic Gaussian setting, and it says that calibrating by the $\ell_2$ norms of the estimators gives a much tighter coupling that it leaves to future work (Section 7 and Section 8).
- The paper's title on arXiv is the one above; the proceedings version carries the title "A Continuous-Time View of Early Stopping for Least Squares Regression" (PMLR 89:1370-1378).
