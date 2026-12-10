---
type: result
summary: Along every ray from the origin, the output of a feedforward ReLU network converges to an affine function of the distance, with a linear part fixed by the direction of the ray.
rigor: proved
kind: theorem
provenance: published
source: "[[liu2020neural]]"
locator: "Theorem 1"
assumes: ["[[Rectified linear activation]]"]
independent-of: [data, target, initialization, objective, algorithm, regime]
about: ["[[Extrapolation of neural networks]]"]
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

Let $f$ be the function computed by a feedforward network whose activation is [[Rectified linear activation|ReLU]], with any fixed depth and any fixed widths. For every unit vector $u$ there are a matrix $A_u$ and a vector $r_u$ such that

$$\lim_{z\to\infty}\bigl\lVert f(zu) - z\,A_u u - r_u\bigr\rVert = 0 .$$

The limit depends on the direction $u$ alone: along every ray from the origin, the output of the network becomes an affine function of the distance $z$, whatever the weights are and whether or not the network was trained.

> [!notation]
> - $u$ — the unit vector that names the direction of the ray.
> - $z$ — the distance along the ray from the origin, a real scalar.
> - $A_u$ — the matrix of the linear part of the output along the ray in the direction $u$; the source writes `W_u`.
> - $r_u$ — the constant vector that offsets the linear part along the ray in the direction $u$; the source writes `b_u`.

```quote
Consider a feed forward network $f_{\mathrm{ReLU}}(x)$, with arbitrary but fixed depth $h$ and widths $d_{1},...,d_{h+1}$. Then

$$\lim_{z\to\infty}||f_{\mathrm{ReLU}}(zu)-zW_{u}u-b_{u}||_{2}=0,$$

where $z$ is a real scalar, $u$ is any unit vector of dimension $d_{1}$, and $W_{u}\in\mathbb{R}^{d_{1}\times d_{h}}$ is a constant matrix only dependent on $u$ .
```

## Proof

In the source, by induction on the depth (Appendix B, where the theorem is restated as Theorem 4): for a network with one hidden layer the active set of the units is fixed once $z$ is large enough along a ray, so the network is exactly affine there, and a deeper network is a two-layer network applied to the output of the shallower one.

## Remarks

- The statement is about the function the network computes at any weights, not about training. The source concludes from it that a ReLU network cannot extrapolate a periodic function (Section 2.2).
- The theorem gives no rate and no bound on how far along the ray the affine behaviour begins; the distance depends on the weights and on the direction.
- [[xu2021how]] prove the corresponding statement with a rate for a two-layer network trained in the neural tangent kernel regime, which is the subject of [[A two-layer ReLU network in the NTK regime extrapolates linearly along every ray]].
