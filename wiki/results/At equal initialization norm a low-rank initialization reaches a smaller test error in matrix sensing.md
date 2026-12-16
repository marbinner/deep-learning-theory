---
type: result
summary: In a numerical matrix sensing example, low-rank initializations at the same Frobenius norm as high-rank ones reach smaller test error, and high-rank initialization can fail to recover the planted matrix.
rigor: empirical
provenance: published
source: "[[eftekhari2020limitations]]"
locator: "Example 1.1 and Figures 1–3"
assumes: ["[[Matrix factorization regression]]", "[[Symmetric Gaussian sensing matrices]]", "[[Low-rank positive semidefinite target matrix]]", "[[Initializations of equal Frobenius norm and differing rank]]", "[[Thirty-dimensional rank-two matrix sensing instance]]", "[[Gradient descent (definition)]]"]
independent-of: []
unreported: []
shows: ["[[Implicit bias]]"]
quantity: []
uses: ["[[Matrix factorization regression]]"]
models: ["[[Matrix sensing]]"]
about: ["[[Initialization and rank selection]]"]
review: draft
---

Consider the symmetric matrix sensing instance of [[Thirty-dimensional rank-two matrix sensing instance]] with [[Symmetric Gaussian sensing matrices]] and a [[Low-rank positive semidefinite target matrix|positive semidefinite target]] of rank $2$ and trace $1$. Fit the square symmetric factorization $Z = UU^\top$ by [[Gradient descent (definition)|gradient descent]] with learning rate $\eta = 10^{-4}$ on the squared error, as a discretization of gradient flow, and compare initializations in [[Initializations of equal Frobenius norm and differing rank]] at each of the three Frobenius norms. Then, as reported in Figures 1–3 of [[eftekhari2020limitations]], the low-rank initialization consistently reaches a smaller test error $\lVert U_k U_k^\top - Z^\star \rVert_{\mathrm{F}}^2$ than the high-rank initialization of the same norm, with the difference more pronounced at norms $1$ and $10^{3}$. At norm $1$, the high-rank initialization is not implicitly biased towards the planted matrix: the source reports that its test error stays large and that in general gradient descent with high-rank initialization does not recover the planted model (Figure 2). At norm $10^{3}$ both test errors are large, but the low-rank initialization still has the smaller test error.

> [!notation]
> - $D$ — the side length of the matrix being recovered, $30$ in this instance.
> - $U_k$ — the factor after $k$ gradient descent steps.
> - $\mathrm{F}$ — the label of the Frobenius norm.

```quote
An equally remarkable pattern that also emerges in Figures 1-3 is the sensitivity of implicit bias to the initialization rank. In each figure, we observe that the gradient flow (3), when initialized low-rank, consistently outperforms its high-rank counterpart and displays a stronger implicit bias towards the planted model $X^{\natural}$. That is, a low-rank initialization consistently achieves a smaller test error compared to its high-rank counterpart. The difference is more pronounced in Figures 2 and 3. From another perspective, the initialization rank is another limitation of implicit bias in matrix sensing. Particularly, when the initialization is high-rank, in general the gradient descent (3) is not implicitly biased towards the planted model $X^{\natural}$, see Figure 2. These patterns are typical across parameters.
```

## Method

The source fixes a random positive semidefinite target $Z^\star$ of rank $2$ and trace $1$ in dimension $D = 30$, and a symmetric Gaussian sensing operator with $k = 4 \cdot \operatorname{rank}(Z^\star) D = 240$ measurements. It runs gradient descent on the squared measurement error with step size $\eta = 10^{-4}$ from generic initializations $U_0$ of Frobenius norm $10^{-3}$, $1$ or $10^{3}$, each at two different values of $\operatorname{rank}(U_0)$, and averages each curve over three trials. It plots the training error $\lVert \mathcal{A}(U_k U_k^\top) - v \rVert_2^2$ and the test error $\lVert U_k U_k^\top - Z^\star \rVert_{\mathrm{F}}^2$ in Figures 1–3.

## Remarks

- The source writes the side length as `d`, the number of measurements as `m`, the measurement vector as `b`, and the target as `X^{\natural}`; this note uses $D$, $k$, $v$ and $Z^\star$.
- The source calls the update (3) the gradient flow in the quoted passage, but it defines it as the gradient descent discretization of the gradient flow with step size $10^{-4}$; the numerical result is for gradient descent at that step size.
- The source does not report the rank of the limiting product for the high-rank initialization; the figure reports test error, so the example is evidence that initialization rank affects the selected solution and its generalization, not a proof that two initializations of the same norm converge to interpolants of different ranks.
- The source says the two ranks are compared at equal Frobenius norm, so the comparison holds the initialization norm fixed while varying its rank.
