---
type: result
summary: On CIFAR-10, scaling up the output of VGG-11 or of a wide ResNet-18 until training becomes lazy lowers the test accuracy well below that of the same widened architecture trained at scale one.
rigor: empirical
provenance: published
source: "[[chizat2019lazy]]"
locator: "Section 3.2 and Figure 3"
assumes: ["[[CIFAR-10]]", "[[Stochastic gradient descent (definition)]]", "[[Stochastic gradient descent with momentum]]", "[[Squared loss]]", "[[Cross-entropy loss]]", "[[Centred initialization]]"]
frameworks: ["[[Neural tangent kernel]]"]
architectures: ["[[Convolutional networks]]"]
review: draft
---

On [[CIFAR-10]], the accuracy of a VGG-11 trained with the [[Squared loss|squared loss]] divided by $\alpha^2$ falls significantly as the output scale $\alpha$ grows from $1$ to $10^7$ in powers of ten and then reaches a plateau, which the authors read as the network progressively reaching the lazy regime; they report the stability of the activations, the share of the units of a rectifier layer that keeps its activation after training, whose values close to $100\%$ are strong indicators of an effective linearization. In a second experiment, [[Convolutional networks|convolutional networks]] on [[CIFAR-10]] — VGG-11 with eight times the channels and ResNet-18 with seven times — are trained with the [[Cross-entropy loss|cross-entropy loss]] divided by $\alpha^2$ at $\alpha = 10^7$ and $100\%$ stability of the activations, reach $61.7\%$ and $56.7\%$ test accuracy, against $89.7\%$ and $91.0\%$ for the same widened architectures trained at $\alpha = 1$. The authors report a substantial gap from other non-learned representations, random features and prior features of the scattering transform, and read the drop as showing that the linearized model does not explain the accuracy of the model at $\alpha = 1$.

```quote
We also report the stability of activations, which is the share of neurons over ReLU layers that, after training, are activated for the same inputs than at initialization, see Appendix C. Values close to $100\%$ are strong indicators of an effective linearization. [...] We observe a significant drop in performance as $\alpha$ grows, and then the accuracy reaches a plateau, suggesting that the CNN progressively reaches the lazy regime. This demonstrates that the linearized model (large $\alpha$) is not sufficient to explain the good performance of the model for $\alpha=1$. [...] Each model is trained with the cross-entropy loss divided by $\alpha^{2}$ until the test accuracy stabilizes or increases, and we check that the average stability of activations (see Appendix C) was $100\%$. [...] As seen on Figure 3(b), widening the VGG model slightly improves the performances of the linearized model compared to the previous experiment but there is still a substantial gap of performances from other non-learned representations [28, 25] methods, not to mention the even wider gap with their non-lazy counterparts.
```

> [!notation]
> - $\alpha$ — the scale of the output: the factor by which the output of the model is multiplied before the loss is applied.

## Method

The first experiment scales the output of VGG-11, trained by [[Stochastic gradient descent with momentum|mini-batch SGD with momentum]] $0.9$, an initial learning rate of $1$ decayed at each epoch, [[Xavier initialization|Xavier]] initialization with the biases set to $0$, standard data augmentation, a batch size of $128$, and a centred model that subtracts the output at initialization; the squared loss is divided by $\alpha^2$ and training lasts $70$ epochs, which is when the $\alpha = 1$ model reaches a plateau. The accuracy is read after training, for $\alpha = 10^k$ with $k$ from $0$ to $7$; the source reports that for $\alpha < 1$ the training loss diverges at $\eta_0 = 1$. The second experiment widens VGG-11 (eight times the channels) and ResNet-18 (seven times), scales the output of the linearized models by $\alpha = 10^7$, the standard ones being trained at $\alpha = 1$, and trains them with the cross-entropy loss divided by $\alpha^2$ until the test accuracy stabilizes or increases, at a batch size of $8$ and an initial learning rate of $0.01$ for the standard model and $1.0$ for the linearized one; the initial weights are multiplied by $1.2$ and $1.3$ for ResNet-18 and VGG-11. The average stability of activations of the linearized models is checked to be $100\%$.

## Remarks

- The accuracy degradation is observed on two architectures and one dataset; it is evidence that a lazy convolutional network is a weak model, not a theorem that every network trained in the lazy regime is worse.
- The criterion the source uses for lazy training is the one of Section 1.2, the inverse relative scale: a large $\alpha$ makes the differential of the model change little while the loss falls. The quantity the experiment reports in place of it is the stability of the activations, the share of the units of a rectifier layer whose pre-activation keeps its sign after training (Appendix C).
- The source reports that for large $\alpha$ the limit training accuracy is low and no overfitting is seen, and attributes the behavior to a poorly conditioned linearized model (Section 3.2; Appendix C.3 reports the spectrum of the tangent kernel behind it).
- The authors stress that wide networks with standard initialization are proved to reach the lazy regime as their sizes grow, and that those which perform well are far from that asymptotic behavior (Section 3.2).
- The accuracy is one number per architecture and experiment; the source reports no spread over runs.
- The widening factors of the second experiment are limited by hardware, and the source asks whether variations of standard architectures and pipelines could reach competitive performances with linearized convolutional networks (Section 3.2).
