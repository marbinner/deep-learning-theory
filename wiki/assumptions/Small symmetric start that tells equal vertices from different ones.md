---
type: assumption
axis: initialization
summary: The search layer starts at small relabelling-symmetric weights. Two of the four matrices start constant, and the other two start with a larger value on the diagonal than off it.
source: "[[ma2026transformers]]"
locator: "Section 4, Eq. (16) and Theorem 4.2"
implies: ["[[Start in the relabelling-symmetric weights of the search layer]]"]
review: draft
---

Training of the [[Two-head linear attention search layer on a fixed copy layer|two-head search layer]] starts from two numbers $0<c_{\mathrm{off}}<c_{\mathrm{on}}$. All entries of $A_{\mathrm{seen}}$ and of $M_{\mathrm{dep}}$ are $c_{\mathrm{on}}$. The matrices $A_{\mathrm{edge}}$ and $M_{\mathrm{arr}}$ have $c_{\mathrm{on}}$ on the diagonal and $c_{\mathrm{off}}$ off it. The start is small: $c_{\mathrm{on}}\le c_\star N^{-2}$, where $c_\star>0$ depends only on the number of children $D$ in the training graph.

```quote
We initialize in ${\mathcal{F}}$, with the off-diagonal entries of ${\bm{A}}_{2}$ and ${\bm{B}}_{1}$ strictly below their diagonal entries: for constants $0<c_{0}^{\prime}<c_{0}$, $\displaystyle{\bm{A}}_{1}=c_{0}{\bm{E}},\qquad{\bm{A}}_{2}=c_{0}{\bm{I}}+c_{0}^{\prime}{{\bm{E}}}_{\text{off}},\qquad{\bm{B}}_{1}=c_{0}{\bm{I}}+c_{0}^{\prime}{{\bm{E}}}_{\text{off}},\qquad{\bm{B}}_{2}=c_{0}{\bm{E}},$
```

> [!notation]
> - $c_{\mathrm{on}}$ — the larger of the two starting values.
> - $c_{\mathrm{off}}$ — the smaller one.
> - $c_\star$ — a positive constant that depends on $D$.
> - $D$ — the number of children of the centre of the training graph.

## Remarks

- **Why the diagonal is larger.** The loss has a kink where the output of a head is zero. If all entries of all matrices are equal, training starts on such kinks. What happens then depends on the convention for the slope of the ReLU at zero. With slope zero, the backtracking head stays silent for ever in exact arithmetic (Appendix C.2).
- With the condition, each head starts with a small preference for the right tokens: the forward head for edges that leave the current vertex, the backtracking head for the step that led to it.
