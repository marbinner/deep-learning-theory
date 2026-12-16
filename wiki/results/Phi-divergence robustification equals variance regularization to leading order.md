---
type: result
summary: For a phi-divergence ball with smooth entropy and bounded loss, the worst-case expected loss equals the nominal mean plus the square root of the radius times the standard deviation, to leading order.
rigor: proved
kind: theorem
provenance: published
source: "[[kuhn2025distributionally]]"
locator: "Section 8.1, Theorem 8.4"
assumes: ["[[Phi-divergence ambiguity set]]", "[[The entropy function is twice differentiable at one with second derivative two]]", "[[The loss is bounded almost surely under the reference distribution]]"]
independent-of: [target, architecture, initialization, algorithm, regime]
uses: ["[[Phi-divergence ambiguity set]]"]
about: ["[[Distributionally robust optimization]]"]
review: draft
---

Let $\mathcal{Q}$ be a [[Phi-divergence ambiguity set|phi-divergence ambiguity set]] of radius $r$ around a reference distribution $P$, with entropy function $g$ satisfying the differentiability condition $g(1)=g'(1)=0$ and $g''(1)=2$ on a neighborhood of $1$. Suppose the loss $\ell(\theta;(x,y))$ is bounded $P$-almost surely. Then, as $r\downarrow0$,

$$\sup_{Q\in\mathcal{Q}}\mathbb{E}_{(x,y)\sim Q}[\ell(\theta;(x,y))]=\mathbb{E}_{(x,y)\sim P}[\ell(\theta;(x,y))]+r^{1/2}\operatorname{Var}_{(x,y)\sim P}[\ell(\theta;(x,y))]^{1/2}+o(r^{1/2}).$$

The extra term is the standard deviation of the loss under the reference distribution multiplied by the square root of the radius; it is commonly called a variance regularizer.

```quote
#### Theorem 8.4 (Taylor Expansion of Worst-Case Expectation) .

If ${\mathcal{P}}$ is the restricted $\phi$-divergence ambiguity set (16), the entropy function $\phi$ satisfies Assumption 8.3 and the loss $\ell(Z)$ is $\hat{\mathbb{P}}$-almost surely bounded, then we have

$\displaystyle\sup_{{\mathbb{P}}\in{\mathcal{P}}}\,{\mathbb{E}\hskip 0.43057pt}_{\mathbb{P}}[\ell(Z)]={\mathbb{E}\hskip 0.43057pt}_{\hat{\mathbb{P}}}[\ell(Z)]+r^{\frac{1}{2}}{\mathbb{V}}_{\hat{\mathbb{P}}}[\ell(Z)]^{\frac{1}{2}}+o(r^{\frac{1}{2}}).$

(156)
```

> [!notation]
> - $u$ — a density ratio near one in the Taylor expansion of $g$.

## Proof

The source proves Theorem 8.4 in Section 8.1. It uses the dual representation of the worst-case expectation over the restricted phi-divergence ambiguity set, the Taylor expansion $g(1+u)=u^2+o(u^2)$ near zero, and a perturbation of the density proportional to the centered loss to obtain matching lower and upper bounds through first order in $r^{1/2}$. The normalization $g''(1)=2$ makes the coefficient of the standard deviation equal to one.

## Remarks

- The result is asymptotic as the radius $r\to0$, under the bounded-loss condition. It gives the leading behavior of robustification for small ambiguity sets, not an exact formula at a large radius and not a finite-sample guarantee for a neural network.
- The source writes the reference distribution as `\hat{\mathbb{P}}` and its variance as `\mathbb{V}`; this note writes $P$ and $\operatorname{Var}$, following the wiki's notation. It writes the entropy function as $g$ because $\varphi$ is the activation function.
- For the Pearson chi-squared divergence with entropy function $(u-1)^2$, the source also gives an exact upper bound $\mathbb{E}_P[\ell]+r^{1/2}\operatorname{Var}_P[\ell]^{1/2}$ for finite first moment (Theorem 8.2 of [[kuhn2025distributionally]]); the expansion above shows that this mean-plus-standard-deviation form is the leading term for any smooth phi-divergence with $g''(1)=2$. The Pearson chi-squared case with entropy function $(u-1)^2$ is the [[Chi-squared divergence|chi-squared divergence]] of this wiki itself; the [[Cressie-Read divergence|Cressie-Read family]] at `k = 2` has half that normalization, $(u-1)^2/2$.
- The theorem is stated for a fixed model loss $\ell(\theta;\cdot)$; optimizing over $\theta$ and the radius is the DRO problem of [[Distributionally robust optimization (definition)]]. The ambiguity set itself is an `objective` condition in the setup of this wiki.
