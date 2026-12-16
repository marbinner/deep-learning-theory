---
type: assumption
summary: The experiments of the MARS paper use MARS-approx, the approximation to MARS that takes the older gradient of the difference from the previous step's batch, as the default configuration.
axis: algorithm
source: "[[yuan2024mars]]"
locator: "Section 4, footnote 2; Remark 3.3"
review: draft
---

The empirical comparisons of [[yuan2024mars]] use **MARS-approx** as the default configuration of the MARS method of [[MARS optimizer|MARS]], except for Appendices E.2 and E.4. MARS-approx replaces the older gradient in the scaled correction of the gradient by the gradient computed at the previous step's own batch, rather than recomputing it on the current batch.

```quote
For the sake of training efficiency, we use MARS-approx for the experiments as the default configuration, except for Appendices E.2 and E.4. Discussion of the difference in performance between MARS-exact and MARS-approx is in Appendix E.2.,
```

## Remarks

- The source states that its convergence analysis is for Algorithm 2, MARS-AdamW, and that MARS and MARS-approx differ in their updates (Section 3.2.1 and Appendix B.2, Theorem B.6; Remark 3.3).
