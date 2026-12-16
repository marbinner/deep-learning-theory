---
type: result
summary: "The first attention layer of a transformer trained on Mess3 data implements a constrained belief update: the stationary belief plus independent corrections from each preceding token."
rigor: empirical
provenance: published
source: "[[piotrowski2025constrained]]"
locator: "Section 4.3, Eq. (5)"
assumes: ["[[Training data from a known edge-emitting hidden Markov process]]", "[[Predicting the next token of a hidden Markov sequence]]", "[[Next-token prediction (definition)]]", "[[Adam]]", "[[Trained by Adam at a fixed learning rate with no weight decay]]", "[[The first attention layer's pattern follows the spectral theory]]"]
uses: ["[[Mixed-state presentation]]", "[[Belief state]]"]
models: []
architectures: ["[[Transformers]]"]
unreported: [initialization]
about: "[[Belief-state geometry]]"
review: draft
---

Under the condition that the training data come from a [[Mess3 process]], a [[Edge-emitting hidden Markov model|edge-emitting hidden Markov model]] with three hidden states, emission-preference parameter $\alpha$ and state-persistence parameter $x\in(0,\tfrac{1}{2}]$, the first attention layer of a single-layer transformer trained on next-token prediction implements a **constrained belief update** in the belief simplex: the layer's output at a position is the stationary belief over the hidden states plus, for each preceding token, the correction that the token's occurrence implies, summed independently over positions. The source argues that, given that a source position's value vector carries only local information from that position, the best a single attention layer can do is the stationary belief plus independent corrections from each preceding token (Eq. 5 of the source), and relates this equation to the head's computation by an ansatz, not as an identity: the correspondence is stated to break down if there are many attention heads in the first layer, and when the transition matrix has a negative eigenvalue the predicted pattern oscillates and a single head captures only an incomplete representation of the belief geometry, which a second head completes ([[A single-head transformer with an oscillatory belief-update pattern captures an incomplete representation of the belief geometry]]). The source reports that the intermediate representations of the transformer match the constrained update in the central range of the emission parameter $\alpha \in [0.2, 0.6]$, with deviations growing as $\alpha$ leaves the range. The result is an interpretation of the layer's computation, not a theorem about what every trained transformer does.

```quote
Bayesian inference (Eq. (2)) requires multiplying token-specific transition matrices, a fundamentally recursive process where updates depend on the full history integrated up to the previous step. In contrast, an attention head computes its output at position d via a parallel, feedforward weighted sum (Eq. 3) of value vectors, $v_{s}$ from source positions $s\leq d$. Crucially, each $v_{s}$ contains only local information from position s. [...] Therefore, the most information that token $z_{s}$ can independently contribute to the belief at position d within this single-layer constraint is the correction derived from knowing $z_{s}$ occurred $d-s$ steps prior, assuming a default starting belief $\pi$ and no knowledge of intervening tokens.
```

## Derivation

The source argues that, given that an attention head's output at position `d` is a parallel weighted sum of value vectors `v_s` that contain only local information from position `s`, the most token `z_s` can independently contribute to the belief at `d` is the correction implied by knowing that `z_s` occurred `d - s` steps before, from the default starting belief and with no knowledge of the tokens between; summing these independent corrections over all preceding positions yields Eq. (5) of the source, the stationary belief plus the token corrections, which the source calls the best possible parallel approximation a single attention layer can make given its architectural limitations. The paper then makes the ansatz (Section 4.4) that the role of the first layer's attention is to implement the constrained belief update of Eq. (6), whose geometric embedding is Eq. (5), through the spectral mechanism of Eq. (7); the footnote to that ansatz says the correspondence breaks down if there are many attention heads in the first layer. The correspondence between the equation and the head's computation is thus an ansatz checked against the trained layer, not an identity; whether a trained network realises the update is measured, not proved. What a single head captures when the predicted pattern oscillates, and what a second head completes, is the measurement of [[A single-head transformer with an oscillatory belief-update pattern captures an incomplete representation of the belief geometry]].

## Remarks

- The source reports that the learned attention weights decay exponentially at rates its spectral theory predicts from the eigenvalues of the data-generating transition matrix, and that the OV vectors of the heads cluster toward the vertices of the belief simplex (Sections 4.2 and 4.4).
- The intermediate representations after attention but before the MLP are fractals of a different geometry from the belief simplex; the final-layer representations match the belief geometry (Section 4.1).
- The source validates that the mechanism persists as the foundational computation of deeper networks, where subsequent layers refine the initial constrained representations (Section 4.5 and Appendix E, Figures A5 and A6; Section 5); the primary analysis is of single-layer transformers.
- The constrained update implies a probability density over all extended futures, not only the next token, since it is a distribution over the hidden states (Section 4.3).