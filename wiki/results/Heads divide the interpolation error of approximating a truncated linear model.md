---
type: result
summary: "A single-layer J-head self-attention with a linear transformation approximates N truncated linear models token-wise, and its interpolation error falls as (b-a)/((N-2)J): heads divide the error."
rigor: proved
kind: theorem
provenance: published
source: "[[hu2025universal]]"
locator: "Theorem 3.2"
assumes: ["[[Single-layer self-attention with a token-wise linear transformation]]"]
independent-of: [data, initialization, objective, algorithm]
models: []
architectures: ["[[Transformers]]"]
about: ["[[Expressivity of transformers]]"]
review: draft
---

Fix real numbers $a_{0}<b_{0}$ and the truncation operator $\mathrm{Range}_{[a_{0},b_{0}]}(\cdot)$ of [[hu2025universal]]'s Definition 3.1 — a linear function clipped at two levels, a generalized ReLU — and for each token $i\in[N]$ a truncated linear model $\mathrm{Range}_{[a_{0},b_{0}]}(w_{i}^{\top}x_{i}+t_{i})$. Let the precision parameter $\mathrm{pts}>N$ split the output range $[a_{0},b_{0}]$ into $\mathrm{pts}$ segments with interpolation points, let the softmax error be $\varepsilon_{0}=O(1/\mathrm{pts})$ as the source's theorem requires, and let $J=\mathrm{pts}/(N-2)$. Then a single-layer $J$-head self-attention $\mathrm{Attn}^{J}$ with a linear transformation $A$ of the input tokens, their weights and biases and the interpolation points satisfies, for every token $i$, that its output at the row the interpolation index selects is within

$$\max\{|a_{0}|,|b_{0}|\}\cdot\varepsilon_{0}+\frac{b_{0}-a_{0}}{(N-2)J}$$

of the model's value: a finite-$\beta$ softmax error and an interpolation error. The interpolation error falls as $1/J$ in the number of heads — each head handles a fraction of the interpolation range, so the same $\mathrm{pts}$ is shared — and the source's Corollary 3.2.1 states the approximation error scales as $O(1/(NJ))$. The construction is a proof of expressive power: the attention layer selects the nearest interpolation point of each token's output, and the heads split the selection workload.

```quote
Whereas the single-head construction in Theorem 3.1 places all [...] interpolation points into one attention head [...] multi-head attention splits these [...] points across different heads. [...] Consequently, each head only needs to handle [...] of the total interpolation range, allowing for fewer effective points per head. [...] The approximation error scales as [...]
```

> [!notation]
> - $J$ — the number of heads of the layer; the source writes it `H`, which this wiki gives to the Hessian.
> - $N$ — the number of tokens, one per truncated linear model; the source writes it `n`, which this wiki gives to the number of training examples.
> - $\mathrm{pts}$ — the precision parameter: the number of interpolation points that split the output range $[a_{0},b_{0}]$; the source writes it `p`, which this wiki gives to the number of trainable parameters.
> - $a_{0}$, $b_{0}$ — the two clipping levels of the truncated linear model, $a_{0}<b_{0}$; the source writes them `a`, `b`, which this wiki gives to the batch size and a bound.
> - $\varepsilon_{0}$ — the softmax approximation error, made small by the inverse temperature $\beta$; the source writes it `\epsilon_{0}`.
> - $\beta$ — the inverse temperature of the softmax, larger for a smaller softmax error; the source writes it `\beta`.
> - $\mathrm{Range}$ — the truncation operator: a linear function clipped at two levels; the source writes it `{\rm Range}`.
> - $\mathrm{Attn}$ — the self-attention map of a layer, here with $J$ heads; the source writes it `{\rm Attn}`.
> - $A$ — the linear transformation applied to the input tokens before attention; the source writes it `A`.

## Proof

The source's proof sketch (Section 3.2) follows its Theorem 3.1 but distributes the interpolation workload: the $\mathrm{pts}$ interpolation points are split across the $J$ heads instead of placed in one head, so each head handles a fraction of the total interpolation range and needs fewer effective points per head to achieve the same overall error, while the global partition resolution — the same approximation error — is preserved.

## Remarks

- The result is a construction of representable functions, not a claim about trained models: the linear transformation $A$ places the interpolation points, weights and biases into the attention matrices.
- The bound is on the interpolation error of the construction; the softmax error $\max\{|a_{0}|,|b_{0}|\}\cdot\varepsilon_{0}$ is controlled by the inverse temperature $\beta$, which the source tunes to make the two errors arbitrarily small.
- The source's Theorem 3.1 is the single-head case: all $\mathrm{pts}$ interpolation points in one head, interpolation error $(b_{0}-a_{0})/\mathrm{pts}$ with $\mathrm{pts}>N$; the source quotes $O(1/N)$ as its headline single-head precision. The multi-head theorem trades heads for per-head complexity, determined by the size of the linear layer $A$.
- This is the head/precision tradeoff of the source's Section 3.2: more heads allow each head to focus on a smaller subset of interpolation points, reducing the partition size $\mathrm{pts}$ needed per head for the same overall error.