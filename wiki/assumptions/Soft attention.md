---
type: assumption
summary: The attention of every head is a softmax over scores, and the prediction head is Lipschitz in the final activations.
axis: architecture
source: "[[hahn2020theoretical]]"
locator: "Sections 4–5"
review: draft
---

A **soft-attention transformer** is one in which the attention of every head is a softmax over scores: every position contributes to the output with a weight strictly between $0$ and $1$, and the weights sum to one. The prediction head that maps the final activations to next-symbol probabilities is assumed Lipschitz in those activations, with a finite Lipschitz constant; the paper gives a ReLU MLP with a softmax output as an example of such a prediction function (Section 6 of the source). The number of layers and heads and the magnitudes of the parameters are unrestricted.

```quote
Lemma 5 entails that, as inputs become longer, soft attention transformers cannot achieve good cross-entropies on prediction problems that are very sensitive to individual input symbols: A Lipschitz-continuous prediction function, such as a ReLU MLP with a softmax output, will not be able to make very different predictions for inputs that are encoded into similar activations $y_{n}^{(L)}$.
```

## Remarks

- Soft attention is the attention of the transformer as used in practice; the limitations proved for it in [[hahn2020theoretical]] are asymptotic, in contrast to the exact limitations of hard attention in [[A hard-attention transformer cannot model Parity or 2Dyck]].
- The Lipschitz condition is on the prediction head only; the attention layers and the rest of the network are unrestricted. The source's proof of Theorem 6 uses this condition to argue that a Lipschitz prediction head cannot separate inputs that the transformer encodes into similar activations.
- [[merrill2022saturated]] show that the size of the values a saturated transformer keeps is what bounds its power; softmax attention is not covered by their upper bound because it computes the exponential, which is not guaranteed size-preserving.
