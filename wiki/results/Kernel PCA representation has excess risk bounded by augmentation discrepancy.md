---
type: result
kind: proposition
summary: A constrained empirical risk minimizer on the top eigenfunctions of the positive-pair kernel has excess risk at most a sampling term plus the square root of the target's positive-pair discrepancy divided by the spectral gap.
rigor: proved
provenance: published
source: "[[johnson2023contrastive]]"
locator: "Proposition 4.2"
assumes: ["[[Approximate view-invariance of the target]]"]
independent-of: [initialization]
about: ["[[Contrastive learning theory]]"]
review: draft
---

Let $(a_i,y_i)_{i=1}^n$ be i.i.d. samples of augmented views and labels, and let the lowest-risk predictor $g^\star\in\arg\min_g \mathbb{E}[|g(a)-y|]$ satisfy [[Approximate view-invariance of the target]] with parameter $\varepsilon$. Expand $g^\star=\sum_i\beta_i^\star \psi_i$ in the orthonormal eigenfunctions $\psi_i$ of the positive-pair Markov chain with eigenvalues $\lambda_1\geq\lambda_2\geq\dots$, and let $r^\star_r(a)=(\psi_1(a),\dots,\psi_r(a))$ be the representation formed by the top $r$ eigenfunctions. For any $\zeta\geq0$, let $\hat\beta_\zeta$ minimize the empirical absolute-error risk over $\lVert\beta\rVert_2\leq \zeta$:

$$\hat\beta_\zeta\in\arg\min_{\lVert\beta\rVert_2\leq \zeta}\frac{1}{n}\sum_{i=1}^n\left|\beta^\top r^\star_r(a_i)-y_i\right|.$$

Then the expected excess risk $\mathcal{E}(\hat\beta_\zeta)$ over the risk of $g^\star$ satisfies

$$\mathbb{E}\left[\mathcal{E}(\hat\beta_\zeta)\right]\leq\frac{2r\zeta}{\sqrt n}+\sqrt{r}\left(\lVert\beta^\star\rVert_2-\zeta\right)_+ + \sqrt{\frac{\varepsilon}{2(1-\lambda_{r+1})}},$$

where the positive part keeps a positive argument unchanged and replaces a negative one by zero.

```quote
Let $(A_{i},Y_{i})_{i=1}^{n}$ be i.i.d. samples, choose $R\geq 0$, and consider the constrained empirical risk minimizer $\hat{\beta}_{R}\in\argmin_{\|\beta\|_{2}\leq R}n^{-1}\sum_{i=1}^{n}\lvert\left\langle\beta,r^{*}_{d}(A_{i})\right\rangle-Y_{i}\rvert$. Then the expected excess risk of $\hat{\beta}_{R}$ is bounded by:

$$\mathbb{E}\left[{\mathcal{E}(\hat{\beta}_{R})}\right]\leq\frac{2dR}{\sqrt{n}}+\sqrt{d}(\|\beta^{*}\|_{2}-R)_{+}+\sqrt{\frac{\varepsilon}{2(1-\lambda_{d+1})}}$$

where $\mathcal{E}(\beta):=\mathcal{R}(\beta)-\mathcal{R}^{*}$ is the excess risk and $(x)_{+}:=\max\{x,0\}$.
```

> [!notation]
> - $\psi$ — an orthonormal eigenfunction of the positive-pair Markov chain; $\psi_i$ is the $i$-th eigenfunction and $\lambda_i$ its eigenvalue.
> - $r$ — the number of eigenfunctions in the representation; the source writes `d`.
> - $r^\star_r$ — the representation formed by the first $r$ eigenfunctions.
> - $\beta,\beta^\star$ — the coefficients of a linear predictor and of $g^\star$ in the eigenbasis.
> - $\mathcal{E}$ — the excess risk of a linear predictor over the risk of $g^\star$.
> - $\zeta$ — the radius bound on the coefficient norm.

## Proof

The proof is in Appendix D of [[johnson2023contrastive]]: the third term follows from Proposition 3.1 of that paper, which expresses the positive-pair discrepancy of $g^\star$ as $\sum_i(2-2\lambda_i)\beta_i^{\star 2}$; the first term is a Rademacher/uniform-convergence bound, and the second is the approximation error from the coefficient-norm constraint.

## Remarks

- The third term does not depend on $n$ and bounds the approximation error incurred by using only the first $r$ eigenfunctions. If the augmentation preserves the label exactly, $\varepsilon=0$ and the term vanishes.
- The result is an upper bound for linear predictors on the top eigenfunctions of the population positive-pair kernel; the source's empirical section studies learned approximations to that kernel on synthetic tasks, and its analysis assumes the same view distribution at pretraining and downstream.
- For a target whose best predictor changes when an augmentation changes the class, the positive-pair discrepancy $\varepsilon$ is positive; the source argues in Appendix A that, provided the label is independent of the augmentation given the original input, a good label predictor has positive-pair discrepancy at most twice its squared prediction error.
