---
type: result
summary: In the source's training runs, casting the cross-entropy loss computation to float64 removes late slingshot spikes while early edge-of-stability oscillations in a narrow network persist.
rigor: empirical
provenance: published
source: "[[liu2026glitching]]"
locator: "Section 3, Figure 1(a); Section 4.2; Appendix A.2.2-A.2.3, Figure 5"
assumes: ["[[Cross-entropy loss]]", "[[No explicit regularization]]", "[[Adam]]"]
unreported: [data, target, architecture, initialization, regime]
contradicts: ["[[The adaptive denominator makes the last-layer norm growth stall at high curvature]]"]
about: ["[[Slingshot mechanism]]", "[[Edge of stability]]"]
review: draft
---

In the source's experiments with cross-entropy loss, no weight decay and Adam, casting the softmax or loss computation to float64 removes the slingshot loss spikes even when the model parameters remain in float32. In a narrow network with hidden dimension 20 trained in both float32 and float64, the late-stage loss spikes disappear in float64 while the early-stage oscillations, which occur while the largest Hessian eigenvalue is still finite and large, remain.

```quote
Even when model parameters are stored in float32,
casting the output logits to float64 solely during the loss computation is sufficient to eliminate the Slingshot effect.
[...]
Second, EOS is an intrinsic property of the optimization landscape that persists regardless of numerical precision.
In stark contrast, the Slingshot effect is a numerical artifact.
As demonstrated in our main results, simply increasing the precision to float64 eliminates Slingshot spikes entirely,
whereas true EOS oscillations would persist in double precision.
[...]
We verified this by training a narrow network (hidden dimension $d=20$). As illustrated in Figure 5,
the model trained in float32 exhibits loss spikes in both the early and late stages of training.
However, when trained in float64, the late-stage spikes (Slingshots) disappear,
while the early-stage oscillations—occurring while $\lambda_{max}$ is still finite and large—persist.
```

## Method

The source states that across its experiments it uses cross-entropy loss with zero weight decay and Adam, and it reports architectures including a two-layer decoder-only transformer, a six-layer multilayer perceptron, convolutional networks and a vision transformer on modular arithmetic and CIFAR-10, together with a language model (Section 4 and Appendix D). For the precision comparison it reports that casting only the output logits to float64 during the loss computation is enough to remove the slingshot (Section 3; Section 4.2), and that a narrow network with hidden dimension 20 trained in float64 loses its late-stage spikes while keeping its early-stage oscillations (Appendix A.2.3). The source does not name the dataset, architecture, initialization or training regime of that narrow-network comparison, and does not state its optimizer in Appendix A.2.3.

## Remarks

- The result is an empirical intervention on the source's runs, not a theorem that double precision removes every slingshot. The paper's separate theoretical account of the growth is [[Numerical Feature Inflation makes the global classifier and feature means grow exponentially under Softmax Collapse]].
- The source reads its precision intervention as separating genuine edge-of-stability dynamics from a late-stage numerical artifact.
- The global setup of the paper is cross-entropy loss, zero weight decay and Adam; the language-model experiments in Appendix D instead use AdamW, and the narrow-network comparison is reported without its optimizer. The parts the source does not report for the precision comparison are listed under `unreported`.
