---
type: result
summary: A network with one hidden layer whose activation is a polynomial computes only polynomials of bounded degree, so it cannot approximate every continuous function on the unit cube.
rigor: proved
kind: theorem
provenance: published
source: "[[mukerjee2026approximation]]"
locator: "Theorem 2.5, the only-if direction"
assumes: ["[[Two-layer network (definition)]]", "[[Polynomial activation]]", "[[Continuous target on a compact set]]"]
independent-of: [data, initialization, objective, algorithm, regime]
excludes: ["[[Universal approximation property]]"]
models: ["[[Two-layer network]]"]
architectures: ["[[Multilayer perceptron]]"]
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

Let the activation $\varphi$ be a [[Polynomial activation|polynomial of degree $k$]], and let the network be a [[Two-layer network (definition)]] with $m$ hidden units. Then every function of the form

$$f_m(x) = \sum_{j=1}^{m} a_j\,\varphi(w_j^\top x + b_j)$$

is an algebraic polynomial of total degree at most $k$. Consequently the set of functions that such networks compute is not dense in the continuous functions on the unit cube $[0,1]^d$ with respect to the uniform norm: there are [[Continuous target on a compact set|continuous targets]] on $[0,1]^d$ and accuracies that no network of this form reaches.

```quote
We end this subsection with a theorem from Leshno et al., (1993) that provides a necessary and sufficient condition on the activation function $\sigma$ for universal approximation.

Theorem 2.5 ( Leshno et al., (1993) , Theorem 1) . Let $\sigma:\mathbb{R}\to\mathbb{R}$ be continuous. Then the set of $1$-layer feedforward networks is dense in $C([0,1]^{d})$ with respect to the uniform norm if and only if $\sigma$ is not a polynomial.
```

## Proof

This is the only-if direction of the survey's Theorem 2.5. A unit with a degree-$k$ activation is a polynomial of total degree at most $k$ in the input, because a polynomial composed with an affine function is again a polynomial of no greater degree; a finite sum of such units is therefore a polynomial of degree at most $k$. The polynomials of degree at most $k$ form a finite-dimensional, and hence closed, subspace of the continuous functions on the unit cube, and they do not contain every continuous function. So the closure of the set of networks is a proper subset of the continuous functions.

## Remarks

- The threshold does not help in the polynomial case: adding an offset to a polynomial still gives a polynomial of the same degree.
- This is the converse of [[A non-polynomial activation makes a single hidden layer a universal approximator]]. Together they say that, for a continuous activation, being non-polynomial is necessary and sufficient for universal approximation.
