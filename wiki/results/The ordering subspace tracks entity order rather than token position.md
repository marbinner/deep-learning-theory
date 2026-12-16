---
type: result
summary: "On Llama2-7B, the ordering principal component correlates with an entity's left-to-right index but not with its token position, under both equalized positions and filler-word shifts."
rigor: empirical
provenance: published
source: "[[dai2024representational]]"
locator: "Section 4.5, OI Subspace and Position, Figures 6 and 7"
shows: ["[[Ordering ID subspace]]"]
about: ["[[Entity binding]]"]
assumes: ["[[Entity tracking task]]", "[[Autoregressive next-token objective]]"]
unreported: [initialization, algorithm, regime]
models: []
architectures: ["[[Transformers]]"]
review: draft
---

[[dai2024representational]] test whether the [[Ordering ID subspace]] of Llama2-7B encodes token position rather than ordering by perturbing position while holding the ordering index fixed. Adding pseudo-relation sentences before some pairs changes an entity's token position but not its ordering index, and the ordering direction remains visible in the activations with token position equalized. Adding filler words of varying length before the context shifts every entity's token position without changing its ordering index; the first principal component of the subspace has a high rank correlation with the ordering index and almost zero rank correlation with the filler length. The paper reads this as the direction not simply encoding absolute token position.

```quote
Since the length (i.e., the number of tokens) of FW directly changes the PI of its following entities and attributes without affecting their OIs, we take the length as the measure of intervention on PI and apply Spearman’s rank correlation $\rho$ to calculate the correlation between the length (denoted as PI) and the OI-PC value. Figure 7 shows $\rho$ between PI and OI-PC as well as between OI and OI-PC. We can observe that OI-PC has high $\rho$ with OI but almost zero $\rho$ with PI, indicating that the discovered OI-PC is highly correlated with OI information but independent on PI. Therefore, the OI-PC does not simply encode absolute token position.
```

## Method

The source builds three modified datasets: one inserts a fixed pseudo relation before entities so that two entities share a token position with different ordering indices, one prepends filler words of various lengths, and an appendix dataset inserts interjections. It applies PCA on the same query entity activations and compares the resulting direction with the ordering index and with the filler length by Spearman's rank correlation.

## Remarks

The result is empirical on Llama2-7B and synthetic tracking data. The paper reports the same direction on other model families and notes that it encodes ordering rather than the binding relation itself (Sections 4.6 and 4.7).
