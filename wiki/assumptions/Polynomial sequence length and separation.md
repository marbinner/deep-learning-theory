---
type: assumption
summary: The sequence length, the number of classes and the product of the token-norm bound with the inverse minimum token separation grow at most polynomially in the number of training examples.
axis: regime
source: "[[kajitsuka2025optimal]]"
locator: "Theorem 4.1"
review: draft
---

The sequence length, the number of classes and the product $r/\delta$ of the token-norm bound and the inverse minimum separation between distinct tokens are each at most polynomial in the number of training examples $n$: there is a constant $c$ such that each of them is $O(n^c)$ as $n\to\infty$.

```quote
Then, there exists a Transformer $\mathcal{N}:\mathbb{R}^{d\times n}\to\mathbb{R}^{n}$ with width $14$ and depth $\tilde{O}(\sqrt{N})$ that memorizes the dataset, that is, [...] holds for every $i\in[N]$, as long as $n,C,r\delta^{-1}=N^{O(1)}$ as $N\to\infty$.
```

> [!notation]
> - $T$ — the length of an input sequence: the context length of one input example; the source writes it `n`.
> - $c$ — the exponent in the polynomial growth bound: each quantity is $O(n^c)$ as $n\to\infty$.
> - $r$ — the bound on the Euclidean norm of each token; a positive number, at least one in the theorem that uses this condition.
> - $\delta$ — the minimum Euclidean distance between two non-equal tokens; a positive number at most one in the theorem that uses this condition.

## Remarks

- The source writes `n` for the sequence length, `C` for the number of classes, `r` and `delta` for the token norm bound and minimum separation, and `N` for the number of training examples. The wiki writes $n$ for the number of training examples and $T$ for the sequence length.
- This is a condition on how the sizes grow together, not on a single fixed size: it permits the sequence length to grow with the number of examples as long as it does so polynomially.
