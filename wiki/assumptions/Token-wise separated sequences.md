---
type: assumption
summary: Every token of every input sequence has norm at most r, and any two tokens that are not equal are at least delta apart.
axis: data
source: "[[kajitsuka2025optimal]]"
locator: "Assumption 4.1"
review: draft
---

The input sequences are **token-wise $(r,\delta)$-separated** for some $r>0$ and $\delta>0$: every token of every sequence has Euclidean norm at most $r$, and any two tokens (from the same or different sequences) are either equal or at Euclidean distance at least $\delta$ apart.

```quote
Let ${\bm{X}}^{(1)},\dots,{\bm{X}}^{(N)}\in\mathbb{R}^{d\times n}$ be $N$ input sequences, each of which consists of $n$ word vectors with its dimension $d$.
Then, we say that ${\bm{X}}^{(1)},\dots,{\bm{X}}^{(N)}$ are token-wise $\mathbf{(r,\bm{\delta})}$-separated for some $r,\delta>0$ if the following two conditions are satisfied:
[...]
for every $i\in[N]$ and $k\in[n]$, $\|{\bm{X}}^{(i)}_{:,k}\|_{2}\leq r$ holds.
[...]
for every $i,j\in[N]$ and $k,l\in[n]$, either ${\bm{X}}^{(i)}_{:,k}={\bm{X}}^{(j)}_{:,l}$ or $\|{\bm{X}}^{(i)}_{:,k}-{\bm{X}}^{(j)}_{:,l}\|_{2}\geq\delta$ holds.
```

> [!notation]
> - $r$ — the bound on the Euclidean norm of each token; a positive number, at least one in the theorem that uses this condition.
> - $\delta$ — the minimum Euclidean distance between two non-equal tokens; a positive number at most one in the theorem that uses this condition.
> - $T$ — the length of an input sequence: the context length of one input example; the source writes it `n`.

## Remarks

- Theorem 4.1 of the source adds the restrictions $r\ge 1$ and $0<\delta\le 1$ to this assumption (line 321 of the paper); the theorem note records them with the result.
- The condition says that tokens take at most a bounded number of well-separated values up to scale; it is a condition on the token values, not on their order. Tokens with the same value may occur in different sequences and at different positions.
- The source writes `n` for the sequence length and `N` for the number of sequences; this wiki writes $T$ for the sequence length and $n$ for the number of training examples.
