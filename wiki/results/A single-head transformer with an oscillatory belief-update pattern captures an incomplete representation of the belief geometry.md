---
type: result
summary: "A single-head transformer trained on Mess3 data whose predicted belief-update pattern oscillates (state persistence above one third) captures an incomplete representation of the belief geometry, which a second attention head completes."
rigor: empirical
provenance: published
source: "[[piotrowski2025constrained]]"
locator: "Section 4.4.1; Appendix F"
assumes: ["[[Training data from a known edge-emitting hidden Markov process]]", "[[Predicting the next token of a hidden Markov sequence]]", "[[Next-token prediction (definition)]]", "[[Adam]]", "[[Trained by Adam at a fixed learning rate with no weight decay]]", "[[The first attention layer's pattern follows the spectral theory]]"]
uses: ["[[Mixed-state presentation]]", "[[Belief state]]"]
models: []
architectures: ["[[Transformers]]"]
unreported: [initialization]
about: "[[Belief-state geometry]]"
review: draft
---

Under the condition that the training data come from a [[Mess3 process]], a [[Edge-emitting hidden Markov model|edge-emitting hidden Markov model]] with three hidden states whose state persistence $x$ exceeds $\tfrac{1}{3}$, so that the predicted attention pattern of the constrained belief update oscillates and cannot be captured by a single attention head, a single-head transformer trained on next-token prediction captures an incomplete representation of the [[Belief state|belief]] geometry and performs correspondingly worse; adding a second attention head lets the model converge to the solution the belief updating equation predicts, even in the presence of oscillatory dynamics. The source states this as an observation of what it measured, in a section titled "Negative eigenvalues require more attention heads", and its systematic evaluation (Appendix F) reports the same: when $x > \tfrac{1}{3}$ the belief update patterns contain oscillatory components that require two heads to implement due to the non-negativity constraint of attention.

```quote
Interestingly, when $\zeta<0$ (which occurs when $x>1/3$), the predicted pattern oscillates and cannot be captured by a single attention head, since attention pattern entries must be non-negative. In these cases, we observe that a single-head transformer captures an incomplete representation of the belief state geometry, and the transformer performs correspondingly worse (App. F). However, upon adding a second attention head, the model converges to the solution predicted by the belief updating equation, even in the presence of oscillatory dynamics, as shown in Fig. 3.
```

> [!notation]
> - $\zeta$ — the degenerate eigenvalue of the Mess3 transition matrix, equal to $1-3x$ in the notation of [[piotrowski2025constrained]], Section 4.4; it is not the Euler number or a damping coefficient, and the wiki gives no symbol of its own to this eigenvalue.

## Method

The source trains single-head and double-head transformers on its parametrized Mess3 family (Appendix B: Adam at a $10^{-4}$ learning rate, no weight decay, batch size 128, about 15 million tokens per model) and compares the learned belief geometry with the ground truth. Its systematic evaluation across architectural configurations (Appendix F, Figures A7 and A8) reports the validation KL divergence between model predictions and the optimal probabilities: a single layer with two attention heads is sufficient across the parameter settings, and with $x = 0.5$, where the optimal update pattern requires both positive and negative components, a single head fails to capture the correct geometry due to the non-negativity constraint of attention, while two heads allow the model to properly implement these updates.

## Remarks

- The observation is the empirical counterpart of the oscillation condition of Section 4.4.1: the condition itself — that the predicted pattern oscillates when $\zeta < 0$ — is a property of the data-generating transition matrix, and what the source observes is that a single head then captures an incomplete representation of the belief geometry, which a second head completes.
- The source's experiments use either a single-head or a double-head attention mechanism depending on the Mess3 parameters ([[The first attention layer's pattern follows the spectral theory]], Appendix B).
- This result does not say what a trained transformer with many attention heads in the first layer computes: the footnote to the ansatz of Section 4.4 says the correspondence breaks down in that case, and the source does not measure it.