---
type: conjecture
summary: In the random features model with a finite number of samples and a finite number of neurons, the prediction error is that of polynomial regression of the degree set by the smaller of the two sizes.
status: open
provenance: published
source: "[[ghorbani2021linearized]]"
locator: "Section 3.5"
assumes: ["[[Inputs uniform on the sphere]]", "[[Noiseless labels]]", "[[Random features model (definition)]]", "[[Ridge estimator]]"]
independent-of: [initialization, regime]
uses: ["[[Random features model (definition)]]"]
about: ["[[Limitations of the kernel regime]]"]
models: ["[[Random features model]]"]
review: draft
---

Let the inputs be [[inputs uniform on the sphere]] of radius $\sqrt{d}$ and the labels the values of the target with no noise ([[noiseless labels]]). Fit the [[random features model]] with ridge regression, with a finite number of neurons and a finite number of training examples, and let $R$ be the prediction error of the fit. The authors conjecture that, for every integer $k$ and every $\gamma > 0$, if

$$d^{k+\gamma} \le \min(n, m) \le d^{k+1-\gamma},$$

where $n$ is the number of training examples and $m$ the number of neurons, then the prediction error is the same as that of fitting a polynomial of degree $k$,

$$R = \lVert \Pi_{> k} f^\star \rVert_{L_2}^2 + \lVert f^\star \rVert_{L_2}^2 \cdot o_{d,\mathbb{P}}(1),$$

with $\Pi_{> k}$ the projection onto the part of the target above degree $k$.

```quote
What happens beyond the proportional asymptotics? We conjecture that the limiting factor is given by the smallest
of $n$ and $N$. Namely, if $d^{\ell+\delta}\leq\min(n,N)\leq d^{\ell+1-\delta}$ for some positive $\delta$,
then the prediction error is the same as the one of fitting a degree-$\ell$ polynomial, i.e.
$R_{\sf RF}(f_{d},{\bm{X}},{\bm{W}},\lambda)=\|{\mathsf{P}}_{>\ell}f_{d}\|_{L^{2}}^{2}+\|f_{d}\|_{L^{2}}^{2}\cdot o_{d,\mathbb{P}}(1)$.
We leave this conjecture to future work.
```

> [!notation]
> - $\Pi_{> k}$ — the orthogonal projection of a function onto the part above degree $k$, on the sphere.
> - $\gamma$ — a positive constant, however small.

## Remarks

- The source writes `N` for the number of neurons and `\ell` for the degree; this wiki writes $m$ for the number of features, which is what the neurons of the random features model are ([[Notation for data and models]]), and $k$ for the degree.
- The source writes the projection as `P_{>ℓ}`; this note writes it $\Pi_{> k}$ because the wiki's [[Kernel methods need polynomially many samples in the degree of the target]] already uses `P` for the projection onto polynomials of a given degree, and the two are not the same symbol.
- The conjecture joins the two proven results of the source: Theorem 1 covers the limit of infinitely many neurons at finite $n$, and Theorems 3 and 4 the limit of infinitely many neurons at finite $n$ as well. Both give a degree that grows with the larger of the two sizes; the conjecture says that the smaller one decides.
- The source states the conjecture for random features regression with the ridge penalty of its Eq. (26); it does not claim it for the neural tangent kernel, nor for a network trained by gradient descent, for which no such degree bound is known.
