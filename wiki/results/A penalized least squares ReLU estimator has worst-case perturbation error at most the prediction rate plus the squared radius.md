---
type: result
summary: A penalized least squares ReLU estimator with a split spectral norm product penalty has expected worst-case perturbation error under input perturbations of radius eta at most a constant times the prediction rate plus eta squared.
rigor: proved
kind: theorem
provenance: published
source: "[[shi2026optimal]]"
locator: "Corollary 5.2, with Theorem 5.1"
assumes: ["[[Target in a Holder ball on the unit cube]]", "[[Rectified linear activation]]"]
independent-of: [initialization, algorithm, regime]
uses: ["[[Split spectral norm product]]", "[[Squared loss]]"]
shows: ["[[Adversarial examples]]"]
quantity: ["[[Split spectral norm product]]"]
models: []
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Approximation with stable intermediate layers]]"]
review: draft
---

Let the target $f^\star$ lie in the Hölder ball of smoothness $s > d/2 + 1$ and radius $B_0$ on the unit cube, as in [[Target in a Holder ball on the unit cube]], let the inputs $x_i$ be supported on the unit cube and drawn with the label $y_i = f^\star(x_i) + \varepsilon_i$, the noise with conditional mean zero and conditional variance and the sub-Gaussian tail of the source's Assumption 1 — the source's model (1), which says nothing about the law of the noise beyond these two conditions — and let $\widehat f_n$ be the penalized least squares estimator of the source over the class of [[Rectified linear activation|ReLU]] networks with depth of order $n^{d/(2s+d)}$ times a logarithmic factor (the source's depth is $\mathcal{D}=\lceil c_D D_n\log_2(2D_n)\rceil$, where $D_n$ is the source's approximation parameter, of order $n^{d/(2s+d)}$ up to a logarithmic factor), width at least $d$ and split spectral norm product penalty of the order $n^{-2s/(2s+d)}$ times a logarithmic factor (the source's Theorem 5.1). The estimator ranges over all networks of that architecture: no norm-product budget is imposed on the fitting class, and the split spectral norm product enters as the penalty, which bounds the expected product of the fitted network ([[shi2026optimal]], Theorem 5.1). Then for every perturbation radius $\eta_\star \ge 0$ the expected worst-case squared prediction error

> [!notation]
> - $\varepsilon_i$ — the noise added to the label of the $i$-th example; the source writes it with a Greek epsilon and a subscript.
> - $D_n$ — the approximation parameter of the source's Theorem 5.1, of order $n^{d/(2s+d)}$ up to a logarithmic factor; the network depth is of order $D_n\log_2(2D_n)$; the source writes it with the capital letter D.
> - $c_D$ — the constant of the source's Theorem 5.1 that scales the approximation parameter into the network depth; the source writes it with the letter c and the subscript D.

$$\mathcal{E}_{\eta_\star}(\widehat f_n) := \mathbb{E}_x\Bigl[\sup_{\lVert z - x \rVert_2 \le \eta_\star} \bigl\{ \widehat f_n(z) - f^\star(x) \bigr\}^2 \Bigr]$$

satisfies

$$\mathbb{E}\bigl[\mathcal{E}_{\eta_\star}(\widehat f_n)\bigr] \le C\, (r_n + \eta_\star^2),$$

with $r_n$ the minimax prediction rate of order $n^{-2s/(2s+d)}$ up to a logarithmic factor and $C$ a constant that does not grow with the depth: the coefficient of $\eta_\star^2$ stays bounded as the network deepens, and when $\eta_\star^2$ is at most $r_n$ the bound gives the same prediction rate as in the unperturbed setting.

```quote
Suppose that the assumptions of Theorem 5.1 hold, and use the architecture and penalty level specified there. There exists a constant $C>0$ such that $$\mathbb{E}_{\mathcal{D}_{n}}\big\{\mathcal{E}_{\eta}(\widehat{f}_{n}^{\text{P}})\big\}\leq C(r_{n}+\eta^{2}),$$ for every $\eta\geq 0$.
```

> [!notation]
> - $s$ — the smoothness index of the target, above $d/2 + 1$; the source writes it with the letter s.
> - $\mathcal{E}_{\eta_\star}(f)$ — the worst-case squared prediction error of $f$ under perturbations of the input of radius at most $\eta_\star$, averaged over the inputs; the source writes the radius with the Greek letter eta, which the wiki reserves for the learning rate.
> - $\widehat f_n$ — the penalized least squares estimator fitted to the unperturbed sample; the source writes it with a hat, a subscript $n$ and a superscript P for the penalty.
> - $z$ — a perturbed input within $\eta_\star$ of the input $x$, over which the worst case is taken; the source writes it with the capital letter Z.
> - $r_n$ — the minimax prediction rate of the source's Theorem 5.1, of order $n^{-2s/(2s+d)}$ up to a logarithmic factor; the source writes it with the letter r and a subscript $n$.
> - $\mathcal{R}(f)$ — the prediction error, the expected squared error of $f$ against the target; the source writes it with a script letter R.

## Proof

The source's Appendix B.3: the pointwise bound $|f(z) - f(x)| \le \eta_\star\, \rho(f)$ from the split spectral norm product of the network, which gives $\mathcal{E}_{\eta_\star}(f) \le 2\{\mathcal{R}(f) - \mathcal{R}(f^\star)\} + 2\eta_\star^2 \rho(f)^2$, combined with the prediction-rate bound of Theorem 5.1 and the bound on the expected norm product.

## Remarks

- This is the page's question answered in the statistical setting: with the split spectral norm product bounded, the perturbation error pays only the squared radius, with a coefficient that does not grow with depth.
- The guarantee is for the penalized estimator as fitted, with no adversarial training; the perturbation may depend on both the input and the network.
- The bound is in expectation over the sample and over the inputs, and holds for every radius at once; it does not say what happens for a radius larger than the scale on which the target varies.