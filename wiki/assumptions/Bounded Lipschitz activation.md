---
type: assumption
summary: The activation is bounded and Lipschitz, as the arctangent and the sigmoid are and the ReLU is not.
axis: architecture
source: "[[ferbach2024proving]]"
locator: "Assumption 1"
review: draft
---

The activation $\varphi$ is bounded, and it is Lipschitz: $\lvert \varphi(z) - \varphi(z') \rvert \le C \lvert z - z' \rvert$ for some constant $C$ and all real $z$ and $z'$.

> [!notation]
> - $C$ — the Lipschitz constant of the activation.
> - $z, z'$ — real arguments of the activation.

```quote
The non-linearity $\sigma$ is bounded Lipschitz and the data distribution has a bounded support.
```

## Remarks

- The source writes the activation as `σ`; this wiki writes $\varphi$.
- It is the standard condition of the mean-field analyses that the source builds on. The source names the arctangent and the sigmoid as examples, and notes that the condition excludes the [[ReLU]], which is not bounded: "Bounded non-linearity include arctan and sigmoid but excludes ReLU." It adds that the condition can be relaxed to an activation that stays small on a large enough compact set (its Appendix C).
