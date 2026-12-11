---
type: result
summary: Two networks that compute the same function, one on inputs shifted by a constant and one on the unshifted inputs, get different gradient-times-input maps, so the shift changes the attribution without changing the prediction.
rigor: empirical
provenance: published
source: "[[kindermans2017unreliability]]"
locator: "Section 3.3.1, Figure 3"
assumes: ["[[MNIST]]", "[[Stochastic gradient descent (definition)]]"]
architectures: ["[[Multilayer perceptron]]"]
unreported: [initialization, objective]
about: ["[[Attribution methods]]"]
review: draft
---

Train a three-layer network with 1024 rectified linear units per layer on [[MNIST]] by [[Stochastic gradient descent (definition)|mini-batch stochastic gradient descent]], on inputs in $[0,1]$. Construct a second network on the same inputs shifted to $[-1,0]$ by shifting the biases of the first layer, so that the two networks compute the same function. The predictions are identical, but the maps of gradient-times-input differ between the two networks: the shift is carried into the attribution.

```quote
We find that the multiplication of raw gradients by the image fails to satisfy input invariance. In Fig. 3 GI produces different saliency heatmaps for both networks. [...] Multiplying by the input fails to satisfy input invariance because the input shift is carried through to final attribution.
```

## Method

The authors train the network on MNIST in a $[0,1]$ encoding, then construct a second network on the same digits in a $[-1,0]$ encoding: the inputs are shifted by the constant vector $-1$ and the biases of the first layer are changed by the corresponding amount, so that the first-layer activations, and the function, are unchanged. They compute the gradient-times-input map for the same test images in the two networks and compare the maps visually, and they repeat the comparison for raw gradients, PatternNet, Guided BackProp, integrated gradients, Deep Taylor decomposition and SmoothGrad.

## Remarks

- The construction shows that a constant shift of the inputs can be absorbed by the biases, so a method that changes its map under the shift is not a function of the model's predictions alone.
- Raw gradients, PatternNet and Guided BackProp give the same map for the two networks, and the paper says that they therefore satisfy the property it calls input invariance for this transformation.
- The paper also reports a stronger experiment: a constant vector chosen from a hand-drawn image is added to every input, within a range of $[-0.3,0.3]$, so that the attribution shows the added image for every method tried except PatternAttribution.
