---
type: assumption
axis: architecture
summary: "The residual weight of a message-passing network is at least its aggregation weight, a condition used in the proof of the commute-time bound but not listed among the theorem's hypotheses."
source: "[[digiovanni2023oversquashing]]"
locator: "Proof of Theorem 5.5"
review: draft
---

In a [[ReLU message-passing network with residual connections|ReLU message-passing network with residual connections]], the residual weight $c_{\mathrm{r}}$ and the aggregation weight $c_{\mathrm{a}}$ satisfy $c_{\mathrm{r}} \ge c_{\mathrm{a}}$. The source invokes this condition in the proof of the commute-time bound, where together with non-bipartiteness it makes the message-passing matrix positive definite, but the condition is not listed among the hypotheses of Theorem 5.5 itself.

```quote
we note an important fact: since, by assumption, $c_{\mathsf{r}}\geq c_{\mathsf{a}}$ and $\lambda_{n-1}<2$, whenever $\mathsf{G}$ is not bipartite, we derive that $\boldsymbol{\mathsf{S}}_{\mathsf{r},\mathsf{a}}$ is a positive definite operator.
```

## Remarks

The source writes the condition as `c_{\mathsf{r}}\geq c_{\mathsf{a}}` and says it holds "by assumption" (line 1258), although the theorem statement at lines 321-322 only assumes positive weights and its spectral-norm condition. This note records the condition separately so that the commute-time result does not claim more than the proof established.
