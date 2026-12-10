---
type: result
summary: On a linearly separable data set, Adam converges to a zero-training-error solution that is not the maximum-margin direction, while gradient descent on the same problem converges to it.
rigor: empirical
provenance: published
source: "[[soudry2018implicit]]"
locator: "Section 4.3, Figure 3"
assumes: ["[[Linearly separable data]]", "[[Linear predictor]]", "[[Adam]]", "[[No explicit regularization]]"]
shows: ["[[Implicit bias]]"]
unreported: [regime, initialization]
review: draft
---

Let the data be [[linearly separable data]] and the predictor a [[linear predictor]] with no penalty term, trained with the logistic loss. On a data set on which [[Gradient descent on separable data converges to the maximum-margin direction]] applies, train with [[Adam]] instead of with gradient descent. Adam converges to a solution with zero training error, but the direction of its weight vector does not converge to the maximum-margin direction; gradient descent on the same data does. In the source's experiment, adding momentum to gradient descent does not qualitatively change the bias it induces.

```quote
We emphasize that this bias is specific to gradient descent, and changing the optimization algorithm, e.g. using adaptive learning rate methods such as ADAM (Kingma and Ba, 2015), changes this implicit bias.
```

## Method

The source runs the experiment of Figure 3: a data set whose second feature is multiplied by $20$, trained with Adam and with gradient descent until both reach zero training error, and the two final weight vectors are plotted against the maximum-margin direction. The observation is for that data set and that optimizer setting; the source gives no theorem that Adam never reaches the maximum-margin direction, and asks in the same section how the bias of adaptive methods can be characterized.

## Remarks

- This is an observation, not a theorem: it shows that the bias depends on the optimizer on one example, and the source states that characterizing the bias of adaptive methods was open at the time of writing.
- Momentum does not change the bias in the source's experiment: gradient descent with momentum and gradient descent show the same asymptotic bias in Figure 1 of the source, which the source calls consistent with the least-squares case where momentum, acceleration and stochasticity do not change the bias.
- The follow-up [[gunasekar2018characterizing]] characterizes the bias of AdaGrad and of steepest descent in a norm, and shows that for AdaGrad the limit direction can depend on the initialization and the step size.