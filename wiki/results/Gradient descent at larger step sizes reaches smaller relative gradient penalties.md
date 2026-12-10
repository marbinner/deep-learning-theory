---
type: result
summary: For five-layer ReLU MLPs trained on MNIST, the value of the implicit gradient penalty relative to the loss is smaller at larger learning rates and larger network sizes, at the time of maximum test accuracy.
rigor: empirical
provenance: published
source: "[[barrett2021implicit]]"
locator: "Sections 5 and 6, Figures 1, 2 and A.6"
assumes: ["[[Gradient descent (definition)]]", "[[Cross-entropy loss]]", "[[No explicit regularization]]"]
architectures: ["[[Multilayer perceptron]]"]
unreported: [target, initialization, regime]
about: ["[[Implicit gradient regularization]]"]
review: draft
---

Train [[Gradient descent (definition)|gradient descent]] on the cross-entropy loss of a model with no explicit regularization, and let $R$ be the implicit gradient penalty of [[Backward error analysis of gradient descent]]: the mean squared gradient of the loss at the parameters. For five-layer ReLU MLPs with 50 to 1600 units per layer trained on MNIST at learning rates from 0.0005 to 0.5, the source reports that the ratio $R/\mathcal{L}$ at the time of maximum test accuracy is smaller for larger learning rates and larger networks; the same ordering holds for the two-parameter model of its Section 5, where larger learning rates reach minima with a smaller parameter norm. The source reports the same pattern for a ResNet-18 trained on CIFAR-10 by stochastic gradient descent, and for stochastic gradient descent with batch sizes from 32 up on the MNIST task.

```quote
We find that $R_{IG}$ is smaller for larger learning rates and larger networks (Figure 2a), consistent with Theorem 3.1 and Prediction 2.1.
```

## Method

The source trains five-layer MLPs with 50, 100, 200, 400, 800 or 1600 units per layer on MNIST, at learning rates 0.5, 0.1, 0.05, 0.01, 0.005, 0.001 and 0.0005, with cross-entropy loss and ReLU activations, implemented in Haiku. It computes the penalty by Equation 4 of the source, the mean squared gradient over the parameters, and reports it and the test accuracy at the time of maximum test accuracy for each network that fits the training data exactly. It repeats the comparison at a fixed number of iterations, at a fixed physical training time, and for stochastic gradient descent with batch sizes from 32 up (Figures A.3 to A.6); for a ResNet-18 on CIFAR-10 trained by stochastic gradient descent with batch size 512 (Figures A.7 and A.8). The two-parameter model of Section 5 is fitted by least squares to a single training point, and its penalty is computed in closed form.

## Remarks

- The source states the finding as a prediction it confirms empirically (Prediction 2.1), and the ratio it compares is relative to the loss: gradient descent always drives the gradient towards zero, and the claim is about the size of the penalty along the trajectory relative to the loss, not about the penalty alone.
- Models that diverge, and models with learning rates too small to solve the task, are excluded from the comparison (Appendix A.5 of the source).
- The batch size and the stopping rule of the MNIST experiments are given in Appendix A.5 of the source; the source does not state the initialization it uses, so `initialization` is left unreported.
- The source also reports that test error correlates strongly with the size of the penalty after training (Figure A.6), which is the subject of [[Larger step sizes and higher test accuracy go together in the experiments of the source]].