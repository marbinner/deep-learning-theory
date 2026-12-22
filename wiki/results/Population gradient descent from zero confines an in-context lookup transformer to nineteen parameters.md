---
type: result
summary: Trained from zero by gradient descent on the exact population loss of an isotropic in-context lookup task, a two-layer attention-only transformer with 28 d^2 weights stays in one 19-dimensional subspace throughout training.
rigor: proved
kind: theorem
provenance: published
source: "[[musat2025emergence]]"
locator: "Theorem 1, proof in Appendix A"
assumes: ["[[In-context lookup of item-label pairs with isotropic embeddings]]", "[[Disentangled two-layer transformer with merged key-query matrices]]", "[[Squared loss]]", "[[Zero initialization]]", "[[Exact gradients of the population loss on a sequence task]]"]
independent-of: [regime]
architectures: ["[[Transformers]]"]
about: ["[[Training dynamics of attention]]", "[[Induction heads]]"]
review: draft
---

Train a [[Disentangled two-layer transformer with merged key-query matrices|disentangled two-layer transformer]] on [[In-context lookup of item-label pairs with isotropic embeddings|in-context lookup with isotropic embeddings]], with the [[Squared loss]] on the prediction at the query, from [[Zero initialization|zero]], by gradient descent on the [[Exact gradients of the population loss on a sequence task|exact population loss]]. At every step the $28d^2$ weights are given by 19 numbers: 3 for the first attention matrix, 12 for the second and 4 for the readout. Cut the weight matrices into blocks that act between items, positions and their copies. Every block is zero, a multiple of the identity or, between position vectors, a combination of the identity and of the fixed matrix that takes the position vector of an item to that of its label.

```quote
Assume that we train a disentangled transformer from zero initialization with population loss on isotropic data on our ICL task. Then, the weight matrices will have the following structure throughout the entire training process:
```

## Proof

Appendix A, by induction over the steps. Suppose the weights have the structure. Rotating all items and labels, or all positions by a rotation that commutes with this fixed matrix, leaves the distribution of the data unchanged, so the expected gradient is unchanged; but the rotation also acts on each block of the gradient by conjugation. A block that is unchanged by all these conjugations has the stated form. Zero weights have the structure, so it holds at every step.

## Remarks

- **Training time.** The statement covers every step, for any learning rate.
- It is a statement about exact gradients from exactly zero weights. The source trains the network with SGD on batches and shows that the weights at the end have the predicted structure (Section 3.2). It does not state that training from other starting points approaches the subspace.
- In the source's simulation with $d=32$ and 16 pairs, three of the 19 numbers grow large. They are the previous-token step, the matching step and the readout of an [[Induction heads|induction head]]. When only these three are trained, the head forms in a similar way and slightly earlier (Figures 4 and 5).
- [[Exact gradient descent keeps a transformer in the invariant manifold of inductive reasoning]] is a statement of the same kind for more layers, heads and tasks, with the cross-entropy loss. There the start can be any point of the invariant set.
