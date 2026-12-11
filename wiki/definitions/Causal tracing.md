---
type: definition
kind: procedure
axis: algorithm
summary: Causal tracing estimates the causal effect of a hidden state on a model's factual prediction by restoring it in a run whose subject embeddings have been corrupted.
source: "[[meng2022locating]]"
locator: "Section 2.1"
review: draft
---

**Causal tracing** is a procedure for measuring how much a hidden state $h_i^{(l)}$ at token position $i$ and layer $l$ contributes to a model's prediction of the object $\omega$ of a [[factual association]]. It runs the model three times: on the clean prompt $q$; on a corrupted prompt in which Gaussian noise is added to the embeddings of the subject tokens; and on the corrupted prompt with $h_i^{(l)}$ restored to its clean value. The indirect effect of the state is the probability of $\omega$ in the third run minus its probability in the corrupted run, and the average over a sample of prompts is the average indirect effect.

```quote
As Vig et al. (2020b) have shown, this is a natural case for causal mediation analysis, which quantifies the contribution of intermediate variables in causal graphs (Pearl, 2001). To calculate each state’s contribution towards a correct factual prediction, we observe all of $G$’s internal activations during three runs: a clean run that predicts the fact, a corrupted run where the prediction is damaged, and a corrupted-with-restoration run that tests the ability of a single state to restore the prediction.
```

> [!notation]
> - $h_i^{(l)}$ — the hidden state at token position $i$ and layer $l$ of a transformer.

## Remarks

The source writes the model as `G` and the restored state as `h` with a token and a layer index; this note writes the model as the function $f$ of the wiki and the state as $h_i^{(l)}$. The corruption is Gaussian noise whose scale is three times the empirical standard deviation of the token embeddings, and the source repeats each prompt ten times with fresh noise.
