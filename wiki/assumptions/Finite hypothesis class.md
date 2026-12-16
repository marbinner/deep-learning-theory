---
type: assumption
summary: The hypothesis class contains finitely many functions.
axis: architecture
source: "[[buzu2024uniform]]"
locator: "Appendix B.1, Theorem B.1"
review: draft
---

The hypothesis class $\mathcal{F}$ is finite.

```quote
Let $\mathcal{H}$ be a finite hypothesis class.
Let $\delta\in\left(0,1\right)$ and $\varepsilon>0$ and let $N$ be an integer that satisfies

$\displaystyle N\geq\frac{\log\left({\left\lvert{\mathcal{H}}\right\rvert}/\delta\right)}{\varepsilon}\,.$
```

## Remarks

- The source's finite-class bound is stated for a finite hypothesis class, and its neural-network applications obtain finiteness from fixed width, depth and quantized parameters (Appendix B.1).
