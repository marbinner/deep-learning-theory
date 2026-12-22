---
type: result
summary: On MNIST and on a one-layer transformer on modular addition, changing the output scale $\alpha$ can make grokking vanish continuously.
rigor: empirical
provenance: published
source: "[[kumar2023grokking]]"
locator: "Section 6"
assumes: ["[[MNIST]]", "[[Modular addition task]]", "[[Cross-entropy loss]]", "[[AdamW]]"]
unreported: ["initialization", "regime"]
supports: ["[[Grokking arises when a network first fits in the lazy regime and leaves it late]]"]
about: ["[[Grokking]]"]
architectures: ["[[Multilayer perceptron]]", "[[Transformers]]"]
review: draft
---

On [[MNIST]], changing the output scale $\alpha$ of a [[Multilayer perceptron|multilayer perceptron]] makes grokking vanish continuously without changing the parameter weight norm at initialization. The paper does not report the optimizer or loss used for this experiment. On a [[Transformers|one-layer transformer]] trained on the [[Modular addition task]] with [[Cross-entropy loss|cross-entropy loss]] and [[AdamW]] with weight decay, changing $\alpha$ can make grokking vanish continuously.

```quote
MNIST. Liu et al. (2022a) induce grokking on MNIST by increasing parameter weight norm at initialization. In Figure 6(a) below, we make this grokking vanish continuously by tuning $\alpha$ without changing parameter weight norm, supporting the idea that weight norm at initialization is one of several parameters that control laziness. [...] One-layer Transformers. In 6(b), we replicate the classic setting in which grokking was observed by Nanda et al. (2023), where a one-layer Transformer was trained on a modular addition task with cross-entropy loss and AdamW. We find that even in a vastly different network architecture – one with attention this time – an adaptive optimizer and different loss function, our hypothesis that laziness controls grokking holds out of the box. Note how changing alpha can continuously make grokking vanish, or more drastic. [...] Finally, (c) shows early-time linearization dynamics in the early stages of grokking with a one-layer Transformer from Nanda et al. [2023], which was trained using AdamW as well. Note how due to weight decay, the network loss actually quickly deviates from its linearization, despite the presence of grokking.
```

> [!notation]
> - $\alpha$ — the output scale of the network, which sets how lazy training is.

## Method

For MNIST, the paper builds on the grokking induced by increasing the parameter weight norm at initialization in Liu et al. (2022a) and reports that tuning $\alpha$ makes it vanish continuously while the initial weight norm is held fixed; the scaling of $\alpha$ follows the quadratic scaling given with Figure 7 (Appendix Section 8.2). For the transformer, it replicates the one-layer transformer of Nanda et al. (2023) on modular addition, trained with cross-entropy loss and AdamW with weight decay, and sweeps $\alpha$; Figure 6 reports that grokking vanishes at $\alpha=0.0001$ on MNIST and at $\alpha=0.15$ on the transformer. The paper does not report the optimizer or loss of the MNIST experiment.

## Remarks

- The MNIST and transformer experiments use different losses, optimizers and architectures from the toy two-layer perceptron, and the transformer used weight decay, so this finding is kept apart from [[Grokking as delayed feature learning from a lazy start]].
- On MNIST the initial weight norm is fixed while the output scale changes, so the norm alone does not decide whether the network groks. This does not refute [[Grokking comes from a weight norm that starts too high and has to fall to a critical value]]: the output scale changes the function that the network has at each norm, and may move the critical norm.
- In the transformer the loss "quickly deviates from its linearization, despite the presence of grokking" (Appendix 14), which the authors put down to weight decay. The transformer therefore shows that the output scale matters, and not that the delay is a lazy phase.
