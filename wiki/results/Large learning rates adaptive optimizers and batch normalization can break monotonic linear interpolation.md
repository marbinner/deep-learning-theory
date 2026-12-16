---
type: result
summary: Across image reconstruction and classification experiments, monotonic linear interpolation persists for most training choices but fails regularly with large learning rates, adaptive optimizers such as Adam, and batch normalization.
rigor: empirical
provenance: published
source: "[[lucas2021analyzing]]"
locator: "Section 4.1, Tables 1 and 2"
assumes: ["[[MNIST]]", "[[Fashion-MNIST]]", "[[CIFAR-10]]", "[[CIFAR-100]]", "[[Cross-entropy loss]]", "[[Mean squared error]]", "[[Stochastic gradient descent (definition)]]", "[[Adam]]", "[[Batch normalization]]", "[[Random initialization of the network]]"]
architectures: ["[[Multilayer perceptron]]", "[[Convolutional networks]]"]
about: ["[[Monotonic linear interpolation]]"]
shows: ["[[Monotonic linear interpolation]]"]
review: draft
---

The [[Monotonic linear interpolation (definition)|monotonic linear interpolation]] property persists across variations of layer width, depth, activation function, initialization method and regularization in the source's experiments on reconstruction, classification and language modelling. It fails regularly through three mechanisms: large learning rates, adaptive optimizers such as [[Adam]], and [[Batch normalization]] ([[lucas2021analyzing]], Section 4.1).

For two-layer classifiers on [[MNIST]] and [[Fashion-MNIST]] achieving training loss below $0.1$, all [[Stochastic gradient descent (definition)|stochastic gradient descent]] configurations with learning rates up to $0.03$ were monotonic; at learning rate $0.1$ the no-batch-normalization configurations were $20\%$ non-monotonic, and $71\%$ of configurations with learning rate $1.0$ were non-monotonic. With batch normalization the fraction of non-monotonic SGD configurations rose from $0.17$ at learning rate $0.3$ to $0.83$ at $1.0$ and $1.00$ at $3.0$, and Adam produced non-monotonic networks at every learning rate tested with batch normalization (Table 1). On [[CIFAR-10]] and [[CIFAR-100]], Adam-trained models violated the property $3.2$ times more often than SGD-trained models, with average minimum $\Delta$ of $0.626$ against $0.016$. For ResNet models on CIFAR-10, the fraction of non-monotonic networks was $0.54$ under SGD and $0.77$ under Adam with batch normalization, while no-batch-normalization configurations had fractions between $0$ and $0.11$ under SGD and between $0.04$ and $0.20$ under Adam; block-identity initialization and Fixup reduced the frequency under both optimizers (Table 2). The paper also reports that the same failure patterns appear in deep autoencoders on MNIST trained with Adam and in RMSProp and K-FAC runs.

```quote
In summary, we found that the MLI property is persistent over most standard neural network training knobs, including (but not limited to): layer width, depth, activation function, initialization method and regularization. However, there were three mechanisms through which we regularly observed the failure of the MLI property: the use of large learning rates, the use of adaptive optimizers such as Adam (Kingma and Ba, 2014), and the use of batch normalization (Ioffe and Szegedy, 2015). [...] For example, 71% of the configurations with a learning rate of 1.0 were found to be non-monotonic. [...] Overall, Adam-trained models violated the MLI property $3.2$ times more often than SGD.
```

> [!notation]
> - $\Delta$ — the bound on the increase of the loss along the interpolation.

## Method

The experiments train fully connected deep autoencoders for reconstruction on MNIST, two-layer networks on MNIST and Fashion-MNIST classifiers, and two-layer convolutional networks (SimpleCNN), LeNet, AlexNet, VGG16, VGG19 and ResNets on CIFAR-10 and CIFAR-100, varying dataset size, depth, width, activation, optimizer, learning rate, initialization and batch normalization (Section 4.1 and Appendix B). The interpolation is evaluated at $50$ uniformly spaced values of $\alpha$ on the training set; for networks with batch normalization the running statistics are reset and warmed up over an epoch of training data at each interpolated parameter vector. SGD runs use momentum $0.9$; Adam runs use $\beta_1 = 0.9$, $\beta_2 = 0.999$, $\varepsilon = 10^{-8}$ and batch size $128$ unless stated otherwise (Appendix B). The counts in Table 1 condition on models reaching training loss below $0.1$, and Table 2 conditions on training loss below $1.0$.

## Remarks

- The result is a statistical statement over training configurations, not a theorem that every large learning rate, Adam run or batch-normalized network is non-monotonic; the source says large learning rates were necessary for violations in its experiments but not always sufficient (Section 4.1).
- The source reports that it found no clear relationship between the success of monotonic linear interpolation and the generalization ability of the network (Section 4.2 and Appendix C.1).
- The mechanisms are further analysed through [[Weight distance and Gauss length predict failures of monotonic linear interpolation]] and the noisy quadratic model of Appendix D.2.
