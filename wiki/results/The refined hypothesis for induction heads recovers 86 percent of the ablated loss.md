---
type: result
summary: "In a two-layer attention-only model on OpenWebText, the refined hypothesis that the induction head's queries and keys depend on the last three tokens recovers 86% of the loss left by running the heads on a different sequence."
rigor: empirical
provenance: published
source: "[[Chan et al. 2022]]"
locator: "Induction results post, Refined hypothesis 4"
assumes: ["[[OpenWebText context tokens where the induction heuristic beats the bigram]]"]
shows: []
quantity: ["[[Percentage of loss recovered]]"]
uses: ["[[Scrubbed expectation]]", "[[Resampling ablation]]"]
models: []
architectures: ["[[Transformers]]"]
unreported: [initialization, objective, algorithm, regime]
about: "[[Causal scrubbing]]"
review: draft
---

A two-layer attention-only transformer with eight heads per layer, trained on OpenWebText, predicts the next token of a sequence. On the subset of [[OpenWebText context tokens where the induction heuristic beats the bigram|examples]] whose context's last token is in the whitelist where the induction heuristic beats the bigram model, running the induction heads on a different sequence raises the loss from 0.160 to 0.213, a difference of 0.053. The source tests hypotheses about how the induction head's queries, keys and values are formed, by [[Resampling ablation|scrubbing]] the parts the hypothesis calls unimportant. The naive hypothesis, that the values and queries come only from the token embeddings and the keys only from the previous-token head, recovers 35% of the loss difference. The refined hypothesis, which expands the queries and keys to the last three tokens and rewrites the self-attending heads with a residual identity, recovers 86%: 97% for the queries, 91% for the keys, 97% for the values.

```quote
And this yields:

Q: 97%
K: 91% (same as refined hypothesis 2)
V: 97% (same as refined hypothesis 2)
All: 86%

We've now retained a decent fraction of the loss while simultaneously testing a reasonably specific hypothesis for what is going on in layer 0.
```

## Method

The source rewrites the computation of the induction head so that the queries, keys and values can be given inputs separately, then runs the rewritten model on the reference input for the parts the hypothesis calls important and on a single other input for the parts it calls unimportant. The percentage of loss recovered is the fraction of the 0.053 loss difference that is restored under each hypothesis, as defined in the [[Percentage of loss recovered]] note. Every experiment uses the same choice of the other input for each token pair, to reduce the variance of comparisons between experiments.

## Remarks

- The result is what the source reports for this model on this subset of OpenWebText; it is not a statement about every induction head or every dataset.
- The induction post's introduction states 89%; that is the figure of a bonus fifth refinement the post reports after refined hypothesis 4, whose All figure is 86%. The main post reports 86% and does not mention the 89%; the post's Conclusion reports four refinements and does not mention the bonus fifth. This note uses 86%, the figure of refined hypothesis 4, which the main post reports.
- The source evaluates with the log loss on the next token but does not state the training objective, the initialization, the optimizer or the regime; these are listed under `unreported`.
- The architecture is named under `architectures` because the source describes it as a two-layer attention-only transformer, but the source does not name a specific architecture page; the wiki's [[Transformers]] page covers attention-based sequence models.