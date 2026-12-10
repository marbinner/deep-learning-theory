---
type: assumption
summary: The weights are drawn at the critical line of initializations, chi = 1, on which the mean squared singular value of the input-output Jacobian is one at every depth, so that gradients neither vanish nor explode on average.
axis: initialization
source: "[[pennington2017resurrecting]]"
locator: "Section 2.2, Eq. (5)"
review: draft
---

The weight matrices and biases of a deep random network are drawn at the **critical initialization** $\chi = 1$, where $\chi$ is the mean of the squared singular values of one layer's Jacobian factor. On this line the mean squared singular value of the whole [[Input-output Jacobian|input-output Jacobian]] is $\chi^L = 1$ at every depth $L$, so the back-propagated gradient neither vanishes nor explodes on average. The critical line separates the ordered phase, $\chi < 1$, where gradients vanish, from the chaotic phase, $\chi > 1$, where they explode.

```quote
Indeed, the mean squared singular value of [...] was shown simply to be [...] in [12, 13], so [...] is a critical line of initializations with neither vanishing nor exploding gradients.
```

> [!notation]
> - $\chi$ — the mean of the squared singular values of one layer's Jacobian factor in a random deep network at large width; the mean squared singular value of the whole input-output Jacobian is $\chi^L$.
> - $q^\star$ — the variance of the Gaussian limit of the pre-activations at the fixed point of the signal-propagation recursion.

## Remarks

- The condition is on the mean of the squared singular values, not on the whole spectrum. A critical network can still be ill-conditioned: a few directions of the Jacobian can be stretched or shrunk even when the mean is one, which is what the Gaussian and ReLU results of [[Vanishing and exploding gradients]] show. The stronger condition that every direction be preserved is dynamical isometry.
- The source computes $\chi$ at the fixed point $q^\star$ of the signal-propagation recursion and takes the pre-activations to be at that fixed point at every depth, which it says is a good approximation for large depth when the recursion reaches the fixed point in a few layers (Section 2.2).
- For a linear network the only critical point is weight variance $1$ and bias variance $0$; for a nonlinear network the critical line is a curve in the plane of the weight and bias variances, reached by choosing the bias variance so that $\chi = 1$.