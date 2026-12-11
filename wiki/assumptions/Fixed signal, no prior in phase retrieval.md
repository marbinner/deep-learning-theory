---
type: assumption
summary: The signal of the phase retrieval problem is one fixed non-zero vector, not drawn from a prior, and the statement is about that vector and a dimension large enough for it.
axis: target
source: "[[wang2021taf]]"
locator: "Theorem 1; Section II, the paragraph before Eq. (4)"
models: ["[[Phase retrieval]]"]
review: draft
---

Under [[Phase retrieval (definition)|phase retrieval]], the signal $\theta^\star \in \mathbb{R}^d$ of truncated amplitude flow is an arbitrary fixed non-zero vector: it is not drawn from a prior over signals, and the statement is about that one vector rather than about a typical draw. The source says this twice: its Theorem 1 takes an arbitrary signal vector, and it fixes the signal once and for all before the iterations begin. Nothing is assumed of the vector beyond that it is non-zero: it need not be unit norm, need not be drawn from any distribution, and no direction of the input is favoured or avoided. The amplitude-based loss and the initialization of that result are stated for this signal, and the two thresholds of the page that are about a signal drawn uniformly from the sphere are not about it.

```quote
Let $\bm{x}\in\mathbb{R}^{n}$ be an arbitrary signal vector, and consider (noise-free) measurements [...] Henceforth, fixing $\bm{x}$ to be any solution of the given quadratic system (1), we always assume that $\phi\left({\bm{z}}\right)=0$; otherwise, ${\bm{z}}$ is replaced by ${\rm e}^{-j\phi\left({\bm{z}}\right)}{\bm{z}}$, but for simplicity of presentation, the constant phase adaptation term ${\rm e}^{-j\phi\left({\bm{z}}\right)}$ will be dropped whenever it is clear from the context.
```

## Remarks

- The source writes the signal `x` and the dimension `n`; this note writes them $\theta^\star$ and $d$, with the wiki's symbols. The source's measurements are noise-free, which is the noiseless half of [[Phase retrieval (definition)]].
- The condition is about the target: it says how the signal is given, not what the algorithm does with it. [[Signal uniform on the sphere]] and [[Product prior on the signal]] are the conditions of the two thresholds of this page, under which the signal is drawn; this one rules both out, and the result that holds under it is not a statement about the limit in which the dimension grows.
- The condition is weaker than a prior in one way and stronger in another: it assumes nothing about the distribution of the signal, but it also says nothing about which signals the statement covers beyond the one it names, so it does not give a bound that holds for most signals.
