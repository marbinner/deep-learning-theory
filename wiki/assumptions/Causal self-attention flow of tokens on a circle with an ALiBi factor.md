---
type: assumption
summary: A minimal causal self-attention dynamics of token angles on the circle with a cosine interaction kernel and an ALiBi positional factor.
axis: architecture
source: "[[duerinckx2026kinetic]]"
locator: "Section 1, Eqs. (1.1)–(1.3)"
review: draft
---

The model is a minimal causal self-attention dynamics of $N$ token angles $\vartheta_1(\tau), \dots, \vartheta_N(\tau)$ on the one-dimensional torus, indexed by positions $j=1,\dots,N$ and evolving in layer time $\tau\ge 0$ as

$$\frac{\mathrm{d}}{\mathrm{d}\tau}\vartheta_j(\tau)=\frac{1}{Z_{N,j}}\sum_{k=1}^{j-1} \exp\!\left(-\frac{\gamma}{N}(j-k)\right) \kappa_\beta'(\vartheta_j(\tau)-\vartheta_k(\tau)), \qquad Z_{N,j}=\sum_{k=1}^{j-1} \exp\!\left(-\frac{\gamma}{N}(j-k)\right),$$

with $\kappa_\beta(\vartheta)=\exp(\beta\cos\vartheta)$, fixed inverse temperature $\beta>0$ and positional scale $\gamma\in\mathbb{R}$. The causal sum and the exponential positional factor $\exp(-\gamma(j-k)/N)$ are the ALiBi factor; the query, key and value matrices are identity, so the dynamics is a toy model of a decoder transformer rather than a trained transformer.

```quote
This corresponds to the “USA” dynamics of [14], but in a causal form, as in decoder architectures, and it incorporates the positional encoding factor [...] known as ALiBi [31]. In particular, causality makes the system non-exchangeable.
```

> [!notation]
> - $N$ — the number of tokens in the sequence.
> - $\vartheta_j(\tau)$ — the angle of the token at position $j$ in layer time $\tau$.
> - $\tau$ — the layer time of the dynamics, the source's `t`.
> - $Z_{N,j}$ — the normalizing factor of the causal attention weights at position $j$.
> - $\kappa_\beta$ — the interaction kernel, $\kappa_\beta(\vartheta)=\exp(\beta\cos\vartheta)$.
> - $\beta$ — the inverse temperature of the interaction kernel.
> - $\gamma$ — the scale of the ALiBi positional factor, the source's `\lambda`.

## Remarks

The source says the model is structurally faithful to the stylized setting of the multi-document question answering experiments of [[liu2024lost]] but is intentionally caricatural: it is not a full transformer, the tokens are not documents, and the score path is not learned. It can be seen as a specialization of the general causal self-attention dynamics with ALiBi matrices in Eq. (1.30) of the source.
