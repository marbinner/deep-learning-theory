---
type: paper
title: "Sharpness-Aware Minimization for Efficiently Improving Generalization"
authors: [Pierre Foret, Ariel Kleiner, Hossein Mobahi, Behnam Neyshabur]
year: 2020
venue: "International Conference on Learning Representations (ICLR) 2021"
arxiv: "2010.01412"
doi: 10.48550/arXiv.2010.01412
summary: Introduces Sharpness-Aware Minimization, which seeks parameters whose whole neighbourhood has low training loss, and reports empirical results showing that this improves generalization across image classification and finetuning tasks.
review: draft
---

## What it shows

- A generalization bound relates the test loss to the maximum training loss over a neighbourhood of the parameters, plus a regularizer on their magnitude, under the assumption that a Gaussian perturbation of the parameters does not decrease the test loss (Theorem 1, stated informally; the full PAC-Bayes bound is Theorem 2).
- Sharpness-Aware Minimization (SAM) minimizes a loss whose value is the maximum training loss over a neighbourhood of the parameters, approximated by a single gradient step that first moves to the neighbourhood's worst point.
- SAM improves test accuracy over the base optimizer on CIFAR-10, CIFAR-100, ImageNet and finetuning tasks, on WideResNets, PyramidNets and ResNets, and gives state-of-the-art results on several.
- SAM finds minima with lower Hessian curvature: the Lanczos-approximated spectrum of a WideResNet40-10 trained with SAM has a smaller largest eigenvalue and a smaller ratio of the largest to the fifth eigenvalue at convergence than the same network trained without it.
- SAM provides robustness to label noise on par with methods built for noisy labels.
- The paper proposes a variant of sharpness computed on a subsample of the training set, m-sharpness, which correlates better with the models' actual generalization gaps on the two tasks studied than the full-training-set measure suggested by Theorem 1.

## Limits

- The generalization bound is a PAC-Bayes bound that assumes the test loss does not decrease under a Gaussian perturbation of the parameters, a condition the paper expects to hold at the final solution but not for arbitrary parameters.
- The SAM objective is optimized by a first-order approximation that drops the second-order terms; the paper reports that including them degraded performance on the one example it tested.
- The improvement is empirical and is measured on the benchmarks studied; the paper does not prove that lower sharpness causes better generalization.
- The paper notes that earlier sharpness measures are hard to compute and differentiate through, which SAM avoids by needing two gradient computations per iteration.