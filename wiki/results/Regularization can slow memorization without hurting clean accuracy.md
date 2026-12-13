---
type: result
summary: Dropout can slow the fitting of random labels while clean validation accuracy stays roughly unchanged; other regularizers change random-label training and clean validation accuracy by different amounts, and dropout is the most effective.
rigor: empirical
provenance: published
source: "[[arpit2017closer]]"
locator: "Section 5"
about: ["[[Memorization of random labels]]"]
architectures: ["[[Convolutional networks]]"]
review: draft
---

For a small AlexNet-style convolutional network trained on CIFAR-10 and on a copy of it whose labels are all random, the final training accuracy on the random labels and the best validation accuracy on clean CIFAR-10 vary in different ways as a regularizer is strengthened. The authors report dropout as the most effective at hindering memorization, and say that a flat curve in their figure means that the technique reduces memorization on the random labels while leaving the validation accuracy on the clean set the same. The other regularizers tested — input dropout, input Gaussian noise, hidden Gaussian noise, weight decay, and dropout with adversarial training — change the training accuracy on random labels by different amounts. The authors report dropout with adversarial training as the best at hindering memorization without reducing the model's ability to learn.

```quote
Here we demonstrate the ability of regularization to degrade training performance on data with random labels, while maintaining generalization performance on real data. [...] We compare the performance of CNNs trained on CIFAR-10 and randY with the following regularizers: dropout (with dropout rates in range $0$-$0.9$), input dropout (range $0$-$0.9$), input Gaussian noise (with standard deviation in range $0$-$5$), hidden Gaussian noise (range $0$-$0.3$), weight decay (range $0$-$1$) and additionally dropout with adversarial training (with weighting factor in range $0.2$-$0.7$ and dropout in rate range $0.03$-$0.5$). [...] For each combination of dataset and regularization technique, the final training accuracy on randY (x-axis) is plotted against the best validation accuracy on CIFAR-10 from amongst the models trained with different regularization parameters (y-axis). Flat curves indicate that the corresponding regularization technique can reduce memorization when applied on random labeling, while resulting in the same validation accuracy on the clean validation set. Our results show that different regularizers target memorization behavior to different extent – dropout being the most effective. We find that dropout, especially coupled with adversarial training, is best at hindering memorization without reducing the model's ability to learn.
```

## Method

The network is the small AlexNet-style convolutional network used elsewhere in the paper, trained on CIFAR-10 and on a copy with every label replaced by a random one; the paper does not say how the replacement labels are drawn. The regularizers and ranges are dropout with rate $0$ to $0.9$, input dropout with rate $0$ to $0.9$, input Gaussian noise with standard deviation $0$ to $5$, hidden Gaussian noise with standard deviation $0$ to $0.3$, weight decay from $0$ to $1$, and dropout with adversarial training with weighting factor $0.2$ to $0.7$ and dropout rate $0.03$ to $0.5$. A separate network is trained for every combination of dataset, regularizer and regularizer strength. For each regularizer, the final training accuracy on the random labels is plotted against the best validation accuracy on clean CIFAR-10 over the strengths tested. The adversarial training uses the critical samples found by the Langevin adversarial sample search of the paper, with its default parameters.

## Remarks

- A flat curve in Figure 10 means that the regularizer reduces the final training accuracy on randY while the best validation accuracy on CIFAR-10 stays the same. The paper does not say whether the random labels are redrawn across epochs.