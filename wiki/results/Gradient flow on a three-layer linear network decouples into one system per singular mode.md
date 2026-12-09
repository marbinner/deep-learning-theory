---
type: result
summary: With whitened inputs, gradient flow on a three-layer linear network splits into one independent system per singular mode of the input-output correlation matrix.
rigor: proved
kind: theorem
provenance: published
source: "[[saxe2013exact]]"
locator: "Section 1.1 and Section 1.3, Eqs. (2) to (12)"
assumes: ["[[Whitened inputs]]", "[[Decoupled initialization]]"]
uses: ["[[Deep linear network (definition)]]", "[[Input-output correlation matrix]]", "[[Connectivity mode]]"]
models: ["[[Deep linear network]]"]
about: ["[[Learning dynamics of deep linear networks]]"]
review: draft
---

Let a [[deep linear network (definition)|deep linear network]] with $L = 2$ have [[whitened inputs]] and [[input-output correlation matrix]] $C = \sum_{\alpha=1}^{r} s_\alpha u_\alpha v_\alpha^\top$, and let $a^\alpha$ and $\beta^\alpha$ be its [[connectivity mode|connectivity modes]]. Let the training loss be

$$\mathcal{L}(\theta) = \frac{1}{2n} \sum_{i=1}^{n} \bigl\lVert y_i - f(x_i;\theta) \bigr\rVert^2 ,$$

and let $t$ be continuous time, so that for a small enough learning rate $\eta$ gradient descent is approximated by the gradient flow $\frac{\mathrm{d}}{\mathrm{d}t}\theta_t = -\eta \nabla_\theta \mathcal{L}(\theta_t)$. Then the two halves of each mode obey

$$\frac{\mathrm{d}}{\mathrm{d}t} a^\alpha_t = \eta \Bigl[ \bigl(s_\alpha - \rho_\alpha(t)\bigr) \beta^\alpha_t - \sum_{\gamma \neq \alpha} \bigl(a^\alpha_t \cdot \beta^\gamma_t\bigr) \beta^\gamma_t \Bigr] ,$$

$$\frac{\mathrm{d}}{\mathrm{d}t} \beta^\alpha_t = \eta \Bigl[ \bigl(s_\alpha - \rho_\alpha(t)\bigr) a^\alpha_t - \sum_{\gamma \neq \alpha} \bigl(\beta^\alpha_t \cdot a^\gamma_t\bigr) a^\gamma_t \Bigr] ,$$

where $\rho_\alpha(t) = a^\alpha_t \cdot \beta^\alpha_t$ is the strength of mode $\alpha$.

Under a [[decoupled initialization]] the sums over $\gamma$ vanish for all $t$, so the modes evolve independently. If in addition $a^\alpha_0 = \beta^\alpha_0$ for every $\alpha$, then $a^\alpha_t = \beta^\alpha_t$ for all $t$ and

$$\frac{\mathrm{d}}{\mathrm{d}t} \rho_\alpha(t) = 2\eta \, \rho_\alpha(t) \bigl(s_\alpha - \rho_\alpha(t)\bigr) ,$$

$$\rho_\alpha(t) = \frac{s_\alpha \exp(2\eta s_\alpha t)}{\exp(2\eta s_\alpha t) - 1 + s_\alpha/\rho_\alpha(0)} ,$$

and $\lVert a^\alpha_t \rVert^2 - \lVert \beta^\alpha_t \rVert^2$ is the same for every $t$.

> [!notation]
> - $\gamma$ — a second index over the singular modes.

## Proof

In the source. Section 1.1 changes variables from the two weight matrices to the bases of output and input singular vectors and differentiates the squared error; the cross terms are the second sum in each equation. Section 1.3 imposes the decoupled initialization, which makes every dot product between different modes zero, and integrates the resulting scalar equation; the constant of motion follows from the rescaling symmetry of the energy, under which one half of a mode is multiplied by a constant and the other divided by it.

## Remarks

- The source writes the learning rate as a single Greek letter that is the wiki's symbol for the strength of a penalty; it is the learning rate $\eta$ here. It measures time in units of iterations through a time constant that is the reciprocal of the learning rate, and writes the input-output correlation matrix with a superscript notation.
- If $a^\alpha_0 \neq \beta^\alpha_0$ the mode still moves along the hyperbola on which $\lVert a^\alpha_t \rVert^2 - \lVert \beta^\alpha_t \rVert^2$ is constant; the source solves that case in its Appendix A and finds the same learning time up to a logarithmic factor when the two lengths differ by a small amount.
- The products of the two halves are what makes the dynamics nonlinear even though the network computes a linear map; the competition terms additionally couple the modes, so that modes that are not orthogonal at initialization repel each other and the strongest ones suppress the rest.
