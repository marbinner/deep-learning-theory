---
type: definition
kind: object
family: positional-encoding
summary: "A relative positional encoding that learns a shift-invariant conditionally positive definite kernel of the query-key distance and adds it to the attention logits."
axis: architecture
source: "[[chi2022kerple]]"
locator: "Section 4, Eqs. (1)-(4)"
scheme: bias
learned: yes
applied-to: attention-logits
review: draft
---

**KERPLE** (Kernelized Relative Positional Embedding for Length Extrapolation) is a relative positional encoding that adds no position vector to the input or to the queries and keys: the only change to an attention layer is a learned bias on the attention logits, given by a shift-invariant conditionally positive definite (CPD) kernel of the distance between the query and the key. For a query at position $s$ and a key at position $u$, the bias added to their attention logit before the softmax is

$$\beta_{r_1,r_2}(s,u) = \gamma + \tilde{k}_{r_1,r_2}(s,u),$$

where $\tilde{k}$ is a CPD kernel and $\gamma$ is a large enough constant that makes the bias kernel positive definite; the softmax normalization absorbs the constant, so its value is not needed for the attention, and the paper notes that it can be computed if needed, for example to derive the feature map of the positive-definite kernel. The paper's two practical variants have two learnable parameters each, one pair for every attention head, shared across layers: the power variant, $\tilde{k}(s,u) = -r_1|s-u|^{r_2}$ with $r_1>0$ and $0<r_2\le 2$, and the logarithmic variant, $\tilde{k}(s,u) = -r_1\log(1+r_2|s-u|)$ with $r_1,r_2>0$. [[ALiBi]] is the instance whose bias kernel is the triangle $\gamma-|s-u|$, and the paper compares the logarithmic variant with the [[T5 relative position bias]], which learns 32 buckets per head.

> [!notation]
> - $s$ — the position of the query in the sequence.
> - $u$ — the position of the key in the sequence.
> - $\beta_{r_1,r_2}(s,u)$ — the bias added to the attention logit of the pair: the constant $\gamma$ plus the kernel $\tilde{k}_{r_1,r_2}(s,u)$. The source writes the bias kernel `k_{r_1,...,r_\ell}`.
> - $\tilde{k}$ — the shift-invariant CPD kernel of two positions. The source writes it `\tilde{k}_{r_1,...,r_\ell}`.
> - $r_1$, $r_2$ — the learnable parameters of the bias kernel, one pair for each attention head and shared across layers. The source writes `r_1` and `r_2`.
> - $\gamma$ — the constant offset that makes the CPD kernel positive definite; it cancels in the softmax. The source writes it `c`.

```quote
Let $\{\bm{q}_{m}\}_{m=1}^{L}$ and $\{\bm{k}_{n}\}_{n=1}^{L}$ be the input queries and keys. Let $(r_{1},...,r_{\ell})$ be learnable parameters. We propose a kernelized relative positional embedding as follows. [...] where $\tilde{k}_{r_{1},...,r_{\ell}}(m,n)$ is any shift-invariant CPD kernel with $\ell$ parameters.
```

## Remarks

- The paper fixes $\ell=2$ for its experiments and calls the two choices the power variant and the logarithmic variant; it also tries a bias plus a learned weight and a three-parameter logarithmic kernel, and reports no clear gain in extrapolation over the two-parameter logarithmic variant (Sections 4 and 5.3).
- The bias enters the pre-softmax attention logits, so the paper describes the method as a composite kernel over the concatenation of the query and its position with the key and its position (Section 4, Eq. (4)).
- The paper's source symbols are translated here: it writes the query and key positions `m` and `n`, the constant offset `c`, and the query and key vectors in bold, while this note writes the positions $s$ and $u$ and the constant $\gamma$.
