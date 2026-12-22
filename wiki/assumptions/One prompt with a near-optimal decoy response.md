---
type: assumption
summary: "There is one prompt; one response earns 1, a second one earns 1 less three times the accuracy asked for, and all others earn 0."
axis: [data, target]
source: "[[huang2026theory]]"
locator: "Appendix C.2"
review: draft
---

Fix an accuracy $\varepsilon \in (0, 1/64]$. There is a single prompt, so the policy is one distribution over the responses $z = 1, \dots, k+2$ with $k = \lceil 1/\varepsilon \rceil$. The rewards are fixed numbers, known without noise:

$$r(1) = 1, \qquad r(2) = 1 - 3\varepsilon, \qquad r(z) = 0 \ \text{ for } z \ge 3.$$

Response $1$ is the best response. Response $2$ is the **decoy**: it earns almost as much.

```quote
Fix $\varepsilon\in(0,\frac{1}{64}]$ and consider a single-prompt bandit with response set $\mathcal{Y}=[m+2]$, where $m=\lceil 1/\varepsilon\rceil$ is the number of zero-reward responses. The rewards are
```

> [!notation]
> - $\varepsilon$ — the accuracy: how far below the highest expected reward the policy may stay.
> - $z$ — a complete response to the prompt; the source writes it `y`.
> - $r(z)$ — the reward of the response $z$ to the one prompt.

## Remarks

- The example is constructed for a lower bound. It is not a model of a language task.
- A policy that always gives the decoy earns $1 - 3\varepsilon$, so the accuracy asked for is a third of what such a policy gives up.
- The reward is graded. The example has no counterpart in which each response either passes or fails, because there the decoy would count as a best response or as a failure.
- The source writes $k$ as `m`, which is the width in this wiki. "Decoy" is this wiki's word for response $2$.
