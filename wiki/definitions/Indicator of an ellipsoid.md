---
type: definition
kind: object
summary: The function that is one inside an ellipsoid and zero outside it, the natural target of the depth-width separation of Safran and Shamir.
source: "[[safran2017depth]]"
locator: "Section 1"
review: draft
axis: target
---

Let $A \in \mathbb{R}^{d \times d}$ be non-singular, let $\omega \in \mathbb{R}^d$ and let $r > 0$. The **indicator of the ellipsoid** with matrix $A$, offset $\omega$ and radius $r$ is the function

$$f^\star(x) = \mathbf{1}\bigl\{\lVert A x + \omega \rVert \le r\bigr\}, \qquad x \in \mathbb{R}^d .$$

With $A = I_d$, $\omega = 0$ and $r = 1$ it is the indicator of the unit ball. It is the target of a depth separation because it is the composition of an affine map, a norm and a threshold: a three-layer network approximates it with polynomially many units, and a two-layer one only with exponentially many.

```quote
We prove that the indicator of the Euclidean unit ball,
$\mathbf{x}\mapsto\mathbbm{1}\left\{\left\|\mathbf{x}\right\|\leq 1\right\}$ in $\mathbb{R}^{d}$, which can be easily
approximated to accuracy $\epsilon$ using a 3-layer network with
$\mathcal{O}(d/\epsilon)$ neurons, cannot be approximated to an accuracy higher
than $\mathcal{O}(1/d^{4})$ using a 2-layer network, unless its width is
exponential in $d$. In fact, we show the same result more generally, for
any indicator of an ellipsoid $\mathbf{x}\mapsto\mathbbm{1}\left\{\left\|A\mathbf{x}+\mathbf{b}\right\|\leq r\right\}$ (where $A$ is a non-singular matrix and $\mathbf{b}$ is a vector).
```

> [!notation]
> - $A$ — the non-singular matrix that shapes the ellipsoid.
> - $\omega$ — the offset of the centre of the ellipsoid.
> - $r$ — the radius of the ellipsoid.

## Remarks

- The source writes `\mathbf{b}` for the offset $\omega$, and `\mathbf{x}` for the input. It states the result for the unit ball and then for an ellipsoid, and the definition here is the general one.
- The indicator is discontinuous, so no ReLU network represents it exactly; the statements about it are about approximation in $L_2$ under a distribution, where a discontinuity on a set of small measure costs little.
- The class of targets is the one the source calls natural: an indicator of a ball is what a test of the form "is this point within a distance of that one" computes, and the source gives that reading in its Section 3.
