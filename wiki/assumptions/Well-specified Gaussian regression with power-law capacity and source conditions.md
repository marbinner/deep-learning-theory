---
type: assumption
summary: Well-specified Gaussian linear regression whose input covariance has power-law eigenvalues and whose target aligns with the eigenvectors at a possibly faster power law.
axis: [data, target]
source: "[[zhang2024does]]"
locator: "Section 4.2, Theorem 3 and Corollary 2"
review: draft
---

The training pair $(x, y)$ comes from a well-specified Gaussian distribution: the input $x$ is Gaussian with mean $0$ and covariance $\Sigma$, and the label is a linear target plus noise,

$$x \sim \mathcal{N}(0, \Sigma), \qquad y \mid x \sim \mathcal{N}(x^\top w^\star, \sigma^2),$$

with $\sigma^2 \eqsim 1$ a constant noise variance. The eigenvalues of $\Sigma$, written $(\nu_i)_{i>0}$ in nonincreasing order, satisfy a **capacity condition** with exponent $a > 1$,

$$\nu_i \eqsim i^{-a},$$

and the alignment of the target with the eigenvectors $(v_i)_{i>0}$ of $\Sigma$ satisfies a **source condition** with exponent $s > 1$,

$$\mathbb{E}\, \nu_i \langle v_i, w^\star_i \rangle^2 \eqsim i^{-s}, \qquad \mathbb{E}\, \nu_i \langle v_i, w^\star_i \rangle \langle v_j, w^\star_j \rangle = 0 \ \text{for}\ i \neq j,$$

the expectation over a prior of $w^\star$. The initialization is $w_0 = 0$, without loss of generality because the theorem that uses this condition assumes only $\lVert w_0 - w^\star \rVert_\Sigma^2 \lesssim \sigma^2$. The algorithm is minibatch stochastic gradient descent with a constant learning rate $\gamma$ on the squared loss, making one pass over the data and reporting the average of the iterates.

The source calls these the capacity and source conditions of the nonparametric linear-regression literature (Caponnetto and De Vito, 2007), recently used in the theory of scaling laws. Theorem 3 of the source needs only the well-specified Gaussian setup, the initialization condition $\lVert w_0 - w^\star \rVert_\Sigma^2 \lesssim \sigma^2$ and the learning-rate constraint; the power-law capacity and source conditions and $\sigma^2 \eqsim 1$ are the additional hypotheses Corollary 2 states. This note lists the whole conjunction that Corollary 2 assumes, as the source states it.

```quote
Let $(\nu_{i})_{i>0}$ be the eigenvalues of $\Sigma$ in nonincreasing order. Assume that $\lVert w_{0}-w^{\star}\rVert_{\Sigma}^{2}\lesssim\sigma^{2}$. Then for every $\gamma\lesssim\min\{B/\operatorname{tr}(\Sigma),1/\lVert\Sigma\rVert_{2}\}$, we have [...] Additionally assume $\sigma^{2}\eqsim 1$ and the following capacity and source conditions: $\displaystyle\text{for}\ a,s>1:\quad\nu_{i}\eqsim i^{-a},\quad\mathbb{E}\nu_{i}\langle v_{i},w^{\star}_{i}\rangle^{2}\eqsim i^{-s},\quad\mathbb{E}\nu_{i}\langle v_{i},w^{\star}_{i}\rangle\langle v_{j},w^{\star}_{j}\rangle=0\ \text{for}\ i\neq j,$ where $(\nu_{i},v_{i})_{i>0}$ are the eigenvalues and the corresponding eigenvectors of $\Sigma$, and the expectation is over a prior of $w^{\star}$.
```

> [!notation]
> - $w^\star$ — the target coefficient vector of the linear model.
> - $\nu_i$ — the $i$-th largest eigenvalue of the input covariance $\Sigma$ (as in [[Notation for data and models]]).
> - $v_i$ — the eigenvector of $\Sigma$ for $\nu_i$.
> - $a$ — the capacity exponent: the power of the decay $\nu_i \eqsim i^{-a}$.
> - $s$ — the source exponent: the power of the decay $\mathbb{E}\, \nu_i \langle v_i, w^\star_i \rangle^2 \eqsim i^{-s}$.
> - $\gamma$ — the constant learning rate of the minibatch SGD of the source; the wiki reserves $\eta$ for the learning rate.
> - $w_0$ — the initialization, set to the zero vector.

## Remarks

- The source writes the target as `\mathbf{w}^{*}`, the input covariance as `\mathbf{H}`, the eigenvalues as `\lambda_i`, the eigenvectors as `\mathbf{v}_{i}` and the source exponent as `b`; this note and its quote use the wiki's $w^\star$, $\Sigma$, $\nu_i$, $v_i$ and $s$, because `lambda` is the penalty strength in [[Notation for training]] and `b` the bias vector in [[Notation for data and models|the wiki's notation]].
- The capacity exponent $a$ and the source exponent $s$ compare the decay of the spectrum of $\Sigma$ with the decay of the target's alignment with its eigenvectors: $s \le a$ means the bias error dominates and $s > a$ the variance error (Section 4.2 of the source).
- The condition $\lVert w_0 - w^\star \rVert_\Sigma^2 \lesssim \sigma^2$ covers $w_0 = 0$ whenever $\lVert w^\star \rVert_\Sigma^2 \lesssim \sigma^2$, which the source does not require separately: it states the condition on the initialization (Theorem 3).
- This note lists the conditions of the source's least-squares analysis together, as the source states them together: the well-specified Gaussian setup that Theorem 3 uses, and the power-law capacity and source conditions that Corollary 2 adds. [[The critical batch size of minibatch SGD on least squares grows with the data size]] names it in `assumes`.