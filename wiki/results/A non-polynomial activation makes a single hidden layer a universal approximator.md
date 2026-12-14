---
type: result
summary: A network with one hidden layer and a continuous activation that is not a polynomial approximates every continuous function on the unit cube to any accuracy.
rigor: proved
kind: theorem
provenance: published
source: "[[mukerjee2026approximation]]"
locator: "Theorem 2.5"
assumes: ["[[Two-layer network (definition)]]", "[[Continuous activation]]", "[[Non-polynomial activation]]", "[[Continuous target on a compact set]]"]
independent-of: [data, initialization, objective, algorithm, regime]
shows: ["[[Universal approximation property]]"]
generalizes: ["[[Single-hidden-layer networks with a continuous sigmoidal activation approximate every continuous function on the unit cube]]"]
models: ["[[Two-layer network]]"]
architectures: ["[[Multilayer perceptron]]"]
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

Let the activation $\varphi$ be [[Continuous activation|continuous]] and let it be [[Non-polynomial activation|not a polynomial]]. Let the network be a [[Two-layer network (definition)]] with $m$ hidden units. Then for every target $f^\star$ that is [[Continuous target on a compact set|continuous on the unit cube]] $[0,1]^d$ and every accuracy $\varepsilon > 0$, there is a width $m$ and there are weights $w_j \in \mathbb{R}^d$, offsets $b_j \in \mathbb{R}$ and output weights $a_j \in \mathbb{R}$ such that

$$f_m(x) = \sum_{j=1}^{m} a_j\,\varphi(w_j^\top x + b_j)$$

satisfies $\lVert f_m - f^\star \rVert_{\infty,\,[0,1]^d} \leq \varepsilon$.

```quote
We end this subsection with a theorem from Leshno et al., (1993) that provides a necessary and sufficient condition on the activation function $\sigma$ for universal approximation.

Theorem 2.5 ( Leshno et al., (1993) , Theorem 1) . Let $\sigma:\mathbb{R}\to\mathbb{R}$ be continuous. Then the set of $1$-layer feedforward networks is dense in $C([0,1]^{d})$ with respect to the uniform norm if and only if $\sigma$ is not a polynomial.
```

> [!notation]
> - $\varepsilon$ — the accuracy of the approximation.
> - $g$ — a continuous function of one variable whose sum over directions approximates a target on $\mathbb{R}^d$.
> - $M$ — the class of locally essentially bounded activations whose points of discontinuity have closure of measure zero.

## Proof

The survey states this as Theorem 2.5 and attributes it to Leshno et al. (1993); for the proof it refers to the survey of Pinkus (1999). The four steps below are the writer's own sketch of that proof, not a quotation of either paper. This note states the direction from a non-polynomial activation to density; the other direction is [[A polynomial activation prevents a single hidden layer from being a universal approximator]], and it is the first step.

1. A polynomial activation of degree $k$ makes every unit a polynomial of degree at most $k$, so the networks cannot be dense. This is the only-if direction.
2. It is enough to prove density in one dimension. The sums $\sum_i g_i(a_i^\top x)$ with the $g_i$ continuous are dense in the continuous functions on a compact subset of $\mathbb{R}^d$, and each $g_i$ is in turn approximated on a finite interval by units in one dimension.
3. If the activation is smooth and not a polynomial, differentiating a unit $k$ times with respect to its weight puts $x^k \varphi^{(k)}(w^\top x + b)$ in the closure of the units. For each $k$ the derivative $\varphi^{(k)}$ is not identically zero, since a vanishing $k$-th derivative would make the activation a polynomial, so some value of $w^\top x + b$ makes it nonzero and $x^k$ lies in the closure. Every monomial, and hence every polynomial, is therefore in the closure, and the polynomials are dense in the continuous functions on a compact interval by the Weierstrass theorem.
4. An activation that is locally essentially bounded and whose discontinuities have closure of measure zero is handled by convolution. The convolution of the activation with a smooth mollifier lies in the closure of the units; if every such convolution were a polynomial, the activation itself would be a polynomial almost everywhere, so some convolution is smooth, non-polynomial, and Step 3 applies.

A continuous activation meets the hypotheses of Step 4, so the survey's continuous version follows.

## Remarks

- The survey states the result for a continuous activation, a stronger hypothesis than the original class $M$ of Leshno et al. (locally essentially bounded, with discontinuities whose closure has measure zero); the conclusion is the same on the unit cube.
- The theorem is an existence statement about the closure of the set of networks. It gives no bound on the width and no rate, and it says nothing about training.
- [[Single-hidden-layer networks with a continuous sigmoidal activation approximate every continuous function on the unit cube]] is the special case of a continuous sigmoidal activation: such an activation is continuous and not a polynomial.
