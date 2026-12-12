---
type: result
summary: A network whose activation gradients fall below the smallest half-precision value diverges in half-precision training, and a constant factor on the loss restores the single-precision accuracy.
rigor: empirical
provenance: published
source: "[[micikevicius2018mixed]]"
locator: "Section 3.2, Section 4.2, Table 2, Section 4.5"
assumes: ["[[Stochastic gradient descent (definition)]]", "[[Nesterov accelerated gradient update]]"]
unreported: [data, target, architecture, initialization, objective]
architectures: ["[[Convolutional networks]]", "[[Recurrent networks]]"]
review: draft
---

Train a network whose activation gradients have many values below the smallest representable half-precision value, in [[Mixed precision training|mixed precision]]: weights, activations and gradients stored in IEEE half precision, dot products accumulated in single precision, and an FP32 master copy of the weights ([[micikevicius2018mixed]], Section 3.2). Then two facts hold in the source's runs:

- Without **loss scaling**, the training of the Multibox SSD detector diverges: the small gradient values are lost to zeros, poor weights are learned, and training fails (Section 4.2, Table 2).
- With loss scaling, the loss is multiplied by a constant factor before the backward pass, so every gradient is scaled by the same amount, the values in the range $[2^{-27}, 2^{-24})$ that had fallen below the representable range become representable again (the source reads the values below $2^{-27}$ as irrelevant to this model), and the mean average precision matches the FP32 baseline: 77.1 against 76.9 with a factor of 8 (Table 2). The bigLSTM language model needs the same treatment at a larger factor: without it the FP16 perplexity curve diverges after 300K iterations, and a factor of 128 recovers the FP32 perplexity (Section 4.5).

The mechanism the source gives is the exponent range: FP16 centers its normalized values on exponents in $[-14, 15]$, while gradient values in practice are dominated by small magnitudes, so much of the representable range is unused while many values fall below it and become zeros (Section 3.2, Figure 3). Scaling the loss is the efficient way to shift the gradients back into the range, because the chain rule scales every gradient by the same amount; the weight gradients are unscaled before the weight update, so the magnitude of the update is as in FP32 training (Section 3.2).

```quote
This particular network diverges when gradients are not scaled, but scaling them by a factor of 8 (increasing the exponents by 3) is sufficient to match the accuracy achieved with FP32 training. [...] As can be seen in table 2, SSD detector failed to train in FP16 without loss-scaling. By losing small gradient values to zeros, as described in Section 3.2, poor weights are learned and training diverges. As described in Section 3.2, loss-scaling factor of 8 recovers the relevant gradient values and mixed-precision training matches FP32 mAP.
```

## Method

The source trains the Multibox SSD detector in FP16 without loss scaling and with loss-scaling factors, and compares the mean average precision on the Pascal VOC 2007 test set with the FP32 baseline (Section 4.2, Table 2). It trains the bigLSTM language model in FP16 with and without loss scaling for 50 epochs on the [[One Billion Word Benchmark|1 billion word benchmark]] and compares the perplexity curves with the FP32 run (Section 4.5, Figure 5). The loss-scaling factor is chosen empirically from a range, and the source says overflows are detected by inspecting the weight gradients, with the weight update skipped when an overflow is found (Section 3.2).

## Remarks

- The statement is about the two networks the source ran: it says that for these two networks the factor it chose is sufficient, not that a factor exists for every network. The same paper reports that many networks did not require a scaling factor at all (Section 3.2).
- The factor must not be so large that a gradient overflows: an overflow produces infinities and NaNs in the weight gradients, which irreversibly damage the weights after an update (Section 3.2). The source's own factor is found by inspection, not by a rule.
- The result is one run of each experiment; the source does not report the variance across runs, though it notes elsewhere that the FP32 training sessions themselves vary noticeably (Section 4.4).
- The mechanism is the source's account of its own measurements: the histogram of the activation gradients of the SSD network (Figure 3) shows that 67% of the values are zero in FP16, and the divergence without scaling and the match with it are the measurements that follow.
- The networks the two experiments use are a convolutional detector (Multibox SSD, with a VGG-16 backbone) and a recurrent language model (bigLSTM, two layers of 8192 LSTM cells), and the source reports the same behaviour on the English-to-French translation model at a smaller scale: mixed precision with loss scaling matched FP32, and without it the results were slightly degraded (Section 4.4).