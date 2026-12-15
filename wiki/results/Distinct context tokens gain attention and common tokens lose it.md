---
type: result
summary: Under the scan-and-snap setting, a context token that occurs with one next token gains self-attention logit during training, while a common token that occurs with several next tokens loses it.
rigor: proved
kind: theorem
provenance: published
source: "[[tian2023scan]]"
locator: "Theorem 2"
assumes: ["[[Scan-and-snap setting]]", "[[Weak correlations between sequence classes]]"]
shows: ["[[Attention concentration]]"]
about: ["[[Training dynamics of attention]]", "[[Collapse of attention entropy]]"]
architectures: ["[[Transformers]]"]
review: draft
---

Let $m$ be the query token of a sequence class of the [[sequence-class data model]], which the next token $y$ determines, and $l$ a context token of that class; let $z_{ml}$ be the self-attention logit the query gives the context token. Under the [[scan-and-snap setting]] and [[Weak correlations between sequence classes]], along the self-attention dynamics of Lemma 4 — the batch-size-one gradient dynamics of the reparameterized logits — the logit of every distinct token $l$ increases,

$$\dot z_{ml} > 0,$$

so the distinct token gains attention as training proceeds. If there is exactly one common token and at least one class that shares the query token has a distinct token, then the logit of that single common token decreases,

$$\dot z_{ml} < 0,$$

so the common token loses attention.

```quote
Let $G_{CT}$ be the set of common tokens (CT), and $G_{DT}(n)$ be the set of distinct tokens (DT) that belong to next token $n$. Then if Assumption holds, under the self-attention dynamics (Eqn. ), we have:

- •

(a) for any distinct token $l\in G_{DT}(n)$, $\dot{z}_{ml}>0$ where $m=\psi(n)$;

- •

(b) if $|G_{CT}|=1$ and at least one next token $n\in\psi^{-1}(m)$ has at least one distinct token, then for the single common token $l\in G_{CT}$, $\dot{z}_{ml}<0$.
```

## Proof

In the source, by the proof of Theorem 2 in Appendix D.5: the dynamics of the self-attention logits are those of Lemma 4, and the signs follow from the properties of the Gram matrix $E$ of the class vectors under the weak-correlation assumption.

## Remarks

- The theorem is about the logit of a context token for the query token of its class, not about the logit of the next token; the attention map is what changes, not the decoder.
- The second part needs a single common token. The source states that the condition for several common tokens to lose attention is more involved, and gives it in a corollary of its Appendix.
- The theorem says that attention becomes concentrated on the distinct tokens; it does not give the rate, which its Theorem 3 and Theorem 4 state.
- The source states the result for the reparameterized logits and the batch-size-one dynamics; the experiments use minibatches, with the reparameterized logits on the synthetic data and the standard parameterization on WikiText.