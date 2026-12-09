---
type: assumption
summary: The widths of all hidden layers tend to infinity while the input dimension, the output dimension and the number of training samples stay fixed.
axis: regime
source: "[[jacot2018neural]]"
locator: "Theorem 1"
frameworks: ["[[Infinite-width limits]]"]
review: draft
---

The widths $m_1, \dots, m_{L-1}$ of the hidden layers tend to infinity, with the input dimension $m_0 = d$, the output dimension and the number $n$ of training samples held fixed.

## Remarks

- [[jacot2018neural]] takes the limit sequentially, $m_1 \to \infty$ and then $m_2 \to \infty$ and so on (Appendix A); [[arora2019exact]] needs only the smallest hidden width to be large (Theorem 3.1), and [[lee2019wide]] takes all hidden widths equal and lets the common width grow.
- The limit is a statement about the kernel and the training dynamics, not about a network of finite width.
