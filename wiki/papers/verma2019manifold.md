---
type: paper
title: "Manifold Mixup: Better Representations by Interpolating Hidden States"
authors:
  - Vikas Verma
  - Alex Lamb
  - Christopher Beckham
  - Amir Najafi
  - Ioannis Mitliagkas
  - Aaron Courville
  - David Lopez-Paz
  - Yoshua Bengio
year: 2019
venue: "International Conference on Machine Learning (ICML), PMLR 97:6438-6447"
arxiv: "1806.05236"
summary: Introduces Manifold mixup, a regularizer that mixes two training examples at a randomly chosen hidden layer of the network, interpolating their representations and their labels with the mixup weights.
review: draft
---

The tables of Sections 5.1-5.3 carry different numbers in the two versions: Tables 1-3 are the same in both, and Tables 4-7 of the arXiv version are Tables 5-7 of the published paper in a different order. The table numbers below are those of the published paper, whose page the venue line names. The authors list is the arXiv record's, which carries eight names; the published record and the paper's byline carry seven, without Aaron Courville, whom the arXiv record and the arXiv paper's own byline list between Ioannis Mitliagkas and David Lopez-Paz.

## What it shows

- **Manifold mixup is mixup at a hidden layer** (Section 2): a network is split at a layer drawn at random from a set of eligible layers, which may include the input layer; two minibatches are processed to that layer, and there the mixup of [[zhang2018mixup]] is applied to the representations and to the one-hot labels with the same weight; the mixed minibatch is then carried to the output and its loss and gradients update every parameter, including the layers before the mixing. When the set of eligible layers is only the input layer, the procedure reduces to input mixup.
- **The training objective** (Section 2, Equation (1)): the expected loss of the network on a mixup taken at a random eligible layer, over two pairs of examples drawn from the data distribution and a mixing weight from the beta distribution with both parameters equal to $\alpha$ (see the notation block below).
- **Flattening theory** (Section 3.1, Theorem 1 and Corollary 1): in an idealized setting where the network maps inputs to a representation space and then to outputs by arbitrary functions of each, and the mixup loss (written `J(P)` in the source) is minimized over both maps, if the representation space (written `\mathcal{H}` in the source) has a dimension at least one less than the number of classes (written `d` in the source), the loss is zero and the optimal map from representation to output is linear; if its dimension is greater than one less than the number of classes, the representations of the training points lie on a subspace whose dimension is the dimension of the representation space plus one minus the number of classes (written `\dim(\mathcal{H}) - d + 1` in the source).
- **Flattening in practice** (Section 3.2): on MNIST with fully connected networks, mixing at a single fixed hidden layer reduces the sum of all singular values but the largest, of the class-specific representations at the first hidden layer, from 78.67 (baseline) to 40.98, the only regularizer of those tested that achieves this reduction (weight decay, dropout and input mixup lower only the largest).
- **Supervised learning** (Section 5.1, Tables 1, 2, 3): on CIFAR-10, CIFAR-100 and SVHN with PreActResNet18, PreActResNet34 and Wide-Resnet-28-10, and on TinyImageNet with PreActResNet18, mixing at layers drawn at random gives lower test error and lower test negative log-likelihood than no mixup and than input mixup, and lower test error than AdaMix on CIFAR-10 and CIFAR-100; on CIFAR-10 with PreActResNet18 the test error falls from 4.83% to 2.95% and the test negative log-likelihood from 0.190 to 0.137 over five runs.
- **Generalization to novel deformations** (Section 5.2, Table 5 of the published paper, Table 4 of the arXiv version): PreActResNet34 models trained on CIFAR-100 and tested on novel rotations, shearings and rescalings are most accurate with Manifold mixup.
- **Adversarial examples** (Section 5.3, Table 7): on CIFAR-10 with PreActResNet18 the accuracy under the single-step FGSM attack rises from 36.32% with no mixup and 71.51% with input mixup to 77.50% with Manifold mixup; the paper reports that the gain does not extend to stronger multi-step attacks such as PGD, and that the defense does not come from gradient masking (Appendix D).
- **Ablation on the mixing layer and the hyperparameters** (Section 5.1, Tables 4 and 6, Appendix C): on CIFAR the eligible layers in the experiments are the input layer and the outputs of the first and second residual blocks of the PreActResNets, and of the first residual block only of Wide-ResNet-20-10, chosen uniformly at random; the mixing weight is best at $\alpha = 2$ on CIFAR-10, CIFAR-100 and SVHN and at $\alpha = 0.2$ on TinyImageNet, and the method is reported robust to the choice of $\alpha$ and of the set of eligible layers.
- **Gradients through the earlier layers matter** (Section 5.1): zeroing the gradient updates after the mixing layer of a PreActResNet18 on CIFAR-10 gives a test error of 4.33%, worse than input mixup and Manifold mixup and better than the baseline, which the source reads as evidence that the layers before the mixing operation are updated as well.

> [!notation]
> - $\alpha$ — the parameter of the beta distribution from which the mixing weight of the mixup is drawn.

## Limits

The flattening result holds in the idealized setting of Section 3.1: the functions realizable by the network from input to representation and from representation to output are arbitrary, and the loss is minimized over both; Theorem 1 says nothing about a trained network, and the paper validates the flattening empirically on MNIST with small fully connected networks and on bottleneck models. The experiments are image classification on CIFAR-10, CIFAR-100, SVHN, TinyImageNet and MNIST, with residual networks and fully connected networks, a synthetic dataset generated from known factors of variation (Appendix A), and a GAN trained on CIFAR10 (Appendix E); the gain over input mixup is reported for these settings only. The paper's connection to the brain (Section 6) is stated as an intriguing hypothesis.
