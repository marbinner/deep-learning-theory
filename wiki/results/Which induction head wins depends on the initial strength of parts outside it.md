---
type: result
summary: In a three-layer transformer that can solve in-context pairs with any of three induction heads, which one forms depends on the initial strengths of two matching steps, also when a strength belongs to a head that does not form.
rigor: empirical
provenance: published
source: "[[musat2026invariant]]"
locator: "Section 4.3, Figure 4, Appendix E"
assumes: ["[[Block-list prediction with interchangeable tokens]]", "[[Attention-only transformer with merged key-query matrices and fixed value maps]]", "[[Cross-entropy of the next token]]", "[[Online batches from the data distribution]]", "[[Start in the invariant manifold of inductive reasoning]]"]
uses: ["[[Invariant manifold of inductive reasoning]]", "[[Induction head]]"]
shows: "[[Induction heads]]"
architectures: ["[[Transformers]]"]
about: ["[[Specialization of attention heads]]", "[[Training dynamics of attention]]", "[[Induction heads]]"]
review: draft
---

An [[Attention-only transformer with merged key-query matrices and fixed value maps|attention-only transformer]] with three layers and one head per layer is trained on [[Block-list prediction with interchangeable tokens|in-context pairs]] of rare tokens. Any two of its three heads can form an [[Induction head|induction head]], so there are three solutions. Two numbers are varied at the start: the strength with which the head of layer 2 matches on the output of layer 1, and the strength with which the head of layer 3 matches on the output of layer 2. Over several thousand runs:

- the solution in layers 2 and 3 tends to form when its own matching step starts strong;
- the solution in layers 1 and 3 forms more often when the matching step of layer 2 starts strong, although it does not use that step;
- the solution in layers 1 and 2 seems to need both matching steps to start strong, although it uses only one of them.

```quote
A randomly initialized model must converge to one of them (or a composition of them). To better understand how the initialization influences the learned circuit, we vary two parameters (denoted as $\beta$ and $\beta^{\prime\prime}$) and we plot the ‘winning’ circuit
```

## Method

Appendix E.1. The width is 256, the vocabulary has 16 common and 16 rare tokens of which only the rare ones are used, and each sequence has four pairs and a query. Training uses plain SGD with learning rate 0.1 and batches of 128 for at most 12,000 steps, and stops when the loss is below 0.5. After every step the weights are projected on seven directions of the [[Invariant manifold of inductive reasoning|invariant manifold]], the parts of the three heads. The two starting strengths are drawn uniformly between 0 and 0.6, and all other weights start at zero. The solution that has formed is the one that keeps the lowest loss when the other two are removed.

## Remarks

- **What the run can and cannot show.** Because the weights are projected on seven directions, the network cannot do anything but form one of these heads or a mixture. The experiment says which head takes a role once the roles are fixed, not whether the roles appear by themselves.
- The boundaries between the regions of Figure 4 are sharp between the solution in layers 2 and 3 and each of the others, and not sharp between those two others. The source explains this by cooperation: the two others share the previous-token step in layer 1. This is an interpretation of the figure and not a proof.
