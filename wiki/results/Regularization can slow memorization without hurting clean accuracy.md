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

For a small AlexNet-style convolutional network trained on CIFAR-10 with entirely random labels, the final training accuracy on the random labels and the best validation accuracy on clean CIFAR-10 vary in different ways as a regularizer is strengthened. The authors report dropout as the most effective: it can reduce the training accuracy on random labels while the best clean validation accuracy stays roughly the same. The other regularizers tested — input dropout, input Gaussian noise, hidden Gaussian noise, weight decay, and dropout with adversarial training — change the training accuracy on random labels by different amounts and affect clean validation accuracy differently. The authors report dropout with adversarial training as the best at hindering memorization without reducing the model's ability to learn.

## Method

The network is the small AlexNet-style convolutional network used elsewhere in the paper, trained on CIFAR-10 and on a copy with every label replaced by a uniformly random label. The regularizers and ranges are dropout with rate $0$ to $0.9$, input dropout with rate $0$ to $0.9$, input Gaussian noise with standard deviation $0$ to $5$, hidden Gaussian noise with standard deviation $0$ to $0.3$, weight decay from $0$ to $1$, and dropout with adversarial training with weighting factor $0.2$ to $0.7$ and dropout rate $0.03$ to $0.5$. A separate network is trained for every combination of dataset, regularizer and regularizer strength. For each regularizer, the final training accuracy on the random labels is plotted against the best validation accuracy on clean CIFAR-10 over the strengths tested.

## Remarks

- The fitted random labels are fixed across epochs, so reducing training accuracy on them means that the regularizer has slowed or prevented memorization rather than changed the targets.