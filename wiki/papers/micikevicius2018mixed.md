---
type: paper
title: "Mixed Precision Training"
authors: [Paulius Micikevicius, Sharan Narang, Jonah Alben, Gregory Diamos, Erich Elsen, David Garcia, Boris Ginsburg, Michael Houston, Oleksii Kuchaiev, Ganesh Venkatesh, Hao Wu]
year: 2018
venue: International Conference on Learning Representations (ICLR)
arxiv: "1710.03740"
summary: Introduces mixed precision training with IEEE half-precision weights, activations and gradients, an FP32 master copy of the weights, loss scaling and FP32 accumulation of dot products, and shows accuracy matched to FP32 across many tasks.
review: draft
---

## What it shows

- Introduces mixed precision training: weights, activations and gradients are stored in IEEE half-precision (FP16) format, which nearly halves the memory needed and doubles or more the arithmetic throughput on recent GPUs (Abstract, Section 1).
- Proposes three techniques to prevent the loss of information in the narrower range of FP16: an FP32 master copy of the weights that accumulates the updates in the optimizer step (Section 3.1), loss scaling that multiplies the loss so that small gradients do not underflow to zero (Section 3.2), and FP16 dot products that accumulate their partial products into FP32 (Section 3.3).
- Explains why the FP32 master copy is needed: updates smaller than $2^{-24}$ become zero in FP16 (about 5% of the weight gradients of a Mandarin speech model have exponents below $-24$), and an update whose magnitude is more than 2048 times smaller than the weight it is added to becomes a zero in the addition that cannot be recovered (Section 3.1). On the Mandarin speech model, updating FP16 weights without the master copy loses 80% of the relative accuracy (Section 3.1, Figure 2).
- Shows that loss scaling is what makes some networks trainable at all in FP16: the Multibox SSD detector diverges without it and matches the FP32 mean average precision with a scaling factor of 8, and the bigLSTM language model diverges after 300K iterations without it and matches the FP32 perplexity with a factor of 128 (Section 3.2, Section 4.2, Section 4.5).
- Reports top-1 accuracy on ILSVRC matched to the FP32 baseline, with identical hyper-parameters and without loss scaling, for AlexNet, VGG-D, GoogLeNet, Inception v2, Inception v3 and ResNet-50 (Section 4.1, Table 1), and comparable results for Faster R-CNN and Multibox SSD on Pascal VOC (Section 4.2, Table 2), for DeepSpeech 2 speech recognition on English and Mandarin (Section 4.3, Table 3), for English-to-French translation (Section 4.4), for bigLSTM language modelling (Section 4.5) and for a DCGAN (Section 4.6).
- Reports that on the speech models mixed precision was 5 to 10% better than the FP32 baseline, and suggests that the half-precision storage format may act as a regularizer during training (Section 4.3).

## Limits

- The results are empirical: the paper proves no theorem, and the reasons it gives for the master copy and for loss scaling (the underflow thresholds of Section 3.1, the divergence of two models) are measurements of its own runs.
- The baseline experiments were conducted on Maxwell or Pascal GPUs and the mixed-precision ones on Volta V100 GPUs that accumulate FP16 products into FP32 (Section 4); the speed comparison with FP32 is on benchmarked operations, and full training speedups depend on library and framework optimizations, which the paper leaves to future work (Section 5).
- The suggestion that half-precision storage acts as a regularizer is speculation from one set of speech experiments ("This suggests that", Section 4.3).
