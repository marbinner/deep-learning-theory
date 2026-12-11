---
type: definition
kind: quantity
summary: The expected loss of a predictor on test examples drawn from the same distribution as the training data.
source: "[[kumar2022fine]]"
locator: "Section 2, Eq. (2.1)"
review: draft
---

For a predictor $f$ and a loss $\ell$, the **in-distribution risk** is

$$R_{\mathrm{id}}(f)=\mathbb{E}_{(x,y)\sim\mathcal{D}_{\mathrm{id}}}\left[\ell(f(x),y)\right],$$

where $\mathcal{D}_{\mathrm{id}}$ is the distribution that the training data were drawn from, and the expectation is over a fresh test example.

```quote
We evaluate predictors on their standard “in-distribution” (ID) performance $L_{\mathsf{id}}$ on new test samples drawn from $P_{\mathsf{id}}$ that the training data is also sampled from.
```

> [!notation]
> - $R_{\mathrm{id}}(f)$ — the in-distribution risk of the predictor $f$.
> - $\mathcal{D}_{\mathrm{id}}$ — the in-distribution distribution.

## Remarks

- The source writes the risk as `L_id` and the distribution as `P_id`. This note writes $R_{\mathrm{id}}$ and $\mathcal{D}_{\mathrm{id}}$, following the wiki's $R$ for a risk and $\mathcal{D}$ for a distribution.
- The out-of-distribution risk is the same quantity over a different distribution; it has its own note, [[Out-of-distribution risk]].