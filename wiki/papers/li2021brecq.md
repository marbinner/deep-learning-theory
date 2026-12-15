---
type: paper
title: "BRECQ: Pushing the Limit of Post-Training Quantization by Block Reconstruction"
authors: [Yuhang Li, Ruihao Gong, Xu Tan, Yang Yang, Peng Hu, Qi Zhang, Fengwei Yu, Wei Wang, Shi Gu]
year: 2021
venue: "International Conference on Learning Representations (ICLR) 2021"
arxiv: "2102.05426"
summary: "A post-training quantization method that reconstructs the output of one block at a time against the floating-point network under a Gauss-Newton metric, and whose ablation ranks the four reconstruction granularities."
review: draft
---

## What it shows

- Approximates the Hessian of the loss by the Gauss-Newton matrix of the network output and shows that minimizing the second-order error in the weights is the same as minimizing the error of the network output under the Hessian of that output (Theorem 3.1, Eq. (7)).
- Approximates the Hessian of the output by the diagonal of the Fisher information matrix, whose entries are the squared gradients of the output, so that the reconstruction objective needs no explicit second-order quantity (Section 3.3, Eq. (10)).
- Compares four reconstruction granularities — layer, block, stage and network — with 2-bit weights on ResNet-18 and MobileNetV2, and reports that the block-wise reconstruction is the best of the four on MobileNetV2 (59.67 against 52.13 layer-wise, 54.23 stage-wise and 40.76 network-wise top-1); on ResNet-18 it says the difference is not significant, its four numbers being 65.19, 66.39, 66.01 and 54.15 (Section 4.1, Table 1).
- States that the layer-wise objective of the earlier methods measures the sensitivity of each layer on its own and sums them, and argues that the loss of a set of layers also has an off-diagonal part that measures the cross-layer sensitivity, which it reduces to the block level because the Hessian is approximately block diagonal (Section 3.4).
- Searches mixed bit-widths by a genetic algorithm over the 2-bit and 8-bit assignments of the blocks under a latency or size budget, and reports that mixed precision beats uniform precision at the same cost, by up to 10 per cent of accuracy at the latency of the 2-bit model (Section 4.5, Figure 2).
- Reports that keeping the first and the last layer at 8 bits is not necessary: on ResNet-18, quantizing every layer to 4 bits is more accurate and faster than quantizing the rest to 2 bits with the two ends at 8 bits (Appendix B.1, Table 6).

## Limits

- The reconstruction is of the output of one block at a time on a calibration set, and the source says that the whole-network reconstruction overfits the calibration set and does better than nothing only at intermediate granularity; its choice of the block is read off its own experiments and it says its analysis does not give the optimal granularity.
- The claim that the off-diagonal part of the loss is what the layer-wise methods miss is argued and measured on two architectures for one ablation, and the source's mixed-precision search keeps only the 2-bit and 8-bit assignments.
- The accuracy results are of post-training quantization with a calibration set on the models of its tables, chiefly ImageNet classifiers and COCO detectors; the paper proves no bound on the loss that quantization adds.