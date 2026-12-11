---
type: result
summary: Along every ray from the origin, the output of a feedforward network with tanh activation converges to a constant vector that depends only on the direction of the ray.
rigor: proved
kind: theorem
provenance: published
source: "[[liu2020neural]]"
locator: "Theorem 2"
assumes: ["[[Hyperbolic tangent activation]]"]
independent-of: [data, target, initialization, objective, algorithm, regime]
about: ["[[Extrapolation of neural networks]]"]
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

Let $f$ be the function computed by a feedforward network whose activation is [[Hyperbolic tangent activation|tanh]], with any fixed depth and any fixed widths. For every unit vector $u$ there is a vector $q_u$ such that

$$\lim_{z\to\infty}\bigl\lVert f(zu) - q_u\bigr\rVert = 0 .$$

Along every ray from the origin the output of the network levels off at a constant that depends only on the direction, whatever the weights are and whether or not the network was trained.

> [!notation]
> - $u$ — the unit vector that names the direction of the ray.
> - $z$ — the distance along the ray from the origin, a real scalar.
> - $q_u$ — the constant vector that the output approaches along the ray in the direction $u$; the source writes `v_u`.

```quote
Consider a feed forward network $f_{\mathrm{tanh}}(x)$, with arbitrarily fixed depth $h$ and widths $d_{1},...,d_{h+1}$. Then

$$\lim_{z\to\infty}||f_{\mathrm{tanh}}(zu)-v_{u}||_{2}=0,$$

where $z$ is a real scalar, $u$ is any unit vector of dimension $d_{1}$, and $v_{u}\in\mathbb{R}^{d_{h+1}}$ is a constant vector that only depends on $u$.
```

## Proof

In the source, in Appendix B: for a network with one hidden layer each pre-activation is affine in $z$, so each tanh unit tends to $+1$, to $-1$, or to the tanh of its constant value along the ray; the rest of the network is continuous and maps that constant vector to a constant vector. A deeper network composes continuous maps with this one.

## Remarks

- As with the ReLU case, the statement is about the function computed at any weights, and it gives no rate.
- The source concludes that a network with either this activation or ReLU cannot extrapolate a periodic function, and argues that any continuous activation that tends asymptotically to ReLU or to tanh obeys the same kind of limit (Section 2.2).
