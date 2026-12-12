---
type: paper
title: "How Does Critical Batch Size Scale in Pre-training?"
authors:
  - Hanlin Zhang
  - Depen Morwani
  - Nikhil Vyas
  - Jingfeng Wu
  - Difan Zou
  - Udaya Ghai
  - Dean Foster
  - Sham M. Kakade
year: 2025
venue: "International Conference on Learning Representations (ICLR) 2025"
arxiv: "2410.21676"
summary: "Measures the critical batch size of language model pre-training from 85M to 1.2B parameters, finds it scales with the data size, and explains this with an infinite-width argument and a least-squares analysis."
review: draft
---

> [!notation]
> - $B^{\star}$ — the critical batch size of the source, defined in its Definition 1 as the largest batch size at which the steps to a target loss are at most 20% above the linear extrapolation from the optimal batch size.
> - $N$ — the model size of the source, in parameters; the wiki reserves $p$ for the number of trainable parameters.
> - $D$ — the number of training tokens of the source; the wiki reserves $n$ for the number of training examples.
> - $a$ — the capacity exponent of the source's power-law condition on the eigenvalues of the input covariance.
> - $s$ — the source exponent of the source's power-law condition on the alignment of the target with the eigenvectors; the source writes it `b`.
> - $\gamma$ — the constant learning rate of the source's minibatch SGD analysis; the wiki reserves $\eta$ for the learning rate.

## What it shows

- The critical batch size, measured as the batch size at which reaching a target validation loss costs 20% more steps than the linear extrapolation from the optimal batch size (Definition 1), grows with the number of training tokens and barely grows with the model size at a fixed token count: controlled runs at a fixed data size give `B* = 621.341 N^0.087` (Section 3.3), while compute-optimal scaling gives `B* = 93.20 N^0.47`, and at a fixed model size the critical batch size grows with the tokens trained on.
- In an infinite-width limit of networks obeying the master theorem of Yang and Hu (2021), the loss at a fixed step count is the same for every width above some finite width, so the critical batch size is expected to stop growing with the width beyond a point (Theorem 2).
- For minibatch SGD on well-specified Gaussian linear regression with a constant learning rate $\gamma \lesssim \min\{B/\operatorname{tr}(\Sigma), 1/\lVert\Sigma\rVert\}$, the expected excess risk of the averaged iterates depends on the batch size and the learning rate only through their ratio for a fixed data size (Theorem 3), and under power-law capacity and source conditions the critical batch size that attains the optimal excess-risk rate with the fewest steps is $B^{\star} \asymp D^{1-a/\min\{s,2a+1\}}$ (Corollary 2), with $D$ the number of samples, $a$ the capacity exponent and $s$ the source exponent.

## Limits

- The infinite-width theorem needs a fixed learning-rate schedule, data ordering and batch size as the width grows; the source motivates the schedule with maximal update parameterization, under which hyperparameters transfer with width.
- The least-squares analysis is of one algorithm on one solvable model: constant learning rate, one pass over the data, averaged iterates, Gaussian inputs, and power-law conditions on the covariance of the inputs and on the target. The measured exponent $0.47$ on transformers is a fit over models from 85M to 1.2B parameters and is not derived from the theorem.
- The measurement trains with a constant learning rate and exponential weight averaging rather than a decay schedule, and the source benchmarks it against cosine and WSD schedules only at the optimal step counts (Section 2.2).