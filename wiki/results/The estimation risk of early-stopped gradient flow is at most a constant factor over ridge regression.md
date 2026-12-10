---
type: result
summary: For a fixed design and any true coefficient vector, the estimation risk of gradient flow at time t is at most 1.69 times that of ridge regression with penalty 1/t, for every t.
rigor: proved
kind: theorem
provenance: published
source: "[[ali2019continuous]]"
locator: "Theorem 1"
assumes: ["[[Linear regression (definition)]]", "[[Additive label noise with mean zero]]", "[[Gradient flow (definition)]]", "[[Zero initialization]]"]
independent-of: [data, regime]
quantity: ["[[Estimation risk]]"]
about: ["[[Early stopping]]"]
models: ["[[Linear regression]]"]
uses: ["[[Ridge estimator]]"]
review: draft
---

Let the labels of [[Linear regression (definition)|linear regression]] be $y = X\theta^\star + \varepsilon$ with the [[Additive label noise with mean zero|noise of mean zero]] and variance $\sigma^2$, for a fixed design matrix $X \in \mathbb{R}^{n \times p}$ of any rank and a true coefficient vector $\theta^\star \in \mathbb{R}^p$. Run [[Gradient flow (definition)|gradient flow]] on the least squares objective from [[zero initialization]], and let $\theta_t$ be its iterate at time $t$. Let $\theta^{\mathrm{ridge}}_{\lambda}$ be the minimizer of $\frac{1}{n}\lVert y - X\theta\rVert^2 + \lambda\lVert\theta\rVert^2$. Then for every $\theta^\star$ and every $t \ge 0$,

$$R_{\mathrm{est}}\left(\theta_t;\theta^\star\right) \le 1.6862 \; R_{\mathrm{est}}\left(\theta^{\mathrm{ridge}}_{1/t};\theta^\star\right),$$

with the [[estimation risk]] $R_{\mathrm{est}}$. The same inequality holds for the estimation risk averaged over any prior on $\theta^\star$, and for the in-sample prediction risk.

```quote
Consider the data model (9).

- (a)

For all $\beta_{0}\in\mathbb{R}^{p}$, and all $t\geq 0$,
$\mathrm{Risk}(\hat{\beta}^{\mathrm{gf}}(t);\beta_{0})\leq$
$1.6862\cdot\mathrm{Risk}(\hat{\beta}^{\mathrm{ridge}}(1/t);\beta_{0})$.

- (b)

The inequality in part (a) holds for the Bayes risk with respect to
any prior on $\beta_{0}$.

- (c)

The results in parts (a), (b) also hold for in-sample prediction risk.
```

## Proof

The source compares the $i$-th summand of the gradient flow risk with the $i$-th summand of the ridge risk at $\lambda = 1/t$. It uses the inequalities $\mathrm{e}^{-x} \le 1/(1+x)$ and $1 - \mathrm{e}^{-x} \le 1.2985\,x/(1+x)$ for $x \ge 0$ (its Lemma 7), whose squares give the constant $1.2985^2 = 1.6862$, and sums over the eigenvectors of $X^\top X/n$. Parts (b) and (c) follow by taking expectations and by the same comparison for the in-sample prediction risk.

## Remarks

- The source writes the iterate as `\hat{\beta}^{\mathrm{gf}}(t)`, the true coefficient vector as `\beta_{0}` and its risk as `\mathrm{Risk}`; this note writes $\theta_t$, $\theta^\star$ and $R_{\mathrm{est}}$.
- The theorem needs no distributional assumption on $X$ and no condition on its rank: the design is an arbitrary fixed matrix, which is why the statement lists the `data` part of its setup under `independent-of`, and it holds at every sample size and dimension, which is why it lists `regime`.
- The ridge estimator of the statement is the one of the source's Eq. (5), $(X^\top X + n\lambda I)^{-1}X^\top y$, whose penalty multiplies $\lVert\theta\rVert^2$ in the objective averaged over the samples. The wiki's [[Ridge estimator]] writes the penalty against the summed squared error, so the same estimator is its ridge estimator with penalty $n/t$.
- The constant is a worst case over designs and over $\theta^\star$, and the source's numerical examples find a maximum ratio of 1.2164 over the path in the isotropic Gaussian setting (Section 7). The paper also shows that no reparameterization of the ridge penalty makes the two shrinkage maps equal, so the bound is a comparison of two different estimators and not an identity (Section 3.1).
