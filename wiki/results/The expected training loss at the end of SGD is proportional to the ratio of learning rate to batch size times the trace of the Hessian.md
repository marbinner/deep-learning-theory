---
type: result
summary: Under a quadratic approximation of the loss and a gradient covariance equal to the Hessian, the expected training loss at the stationary distribution is the learning rate over the batch size times a quarter of the trace of the Hessian.
rigor: heuristic
provenance: published
source: "[[jastrzebski2018three]]"
locator: "Section 2.2, Eqs. (8) and (9)"
assumes: ["[[Quadratic loss around a minimum with zero loss]]", "[[Gradient covariance equal to the Hessian]]", "[[Stochastic gradient descent (definition)]]", "[[Small constant learning rate]]", "[[Infinite training time]]"]
independent-of: [target, architecture, initialization]
uses: ["[[Noise scale of stochastic gradient descent]]"]
about: ["[[Implicit regularization of SGD]]"]
review: draft
---

Let $\mathcal{L}$ be a training objective with a minimum at zero loss, and let $H = \nabla_\theta^2 \mathcal{L}(\theta^\star)$ be its Hessian there. Under the quadratic approximation of the loss around that minimum, with the covariance of the per-example gradient equal to $H$, and under [[Stochastic gradient descent (definition)|stochastic gradient descent]] with a constant learning rate $\eta$ and batches of size $B < n$, the stationary distribution of the stochastic differential equation that the iteration discretizes is Gaussian in the eigenbasis of $H$, with covariance $\eta/(2B)$ times the identity in that basis. The expected training loss over that distribution is

$$\mathbb{E}[\mathcal{L}] = \frac{\eta}{4B} \operatorname{tr}(H),$$

so the ratio of the expected loss to the trace of the Hessian is proportional to the ratio $\eta/B$ of the learning rate to the batch size.

```quote
Moreover, in terms of the new parameters $\textstyle z$, the expected loss can be written as [...] where the expectation is over the stationary distribution of the OU process, and the second equality follows from the expression for the OU covariance. We see from Eq. (9) that the learning rate to batch size ratio determines the trade-off between width and expected loss associated with SGD dynamics within a minimum centred at a point of zero loss, with [...] In the experiments which follow, we compare geometrical properties of minima with similar loss values (but different generalization properties) to empirically analyze this relationship between [...]
```

## Derivation

The source derives the statement in Section 2.2 from the stochastic differential equation (5), the Ornstein–Uhlenbeck process (8) and the covariance of its stationary distribution. The loss is replaced by its quadratic approximation, and the gradient covariance by the Hessian; the expected loss is then half the sum of the eigenvalues of the Hessian times the variances of the components of the parameters in its eigenbasis.

## Remarks

- The source writes the batch size as `S`; it is $B$ here.
- The trace of the Hessian is the source's measure of the width of a minimum: a smaller trace means a wider minimum. The statement relates the expected loss at the stationary distribution to that width, and so to the noise scale.
- The statement is about the stationary distribution at infinite time; it does not say how quickly training reaches it, and the source's experiments compare endpoints of finite runs rather than samples from the stationary distribution.
