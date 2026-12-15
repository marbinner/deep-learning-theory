---
type: definition
kind: procedure
summary: "Test-time scaling in which later computations depend on earlier ones, as in a long reasoning trace or a revision of a previous answer, rather than running independently."
axis: algorithm
source: "[[muennighoff2025s1]]"
locator: "Section 3.1"
review: draft
---

**Sequential test-time scaling** is scaling inference computation in a way in which later computations depend on earlier ones, such as extending a single reasoning trace or revising a previous answer. It is contrasted with parallel test-time scaling, in which the computations run independently, as in repeated sampling or majority voting.

```quote
We classify test-time scaling methods into 1) Sequential, where later computations depend on earlier ones (e.g., a long reasoning trace), and 2) Parallel, where computations run independently (e.g., majority voting) (Snell et al., 2024; Brown et al., 2024). We focus on sequential scaling as intuitively we believe it should scale better, since later computations can build on intermediate results, allowing for deeper reasoning and iterative refinement. We propose new sequential scaling methods and ways to benchmark them.
```

## Remarks

- The paper's sequential method is [[Budget forcing]], and its parallel comparisons include [[Majority voting]] over independently generated solutions ([[muennighoff2025s1]], Sections 3.1, 4.2 and 6.2).
- Sequential revisions of a language model on previous attempts are a sequential method in this sense ([[snell2024scaling]], Section 6).
- The distinction concerns dependence between computations, not the number of tokens or samples: a long single reasoning trace and a sequence of revisions are sequential, while independent samples combined by a selection rule are parallel.
