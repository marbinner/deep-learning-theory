---
type: result
summary: In the Gaussian model with noise variance of order the square root of the dimension, every learning algorithm has robust error at least one half from fewer than of order the square root of the dimension samples.
rigor: proved
kind: theorem
provenance: published
source: "[[schmidt2018adversarially]]"
locator: "Theorem 6, and Corollary 23 in Appendix A.2"
assumes: ["[[Gaussian model of robust classification]]"]
uses: ["[[Robust classification error]]"]
independent-of: [algorithm, architecture, initialization, objective]
shows: ["[[Sample complexity gap of robust classification]]"]
quantity: ["[[Robust classification error]]"]
models: ["[[Gaussian mixture classification]]"]
review: draft
---

Let $S = \{(x_i, y_i)\}_{i=1}^{n}$ be drawn independently from the [[Gaussian model of robust classification]] with class mean $v^\star$ drawn from $\mathcal{N}(0, I_d)$ and noise variance $\nu$ of order $\sqrt{d}$, and let $f_n$ be the binary classifier that any learning algorithm produces from $S$. Then the expected [[Robust classification error|robust classification error]] of $f_n$ against $\ell_\infty$ perturbations of radius $\varepsilon$ is at least

$$\frac{1}{2}\left(1 - \frac{1}{d}\right)$$

whenever

$$n \le c\,\frac{\varepsilon^{2}\sqrt{d}}{\log d}$$

for a universal constant $c > 0$. The expectation is over the class mean, the sample and the fresh example.

```quote
Let $g_{n}$ be any learning algorithm, i.e., a function from $n$ samples to a binary classifier $f_{n}$.
Moreover, let $\sigma=c_{1}\cdot d^{\nicefrac{{1}}{{4}}}$, let $\varepsilon\geq 0$, and let $\theta\in\mathbb{R}^{d}$ be drawn from $\mathcal{N}(0,I)$.
We also draw $n$ samples from the $(\theta,\sigma)$-Gaussian model.
Then the expected $\ell_{\infty}^{\varepsilon}$-robust classification error of $f_{n}$ is at least $(1-\nicefrac{{1}}{{d}})\frac{1}{2}$ if

$$n\;\leq\;c_{2}\frac{\varepsilon^{2}\,\sqrt{d}}{\log d}\;.$$
```

## Proof

In the source, Corollary 23 of Appendix A.2, from the posterior argument of Section 3. Given the sample, the posterior on the class mean is Gaussian, so the posterior on a fresh positive example and the posterior on a fresh negative example are two Gaussians with opposite means and the same variance: they are translates of one centred Gaussian. The adversary shifts each of them to the origin by its own mean, a perturbation that depends on the sample but not on the fresh example. Since the classifier's two decision regions partition the space, one of them holds at least half of the centred Gaussian, so the two misclassification probabilities average to at least one half. The lower bound holds for every classifier, so no learning algorithm and no classifier family avoids it.

## Remarks

- The source writes the class mean as `\theta^{\star}` and the noise scale as `\sigma`, with $\sigma = c_1 d^{1/4}$, so that the variance $\sigma^2$ is of order $\sqrt{d}$; this note writes $v^\star$ and $\nu$ for the two, as in [[Gaussian model of robust classification]].
- The bound is on the expected error over a class mean drawn from the standard normal, so it is a minimax statement: for every algorithm there are class means for which it fails. The source notes that an algorithm could do better on the class means that correspond to real data by using prior information about them.
- The error of one half is the largest that a lower bound of this kind can give, and it is attained by the constant classifier, which is perfectly robust on one of the two classes. The source says that whether a stronger bound holds for classifiers with high standard accuracy is open.
- The statement is about a lower bound on the number of samples; the range of $n$ is its content and is not a condition on the regime that another result could share. The dimension is large in the sense that the logarithm of $d$ is smaller than $\sqrt{d}$, and the bound holds for every $d \ge 2$ with the constant of the source.
