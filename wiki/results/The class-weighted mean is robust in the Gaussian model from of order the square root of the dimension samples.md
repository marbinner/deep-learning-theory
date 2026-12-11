---
type: result
summary: In the Gaussian model with noise variance of order the square root of the dimension, the class-weighted mean classifies robustly with 1% error from of order the perturbation radius squared times the square root of the dimension samples.
rigor: proved
kind: theorem
provenance: published
source: "[[schmidt2018adversarially]]"
locator: "Theorem 5, and Corollary 22 in Appendix A.1"
assumes: ["[[Gaussian model of robust classification]]", "[[Class-weighted mean classifier]]", "[[Linear predictor]]"]
independent-of: [initialization, objective]
shows: ["[[Sample complexity gap of robust classification]]"]
quantity: ["[[Robust classification error]]"]
models: ["[[Gaussian mixture classification]]"]
review: draft
---

Let $S = \{(x_i, y_i)\}_{i=1}^{n}$ be drawn independently from the [[Gaussian model of robust classification]] with $\lVert v^\star \rVert = \sqrt{d}$ and noise variance $\nu$ at most of order $\sqrt{d}$, and let $f_{\hat w}$ be the [[Class-weighted mean classifier|class-weighted mean classifier]] fitted to $S$. Then with high probability $f_{\hat w}$ has [[Robust classification error|robust classification error]] at most 1% against $\ell_\infty$ perturbations of radius $\varepsilon$ if

$$n \ge \begin{cases} 1 & \text{for } \varepsilon \le \tfrac14 d^{-1/4}, \\ c\,\varepsilon^2\sqrt{d} & \text{for } \tfrac14 d^{-1/4} \le \varepsilon \le \tfrac14, \end{cases}$$

where $c > 0$ is a universal constant.

```quote
Let $(x_{1},y_{1}),\ldots,(x_{n},y_{n})$ be drawn i.i.d. from a $(\theta^{\star},\sigma)$-Gaussian model with $\lVert\theta^{\star}\rVert_{2}=\sqrt{d}$ and $\sigma\leq c_{1}d^{\nicefrac{{1}}{{4}}}$.
Let $\widehat{w}\in\mathbb{R}^{d}$ be the weighted mean vector $\widehat{w}=\frac{1}{n}\sum_{i=1}^{n}y_{i}x_{i}$.
Then with high probability, the linear classifier $f_{\widehat{w}}$ has $\ell_{\infty}^{\varepsilon}$-robust classification error at most 1% if

$$n\;\geq\;\begin{cases}1\quad&\text{ for }\;\;\varepsilon\,\leq\,\frac{1}{4}d^{-\nicefrac{{1}}{{4}}}\\
c_{2}\,\varepsilon^{2}\sqrt{d}&\text{ for }\;\;\frac{1}{4}d^{-\nicefrac{{1}}{{4}}}\,\leq\,\varepsilon\,\leq\,\frac{1}{4}\end{cases}\;.$$
```

## Proof

In the source, Corollary 22 of Appendix A.1, by Gaussian concentration: the class-weighted sample mean is close to the class mean in Euclidean norm at a rate of order the noise times the square root of the dimension over the square root of the number of samples (Lemma 13), and the source turns that closeness into a bound on the robust error through the inner product of the classifier with the class mean (Lemma 20).

## Remarks

- This is the upper bound that makes [[Robust classification of a Gaussian mixture needs of order the square root of the dimension samples]] nearly tight: the two leave a gap of at most a factor of the logarithm of the dimension.
- The standard classifier on the same model needs one sample for 1% error, so the same task needs of order $\varepsilon^2\sqrt{d}$ times as many samples for the same robust accuracy. The source states this comparison in Section 2.1.
- The source's Section 2.1 points to Corollary 23 of Appendix A.1 for this bound, which is a slip in the paper: the upper bound is Corollary 22, and Corollary 23 is the lower bound of Appendix A.2, which the paper itself compares with Corollary 22.
- The bound needs the perturbation radius to be at most a small constant and the noise variance to be at most of order $\sqrt{d}$. For a radius below $d^{-1/4}$ the perturbation is smaller than the noise of one coordinate and a single sample suffices.
- The estimator is a sample mean, so the result holds without any optimization, penalty or initialization; the source's proof is a concentration argument and does not use the training procedure.
