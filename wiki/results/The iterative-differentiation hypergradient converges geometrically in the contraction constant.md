---
type: result
summary: The gradient of the upper objective at the t-th iterate of a contractive lower-level map converges to the true hypergradient at a geometric rate in the contraction constant.
rigor: proved
kind: theorem
provenance: published
source: "[[grazzi2020iteration]]"
locator: "Theorem 2.1"
about: ["[[Bilevel optimization]]"]
assumes: ["[[The lower-level update map is a contraction]]"]
uses: ["[[Hypergradient]]"]
independent-of: [data, target, architecture, initialization, regime]
review: draft
---

In a [[Bilevel problem]] whose lower-level update map $\Phi$ is a contraction with constant $q$ ([[The lower-level update map is a contraction]]) and whose partial derivatives $\partial_1\Phi$, $\partial_2\Phi$ and $\nabla_1 E$, $\nabla_2 E$ are Lipschitz (the source's Assumptions A3–4), let $v_t(\nu)$ be the $t$-th lower-level iterate started from a fixed point and $f_t(\nu) = E(v_t(\nu), \nu)$ the upper objective evaluated at it. Then $f_t$ is differentiable and, for every outer variable $\nu$,

$$\lVert \nabla f_t(\nu) - \nabla f(\nu) \rVert \leq \Big(c_1(\nu) + c_2(\nu)\, \frac{t}{q} + c_3(\nu)\Big)\, q^t,$$

where $c_1(\nu)$, $c_2(\nu)$ and $c_3(\nu)$ are constants that depend on $\nu$ through the bounds on $E$ and on the derivative of $\Phi$ near the solution (the source's Lemma 2.1). The error of the iterative-differentiation hypergradient therefore vanishes geometrically in $t$, with a polynomial prefactor $t/q$ that degrades as $q$ approaches $1$.

> [!notation]
> - $c$ — a bound constant that depends on the outer variable; the source writes three of them, with subscripts, in Theorem 2.1.

```quote
#### Theorem 2.1 . (ITD bound) Suppose that Assumptions A3-4 and B hold and let $t\in\mathbb{N}$ with $t\geq 1$. Moreover, for every $\lambda\in\Lambda$, let $w_{t}(\lambda)$ and $f_{t}$ be defined according to Algorithm 1 and let $D_{\lambda},L_{E,\lambda}$, and $L_{\Phi,\lambda}$ be as in Lemma 2.1. Then, $f_{t}$ is differentiable and, for every $\lambda\in\Lambda$, $$\lVert{\nabla f_{t}(\lambda)-\nabla f(\lambda)}\rVert\leq\Big(c_{1}(\lambda)+c_{2}(\lambda)\frac{t}{q_{\lambda}}+c_{3}(\lambda)\Big)q_{\lambda}^{t},$$ where $\displaystyle c_{1}(\lambda) =\left(\eta_{2,\lambda}+\frac{\eta_{1,\lambda}L_{\Phi,\lambda}}{1-q_{\lambda}}\right)D_{\lambda},$ [...] $\displaystyle c_{2}(\lambda) =\left(\nu_{2,\lambda}+\frac{\nu_{1,\lambda}L_{\Phi,\lambda}}{1-q_{\lambda}}\right)L_{E,\lambda}\,D_{\lambda},$ [...] $\displaystyle c_{3}(\lambda) =\frac{L_{E,\lambda}\,L_{\Phi,\lambda}}{1-q_{\lambda}}.$
```

## Proof

The source proves Theorem 2.1 in Section 2.1: Proposition 2.1 bounds the error of the derivative of the iterate map $w_t(\lambda)$ by a geometric term plus a term that decays as $q^t$, and the bound on the gradient error follows by combining it with the Lipschitz continuity of the derivatives of $E$ and $\Phi$ (Assumptions A3–4) and the bound on the inverse of $I - \partial_1 \Phi$ from Lemma 2.2.

## Remarks

- This is the iterative-differentiation (ITD) estimate: the hypergradient is computed by differentiating the $t$ inner iterations, as [[maclaurin2015gradient]] do by reversing the training run and as the ITD-BiO of [[ji2021bilevel]] do with gradient descent.
- The bound holds at each outer variable $\nu$ separately; the constants depend on $\nu$ through the local bounds of Lemma 2.1, and the source does not state a uniform version over the domain.
- The rate is geometric in $t$ but the prefactor grows as $q \to 1$: for an ill-conditioned inner problem the contraction is slow and many iterates are needed, which is why the source turns to approximate implicit differentiation, whose error does not carry the factor $t/q$.
- The assumption is the contraction of the update map, which for a gradient-descent inner solve means a strongly convex, smooth inner loss; the bound says nothing about the convergence of an outer algorithm that uses these estimates.