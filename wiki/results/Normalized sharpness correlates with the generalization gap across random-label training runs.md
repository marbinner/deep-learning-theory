---
type: result
summary: Across random-label training runs on MNIST and CIFAR-10 with Adam, normalized sharpness tracks the accuracy gap more closely than the Hessian trace.
rigor: empirical
provenance: published
source: "[[tsuzuku2019normalized]]"
locator: "Section 6.1 and Figure 1"
assumes: ["[[MNIST]]", "[[CIFAR-10]]", "[[Adam]]", "[[Cross-entropy loss]]"]
architectures: ["[[Multilayer perceptron]]", "[[Convolutional networks]]"]
unreported: [initialization, regime]
quantity: ["[[Normalized sharpness]]"]
about: ["[[Flat minima]]"]
review: draft
---

A multilayer perceptron with three hidden layers and LeNet are trained on MNIST, and LeNet and a 16-layer Wide ResNet with width factor $4$ are trained on CIFAR-10. Each configuration is trained $100$ times, with the fraction of random labels selected from $0$ to $1$ in steps of $0.1$; training uses Adam, no regularization and no data augmentation, and a normalized-softmax-cross-entropy surrogate loss for the sharpness calculation. [[Normalized sharpness]] increases with the fraction of random labels and with the accuracy gap. The source reports correlation coefficients of $70.8$ for the trace of the Hessian and $91.1$ for normalized sharpness with the generalization gap (Figure 1).

```quote
We trained a multilayer perceptron with three hidden layers and LeNet (Lecun et al., 1998) on MNIST (LeCun et al., 1998) and LeNet and Wide ResNet (Zagoruyko & Komodakis, 2016) with 16 layers and width factor $4$ on CIFAR-10 (Krizhevsky, 2009) for 100 times for each pair.
At each run, we randomly selected the ratio of random labels from $0$ to $1$ at $0.1$ intervals.
We used Adam optimizer and applied no regularization or data augmentation so that the training accuracy reached near $1$ even with random labels.
```

## Method

The networks are a three-hidden-layer MLP and LeNet on MNIST, and LeNet and a 16-layer Wide ResNet of width factor $4$ on CIFAR-10. Each pair of network and dataset is trained $100$ times, with the random-label fraction drawn from $0$ to $1$ at intervals of $0.1$. Training uses Adam with its default parameters, no regularization and no data augmentation, so the training accuracy approaches $1$ even on random labels. Normalized sharpness is computed from Equation 17 of the source on a normalized-softmax-cross-entropy surrogate loss; the reported comparison is the correlation between the sharpness measure and the accuracy gap across runs.

## Remarks

- The comparison varies the fraction of random labels within a fixed architecture and optimizer; it does not compare different optimizers or architectures against each other.
- The paper's theoretical justification is a PAC-Bayesian bound, not a proof that normalized sharpness predicts test error in every setting.
