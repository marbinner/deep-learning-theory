---
type: assumption
summary: Two features form a hierarchy in which the child fires only when the parent fires, so the probability that the child is active and the parent is not is zero.
axis: data
source: "[[chanin2024absorption]]"
locator: "Appendix A.2, H2"
review: draft
---

Feature 2 is a child of feature 1: it fires only when feature 1 fires. With $q_{11}$ the probability that both are active, $q_{10}$ that only the parent is, $q_{01}$ that only the child is and $q_{00}$ that neither is, the hierarchy is the condition $q_{01} = 0$.

```quote
We focus on two features $f_{1},f_{2}\in\mathcal{F}$ with a hierarchy $f_{2}\subset f_{1}$. This implies that if $f_{2}$ is present in a datapoint, $f_{1}$ must also be present. [...] $p(\neg f_{1},f_{2})=p_{01}$: Probability of $f_{2}$ occurring without $f_{1}$. By the hierarchy assumption, $p_{01}=0$.
```

> [!notation]
> - $q_{11}$ — the probability that the parent and the child are both active.
> - $q_{10}$ — the probability that only the parent is active.
> - $q_{01}$ — the probability that only the child is active.
> - $q_{00}$ — the probability that neither is active.

## Remarks

The source writes these probabilities as `p_{11}`, `p_{10}`, `p_{01}` and `p_{00}`; this page writes $q_{11}$, $q_{10}$, $q_{01}$ and $q_{00}$ because $p$ is the number of trainable parameters. The source also assumes $p_{11}+p_{10}+p_{00}=1$, which this page leaves implicit in the definition of the four probabilities.

The hierarchy is what the source calls a hierarchical feature pair: the child's firing set is contained in the parent's. Its example is the features "short" and "starts with S", where every token that is "short" starts with S but not every token that starts with S is "short".
