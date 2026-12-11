---
type: result
summary: On a Mandarin speech model, updating half-precision weights in the optimizer step loses 80% of the relative accuracy against the single-precision baseline; an FP32 master copy recovers it.
rigor: empirical
provenance: published
source: "[[micikevicius2018mixed]]"
locator: "Section 3.1, Figure 2"
assumes: ["[[Stochastic gradient descent (definition)]]"]
unreported: [data, target, initialization, objective, regime]
architectures: ["[[Convolutional networks]]", "[[Recurrent networks]]"]
review: draft
---

Train a network in [[Mixed precision training|mixed precision]] and apply the optimizer update to a half-precision copy of the weights, or to a single-precision master copy: the forward and backward passes use the half-precision copy, but the accumulation of the update happens in the precision named. On the Mandarin speech model of [[micikevicius2018mixed]] (about 215 million parameters, Section 4.3), trained on approximately 800 hours of speech for 20 epochs with Nesterov stochastic gradient descent, updating the half-precision weights directly loses 80% of the relative accuracy against the FP32 baseline, and updating an FP32 master copy after the half-precision forward and backward passes matches the baseline (Section 3.1, Figure 2).

The source gives two mechanisms for the loss. One is the underflow of the update: any value whose magnitude is smaller than $2^{-24}$ becomes zero in FP16, and about 5% of the weight gradients of this model have exponents smaller than $-24$, so with the learning rate multiplied in the update becomes zero in the optimizer (Section 3.1, Figure 2(b)). The other is the addition: the addition right-shifts the update to align the binary point with the weight. This can happen when the magnitude of a normalized weight is at least 2048 times larger than the update: with 10 bits of mantissa the implicit bit is shifted by 11 or more positions, and in some cases rounding can recover the value. When the ratio is larger than 2048 the implicit bit is shifted by 12 or more positions, and the update becomes a zero that cannot be recovered; an even larger ratio has the same effect on de-normalized numbers (Section 3.1). Both are counteracted by computing the update in FP32.

```quote
To illustrate the need for an FP32 master copy of weights, we use the Mandarin speech model (described in more detail in Section 4.3) trained on a dataset comprising of approximately 800 hours of speech data for 20 epochs. As shown in 2(a), we match FP32 training results when updating an FP32 master copy of weights after FP16 forward and backward passes, while updating FP16 weights results in 80% relative accuracy loss.
```

> [!notation]
> - $\varepsilon_{\min}$ — the smallest positive normalized value of the IEEE half-precision format, $2^{-24}$: an update smaller in magnitude than this becomes zero when stored in half precision.

## Method

The source trains the Mandarin speech model of Section 4.3 in three ways: the FP32 baseline, pseudo FP16 with FP32 master copy, and pseudo FP16 without FP32 master copy, and compares the training and validation curves (Figure 2(a)). It also samples the weight gradients every 4,000 iterations and histograms their exponents (Figure 2(b)), which is where the 5% of gradients with exponents below $-24$ is read off.

## Remarks

- The 80% is the source's own reading of its curves: it compares the loss curves of the three runs and reports the relative accuracy loss of the run without the master copy (Section 3.1, Figure 2). It is one run of one model.
- The two mechanisms are the source's account of its own measurement; it states that the need for the master copy "is not universal" and that other networks did not require it (Section 3.1). The ILSVRC convolutional networks of Section 4.1 match FP32 with the master copy, and the paper does not report a run without it for them.
- The master copy costs one extra copy of the weights, which raises the memory used by the weights by 50%, but the source argues the effect on the total memory is small because activations dominate it and are stored in half precision anyway (Section 3.1).
- The same model appears in Table 3 of the source, where the mixed-precision run has a character error rate of 15.01 against 15.82 for the FP32 baseline (Section 4.3).