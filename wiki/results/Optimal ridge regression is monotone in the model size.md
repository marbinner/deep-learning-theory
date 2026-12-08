---
type: result
summary: For linear models that regress on a random projection of isotropic Gaussian inputs, ridge regression with the optimal penalty never gets worse in expectation when the model is made larger.
rigor: proved
kind: theorem
provenance: published
source: "[[nakkiran2021optimal]]"
locator: "Theorem 3"
assumes: ["[[Isotropic Gaussian covariates]]", "[[Linear model with additive noise]]"]
about: ["[[Double descent]]"]
models: ["[[Linear regression]]"]
review: draft
---

Let the inputs be [[isotropic Gaussian covariates]] in $\mathbb{R}^d$ and let the labels follow a [[linear model with additive noise]] in which the noise is Gaussian with variance $\sigma^2$. A model of size $p \le d$ multiplies each input by a random $p \times d$ matrix with orthonormal rows and fits ridge regression to the $n$ projected inputs. Let $\bar R$ be the expected test risk, averaged over the projection and the training set, and let $\hat\beta_p^{\mathrm{opt}}$ be the ridge estimator whose penalty $\lambda \ge 0$ minimizes $\bar R$ for that $p$. Then for every $d$, every $p < d$, every $n$, every $\sigma > 0$ and every coefficient vector,

$$\bar R\left(\hat\beta_{p+1}^{\mathrm{opt}}\right) \le \bar R\left(\hat\beta_p^{\mathrm{opt}}\right).$$

## Proof

In the source, Appendix A.2, along the lines of the proof for the sample size.

## Remarks

The source writes $p$ for the dimension of the inputs and $d$ for the size of the model. The symbols are exchanged here to follow this wiki's [[Notation|notation]], in which $d$ is the input dimension and $p$ the number of parameters.
