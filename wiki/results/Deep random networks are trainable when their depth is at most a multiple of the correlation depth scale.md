---
type: result
summary: In fully connected networks of depth 10 to 300 trained on MNIST and CIFAR-10, training succeeds when the depth is at most about six times the correlation depth scale.
rigor: empirical
provenance: published
source: "[[schoenholz2017deep]]"
locator: "Section 5 and figs. 5 and 6"
assumes: ["[[Gaussian initialization of a fully connected network]]", "[[MNIST]]", "[[CIFAR-10]]", "[[Stochastic gradient descent (definition)]]", "[[The random networks are trained with RMSProp]]"]
unreported: [objective, regime]
architectures: ["[[Multilayer perceptron]]"]
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

Random fully connected networks were trained on MNIST and CIFAR-10, with the [[Gaussian initialization of a fully connected network|Gaussian initialization]], depth from $10$ to $300$ layers, weight variance between $1$ and $4$ and bias variance $0.05$, by [[Stochastic gradient descent (definition)|stochastic gradient descent]] with learning rate $10^{-3}$ at depths up to about $200$ and $10^{-4}$ above, and by RMSProp with learning rate $10^{-5}$. The training accuracy, measured after 200 to 14{,}000 steps, was high where the depth was at most about six times the [[Correlation depth scale|correlation depth scale]] computed from the initialization, and fell for networks several times deeper than that. The boundary did not visibly depend on the dataset, the duration of training or the choice of optimizer.

```quote
Given the arguments in the preceding sections we note that if $L=n\xi_{c}$ then signal through the network will be attenuated by a factor of $e^{n}$. To understand how much signal can be lost while still allowing for training, we overlay in fig. 5 (a) curves corresponding to $n\xi_{c}$ from $n=1$ to $6$. We find that networks appear to be trainable when $L\lesssim 6\xi_{c}$. It would be interesting to understand why this is the case.
```

## Method

The networks have one hidden layer per unit of depth, Gaussian weights of variance $\sigma_w^2/m_{l-1}$ and Gaussian biases of variance $0.05$, and are trained on the $60{,}000$ MNIST training images or the $50{,}000$ CIFAR-10 training images. Depth ranges over $10 \le L \le 300$ and the weight variance over $1 \le \sigma_w^2 \le 4$. For each pair the training accuracy is recorded after 200 steps of SGD on MNIST, 2{,}000 steps of SGD on CIFAR-10, 14{,}000 steps of SGD on MNIST, and 300 steps of RMSProp on MNIST. The learning rate is $10^{-3}$ for SGD at depths up to about $200$ and $10^{-4}$ above, chosen by a grid search between $10^{-6}$ and $10^{-2}$ in exponentially spaced steps of a factor of ten; the RMSProp learning rate is $10^{-5}$. The predicted boundary is drawn as a multiple of the correlation depth scale, which is computed from $\sigma_w^2$, $\sigma_b^2$ and the activation alone. In all four setups the networks over-fit the data, reaching $100\%$ training accuracy and test accuracies of $98\%$ on MNIST and $55\%$ on CIFAR-10.


## Remarks

- The statement that the boundary is at six times the scale is a reading of where the high-accuracy region ends in fig. 5, not a theorem; the source notes that the prediction is data independent and calls it a universal constraint on the hyperparameters.
- The source does not report the loss function of these training runs in Section 5, and it does not state the width of the networks there. Its earlier gradient experiment uses a cross-entropy loss on networks of depth $240$ and width $300$ (Section 4).
- The source reports that with dropout the same comparison holds, with the correlation depth scale computed with dropout, and that modest dropout rates bound the trainable depth to about $100$ layers (Section 5 and fig. 6).
- The finding is about trainability, not about test accuracy: the source says that the purpose of the study is to demonstrate trainability rather than to optimize test accuracy.
