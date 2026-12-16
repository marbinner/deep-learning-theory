---
type: result
summary: "On synthetic datasets with several equally predictive features and on MNIST-CIFAR, SGD-trained fully connected, convolutional and recurrent networks rely exclusively on the simplest feature."
rigor: empirical
provenance: published
source: "[[shah2020pitfalls]]"
locator: "Section 4.2, Figure 3 and Appendix C.1"
assumes: ["[[Several predictive features of different piecewise-linear complexity]]", "[[Fully connected, convolutional and recurrent classifiers]]", "[[Stochastic gradient descent with fixed or decaying learning rate]]", "[[Datasets with 40,000 to 50,000 training examples]]"]
architectures: ["[[Multilayer perceptron]]", "[[Convolutional networks]]", "[[Recurrent networks]]"]
unreported: [objective, initialization]
about: ["[[Feature discovery under competition]]", "[[Simplicity bias]]"]
shows: []
review: draft
---

On synthetic datasets whose coordinates contain several features of different piecewise-linear complexity that all perfectly predict the label (LMS-5 and MS-(5,7)), models trained by SGD rely only on the simplest feature and remain invariant to the complex ones. The paper measures this with randomized accuracy and AUC: randomizing the simplest feature drops AUC to about $0.5$, while randomizing all complex features leaves AUC at $1.0$. The same exclusive reliance is reported on MNIST-CIFAR, where the CIFAR block alone is almost fully predictive of the label (GoogLeNet attains $95.4\%$ accuracy on the CIFAR binary classification task). The result is reported for fully connected, convolutional and GRU models on LMS-5 and MS-(5,7), and for MobileNetV2, GoogLeNet, ResNet50 and DenseNet121 on MNIST-CIFAR, across the architectures and optimizers tested in Appendix C.

```quote
We first consistently observe that SGD-trained models trained on LMS-5 and MS-(5,7) datasets exhibit extreme SB: they exclusively rely on the simplest feature $\mathtt{S}$ and remain invariant to all complex features $\mathtt{S}^{c}$.
[...]
If all features have full predictive power, NNs rely exclusively on the simplest feature $\mathtt{S}$ and remain invariant to all complex features $\mathtt{S}^{c}$ .
[...]
All models exclusively latch on to the simpler MNIST block to acheive 100% accuracy and remain invariant to the CIFAR block, even though the CIFAR block alone is almost fully predictive of its label—GoogLeNet attains 95.4% accuracy on the corresponding CIFAR binary classification task.
```

## Method

The experiments train fully connected networks, convolutional networks and GRUs on the synthetic LMS-5 and MS-(5,7) data and MobileNetV2, GoogLeNet, ResNet50 and DenseNet121 on MNIST-CIFAR, using SGD with the learning rates, batch sizes and regularization listed in Appendix B. Reliance is measured by randomizing a chosen set of coordinates and recording accuracy, AUC and logits (Definitions 1 and 2, Section 3). The source reports 50,000 training examples for LMS-5 and MS-5 and 40,000 for ^LMS-7, and 50,000 training and 10,000 test images for MNIST-CIFAR; it does not separately report the training sample size for MS-(5,7).

## Remarks

The source reports that sample size and model architecture do not present obstacles to learning the complex features, and that if the simplest coordinate is removed the same models rely on the complex coordinates and attain $100\%$ accuracy. Appendix C reports the same exclusive reliance under other architectures, optimizers, activations and regularization methods; the source does not report which loss function was used for these experiments in Appendix B.
