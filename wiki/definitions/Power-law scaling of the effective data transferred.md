---
type: definition
kind: property
summary: The effective data transferred obeys a power law in the number of parameters and in the size of the fine-tuning set.
source: "[[hernandez2021scaling]]"
locator: "Eq. (1.1)"
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

The [[Effective data transferred|effective data transferred]] obeys a **power law** in the number of non-embedding parameters $N$ and in the size $D_{\mathrm{F}}$ of the fine-tuning set when there are constants $c_{\mathrm{T}} > 0$, $\alpha > 0$ and $\beta > 0$ such that

$$D_{\mathrm{T}} = c_{\mathrm{T}}\, N^{\beta}\, D_{\mathrm{F}}^{\alpha}$$

over a range of $N$ and $D_{\mathrm{F}}$. On logarithmic axes the effective data is then a plane with slopes $\beta$ and $\alpha$, and the exponent $\alpha$ measures how close the two distributions are: a smaller $\alpha$ means that the benefit of pretraining diminishes as the fine-tuning set approaches the high-data regime.

> [!notation]
> - $c_{\mathrm{T}}$ — the prefactor of the transfer law.
> - $N$ — the number of non-embedding parameters: the number of model parameters excluding the vocabulary and positional embeddings.
> - $\alpha$ — the exponent of the fine-tuning set in the transfer law.
> - $\beta$ — the exponent of the number of parameters in the transfer law.

```quote
We find that the effective data transferred is described well in the low data regime by a power-law of parameter count and fine-tuning dataset size.
```

## Remarks

- The paper writes the prefactor as `k` and the number of parameters as `N`; this note writes $c_{\mathrm{T}}$ and keeps $N$, the number of non-embedding parameters, because the wiki uses $k$ for an index and $p$ for the number of trainable parameters, which would count the embeddings the source leaves out.
- The paper offers an interpretation of the exponents: $\beta$ appears to depend only on the architecture and the target distribution, and $\alpha$ is read as a measure of the directed proximity of the two distributions (Section 1.1). Both readings are hypotheses of the paper, not consequences of the fit.
