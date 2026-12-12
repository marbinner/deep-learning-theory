---
type: definition
kind: quantity
summary: The number of training tokens per parameter, the ratio of the training set size to the parameter count, which fixes how far past the compute-optimal point a model is trained.
source: "[[gadre2024language]]"
locator: "Section 2.1"
review: draft
---

The **token multiplier** $M$ of a training run is the ratio of the number of training tokens $n$ to the number of parameters $p$,

$$M = \frac{n}{p},$$

the tokens per parameter. It fixes how far past the compute-optimal allocation a run is: [[Compute-optimal allocation scales parameters and data equally]] implies that at equal scaling of parameters and data there is one compute-optimal multiplier $M^\star$ per training distribution, and a run with $M > M^\star$ is [[Overtraining small models|overtrained]]. At a fixed training compute $C_{\mathrm{train}} = 6\,p\,n$ the parameter count falls as $M$ grows, $p = \sqrt{C_{\mathrm{train}}/(6M)}$, so raising the multiplier at fixed compute trades parameters for tokens. The source writes it `M` and defines it the same way.

> [!notation]
> - $M$ — the token multiplier: the number of training tokens per parameter, $M = n/p$.
> - $C_{\mathrm{train}}$ — the training compute, in FLOPs: the $6\,p\,n$ of a training run.

```quote
We define a token multiplier $M=D/N$ as the ratio of training tokens to model parameters for notational convenience. $M$ allows us to consider fixed relationships between $D$ and $N$ even as a model gets bigger (i.e., as $N$ becomes larger). [...] Assuming equal scaling, there is a fixed compute-optimal token multiplier $M^{*}=D^{*}/N^{*}$ per training distribution.
```

## Remarks

- The source's `N` and `D` are this wiki's $p$ and $n$: the number of parameters and the number of training tokens. Its compute `C = 6ND` is this wiki's $C_{\mathrm{train}} = 6pn$.
- The token multiplier is a property of a run, not of a model family: two runs of the same size at different multipliers are different points of the scaling landscape, which is what makes it the variable in which overtraining is parameterized.
- [[Compute-optimal allocation scales parameters and data equally]] says that the optimal parameter count and token count grow with the same exponent of the compute, so $M^\star$ is constant along the compute-optimal frontier of that fit; the source notes that multipliers other than 20 — such as 10, 40 and 80 — all lie near the frontier of its own runs, so the optimal multiplier may lie in a range rather than take a single value ([[Overtraining leaves the exponent of the compute scaling unchanged]], Section 4 of the source).
- The source trains models at multipliers from 5 to 640, covering Chinchilla 70B at $M = 20$ and LLaMA-2 7B at $M \approx 290$ (Sections 2.1 and 5).