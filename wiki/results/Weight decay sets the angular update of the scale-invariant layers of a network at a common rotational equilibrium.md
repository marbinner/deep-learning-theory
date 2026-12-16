---
type: result
summary: In ResNet-50 on ImageNet with SGD with momentum and in a weight-standardized GPT-2 on OpenWebText with AdamW, the average angular update of every scale-invariant layer settles at the equilibrium the source predicts.
rigor: empirical
provenance: published
source: "[[kosson2024rotational]]"
locator: "Section 5, Figure 3"
assumes: ["[[Output invariant to a scaling of the weights]]", "[[Weight decay (definition)]]", "[[Stochastic gradient descent with momentum]]", "[[AdamW]]"]
architectures: ["[[Convolutional networks]]", "[[Transformers]]"]
unreported: [initialization, objective, regime]
about: ["[[Effective learning rate of scale-invariant networks]]"]
review: draft
---

Train a network with [[Weight decay (definition)|weight decay]] at a constant learning rate, so that every scale-invariant layer's weight vector reaches the equilibrium magnitude at which the shrink from the decay balances the growth from the gradient updates, and measure the average angular update of its direction, the size of the step the layer's direction takes on the sphere of constant norm. The source predicts this angular update, which it calls the effective update size, from the learning rate and the decay strength alone: $\sqrt{2\eta\lambda/(1+\alpha)}$ for [[Stochastic gradient descent with momentum|SGD with momentum]] and $\sqrt{2\eta\lambda(1-\beta_1)/(1+\beta_1)}$ for [[AdamW]], where $\alpha$ and $\beta_1$ are the momentum parameters. In two training tasks the source reports the prediction holds for every scale-invariant layer: ResNet-50 on ImageNet-1k trained with SGD with momentum, and a weight-standardized GPT-2 of 124M parameters on OpenWebText trained with AdamW, both at a constant learning rate. The source derives the equilibrium of each scale-invariant layer from the learning rate and the decay alone, and reports that on some setups the rotational equilibrium is identical for different layers and neurons even where the weight norms differ, which it calls balanced rotation and reads as aiding optimization; the two measured runs show the predicted equilibrium rotation holding for all scale-invariant layers. The final fully connected layer of the ResNet-50, which is not scale-invariant, has a radial gradient component that decreases its effective decay and slows its rotation; the source reports the deviation from the prediction for this layer to be small.

```quote
The convergence of the weight norm results in a steady-state we call rotational equilibrium, characterized by the average angular update having a specific, stable magnitude.
For some setups the rotational equilibrium is identical for different layers and neurons (even if the weight norms differ), resulting in balanced rotation which we empirically observe aids optimization.
```

> [!notation]
> - $\alpha$ — the momentum parameter of SGD with momentum; $\beta_1$ — the first-momentum parameter of AdamW; the source writes them `alpha` and `beta_1`.
> - $v_{\mathrm{eq}}$ — the equilibrium weight norm of a scale-invariant layer, as in [[Equilibrium weight norm of a scale-invariant layer]]; the source writes it as a decorated form of its weight symbol. The source writes the average angular update of a layer as a decorated form of the learning rate; this wiki has no symbol for it, and the formulas of the statement keep the source's forms.

## Method

The source measures the weight norms and the average rotation of the layers of the two networks over training at a constant learning rate, and compares them with the predictions of its Table 1, derived in Section 3 under the assumption that the updates are dominated by gradient noise. The measurements are of ResNet-50 on ImageNet-1k with SGD with momentum and of a weight-standardized GPT-2 of 124M parameters on OpenWebText with AdamW (Figure 3); the paper reports neither the initialization nor the loss of the runs. The link from balanced rotation to final accuracy is argued in the paper and measured indirectly, through the performance of the rotational variants of the optimizer that hold the layers at their equilibrium by construction.

## Remarks

- The equilibrium is derived for a setting where the updates are dominated by gradient noise, a random walk; the source says the predictions hold well empirically but are not a formal analysis of neural network optimization (Section 3, Appendix G). The statement above is the measurement, not the derivation.
- The balancing is of the angular update, the source's measure of a layer's effective update size; [[defazio2025]] cites this work on the point, reading the angular update as the effective learning rate of a normalized layer and the balancing that weight decay induces in it as the same phenomenon that [[Weight decay balances the gradient-to-weight ratios of all the normalized layers of a network]] states in the gradient-to-weight ratio. The two measures are not the same quantity — the angular update is $\sqrt{2\eta\lambda/(1+\alpha)}$ for SGD with momentum, the gradient-to-weight ratio $\sqrt{2\lambda/\eta}$ — and the page reads the agreement of the two as one balance seen in two measures; neither source states the proportionality.
- The equilibrium weight norm of the source agrees with the [[Equilibrium weight norm of a scale-invariant layer|equilibrium weight norm]] of [[Weight norm converges to its equilibrium under SGD with weight decay]] for SGD with momentum, up to the factor $(1-\alpha)^{-1}$ that the source's total-update-contribution view puts inside the fourth root of the equilibrium norm, and the constant of the gradient noise.
- The statement is about two training setups at a constant learning rate; what happens to the rotation under a schedule is what the rotational variants of the source explore, and is outside the measurement above.