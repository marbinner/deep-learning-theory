---
type: definition
kind: procedure
family: regularizer
summary: "A data augmentation that draws, for each training image, a fixed number of transformations uniformly from a list and applies each at one shared magnitude, whose two hyperparameters are tuned on the target task itself."
axis: objective
source: "[[cubuk2020randaugment]]"
locator: "Section 3, Methods"
built-from: ["[[AutoAugment]]"]
penalizes: "The training inputs: each image is transformed by a fixed number of transformations drawn uniformly at random from a list of image operations, each applied at the same magnitude, which is a hyperparameter of the training run rather than something searched for."
stochastic: yes
review: draft
---

**RandAugment** is a [[Augmentation distribution|data augmentation]] of images that, for each training image $x$, draws $N$ transformations from a list of $K$ image operations uniformly at random and applies them to the image in turn, each at one shared magnitude $M$, so that a policy is specified by the two hyperparameters $N$ and $M$:

$$x \mapsto \mathrm{tr}_{N}\bigl(\cdots \mathrm{tr}_{2}\bigl(\mathrm{tr}_{1}(x; M); M\bigr)\bigr), \qquad \mathrm{tr}_{1}, \dots, \mathrm{tr}_{N} \sim \operatorname{Unif}\{\text{the } K \text{ transformations}\},$$

where the $N$ transformations are drawn independently and uniformly from the list of $K$ and each is applied at the magnitude $M$, on the integer scale from 0 to 10 of the source of AutoAugment, so that a value of 10 is the maximum strength of the transformation. There is no separate search phase and no learned probability: the transformations are always selected with uniform probability, and $N$ and $M$ are tuned by grid search on the target task itself, the source reporting that this simple search suffices to match or surpass the augmentation methods that search on a separate proxy task on the classification datasets it tries (CIFAR-10/100, SVHN, ImageNet) and to come within 0.3 mAP of AutoAugment on COCO. The source's list of $K = 14$ transformations is identity, autoContrast, equalize, rotate, solarize, color, posterize, contrast, brightness, sharpness, shear-x, shear-y, translate-x and translate-y.

```quote
Previous work indicates that the main benefit of learned augmentation policies arise from increasing the diversity of examples [5, 20, 25]. [...] In order to reduce the parameter space but still maintain image diversity, we replace the learned policies and probabilities for applying each transformation with a parameter-free procedure of always selecting a transformation with uniform probability $\frac{1}{K}$. Given $N$ transformations for a training image, RandAugment may thus express $K^{N}$ potential policies. [...] In order to reduce the parameter space further, we observe that the learned magnitude for each transformation follows a similar schedule during training (e.g. Figure 4 in [20]) and postulate that a single global distortion $M$ may suffice for parameterizing all transformations. [...] The resulting algorithm contains two parameters $N$ and $M$ and may be expressed simply in two lines of Python code (Figure 2). Both parameters are human-interpretable such that larger values of $N$ and $M$ increase regularization strength. Standard methods may be employed to efficiently perform hyperparameter optimization [45, 14], however given the extremely small search space we find that naive grid search is quite effective (Section 4.1).
```

> [!notation]
> - $\mathrm{tr}_{j}$ — the $j$-th of the $N$ transformations drawn for the image; each is an operation of the list of $K$.
> - $N$ — the number of transformations applied to each training image.
> - $M$ — the shared magnitude of the drawn transformations, on the integer scale from 0 to 10.

## Remarks

- The source does not write the augmented image as a formula; the equation above is its words of Section 3, where the operations are "applied" in sequence — the code of Figure 2 returns the list `[(op, M) for op in sampled_ops]`, `sampled_ops = np.random.choice(transforms, N)`. Each transformation is drawn with its own magnitude equal to the global `M`; the source writes the magnitude as `M`, the number of transformations as `N`, and the list of transformations as `transforms`. The source writes the number of transformations in the list as `K`; this wiki reserves $K$ for a kernel ([[Notation for data and models]]), so this note gives it no symbol and writes the number 14 where the count is needed.
- The magnitude scale follows the source of AutoAugment: each transformation resides on an integer scale from 0 to 10, a value of 10 indicating the maximum scale for that transformation (Section 3). The experiments of the source use magnitudes beyond 10: the preliminary study of Section 4.1 parameterizes `M` on a uniform linear scale ranging from 0 to 30, the ablation of Section 4.6 uses `M = 4`, and the ImageNet experiments of Appendix A.2.3 find the optimal magnitude 9 for ResNet-50, 17 for EfficientNet-B5 and 28 for EfficientNet-B7. The 0-to-10 scale is the scale of a single operation's maximum, not a bound on the values tried.
- The four schedules of the magnitude were compared in Appendix A.1.1: constant, random, linearly increasing, and random with increasing upper bound; all performed equally well, and the constant magnitude was chosen because it has a single hyperparameter. Tying all magnitudes into one value loses little: changing the magnitude of one transformation while keeping the rest fixed changed accuracy by at most 0.19% over the tied value (Appendix A.1.2, Figure 5).
- The transformation list is the same on every dataset the source tries (CIFAR-10, CIFAR-100, SVHN, ImageNet and COCO), and the source reports that performance improves as more of the 14 transformations are included, though even two give more than 1% average improvement on CIFAR-10 (Section 4.6). RandAugment is applied on top of the baseline preprocessing of each dataset where the source says so: on SVHN Cutout is applied after RandAugment, on ImageNet horizontal flipping and random crops are applied before RandAugment, and on COCO horizontal flipping and scale jitters are added; on CIFAR-10 the default augmentations of all methods include flips, pad-and-crop and Cutout, and the source does not state their order relative to RandAugment (Sections 4.2 and A.2.2, A.2.3, A.3).
- The source draws the transformations uniformly for every image, with no probability of applying each; Section 4.7 studies learning the $K$ probabilities by a first-order density-matching approximation and reports small further gains on CIFAR-10 and reduced CIFAR-10, at a computational cost that is prohibitive for large images. That variant is not RandAugment.
- Unlike AutoAugment, RandAugment has no separate search phase on a proxy task: its two hyperparameters are chosen by grid search on the target task, which the source motivates from the observation that the optimal augmentation strength grows with model and dataset size, so that a policy searched on a small proxy task may be sub-optimal for a larger target task (Sections 3, 4.1; the observation is over the Wide-ResNet family on CIFAR-10).