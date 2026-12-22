---
type: result
summary: If the weights of a simplified attention-only transformer lie in the invariant manifold of inductive reasoning at one step, gradient descent on the exact population loss of a block-list task keeps them there at every later step.
rigor: proved
kind: corollary
provenance: published
source: "[[musat2026invariant]]"
locator: "Theorem 1 and Corollary 1, proof in Appendix A.3"
assumes: ["[[Block-list prediction with interchangeable tokens]]", "[[Attention-only transformer with merged key-query matrices and fixed value maps]]", "[[Cross-entropy of the next token]]", "[[Exact gradients of the population loss on a sequence task]]", "[[Start in the invariant manifold of inductive reasoning]]"]
independent-of: [regime]
uses: ["[[Invariant manifold of inductive reasoning]]"]
architectures: ["[[Transformers]]"]
about: ["[[Training dynamics of attention]]", "[[Specialization of attention heads]]", "[[Induction heads]]"]
review: draft
---

Train an [[Attention-only transformer with merged key-query matrices and fixed value maps|attention-only transformer with merged key-query matrices and fixed value maps]] on [[Block-list prediction with interchangeable tokens|block-list prediction]] with the [[Cross-entropy of the next token|cross-entropy loss]]. Let $\mathcal I$ be the [[Invariant manifold of inductive reasoning|invariant manifold of inductive reasoning]]. At every point $\theta\in\mathcal I$ the expected gradient lies in $\mathcal I$:

$$\theta\in\mathcal I\quad\Longrightarrow\quad\mathbb E\left[\nabla_\theta\mathcal L(\theta)\right]\in\mathcal I .$$

So if gradient descent on the [[Exact gradients of the population loss on a sequence task|exact population loss]] is in $\mathcal I$ at some step, it is in $\mathcal I$ at every later step, for any step size.

```quote
If a transformer has weights in ${{\color[rgb]{0,0,0}\mathcal{S}}}$, then its expected gradient is confined to ${{\color[rgb]{0,0,0}\mathcal{S}}}$, i.e.: [...] In other words, the weight structure described above is preserved during training with gradient descent.
```

> [!notation]
> - $\mathcal I$ — the invariant manifold of inductive reasoning, a linear set of weights.

## Proof

Appendix A.3. Relabelling the common tokens in a way that respects their pairs, and shifting the offsets of the blocks, both leave the distribution of the data unchanged. At a point of $\mathcal I$ these operations do not change any attention score, and they act on the output as they act on the input, so the loss of a relabelled sequence is the loss of the original. The expected gradient is therefore unchanged by them, and the matrices with this property are exactly the combinations of the elementary actions. The corollary follows because $\mathcal I$ is a linear space, so a step along a direction in $\mathcal I$ stays inside.

## Remarks

- **What is proved: invariance, for all time.** The statement covers every later step and any number of layers, heads and tokens. It holds for the population gradient with a merged key-query matrix as the trained parameter. It is not a statement about SGD with finite batches, whose gradient need not lie in $\mathcal I$.
- **What is not proved: attraction.** The source writes in a footnote: "We do not prove the stronger property that the IMIR is attractive; we only show this empirically in our experiments." It does not say from which starting points, at what rate, or in what sense of distance the weights should approach $\mathcal I$. What it observes is in [[A small transformer trained by SGD lines up with the invariant manifold and grows four of its directions]].
- **A precise form of the open question.** Split the merged weights at step $t$ into the part in $\mathcal I$ and the part $\theta_t^{\perp}$ orthogonal to it. Under exact gradient descent from small random weights, does $\lVert\theta_t^{\perp}\rVert$ tend to zero, or stay small against the part in $\mathcal I$? For which data and step sizes? A saddle inside $\mathcal I$ could repel in directions that leave $\mathcal I$, and the theorem does not exclude it. The question in this form is a restatement by this note, not by the source.
- **What original work of this wiki says on it.** For gradient flow from small weights, with the merged matrices as parameters, two answers hold at once. [[Small weights line up with a symmetric set if they grow along it, and the curvature across it decides whether they come closer|At a fixed time]] the part across the set is small against the part in $\mathcal I$, and yet it need not shrink. [[The curvature across a symmetric set where training ends decides whether small starts end there or leave|It tends to zero]] if the flow from zero ends at a point where the loss curves up in all directions. If the loss curves up along the set and down across it there, almost every small start leaves the neighbourhood of this point, and the theorem does not say where it ends. In [[A small transformer lines up with the symmetry of its tokens by growing, and weight decay brings small starts onto the symmetric set|a small transformer]] it grows without weight decay, and with weight decay it vanishes for small starts.
- **What the parameterization covers.** Trained value maps, and query and key matrices trained separately, are treated in a sketch that the source says is not a complete proof (Appendix A.4). Feed-forward layers and normalization change the set, and are discussed under further conditions (Appendix A.5).
- Without centred embeddings the set is only approximately invariant (Assumption 4).
- A result of the same kind for a different task and the squared loss: [[Population gradient descent from zero confines an in-context lookup transformer to nineteen parameters]].
