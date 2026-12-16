---
type: result
summary: Training convolutional networks on MNIST diluted with uniformly random labels, the number of clean examples needed to reach a target test accuracy grows slightly faster than linearly in the ratio of noisy to clean examples.
rigor: empirical
provenance: published
source: "[[rolnick2018robust]]"
locator: "Section 4, Figures 8-10"
about: ["[[Long-tail memorization]]"]
assumes: ["[[Labels drawn uniformly from all classes including the correct one]]", "[[MNIST]]", "[[ImageNet]]", "[[Adadelta]]"]
architectures: ["[[Convolutional networks]]"]
unreported: [initialization, objective, regime]
review: draft
---

A training set of clean examples is diluted with $\alpha$ uniformly random labels for every clean example, and a convolutional network is trained on the diluted set. On MNIST the results indicate a critical number of clean examples below which training does not reach a target test accuracy, and the number needed rises with $\alpha$: at $\alpha = 10$ about $2{,}000$ clean labels are needed to attain $90\%$ accuracy, and at $\alpha = 50$ about $10{,}000$ clean labels are needed (the source gives no target accuracy for the second number). The amount of clean data required grows "slightly faster than linear" in the ratio of noisy to clean examples, and past the threshold additional data adds little accuracy. The same pattern occurs on ImageNet when an 18-layer ResNet is trained on diluted data (Figure 10), which plots accuracy as a function of the number of clean labels at no noise and at a noise ratio of $1:1$.

```quote
Generally, we observe that independent of the noise level the networks benefit from more data and that, given sufficient data, the networks reach similar results. [...] There seems to be a critical amount of clean training data required to successfully train the networks. This threshold increases as the noise level rises. For example, at $\alpha = 10$, 2,000 clean labels are needed to attain 90% performance, while at $\alpha = 50$, 10,000 clean labels are needed.
```

## Method

The source trains a ConvNet on MNIST with the clean set diluted at several noise levels $\alpha$, sweeping the number of clean examples, and records the number needed to reach target test accuracies of $60\%$, $70\%$, $80\%$ and $90\%$ (Figures 8 and 9). Figure 9 re-plots those numbers against $\alpha$: the required amount of clean data rises slightly faster than linear in the ratio of noisy to clean examples. Figure 10 measures the same pattern on ImageNet with an 18-layer ResNet, plotting accuracy against the number of clean labels at no noise and at a noise ratio of $1:1$. Training uses AdaDelta with batch size $128$ and the best learning rate from $\{0.01, 0.05, 0.1, 0.5\}$ for each noise level.

## Remarks

- The result is an observation, not a theorem: the source measures the growth of the critical clean-set size and describes it as "slightly faster than linear" (Section 4); no exponent is fitted or proved.
- The source states the critical number of clean examples with a hedge: "There seems to be a critical amount of clean training data required to successfully train the networks" (Figure 8 caption) and "the results indicate that there seems to be a critical amount of clean training data" (Section 4). The statement above keeps that hedge.
- The source does not report the architecture, the optimizer or the noise level of each figure in one place; the setup of Figures 8 and 9 is the experimental setup of Section 3.4, and the sweep itself is the measurement of Section 4. The condition recorded here is the noise model of the diluted labels, which the source states in Section 5: the observed label is the correct one with probability $\frac{1}{1+\alpha}$ and any one class with probability $\frac{\alpha}{m(1+\alpha)}$, drawn uniformly from all classes including the correct one.
- The noise of this result is the uniform label noise of Experiment 1: drawn from the same dataset's classes, independently of the image (Sections 3, 3.4). The source assumes unreliable labels come from a stochastic process and says adversarial noise behaves differently (Section 3). The paper also studies structured and out-of-vocabulary noise (Sections 3.2, 3.3), and does not say which of them Figure 10's ImageNet dilution uses.
- On this article's reading, the finding says what the clean part of a noisy dataset must contain rather than why memorizing it helps: the source's account is that noisy gradients roughly cancel and the clean signal shrinks with $\alpha$, so the effective batch size falls (Section 5). That account is an explanation supported by the batch-size and learning-rate experiments, not a proved claim.
- Limits of the measurement, as this article reads them: the datasets are MNIST and ImageNet, the architectures convolutional networks and ResNets, and the source does not report the same sweep on other architectures or on text.