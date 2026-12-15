---
type: result
summary: For a convex regularized M-estimator with Gaussian measurements in proportional dimensions, the limiting squared error is the square of the minimizer of a four-variable scalar minimax optimization.
rigor: proved
kind: theorem
provenance: published
source: "[[thrampoulidis2016precise]]"
locator: "Theorem 3.1"
assumes: ["[[Regularized M-estimator]]", "[[Gaussian linear measurements with independent signal and noise]]", "[[Convex loss and convex regularizer]]", "[[Summary functionals of the Moreau envelope]]", "[[Proportional asymptotics]]"]
independent-of: [architecture, initialization]
review: draft
---

Let $\hat\theta$ be the [[Regularized M-estimator]] of $\theta^\star$ from $n$ linear measurements in $p$ dimensions with penalty $\lambda>0$, and suppose the setup satisfies [[Gaussian linear measurements with independent signal and noise]], [[Convex loss and convex regularizer]] and [[Summary functionals of the Moreau envelope]], with $\Lambda$ and $F$ the summary functions of the loss and regularizer. Take the [[Proportional asymptotics|proportional limit]] $n,p\to\infty$, and write

$$\delta=\lim_{n\to\infty}\frac{n}{p}=\frac{1}{\gamma}\in(0,\infty).$$

Assume also that $\Lambda$ and $F$ satisfy the continuity and growth conditions of Assumption 2 of [[thrampoulidis2016precise]]. If the convex-concave scalar optimization

$$\inf_{\substack{\alpha\ge 0\\ \tau_g>0}}\ \sup_{\substack{\beta\ge 0\\ \tau_h>0}} \left\{\frac{\beta\tau_g}{2}+\delta \Lambda\left(\alpha,\frac{\tau_g}{\beta}\right)-\frac{\alpha\tau_h}{2}-\frac{\alpha\beta^2}{2\tau_h}+\lambda F\left(\frac{\alpha\beta}{\tau_h},\frac{\alpha\lambda}{\tau_h}\right)\right\}$$

has a unique minimizer $\alpha_\star$, then

$$\lim_{p\to\infty}\frac{1}{p}\lVert\hat\theta-\theta^\star\rVert^2=\alpha_\star^2$$

in probability.

```quote
Let $\hat{\mathbf{x}}$ be a minimizer of the Generalized $M$-estimator in (2) for fixed ${\lambda}>0$. Further let Assumptions 1 and 2 hold. If the following convex-concave minimax scalar optimization $\displaystyle\inf_{\begin{subarray}{c}\alpha\geq 0\\ {\tau_{g}}>0\end{subarray}}~\sup_{\begin{subarray}{c}\beta\geq 0\\ {\tau_{h}}>0\end{subarray}}~~\mathcal{D}(\alpha,{\tau_{g}},\beta,{\tau_{h}}):=\frac{\beta{\tau_{g}}}{2}+\delta\cdot L\left({\alpha},{\frac{{\tau_{g}}}{\beta}}\right)-\frac{\alpha{\tau_{h}}}{2}-\frac{\alpha\beta^{2}}{2{\tau_{h}}}+{\lambda}\cdot F\left({\frac{\alpha\beta}{{\tau_{h}}}},{\frac{\alpha{\lambda}}{{\tau_{h}}}}\right).$ (3) has a unique minimizer $\alpha_{*}$, then, it holds in probability that $\lim_{n\rightarrow\infty}\frac{1}{n}\|\hat{\mathbf{x}}-\mathbf{x}_{0}\|_{2}^{2}=\alpha_{*}^{2}.$
```

> [!notation]
> - $\delta$ — the limiting number of measurements per signal dimension, $\lim n/p=1/\gamma$.
> - $\alpha$ — the outer minimization variable, whose square is the predicted normalized squared error.
> - $\tau_g$ — the inner Moreau-envelope parameter for the loss functional; the same symbol with subscript `h` is the parameter for the regularizer functional.
> - $\beta$ — the inner maximization variable multiplying the loss functional.
> - $\alpha_\star$ — the unique minimizer of the scalar optimization.

## Proof

The source reduces the estimator to a primary min-max optimization with Gaussian matrix, identifies the auxiliary optimization with the scalar optimization above by taking the Moreau envelope of the convex loss and regularizer, and applies the convex Gaussian min-max theorem ([[thrampoulidis2016precise]], Theorem 6.1 and Corollary 6.1) in Section 6 and Appendix A. The limit of the squared error follows from the limit of the scalar optimization and the convergence in probability of its minimizer's norm.

## Remarks

- The theorem is stated in the source for every minimizer $\hat\theta$ of the convex program; no uniqueness of $\hat\theta$ is required when the scalar optimization has a unique minimizer $\alpha_\star$.
- The source writes its signal dimension as `n`, its measurement count as `m`, its loss functional as `L`, and its scalar optimization value as $\mathcal{D}$; this note writes them $p$, $n$, $\Lambda$ and a displayed expression, and uses $n/p\to\delta=1/\gamma$ to match the definition $\gamma=p/n$ of [[Proportional asymptotics]].
- The theorem gives an exact limit and no finite-sample rate. Its hypotheses include the technical conditions of Assumption 2 on the summary functions, which are stated with Theorem 3.1 in the source.
