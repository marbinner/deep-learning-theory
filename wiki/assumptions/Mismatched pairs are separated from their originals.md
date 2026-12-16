---
type: assumption
summary: The response of a mismatched record differs from its original response by at least a gap, and the responses are bounded in spread.
axis: data
source: "[[mazumder2022linear]]"
locator: "Assumption 3.1(1)"
review: draft
---

The responses $y_i$ are bounded in spread, $\max_{i,j}|y_i - y_j| \leq U$ for some constant $U > 0$, and the response of a record that has been mismatched is not too close to its original value: for every $i$ in the support of the true permutation $P^\star$, $|(P^\star y)_i - y_i| \geq \delta$ for some constant $\delta > 0$.

> [!notation]
> - $U$ — a bound on the spread of the responses: $\max_{i,j}|y_i - y_j| \leq U$.
> - $\delta$ — the separation gap: the response of a mismatched record differs from its original response by at least $\delta$. The source writes it `L`.
> - $P^\star$ — the unknown permutation matrix that gives the observed order of the responses.
> - $\rho$ — the search width of the local search: the bound on the number of mismatches it assumes. The source writes it `R`.

```quote
Note that the lower bound in Assumption 3.1 (1) states that the $y$-value for a record that has been mismatched is not too close to its original value (before mismatch).
```

## Remarks

- The lower bound states that the response of a mismatched record is not too close to its original value before the mismatch: a separation of size $\delta$ between the two. The source notes that this is what makes the mismatch detectable, and that the constant in the search width $\rho$ depends on $U^2/\delta^2$ (Section 3.1).
- This is a property of the values $y_i$, not of the category structure of the data. The wiki's reading is that when a mismatched pair shares its coarse category — the two records belong to the same class though not to the same unit — the two responses are similar, so the separation $\delta$ is what the shared category removes and the assumption fails in that setting; the source does not consider that setting.
- The assumption is stated for the mismatched records only; matched records may have any responses within the spread $U$.