---
type: paper
title: "Decoupled Contrastive Learning"
authors: ["Chun-Hsiao Yeh", "Cheng-Yao Hong", "Yen-Chi Hsu", "Tyng-Luh Liu", "Yubei Chen", "Yann LeCun"]
year: 2022
venue: "Computer Vision – ECCV 2022, pp. 668-684"
arxiv: "2110.06848"
doi: 10.1007/978-3-031-19809-0_38
summary: Finds that the InfoNCE gradient carries one multiplier coupling every positive and negative term, removes it to give the decoupled loss, and reports results that are competitive without large batches.
review: draft
---

## What it shows

- The gradient of the InfoNCE loss of SimCLR carries one multiplier per anchor, in front of every partial gradient of that term; it is the probability that the anchor's own view is not the selected negative, so it is small when the task is easy and the batch small (Proposition 1, Equation 7).
- Removing the positive term from the denominator removes the multiplier and gives the decoupled contrastive loss: an alignment term in the inner product of the two views, plus the log of the sum of the negative exponentials (Proposition 2, Equations 8–9).
- Measured on a pre-trained SimCLR baseline, the distribution of the multiplier shifts with the batch size: the smaller batch sizes make $q_B$ cluster towards $0$, and the larger batch sizes push the distribution towards $\delta(1)$, with the average also approaching $1$ (Figure 1, Section 1, and the discussion of Figure 1(b) in Section 2).
- Empirically, the decoupled loss reaches competitive results on ImageNet-1K, ImageNet-100, CIFAR-10 and CIFAR-10 without large batch size, momentum encoding or long training, its gain over the InfoNCE baseline is smaller at large batch size, and it improves the speech models it is combined with (Sections 4.2 and 4.3, Table 7).

## Notation of the source

The source writes the embedding of an example as `z`, the temperature as `\tau` and the sum of the negative exponentials of one anchor as `U_{i,k}`. This note quotes those three as code and uses none of them as a formula.

> [!notation]
> - $q_B$ — the negative-positive-coupling multiplier of the source, the fraction of the gradient of one anchor that the NPC term leaves: the source's `q_{B}`. It is the multiplier that [[The decoupled contrastive loss removes the multiplier that couples the positive and the negative terms]] states for one anchor's partial gradients, written here in the source's own form.
> - $\delta(1)$ — the Dirac mass at $1$: the limit the distribution of $q_B$ is pushed towards at large batch size, as the source writes it in its Figure 1(b).

## Limits

- The analysis is of the gradient of one term of the SimCLR loss and does not say what the representation learns; the coupling is described as reducing learning efficiency, which the source supports by measurements of the multiplier and of accuracy, not by a theorem about training.
- The improvement over the InfoNCE baseline is small at large batch size (Section 5, "DCL Convergence for Large Batch Sizes", Table 9). The source gives its reason there as the multiplier $q_B$ approaching $0$ as the batch grows, and the InfoNCE loss converging to the decoupled one as the batch size approaches infinity; this is at odds with its own Figure 1, which reports $q_B$ approaching $1$ at large batch size (Section 2). The two statements are quoted here as the paper makes them.
- The paper says nothing about same-class negatives: its negatives are all the other views of the batch, whether or not they share the anchor's class.
