---
type: result
summary: The attention entropy of any row of an attention map is at least a bound that decreases exponentially fast in the product of the spectral norms of the query-key product and of the input Gram matrix.
rigor: proved
kind: theorem
provenance: published
source: "[[zhai2023stabilizing]]"
locator: "Theorem 3.1"
assumes: ["[[Attention map]]"]
uses: ["[[Attention entropy]]"]
quantity: ["[[Attention entropy]]"]
about: ["[[Training dynamics of attention]]", "[[Collapse of attention entropy]]"]
architectures: ["[[Transformers]]"]
independent-of: [data, target, initialization, objective, algorithm, regime]
review: draft
---

Let $A$ be the [[attention map]] of a self-attention layer with $T$ keys, and let $\Xi$ be the matrix whose rows are the input token vectors of its sequence. Let $s$ be the spectral norm of the product of the key and query matrices of the layer, $\varsigma$ the spectral norm of the Gram matrix of the input sequence, and

$$\beta=\exp\left(-s \varsigma\sqrt{\frac{T}{T-1}}\right).$$

Then the [[attention entropy]] of every row $i$ obeys

$$\mathrm{H}(A_i)\ge \log\left(1+(T-1)\beta\right)+\frac{s \varsigma\sqrt{T(T-1)}\,\beta}{1+(T-1)\beta},$$

and there are inputs and weights for which the bound is attained. Hence, for large $s$ and $T$, the smallest attainable entropy behaves like $\Omega(T s\,\mathrm{e}^{-s \varsigma})$, decreasing exponentially fast in the product $s \varsigma$ of the two spectral norms.

```quote
#### Theorem 3.1 (Attention entropy lower bound) .

Let
$\sigma=\|W_{K}W_{Q}^{\top}\|_{2}$,
$\sigma_{x}=\|XX^{\top}\|_{2}$,
$\bm{\sigma}=\sigma\sigma_{x}$ and
$\beta=\exp\left(-\bm{\sigma}\sqrt{\tfrac{T}{T-1}}\right)$.
Then it holds that:

$\displaystyle\text{Ent}(A_{i})$
$\displaystyle\geq\log\left(1+(T-1)\,\beta\right)+\frac{\bm{\sigma}\sqrt{T(T-1)}\,\beta}{1+(T-1)\,\beta}.$

(1)

Moreover, there exist inputs $X$ and weights $W_{K},W_{Q}$ for which the lower bound in Equation 1 is tight.
```

```figure
id: attention-entropy-lower-bound
title: Smallest attainable attention entropy against the product *s*·*ς* of the two spectral norms
about: The lower bound of Theorem 3.1 of Zhai, Likhomanenko, Littwin, Busbridge, Ramapuram, Zhang, Gu and Susskind (2023), Stabilizing Transformer Training by Preventing Attention Entropy Collapse: with β = exp(−sς √(T/(T−1))), the attention entropy of every row is at least log(1 + (T−1)β) + sς √(T(T−1)) β / (1 + (T−1)β), and the bound is attained. It is drawn against sς from 0 to 6, for the number of keys T set by the control (default 8); no simulation.
x: product of spectral norms *s*·*ς* | 0 .. 6
y: minimum attention entropy | 0 .. 3
control: t | number of keys *T* | 2, 4, 8, 16 | 8
let: beta = exp(-x * sqrt(t / (t - 1)))
series: lower bound | ln(1 + (t - 1) * beta) + x * sqrt(t * (t - 1)) * beta / (1 + (t - 1) * beta)
```

> [!notation]
> - $T$ — the length of the sequence: its number of tokens.
> - $\Xi$ — the matrix whose rows are the input token vectors of the sequence, in $\mathbb{R}^{T\times d}$; the source writes it `X`.
> - $s$ — the spectral norm of the product of the key and query matrices of the layer; the source writes it `sigma`.
> - $\varsigma$ — the spectral norm of the Gram matrix of the input sequence, $\lVert \Xi\Xi^\top\rVert_2$; the source writes it `sigma_x`.
> - $\beta$ — the exponential of $-s \varsigma$ times the square root of $T/(T-1)$.

## Proof

In the source, in its Appendix A. The proof bounds the Euclidean norm of the row of attention logits by the product of the two spectral norms, minimizes the entropy over that ball, and finds the minimum at a logit vector with one positive and $T-1$ equal negative entries; the bound is tight for some inputs and weights.

## Remarks

- The theorem is a statement about one attention layer with fixed weights and inputs. It does not say that the spectral norm grows during training, so it does not by itself say that attention entropy falls; it says how low the entropy can go for a given spectral norm.
- The bound is written for the entropy of one row; the average over rows obeys the same bound, since every row does.
- The source writes the product of the two spectral norms as a single bold symbol, `\bm{\sigma}`; here it is the product $s \varsigma$, without a symbol of its own. It writes the key and query matrices as `W_K` and `W_Q`.
- The result holds for every data distribution, target, initialization, loss, optimizer and size; the only structure it uses is that of the row-wise softmax of a self-attention layer, which the source assumes where it sets the layer up ("we assume self-attention for simplicity of presentation", Section 3.1).