---
type: paper
title: "AutoAugment: Learning Augmentation Policies from Data"
authors: ["Ekin Dogus Cubuk", "Barret Zoph", "Dandelion Mane", "Vijay Vasudevan", "Quoc V. Le"]
year: 2019
venue: "CVPR 2019"
arxiv: "1805.09501"
summary: Introduces AutoAugment, a search over augmentation policies of sub-policies of two image operations with probabilities and magnitudes, and reports state-of-the-art image classification errors with the policies it finds.
review: draft
---

## What it shows

- **The search space** (Section 3): a policy consists of 5 sub-policies, each an ordered pair of image operations drawn from 16 operations, and each operation has a probability of being applied and a magnitude; for each image in a mini-batch one sub-policy is chosen uniformly at random. The search space has roughly $(16\times 10\times 11)^{10} \approx 2.9\times 10^{32}$ policies.
- **The search algorithm** (Section 3): a controller recurrent network, a one-layer LSTM with 100 hidden units trained by proximal policy optimization with learning rate 0.00035, samples about 15,000 policies per dataset; each policy is scored by the validation accuracy of a child network trained with it, and the sub-policies of the best 5 policies are concatenated into a final policy of 25 sub-policies.
- **Direct search on CIFAR-10, CIFAR-100 and SVHN** (Section 4.1, Table 2): with the policy found on a reduced CIFAR-10 of 4,000 examples for CIFAR-10 and CIFAR-100, and the policy found on a reduced SVHN of 1,000 examples for SVHN, test error falls from 2.7% to 1.5% for PyramidNet+ShakeDrop on CIFAR-10, from 14.0% to 10.7% on CIFAR-100, and from 1.4% to 1.0% for Shake-Shake on SVHN.
- **Direct search on ImageNet** (Section 4.2, Table 3): with a policy found on a reduced ImageNet of 120 classes and 6,000 samples, top-1 validation accuracy rises from 83.1% to 83.5% for AmoebaNet-C, and from 76.3% to 77.6% for ResNet-50.
- **Transfer of a policy** (Section 4.3, Table 4): the ImageNet policy lowers the test error of Inception v4 trained from scratch on five fine-grained datasets, for instance from 19.4% to 13.1% on Caltech-101 and from 6.4% to 5.2% on Stanford Cars.
- **Ablations** (Section 5.1): on CIFAR-10 with Wide-ResNet-28-10, validation accuracy improves with the number of sub-policies up to about 20; randomizing the probabilities and magnitudes of the learned policy gives 3.0% test error and randomizing the whole policy 3.1%, against 2.6% for the learned policy.

## Limits

All results are image classification experiments on CIFAR-10, CIFAR-100, SVHN, ImageNet and five fine-grained datasets, with convolutional networks; the paper proves nothing about why a learned policy helps, and its interpretation of which operations are chosen on each dataset is its reading of the policies it finds. The search is expensive: the paper estimates 5,000 GPU hours on CIFAR-10 and 15,000 on ImageNet for a Tesla P100 (Table 1). The paper states that its controller was trained with reinforcement learning out of convenience and that other discrete search algorithms may do as well (Section 5.1).
