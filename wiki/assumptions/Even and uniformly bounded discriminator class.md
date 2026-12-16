---
type: assumption
summary: The discriminator class is symmetric under negation and every discriminator has sup norm at most a constant Delta.
axis: architecture
source: "[[zhang2017discrimination]]"
locator: "Theorem 3.1"
review: draft
---

The discriminator class $\mathcal{F}$ is even, so that $f \in \mathcal{F}$ implies $-f \in \mathcal{F}$, and all its functions are uniformly bounded by $\Delta$: $\lVert f \rVert_\infty \le \Delta$ for every $f \in \mathcal{F}$.

```quote
Assume that the discriminator set ${\mathcal{F}}$ is even, i.e., $f\in{\mathcal{F}}$ implies $-f\in{\mathcal{F}}$, and that all discriminators are bounded by $\Delta$, i.e., $\|f\|_{\infty}\leq\Delta$ for any $f\in{\mathcal{F}}$.
```

> [!notation]
> - $\Delta$ — the uniform bound on the absolute value of every discriminator.

## Remarks

- The evenness of the class makes the signed moment difference $d_{\mathcal{F}}$ non-negative and equal to its version with an absolute value.
- The bound $\Delta$ is on the output of all discriminators on the input space; the source uses the same letter as the bound on the measuring function in [[arora2017generalization]], but the two are conditions on different papers' setups.
