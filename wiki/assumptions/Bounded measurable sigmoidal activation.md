---
type: assumption
summary: The activation is bounded and measurable, with limit zero at minus infinity and limit one at plus infinity.
axis: architecture
source: "[[mukerjee2026approximation]]"
locator: "Definition 2.1"
review: draft
---

The activation $\varphi$ is a bounded measurable function of one real variable with limit $0$ as its argument tends to $-\infty$ and limit $1$ as it tends to $+\infty$. The values at the two ends are fixed to $0$ and $1$; this is the convention of the survey, and a sigmoid with other finite limits is brought to this form by an affine change of its output.

```quote
Definition 2.1 (Sigmoidal function) . A bounded measurable function $\sigma:\mathbb{R}\to\mathbb{R}$ is called sigmoidal if

$$\lim_{t\to-\infty}\sigma(t)=0\quad\text{and}\quad\lim_{t\to+\infty}\sigma(t)=1.$$
```

## Remarks

- The definition does not require continuity, monotonicity or a particular shape between the two limits.
- [[Continuous sigmoidal activation]] is the stronger condition used by the classical sigmoidal theorem; it implies this one, apart from the normalization of the two limits.
