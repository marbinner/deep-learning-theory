---
type: result
summary: On modular arithmetic with cross-entropy and no weight decay, using only the part of the gradient orthogonal to the weights makes training and test accuracy rise together, without a phase of overfitting.
rigor: empirical
provenance: published
source: "[[prieto2025grokking]]"
locator: "Section 5.1, Figures 6 and 7; Appendix E, Figure 15"
assumes: ["[[Modular arithmetic task (definition)]]", "[[Cross-entropy loss]]", "[[No explicit regularization]]", "[[Full-batch training]]"]
unreported: [initialization, regime]
models: ["[[Modular arithmetic tasks]]"]
architectures: ["[[Multilayer perceptron]]", "[[Transformers]]"]
supports: ["[[Scaling of the logits after overfitting delays generalization under the cross-entropy loss]]"]
about: ["[[Grokking]]"]
review: draft
---

Let the loss gradient at each step be replaced by its component orthogonal to the current weight vector, before it enters gradient descent or [[AdamW]], and use no weight decay. Two networks are trained in this way on [[Modular arithmetic task (definition)|modular arithmetic]] modulo 113: a one-layer transformer with four attention heads on subtraction, and a multilayer perceptron with two hidden layers of width 200 on addition.

- The projected optimizers reach generalization without a phase of initial overfitting. The authors say that in these contexts the test performance usually does not improve without weight decay.
- On the transformer, projected gradient descent reaches full test accuracy within 400 iterations.
- On the perceptron, stronger weight decay in AdamW shortens the delay only up to a point. A weight decay multiplier of 8 keeps the network from generalizing fully. The projected optimizer is faster than AdamW with the best weight decay, and its training and test accuracies reach 100 per cent at almost the same time.

```quote
These results show that $\perp$Grad optimizers lead to generalization without a phase of initial overfitting, in contexts where no improvement in test performance is usually observed without weight decay. [...] Note that the models with weight decay overfit immediately before grokking while $\perp\!\mathrm{\!Grad}$ reaches 100% train and test accuracies almost at the same time.
```

## Method

The projection subtracts from the loss gradient $\nabla\mathcal{L}(\theta)$ its component along the weight vector $\theta$, which leaves

$$\nabla\mathcal{L}(\theta) - \frac{\theta^\top \nabla\mathcal{L}(\theta)}{\theta^\top\theta}\,\theta .$$

The authors compare the projected versions of gradient descent and AdamW with the unprojected optimizers and with AdamW with weight decay (Figure 6). All networks use ReLU activations and are trained on the whole training set at each step. The main results of the paper use 40 per cent of the pairs for training, and the captions of these figures do not state the share. The number of runs is not stated.

The effect is also in the test loss. In a projection of the trajectories to two dimensions, plain gradient descent lowers the training loss and raises the test loss. The run with weight decay starts along the same path and turns later. The projected run lowers both losses from the start (Figure 7).

## Remarks

- The experiment intervenes on the direction that the explanation it supports holds responsible, and the delay disappears as that explanation predicts.
- This wiki's reading: the experiment does not show that the logits are what matters. The projection also keeps gradient descent from scaling the weights, so accounts that rest on the weight norm or on lazy training can expect the same outcome. A run under the squared loss would separate them, and the paper reports none.
- The paper defines the projection for gradient descent and says only that other optimizers can use it too. If it is applied to the gradient before AdamW rescales it, the step itself need not be orthogonal to the weights. The norm of the weights is not held exactly fixed in either version.
- The source calls the projected optimizer `⊥Grad`, and calls the direction that scales the logits naïve loss minimization.
