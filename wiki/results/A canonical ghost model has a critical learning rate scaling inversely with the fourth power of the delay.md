---
type: result
summary: In a one-dimensional canonical ghost model trained on a delayed-activation task, there is a critical learning rate above which gradient descent enters a no-learning zone, and it scales inversely with the fourth power of the delay.
rigor: heuristic
provenance: published
source: "[[dinc2026ghost]]"
locator: "Section II.5 and Eq. (23)"
assumes: ["[[Delayed activation task]]"]
uses: ["[[Ghost point]]", "[[Slow point]]"]
review: draft
---

In the one-dimensional canonical model of [[dinc2026ghost]] for a [[Ghost point]] on a [[Delayed activation task]], the loss as a function of the learnable scale parameter has a kink at its global optimum. If the learning rate exceeds a critical threshold, the update around this kink carries the parameter past a point of no return into a no-learning zone where the gradient vanishes and the output stays zero. After rescaling the loss to a mean-squared error, the critical learning rate scales inversely with the fourth power of the delay, so longer delays require finer learning rates ([[dinc2026ghost]], Section II.5, Eq. (23)).

```quote
Any $\alpha\geq\alpha^{*}$, the model would eventually pass the point of no return and output only zeros. Most notably, after rescaling the loss function, and subsequently the gradient, with $1/T$ to match a mean-squared error, the critical learning rate scales with an inverse power law $\alpha^{*}\sim T^{-4}$, i.e., longer delay timescales make learning progressively harder and require increasingly fine-tuned learning rates.
```

## Derivation

The source reduces the dynamics near a ghost point to the one-dimensional normal form with a constant term and a quadratic term, then solves the trajectory and the loss on a delayed-activation task in the limit of a sharp output threshold ([[dinc2026ghost]], Sections II.2-II.4). The loss has a minimum at a scale parameter proportional to the inverse square of the delay and a discontinuous derivative there; equating the overshoot of a gradient step from the minimum to the boundary of the no-learning zone gives Eq. (23) without the mean-squared-error rescaling, and the rescaling by one over the delay gives the inverse fourth power. The source verifies the threshold numerically with gradient descent on the canonical model (Section II.5, Figure 2).

## Remarks

- The result is for the one-dimensional normal-form model with a particular discontinuous-output limit, not for a general recurrent network; the source validates the critical learning rate and no-learning zone in rank-one and full-rank networks but derives the inverse-fourth-power scaling only for the canonical model.
- The source also reports two failure modes near the critical regime, vanishing gradients and oscillatory gradients near the minimum, and shows that lowering output confidence can allow recovery from the no-learning zone.
