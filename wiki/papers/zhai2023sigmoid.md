---
type: paper
title: "Sigmoid Loss for Language Image Pre-Training"
authors: [Xiaohua Zhai, Basil Mustafa, Alexander Kolesnikov, Lucas Beyer]
year: 2023
venue: "2023 IEEE/CVF International Conference on Computer Vision (ICCV), pp. 11975-11986"
arxiv: "2303.15343"
doi: 10.1109/ICCV51070.2023.01100
summary: Proposes SigLIP, a pairwise sigmoid loss for language-image pre-training that needs no global view of the batch, and reports it beats the softmax loss at small batch sizes.
review: draft
---

## What it shows

- Proposes the [[Sigmoid contrastive loss]] for language-image pre-training (SigLIP): every image-text pair is scored independently, as a binary classification over all pair combinations with positive labels for the matching pairs and negative labels for all others, so no global normalization factor over the batch is needed (Section 3.2).
- Gives the loss on a batch of $n$ image-text pairs as the average over all pairs of $\log\bigl(1 + \mathrm{e}^{\zeta(-\tau\, u \cdot v + g)}\bigr)$, with $u$ and $v$ the L2-normalized image and text embeddings, $\zeta$ the label of the pair, a learnable temperature $\tau = \exp(\tau')$ and a learnable bias $g$, initialized to $\tau' = \log 10$ and $g = -10$, which the paper says makes training start close to the prior (Section 3.2, Algorithm 1).
- Reports that the sigmoid loss performs significantly better than the softmax loss when the batch size is smaller than 16k, that the gap closes as the batch grows, and that the loss is symmetric, requires just a single pass and that a typical implementation of it requires less memory than the softmax loss, which enables training at a batch size of one million with performance saturating at 32k (Section 1, Figure 2).
- Trains SigLiT (a frozen image tower, a trained text tower) to 79.7% ImageNet zero-shot accuracy in one day on four TPUv4 chips (Table 1, Section 4.4), and from-scratch SigLIP to 72.1% zero-shot accuracy with 32 chips in two days (Table 1, Section 4.5); SigLIP's more demanding from-scratch training reaches 73.4% in five days with 32 chips (Table 1, Section 1).
- Reports that disabling weight decay on a pretrained image encoder, applying it only to the randomly initialized text model, significantly improves SigLIP fine-tuning results (Section 4.5, Figure 4).
- Reports that reducing the second-moment parameter $\beta_2$ of Adam and AdaFactor from 0.999 to 0.95 stabilizes large-batch training, and sets it to 0.95 in all experiments (Section 4.7, Figure 5).
- Reports that in the study of the positive-to-negative ratio, randomly removing negatives to rebalance deteriorates performance, keeping the easiest negatives does not work, and keeping the hardest negatives almost maintains quality (Section 4.8, Figure 6).
- Reports that enabling the bias term with $-10$ initialization at the default $t' = \log 10$ improves results over no bias or a zero initialization on all three tasks, ImageNet, Oxford-IIIT Pet and CIFAR-100 zero-shot transfer (Section 4.9, Table 4).
- Reports that models trained with the sigmoid loss are increasingly robust to added data noise — images replaced with uniform random noise, random tokens, shuffled batch alignment — over the corresponding softmax baselines (Section 4.10, Figure 7).
- Scales SigLIP and mSigLIP to 40 billion examples seen at 32k batch size with ViT-B, ViT-L and Shape-Optimized-400M encoders, and reports SigLIP outperforming CLIP and OpenCLIP on zero-shot classification and retrieval, with the Shape-Optimized 400M ViT beating all larger compared models (Section 4.6, Table 3).

## Limits

- The comparisons of the sigmoid and the softmax loss are experiments on image-text pre-training at the batch sizes and model sizes the paper runs; no theorem is proved about either loss.
- The assumption that for all images $i$ the text associated with a different image $j$ is not related to $i$, and, vice versa, that the image associated with a different text is not related to it, is stated for practical purposes and noted by the paper to be "usually noisy and imperfect" (Section 3).
- The claim that the bias initialization makes training start close to the prior is the paper's stated reason for the $-10$ initialization, supported by the ablation of Table 4, not a proved property of the loss.
- The paper reports no theory of why the sigmoid loss outperforms the softmax loss at small batch sizes; it states as advantages that the loss is symmetric, needs a single pass and that a typical implementation needs less memory, which allows larger batches, and it reports that performance saturates at 32k.

> [!notation]
> - $u$ — the embedding of an image: the output of the image model divided by its Euclidean norm.
> - $v$ — the embedding of a text: the output of the text model divided by its Euclidean norm.
> - $\zeta$ — the label of a pair: $1$ for a matching pair, $-1$ otherwise.
> - $\tau$ — the temperature of the loss, $\exp(\tau')$, with $\tau'$ a learnable parameter initialized to $\log 10$.
> - $g$ — the learnable bias term of the loss, initialized to $-10$.
> - $\beta_2$ — the second-moment parameter of the Adam and AdaFactor optimizers.