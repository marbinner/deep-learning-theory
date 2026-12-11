---
type: concept
summary: "Training a network in reduced numerical precision — storing weights, activations and gradients in fewer bits, with a single-precision master copy of the weights — and what that costs and saves."
home: "[[Optimization]]"
prerequisites: []
frameworks: []
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> Training a network in IEEE half precision (FP16) reaches the accuracy of single-precision training on the runs recorded here, provided the small gradients are scaled before the backward pass and the optimizer step accumulates into an FP32 master copy of the weights; quantized communication in parallel training recovers full-precision accuracy at 4 or 8 bits per gradient coordinate.

**Low-precision training** is training in which the numbers of the forward pass, the backward pass and the optimizer step are stored in fewer bits than the usual single-precision float, so that each step costs less memory and less communication. The format that the source of this page, [[micikevicius2018mixed]], records is IEEE half precision (FP16): 1 sign bit, 5 exponent bits and 10 mantissa bits, so a normalized value lies between $2^{-14}$ and $2^{15}$ and has about 3 decimal digits. The two facts that decide whether such a run works are ranges: a value smaller than the smallest representable number becomes zero, and a value too large becomes an infinity. The recipe the source gives is **mixed precision**: run the forward and backward passes in FP16 with dot products accumulated in single precision, scale the loss by a constant so that the small gradients stay in the representable range, and keep a single-precision master copy of the weights that the optimizer updates, reading the half-precision weights from it. The page records what the source measures for each part of that recipe, and the theorem of [[alistarh2017qsgd]] for the related question of sending quantized gradients between workers.

## Intuition

FP16 has a narrower range than FP32: much of its representable range is left unused while many gradient values fall below the smallest representable value and become zeros (Sections 1, 3.2). The source measures this on real runs: the weight-gradient histogram of the Mandarin speech model (Figure 2(b)) and the activation-gradient histogram of the SSD detector (Figure 3).

The first is underflow. A gradient smaller than $2^{-24}$ in magnitude becomes zero when stored in FP16. On the Mandarin speech model of [[micikevicius2018mixed]] about 5% of the weight gradients have exponents smaller than $-24$ (Section 3.1), so without an FP32 master copy the update of those coordinates is lost and the run loses 80% of the relative accuracy against the single-precision baseline. The second is the addition in the optimizer step: when the magnitude of a normalized weight is larger than 2048 times that of the update, the addition right-shifts the update to align the binary point by 12 or more positions and the update becomes a zero that cannot be recovered (Section 3.1).

The second failure mode is in the backward pass: many activation-gradient values fall below the smallest representable half-precision value and become zeros (Section 3.2, Figure 3). On the SSD detector of [[micikevicius2018mixed]], 67% of the activation gradients are zero in FP16, the weights learned are poor, and training diverges. Scaling the loss by a constant factor before the backward pass scales every gradient by the same amount, and brings the values that fell below the range back into it; the weight update is unscaled before the step, so the magnitude of the update is as in single precision. The factor is found empirically: the source uses 8 on the SSD detector, 128 on the bigLSTM language model, and a range from 8 to $2^{15}$ across its runs (Section 3.2).

## The smallest model that shows it

The smallest setting that shows the need for the master copy is the histogram of the weight gradients of one model (Figure 2(b) of [[micikevicius2018mixed]]): sample the weight gradients of the Mandarin speech model every 4,000 iterations and count the exponents, and about 5% of them fall below $-24$. One model, one histogram, and the 80% accuracy loss of the run that updates half-precision weights follows from it (Section 3.1).

The smallest setting that shows the need for loss scaling is the histogram of the activation gradients of the SSD detector (Figure 3 of [[micikevicius2018mixed]]): in FP16, 67% of the values are zero, the run without scaling diverges, and a factor of 8 recovers the single-precision mean average precision (Section 3.2, Table 2). Both models are the source's own: a 215-million-parameter speech model and a VGG-16-based detector.

## Formal statement

The quantized-gradient side is a theorem. Stochastic quantization of a gradient into $s$ levels is unbiased, and its noise is bounded by a fraction of the squared gradient norm:

![[Quantized gradients add noise bounded by a fraction of the gradient norm and keep the SGD convergence rate on smooth objectives]]

The half-precision side is measured. The two measurements of [[micikevicius2018mixed]] that the recipe rests on:

![[FP32 master weights recover the accuracy that updating half-precision weights loses]]

![[Half-precision training matches single precision when a small gradient is scaled up before the step]]

The accuracy that the quantized communication of [[alistarh2017qsgd]] reaches on image and speech networks:

![[Four-bit or eight-bit quantized gradients match full-precision accuracy on image and speech networks]]

## Evidence and limits

The evidence is two papers and the runs they report. [[micikevicius2018mixed]] trains convolutional and recurrent networks — the ILSVRC classification models of Table 1, the Multibox SSD detector, the bigLSTM language model and two DeepSpeech-2 speech models — in FP16 with FP32 dot products and FP32 master weights, and matches the single-precision accuracies: ResNet-50 top-1 76.04 against 75.92, the SSD detector 77.1 against 76.9 mAP with a loss-scaling factor of 8 (Section 4.2, Table 2), bigLSTM perplexity matching after 300K iterations with a factor of 128 (Section 4.5), and the Mandarin speech model 15.01 against 15.82 character error rate (Section 4.3, Table 3). The paper measures no end-to-end training speedup: it reports that half-precision math throughput in recent GPUs is 2 to 8 times higher than for single-precision, and leaves full-network speedups to library and framework optimizations (Section 1, Section 5). The same paper reports where the two parts of the recipe matter: the run without the master copy loses 80% of the relative accuracy on the Mandarin model (Section 3.1, Figure 2), and the SSD detector diverges without loss scaling (Section 4.2, Table 2); it says the need for the master copy is not universal (Section 3.1).

[[alistarh2017qsgd]] proves the variance bound of the quantized gradient and reports the accuracies above, on AlexNet, VGG, ResNets, BN-Inception, an LSTM on AN4 and MNIST, with 4 or 8 bits per coordinate and bucketed scaling (Section 5, Table 1); the more aggressive settings lose accuracy — 4-bit with bucket 8192 loses 0.68% top-1 on AlexNet, and QSGD with 2-bit and bucket 64 has a top-1 gap of 1.73% on a run the source names no network for (Section 5).

The limits are the ones the sources state themselves. [[micikevicius2018mixed]] trains one family of formats — FP16 — on the networks it ran, and the recipe's parts are read off its runs: the source says the need for the master copy is not universal and that many networks did not require a scaling factor at all (Sections 3.1, 3.2). It does not report the variance across runs. The theorem of [[alistarh2017qsgd]] is about the abstract quantization on smooth convex or smooth non-convex objectives; its experiments use deep networks with non-convex objectives, and the paper says its implementations depart from the algorithm it analyzes, using buckets of fixed size and scaling by the maximum value rather than the norm (Section 4). The accuracy of the quantized runs is measured on one cluster, with hyperparameters optimized for the full-precision variant (Section 5). Neither source states a law of what precision a given network needs; the page records what was measured and what was proved for the algorithms measured.

## Relation to other ideas

The iteration this page runs in low precision is [[Stochastic gradient descent]]. [[alistarh2017qsgd]] views quantization as an independent source of variance for SGD (Section 1), and its Theorem 3.4 states the smooth convex rate with the quantization variance bound in place of the second-moment bound. The master copy is updated in the optimizer step of the runs the source describes (Section 3.1). The quantization of weights and activations at inference time is the subject of [[Quantization of neural networks]]; the precision of the weights is a scale question when the model is large, and the wiki records it for the models of [[Scaling laws for precision]]. Loss scaling is the fix the source gives for gradients that fall below the smallest representable half-precision value (Section 3.2).

> [!open] What the page does not settle
> The page records two sources: one measurement paper on half precision and one theorem-and-measurement paper on quantized communication. It does not state a law for the precision a given network needs, and no figure plots the range of a format against the gradients of a run, so the page shows none. The precision of the optimizer state beyond the master copy, the bfloat16 format and the FP8 formats are not covered by the sources recorded here.