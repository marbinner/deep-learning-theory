---
type: paper
title: "mixup: Beyond Empirical Risk Minimization"
authors:
  - Hongyi Zhang
  - Moustapha Cisse
  - Yann N. Dauphin
  - David Lopez-Paz
year: 2018
venue: "International Conference on Learning Representations (ICLR)"
arxiv: "1710.09412"
summary: Introduces mixup, a data augmentation that trains a network on convex combinations of pairs of training examples and of their one-hot labels.
review: draft
---

## What it shows

- **mixup is a vicinal distribution** (Section 2): a virtual example is $\tilde{x} = \lambda x_i + (1-\lambda) x_j$ with $\tilde{y} = \lambda y_i + (1-\lambda) y_j$, where the two examples are drawn at random from the training data and $\lambda \sim \text{Beta}(\alpha,\alpha)$ for $\alpha \in (0,\infty)$; the paper states that the procedure recovers empirical risk minimization as $\alpha \to 0$.
- **Image classification** (Sections 3.1 and 3.2, Table 1 and Figure 3): on ImageNet-2012, mixup at $\alpha = 0.2$ or $\alpha = 0.4$ lowers the top-1 validation error of ResNet-50, ResNet-101 and ResNeXt-101 against empirical risk minimization, for instance from 22.1% to 21.5% for ResNet-101 at 90 epochs; for ResNeXt-101 64*4d the mixup model trained for 90 epochs reaches 19.8%, against 20.4% for the ERM model that Xie et al. (2016) trained for 100 epochs. On CIFAR-10 and CIFAR-100 with $\alpha = 1$, the test error of PreAct ResNet-18, WideResNet-28-10 and DenseNet-BC-190 falls, for instance from 3.8% to 2.7% for WideResNet-28-10 on CIFAR-10.
- **Corrupted labels** (Section 3.4, Table 2): with 20%, 50% or 80% of the CIFAR-10 training labels replaced by random noise, mixup with a large $\alpha$ (8 or 32) reaches a lower best and final test error than dropout, and the paper reports that mixup together with dropout performs best of all.
- **Adversarial examples** (Section 3.5, Table 3): on ImageNet-2012 with ResNet-101, the mixup model has a top-1 error of 75.2% against 90.7% for the ERM model under the white-box fast gradient sign method, and the paper reports it as 2.7 times more robust in that setting.
- **Speech and tabular data** (Sections 3.3 and 3.6, Figure 4 and Table 4): mixup lowers the classification error on the Google commands dataset with VGG-11, and the paper reports that it improves the average test error on four of six UCI datasets and never does worse.
- **Generative adversarial networks** (Section 3.7, Figure 5): the paper trains the discriminator on $\lambda x + (1-\lambda) g(z)$ with the target $\lambda$, and reports that this stabilizes the training of GANs on two toy datasets.
- **Ablation** (Section 3.8, Table 5): on CIFAR-10 with PreAct ResNet-18, mixup that mixes random pairs from all classes reaches a median test error of 4.24% with the smaller of the two weight decays and 4.68% with the larger, while empirical risk minimization reaches 5.53% and 5.18%; the paper reports that mixup is the best of the augmentations it tests and that it prefers the smaller weight decay, whereas empirical risk minimization prefers the larger.

> [!notation]
> - $\alpha$ — the parameter of the beta distribution from which the mixing weight of mixup is drawn.
> - $g$ — the generator of the generative adversarial network.
> - $z$ — the noise vector that the generator takes as its input.

## Limits

The experiments are image classification on ImageNet-2012, CIFAR-10 and CIFAR-100, speech classification on Google commands, six UCI tabular classification problems, and two toy datasets for the GAN experiments; the paper states no theorem about why mixup helps, and says in Section 5 that it does not have a theory for the best value of $\alpha$. The definition is stated for one-hot label encodings, and the paper says that extending it to regression is straightforward while structured prediction is less obvious (Section 5). The choice of $\alpha$ that works is reported per experiment: 0.1 to 0.4 on ImageNet-2012 (Section 3.1), 1 on CIFAR (Section 3.2), 0.1 or 0.2 on Google commands (Figure 4), and 1 to 32 for the corrupted-label experiments (Section 3.4).
