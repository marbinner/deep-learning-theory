---
type: result
summary: For ridge regression on random features with a linear target, the Gaussian covariates model with matched first two moments has the same asymptotic test error as the random features model.
rigor: proved
kind: theorem
provenance: published
source: "[[mei2022generalization]]"
locator: "Theorem 7"
assumes: ["[[Inputs uniform on the sphere]]", "[[Linear target plus a Gaussian process]]", "[[Random features model (definition)]]", "[[First-layer weights uniform on the sphere]]", "[[Exact minimizer of the training objective]]", "[[Proportional asymptotics]]"]
shows: ["[[Gaussian equivalence (definition)]]"]
models: ["[[Random features model]]"]
frameworks: ["[[Random matrix theory]]"]
review: draft
---

Take the setting of [[Asymptotic test error of random features ridge regression]] with the non-linear part of the target absent, so that the labels are a linear function of the input plus noise, and fix its first-layer weights $w_j$ and the coefficient vector $\beta_1$ of its target. Draw a standard Gaussian input $x \sim \mathcal{N}(0, I_d)$, a label $y = \beta_1^\top x + \varepsilon$, and a covariate vector whose $j$-th entry is

$$\mu_0 + \mu_1\,\frac{w_j^\top x}{\sqrt{d}} + \mu_\star\, z_j ,$$

with independent standard normal $z_j$. Fit the same ridge regression, with the same penalty, to $n$ independent samples of this Gaussian covariates model. Then the test error of the fitted model against the target on a new input has the same limit as that of the random features model, and that limit is the one the theorem on the random features model gives.

> [!notation]
> - $z_j$ — the Gaussian part of the feature vector, one independent standard normal entry per feature.

```quote
Remarkably, in the proportional asymptotics $N,n,d\to\infty$ with $N/d\to\psi_{1},n/d\to\psi_{2}$,
the behavior of this model is the same as the one of the nonlinear random features model studied in the rest of the paper.
In particular, the asymptotic prediction error $\mathscrsfs{R}$ is given by the same formula as in Definition 1.
[...]
Then, in the Gaussian covariates model described above, for any $\lambda>0$, we have
$R_{\rm GC}(f_{d},{\bm{X}},{\bm{\Theta}},\lambda)=(F_{1}^{2}+\tau^{2})\,\mathscrsfs{R}(\rho,\zeta,\psi_{1},\psi_{2},\lambda/\mu_{\star}^{2})+o_{d,\mathbb{P}}(1)$
[...]
where $\mathscrsfs{R}(\rho,\zeta,\psi_{1},\psi_{2},\overline{\lambda})$ is explicitly given in Definition 1.
```

## Proof

In the source, Section 7. The paper says that the proof is almost the same as that of its Theorem 2, with simplifications that come from the greater independence of the Gaussian covariates model, and does not repeat it.

## Remarks

- The source calls this the Gaussian covariates model. Its covariates are those of the [[Gaussian surrogate model]] built on a standard Gaussian input, and its label is linear in the same input; the first-layer weights and the coefficient vector of the target are those of the random features model.
- The theorem is stated for a linear target, because the construction of Section 7 takes $y = \beta_1^\top x + \varepsilon$. It does not cover the non-linear part of the target that [[Asymptotic test error of random features ridge regression]] allows, and the paper does not state it for that part.
- The Gaussian covariates model draws its inputs from the standard normal distribution, while the random features model draws them uniformly on the sphere of radius $\sqrt{d}$. The theorem therefore compares two models whose data differ, and its two prediction errors have the same limit.
- The paper writes the number of features as `N`, the first-layer weights as the rows of a matrix `\Theta`, the input as `\bm{x}` and the Gaussian term of the covariates as `\bm{w}`; its penalty is the ridge penalty of [[Asymptotic test error of random features ridge regression]], written there in the wiki's notation.
