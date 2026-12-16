---
type: result
summary: If the quotient linearized SGD map is one-step mean-square non-expansive at an interpolation solution, then quotient flatness is at most twice the batch size divided by the learning rate.
rigor: proved
kind: theorem
provenance: published
source: "[[miyagawa2026symmetry]]"
locator: "Theorem 4.2"
assumes: ["[[Function-preserving group action on the parameters]]", "[[Interpolation solution of the square loss]]", "[[One-step mean-square quotient linear stability]]"]
uses: ["[[Quotient flatness]]"]
independent-of: [data, target, initialization, regime]
quantity: ["[[Quotient flatness]]"]
about: ["[[Flat minima]]"]
review: draft
---

Under a [[Function-preserving group action on the parameters]], let $[\theta_\star]$ be an [[Interpolation solution of the square loss]] that is [[One-step mean-square quotient linear stability|one-step mean-square quotient linearly stable]] for quotient stochastic gradient descent with batch size $B$ and learning rate $\eta$. Then the [[Quotient flatness]] satisfies

$$\mathrm{Flat}^{Q}([\theta_\star]) \le \frac{2B}{\eta}.$$

> [!notation]
> - $M_{\mathcal{I}}$ — the Jacobian of one quotient SGD step on the mini-batch $\mathcal{I}$.
> - $\mathcal{I}$ — a mini-batch of training indices.
> - $\mathrm{Id}$ — the identity map on the tangent space.

```quote
#### Theorem 4.2 (Mean-square quotient stability implies quotient flatness bound)

Assume Definition 2. Then
$\mathrm{Flat}^{Q}([\theta_{\star}])\leq\frac{2B}{\eta}.$
The proof is provided in Appendix 0.A.3.
```

## Proof

The source writes the quotient linearized SGD Jacobian as $M_I = \mathrm{Id} - \eta A_I$, where $A_I$ is the average of the rank-one operators formed from the quotient gradients, and expands the one-step mean-square condition into a trace inequality. Taking the trace yields the bound $\mathrm{Flat}^Q([\theta_\star]) \le 2B/\eta$ (Appendix 0.A.3).

## Remarks

- The source gives the sufficient condition $\lambda_{\max}(A_I) \le 2/\eta$ for every mini-batch and says the condition is local near a converged interpolation solution rather than global along a trajectory (Section 4.1).
- Theorem 4.3 and Corollary 1 extend the argument to higher-order quotient moments.
