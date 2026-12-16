---
type: assumption
summary: "The reward is binary: a deterministic verifier returns 1 if the model's final answer is exactly correct and 0 otherwise."
axis: objective
source: "[[yue2025does]]"
locator: "Section 2.1"
review: draft
---

The reward of a completion is binary and computed by a deterministic verifier: it is 1 if and only if the model's final answer is exactly correct, and 0 otherwise. The condition fixes the objective's reward signal; it says nothing about the optimizer or the KL regularization.

```quote
Verifiable Rewards. Let $\pi_{\theta}$ be an LLM with parameters $\theta$ that generates a token sequence
$\mathbf{y}=(y_{1},\dots,y_{T})$ conditioned on a natural-language prompt $x$.
A deterministic verifier $\mathcal{V}$ returns a binary reward: $r=\mathcal{V}(x,\mathbf{y})\in\{0,1\},$
where $r=1$ if and only if the model’s final answer is exactly correct.
```

## Remarks

- The source notes that a format reward may also be added; it states that the SimpleRLZoo models were trained with correctness reward only, excluding any format-based reward (Section 2.1 and Section 3.1).
