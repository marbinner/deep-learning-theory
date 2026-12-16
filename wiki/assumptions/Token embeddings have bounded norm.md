---
type: assumption
summary: Every token embedding of every input sequence has Euclidean norm at most a common bound rho.
axis: data
source: "[[edelman2022inductive]]"
locator: "Section 4"
review: draft
---

For every input sequence $(\xi_1,\dots,\xi_T)$ that the model reads, each token embedding $\xi_t\in\mathbb{R}^d$ satisfies

$$\lVert\xi_t\rVert_2\le\varrho\qquad\text{for all }t\in[T],$$

for a constant $\varrho>0$. The bound is on each token separately: nothing is assumed about the order of the tokens or about their distribution, and the Euclidean norm of the whole sequence $\bigl(\sum_{t\in[T]}\lVert\xi_t\rVert_2^2\bigr)^{1/2}$ may grow as $\sqrt{T}\varrho$.

```quote
Throughout this section, assume that $\|x_{t}\|_{2}\leq B_{X}$ for all $t\in[T]$ (i.e. $\|X\|_{2,\infty}\leq B_{X}$). Note that this allows for the Frobenius norm $\|X\|_{F}$ to scale with $\sqrt{T}$. The key challenge throughout our analysis is to avoid incurring factors of norms which take a sum over the $t$ dimension, by constructing covers appropriately.
```

> [!notation]
> - $\varrho$ — the upper bound on the Euclidean norm of each token embedding; the source writes `B_X`.
> - $T$ — the number of tokens in one input sequence.
> - $\xi_t$ — the embedding of token $t$, a vector in $\mathbb{R}^d$; the source writes it `x_t`.

## Remarks

- The source writes the input of the section as the matrix `X` in $\mathbb{R}^{T\times d}$ with rows `x_t^	op`, and states the condition as $\lVert X\rVert_{2,\infty}\le B_X$. This note writes the sequence as $\xi_1,\dots,\xi_T$ because $X$ is the matrix of training inputs in this wiki, and writes the bound $\varrho$ because $B$ is the batch size.
- The source explicitly notes that the Frobenius norm of $X$ can scale with $\sqrt{T}$, which is why the row-wise bound is the relevant condition and why the capacity bounds can avoid a spurious factor of $T$.
- The single-layer and multi-layer bounds of [[trauger2023sequence]] assume the analogous per-token bound on $\lVert\xi_t\rVert_2$ (Sections 4.1 and 4.3); [[A single-layer transformer has a Rademacher complexity independent of sequence length]] and [[A multi-layer transformer has a covering number independent of sequence length]] use this note for it.
