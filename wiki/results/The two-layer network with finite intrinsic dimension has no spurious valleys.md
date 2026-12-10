---
type: result
summary: A two-layer network whose data has finite upper intrinsic dimension and whose width is at least that dimension has no spurious valleys, for any convex loss.
rigor: proved
kind: theorem
provenance: published
source: "[[venturi2019spurious]]"
locator: "Theorem 8"
assumes: ["[[A convex loss]]", "[[Continuous activation]]", "[[An activation of finite upper intrinsic dimension]]"]
independent-of: [target, initialization, algorithm, regime]
excludes: ["[[Spurious valley]]"]
uses: ["[[Spurious valley]]"]
models: ["[[Two-layer network]]"]
review: draft
---

Let the network be a two-layer network of width $m$ with a [[Continuous activation|continuous]] activation $\varphi$ and any convex loss, and let the inputs and labels be any random pair $(x, y)$ whose filter functions are square integrable. Suppose the pair has finite upper intrinsic dimension $\dim^\ast(\varphi, x) < \infty$ and the width satisfies $m \ge \dim^\ast(\varphi, x)$, the pair's dimension and not a dimension of the activation alone. Then the training objective $\mathcal{L}(\theta)$ has no [[Spurious valley|spurious valley]]: every sublevel set is a union of path-connected pieces that each contain a global minimum, so from any initialization there is a path along which the loss never rises that ends at a global minimum.

```quote
For any continuous activation function $\sigma$ and r.v. ${\mathbf{X}}\in\mathcal{R}_{2}(\sigma,n)$ with finite upper intrinsic dimension $\mathrm{dim}^{*}(\sigma,{\mathbf{X}})<\infty$, the loss function [...] for one-hidden-layer NNs ${\boldsymbol{\Phi}}({\mathbf{x}};{\boldsymbol{\theta}})={\mathbf{U}}\sigma({\mathbf{W}}{\mathbf{x}})$ admits no spurious valleys in the over-parame- trised regime $p\geq\mathrm{dim}^{*}(\sigma,{\mathbf{X}})$.
```

## Proof

In the source, Section 3, Theorem 8 and its proof sketch there and in Appendix A.1. The proof maps any parameter to one whose filter functions form a basis of the linear space that the source's Definition 3 spans, and then moves the output layer along a straight line to a global minimum; convexity of the loss makes that segment a descent path.

## Remarks

- The source writes the activation as `σ`, the width as `p` and the input dimension as `n`; this note writes them $\varphi$, $m$ and $d$, the wiki's symbols. The source's upper intrinsic dimension is that of the *pair* of activation and input — the dimension of the functional space the filter functions span, taken inside the square-integrable functions of the input, which depends on the input distribution — and the source writes the set of input distributions with finite second moments of every filter function with a script R of its own, subscripted 2 and with the activation and the input dimension; the wiki writes no symbol for it and leaves it to the source's Definition 3.
- The theorem is about [[Spurious valley|spurious valleys]], not about individual local minima: a valley-free landscape can still hold local minima that are not global, though the source notes that the absence of spurious valleys implies the absence of strict spurious local minima (its Property P.1, Section 2.1).
- The width condition $m \ge \dim^\ast(\varphi, x)$ is the overparameterization the theorem needs, and it is the pair's dimension. For an activation whose level-$d$ upper intrinsic dimension $\dim^\ast(\varphi, d)$ — the supremum of $\dim^\ast(\varphi, x)$ over input distributions — is finite, every pair's dimension is finite and at most it, and the source's Lemma 4 says this happens exactly when $\varphi$ is a polynomial, with $\dim^\ast(\varphi, d) = O(d^{\operatorname{deg} \varphi})$; that is Corollary 10. For empirical risk minimization on a finite sample the pair is discrete, its dimension is at most the number of points, and the width need only reach that number (its Corollary 9).
- The result holds for any data distribution of finite pair dimension and any convex loss, so it lists `target`, `initialization`, `algorithm` and `regime` as parts it does not depend on; `data` is part of the condition, because the width is measured against the pair's dimension. It says nothing about non-convex losses, about deeper networks, or about whether a given algorithm reaches the global minimum.