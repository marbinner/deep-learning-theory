---
type: result
summary: A piecewise-linear fit of a smooth Lipschitz function on a d-dimensional cube with p pieces has a squared error proportional to p to the minus four over d, so a model-size exponent of four over the dimension.
rigor: heuristic
provenance: published
source: "[[sharma2020neural]]"
locator: "Section 2.1, Eqs. (2.1) to (2.4)"
assumes: ["[[Data on a manifold of intrinsic dimension d]]", "[[Noiseless Lipschitz target function]]", "[[Rectified linear activation]]", "[[Squared loss]]", "[[The dataset is effectively infinite]]"]
independent-of: [initialization, algorithm]
shows: ["[[Neural scaling laws]]"]
uses: ["[[Power-law scaling of the test loss]]"]
models: []
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Theory of neural scaling laws]]"]
supports: ["[[The model-size scaling exponent is at least four over the intrinsic dimension of the data manifold]]"]
review: draft
---

Let the inputs lie on a $d_{\mathrm{ID}}$-dimensional cube, let the labels be a [[Noiseless Lipschitz target function|Lipschitz target]] on it that is smooth with bounded derivatives, and fit them with a piecewise-linear function of $p$ pieces, each on a cell of side $s$, on the [[Squared loss]], in [[The dataset is effectively infinite|the infinite-data limit]]. Then the squared error of the fit is proportional to $s^{4}$, and since $p = s^{-d_{\mathrm{ID}}}$,

$$R(p) \propto p^{-4/d_{\mathrm{ID}}}.$$

The exponent of the model-size power law of [[Power-law scaling of the test loss]] is therefore four over the dimension of the domain. A network with [[Rectified linear activation|rectified linear units]] produces a piecewise-linear function, which is why the calculation is taken to apply to it.

> [!notation]
> - $s$ — the side of one cell of the piecewise-linear approximation.

```quote
as $s^{4}$. We would predict

$\displaystyle L(N)\propto\frac{1}{N^{4/d}}$

(2.4)

This will be important later, since networks with ReLU activations produce piecewise linear functions.
```

## Derivation

In the source. A piecewise-linear function agrees with a smooth target to first order at the centre of a cell, so the deviation of the fit from the target on a cell is quadratic in its side, proportional to $s^{2}$, and the squared error is quartic, $s^{4}$. The number of cells of side $s$ that fill a $d_{\mathrm{ID}}$-dimensional cube is $s^{-d_{\mathrm{ID}}}$, so a fit with $p$ pieces has $s = p^{-1/d_{\mathrm{ID}}}$ and error proportional to $p^{-4/d_{\mathrm{ID}}}$. The paper presents this as a scaling estimate and writes that it "would predict" the exponent; it is not a proved bound on the error of a trained network.

## Remarks

- The source states the same calculation for piecewise-constant fits, where the deviation is linear in the cell side and the exponent is $2/d_{\mathrm{ID}}$, and for a loss that is the absolute difference raised to a power, where the exponent is twice that power over the dimension (Eqs. (2.2) to (2.3) and Section 3.2.2).
- The calculation is about the best approximation with $p$ pieces, not about a network trained by a particular algorithm. The step from $p$ pieces to $p$ parameters is the source's assumption that the number of independent degrees of freedom, rather than the number of linear regions, sets the capacity (Section 2.2).
- The exponent is a rate for the error against a generic smooth target. The source says that a target with a simple, non-generic structure can be approximated faster, so the bound is attained only in the generic case (Section 2.2.1).
- The source writes the number of pieces as `N` and the dimension as `d`; this note writes $p$ and $d_{\mathrm{ID}}$.
