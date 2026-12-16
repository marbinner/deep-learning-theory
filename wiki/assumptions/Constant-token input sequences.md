---
type: assumption
summary: Each input sequence repeats a single token in every position, and different training sequences carry different tokens.
axis: data
source: "[[kajitsuka2025optimal]]"
locator: "Theorem 4.2"
review: draft
---

Each input sequence consists of copies of one token: all tokens in the sequence are equal, and the tokens of different training sequences are distinct.

```quote
Suppose a Transformer $\mathcal{N}:\mathbb{R}^{d\times n}\to\mathbb{R}^{n}$ defined by eq. 4 can shatter a set of $N$ distinct input sequences ${\bm{X}}^{(1)},\dots,{\bm{X}}^{(N)}\in\mathbb{R}^{d\times n}$ with $X^{(i)}_{:,k}=X^{(i)}_{:,1}$ for any $i\in[N]$ and $k\in[n]$
```

## Remarks

- This is the family of sequences on which the source proves its parameter lower bound for next-token memorization (Theorem 4.2); it removes attention's ability to use different tokens inside an example to distinguish it.
- The condition restricts the data; the theorem that uses it allows any assignment of binary labels to the sequences.
