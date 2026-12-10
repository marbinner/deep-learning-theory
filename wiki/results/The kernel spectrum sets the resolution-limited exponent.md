---
type: result
summary: In a linear teacher-student model with random features, the loss falls with dataset size and with the number of features with the exponent of the kernel spectrum's power-law decay.
rigor: heuristic
provenance: published
source: "[[bahri2024explaining]]"
locator: "Section 2.3.2, Eq. (4), and Appendix E"
assumes: ["[[A size hierarchy between the two sizes]]", "[[The dataset is far smaller than the student]]"]
uses: ["[[Resolution-limited scaling]]", "[[Random features model (definition)]]"]
about: ["[[Neural scaling laws]]"]
review: draft
---

Consider the [[random features model (definition)]] with $m$ features, weights initialized at zero and trained to convergence on the mean squared error, in the teacher-student setting: the target is a linear combination of a larger pool of features, and the student uses $m$ features drawn from that pool. Let $\mu_i$ be the eigenvalues of the covariance of the features, in decreasing order. If they decay as a power law,

$$\mu_i \asymp i^{-(1+\beta)},$$

then the test loss falls as

$$R(n) \asymp n^{-\beta}, \qquad R(m) \asymp m^{-\beta},$$

so that the dataset-scaling exponent and the parameter-scaling exponent are both equal to the decay exponent $\beta$ of the kernel spectrum.

> [!notation]
> - $\mu_i$ — the eigenvalues of the covariance of the features, in decreasing order.
> - $\beta$ — the exponent of the power-law decay of the kernel spectrum.

## Derivation

In the source. The test loss of the model, with the weights initialized at zero and the mean squared error, is written in closed form in terms of the eigenvalues $\mu_i$ and of the coefficients of the target in the feature basis. For a teacher-student target the coefficients are, on average, constant across features. Approximating the sums over features by integrals and expanding the resulting hypergeometric functions at large $n$ gives a scale `κ ∝ n^(-β)` in the closed form, a quantity `γ` that tends to a constant, and a loss proportional to `n^(-β)`. The parameter dependence follows by the exchange of the projection onto features with the projection onto training points described below. The paper says the same exponents follow without the large-$\beta$ approximation by a replica calculation (Appendix E).

## Remarks

- The two dependences are related by an exact exchange in the linear model: the closed form for the loss as a function of the number of features and the closed form as a function of the number of training points differ only by exchanging the projection onto features with the projection onto the training points. The source calls this a duality between model-size and dataset-size scaling, and notes that sample-wise double descent is a concrete instance of it.
- For a sufficiently smooth kernel on a $d$-dimensional manifold the spectrum must decay at least as fast as $i^{-(1+t/d)}$ for a kernel that is $t$ times differentiable, since its tail is bounded above; in the generic case where it saturates this bound, $\beta$ is proportional to $1/d$. The teacher-student experiments find the dataset-scaling exponent close to $4/d$ (Section 2.2.3 and Section 3.1).
- The derivation is asymptotic and assumes the hierarchy $1 \ll m \ll n$ or $1 \ll n \ll m$; the paper reports a breakdown of the predicted scaling when the hierarchy is lost (Section 4.1).
- The model has no feature learning, so the result applies exactly only in the large-width limit, where a network behaves as a random-feature model.
