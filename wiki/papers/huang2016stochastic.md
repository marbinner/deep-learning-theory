---
type: paper
title: "Deep Networks with Stochastic Depth"
authors: [Gao Huang, Yu Sun, Zhuang Liu, Daniel Sedra, Kilian Q. Weinberger]
year: 2016
venue: "European Conference on Computer Vision (ECCV) 2016, Lecture Notes in Computer Science 9908, pp. 646-661"
arxiv: "1603.09382"
doi: 10.1007/978-3-319-46493-0_39
summary: Introduces stochastic depth, which drops whole residual blocks at random during training with survival probabilities that decay linearly with depth, and reports lower test error and shorter training time on image classification.
review: draft
---

## What it shows

- Defines stochastic depth: the source drops whole residual blocks at random during training. Each block is multiplied by a Bernoulli variable that indicates whether the block is active, and the block's survival probability is the probability that it is active. With the source's own symbols, the update rule of the block becomes `H_ℓ = ReLU(b_ℓ f_ℓ(H_{ℓ-1}) + id(H_{ℓ-1}))`, so a dropped block reduces to the identity when its input is non-negative (Section 3, Eq. (2)-(3)).
- Assigns the survival probabilities by a linear decay rule from 1 at the input to `p_L` at the last block, `p_ℓ = 1 − (ℓ/L)(1 − p_L)`, and uses `p_L = 0.5` throughout its experiments (Section 3, Eq. (4); Section 4).
- States that the expected number of active blocks during training is the sum of the survival probabilities, which under the linear rule with `p_L = 0.5` is `(3L − 1)/4`, so a 110-layer network with 54 blocks trains with an average of about 40 blocks and is used with all 54 at test time (Section 3).
- Rescales each block by its survival probability at test time, because during training the next layer's weights are calibrated for that survival probability, so that every block is active and each contributes as often as its expected participation during training (Section 3, Eq. (5)).
- Reports test errors on CIFAR-10 (5.25% for the 110-layer network with augmentation, and 4.91% for a 1202-layer network, a result the paper leaves out of Table 1 because that architecture was trained on only one data set), CIFAR-100 (24.98%), SVHN (1.75%) and ImageNet (21.98% at 120 epochs, against the constant-depth baseline's 21.78% at 120 epochs and 23.06% at 90) for residual networks trained with stochastic depth (Table 1; Sections 4, "Training with a 1202-layer ResNet" and "ImageNet").
- Reports a training-time saving of about 25% under the linear rule with `p_L = 0.5`, and a 40% saving with `p_L = 0.2` at the same test error as the constant-depth network on CIFAR-10 (Section 3; Table 2; Section 5, "Hyper-parameter sensitivity").
- Observes that the mean absolute gradient magnitude at the first convolutional layer of the first residual block is always larger with stochastic depth, on CIFAR-10, and offers as one explanation that training with it trains an implicit ensemble of `2^L` networks of different depths, similar to dropout but making the network shorter instead of thinner (Sections 1, 3 and 5, "Improved gradient strength").

## Limits

- The paper states no theorem. Its accounts of why the procedure works — strengthened gradients in earlier layers and the implicit ensemble of different depths — are offered as observations and hypotheses, not proved (Sections 1 and 5).
- The experiments are image classification with convolutional residual networks on CIFAR-10, CIFAR-100, SVHN and ImageNet only; the networks of its experiments are trained with batch normalization, weight decay and data augmentation as stated per data set (Section 4).
- On ImageNet the 152-layer network trained for 90 epochs has a slightly higher validation error than the constant-depth baseline (23.38% against 23.06%); the gain comes from training longer within the saved time (Section 4, "ImageNet").
- The derivation that a dropped block reduces to the identity uses that the block's input is non-negative, which holds for the architectures used because of the final ReLU of each block (Section 3, after Eq. (3)).