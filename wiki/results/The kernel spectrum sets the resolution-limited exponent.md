---
type: result
summary: In a linear teacher-student model with random features, the loss falls with dataset size and with the number of features with the exponent of the kernel spectrum's power-law decay.
rigor: heuristic
provenance: published
source: "[[bahri2024explaining]]"
locator: "Section 2.3.2, Eq. (4), and Appendix E"
assumes: ["[[A size hierarchy between the two sizes]]", "[[Random features model (definition)]]", "[[Exact minimizer of the training objective]]", "[[Squared loss]]"]
models: ["[[Random features model]]", "[[Teacher-student setup]]"]
uses: ["[[Resolution-limited scaling]]"]
about: ["[[Neural scaling laws]]"]
review: draft
---

Consider the [[random features model (definition)]] with $m$ features, under the [[Teacher-student setup (definition)|teacher-student setup]]: the target is a linear combination of a larger pool of features, and the student uses $m$ features drawn from that pool. The student's weights are initialized at zero and trained to convergence on the mean squared error ([[Squared loss]]), so that the fitted parameters are an exact minimizer of the training objective ([[Exact minimizer of the training objective]]). The scaling is taken in one of the two hierarchies of [[A size hierarchy between the two sizes]], $1 \ll m \ll n$ or $1 \ll n \ll m$. The scaling is controlled by the shared spectrum of the feature-feature or the data-data second moment matrix, with eigenvalues $\mu_i$ in decreasing order. The paper argues that, when these eigenvalues decay as a power law — as they often do,

$$\mu_i \propto i^{-(1+\beta)},$$

the test loss falls as

$$R(n) \propto n^{-\beta}, \qquad R(m) \propto m^{-\beta},$$

so that the dataset-scaling exponent and the parameter-scaling exponent are both equal to the decay exponent $\beta$ of the kernel spectrum.

```quote
We now would like to analyze the scaling behavior of our linear model in the resolution-limited regimes, that is the scaling with $P$ when $1\ll P\ll D$ and the scaling with $D$ when $1\ll D\ll P$. In these cases, the scaling is controlled by the shared spectrum of $\mathcal{C}$ or $\mathcal{K}$. [...] In this case, we will argue that the losses also obey a power law scaling, with the exponents controlled by the spectral decay factor, $1+\alpha_{K}$, [...] In other words, in this setting, $\alpha_{P}=\alpha_{D}=\alpha_{K}$. This is supported empirically in Figure 2b.
```

> [!notation]
> - $\mu_i$ — the eigenvalues of the kernel spectrum (the feature-feature or the data-data second moment matrix), in decreasing order.
> - $\beta$ — the exponent of the power-law decay of the kernel spectrum.

## Derivation

In the source. The test loss of the model, with the weights initialized at zero and the mean squared error, is written in closed form in terms of the eigenvalues $\mu_i$ and of the coefficients of the target in the feature basis. For a teacher-student target the coefficients are, on average, constant across features. Approximating the sums over features by integrals and expanding the resulting hypergeometric functions at large $n$ gives a scale `κ ∝ n^(-β)` in the closed form, a quantity `γ` that tends to a constant, and a loss proportional to `n^(-β)`. The dataset scaling $R(n) \propto n^{-\beta}$ follows without the large-exponent limit by a replica calculation (Appendix E, Eqs. (S45)–(S47)); the parameter scaling $R(m) \propto m^{-\beta}$ then follows by the exchange of the projection onto features with the projection onto training points described below.

## Remarks

- The two dependences are related by an exact exchange in the linear model: the closed form for the loss as a function of the number of features and the closed form as a function of the number of training points differ only by exchanging the projection onto features with the projection onto the training points. The source calls this the data-parameter duality, and notes that sample-wise double descent is a concrete realization of it for a simple data distribution.
- For a sufficiently smooth kernel on a $d$-dimensional manifold, a kernel that is $t$ times continuously differentiable has eigenvalues bounded above by a power that involves $d$, so its spectrum cannot decay slower than that power; in the generic case where it saturates this bound, $\beta$ is proportional to $1/d$. The deep teacher-student experiments find the interpolation exponents close to the prediction $4/d$ when both the model size and the dataset size are scanned (Section 3.1, Figure 1b).
- The derivation is asymptotic and assumes the hierarchy $1 \ll m \ll n$ or $1 \ll n \ll m$; the paper reports a breakdown of the predicted scaling when the hierarchy is lost (Section 4.1).
- The model has no feature learning; the source says linear predictors from random features describe deep networks accurately in the large-width limit, and that the kernels of finite-depth, finite-width networks evolve during training (Section 4).
