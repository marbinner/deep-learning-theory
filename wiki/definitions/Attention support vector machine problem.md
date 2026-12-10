---
type: definition
kind: object
summary: "The hard-margin support vector machine problem that separates, for every input sequence, the pre-softmax key-query logits of its optimal token from those of its other tokens by a margin of one."
source: "[[tarzanagh2023transformers]]"
locator: "Section 2.1, problem (Att-SVM)"
uses: ["[[Implicit bias]]"]
review: draft
---

Consider a one-layer attention layer on input sequences, with a fixed linear prediction head $v$. The score of token $x_{it}$ of sequence $i$ is $\gamma_{it} = Y_i \cdot v^\top x_{it}$, and its optimal token is the index $\mathrm{opt}_i$ with the largest score; the score decides which token is optimal but does not enter the problem below. The **attention support vector machine problem** (Att-SVM) separates the pre-softmax key-query logits of the tokens, $\mathrm{logit}_{it} := x_{it}^\top \mathrm{Att}\, z_i$, and is

$$\min_{\mathrm{Att}} \lVert \mathrm{Att} \rVert_{\mathrm{F}}^2 \quad \text{such that} \quad x_{i,\mathrm{opt}_i}^\top \mathrm{Att}\, z_i \ge x_{it}^\top \mathrm{Att}\, z_i + 1 \quad \text{for every token } t \ne \mathrm{opt}_i \text{ of every sequence } i ,$$

where $z_i$ is the query of sequence $i$ (for self-attention, its first token) and $Y_i$ the label. The constraints say that the softmax similarity of the optimal token exceeds that of every other token of its sequence by a margin of one before the softmax. The problem with the nuclear norm in place of the Frobenius norm, on the key-query factorization $\mathrm{Att} = \mathrm{Key}\,\mathrm{Qry}^\top$, is (Att-SVM⋆).

```quote
Given ${\bm{X}}_{i}\in\mathbb{R}^{T\times d},{\bm{z}}_{i}\in\mathbb{R}^{d}$, we present a convex hard-margin SVM problem, denoted as (Att-SVM), that aims to separate a specific token from the remaining tokens in the input sequence ${\bm{X}}_{i}$. [...] Given a prediction head $\bm{v}\in\mathbb{R}^{d}$, the score of a token $\bm{x}_{it}$ of input ${\bm{X}}_{i}$ is defined as $\bm{\gamma}_{it}=Y_{i}\cdot\bm{v}^{\top}\bm{x}_{it}$. The optimal token for each input ${\bm{X}}_{i}$ is given by the index $\texttt{opt}_{i}\in\arg\max_{t\in[T]}\bm{\gamma}_{it}$ for all $i\in[n]$. [...] The terms $a_{{it}}:=\bm{x}_{it}^{\top}\bm{W}{\bm{z}}_{i}$ represent the dot product between the key-query features before applying the softmax nonlinearity [...] we can express the SVM constraints in (Att-SVM) as $a_{i\texttt{opt}_{i}}\geq a_{it}+1$.
```

> [!notation]
> - $\gamma_{it}$ — the score of token $t$ of sequence $i$ under the fixed head, which decides the optimal token.
> - $\mathrm{logit}_{it}$ — the pre-softmax key-query logit of token $t$ of sequence $i$, $x_{it}^\top \mathrm{Att}\, z_i$, on which the margin of one is imposed; the source writes `a_{it}`.
> - $\mathrm{opt}_i$ — the optimal token of sequence $i$: the token with the largest score.
> - $z_i$ — the query of sequence $i$.
> - $v$ — the fixed linear prediction head of the attention layer.
> - $Y_i$ — the label of sequence $i$.
> - $\mathrm{Att}$ — the attention matrix of the layer.
> - $\mathrm{Key}$ — the key matrix of the factorized parameterization, $\mathrm{Att} = \mathrm{Key}\,\mathrm{Qry}^\top$.
> - $\mathrm{Qry}$ — the query matrix of the factorized parameterization, $\mathrm{Att} = \mathrm{Key}\,\mathrm{Qry}^\top$.
> - $T$ — the length of each input sequence.
> - $\mathrm{F}$ — the label of the Frobenius norm, in $\lVert \cdot \rVert_{\mathrm{F}}$.

## Remarks

- The problem is feasible when the dimension is at least $\max(T-1, n)$ for almost all datasets, where $T$ is the sequence length and $n$ the number of sequences (Theorem 1 of the source).
- The solution of (Att-SVM) has rank at most $n$ (Lemma 1 of the source), so the nuclear-norm problem (Att-SVM⋆) is convex without a rank constraint once the factorization is at least as wide as the dimension.