---
type: definition
kind: object
summary: "Problems whose candidate solutions can be scored as right or wrong, so that a success rate is the fraction of problems solved."
axis: target
source: "[[brown2024large]]"
locator: "Section 2"
review: draft
---

**Pass-fail problems** are problems for which a candidate solution can be scored as right or wrong, such as a mathematics problem with a checkable final answer or a programming problem with unit tests. On a set of such problems the success rate is the fraction of the problems that a procedure solves, and every quantity that counts solved problems is defined against such a check.

```quote
We focus on pass-fail tasks where a candidate solution can be scored as right or wrong. The primary metric of interest for these tasks is the success rate: the fraction of problems that we are able to solve.
```

## Remarks

- The check decides what counts as correct, and it need not be a proof: a final answer, a set of unit tests and a proof checker are all checks, and the paper reports them as such ([[brown2024large]], Section 2).
- A check can be wrong in both directions. The paper reports test suites that fail on a correct solution and pass an incorrect one, and one problem of GSM8K whose recorded ground truth is wrong ([[brown2024large]], Sections 4.2 and Appendix E).
- This note defines the kind of task, not the benchmark it is instantiated on. Which problems are in the set is a further condition on the data.
