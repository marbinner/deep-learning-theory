---
type: result
summary: "In a random features model with min-norm interpolation, two independent first layers give predictors of equal in-distribution risk and nearly orthogonal predictions, and each has a small adversarial mean shift tripling its risk."
rigor: proved
kind: theorem
provenance: published
source: "[[damour2020underspecification]]"
locator: "Section 3.2; Appendix E.4 and E.5, Eq. (34) and Eq. (36)"
assumes: ["[[Inputs uniform on the sphere]]", "[[Linear target]]", "[[Random features model (definition)]]", "[[First-layer weights uniform on the unit sphere]]", "[[Minimum-norm least squares estimator]]", "[[Exact minimizer of the training objective]]", "[[Proportional asymptotics]]"]
shows: ["[[Underspecification]]"]
quantity: ["[[In-distribution risk]]"]
models: ["[[Random features model]]"]
frameworks: ["[[Random matrix theory]]", "[[High-dimensional asymptotics]]"]
review: draft
---

Take the [[random features model]] with [[first-layer weights uniform on the unit sphere]], [[inputs uniform on the sphere]] of radius $\sqrt{d}$ and a noiseless [[linear target]], and fit the second-layer weights by [[Minimum-norm least squares estimator|minimum-norm least squares]]: minimize $\lVert \theta \rVert$ subject to interpolating the $n$ training labels. Assume [[proportional asymptotics]] with $N/n$ fixed and $n, N, d \to \infty$, and the activation in the [[Random features model (definition)|random features definition]]'s sense with $\mu_1 = \mathbb{E}[G \varphi(G)] \neq 0$ for a standard normal $G$.

Then in the proportional limit any two independent random choices $W_1$ and $W_2$ of the first-layer weights induce trained predictors whose in-distribution risk is indistinguishable, while their prediction functions are nearly as orthogonal as they can be: the model sensitivity, the source's `S`, normalized by the risk is not far from $2$ over a large interval of the overparameterization ratio, and $S/R = 2$ is the value taken when the two error functions are orthogonal in $L^2$. Moreover, for each choice $W_0$ there is a mean shift $x_0$ of norm $\lVert x_0 \rVert \leq \Delta \ll \lVert x \rVert$, chosen adversarially with respect to $W_0$ and orthogonal to the target direction, under which the risk of the model trained with $W_0$ rises by a factor of about three while the risk of an independently drawn $W$ is barely inflated; in the limit the shift raises the risk by $\Delta^2 \mu_1^2 T(W, W_0)$, with $T$ the projection coefficient of Eq. (37) of the source: the inner product of the two models' projections orthogonal to the target, divided by the squared norm of the $W_0$ projection. The in-distribution risk itself is, in the limit, independent of which first layer was drawn.

```quote
In this limit, any two independent random choices ${\bm{W}}_{1}$ and ${\bm{W}}_{2}$ induce trained predictors $f_{{\bm{W}}_{1}}$ and $f_{{\bm{W}}_{2}}$ that have indistinguishable in-distribution error $R({\bm{W}}_{i},{\sf P})$. However, given this value of the risk, the prediction function $f_{{\bm{W}}_{1}}({\bm{x}})$ and $f_{{\bm{W}}_{2}}({\bm{x}})$ are nearly as orthogonal as they can be, and this leads to very different test errors on certain shifted distributions ${\sf P}_{\Delta}$. [...] For a given ${\bm{W}}_{0}$, a shift ${\bm{x}}_{0}$ can be chosen such that (1) it has small norm ($||{\bm{x}}_{0}||<\Delta\ll||{\bm{x}}||$), (2) it leaves the risk of an independently sampled ${\bm{W}}$ mostly unchanged ($R({\bm{W}},{\sf P}_{\Delta,{\bm{W}}_{0}})\approx R({\bm{W}},{\sf P}_{\text{train}})$), but (3) it drastically increases the risk of ${\bm{W}}_{0}$ ($R({\bm{W}}_{0},{\sf P}_{\Delta,{\bm{W}}_{0}})>R({\bm{W}}_{0},{\sf P}_{\text{train}})$).
```

> [!notation]
> - $G$ — a standard normal random variable, the argument at which the activation's parts are measured.
> - $\mu_1$ — the size of the linear part of the activation at a standard normal argument $G$: $\mathbb{E}[G \varphi(G)]$.
> - $\Delta$ — the bound on the norm of the adversarial mean shift $x_0$, small against the norm $\sqrt{d}$ of a training input.
> - $T(W, W_0)$ — the coefficient Eq. (37) of the source defines as the inner product of the two models' projections orthogonal to the target direction, divided by the squared norm of the $W_0$ projection; it measures how much a mean shift chosen for $W_0$ inflates the risk of $W$.

## Remarks

- The source derives the sensitivity formula Eq. (34) of its Appendix E as the limit of ridge regression with a penalty tending to zero after the proportional limit, and checks it against simulations at $d = 40$ averaged over 50 realizations (Appendix E.4, Figure 22 of the source).
- The appendix derives the shifted-risk formulas of Eq. (36)–(37) under a slightly more general setting than the main text: Gaussian label noise (written `s` for its scale by the source) and a ridge penalty $\lambda > 0$, with the penalty taken to zero after the proportional limit, and states the $T$ ratio for the independent model in the noiseless case. The statement above is the noiseless, vanishing-penalty case that the main text's model instantiates.
- The adversarial shift is constructed, not proved worst-case: the source leaves to future work the determination of the worst-case perturbation, and notes the shift is extremely small entrywise, $\lVert x_0 \rVert_\infty \approx \Delta \sqrt{(2 \log d)/d}$ (Appendix E.5).
- Remark 1 of the source states the in-distribution part: the asymptotic in-distribution risk of Eq. (16) is independent of $W$, so the in-distribution error is essentially the same for most choices of the first layer (Appendix E.3).
- The result is a theorem about the model system of the [[Random features model]], in the proportional asymptotics; the source reads it as an account of what its case studies measure in production pipelines, not as a theorem about them (Sections 3.2 and 9).