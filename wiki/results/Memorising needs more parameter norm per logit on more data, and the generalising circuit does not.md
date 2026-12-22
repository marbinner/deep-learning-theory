---
type: result
summary: In one-layer transformers on modular addition, memorising networks need more parameter norm for a given logit as the training set grows, and generalising networks need the same norm at every size tested.
rigor: empirical
provenance: published
source: "[[varma2023explaining]]"
locator: "Section 5.1 and Figure 3"
assumes: ["[[Modular addition task]]", "[[Trained with AdamW and an explicit weight decay]]", "[[Full-batch training]]", "[[Cross-entropy loss]]"]
models: ["[[Modular arithmetic tasks]]"]
architectures: ["[[Transformers]]"]
unreported: [initialization, regime]
about: ["[[Grokking]]"]
supports: ["[[Grokking occurs when a slowly learned generalising circuit is more norm-efficient than the memorising one]]"]
review: draft
---

One-layer transformers are trained to convergence on the inputs of a [[Modular addition task]] modulo 113, with runs that differ in seed, weight decay and number of training examples. Two kinds of network are compared.

- **Memorising networks** are trained on completely random labels. To produce a given logit on the correct class they need a larger parameter norm when there are more training examples.
- **Generalising networks** are trained on large training sets, and more than 95% of the norm of their logits comes from trigonometric functions of the inputs. For a given logit they need the same parameter norm whatever the number of examples.

The scatter between random seeds is large in both cases.

```quote
Figures 3(a) and 3(b) confirm our theoretical prediction for memorisation efficiency. Specifically, to produce a fixed logit value, a higher parameter norm is required when dataset size is increased, implying decreased efficiency. [...] Figures 3(c) and 3(d) confirm our theoretical prediction for generalisation efficiency. To produce a fixed logit value, the same parameter norm is required irrespective of the dataset size. [...] Note that the figures show significant variance across random seeds.
```

## Method

The networks are one-layer decoder-only transformers with learned positional embeddings, residual width 128, four heads of size 32 and 512 neurons, trained in full batch with [[AdamW]] at learning rate 0.001 on the cross-entropy of the answer token (Appendix A). Weight decay is 1.0 by default and is varied here to obtain different parameter norms. Every run gives one triple: the logit of the correct class, the parameter norm, and the number of training examples. The authors sort the logits into six buckets, spaced geometrically, and plot parameter norm against the number of examples within each bucket. For the memorising networks they assume that the whole parameter norm at convergence is spent on memorising.

## Remarks

- The condition on the target holds for the generalising networks only. The memorising ones see the same inputs with random labels.
- The result compares each kind of network with itself at other dataset sizes. It does not show which kind needs less norm at one and the same size. The authors note that the norms of the memorising networks spread much more widely, and that at the extremes such a network can be the more efficient one (caption of Figure 3).
- The flat curve is measured only within the large training sets on which the network generalises.
- No delay is measured here. The result supports one premise of the explanation, how efficiency changes with the number of examples, and not the late transition itself.
