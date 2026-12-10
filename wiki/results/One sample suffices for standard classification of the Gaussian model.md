---
type: result
summary: In the Gaussian model with noise variance at most of order the square root of the dimension, the classifier whose weight vector is one labelled sample has standard error at most 1%.
rigor: proved
kind: theorem
provenance: published
source: "[[schmidt2018adversarially]]"
locator: "Theorem 4"
assumes: ["[[Gaussian model of robust classification]]", "[[Linear predictor]]"]
uses: ["[[Robust classification error]]"]
independent-of: [algorithm, initialization, objective, regime]
about: ["[[Robust generalization]]"]
quantity: ["[[Robust classification error]]"]
models: ["[[Gaussian mixture classification]]"]
review: draft
---

Let $(x, y)$ be drawn from the [[Gaussian model of robust classification]] with $\lVert v^\star \rVert = \sqrt{d}$ and noise variance $\nu$ at most of order $\sqrt{d}$, and let $\hat w = y\,x$ be the single labelled sample read as a weight vector. Then with high probability the [[Linear predictor|linear predictor]] $f_{\hat w}$ has [[Robust classification error|standard classification error]] at most 1%.

```quote
Let $(x,y)$ be drawn from a $(\theta^{\star},\sigma)$-Gaussian model with $\lVert\theta^{\star}\rVert_{2}=\sqrt{d}$ and $\sigma\,\leq\,c\cdot d^{\nicefrac{{1}}{{4}}}$ where $c$ is a universal constant.
Let $\widehat{w}\in\mathbb{R}^{d}$ be the vector $\widehat{w}=y\cdot x$.
Then with high probability, the linear classifier $f_{\widehat{w}}$ has classification error at most 1%.
```

## Proof

In the source, a direct consequence of Gaussian concentration (Section 2.1). The weight vector is the class mean plus a noise vector, $\hat w = v^\star + y\zeta$, and a fresh input of the same class is $x' = y v^\star + \zeta'$. Their signed inner product is

$$y\langle \hat w, x'\rangle = \lVert v^\star\rVert^2 + y\langle v^\star,\zeta'\rangle + y\langle \zeta, v^\star\rangle + \langle \zeta,\zeta'\rangle .$$

Its mean is $\lVert v^\star\rVert^2 = d$. The last term has standard deviation $\nu\sqrt{d}$ and the two cross terms $\nu^{1/2}\sqrt{d}$; with $\nu \le c^2\sqrt{d}$ the whole fluctuation is at most of order $cd$, so choosing the source's constant $c$ small enough makes the error at most 1%.

## Remarks

- The source writes the class mean as `\theta^{\star}` and the noise scale as `\sigma`; this note writes $v^\star$ and $\nu$, as in [[Gaussian model of robust classification]].
- The theorem is the standard side of the comparison: one sample, and no learning algorithm in any meaningful sense. The robust side needs of order $\varepsilon^2\sqrt{d}$ samples for the same 1% error, which is [[The class-weighted mean is robust in the Gaussian model from of order the square root of the dimension samples]].
- The source notes that the 1% is a choice for convenience and that the error can be made vanishingly small from a single sample by tuning the parameters of the model (Corollary 19).
