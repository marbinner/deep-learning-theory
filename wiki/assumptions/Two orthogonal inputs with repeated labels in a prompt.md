---
type: assumption
summary: "Both prompts contain three labeled examples and ask about the first coordinate. Replacing a single example doubles the number of exact matches to the query."
axis: [data, target]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-14"
about: ["[[In-context learning]]", "[[Distinguishing inference algorithms in context]]"]
review: draft
---

Use the two standard basis vectors $e_1,e_2$ in dimension two. Prompt $j$ contains $j$ copies of $(e_1,1)$ followed by $3-j$ copies of $(e_2,0)$, for $j=1,2$. Both prompts ask for a real-valued prediction at $e_1$.

> [!notation]
> - $e_j$ — standard basis vector with a one at coordinate $j$.

## Remarks

Both prompts have the same length, the same two distinct examples and the same query. Any nearest example has label one. The second coordinate keeps the sample size fixed without contributing directly to the least-squares gradient on the first coordinate.
