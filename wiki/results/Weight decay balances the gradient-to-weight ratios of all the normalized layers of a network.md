---
type: result
summary: Under a constant learning rate with weight decay, the gradient-to-weight ratios of all the normalized layers of a network converge to the same steady-state value, which the source calls layer balancing.
rigor: heuristic
provenance: published
source: "[[defazio2025]]"
locator: "Section 3.2"
assumes: ["[[Output invariant to a scaling of the weights]]", "[[Weight decay (definition)]]", "[[Stochastic gradient descent (definition)]]"]
independent-of: [data, target, initialization, objective, regime]
uses: ["[[The gradient-to-weight ratio of a scale-invariant layer under weight decay settles at a value set by the learning rate]]"]
about: ["[[Weight decay]]"]
review: draft
---

Let every normalized layer of the network satisfy [[Output invariant to a scaling of the weights]] and be trained by [[Stochastic gradient descent (definition)|stochastic gradient descent]] with the [[Weight decay (definition)|weight decay]] of strength $\lambda$ at the constant learning rate $\eta$. Then the gradient-to-weight ratio of every normalized layer converges to the same steady state,

$$\frac{\lVert g_{t,1}\rVert}{\lVert v_{t,1}\rVert} = \frac{\lVert g_{t,2}\rVert}{\lVert v_{t,2}\rVert} = \dots = \sqrt{\frac{2\lambda}{\eta}},$$

the value that [[The gradient-to-weight ratio of a scale-invariant layer under weight decay settles at a value set by the learning rate]] derives for one layer. The source reads this as why one global learning rate can serve every layer without per-layer tuning: the ratio controls, in idealized settings, each layer's effective rate of learning, and the decay drives every layer to the same value of it. The source calls the behaviour layer balancing, and reports it on a 100-epoch ImageNet run of a ResNet-50 model, where the ratios of the normalized layers converge from different starting values to the common prediction.

```quote
Weight decay results in the gradient-to-weight ratios of ALL normalized layers separately converging to the same steady state ratio:

$$\frac{\left\|g_{t,1}\right\|}{\left\|x_{t,1}\right\|}=\frac{\left\|g_{t,2}\right\|}{\left\|x_{t,2}\right\|}=\dots=\sqrt{\frac{2\lambda}{\gamma_{t}}}.$$

The fact that all normalized layers converge to the same ratio has a critical effect on the optimization process, as this ratio controls, in idealized settings, each layers effective rate of learning. This means that we can set one global learning rate, without having to tune the learning rates on a per-layer basis. We call this behavior layer balancing.
```

> [!notation]
> - $v_{t,l}$ — the weight vector of normalized layer $l$ at step $t$, as in [[The gradient-to-weight ratio of a scale-invariant layer under weight decay settles at a value set by the learning rate]]; the source writes it `x_{t,l}`.
> - $g_{t,l}$ — the gradient of the loss with respect to $v_{t,l}$ at step $t$.

## Derivation

In the source, Section 3.2, as the steady state of the recurrence of Section 3 read per layer: every normalized layer obeys the same norm recurrence with the same $\lambda$ and $\eta$, so every layer's ratio settles at the same value $\sqrt{2\lambda/\eta}$. The balancing is a consequence of the decay being the same for every layer, not of the layers' gradients agreeing.

## Remarks

- The statement is the per-layer reading of the same steady state as [[The gradient-to-weight ratio of a scale-invariant layer under weight decay settles at a value set by the learning rate]], with the same caveat: it assumes a steady state in a noisy, non-stationary system, and the source supports it by experiment rather than by a convergence proof.
- The source places the balancing alongside earlier work that reads it differently: [[kosson2024rotational]] derive the same balancing for the angular update of a normalized layer under the name rotational equilibrium, and attribute the effect to weight decay in the same way. The two descriptions are of one phenomenon in two measures of a layer's rate of learning.
- "In idealized settings" is the source's own hedge: the ratio controls the effective rate of learning exactly only where the gradient scales inversely with the norm and the loss is otherwise unchanged, which is the scale-invariant setting the statement assumes.
- The balance is over the normalized layers; a layer that is not scale-invariant, such as the final fully connected layer of a ResNet-50, has a radial gradient component that decreases its effective decay and slows its rotation ([[kosson2024rotational]], Figure 3).