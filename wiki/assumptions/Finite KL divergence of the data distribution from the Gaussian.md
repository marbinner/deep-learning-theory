---
type: assumption
summary: The data distribution has a finite KL divergence from the standard Gaussian.
axis: data
source: "[[chen2023sampling]]"
locator: "Section 1.1"
review: draft
---

The data distribution has a finite KL divergence from the standard Gaussian $\mathcal{N}(0, I_d)$. The divergence is what the sampler's initialization costs: the reverse process should start at the data distribution noised for the final time, and it starts at the standard Gaussian instead.

```quote
The data distribution $q$ has finite KL divergence w.r.t. the standard Gaussian.
We note that all of these assumptions are either standard or, in the case of A2, far weaker than what is needed in prior work.
```

## Remarks

- The source states this as its third assumption in the introduction and does not number it again in Section 3, where the bound carries the divergence as the factor of the initialization term. The numbering differs between the two places: the assumption numbered 3 in Section 3 is the accuracy of the score estimate, which is [[L2-accurate score estimate]] here.
- The divergence is infinite for a data distribution that is not absolutely continuous with respect to the Gaussian, such as one supported on a lower-dimensional set, and the source then turns to a distribution of bounded support instead (Section 3.2).
- A distribution with a finite second moment need not have a finite divergence from the Gaussian.