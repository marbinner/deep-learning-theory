---
type: conjecture
summary: Above a critical weight norm the training loss is low and the test loss is high, so a network generalizes only once its norm has come down to about the critical value.
status: open
provenance: published
source: "[[liu2022omnigrok]]"
locator: "Abstract; Section 2, Grokking dynamics; Section 6"
explains: ["[[Grokking]]"]
about: ["[[Grokking]]"]
review: draft
---

Grokking is caused by a mismatch between the training and the test loss as functions of the weight norm. Near a critical norm both are low. Above it only the training loss is.

- (a) A network above the critical norm fits the training set fast and generalizes only when explicit or implicit regularization has brought its norm down to about the critical one. The delay is the time this takes. A network that starts below it generalizes fast, whatever the regularization.
- (b) Under [[AdamW]] with weight decay, the norm must reach a threshold that depends on the architecture.
- (c) Under weight decay, the norm at memorisation must exceed the norm after generalization.

On algorithmic tasks the critical norm falls as the representation improves, so a standard initialization is effectively too large. The mismatch shrinks or vanishes when the training set is large.

```quote
We identify the "LU mechanism" as the cause of grokking. If the weight norm is initialized to be large (e.g., the black square in the $w>w_{c}$ region), the model first quickly moves to a nearby overfitting solution by minimizing the training loss. Without any regularization, the model will stay where it is, because the gradient of the training loss is almost zero along the valley of overfitting solutions, so generalization does not happen. Fortunately, there are usually explicit and/or implicit regularizations that can drive the weight vector towards the Goldilocks zone $w\approx w_{c}$. [...] The above analysis only applies to large initializations $w>w_{c}$. Small initializations $w<w_{c}$ can always generalize fast
```

## Remarks

- Clause (a) and the last two sentences are from [[liu2022omnigrok]] (Sections 2, 4 and 5). Clause (b) is from [[khanh2026firstpassage]], which asks in addition that the weights have turned by a threshold angle, so the norm threshold is necessary there and not sufficient. Clause (c) is Theorem 3.8 of [[khanh2026norm]], for regularized first-order training. The quote covers clause (a) only, and its last sentence goes on "regardless of regularization".
- Strength. The source calls the mismatch "the cause" of grokking. It hedges in Section 6: the U shape of the test loss is empirically common and not proved to be universal, and the account does not necessarily negate slingshots or a random walk over the parameters.
- Speaking against clause (a): delayed generalization during which the norm does not fall, or a start at a small norm that does not shorten the delay. Speaking against clause (b): a network that generalizes while its norm is held above the threshold. Speaking against clause (c): under weight decay, a norm that is no larger at memorisation than after generalization. The three clauses can fail separately.
- The critical norm of clause (a) and the threshold of clause (b) are not computed from the network beforehand. The source reads the first off curves of the loss against the norm, and [[khanh2026firstpassage]] calibrates the second on the runs of one setting.
- The regularization in clause (a) may be implicit. The source reports delayed generalization without weight decay on the molecules of QM9 and infers an implicit regularization from it (Section 4). It does not report the norm along that run.
- [[With weight decay the grokking delay is the time of a slow drift to smaller norm along solutions that already fit|The weak form of this account]] keeps the slow fall of the norm as one route to grokking when weight decay is present, and drops the claim that the norm has to fall. Evidence that refutes this note can leave that one standing.
- [[Grokking arises when a network first fits in the lazy regime and leaves it late|The lazy account]] also predicts that a larger initialization lengthens the delay and that weight decay shortens it. The two part where the norm grows during grokking, or where the laziness changes at a fixed initial norm.
- [[Scaling of the logits after overfitting delays generalization under the cross-entropy loss|The logit account]] gives the norm an indirect part under the cross-entropy loss: it matters through the size of the logits.
