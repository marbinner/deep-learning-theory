---
type: assumption
summary: The input has at least two coordinates, the case in which the Kolmogorov-Arnold representation is stated and has content.
axis: regime
source: "[[ismailov2026addressing]]"
locator: "Theorem 1 and the proof of Theorem 6"
review: draft
---

The input dimension $d$ is at least $2$. The theorem is stated for $d \geq 2$, which is the case in which the representation says something about a function of several variables, and the count of inner functions, $d(2d+1)$, is a count over several coordinates.

```quote
It states that for the unit cube $\mathbb{I}^{n},~\mathbb{I}=[0,1],~n\geq 2,$ there exist $n(2n+1)$ universal, continuous, one-variable functions $\varphi_{q,p}(x_{p}),$ $q=1,...,2n+1,$ $p=1,...,n,$ such that each function $f\in C(\mathbb{I}^{n})$ admits the precise representation
```

## Remarks

- [[Continuous target on a compact set]] fixes the target; this note fixes the dimension. They are separate parts of the setup and a statement may hold under one without the other.
- The theorem is stated for $d \geq 2$; the count of inner functions, $d(2d+1)$, is a count over several coordinates, and for a single coordinate the representation carries no content of its own. The paper itself does not discuss the case $d = 1$: its only $d = 1$ passages concern approximation by single-hidden-layer networks, not the KART formula.
- The survey [[mukerjee2026approximation]] states the theorem without a bound on the dimension (Theorem 3.1). [[ismailov2026addressing]] states Theorem 1 and the form of the representation used in the proof of its Theorem 6 for $d \geq 2$, and that is the form this wiki takes.
- The quote above keeps the sentence of Remark 1 that states the condition, "for the unit cube [...] $n\geq 2$". The statement of Theorem 1 opens with the same condition, "Assume $n\geq 2$ is a given integer"; that sentence lies in a passage the word stream of `dlt source ismailov2026addressing` drops, because arXiv's rendering follows every displayed formula with an empty math element that leaves the stream inside a formula from the first display onwards, and it was compared by hand with the text of arXiv:2408.16389 (version of 2025-12-04).
