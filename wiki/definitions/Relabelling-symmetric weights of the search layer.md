---
type: definition
kind: object
summary: The weights of the two-head search layer that treat all vertices alike. Each of the four trained matrices has one value on the diagonal and one off it, so the set has eight dimensions.
source: "[[ma2026transformers]]"
locator: "Proposition 4.1, Eq. (15)"
uses: ["[[Two-head linear attention search layer on a fixed copy layer]]"]
review: draft
---

The **relabelling-symmetric weights** of the [[Two-head linear attention search layer on a fixed copy layer|two-head search layer]] are the weights for which each of the four trained $N\times N$ matrices is a combination of the identity and the all-ones matrix. Every such matrix has one value on its diagonal and one value everywhere else. The set $\mathcal I_{\mathrm{sym}}$ of these weights is a linear space of dimension eight, inside a space of dimension $4N^2$.

```quote
Let ${\mathcal{F}}$ denote the set of parameters of the form $\displaystyle{\bm{A}}_{1}=a_{1}{\bm{I}}+b_{1}{{\bm{E}}}_{\text{off}},\quad{\bm{A}}_{2}=a_{2}{\bm{I}}+b_{2}{{\bm{E}}}_{\text{off}},\quad{\bm{B}}_{1}=g_{1}{\bm{I}}+d_{1}{{\bm{E}}}_{\text{off}},\quad{\bm{B}}_{2}=g_{2}{\bm{I}}+d_{2}{{\bm{E}}}_{\text{off}},$ [...] where ${{\bm{E}}}_{\text{off}}={\bm{E}}-{\bm{I}}$ has all off-diagonal entries equal to $1$ and zero diagonal.
```

> [!notation]
> - $\mathcal I_{\mathrm{sym}}$ — the set of relabelling-symmetric weights of the search layer.
> - $N$ — the number of vertices of the graph.

## Remarks

- These are exactly the weights that do not change when the vertices are renamed (Appendix C.1, Step 3). A head can then only tell whether two vertices are the same or not.
- The same idea gives the [[Invariant manifold of inductive reasoning|invariant manifold of inductive reasoning]] for a task with pairs of tokens.
