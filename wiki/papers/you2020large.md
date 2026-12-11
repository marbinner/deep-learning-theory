---
type: paper
title: "Large Batch Optimization for Deep Learning: Training BERT in 76 minutes"
authors: ["Yang You", "Jing Li", "Sashank Reddi", "Jonathan Hseu", "Sanjiv Kumar", "Srinadh Bhojanapalli", "Xiaodan Song", "James Demmel", "Kurt Keutzer", "Cho-Jui Hsieh"]
year: 2020
venue: "International Conference on Learning Representations (ICLR 2020)"
arxiv: "1904.00962"
summary: Introduces LAMB, an optimizer that rescales Adam's update layer by layer, and trains BERT with batches of tens of thousands in 76 minutes.
review: draft
---

## What it shows

- **A layer-wise adaptation strategy for large batches** (Section 3): the update of a base algorithm is normalized to unit norm within each layer, and the learning rate is multiplied by a positive function of the norm of that layer's parameters, which the source clips to an interval.
- **[[LAMB]]** (Section 3.2, Algorithm 2): the strategy applied with Adam as the base algorithm, so that the update is normalized both per coordinate, by the square root of the second moment, and per layer.
- **Convergence to a stationary point in the nonconvex setting of the paper** for LARS (Theorem 2) and for LAMB (Theorem 3), with a worse rate when the decay rate of the second moment is positive than when it is zero.
- **Empirical results** (Section 4): BERT pre-training with a batch size of 32K, fine-tuned on SQuAD-v1 as the source does, reaches an F1 score of 91.475 against 90.395 for the baseline, and with a mixed batch of 64K in the first stage and 32K in the second the run takes 76.19 minutes (Table 1); ResNet-50 on ImageNet reaches 76.66% top-1 at a batch size of 16K, against 75.20% for momentum (Table 3).

## Limits

- The convergence theorems are stated for the case where the decay rate of the first moment and the weight decay are zero, with the batch size equal to the number of iterations, a fixed learning rate that the theorem sets from the initial and optimal values of the objective, the smoothness constants, the bound on the scaling function and the number of iterations, and the scaling function bounded between two positive constants; the bound for LAMB also assumes that every layer has the same width. The source says that its analysis extends to the general case but does not give it.
- The empirical comparison is on TPUv3 hardware, on BERT pre-training and on ResNet-50 on ImageNet (Section 4) and, at small batch sizes, on CIFAR-10 with DavidNet and MNIST with LeNet (Appendix G); the learning rate is the only hyperparameter of LAMB that the source tunes.
- The source uses a linear-epoch learning-rate warmup in its BERT runs, and reports that the second stage of the mixed-batch run, which is a different optimization problem, needs a re-warmup.
