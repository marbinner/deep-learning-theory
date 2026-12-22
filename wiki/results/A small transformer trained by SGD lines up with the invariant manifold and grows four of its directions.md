---
type: result
summary: In one two-layer attention-only transformer trained for 250 steps on in-context pairs, the weights line up with the invariant manifold, and only four of its 28 directions grow, three that form an induction head and one that memorizes.
rigor: empirical
provenance: published
source: "[[musat2026invariant]]"
locator: "Section 4.2, Figure 3, Appendices D.1 to D.3, Table 1"
assumes: ["[[Block-list prediction with interchangeable tokens]]", "[[Attention-only transformer with merged key-query matrices and fixed value maps]]", "[[Cross-entropy of the next token]]", "[[Online batches from the data distribution]]"]
unreported: [initialization]
uses: ["[[Invariant manifold of inductive reasoning]]"]
shows: "[[Induction heads]]"
architectures: ["[[Transformers]]"]
about: ["[[Training dynamics of attention]]", "[[Specialization of attention heads]]", "[[In-context versus in-weights learning]]"]
review: draft
---

A two-layer [[Attention-only transformer with merged key-query matrices and fixed value maps|attention-only transformer]] with one head in each layer is trained by SGD on [[Block-list prediction with interchangeable tokens|in-context pairs]] of common and rare tokens. The [[Invariant manifold of inductive reasoning|invariant manifold]] has 28 dimensions here. During training:

- the weights become aligned with the manifold;
- of the 28 coefficients of the weights along the manifold, only four grow appreciably. Three of them form an [[Induction heads|induction head]], and the fourth, which reads out a memorized association, grows first;
- a second run that is projected back on these four directions after every step follows similar curves.

```quote
Only the four highlighted directions ($\alpha$, $\beta$, $\gamma$, and $\delta$) grow appreciably during training; this is the evidence behind our claim in section 4.2 that learning concentrates on these four directions.
```

## Method

Appendix D.1. The width is 128, with 16 common and 64 rare tokens and position embeddings of 4 frequencies. A sequence has four pairs and a query, nine tokens in all, and a token is rare with probability 0.9. Training uses plain SGD with learning rate 0.1 and batches of 256 for 250 steps, with one random seed. The weights are projected on the 28 directions throughout training (Figure 6). In a separate test all weights except a chosen subset of the four directions are set to zero after training (Table 1).

## Remarks

- **Evidence for attraction, and its size.** This is the experiment behind the authors' statement that they show empirically that the manifold is attractive. It is one small network, one seed and one data distribution. The alignment is shown in a figure (Figure 3, bottom left) whose measure the text does not define, and the scale of the initial weights is not reported. The batches are finite, so this is not the exact gradient descent of the theorem [[Exact gradient descent keeps a transformer in the invariant manifold of inductive reasoning]]. Alignment alone does not show attraction: in [[A small transformer lines up with the symmetry of its tokens by growing, and weight decay brings small starts onto the symmetric set|an original experiment of this wiki]] the weights line up while their distance to the symmetric set grows.
- **Which directions do what** (Table 1). Accuracy on rare tokens, which only the context can answer, is 0.77 for the trained network and 0.75 when only the three directions of the induction head are kept; dropping any one of the three takes it to 0.05 or less. Keeping only the fourth direction gives 0.99 on common tokens without context and 0.01 on rare ones.
- The training loss falls from 1.41 to 1.06 when everything outside the four directions is removed. So at the end of the run the weights still had a part outside these directions, and it did harm (Table 1).
