---
type: conjecture
summary: Without explicit regularization, transformers trained with Adam on algorithmic tables generalize late almost only when the last-layer weight norm starts to cycle, and not when these cycles are absent.
status: open
provenance: published
source: "[[thilak2022slingshot]]"
locator: "Abstract; Sections 3.2, 3.3 and 4; Appendices B and C"
assumes: ["[[Adam]]", "[[Cross-entropy loss]]", "[[No explicit regularization]]"]
models: ["[[Modular arithmetic tasks]]"]
architectures: ["[[Transformers]]"]
explains: ["[[Grokking]]"]
about: ["[[Grokking]]", "[[Slingshot mechanism]]"]
review: draft
---

Train a small transformer on a table of a binary operation with [[Adam]] or [[AdamW]], the cross-entropy loss and no weight decay. Late generalization then happens almost only at the onset of slingshots, and does not happen without them. A slingshot is a cycle of the optimizer late in training: the norm of the last layer grows rapidly, the training loss spikes, and the norm reaches a plateau while the features change.

The authors state this as a regularity that they observe. As its reason they suggest that a slingshot stops the growth of the norm and sets off feature learning. They do not claim that slingshots suffice, or that they are the only route once weight decay or normalization controls the norms.

```quote
We empirically observe that without explicit regularization, Grokking as reported in [17] almost exclusively happens at the onset of Slingshots, and is absent without it. [...] While the Slingshot Mechanism exposes an interesting implicit bias of Adam that often promotes generalization, due to it’s arresting of the norm growth and ensuing feature learning, it also leads to some training instability and prolonged training time. [...] In all cases the effects rely on keeping the weight norms from growing uncontrollably, which may be the most important factor for improving generalization.
```

## Remarks

- The scope is that of the main experiments: binary operations modulo 97 and on the permutations of five elements, and a decoder-only transformer with two layers, width 128 and four attention heads. The appendix also reports late generalization with Adam for a four-layer fully connected network on synthetic data (Appendix A.1).
- Slingshots do not suffice: Figure 5 of the paper also marks settings that show slingshots and no grokking.
- What would speak against it: late generalization without slingshots in this setting at weight decay zero, with the norm of the last layer recorded. A run in which removing the slingshots also ends learning for another reason decides nothing.
- One limit is in the paper itself. When the features and the weights of the last layer are normalized, the validation accuracy on the division table still improves late in training at one temperature, with no training instability. The authors call this grokking (Appendix C.2, Figure 42). They describe the normalization as a way "to explicitly control norm growth" (Section 3.3). From their runs with weight decay they conclude that slingshots "may not be the only way to achieve good generalization" (Appendix C.1).
- Late generalization with weight decay, with the squared loss or with gradient descent is outside the claim. [[gromov2023grokking]] reports it for a two-layer network trained by gradient descent on the squared loss.
- The cause of the slingshots is a separate question. The authors' own hypothesis on it is [[The adaptive denominator makes the last-layer norm growth stall at high curvature]].
- [[Scaling of the logits after overfitting delays generalization under the cross-entropy loss]] also makes the growth of the norm an obstacle to generalization. The two differ on one point: whether a run without regularization still needs a slingshot once numerical collapse is prevented. The runs of [[prieto2025grokking]] that prevent the collapse do not decide it, because the paper does not say whether they show slingshots.
