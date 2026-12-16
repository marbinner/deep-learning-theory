---
type: result
summary: Local greedy activity-perturbed forward gradient matches or approaches backpropagation on MNIST and CIFAR-10, but is clearly worse on ImageNet.
rigor: empirical
provenance: published
source: "[[ren2023scaling]]"
locator: "Section 6 and Tables 3 and 4"
assumes: ["[[MNIST]]", "[[CIFAR-10]]", "[[ImageNet]]", "[[LocalMixer architecture]]", "[[Local greedy forward gradient]]", "[[Activity-perturbed forward gradient]]", "[[Cross-entropy loss]]", "[[InfoNCE loss]]"]
unreported: [initialization, regime]
review: draft
---

Train LocalMixer networks with a [[Local greedy forward gradient]] and [[Activity-perturbed forward gradient]] on MNIST, CIFAR-10 and ImageNet. On supervised MNIST and CIFAR-10 the source reports that local forward gradient matches the test error of backpropagation, while on CIFAR-10 contrastive learning it obtains $26.81\%$ test error against $17.53\%$ for backpropagation. On ImageNet the gap is larger: $58.37\%$ versus $36.82\%$ for supervised learning and $73.24\%$ versus $55.66\%$ for contrastive learning. The source says that the error from greedy learning grows as the problem becomes more complex and requires more layers to cooperate, and that this method significantly outperforms feedback alignment on ImageNet.

```quote
In supervised experiments, there is almost no cost of introducing local greedy losses, and our local forward gradient method can match the test error of backprop on MNIST and CIFAR.
[...]
For CIFAR-10 contrastive learning, our method obtains an error rate approaching that obtained by backprop (26.81% vs. 17.53%)
[...]
On ImageNet, we achieve reasonable performance compared to backprop (58.37% vs. 36.82% for supervised and 73.24% vs. 55.66% for contrastive).
[...]
However, we find that the error due to greediness grows as the problem gets more complex and requires more layers to cooperate.
```

## Method

The experiments use LocalMixer architectures for MNIST, CIFAR-10 and ImageNet with supervised cross-entropy or contrastive InfoNCE losses. The source trains with SGD (and LARS for the ImageNet contrastive experiment), learning rate schedules and batch sizes listed in its training-details section: MNIST batch 128, learning rate $0.01$ and momentum $0.9$ for 1000 epochs; supervised CIFAR-10 batch 128, learning rate $0.01$ and momentum $0.9$ for 200 epochs; contrastive CIFAR-10 uses batch 512 or 2048 with learning rates $1.0$ or $4.0$; ImageNet supervised uses batch 256, learning rate $0.05$ and momentum $0.9$ for 120 epochs, and ImageNet contrastive uses LARS with batch 2048 and learning rate $0.1$ for 800 epochs. Data augmentation differs between supervised and contrastive tasks as described in the source. The test errors are those in Tables 3 and 4.

## Remarks

- The title claim of matching backpropagation on MNIST and CIFAR-10 is the source's summary for supervised learning; the source also notes that local greedy activity-perturbed forward gradient fails to overfit the training set to zero error without data augmentation, which suggests variance is still an issue.
- The source reports that the gap to backpropagation is mostly due to greedy learning rather than gradient estimation on CIFAR-10 contrastive learning, and that local losses substantially improve over global forward gradient and feedback alignment.
- On ImageNet the source its method still falls short of backpropagation and says the result leaves room for further work.
