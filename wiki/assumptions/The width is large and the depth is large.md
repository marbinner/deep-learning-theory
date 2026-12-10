---
type: assumption
summary: The width of the network is large and the depth is large, the regime in which the singular value distribution of the input-output Jacobian is computed; the pre-activations are at the fixed point of the signal-propagation recursion.
axis: regime
source: "[[pennington2017resurrecting]]"
locator: "Sections 2 and 2.2"
review: draft
---

The width of the network is large and the depth is large, and the pre-activations at every layer are taken at the fixed point $q^\star$ of the signal-propagation recursion, which the source says is a good approximation for large depth when the recursion reaches the fixed point in a few layers. The singular value distribution of the [[Input-output Jacobian|input-output Jacobian]] computed in this regime is the limit of the empirical distribution of the width, which the source checks against simulations of width $1000$; no statement in the source is a theorem at finite width.

```quote
In this section we derive expressions for the entire singular value density of the input-output Jacobian for a variety of nonlinear networks in the large-width limit. [...] Also, if we do not start at the fixed point, in many scenarios we rapidly approach it in a few layers (see [12]), so for large $L$, assuming $q^{l}=q^{*}$ at all depths $l$ is a good approximation in computing the spectrum of $\mathbf{J}$.
```

> [!notation]
> - $q^\star$ — the variance of the Gaussian limit of the pre-activations at the fixed point of the signal-propagation recursion.
> - $J$ — the input-output Jacobian, the derivative of the network's output with respect to its input.

## Remarks

- The source states the depth-dependence of the spectrum as asymptotics in the depth, Eqs. (17) and (22), "for large $L$", in the large-width limit; the two limits are taken together in the statements that assume this condition.
- The condition names two parts of the regime at once, the width and the depth, because the source computes the whole spectrum of the product of $L$ random matrices in both limits at the same time; its formulas hold for the product at finite width only as simulations, which the source reports in Figure 2.
- The condition is not the [[Infinite training time]] of an optimization run: no training is involved, and the limit is over the size of the network at initialization.
