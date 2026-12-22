---
type: result
summary: With the squared loss, holding the weight norm of an MLP high lengthens the grokking time by 1.7 to 1.9 times instead of 3.4, while the scale of the logits hardly moves.
rigor: empirical
provenance: published
source: "[[khanh2026logit]]"
locator: "Section 4.3, with Sections 4.4 and 7; Table 2; Appendix A"
assumes: ["[[Modular addition task]]", "[[AdamW]]", "[[Weight decay (definition)]]", "[[Full-batch training]]", "[[Squared loss]]", "[[LeCun initialization]]"]
models: ["[[Modular arithmetic tasks]]"]
architectures: ["[[Multilayer perceptron]]"]
shows: ["[[Grokking]]"]
contradicts: ["[[Grokking comes from a weight norm that starts too high and has to fall to a critical value]]"]
about: ["[[Grokking]]"]
review: draft
---

A two-layer MLP learns the [[Modular addition task|modular addition task]] modulo 59 or 97 with full-batch [[AdamW]] and the [[Squared loss|squared loss]], while its weight norm is held at a multiple of the critical norm, the norm at which free runs generalize. Raising the held norm from $1$ to $1.15$ times the critical norm multiplies the grokking time by $1.9$ at modulus 59 and by $1.7$ at modulus 97, against $3.4$ under the [[Cross-entropy loss|cross-entropy loss]]. Dividing the output by a temperature between $1$ and $1.7$ moves the scale of the logits by a factor of only about $1.1$, against $1.6$ under cross-entropy, because the regression target fixes it. The source concludes that under the squared loss the norm acts on the grokking time by a route that does not pass through the scale of the logits.

```quote
There the effective logit scale at grokking sits near one and barely moves with $\tau$, because the regression target fixes the output scale, so the temperature cannot act on a logit-scale channel: across $\tau\in[1.0,1.7]$ the effective logit scale moves about $1.1\times$, against $1.6\times$ under cross-entropy. The norm-up effect under MSE is real but about half the size ($1.7$–$1.9\times$ versus $3.4\times$) and is carried by a route that does not pass through the logit scale.
```

## Method

A two-layer MLP over a shared token embedding of dimension 128, with 256 hidden units and [[GELU]], is trained in full batch with learning rate $10^{-3}$ and weight decay 1 on 40% of all pairs, with 12 seeds for each cell. The weight matrices start from a Gaussian with variance one over the fan-in. The grokking time is the first step with test accuracy at least $0.90$ and the memorisation time the first with training accuracy at least $0.99$; all times are medians over the seeds. The critical norm is the median norm at the grokking step of free runs. From a fixed step on, all weight matrices are rescaled after each step by one factor so that their norm is the chosen multiple of the critical norm. The temperature is not trained and not counted in the norm. Here the norm is held from step 50 on. The temperature divides the output before the squared error is taken. The median grokking times are 1,175 and 2,225 steps at modulus 59, and 850 and 1,412 steps at modulus 97, for norms of $1$ and $1.15$ times the critical norm.

## Remarks

- The source identifies the route under the squared loss only negatively, as not the scale of the logits, and does not say what it is (Section 7).
- At the higher norm the temperature still shortens the grokking time, from 2,225 to 1,550 steps at modulus 59 and from 1,412 to 1,088 at modulus 97. The source does not interpret this: the temperature also changes the scale of the target, and at modulus 97 about two thirds of the change falls on the memorisation time (Sections 4.3 and 4.4).
- The comparison of the two losses also differs in when the hold begins. Under the squared loss it begins at step 50, before memorisation, and under cross-entropy at step 500, while memorisation there takes about 200 steps. This is this wiki's reading of Appendix A and of the tables; the source says that the hold begins before memorisation in every cell.
- The factors are for grokking times counted from the start. Counted from memorisation, the delay at modulus 59 grows from 925 to 1,875 steps and at modulus 97 from 250 to 438.
- [[Scaling of the logits after overfitting delays generalization under the cross-entropy loss|The logit account]] is stated for the cross-entropy loss and is not contradicted. The result shows that the weight norm can also lengthen the delay by another way.
- The networks generalize while their norm is held at $1.15$ times the critical norm. This speaks against [[Grokking comes from a weight norm that starts too high and has to fall to a critical value|the account by a critical norm]], in which the norm has to come down first; the higher norm only delays generalization. [[With weight decay the grokking delay is the time of a slow drift to smaller norm along solutions that already fit|The drift account]] leaves room for such an effect and does not predict its size.
- The source has two moduli and one raised norm for this loss, and the times are thresholds on accuracy.
