---
type: paper
title: "HAWQ: Hessian AWare Quantization of Neural Networks With Mixed-Precision"
authors: [Zhen Dong, Zhewei Yao, Amir Gholami, Michael W. Mahoney, Kurt Keutzer]
year: 2019
venue: "Proceedings of the IEEE/CVF International Conference on Computer Vision (ICCV), 2019, pp. 293-302"
arxiv: "1905.03696"
summary: "A method that ranks the blocks of a network by the top eigenvalue of their block Hessian over the number of parameters in the block, quantizes them to that relative precision, and fine-tunes them in another order set by the same eigenvalue."
review: draft
---

## What it shows

- Approximates the Hessian of the training loss by a block-diagonal matrix scaled by the top eigenvalue of each block, and computes that eigenvalue matrix-free by power iteration (Sections III-A and III-B, Algorithms 1 and 2).
- Sorts the blocks by the ratio of that eigenvalue to the number of parameters in the block and assigns the quantization precision by that order, and states that the ratio gives a relative ordering of the blocks and not the bit-width of each (Section III-B, Eq. (5)).
- Orders the block-wise fine-tuning by the top eigenvalue of the block times the squared norm of its quantization perturbation, so that the blocks that move most under quantization are fine-tuned first (Section III-B, Eq. (6)).
- Reports that on Inception-V3 with ImageNet, the Hessian-aware ordering of the precisions reaches 74.26% top-1 after the 50 epochs of re-training that follow the quantization, where the reverse ordering reaches 66.72%, at compression ratios of 12.0x and 7.2x respectively (Section V-A, Figure 4; the caption of Figure 4 gives 74.36% for the same run).
- Reports that quantizing Inception-V3 with 2-bit weights and 4-bit activations by this method reaches 75.52% top-1, 1.93 points below the 77.45% of the floating-point model, where quantizing it directly, without second-order information, reaches 69.76%, 7.69 points below the same baseline (Table II of Section IV and Section VI; the conclusion states the Hessian-aware drop as $1.93\%$ and Section IV says of the same run "a generalization gap of $2\%$").
- Reports that the top eigenvalue of the block Hessians of a pre-trained ResNet20 on CIFAR-10 and of Inception-V3 on ImageNet differs by orders of magnitude from block to block, and that perturbing a block along its top eigenvector moves the loss further the larger that eigenvalue is, on either side of the trained parameters (Section III-A, Figures 1 to 3; the three-dimensional landscapes are Figures 6 and 7).

## Limits

- The metric is stated as an ordering and not as a bit-width: the source says in its Limitations and Future Work that it can only determine the relative ordering for quantization precision and not the absolute value of the bits, and the bit-widths it uses are the ones its Appendix VII-C lists. The metric weights the spectrum of a block by its memory footprint "as a compromise", because a block with very many parameters would otherwise take the higher bits and enlarge the quantized network; the source does not say that the bit-widths of its tables were chosen under a memory budget.
- The eigenvalues are those of the block-diagonal approximation $H_i \approx \lambda_i I$ to the Hessian that Section III-B makes, and the source does not measure how far that approximation is from the Hessian of the whole network.
- Computing the top eigenvalue of each block costs about 20 gradient back-propagations per block, as the source's Limitations and Future Work states.
- Every measurement is on image classification and one dataset per model, on a network that was trained in single precision before it was quantized, and the numbers of the ablation are from the source's own runs at 50 epochs.