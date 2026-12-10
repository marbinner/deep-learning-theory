---
type: result
summary: In the experiments of the source, larger learning rates and larger networks reach higher test accuracy together with smaller implicit gradient penalties, on MNIST and CIFAR-10.
rigor: empirical
provenance: published
source: "[[barrett2021implicit]]"
locator: "Sections 5 and 6, Figures 1, 2, 3, A.2, A.6, A.7 and A.8"
assumes: ["[[Gradient descent (definition)]]", "[[Cross-entropy loss]]", "[[No explicit regularization]]", "[[CIFAR-10]]"]
architectures: ["[[Multilayer perceptron]]", "[[Convolutional networks]]"]
unreported: [initialization, regime]
about: ["[[Implicit gradient regularization]]"]
review: draft
---

Train [[Gradient descent (definition)|gradient descent]] on the cross-entropy loss of a model with no explicit regularization. The source reports that at the time of maximum test accuracy, models trained at larger learning rates and larger sizes reach higher test accuracy together with smaller values of the implicit gradient penalty: for five-layer ReLU MLPs on MNIST, the maximum test accuracy rises with the learning rate and the network size (Figures 2b and A.6); for a ResNet-18 on CIFAR-10 trained by stochastic gradient descent, the same ordering holds (Figures A.7 and A.8). For the two-parameter model of Section 5, the source reports separately that explicit regularization with a large rate leads the flow to global minima with a small L2 norm in the flattest region of the loss surface, which the implicit regularization cannot reach because it would need learning rates so large that gradient descent diverges (line 191), and that models with larger amounts of explicit regularization have smaller test errors (Figure A.2). The source reads these as its Prediction 2.3, that the implicit gradient regularization encourages higher test accuracy.

```quote
Next, we observe that improvements in test set accuracy are correlated with increases in regularization rate (Figure 2b), and also with increases in learning rate and network size (Figure A.6). This is consistent with Prediction 2.3.
```

## Method

The source measures the maximum test accuracy of each trained model and compares it with the value of the penalty at the same time. For the MLPs it uses the networks of Figure 2, five-layer ReLU networks of 50 to 1600 units per layer on MNIST at seven learning rates, and for the ResNet-18 on CIFAR-10 it trains by stochastic gradient descent with batch size 512 at learning rates 0.005, 0.01, 0.05, 0.1 and 0.2 (Appendix A.5 of the source). The two-parameter model is fitted by least squares to one training point, and its test error is measured on a second point.

## Remarks

- The source states the relation as a correlation observed in its experiments, and predicts it from the flat-minima hypothesis: flatter minima are known empirically to coincide with higher test accuracy (Prediction 2.3 of the source). The source does not prove that the penalty causes the accuracy.
- The flatness the source measures is the slope of the loss surface and the response to parameter perturbations, not the sharpness: it reports that the networks trained at larger learning rates have smaller loss surface slopes that stay small under multiplicative Gaussian noise added to the parameters (Figures 3a and 3b).
- Models that diverge or that never reach the task are excluded from the comparison (Appendix A.5 of the source), and the choice of the stopping time is itself a form of implicit regularization, as the source notes.
- The relation between the penalty and the accuracy is reported at the time of maximum test accuracy; the source checks that the ordering survives at fixed iteration time and fixed physical training time (Figures A.3 to A.5).