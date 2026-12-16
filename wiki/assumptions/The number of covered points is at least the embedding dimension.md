---
type: assumption
summary: The linear covering bound of Lemma 3.6 is applied to at least as many points as the embedding dimension.
axis: regime
source: "[[trauger2023sequence]]"
locator: "Lemma 3.6"
review: draft
---

The number $N$ of points of the linear function class on which the covering number is taken is at least the embedding dimension $d$:

$$N\ge d.$$

In the multi-layer covering argument of [[trauger2023sequence]], these points are the token inputs from the $n$ sequences, so the condition is that $n$ times the sequence length is at least $d$.

```quote
Let $N\geq d$, $\mathcal{W}=\{W\in\mathbb{R}^{k\times d}\mid\left\lVert W\right\rVert_{1,1}\leq B_{w}\}$, $\mathcal{F}=\{x\rightarrow Wx\mid W\in\mathcal{W}\}$, and let our inputs $x\in\mathbb{R}^{d}$ have the restriction $\left\lVert x\right\rVert_{2}\leq B_{x}$.
```

> [!notation]
> - $N$ — the number of points on which the covering number of the linear class is taken; the source writes `N`.

## Remarks

- The source defines the covering number on a finite list of inputs and writes $N$ for the number of points in Lemma 3.6; in the multi-layer proof it covers the function classes on the token inputs of the $m$ sequences (Appendix E).
- This is the condition used when [[A multi-layer transformer has a covering number independent of sequence length]] applies Lemma 3.6. The pair $n>d$ and $n>\log(2d)$ in [[Sample size exceeds embedding dimension and its logarithm]] is the condition stated in the single-layer Theorem 4.1 of [[trauger2023sequence]], where the logarithmic inequality chooses the scale in Dudley's entropy integral.
