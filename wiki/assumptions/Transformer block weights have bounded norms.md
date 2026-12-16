---
type: assumption
summary: A transformer block has bounded layer weight norms, layer normalization on each token and a bounded readout vector.
axis: architecture
source: "[[edelman2022inductive]]"
locator: "Section 4.3"
review: draft
---

The Transformer has $L$ layers. After each layer, layer normalization projects every token representation to the unit Euclidean ball. In every layer $i$, the value matrix and the output matrix have spectral norm at most $\varsigma$ and $(2,1)$ norm at most $\chi$; the matrix `W_K W_Q^\top` has spectral norm at most $\varsigma$; and the matrix `W_K^\top W_Q` has $(2,1)$ norm at most $\chi$. The scalar readout vector $w$ satisfies $\lVert w\rVert_2\le\omega$.

```quote
We use a slightly modified version of LayerNorm where instead of normalizing to norm 1, we project it to the unit ball. Let the class of depth-$L$ transformer blocks be

$\displaystyle\mathcal{F}^{(L)}_{\mathsf{tf{\text{-}block}}}:=$
$\displaystyle\left\{X\rightarrow g_{\mathsf{tf{\text{-}block}}}^{(L+1)}(X;W^{1:L+1}):\forall~i\in[L],\right.$

$\displaystyle\quad\left\|W_{V}^{(i)}\right\|_{2},\left\|W_{K}^{(i)}{W_{Q}^{(i)}}^{\top}\right\|_{2},\left\|W_{C}^{(i)}\right\|_{2}\leq C_{2},$

$\displaystyle\quad\left.\left\|W_{V}^{(i)}\right\|_{2,1},\left\|{W_{K}^{(i)}}^{\top}{W_{Q}^{(i)}}\right\|_{2,1},\left\|W_{C}^{(i)}\right\|_{2,1}\leq C_{2,1}\right\}.$
```

> [!notation]
> - $\varsigma$ — the bound on the spectral norm of each layer matrix; the source writes `C_2`.
> - $\chi$ — the bound on the $(2,1)$ norm of each layer matrix; the source writes `C_{2,1}`.
> - $\omega$ — the bound on the Euclidean norm of the readout vector $w$; the source writes `B_w`.

## Remarks

- The source writes the spectral bound as `C_2` and the $(2,1)$ bound as `C_{2,1}`; this note writes $\varsigma$ and $\chi$. The layer matrices are written in code in the quote and are not renamed here; the output matrix is `W_C`, the value matrix `W_V`, the spectrally bounded key-query product is `W_K W_Q^\top`, and the $(2,1)$-bounded product is `W_K^\top W_Q`. These two products are different matrices.
- The source notes that layer normalization keeps each token's representation bounded by one while the norm of the whole sequence can still grow with the context length; it says that removing layer normalization would worsen the dependence on the spectral norms (Section 4.3).
- The [[A bounded-norm self-attention head has a covering number logarithmic in context length|single-head covering bound]] is the one-layer analysis; the bound for all $L$ layers is [[The covering number of a deep transformer scales logarithmically in sequence length and dimension]].
