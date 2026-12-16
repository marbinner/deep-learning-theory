---
type: result
title: "The Davis–Kahan bound with a population eigen-gap"
summary: "The sines of the principal angles between the eigenspaces of a block are at most twice the perturbation, in either norm, over the population eigen-gap; the constants are sharp."
rigor: proved
kind: theorem
provenance: published
source: "[[yu2014useful]]"
locator: "Theorem 2 and Corollary 3"
uses: ["[[Symmetric matrix perturbation setting]]", "[[Eigenvalue gap]]", "[[Principal angles between subspaces]]"]
independent-of: [data, target, architecture, initialization, objective, algorithm, regime]
review: draft
---

Let $\Sigma$ and $\hat\Sigma$ be a [[Symmetric matrix perturbation setting]], with the block of eigenvalues from $r$ to $s$ separated by an [[Eigenvalue gap]] of size $\mathrm{gap}$, and let $V$, $\hat V$ be the orthonormal frames of the two eigenspaces of the block, of $q = s - r + 1$ columns. Then

$$\lVert \operatorname{Sin}(\hat V, V) \rVert_{\mathrm{F}} \le \frac{2 \min\bigl(q^{1/2} \lVert \hat\Sigma - \Sigma \rVert,\; \lVert \hat\Sigma - \Sigma \rVert_{\mathrm{F}}\bigr)}{\mathrm{gap}},$$

and there is an orthogonal $q \times q$ matrix $\hat O$ with

$$\lVert \hat V \hat O - V \rVert_{\mathrm{F}} \le \frac{2^{3/2} \min\bigl(q^{1/2} \lVert \hat\Sigma - \Sigma \rVert,\; \lVert \hat\Sigma - \Sigma \rVert_{\mathrm{F}}\bigr)}{\mathrm{gap}}.$$

In the single-index case $r = s$, with the orientation $\hat v^\top v \ge 0$, this reads

$$\lVert \operatorname{Sin}(\hat v, v) \rVert \le \frac{2 \lVert \hat\Sigma - \Sigma \rVert}{\mathrm{gap}}, \qquad \lVert \hat v - v \rVert \le \frac{2^{3/2} \lVert \hat\Sigma - \Sigma \rVert}{\mathrm{gap}}.$$

The only condition on the spectrum is the population eigen-gap: no condition is asked of the sample eigenvalues, and the constants are sharp, as the diagonal example in the source shows.

```quote
Let $\Sigma,\hat{\Sigma}\in\mathbb{R}^{p\times p}$ be symmetric, with eigenvalues $\lambda_{1}\geq\ldots\geq\lambda_{p}$ and $\hat{\lambda}_{1}\geq\ldots\geq\hat{\lambda}_{p}$ respectively. Fix $1\leq r\leq s\leq p$ and assume that $\min(\lambda_{r-1}-\lambda_{r},\lambda_{s}-\lambda_{s+1})>0$, where $\lambda_{0}:=\infty$ and $\lambda_{p+1}:=-\infty$. [...] Then

$$\|\sin\Theta(\hat{V},V)\|_{\mathrm{F}}\leq\frac{2\min(d^{1/2}\|\hat{\Sigma}-\Sigma\|_{\mathrm{op}},\|\hat{\Sigma}-\Sigma\|_{\mathrm{F}})}{\min(\lambda_{r-1}-\lambda_{r},\lambda_{s}-\lambda_{s+1})}.$$

Moreover, there exists an orthogonal matrix $\hat{O}\in\mathbb{R}^{d\times d}$ such that

$$\|\hat{V}\hat{O}-V\|_{\mathrm{F}}\leq\frac{2^{3/2}\min(d^{1/2}\|\hat{\Sigma}-\Sigma\|_{\mathrm{op}},\|\hat{\Sigma}-\Sigma\|_{\mathrm{F}})}{\min(\lambda_{r-1}-\lambda_{r},\lambda_{s}-\lambda_{s+1})}.$$
```

> [!notation]
> - $\operatorname{Sin}(\hat V, V)$ — the matrix whose diagonal entries are the sines of the principal angles between the column spaces of $\hat V$ and $V$. The source writes it `$\sin\Theta(\hat{V},V)$`.
> - $\hat O$ — the rotation of the sample eigenvectors that aligns them with the population ones in the second bound.
> - $\mathrm{gap}$ — the population eigen-gap around the block, as defined in [[Eigenvalue gap]].
> - $q$ — the number of eigenvalues in the block, $q = s - r + 1$, as declared in [[Symmetric matrix perturbation setting]].
> - $\Lambda$, $\hat\Lambda$ — the diagonal matrices of the population and sample eigenvalues $\mu_r, \dots, \mu_s$ and $\hat\mu_r, \dots, \hat\mu_s$ of the block, as the proof of the source writes them.

```figure
id: davis-kahan-bound
title: The Davis-Kahan bound against the eigen-gap
about: The bound of Theorem 2 in the single-index case, the sine of the angle between the population and the sample eigenvector at most twice the size of the perturbation over the smaller of the two population gaps, drawn as a curve against that gap, with the perturbation size as a control; the curve is the bound capped at 1 for drawing, since a sine cannot exceed 1, and the cap is not part of the theorem. The curve is a worst-case upper bound, not a measurement of any estimator; the gap runs from 0.2 to 4.
x: smaller population gap | 0.2 .. 4
y: bound on the sine | 0 .. 1
control: perturbation | size of the perturbation | 0.05 .. 0.5 step 0.05 | 0.2
let: b = min(2 * perturbation / x, 1)
series: the bound | b
```

## Proof

In [[yu2014useful]], Theorem 2 states the bound for a block of $q$ eigenvectors and Corollary 3 states the single-index case. The proof writes $\hat\Sigma\hat V - \hat V\hat\Lambda = (\hat\Sigma - \Sigma)\hat V - \hat V(\hat\Lambda - \Lambda)$, bounds the residual $\lVert \hat V\Lambda - \Sigma\hat V\rVert_{\mathrm{F}}$ by twice the perturbation — using [[Weyl's inequality]] for the operator-norm form and the Wielandt–Hoffman theorem for the Frobenius form — and compares the residual with the population eigen-gap through a Kronecker-product identity on the part of $\hat V$ orthogonal to $V$. The second bound follows from $\lVert \hat V\hat O - V\rVert_{\mathrm{F}}^2 \le 2\lVert \operatorname{Sin}(\hat V, V)\rVert_{\mathrm{F}}^2$ for the rotation $\hat O$ that aligns the two frames.

## Remarks

- The source writes the matrix size as `p`, the block size as `d` and the perturbation norms with `$\|\cdot\|_{\mathrm{op}}$` and `$\|\cdot\|_{\mathrm{F}}$`; this wiki writes the size as $n$, the block size as $q$ and the norms $\lVert \cdot \rVert$ and $\lVert \cdot \rVert_{\mathrm{F}}$. The source's `$\sin\Theta$` is the wiki's $\operatorname{Sin}$; see [[Principal angles between subspaces]].
- The bound is a worst-case statement about one pair of matrices. It says nothing about how $\hat\Sigma$ was drawn, and no probability enters it: the randomness of a sample covariance enters only through the size of $\hat\Sigma - \Sigma$ that a concentration inequality gives.
- The numerator takes the smaller of the two forms of the perturbation. For a large matrix with a small block, the source says, the operator-norm term $q^{1/2}\lVert \hat\Sigma - \Sigma\rVert$ is often much smaller than $\lVert \hat\Sigma - \Sigma\rVert_{\mathrm{F}}$, and the minimum in the numerator is then attained by the first term.
- The condition is only the population eigen-gap. The original Davis–Kahan theorem asks a gap between the population block and the sample eigenvalues immediately outside it, on both sides. A perturbation smaller than half the population gap gives Theorem 1's gap a lower bound of half the population gap, so Theorem 1 applies on that event — the source's own use of the theorem takes the sample eigenvalues to stay on their side of the population gaps with high probability — which is what removes the event the statistician has to worry about. The implication is one way: the population gap plus a small perturbation implies Theorem 1's condition; the converse is not claimed.
- The constants are sharp: the source exhibits diagonal matrices whose distance of the two eigenspaces reaches the second bound up to a factor that goes to one, and a two-by-two rotation for which both bounds are tight up to the constants $2$ and $2^{3/2}$ even when the two eigenspaces are close.
- The statement holds for any pair of symmetric matrices, whatever the model behind them; it names no model system or architecture because none is needed.

## See also

- [[Symmetric matrix perturbation setting]] — the pair of matrices the bound is about.
- [[A diagonal example shows the constants of the bound are sharp]] — the example that shows the constant of the second bound cannot be improved.