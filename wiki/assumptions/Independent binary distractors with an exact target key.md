---
type: assumption
summary: "The query points along a designated binary key. Each distractor flips each coordinate of that key independently, with a common mismatch probability. The expected number of exact copies tends to a positive constant."
axis: [data, regime]
uses: ["[[Scaled dot-product attention]]"]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-14"
about: ["[[Attention mechanism]]", "[[Interference between similar keys]]"]
review: draft
---

Fix a target key in $\{-1,1\}^{d_{\text{key}}}$. Include it once and form $M$ distractors by flipping each sign of the target with fixed probability $0<q<1$, independently across coordinates and distractors. The query is the target multiplied by $\beta\sqrt{d_{\text{key}}}/2$, with $\beta>0$ allowed to depend on dimension.

Let $d_{\text{key}}$ grow with $M(1-q)^{d_{\text{key}}}\to\alpha$ for $0<\alpha<\infty$.

> [!notation]
> - $M$ — number of distractor keys.
> - $q$ — probability that a distractor differs from the target at a given coordinate.
> - $\beta$ — penalty per mismatch in the scaled dot product.
> - $\alpha$ — limiting expected number of distractors identical to the target.

## Remarks

At $q=1/2$ each distractor is uniform on the binary cube. Decreasing $q$ makes similar keys more frequent and reduces the context length needed for a given expected number of exact copies.
