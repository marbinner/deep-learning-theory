---
type: result
summary: For a decoupled initialization that is symmetric across layers, the strength of a singular mode obeys a scalar equation whose exponent depends on the depth.
rigor: proved
kind: proposition
provenance: published
source: "[[saxe2013exact]]"
locator: "Section 2, Eqs. (14) to (17)"
assumes: ["[[Whitened inputs]]", "[[Decoupled initialization]]"]
uses: ["[[Connectivity mode]]", "[[Deep linear network (definition)]]", "[[Gradient flow on a three-layer linear network decouples into one system per singular mode]]"]
models: ["[[Deep linear network]]"]
about: ["[[Learning dynamics of deep linear networks]]"]
review: draft
---

Let a [[deep linear network (definition)|deep linear network]] with $L$ weight matrices have [[whitened inputs]] and a [[decoupled initialization]] in which, for each mode, the $L$ scalar factors are equal. Write the strength of a mode as the product

$$\rho_\alpha(t) = \prod_{l=1}^{L} \nu_l(t)$$

of one scalar factor $\nu_l$ per weight matrix, with all factors equal at $t = 0$, and let $s_\alpha$ be its singular value. Then the strength obeys

$$\frac{\mathrm{d}}{\mathrm{d}t} \rho_\alpha(t) = \eta L \, \rho_\alpha(t)^{2 - 2/L} \bigl(s_\alpha - \rho_\alpha(t)\bigr) ,$$

and the number of iterations for it to travel from $\rho_\alpha(0)$ to $\rho_\alpha(t)$ is

$$t = \frac{1}{\eta L} \int_{\rho_\alpha(0)}^{\rho_\alpha(t)} \frac{\mathrm{d}\rho}{\rho^{2 - 2/L} \bigl(s_\alpha - \rho\bigr)} .$$

At a fixed learning rate this is of order $1/L$, so the number of iterations needed to learn a mode tends to zero as the depth grows.

> [!notation]
> - $\nu_l$ — the scalar factor of one singular mode in weight matrix $l$.

## Proof

In the source. Section 2 changes variables to the singular vectors of the input-output correlation matrix at every layer, which decouples the modes as in the three-layer case; on the submanifold where all $L$ factors of a mode are equal, the gradient flow of the energy reduces to the scalar equation above. The integral above is the separation of variables of that equation, and the source states that it can be carried out for any positive integer number of layers (Section 2). Appendix B derives the optimal learning rate from the Hessian, not this integral.

## Remarks

- The equation is the three-layer one with the exponent $2 - 2/L$ in place of $2$ and the factor $L$ in place of $2$: depth changes how the mode accelerates as it grows, not the singular value that it approaches.
- The limit $L \to \infty$ at a fixed learning rate is the subject of [[Learning time in a deep linear network stays finite as depth grows]]; the equation alone does not say what learning rate an implementation can use, and a discrete iteration needs a rate small enough for stability.
- The source writes the number of layers including the input layer, so its count is one more than this note's $L$, and the difference does not matter in the limit.
