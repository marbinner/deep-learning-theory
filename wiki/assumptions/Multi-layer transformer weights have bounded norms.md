---
type: assumption
summary: Every weight matrix and the readout vector of a multi-layer transformer have bounded (1,1), spectral and Euclidean norms.
axis: architecture
source: "[[trauger2023sequence]]"
locator: "Corollary 4.2.1"
review: draft
---

In every layer of an $L$-layer scalar-output Transformer, the output, value and combined query-key matrices each have $(1,1)$ norm at most $\delta$. The spectral norms of the transpose of the output matrix, of the transpose of the value matrix and of the query-key matrix are at most $\Gamma$, $\Upsilon$ and $\Phi$ respectively, and the readout vector $w$ has Euclidean norm at most $\Lambda$.

```quote
Suppose we have a log covering numbers in the form of $C_{1}/\epsilon^{2}$ and $C_{B_{x}}/\epsilon^{2}$ for the function class $\{x\rightarrow Wx\mid x\in\mathcal{X},w\in\mathcal{W}\}$ where $\left\lVert x\right\rVert_{2}\leq 1$ $\forall x\in\mathcal{X}$ and $\left\lVert x\right\rVert_{2}\leq B_{x}$ $\forall x\in\mathcal{X}$ respectively. Suppose we also have $\left\lVert W_{c}^{(i)\top}\right\rVert_{2}\leq B_{c2}$, $\left\lVert W_{v}^{(i)\top}\right\rVert_{2}\leq B_{v2}$, $\left\lVert W_{QK}^{(i)}\right\rVert_{2}\leq B_{QK2}$, $\left\lVert w\right\rVert\leq B_{w}$ along with them meeting the needed covering number restrictions. [...] Suppose we have the norm bounds required in lemma 3.6 for each $W_{c}^{(i)},W_{v}^{(i)},W_{QK}^{(i)},w$ and let the maximum be $B$. Let $B_{x}$ be the input bound. Suppose we also have the bounds needed for theorem 4.2.
```

> [!notation]
> - $\delta$ — the common $(1,1)$ norm bound on each layer matrix and the readout vector; the source writes the maximum as `B`.
> - $\Gamma$ — the spectral norm bound on the transpose of the output matrix; the source writes `B_{c2}`.
> - $\Upsilon$ — the spectral norm bound on the transpose of the value matrix; the source writes `B_{v2}`.
> - $\Phi$ — the spectral norm bound on the query-key matrix; the source writes `B_{QK2}`.
> - $\Lambda$ — the Euclidean norm bound on the readout vector $w$; the source writes `B_w`.

## Remarks

- The source writes the common $(1,1)$ bound as `B` and the three spectral bounds as `B_{c2}`, `B_{v2}` and `B_{QK2}`; this note writes $\delta$, $\Gamma$, $\Upsilon$ and $\Phi$, and writes $\Lambda$ for the bound `B_w` on the readout vector because $B$ is the batch size in the wiki.
- The assumption combines the norm bounds of Lemma 3.6 for the matrices and readout with the spectral bounds and covering conditions of Theorem 4.2, exactly as the source's Corollary 4.2.1 does; the input norm enters through [[Token embeddings have bounded norm]].
- The covering density that the bounds feed into is [[A multi-layer transformer has a covering number independent of sequence length]]; the source notes that its resulting expression is independent of the sequence length and that it ignores polylogarithmic terms and constants in its simplified display.
