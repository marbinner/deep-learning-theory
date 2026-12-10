---
type: result
summary: The indicator of any ellipsoid in d dimensions cannot be approximated by a two-layer network to better than order one over d to the fourth in squared error, unless its width is exponential in d.
rigor: proved
kind: theorem
provenance: published
source: "[[safran2017depth]]"
locator: "Theorem 1"
assumes: ["[[Indicator of an ellipsoid]]", "[[Universal activation]]", "[[Polynomially bounded measurable activation]]"]
independent-of: [initialization, objective, algorithm, regime]
quantity: ["[[Approximation error (definition)]]"]
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Depth separation]]"]
review: draft
---

Let the activation $\varphi$ be [[Universal activation|universal]] and [[Polynomially bounded measurable activation|polynomially bounded and measurable]], and let $f^\star$ be the [[Indicator of an ellipsoid|indicator of an ellipsoid]] with non-singular matrix $A$, offset $\omega$ and radius $r$. Then there are universal constants $c_1, c_2, c_3, c_4 > 0$ such that for every $d > c_1$ there is a density $\mu$ of a continuous probability distribution on $\mathbb{R}^d$ such that every function $f$ computed by a two-layer network of width at most $c_3\,\mathrm{e}^{c_4 d}$ satisfies

$$\int_{\mathbb{R}^d} \bigl(f^\star(x) - f(x)\bigr)^2 \mu(x) \, \mathrm{d}x \ge \frac{c_2}{d^4} .$$

```quote
The following holds for some positive universal constants
$c_{1},c_{2},c_{3},c_{4}$, and any network employing an activation function
satisfying Assumptions 1 and 2 in Eldan & Shamir (2016): For any
$d>c_{1}$, and any non-singular matrix $A\in\mathbb{R}^{d\times d}$, $\mathbf{b}\in\mathbb{R}^{d}$ and $r\in(0,\infty)$, there exists a continuous probability distribution
$\gamma$ on $\mathbb{R}^{d}$, such that for any function $g$ computed by a
2-layer network of width at most $c_{3}\exp(c_{4}d)$, and for the
function $f(\mathbf{x})=\mathbbm{1}\left\{\left\|A\mathbf{x}+\mathbf{b}\right\|\leq r\right\}$, we have

$$\int_{\mathbb{R}^{d}}\left(f(\mathbf{x})-g(\mathbf{x})\right)^{2}\cdot\gamma(\mathbf{x})d\mathbf{x}~\geq~\frac{c_{2}}{d^{4}}.$$
```

> [!notation]
> - $\mu$ — the density of the probability distribution under which the error is measured.
> - $c_1$, $c_2$, $c_3$, $c_4$ — universal constants of the bound.

## Proof

In the source, Section 3, by a reduction to the main theorem of [[eldan2016power]]. That theorem gives a radial target, a sum of indicators of shells, that no two-layer network of subexponential width approximates to constant squared error under a fixed measure. An indicator of an ellipsoid is mapped to an indicator of a ball by an affine change of variables, and a two-layer network composed with an affine map is again a two-layer network, so a two-layer network that approximated every ball indicator under every distribution to a small accuracy would approximate the radial target of the other paper under its measure to an accuracy of order the square of the dimension times the square root of that accuracy. At an accuracy of order one over the fourth power of the dimension this contradicts the theorem of that paper.

## Remarks

- The distribution is constructed with the target: it is the measure of [[eldan2016power]] pushed through the affine map of the ellipsoid. It is not a class of distributions that a reader chooses, so the statement names no condition on the data; the construction is in the proof of the source.
- The accuracy that is ruled out shrinks with the dimension as $1/d^4$. The statement is therefore a separation between a three-layer network of width of order $d^2/\sqrt{\delta}$ that reaches accuracy $\delta$ and a two-layer network of exponential width that cannot reach $1/d^4$: see [[A three-layer network approximates the unit ball indicator with polynomially many units]].
- The target is discontinuous, and the error is measured in $L_2$ under a continuous distribution, so the statement is about approximation and not about exact representation.
